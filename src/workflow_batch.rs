use std::collections::BTreeMap;
use std::fs;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::Path;
use std::path::PathBuf;
use std::process::Command;
use std::process::Stdio;
use std::thread;
use std::time::Duration;
use std::time::Instant;
use std::time::SystemTime;
use std::time::UNIX_EPOCH;

use anyhow::Context as _;
use anyhow::bail;
use regex::Regex;
use serde::Serialize;
use serde_json::Map;
use serde_json::Number;
use serde_json::Value;
use sha1::Digest;
use sha1::Sha1;

#[derive(Debug, Clone, Serialize)]
pub struct StepRecord {
    pub id: String,
    pub status: String,
    pub elapsed_ms: u128,
    pub rc: Option<i32>,
    pub stdout_digest: Option<String>,
    pub stdout_preview: Option<String>,
    pub stderr_preview: Option<String>,
    pub note: Option<String>,
    pub iteration: Option<usize>,
}

#[derive(Debug, Clone, Serialize)]
pub struct WorkflowSummary {
    pub name: Option<String>,
    pub status: String,
    pub spec: String,
    pub log: String,
    pub vars: BTreeMap<String, Value>,
    pub steps_total: usize,
    pub steps_failed: usize,
    pub steps_skipped: usize,
    pub steps: Vec<StepRecord>,
}

struct WorkflowContext {
    spec_path: PathBuf,
    log_path: PathBuf,
    root: PathBuf,
    vars: BTreeMap<String, Value>,
    steps: BTreeMap<String, Value>,
    records: Vec<StepRecord>,
    failed: bool,
}

struct TempVars {
    previous: Vec<(String, Option<Value>)>,
}

pub fn run_workflow(
    spec_path: &Path,
    report_path: &Path,
    log_path: &Path,
) -> anyhow::Result<WorkflowSummary> {
    let spec_text = fs::read_to_string(spec_path)
        .with_context(|| format!("failed to read {}", spec_path.display()))?;
    let spec: Value = serde_json::from_str(&spec_text)
        .with_context(|| format!("failed to parse {}", spec_path.display()))?;

    ensure_parent(report_path)?;
    ensure_parent(log_path)?;
    if log_path.exists() {
        fs::remove_file(log_path)
            .with_context(|| format!("failed to remove old log {}", log_path.display()))?;
    }

    let mut ctx = WorkflowContext {
        spec_path: spec_path.to_path_buf(),
        log_path: log_path.to_path_buf(),
        root: spec_path
            .parent()
            .and_then(Path::parent)
            .filter(|path| !path.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."))
            .canonicalize()
            .with_context(|| format!("failed to resolve root for {}", spec_path.display()))?,
        vars: object_to_btree(spec.get("vars").and_then(Value::as_object)),
        steps: BTreeMap::new(),
        records: Vec::new(),
        failed: false,
    };

    let name = spec
        .get("name")
        .and_then(Value::as_str)
        .map(ToOwned::to_owned);
    ctx.log(json_object([
        ("event", Value::String("workflow_start".to_string())),
        ("name", option_string_value(name.as_deref())),
        (
            "spec",
            Value::String(ctx.spec_path.to_string_lossy().to_string()),
        ),
    ]))?;

    let steps = spec
        .get("steps")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    if let Err(error) = execute_steps(&mut ctx, &steps, "", None) {
        ctx.failed = true;
        ctx.log(json_object([
            ("event", Value::String("workflow_error".to_string())),
            ("error", Value::String(error.to_string())),
        ]))?;
    }

    let summary = WorkflowSummary {
        name,
        status: if ctx.failed { "failed" } else { "ok" }.to_string(),
        spec: spec_path.to_string_lossy().to_string(),
        log: log_path.to_string_lossy().to_string(),
        vars: ctx.vars,
        steps_total: ctx.records.len(),
        steps_failed: ctx
            .records
            .iter()
            .filter(|record| record.status == "failed")
            .count(),
        steps_skipped: ctx
            .records
            .iter()
            .filter(|record| record.status == "skipped")
            .count(),
        steps: ctx.records,
    };

    fs::write(
        report_path,
        format!("{}\n", serde_json::to_string_pretty(&summary)?),
    )
    .with_context(|| format!("failed to write {}", report_path.display()))?;
    Ok(summary)
}

fn execute_steps(
    ctx: &mut WorkflowContext,
    steps: &[Value],
    prefix: &str,
    iteration: Option<usize>,
) -> anyhow::Result<()> {
    for (index, step_value) in steps.iter().enumerate() {
        let step = step_value
            .as_object()
            .with_context(|| format!("step {} is not an object", index + 1))?;
        let raw_id = step
            .get("id")
            .and_then(Value::as_str)
            .map(ToOwned::to_owned)
            .unwrap_or_else(|| format!("step_{}", index + 1));
        let step_id = format!("{prefix}{raw_id}");

        if step.contains_key("then") || step.contains_key("else") {
            let branch_is_then = should_run(ctx, step)?;
            let branch_steps = if branch_is_then {
                step.get("then")
            } else {
                step.get("else")
            }
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
            execute_steps(ctx, &branch_steps, &format!("{step_id}."), iteration)?;
            let branch = if branch_is_then { "then" } else { "else" };
            ctx.steps.insert(
                step_id.clone(),
                json_object([
                    ("status", Value::String("ok".to_string())),
                    ("branch", Value::String(branch.to_string())),
                ]),
            );
            ctx.records.push(StepRecord {
                id: step_id,
                status: "ok".to_string(),
                elapsed_ms: 0,
                rc: None,
                stdout_digest: None,
                stdout_preview: None,
                stderr_preview: None,
                note: Some(branch.to_string()),
                iteration,
            });
            continue;
        }

        if !should_run(ctx, step)? {
            ctx.steps.insert(
                step_id.clone(),
                json_object([("status", Value::String("skipped".to_string()))]),
            );
            ctx.records.push(StepRecord {
                id: step_id.clone(),
                status: "skipped".to_string(),
                elapsed_ms: 0,
                rc: None,
                stdout_digest: None,
                stdout_preview: None,
                stderr_preview: None,
                note: None,
                iteration,
            });
            ctx.log(json_object([
                ("event", Value::String("skipped".to_string())),
                ("id", Value::String(step_id)),
                ("iteration", option_usize_value(iteration)),
            ]))?;
            continue;
        }

        if let Some(values) = step.get("set").and_then(Value::as_object) {
            set_vars(ctx, &step_id, values, iteration)?;
        } else if step.contains_key("run") {
            run_command(ctx, &step_id, step, iteration)?;
        } else if step.contains_key("for_each") {
            for_each(ctx, &step_id, step, iteration)?;
        } else if step.contains_key("while") {
            run_while(ctx, &step_id, step)?;
        } else {
            bail!("`{step_id}` has no supported action");
        }
    }
    Ok(())
}

fn run_while(
    ctx: &mut WorkflowContext,
    step_id: &str,
    step: &Map<String, Value>,
) -> anyhow::Result<()> {
    let max_iterations = step
        .get("max_iterations")
        .and_then(Value::as_u64)
        .unwrap_or(10) as usize;
    let body = step
        .get("steps")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let condition = step
        .get("while")
        .with_context(|| format!("`{step_id}` missing while condition"))?;
    let mut count = 0;
    while truthy(&eval_expr(ctx, condition)?) {
        if count >= max_iterations {
            ctx.failed = true;
            bail!("`{step_id}` exceeded max_iterations={max_iterations}");
        }
        count += 1;
        ctx.log(json_object([
            ("event", Value::String("loop_iteration".to_string())),
            ("id", Value::String(step_id.to_string())),
            ("iteration", Value::Number(Number::from(count))),
        ]))?;
        execute_steps(ctx, &body, &format!("{step_id}[{count}]."), Some(count))?;
    }
    ctx.steps.insert(
        step_id.to_string(),
        json_object([
            ("status", Value::String("ok".to_string())),
            ("iterations", Value::Number(Number::from(count))),
        ]),
    );
    ctx.records.push(StepRecord {
        id: step_id.to_string(),
        status: "ok".to_string(),
        elapsed_ms: 0,
        rc: None,
        stdout_digest: None,
        stdout_preview: None,
        stderr_preview: None,
        note: Some(format!("iterations={count}")),
        iteration: None,
    });
    Ok(())
}

fn for_each(
    ctx: &mut WorkflowContext,
    step_id: &str,
    step: &Map<String, Value>,
    iteration: Option<usize>,
) -> anyhow::Result<()> {
    let items_value = step
        .get("for_each")
        .with_context(|| format!("`{step_id}` missing for_each expression"))?;
    let items = eval_expr(ctx, items_value)?
        .as_array()
        .cloned()
        .with_context(|| format!("`{step_id}` for_each did not evaluate to an array"))?;
    let item_var = step
        .get("as")
        .and_then(Value::as_str)
        .unwrap_or("item")
        .to_string();
    let index_var = step
        .get("index_as")
        .and_then(Value::as_str)
        .unwrap_or("index")
        .to_string();
    let body = step
        .get("steps")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();

    ctx.log(json_object([
        ("event", Value::String("for_each_start".to_string())),
        ("id", Value::String(step_id.to_string())),
        ("items", Value::Array(items.clone())),
        ("iteration", option_usize_value(iteration)),
    ]))?;

    for (index, item) in items.iter().cloned().enumerate() {
        let snapshot = apply_temp_vars(
            ctx,
            [
                (item_var.clone(), item),
                (index_var.clone(), Value::Number(Number::from(index))),
            ],
        );
        let result = execute_steps(ctx, &body, &format!("{step_id}[{index}]."), Some(index));
        restore_temp_vars(ctx, snapshot);
        result?;
    }

    ctx.steps.insert(
        step_id.to_string(),
        json_object([
            ("status", Value::String("ok".to_string())),
            ("items", Value::Number(Number::from(items.len()))),
        ]),
    );
    ctx.records.push(StepRecord {
        id: step_id.to_string(),
        status: "ok".to_string(),
        elapsed_ms: 0,
        rc: None,
        stdout_digest: None,
        stdout_preview: None,
        stderr_preview: None,
        note: Some(format!("items={}", items.len())),
        iteration,
    });
    ctx.log(json_object([
        ("event", Value::String("for_each_done".to_string())),
        ("id", Value::String(step_id.to_string())),
        ("items", Value::Number(Number::from(items.len()))),
        ("iteration", option_usize_value(iteration)),
    ]))?;
    Ok(())
}

fn set_vars(
    ctx: &mut WorkflowContext,
    step_id: &str,
    values: &Map<String, Value>,
    iteration: Option<usize>,
) -> anyhow::Result<()> {
    let mut changed = Map::new();
    let mut pending = values
        .iter()
        .map(|(key, value)| (key.clone(), value.clone()))
        .collect::<Vec<_>>();
    while !pending.is_empty() {
        let mut next = Vec::new();
        let mut made_progress = false;
        let mut last_error: Option<anyhow::Error> = None;
        for (key, value) in pending {
            match eval_expr(ctx, &value) {
                Ok(evaluated) => {
                    ctx.vars.insert(key.clone(), evaluated.clone());
                    changed.insert(key, evaluated);
                    made_progress = true;
                }
                Err(error) => {
                    last_error = Some(error);
                    next.push((key, value));
                }
            }
        }
        if !made_progress {
            if let Some((key, _)) = next.first() {
                return Err(last_error
                    .unwrap_or_else(|| anyhow::anyhow!("unknown evaluation failure"))
                    .context(format!("failed to evaluate `{key}` in `{step_id}`")));
            }
        }
        pending = next;
    }
    ctx.steps.insert(
        step_id.to_string(),
        json_object([
            ("status", Value::String("ok".to_string())),
            ("changed", Value::Object(changed.clone())),
        ]),
    );
    ctx.log(json_object([
        ("event", Value::String("set".to_string())),
        ("id", Value::String(step_id.to_string())),
        ("changed", Value::Object(changed.clone())),
        ("iteration", option_usize_value(iteration)),
    ]))?;
    let mut keys = changed.keys().cloned().collect::<Vec<_>>();
    keys.sort();
    ctx.records.push(StepRecord {
        id: step_id.to_string(),
        status: "ok".to_string(),
        elapsed_ms: 0,
        rc: None,
        stdout_digest: None,
        stdout_preview: None,
        stderr_preview: None,
        note: Some(format!("set {keys:?}")),
        iteration,
    });
    Ok(())
}

fn run_command(
    ctx: &mut WorkflowContext,
    step_id: &str,
    step: &Map<String, Value>,
    iteration: Option<usize>,
) -> anyhow::Result<()> {
    let argv = step
        .get("run")
        .and_then(Value::as_array)
        .with_context(|| format!("`{step_id}` run must be an array"))?
        .iter()
        .map(|item| render_value(ctx, item).map(|value| value_to_string(&value)))
        .collect::<anyhow::Result<Vec<_>>>()?;
    if argv.is_empty() {
        bail!("`{step_id}` has empty argv");
    }
    let cwd_text = step
        .get("cwd")
        .map(|value| render_value(ctx, value).map(|rendered| value_to_string(&rendered)))
        .transpose()?
        .unwrap_or_else(|| ctx.root.to_string_lossy().to_string());
    let cwd = PathBuf::from(cwd_text);
    let timeout = Duration::from_secs(
        step.get("timeout_sec")
            .and_then(Value::as_u64)
            .unwrap_or(30),
    );
    let fail_on_nonzero = step
        .get("fail_on_nonzero")
        .and_then(Value::as_bool)
        .unwrap_or(true);

    ctx.log(json_object([
        ("event", Value::String("run_start".to_string())),
        ("id", Value::String(step_id.to_string())),
        (
            "argv",
            Value::Array(argv.iter().cloned().map(Value::String).collect()),
        ),
        ("cwd", Value::String(cwd.to_string_lossy().to_string())),
        ("iteration", option_usize_value(iteration)),
    ]))?;

    let started = Instant::now();
    let output = run_with_timeout(&argv, &cwd, timeout)
        .with_context(|| format!("failed to run `{step_id}`"))?;
    let elapsed_ms = started.elapsed().as_millis();
    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();
    let (stdout_digest, stdout_preview) = compact_text(&stdout);
    let (_stderr_digest, stderr_preview) = compact_text(&stderr);
    let status = if output.rc == 0 { "ok" } else { "failed" };

    ctx.steps.insert(
        step_id.to_string(),
        json_object([
            ("status", Value::String(status.to_string())),
            ("rc", Value::Number(Number::from(output.rc))),
            ("stdout", Value::String(stdout.trim().to_string())),
            ("stderr", Value::String(stderr.trim().to_string())),
            (
                "elapsed_ms",
                Value::Number(Number::from(u64::try_from(elapsed_ms).unwrap_or(u64::MAX))),
            ),
        ]),
    );
    ctx.log(json_object([
        ("event", Value::String("run_done".to_string())),
        ("id", Value::String(step_id.to_string())),
        ("rc", Value::Number(Number::from(output.rc))),
        (
            "elapsed_ms",
            Value::Number(Number::from(u64::try_from(elapsed_ms).unwrap_or(u64::MAX))),
        ),
        ("stdout", Value::String(stdout)),
        ("stderr", Value::String(stderr)),
        ("iteration", option_usize_value(iteration)),
    ]))?;

    ctx.records.push(StepRecord {
        id: step_id.to_string(),
        status: status.to_string(),
        elapsed_ms,
        rc: Some(output.rc),
        stdout_digest: stdout_digest.filter(|digest| !digest.is_empty()),
        stdout_preview,
        stderr_preview,
        note: output.timed_out.then_some("timed out".to_string()),
        iteration,
    });

    if output.rc != 0 && fail_on_nonzero {
        ctx.failed = true;
        bail!("`{step_id}` exited with {}", output.rc);
    }
    Ok(())
}

struct CommandOutput {
    rc: i32,
    stdout: Vec<u8>,
    stderr: Vec<u8>,
    timed_out: bool,
}

fn run_with_timeout(
    argv: &[String],
    cwd: &Path,
    timeout: Duration,
) -> anyhow::Result<CommandOutput> {
    let mut child = Command::new(&argv[0])
        .args(&argv[1..])
        .current_dir(cwd)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .with_context(|| format!("failed to spawn {}", argv[0]))?;
    let started = Instant::now();
    loop {
        if child.try_wait()?.is_some() {
            let output = child.wait_with_output()?;
            return Ok(CommandOutput {
                rc: output.status.code().unwrap_or(1),
                stdout: output.stdout,
                stderr: output.stderr,
                timed_out: false,
            });
        }
        if started.elapsed() >= timeout {
            let _ = child.kill();
            let output = child.wait_with_output()?;
            return Ok(CommandOutput {
                rc: 124,
                stdout: output.stdout,
                stderr: output.stderr,
                timed_out: true,
            });
        }
        thread::sleep(Duration::from_millis(50));
    }
}

fn eval_expr(ctx: &mut WorkflowContext, expr: &Value) -> anyhow::Result<Value> {
    match expr {
        Value::Null | Value::Bool(_) | Value::Number(_) => Ok(expr.clone()),
        Value::String(value) => render_template(ctx, value).map(Value::String),
        Value::Array(values) => values
            .iter()
            .map(|value| eval_expr(ctx, value))
            .collect::<anyhow::Result<Vec<_>>>()
            .map(Value::Array),
        Value::Object(object) => eval_object_expr(ctx, object),
    }
}

fn eval_object_expr(ctx: &mut WorkflowContext, expr: &Map<String, Value>) -> anyhow::Result<Value> {
    if let Some(value) = expr.get("literal") {
        return Ok(value.clone());
    }
    if let Some(value) = expr.get("ref") {
        return resolve_ref(ctx, value_to_string(value).as_str());
    }
    if let Some(value) = expr.get("lines") {
        return Ok(Value::Array(
            value_to_string(&eval_expr(ctx, value)?)
                .lines()
                .map(|line| Value::String(line.to_string()))
                .collect(),
        ));
    }
    if let Some(value) = expr.get("strip") {
        return Ok(Value::String(
            value_to_string(&eval_expr(ctx, value)?).trim().to_string(),
        ));
    }
    if let Some(value) = expr.get("len") {
        let evaluated = eval_expr(ctx, value)?;
        return Ok(Value::Number(Number::from(value_len(&evaluated))));
    }
    if let Some(value) = expr.get("range") {
        return eval_range(ctx, value);
    }
    if let Some(value) = expr.get("join") {
        return eval_join(ctx, value);
    }
    if let Some(value) = expr.get("map") {
        return eval_map(ctx, value);
    }
    if let Some(value) = expr.get("filter") {
        return eval_filter(ctx, value);
    }
    if let Some(value) = expr.get("reduce") {
        return eval_reduce(ctx, value);
    }
    if let Some(value) = expr.get("not") {
        return Ok(Value::Bool(!truthy(&eval_expr(ctx, value)?)));
    }
    if let Some(value) = expr.get("and") {
        let values = value
            .as_array()
            .context("and expression must be an array")?;
        for item in values {
            if !truthy(&eval_expr(ctx, item)?) {
                return Ok(Value::Bool(false));
            }
        }
        return Ok(Value::Bool(true));
    }
    if let Some(value) = expr.get("or") {
        let values = value.as_array().context("or expression must be an array")?;
        for item in values {
            if truthy(&eval_expr(ctx, item)?) {
                return Ok(Value::Bool(true));
            }
        }
        return Ok(Value::Bool(false));
    }
    if let Some(value) = expr.get("contains") {
        let (haystack, needle) = eval_pair(ctx, value, "contains")?;
        return Ok(Value::Bool(
            value_to_string(&haystack).contains(&value_to_string(&needle)),
        ));
    }
    for op in ["eq", "ne", "lt", "lte", "gt", "gte", "add", "sub"] {
        if let Some(value) = expr.get(op) {
            let (left, right) = eval_pair(ctx, value, op)?;
            return eval_binary(op, left, right);
        }
    }
    bail!("unknown expression operator: {expr:?}");
}

fn eval_range(ctx: &mut WorkflowContext, value: &Value) -> anyhow::Result<Value> {
    let args = value
        .as_array()
        .context("range expression must be an array")?
        .iter()
        .map(|item| value_to_i64(&eval_expr(ctx, item)?))
        .collect::<anyhow::Result<Vec<_>>>()?;
    let (start, stop, step) = match args.as_slice() {
        [stop] => (0, *stop, 1),
        [start, stop] => (*start, *stop, 1),
        [start, stop, step] => (*start, *stop, *step),
        _ => bail!("range expects 1 to 3 arguments"),
    };
    if step == 0 {
        bail!("range step cannot be 0");
    }
    let mut out = Vec::new();
    let mut current = start;
    while (step > 0 && current < stop) || (step < 0 && current > stop) {
        out.push(Value::Number(Number::from(current)));
        current += step;
    }
    Ok(Value::Array(out))
}

fn eval_join(ctx: &mut WorkflowContext, value: &Value) -> anyhow::Result<Value> {
    let spec = value
        .as_object()
        .context("join expression must be an object")?;
    let items = eval_expr(
        ctx,
        spec.get("items").context("join expression missing items")?,
    )?
    .as_array()
    .cloned()
    .context("join items must be an array")?;
    let sep = spec
        .get("sep")
        .map(|value| eval_expr(ctx, value).map(|evaluated| value_to_string(&evaluated)))
        .transpose()?
        .unwrap_or_default();
    Ok(Value::String(
        items
            .iter()
            .map(value_to_string)
            .collect::<Vec<_>>()
            .join(&sep),
    ))
}

fn eval_map(ctx: &mut WorkflowContext, value: &Value) -> anyhow::Result<Value> {
    let spec = value
        .as_object()
        .context("map expression must be an object")?;
    let var = spec.get("as").and_then(Value::as_str).unwrap_or("item");
    let items = eval_expr(
        ctx,
        spec.get("items").context("map expression missing items")?,
    )?
    .as_array()
    .cloned()
    .context("map items must be an array")?;
    let expr = spec.get("expr").context("map expression missing expr")?;
    let mut out = Vec::with_capacity(items.len());
    for item in items {
        let snapshot = apply_temp_vars(ctx, [(var.to_string(), item)]);
        let evaluated = eval_expr(ctx, expr);
        restore_temp_vars(ctx, snapshot);
        out.push(evaluated?);
    }
    Ok(Value::Array(out))
}

fn eval_filter(ctx: &mut WorkflowContext, value: &Value) -> anyhow::Result<Value> {
    let spec = value
        .as_object()
        .context("filter expression must be an object")?;
    let var = spec.get("as").and_then(Value::as_str).unwrap_or("item");
    let items = eval_expr(
        ctx,
        spec.get("items")
            .context("filter expression missing items")?,
    )?
    .as_array()
    .cloned()
    .context("filter items must be an array")?;
    let condition = spec.get("if").context("filter expression missing if")?;
    let mut out = Vec::new();
    for item in items {
        let snapshot = apply_temp_vars(ctx, [(var.to_string(), item.clone())]);
        let keep = eval_expr(ctx, condition).map(|value| truthy(&value));
        restore_temp_vars(ctx, snapshot);
        if keep? {
            out.push(item);
        }
    }
    Ok(Value::Array(out))
}

fn eval_reduce(ctx: &mut WorkflowContext, value: &Value) -> anyhow::Result<Value> {
    let spec = value
        .as_object()
        .context("reduce expression must be an object")?;
    let acc_var = spec.get("acc").and_then(Value::as_str).unwrap_or("acc");
    let item_var = spec.get("as").and_then(Value::as_str).unwrap_or("item");
    let items = eval_expr(
        ctx,
        spec.get("items")
            .context("reduce expression missing items")?,
    )?
    .as_array()
    .cloned()
    .context("reduce items must be an array")?;
    let mut acc = eval_expr(
        ctx,
        spec.get("initial")
            .context("reduce expression missing initial")?,
    )?;
    let expr = spec.get("expr").context("reduce expression missing expr")?;
    for item in items {
        let snapshot = apply_temp_vars(
            ctx,
            [(acc_var.to_string(), acc), (item_var.to_string(), item)],
        );
        let next = eval_expr(ctx, expr);
        restore_temp_vars(ctx, snapshot);
        acc = next?;
    }
    Ok(acc)
}

fn eval_pair(ctx: &mut WorkflowContext, value: &Value, op: &str) -> anyhow::Result<(Value, Value)> {
    let values = value
        .as_array()
        .with_context(|| format!("{op} expression must be an array"))?;
    let [left, right] = values.as_slice() else {
        bail!("{op} expression expects exactly two arguments");
    };
    Ok((eval_expr(ctx, left)?, eval_expr(ctx, right)?))
}

fn eval_binary(op: &str, left: Value, right: Value) -> anyhow::Result<Value> {
    match op {
        "eq" => Ok(Value::Bool(left == right)),
        "ne" => Ok(Value::Bool(left != right)),
        "lt" => compare_values(&left, &right, |a, b| a < b),
        "lte" => compare_values(&left, &right, |a, b| a <= b),
        "gt" => compare_values(&left, &right, |a, b| a > b),
        "gte" => compare_values(&left, &right, |a, b| a >= b),
        "add" => add_values(&left, &right),
        "sub" => sub_values(&left, &right),
        _ => bail!("unknown binary operator {op}"),
    }
}

fn add_values(left: &Value, right: &Value) -> anyhow::Result<Value> {
    if let (Some(left), Some(right)) = (left.as_i64(), right.as_i64()) {
        return Ok(Value::Number(Number::from(left + right)));
    }
    if left.is_string() || right.is_string() {
        return Ok(Value::String(format!(
            "{}{}",
            value_to_string(left),
            value_to_string(right)
        )));
    }
    number_from_f64(value_to_f64(left)? + value_to_f64(right)?)
}

fn sub_values(left: &Value, right: &Value) -> anyhow::Result<Value> {
    if let (Some(left), Some(right)) = (left.as_i64(), right.as_i64()) {
        return Ok(Value::Number(Number::from(left - right)));
    }
    number_from_f64(value_to_f64(left)? - value_to_f64(right)?)
}

fn compare_values<F>(left: &Value, right: &Value, compare: F) -> anyhow::Result<Value>
where
    F: FnOnce(f64, f64) -> bool,
{
    Ok(Value::Bool(compare(
        value_to_f64(left)?,
        value_to_f64(right)?,
    )))
}

fn should_run(ctx: &mut WorkflowContext, step: &Map<String, Value>) -> anyhow::Result<bool> {
    step.get("if")
        .map(|condition| eval_expr(ctx, condition).map(|value| truthy(&value)))
        .unwrap_or(Ok(true))
}

fn render_template(ctx: &WorkflowContext, value: &str) -> anyhow::Result<String> {
    let re = Regex::new(r"\$\{([^}]+)\}")?;
    let mut rendered = String::with_capacity(value.len());
    let mut last = 0;
    for captures in re.captures_iter(value) {
        let matched = captures.get(0).expect("full match exists");
        rendered.push_str(&value[last..matched.start()]);
        let ref_name = captures.get(1).expect("capture exists").as_str();
        rendered.push_str(&value_to_string(&resolve_ref(ctx, ref_name)?));
        last = matched.end();
    }
    rendered.push_str(&value[last..]);
    Ok(rendered)
}

fn render_value(ctx: &WorkflowContext, value: &Value) -> anyhow::Result<Value> {
    match value {
        Value::String(text) => render_template(ctx, text).map(Value::String),
        Value::Array(items) => items
            .iter()
            .map(|item| render_value(ctx, item))
            .collect::<anyhow::Result<Vec<_>>>()
            .map(Value::Array),
        Value::Object(object) => object
            .iter()
            .map(|(key, value)| Ok((key.clone(), render_value(ctx, value)?)))
            .collect::<anyhow::Result<Map<_, _>>>()
            .map(Value::Object),
        value => Ok(value.clone()),
    }
}

fn resolve_ref(ctx: &WorkflowContext, reference: &str) -> anyhow::Result<Value> {
    let mut parts = reference.split('.');
    let root = parts.next().context("empty ref")?;
    let mut current = match root {
        "vars" => Value::Object(ctx.vars.clone().into_iter().collect()),
        "steps" => Value::Object(ctx.steps.clone().into_iter().collect()),
        _ => bail!("unknown ref root `{root}`"),
    };
    for part in parts {
        current = current
            .as_object()
            .and_then(|object| object.get(part))
            .cloned()
            .with_context(|| format!("missing ref `{reference}` at `{part}`"))?;
    }
    Ok(current)
}

fn apply_temp_vars<I>(ctx: &mut WorkflowContext, updates: I) -> TempVars
where
    I: IntoIterator<Item = (String, Value)>,
{
    let mut previous = Vec::new();
    for (key, value) in updates {
        previous.push((key.clone(), ctx.vars.get(&key).cloned()));
        ctx.vars.insert(key, value);
    }
    TempVars { previous }
}

fn restore_temp_vars(ctx: &mut WorkflowContext, snapshot: TempVars) {
    for (key, value) in snapshot.previous.into_iter().rev() {
        if let Some(value) = value {
            ctx.vars.insert(key, value);
        } else {
            ctx.vars.remove(&key);
        }
    }
}

fn compact_text(text: &str) -> (Option<String>, Option<String>) {
    let normalized = text
        .lines()
        .map(str::trim_end)
        .collect::<Vec<_>>()
        .join("\n")
        .trim()
        .to_string();
    if normalized.is_empty() {
        return (Some(String::new()), None);
    }
    let digest = hex_sha1(&normalized);
    let preview = if normalized.len() <= 180 {
        normalized
    } else {
        format!("{}...[truncated]", &normalized[..180])
    };
    (Some(digest), Some(preview))
}

fn hex_sha1(text: &str) -> String {
    let mut hasher = Sha1::new();
    hasher.update(text.as_bytes());
    format!("{:x}", hasher.finalize())
}

fn truthy(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::Bool(value) => *value,
        Value::Number(value) => value.as_f64().is_some_and(|value| value != 0.0),
        Value::String(value) => !value.is_empty(),
        Value::Array(value) => !value.is_empty(),
        Value::Object(value) => !value.is_empty(),
    }
}

fn value_len(value: &Value) -> usize {
    match value {
        Value::String(value) => value.len(),
        Value::Array(value) => value.len(),
        Value::Object(value) => value.len(),
        _ => value_to_string(value).len(),
    }
}

fn value_to_string(value: &Value) -> String {
    match value {
        Value::Null => "None".to_string(),
        Value::String(value) => value.clone(),
        Value::Bool(value) => value.to_string(),
        Value::Number(value) => value.to_string(),
        Value::Array(_) | Value::Object(_) => serde_json::to_string(value).unwrap_or_default(),
    }
}

fn value_to_i64(value: &Value) -> anyhow::Result<i64> {
    value
        .as_i64()
        .or_else(|| value.as_str().and_then(|value| value.parse().ok()))
        .with_context(|| format!("expected integer, got {value:?}"))
}

fn value_to_f64(value: &Value) -> anyhow::Result<f64> {
    value
        .as_f64()
        .or_else(|| value.as_str().and_then(|value| value.parse().ok()))
        .with_context(|| format!("expected number, got {value:?}"))
}

fn number_from_f64(value: f64) -> anyhow::Result<Value> {
    Number::from_f64(value)
        .map(Value::Number)
        .context("number operation produced a non-finite value")
}

fn object_to_btree(object: Option<&Map<String, Value>>) -> BTreeMap<String, Value> {
    object
        .into_iter()
        .flat_map(|object| object.iter())
        .map(|(key, value)| (key.clone(), value.clone()))
        .collect()
}

fn json_object<const N: usize>(items: [(&str, Value); N]) -> Value {
    Value::Object(
        items
            .into_iter()
            .map(|(key, value)| (key.to_string(), value))
            .collect(),
    )
}

fn option_string_value(value: Option<&str>) -> Value {
    value
        .map(|value| Value::String(value.to_string()))
        .unwrap_or(Value::Null)
}

fn option_usize_value(value: Option<usize>) -> Value {
    value
        .map(|value| Value::Number(Number::from(value)))
        .unwrap_or(Value::Null)
}

fn ensure_parent(path: &Path) -> anyhow::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("failed to create {}", parent.display()))?;
    }
    Ok(())
}

impl WorkflowContext {
    fn log(&self, event: Value) -> anyhow::Result<()> {
        let mut object = event.as_object().cloned().unwrap_or_default();
        object.insert("ts".to_string(), timestamp_value());
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.log_path)
            .with_context(|| format!("failed to open {}", self.log_path.display()))?;
        serde_json::to_writer(&mut file, &Value::Object(object))?;
        file.write_all(b"\n")?;
        Ok(())
    }
}

fn timestamp_value() -> Value {
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs_f64())
        .unwrap_or_default();
    Number::from_f64(seconds)
        .map(Value::Number)
        .unwrap_or(Value::Null)
}
