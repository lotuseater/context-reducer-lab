use std::io::Write;
use std::process::Command;
use std::process::Stdio;
use std::thread;
use std::time::Duration;
use std::time::Instant;

use anyhow::Context;
use anyhow::Result;
use anyhow::bail;
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use clap::Parser;
use serde_json::Map;
use serde_json::Value;
use serde_json::json;

const BRIDGE_SCRIPT: &str = include_str!("../dab_bridge_windows.ps1");

#[derive(Debug, Parser)]
#[command(about = "Run the Codex native DAB PowerShell bridge as a fast external canary.")]
struct Args {
    #[arg(long, default_value = "dab_find_window")]
    tool: String,

    #[arg(long)]
    title: Option<String>,

    #[arg(long)]
    process: Option<String>,

    #[arg(long)]
    hwnd: Option<String>,

    #[arg(long, default_value_t = 10)]
    limit: u32,

    #[arg(long)]
    include_hidden: bool,

    #[arg(long)]
    max_elements: Option<u32>,

    #[arg(long)]
    path: Option<String>,

    #[arg(long)]
    no_screenshot: bool,

    #[arg(long)]
    keys: Option<String>,

    #[arg(long)]
    destination: Option<String>,

    #[arg(long)]
    x: Option<i32>,

    #[arg(long)]
    y: Option<i32>,

    #[arg(long)]
    text: Option<String>,

    #[arg(long, default_value_t = 20)]
    timeout_seconds: u64,

    #[arg(long)]
    compact: bool,

    #[arg(long, default_value_t = true, action = clap::ArgAction::Set)]
    expect_ok: bool,
}

#[derive(Debug)]
struct BridgeOutput {
    status_code: Option<i32>,
    stdout: String,
    stderr: String,
}

fn main() -> Result<()> {
    let args = Args::parse();
    let input = build_input(&args);
    let output = run_bridge(
        &args.tool,
        &input,
        Duration::from_secs(args.timeout_seconds),
    )?;
    let value = parse_bridge_output(&args.tool, &output)?;

    validate_canary(&args.tool, &value, args.expect_ok)?;

    if args.compact {
        println!("{}", serde_json::to_string(&value)?);
    } else {
        println!("{}", serde_json::to_string_pretty(&value)?);
    }
    Ok(())
}

fn build_input(args: &Args) -> Value {
    let mut map = Map::new();
    insert_string(&mut map, "title", &args.title);
    insert_string(&mut map, "process", &args.process);
    insert_string(&mut map, "hwnd", &args.hwnd);
    insert_string(&mut map, "path", &args.path);
    insert_string(&mut map, "keys", &args.keys);
    insert_string(&mut map, "destination", &args.destination);
    insert_string(&mut map, "text", &args.text);
    if args.limit > 0 {
        map.insert("limit".to_string(), json!(args.limit));
    }
    if args.include_hidden {
        map.insert("include_hidden".to_string(), json!(true));
    }
    if let Some(max_elements) = args.max_elements {
        map.insert("max_elements".to_string(), json!(max_elements));
    }
    if args.no_screenshot {
        map.insert("screenshot".to_string(), json!(false));
    }
    if let Some(x) = args.x {
        map.insert("x".to_string(), json!(x));
    }
    if let Some(y) = args.y {
        map.insert("y".to_string(), json!(y));
    }
    Value::Object(map)
}

fn insert_string(map: &mut Map<String, Value>, key: &str, value: &Option<String>) {
    if let Some(value) = value.as_ref().filter(|value| !value.trim().is_empty()) {
        map.insert(key.to_string(), json!(value));
    }
}

fn run_bridge(tool_name: &str, input: &Value, timeout: Duration) -> Result<BridgeOutput> {
    let input_json = serde_json::to_vec(input)?;
    let input_b64 = STANDARD.encode(input_json);
    let mut child = Command::new("powershell.exe")
        .args([
            "-NoLogo",
            "-NoProfile",
            "-NonInteractive",
            "-ExecutionPolicy",
            "Bypass",
            "-Command",
            "-",
        ])
        .env("CODEX_DAB_TOOL", tool_name)
        .env("CODEX_DAB_INPUT_B64", input_b64)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .context("failed to start powershell.exe DAB bridge")?;

    {
        let mut stdin = child
            .stdin
            .take()
            .context("failed to open DAB bridge stdin")?;
        stdin
            .write_all(BRIDGE_SCRIPT.as_bytes())
            .context("failed to write DAB bridge script")?;
        stdin.flush().context("failed to flush DAB bridge script")?;
    }

    let started_at = Instant::now();
    loop {
        if child.try_wait()?.is_some() {
            break;
        }
        if started_at.elapsed() >= timeout {
            let _ = child.kill();
            let _ = child.wait();
            bail!(
                "DAB bridge timed out after {} seconds while running {tool_name}",
                timeout.as_secs()
            );
        }
        thread::sleep(Duration::from_millis(50));
    }

    let output = child
        .wait_with_output()
        .context("failed to collect DAB bridge output")?;
    Ok(BridgeOutput {
        status_code: output.status.code(),
        stdout: String::from_utf8_lossy(&output.stdout).trim().to_string(),
        stderr: String::from_utf8_lossy(&output.stderr).trim().to_string(),
    })
}

fn parse_bridge_output(tool_name: &str, output: &BridgeOutput) -> Result<Value> {
    if output.stdout.is_empty() {
        bail!(
            "DAB bridge returned no JSON for {tool_name}; status={:?}; stderr={}",
            output.status_code,
            nonempty_or_placeholder(&output.stderr)
        );
    }
    if output.status_code != Some(0) {
        bail!(
            "DAB bridge failed for {tool_name}; status={:?}; stderr={}; stdout={}",
            output.status_code,
            nonempty_or_placeholder(&output.stderr),
            nonempty_or_placeholder(&output.stdout)
        );
    }
    serde_json::from_str(&output.stdout).with_context(|| {
        format!(
            "DAB bridge returned invalid JSON for {tool_name}; status={:?}; stderr={}; stdout={}",
            output.status_code,
            nonempty_or_placeholder(&output.stderr),
            nonempty_or_placeholder(&output.stdout)
        )
    })
}

fn nonempty_or_placeholder(text: &str) -> &str {
    if text.is_empty() { "<empty>" } else { text }
}

fn validate_canary(tool_name: &str, value: &Value, expect_ok: bool) -> Result<()> {
    let ok = value.get("ok").and_then(Value::as_bool);
    if expect_ok {
        if ok != Some(true) {
            bail!("{tool_name} returned ok=false: {value}");
        }
    } else {
        if ok != Some(false) {
            bail!("{tool_name} returned ok=true but ok=false was expected: {value}");
        }
        if !value.get("error").is_some_and(Value::is_string) {
            bail!("{tool_name} returned ok=false without an error string: {value}");
        }
        return Ok(());
    }
    if tool_name == "dab_find_window" && !value.get("windows").is_some_and(Value::is_array) {
        bail!("dab_find_window did not return a windows array: {value}");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canary_accepts_expected_missing_target_failure() {
        let value = json!({
            "ok": false,
            "error": "target window not found"
        });

        validate_canary("dab_click", &value, false).unwrap();
    }

    #[test]
    fn canary_rejects_unexpected_missing_target_failure() {
        let value = json!({
            "ok": false,
            "error": "target window not found"
        });

        assert!(validate_canary("dab_send_keys", &value, true).is_err());
    }
}
