use std::fs;
use std::path::PathBuf;
use std::process::Child;
use std::process::Command;
use std::process::Stdio;
use std::thread;
use std::time::Duration;
use std::time::Instant;
use std::time::SystemTime;
use std::time::UNIX_EPOCH;

use anyhow::Context;
use anyhow::Result;
use anyhow::bail;
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use clap::Parser;
use serde_json::Map;
use serde_json::Value;
use serde_json::json;

use context_reducer_lab::dab_semantic;
use context_reducer_lab::dab_semantic::Point;

const BRIDGE_SCRIPT: &str = include_str!("../dab_bridge_windows.ps1");

#[derive(Debug, Clone, Copy)]
struct Crop {
    x: u32,
    y: u32,
    width: u32,
    height: u32,
}

#[derive(Debug, Parser)]
#[command(about = "Run the Codex native DAB PowerShell bridge as a fast external canary.")]
struct Args {
    #[arg(long, default_value = "dab_find_window")]
    tool: String,

    #[arg(long)]
    suite: Option<String>,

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
    end_x: Option<i32>,

    #[arg(long)]
    end_y: Option<i32>,

    #[arg(long)]
    duration_ms: Option<u32>,

    #[arg(long)]
    steps: Option<u32>,

    #[arg(long)]
    amount: Option<i32>,

    #[arg(long)]
    index: Option<i32>,

    #[arg(long)]
    tab_title: Option<String>,

    #[arg(long)]
    text: Option<String>,

    #[arg(long)]
    label: Option<String>,

    #[arg(long, default_value = "all")]
    kind: String,

    #[arg(long)]
    roi: Option<String>,

    #[arg(long)]
    source_path: Option<String>,

    #[arg(long)]
    value: Option<String>,

    #[arg(long, default_value_t = 0)]
    occurrence: usize,

    #[arg(long, default_value_t = 20)]
    timeout_seconds: u64,

    #[arg(long)]
    compact: bool,

    #[arg(long)]
    keep_apps: bool,

    #[arg(long)]
    allow_youtube: bool,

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
    let value = if let Some(suite) = args.suite.as_deref() {
        run_suite(suite, &args)?
    } else {
        let input = build_input(&args);
        let value = run_tool_value(&args.tool, &input, &args)?;
        validate_canary(&args.tool, &value, args.expect_ok)?;
        value
    };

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
    insert_string(&mut map, "tab_title", &args.tab_title);
    insert_string(&mut map, "text", &args.text);
    insert_string(&mut map, "label", &args.label);
    insert_string(&mut map, "source_path", &args.source_path);
    insert_string(&mut map, "value", &args.value);
    if !args.kind.trim().is_empty() {
        map.insert("kind".to_string(), json!(args.kind));
    }
    if let Some(roi) = args.roi.as_ref().filter(|value| !value.trim().is_empty()) {
        map.insert("roi".to_string(), json!(roi));
    }
    if args.occurrence > 0 {
        map.insert("occurrence".to_string(), json!(args.occurrence));
    }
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
    if let Some(end_x) = args.end_x {
        map.insert("end_x".to_string(), json!(end_x));
    }
    if let Some(end_y) = args.end_y {
        map.insert("end_y".to_string(), json!(end_y));
    }
    if let Some(duration_ms) = args.duration_ms {
        map.insert("duration_ms".to_string(), json!(duration_ms));
    }
    if let Some(steps) = args.steps {
        map.insert("steps".to_string(), json!(steps));
    }
    if let Some(amount) = args.amount {
        map.insert("amount".to_string(), json!(amount));
    }
    if let Some(index) = args.index {
        map.insert("index".to_string(), json!(index));
    }
    Value::Object(map)
}

fn insert_string(map: &mut Map<String, Value>, key: &str, value: &Option<String>) {
    if let Some(value) = value.as_ref().filter(|value| !value.trim().is_empty()) {
        map.insert(key.to_string(), json!(value));
    }
}

fn run_suite(suite: &str, args: &Args) -> Result<Value> {
    match suite {
        "smoke" => run_smoke_suite(args),
        "semantic-controls" | "semantic_controls" => run_semantic_controls_suite(args),
        "apps" => run_apps_suite(args),
        "all" => {
            let smoke = run_smoke_suite(args)?;
            let semantic = run_semantic_controls_suite(args)?;
            let apps = run_apps_suite(args)?;
            Ok(json!({
                "ok": suite_ok(&[smoke.clone(), semantic.clone(), apps.clone()]),
                "suite": "all",
                "suites": [smoke, semantic, apps],
            }))
        }
        other => {
            bail!("unsupported suite `{other}`; expected smoke, semantic-controls, apps, or all")
        }
    }
}

fn run_smoke_suite(args: &Args) -> Result<Value> {
    let title = format!("Codex DAB Smoke {}", unique_id());
    let mut child = start_controlled_window(&title)?;
    let mut results = Vec::new();

    let wait = wait_for_window(&title, Duration::from_secs(args.timeout_seconds))?;
    results.push(pass_result(
        "controlled_window_started",
        "dab_find_window",
        wait.clone(),
    ));
    let (x, y, end_x, end_y) = centered_points(&wait);

    let missing = "definitely_missing_dab_window";
    results.push(run_case(
        "missing_target_click_fails_closed",
        "dab_click",
        json!({ "title": missing, "x": 1, "y": 1 }),
        false,
        args,
    ));
    results.push(run_case(
        "missing_target_send_keys_fails_closed",
        "dab_send_keys",
        json!({ "title": missing, "keys": "abc" }),
        false,
        args,
    ));
    results.push(run_case(
        "missing_target_screenshot_fails_closed",
        "dab_screenshot",
        json!({ "title": missing }),
        false,
        args,
    ));
    results.push(run_case(
        "find_window",
        "dab_find_window",
        json!({ "title": title, "limit": 3 }),
        true,
        args,
    ));
    results.push(run_case(
        "window_check",
        "dab_window_check",
        json!({ "title": title }),
        true,
        args,
    ));
    results.push(run_case(
        "screenshot",
        "dab_screenshot",
        json!({ "title": title }),
        true,
        args,
    ));
    results.push(run_case(
        "element_map",
        "dab_element_map",
        json!({ "title": title, "max_elements": 40 }),
        true,
        args,
    ));
    results.push(run_case(
        "ocr_without_screenshot",
        "dab_ocr",
        json!({ "title": title, "screenshot": false, "max_elements": 40 }),
        true,
        args,
    ));
    results.push(run_case(
        "visual_scan_without_screenshot",
        "dab_visual_scan",
        json!({ "title": title, "screenshot": false, "max_elements": 40 }),
        true,
        args,
    ));
    results.push(run_case(
        "foreground_click",
        "dab_click",
        json!({ "title": title, "x": x, "y": y }),
        true,
        args,
    ));
    results.push(run_case(
        "background_click",
        "dab_bg_click",
        json!({ "title": title, "x": x, "y": y }),
        true,
        args,
    ));
    results.push(run_case(
        "smart_click",
        "dab_smart_click",
        json!({ "title": title, "text": "OK" }),
        true,
        args,
    ));
    results.push(run_case(
        "send_keys",
        "dab_send_keys",
        json!({ "title": title, "keys": "{TAB}" }),
        true,
        args,
    ));
    results.push(run_case(
        "navigate_escape",
        "dab_navigate",
        json!({ "title": title, "destination": "escape" }),
        true,
        args,
    ));
    results.push(run_case(
        "foreground_drag",
        "dab_drag",
        json!({
            "title": title,
            "x": x - 30,
            "y": y,
            "end_x": end_x,
            "end_y": end_y,
            "duration_ms": 120,
            "steps": 6
        }),
        true,
        args,
    ));
    results.push(run_case(
        "foreground_scroll",
        "dab_scroll",
        json!({ "title": title, "x": x, "y": y, "amount": -120 }),
        true,
        args,
    ));

    if !args.keep_apps {
        let _ = child.kill();
        let _ = child.wait();
    }

    Ok(json!({
        "ok": results.iter().all(case_passed),
        "suite": "smoke",
        "target": title,
        "results": results,
    }))
}

fn run_semantic_controls_suite(args: &Args) -> Result<Value> {
    let title = format!("Codex DAB Semantic {}", unique_id());
    let mut child = start_controlled_window(&title)?;
    let result = run_semantic_controls_suite_inner(args, &title);
    if !args.keep_apps {
        let _ = child.kill();
        let _ = child.wait();
    }
    result
}

fn run_semantic_controls_suite_inner(args: &Args, title: &str) -> Result<Value> {
    let mut results = Vec::new();
    let wait = wait_for_window(&title, Duration::from_secs(args.timeout_seconds))?;
    results.push(pass_result(
        "semantic_window_started",
        "dab_find_window",
        wait.clone(),
    ));
    let hwnd = wait
        .get("hwnd")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();

    let map_input = json!({ "hwnd": hwnd, "kind": "all", "max_elements": 120 });
    match run_tool_value("dab_element_map", &map_input, args) {
        Ok(value) => {
            let mut missing = Vec::new();
            for (kind, label) in [
                ("checkbox", "Enable logs"),
                ("input", "Name"),
                ("dropdown", "Mode"),
                ("button", "Apply"),
            ] {
                if !semantic_output_has_control(&value, kind, label) {
                    missing.push(format!("{kind}:{label}"));
                }
            }
            if missing.is_empty() {
                results.push(pass_result(
                    "semantic_element_map",
                    "dab_element_map",
                    value,
                ));
            } else {
                results.push(json!({
                    "case": "semantic_element_map",
                    "tool": "dab_element_map",
                    "status": "failed",
                    "error": format!("missing semantic controls: {}", missing.join(", ")),
                    "output": compact_value(value),
                }));
            }
        }
        Err(error) => results.push(failed_result(
            "semantic_element_map",
            "dab_element_map",
            &error.to_string(),
        )),
    }

    results.push(run_case(
        "semantic_smart_click_checkbox",
        "dab_smart_click",
        json!({ "hwnd": hwnd, "text": "Enable logs" }),
        true,
        args,
    ));
    results.push(run_case(
        "semantic_select_dropdown_value",
        "dab_select_dropdown",
        json!({ "hwnd": hwnd, "label": "Mode", "value": "Manual" }),
        true,
        args,
    ));
    results.push(run_case(
        "semantic_select_dropdown_index",
        "dab_select_dropdown",
        json!({ "hwnd": hwnd, "label": "Mode", "index": 2 }),
        true,
        args,
    ));

    Ok(json!({
        "ok": results.iter().all(case_passed),
        "suite": "semantic-controls",
        "target": title,
        "results": results,
    }))
}

fn run_apps_suite(args: &Args) -> Result<Value> {
    let mut results = Vec::new();
    let mut children = Vec::new();

    run_explorer_case(args, &mut results);
    run_notepad_case(args, &mut results, &mut children);
    run_calculator_case(args, &mut results, &mut children);
    run_paint_case(args, &mut results, &mut children);
    run_terminal_case(args, &mut results);
    run_editor_case(
        "Notepad++",
        "notepad++",
        "notepad++",
        args,
        &mut results,
        &mut children,
    );
    run_editor_case("VS Code", "code", "Code", args, &mut results, &mut children);
    run_browser_case(args, &mut results);
    if args.allow_youtube {
        run_youtube_case(args, &mut results);
    } else {
        results.push(skipped_result(
            "youtube_space_oddity",
            "browser",
            "pass --allow-youtube to run optional YouTube navigation",
        ));
    }

    if !args.keep_apps {
        for child in &mut children {
            let _ = child.kill();
            let _ = child.wait();
        }
    }

    Ok(json!({
        "ok": results.iter().all(case_passed_or_skipped),
        "suite": "apps",
        "results": results,
    }))
}

fn run_explorer_case(args: &Args, results: &mut Vec<Value>) {
    let title = format!("dab-explorer-{}", unique_id());
    let dir = std::env::temp_dir().join(&title);
    if fs::create_dir_all(&dir).is_err() {
        results.push(failed_result(
            "explorer",
            "explorer",
            "failed to create temp folder",
        ));
        return;
    }
    let _ = fs::write(dir.join("sample.txt"), "DAB explorer smoke");
    match Command::new("explorer.exe")
        .arg(&dir)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
    {
        Ok(_) => match wait_for_window(&title, Duration::from_secs(args.timeout_seconds)) {
            Ok(window) => {
                results.push(pass_result("explorer_window", "dab_find_window", window));
                results.push(run_case(
                    "explorer_visual_scan",
                    "dab_visual_scan",
                    json!({ "title": title, "screenshot": false, "max_elements": 80 }),
                    true,
                    args,
                ));
            }
            Err(error) => results.push(failed_result(
                "explorer_window",
                "dab_find_window",
                &error.to_string(),
            )),
        },
        Err(error) => results.push(skipped_result(
            "explorer",
            "explorer.exe",
            &error.to_string(),
        )),
    }
}

fn run_notepad_case(args: &Args, results: &mut Vec<Value>, children: &mut Vec<Child>) {
    let name = format!("dab-notepad-{}.txt", unique_id());
    let path = std::env::temp_dir().join(&name);
    let _ = fs::write(&path, "DAB notepad smoke");
    match Command::new("notepad.exe")
        .arg(&path)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
    {
        Ok(child) => {
            children.push(child);
            match wait_for_window(&name, Duration::from_secs(args.timeout_seconds)) {
                Ok(window) => {
                    results.push(pass_result("notepad_window", "dab_find_window", window));
                    results.push(run_case(
                        "notepad_send_shortcut",
                        "dab_send_keys",
                        json!({ "title": name, "keys": "^{END}" }),
                        true,
                        args,
                    ));
                }
                Err(error) => results.push(failed_result(
                    "notepad_window",
                    "dab_find_window",
                    &error.to_string(),
                )),
            }
        }
        Err(error) => results.push(skipped_result("notepad", "notepad.exe", &error.to_string())),
    }
}

fn run_calculator_case(args: &Args, results: &mut Vec<Value>, children: &mut Vec<Child>) {
    match Command::new("calc.exe")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
    {
        Ok(child) => {
            children.push(child);
            match wait_for_any_window(
                &[
                    json!({ "title": "Calculator" }),
                    json!({ "title": "Калькулятор" }),
                    json!({ "process": "ApplicationFrameHost" }),
                ],
                Duration::from_secs(args.timeout_seconds),
            ) {
                Ok(window) => {
                    let hwnd = window
                        .get("hwnd")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_string();
                    results.push(pass_result("calculator_window", "dab_find_window", window));
                    results.push(run_case(
                        "calculator_element_map",
                        "dab_element_map",
                        json!({ "hwnd": hwnd, "max_elements": 80 }),
                        true,
                        args,
                    ));
                    results.push(run_case(
                        "calculator_click_one",
                        "dab_smart_click",
                        json!({ "hwnd": hwnd, "text": "num1Button" }),
                        true,
                        args,
                    ));
                }
                Err(error) => results.push(failed_result(
                    "calculator_window",
                    "dab_find_window",
                    &error.to_string(),
                )),
            }
        }
        Err(error) => results.push(skipped_result("calculator", "calc.exe", &error.to_string())),
    }
}

fn run_paint_case(args: &Args, results: &mut Vec<Value>, children: &mut Vec<Child>) {
    let file_stem = format!("dab-paint-{}", unique_id());
    let image_path = std::env::temp_dir().join(format!("{file_stem}.png"));
    if let Err(error) = create_blank_png(&image_path, 900, 600) {
        results.push(failed_result(
            "paint_fixture_created",
            "image",
            &error.to_string(),
        ));
        return;
    }
    match Command::new("mspaint.exe")
        .arg(&image_path)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
    {
        Ok(child) => {
            children.push(child);
            match wait_for_window(&file_stem, Duration::from_secs(args.timeout_seconds)) {
                Ok(window) => {
                    let rect = window.get("rect").unwrap_or(&Value::Null);
                    let window_x = rect.get("x").and_then(Value::as_i64).unwrap_or(0) as i32;
                    let window_y = rect.get("y").and_then(Value::as_i64).unwrap_or(0) as i32;
                    let window_width =
                        rect.get("width").and_then(Value::as_i64).unwrap_or(1200) as i32;
                    let window_height =
                        rect.get("height").and_then(Value::as_i64).unwrap_or(800) as i32;
                    let canvas_left = window_x + (window_width / 4);
                    let canvas_top = window_y + (window_height / 3);
                    let canvas_width = (window_width / 2).max(320);
                    let canvas_height = (window_height / 3).max(220);
                    let before_path =
                        screenshot_path("paint-before", json!({ "title": file_stem }), args);
                    results.push(pass_result("paint_window", "dab_find_window", window));
                    match before_path {
                        Ok(before_path) => {
                            let stroke_specs = [
                                (
                                    canvas_left + 30,
                                    canvas_top + 50,
                                    canvas_left + canvas_width - 40,
                                    canvas_top + 90,
                                ),
                                (
                                    canvas_left + 50,
                                    canvas_top + 145,
                                    canvas_left + canvas_width - 80,
                                    canvas_top + 210,
                                ),
                                (
                                    canvas_left + 120,
                                    canvas_top + 30,
                                    canvas_left + 180,
                                    canvas_top + canvas_height - 20,
                                ),
                            ];
                            for (index, (x, y, end_x, end_y)) in
                                stroke_specs.into_iter().enumerate()
                            {
                                results.push(run_case(
                                    &format!("paint_draw_stroke_{}", index + 1),
                                    "dab_drag",
                                    json!({
                                        "title": file_stem,
                                        "x": x,
                                        "y": y,
                                        "end_x": end_x,
                                        "end_y": end_y,
                                        "duration_ms": 300,
                                        "steps": 18
                                    }),
                                    true,
                                    args,
                                ));
                            }
                            thread::sleep(Duration::from_millis(500));
                            match screenshot_path(
                                "paint-after",
                                json!({ "title": file_stem }),
                                args,
                            ) {
                                Ok(after_path) => {
                                    let crop = Crop {
                                        x: ((canvas_left - window_x - 10).max(0)) as u32,
                                        y: ((canvas_top - window_y - 10).max(0)) as u32,
                                        width: (canvas_width + 20) as u32,
                                        height: (canvas_height + 20) as u32,
                                    };
                                    match image_diff(&before_path, &after_path, crop, 35) {
                                        Ok(metrics) => {
                                            let changed = metrics
                                                .get("changed_pixels")
                                                .and_then(Value::as_u64)
                                                .unwrap_or(0);
                                            if changed >= 250 {
                                                results.push(json!({
                                                    "case": "paint_draw_pixel_diff",
                                                    "tool": "dab_drag+dab_screenshot",
                                                    "status": "passed",
                                                    "output": metrics,
                                                }));
                                            } else {
                                                results.push(json!({
                                                    "case": "paint_draw_pixel_diff",
                                                    "tool": "dab_drag+dab_screenshot",
                                                    "status": "failed",
                                                    "error": format!("drawing area changed only {changed} pixels"),
                                                    "output": metrics,
                                                }));
                                            }
                                        }
                                        Err(error) => results.push(failed_result(
                                            "paint_draw_pixel_diff",
                                            "image_diff",
                                            &error.to_string(),
                                        )),
                                    }
                                }
                                Err(error) => results.push(failed_result(
                                    "paint_after_screenshot",
                                    "dab_screenshot",
                                    &error.to_string(),
                                )),
                            }
                        }
                        Err(error) => results.push(failed_result(
                            "paint_before_screenshot",
                            "dab_screenshot",
                            &error.to_string(),
                        )),
                    }
                }
                Err(error) => results.push(failed_result(
                    "paint_window",
                    "dab_find_window",
                    &error.to_string(),
                )),
            }
        }
        Err(error) => results.push(skipped_result("paint", "mspaint.exe", &error.to_string())),
    }
}

fn run_terminal_case(args: &Args, results: &mut Vec<Value>) {
    let Some(wt) = command_path("wt.exe").or_else(|| command_path("wt")) else {
        results.push(skipped_result(
            "terminal_tabs",
            "wt.exe",
            "Windows Terminal not found on PATH",
        ));
        return;
    };
    let title = format!("DAB Terminal {}", unique_id());
    let script = format!(
        "$Host.UI.RawUI.WindowTitle = '{}'; Write-Host '{}'; Start-Sleep -Seconds 120",
        escape_ps_single(&title),
        escape_ps_single(&title)
    );
    let spawn = Command::new(wt)
        .args([
            "-w",
            "new",
            "new-tab",
            "--title",
            &title,
            "--suppressApplicationTitle",
            "powershell",
            "-NoExit",
            "-Command",
            &script,
        ])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
    match spawn {
        Ok(_) => match wait_for_terminal_tab(&title, Duration::from_secs(args.timeout_seconds)) {
            Ok(window) => {
                let hwnd = window
                    .get("hwnd")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string();
                results.push(pass_result("terminal_window", "dab_terminal_tabs", window));
                results.push(run_case(
                    "terminal_tabs",
                    "dab_terminal_tabs",
                    json!({ "hwnd": hwnd, "max_elements": 300 }),
                    true,
                    args,
                ));
                results.push(run_case(
                    "terminal_focus",
                    "dab_terminal_focus",
                    json!({ "hwnd": hwnd, "tab_title": title }),
                    true,
                    args,
                ));
                results.push(run_case(
                    "codex_cli_submit_alias",
                    "dab_navigate",
                    json!({ "hwnd": hwnd, "destination": "codex_submit" }),
                    true,
                    args,
                ));
            }
            Err(error) => results.push(failed_result(
                "terminal_window",
                "dab_find_window",
                &error.to_string(),
            )),
        },
        Err(error) => results.push(skipped_result("terminal", "wt.exe", &error.to_string())),
    }
}

fn run_editor_case(
    name: &str,
    command: &str,
    process: &str,
    args: &Args,
    results: &mut Vec<Value>,
    children: &mut Vec<Child>,
) {
    let Some(command_path) = command_path(command) else {
        results.push(skipped_result(name, command, "command not found"));
        return;
    };
    let dir =
        std::env::temp_dir().join(format!("dab-{}-{}", command.replace('+', "p"), unique_id()));
    let _ = fs::create_dir_all(&dir);
    match Command::new(command_path)
        .arg(&dir)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
    {
        Ok(child) => {
            children.push(child);
            match wait_for_process(process, Duration::from_secs(args.timeout_seconds)) {
                Ok(window) => {
                    results.push(pass_result(
                        &format!("{name}_window"),
                        "dab_find_window",
                        window,
                    ));
                    results.push(run_case(
                        &format!("{name}_command_palette"),
                        "dab_navigate",
                        json!({ "process": process, "destination": "command_palette" }),
                        true,
                        args,
                    ));
                    results.push(run_case(
                        &format!("{name}_escape"),
                        "dab_navigate",
                        json!({ "process": process, "destination": "escape" }),
                        true,
                        args,
                    ));
                }
                Err(error) => {
                    results.push(failed_result(
                        &format!("{name}_window"),
                        "dab_find_window",
                        &error.to_string(),
                    ));
                }
            }
        }
        Err(error) => results.push(skipped_result(name, command, &error.to_string())),
    }
}

fn run_browser_case(args: &Args, results: &mut Vec<Value>) {
    let Some(browser) = first_existing_command(&["msedge.exe", "chrome.exe"]) else {
        results.push(skipped_result(
            "browser_matrix_wikipedia",
            "msedge/chrome",
            "browser command not found",
        ));
        return;
    };
    match Command::new(browser)
        .args(["--new-window", "https://en.wikipedia.org/wiki/The_Matrix"])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
    {
        Ok(_) => {
            match wait_for_window("The Matrix", Duration::from_secs(args.timeout_seconds + 10)) {
                Ok(window) => {
                    results.push(pass_result(
                        "browser_matrix_wikipedia",
                        "dab_find_window",
                        window,
                    ));
                    results.push(run_case(
                        "browser_address_bar",
                        "dab_navigate",
                        json!({ "title": "The Matrix", "destination": "address_bar" }),
                        true,
                        args,
                    ));
                    results.push(run_case(
                        "browser_escape",
                        "dab_navigate",
                        json!({ "title": "The Matrix", "destination": "escape" }),
                        true,
                        args,
                    ));
                }
                Err(error) => results.push(failed_result(
                    "browser_matrix_wikipedia",
                    "dab_find_window",
                    &error.to_string(),
                )),
            }
        }
        Err(error) => results.push(skipped_result(
            "browser_matrix_wikipedia",
            "browser",
            &error.to_string(),
        )),
    }
}

fn run_youtube_case(args: &Args, results: &mut Vec<Value>) {
    let Some(browser) = first_existing_command(&["msedge.exe", "chrome.exe"]) else {
        results.push(skipped_result(
            "youtube_space_oddity",
            "msedge/chrome",
            "browser command not found",
        ));
        return;
    };
    match Command::new(browser)
        .args([
            "--new-window",
            "--mute-audio",
            "--autoplay-policy=no-user-gesture-required",
            "https://www.youtube.com/watch?v=iYYRH4apXDo&autoplay=1&mute=1",
        ])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
    {
        Ok(_) => match wait_for_window(
            "Space Oddity",
            Duration::from_secs(args.timeout_seconds + 10),
        ) {
            Ok(window) => {
                let rect = window.get("rect").unwrap_or(&Value::Null);
                let window_x = rect.get("x").and_then(Value::as_i64).unwrap_or(0) as i32;
                let window_y = rect.get("y").and_then(Value::as_i64).unwrap_or(0) as i32;
                let window_width = rect.get("width").and_then(Value::as_i64).unwrap_or(1400) as i32;
                let window_height =
                    rect.get("height").and_then(Value::as_i64).unwrap_or(900) as i32;
                let video_crop = Crop {
                    x: 70,
                    y: 150,
                    width: ((window_width as f32) * 0.62).round().max(480.0) as u32,
                    height: ((window_height as f32) * 0.52).round().max(270.0) as u32,
                };
                results.push(pass_result(
                    "youtube_space_oddity",
                    "dab_find_window",
                    window,
                ));
                match probe_youtube_playback(window_x, window_y, video_crop, "Space Oddity", args) {
                    Ok(metrics) => {
                        let changed = metrics
                            .get("changed_pixels")
                            .and_then(Value::as_u64)
                            .unwrap_or(0);
                        if changed >= 1_500 {
                            results.push(json!({
                                "case": "youtube_space_oddity_playback",
                                "tool": "dab_screenshot+dab_click",
                                "status": "passed",
                                "output": metrics,
                            }));
                        } else {
                            results.push(json!({
                                "case": "youtube_space_oddity_playback",
                                "tool": "dab_screenshot+dab_click",
                                "status": "failed",
                                "error": format!("video crop changed only {changed} pixels"),
                                "output": metrics,
                            }));
                        }
                    }
                    Err(error) => results.push(failed_result(
                        "youtube_space_oddity_playback",
                        "dab_screenshot+dab_click",
                        &error.to_string(),
                    )),
                }
            }
            Err(error) => results.push(failed_result(
                "youtube_space_oddity",
                "dab_find_window",
                &error.to_string(),
            )),
        },
        Err(error) => results.push(skipped_result(
            "youtube_space_oddity",
            "browser",
            &error.to_string(),
        )),
    }
}

fn start_controlled_window(title: &str) -> Result<Child> {
    let escaped_title = escape_ps_single(title);
    let script = format!(
        r#"
Add-Type -AssemblyName System.Windows.Forms
Add-Type -AssemblyName System.Drawing
$form = New-Object System.Windows.Forms.Form
$form.Text = '{escaped_title}'
$form.Width = 700
$form.Height = 430
$label = New-Object System.Windows.Forms.Label
$label.Text = 'Codex DAB controlled smoke window'
$label.AutoSize = $true
$label.Location = New-Object System.Drawing.Point(20, 20)
$checkbox = New-Object System.Windows.Forms.CheckBox
$checkbox.Text = 'Enable logs'
$checkbox.Name = 'EnableLogs'
$checkbox.AccessibleName = 'Enable logs'
$checkbox.AutoSize = $true
$checkbox.Location = New-Object System.Drawing.Point(20, 58)
$nameLabel = New-Object System.Windows.Forms.Label
$nameLabel.Text = 'Name'
$nameLabel.AutoSize = $true
$nameLabel.Location = New-Object System.Drawing.Point(20, 101)
$text = New-Object System.Windows.Forms.TextBox
$text.Name = 'SmokeInput'
$text.AccessibleName = 'Name'
$text.Text = 'ready'
$text.Width = 360
$text.Location = New-Object System.Drawing.Point(100, 96)
$modeLabel = New-Object System.Windows.Forms.Label
$modeLabel.Text = 'Mode'
$modeLabel.AutoSize = $true
$modeLabel.Location = New-Object System.Drawing.Point(20, 147)
$combo = New-Object System.Windows.Forms.ComboBox
$combo.Name = 'SemanticMode'
$combo.AccessibleName = 'Mode'
$combo.Width = 220
$combo.Location = New-Object System.Drawing.Point(100, 142)
[void]$combo.Items.Add('Automatic')
[void]$combo.Items.Add('Manual')
[void]$combo.Items.Add('Safe')
$combo.Text = 'Automatic'
$button = New-Object System.Windows.Forms.Button
$button.Text = 'Apply'
$button.Name = 'ApplyButton'
$button.AccessibleName = 'Apply'
$button.Width = 100
$button.Location = New-Object System.Drawing.Point(100, 190)
$okButton = New-Object System.Windows.Forms.Button
$okButton.Text = 'OK'
$okButton.Name = 'SmokeOk'
$okButton.AccessibleName = 'OK'
$okButton.Width = 100
$okButton.Location = New-Object System.Drawing.Point(215, 190)
$form.Controls.Add($label)
$form.Controls.Add($checkbox)
$form.Controls.Add($nameLabel)
$form.Controls.Add($text)
$form.Controls.Add($modeLabel)
$form.Controls.Add($combo)
$form.Controls.Add($button)
$form.Controls.Add($okButton)
[System.Windows.Forms.Application]::Run($form)
"#
    );
    Command::new("powershell.exe")
        .args([
            "-Sta",
            "-NoLogo",
            "-NoProfile",
            "-ExecutionPolicy",
            "Bypass",
            "-Command",
            &script,
        ])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .context("failed to start controlled WinForms smoke window")
}

fn run_case(case_name: &str, tool_name: &str, input: Value, expect_ok: bool, args: &Args) -> Value {
    match run_tool_value(tool_name, &input, args) {
        Ok(value) => match validate_canary(tool_name, &value, expect_ok) {
            Ok(()) => json!({
                "case": case_name,
                "tool": tool_name,
                "status": "passed",
                "output": compact_value(value),
            }),
            Err(error) => json!({
                "case": case_name,
                "tool": tool_name,
                "status": "failed",
                "error": error.to_string(),
                "output": compact_value(value),
            }),
        },
        Err(error) => json!({
            "case": case_name,
            "tool": tool_name,
            "status": "failed",
            "error": error.to_string(),
        }),
    }
}

fn run_tool_value(tool_name: &str, input: &Value, args: &Args) -> Result<Value> {
    if is_semantic_tool(tool_name) {
        run_semantic_tool(tool_name, input, args)
    } else {
        run_bridge_value(tool_name, input, Duration::from_secs(args.timeout_seconds))
    }
}

fn is_semantic_tool(tool_name: &str) -> bool {
    matches!(
        tool_name,
        "dab_locate_visual" | "dab_element_map" | "dab_smart_click" | "dab_select_dropdown"
    )
}

fn run_semantic_tool(tool_name: &str, input: &Value, args: &Args) -> Result<Value> {
    match tool_name {
        "dab_locate_visual" => run_semantic_locate_visual(input, args),
        "dab_element_map" => run_semantic_element_map(input, args),
        "dab_smart_click" => run_semantic_smart_click(input, args),
        "dab_select_dropdown" => run_semantic_select_dropdown(input, args),
        other => bail!("unsupported semantic DAB tool {other}"),
    }
}

struct SemanticSource {
    image: image::DynamicImage,
    window: Option<Value>,
    source: Value,
    screen_offset: Option<Point>,
    screenshot_ms: Option<f64>,
    uia_elements: Vec<Value>,
    uia_ms: Option<f64>,
}

fn run_semantic_locate_visual(input: &Value, args: &Args) -> Result<Value> {
    let total_started = Instant::now();
    let source = load_semantic_source(input, args, false)?;
    let kind = input
        .get("kind")
        .and_then(Value::as_str)
        .unwrap_or(args.kind.as_str());
    let max_count = semantic_max_candidates(input, args);
    let roi = dab_semantic::parse_roi(
        input
            .get("roi")
            .and_then(Value::as_str)
            .or(args.roi.as_deref()),
    );
    let mut map = dab_semantic::locate_visual_controls(
        &source.image,
        kind,
        max_count,
        roi,
        source.screen_offset,
    );
    let mut timing = map.timing_ms.clone();
    if let Some(ms) = source.screenshot_ms {
        timing.insert("screenshot".to_string(), ms);
    }
    timing.insert("total".to_string(), elapsed_ms(total_started));
    map.timing_ms = timing;
    let controls = serde_json::to_value(&map.controls)?;
    Ok(json!({
        "ok": true,
        "kind": dab_semantic::normalize_kind(kind),
        "source": source.source,
        "window": source.window,
        "coordinate_space": if source.screen_offset.is_some() { "window" } else { "image" },
        "size": { "width": source.image.width(), "height": source.image.height() },
        "timing_ms": map.timing_ms,
        "candidate_count": map.controls.len(),
        "candidates": controls,
    }))
}

fn run_semantic_element_map(input: &Value, args: &Args) -> Result<Value> {
    let total_started = Instant::now();
    let source = load_semantic_source(input, args, true)?;
    let kind = input
        .get("kind")
        .and_then(Value::as_str)
        .unwrap_or(args.kind.as_str());
    let max_count = semantic_max_candidates(input, args);
    let roi = dab_semantic::parse_roi(
        input
            .get("roi")
            .and_then(Value::as_str)
            .or(args.roi.as_deref()),
    );
    let text_elements =
        dab_semantic::text_elements_from_uia(&source.uia_elements, source.screen_offset);
    let uia_controls = dab_semantic::controls_from_uia(&source.uia_elements, source.screen_offset);
    let mut map = dab_semantic::build_semantic_map(
        &source.image,
        kind,
        max_count,
        roi,
        text_elements,
        uia_controls,
        source.screen_offset,
    );
    let mut timing = map.timing_ms.clone();
    if let Some(ms) = source.screenshot_ms {
        timing.insert("screenshot".to_string(), ms);
    }
    if let Some(ms) = source.uia_ms {
        timing.insert("uia".to_string(), ms);
    }
    timing.insert("total".to_string(), elapsed_ms(total_started));
    map.timing_ms = timing;
    let controls = serde_json::to_value(&map.controls)?;
    Ok(json!({
        "ok": true,
        "kind": dab_semantic::normalize_kind(kind),
        "source": source.source,
        "window": source.window,
        "coordinate_space": if source.screen_offset.is_some() { "window" } else { "image" },
        "size": { "width": source.image.width(), "height": source.image.height() },
        "timing_ms": map.timing_ms,
        "text_element_count": map.text_elements.len(),
        "control_count": map.controls.len(),
        "controls": controls.clone(),
        "elements": controls,
    }))
}

fn run_semantic_smart_click(input: &Value, args: &Args) -> Result<Value> {
    let text = input
        .get("text")
        .and_then(Value::as_str)
        .or_else(|| input.get("label").and_then(Value::as_str))
        .unwrap_or_default();
    let mut map_input = input.as_object().cloned().unwrap_or_default();
    map_input
        .entry("max_elements".to_string())
        .or_insert_with(|| json!(120));
    let map = run_semantic_element_map(&Value::Object(map_input), args)?;
    validate_canary("dab_element_map", &map, true)?;
    let controls = map
        .get("controls")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let semantic_controls = serde_json::from_value::<Vec<dab_semantic::SemanticControl>>(
        Value::Array(controls.clone()),
    )?;
    let occurrence = input
        .get("occurrence")
        .and_then(Value::as_u64)
        .unwrap_or(args.occurrence as u64) as usize;
    let Some(control) = dab_semantic::find_control(&semantic_controls, text, occurrence, None)
    else {
        return Ok(json!({
            "ok": false,
            "error": "no semantic control matched",
            "available_controls": controls.into_iter().take(30).collect::<Vec<_>>(),
        }));
    };
    let (hwnd, click) = semantic_click_target(input, &map, control)?;
    let click_value = run_bridge_value(
        "dab_click",
        &json!({ "hwnd": hwnd, "x": click.x, "y": click.y }),
        Duration::from_secs(args.timeout_seconds),
    )?;
    validate_canary("dab_click", &click_value, true)?;
    Ok(json!({
        "ok": true,
        "window": map.get("window").cloned().unwrap_or(Value::Null),
        "matched": control,
        "clicked": { "x": click.x, "y": click.y, "mode": "semantic" },
        "click_result": compact_value(click_value),
    }))
}

fn run_semantic_select_dropdown(input: &Value, args: &Args) -> Result<Value> {
    let value = input
        .get("value")
        .and_then(Value::as_str)
        .filter(|value| !value.trim().is_empty());
    let index = input.get("index").and_then(Value::as_i64);
    if value.is_some() == index.is_some() {
        return Ok(json!({
            "ok": false,
            "error": "provide exactly one of value or index for dab_select_dropdown",
        }));
    }
    if let Some(index) = index
        && index < 0
    {
        return Ok(json!({
            "ok": false,
            "error": "index must be >= 0 for dab_select_dropdown",
        }));
    }

    let label = input
        .get("label")
        .and_then(Value::as_str)
        .or_else(|| input.get("text").and_then(Value::as_str))
        .unwrap_or_default();
    let mut map_input = input.as_object().cloned().unwrap_or_default();
    map_input.insert("kind".to_string(), json!("dropdown"));
    map_input
        .entry("max_elements".to_string())
        .or_insert_with(|| json!(120));
    let map = run_semantic_element_map(&Value::Object(map_input), args)?;
    validate_canary("dab_element_map", &map, true)?;
    let controls = map
        .get("controls")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let semantic_controls = serde_json::from_value::<Vec<dab_semantic::SemanticControl>>(
        Value::Array(controls.clone()),
    )?;
    let occurrence = input
        .get("occurrence")
        .and_then(Value::as_u64)
        .unwrap_or(args.occurrence as u64) as usize;
    let Some(control) =
        dab_semantic::find_control(&semantic_controls, label, occurrence, Some("dropdown"))
    else {
        return Ok(json!({
            "ok": false,
            "error": "no semantic dropdown matched",
            "available_controls": controls.into_iter().take(30).collect::<Vec<_>>(),
        }));
    };
    let (hwnd, click) = semantic_click_target(input, &map, control)?;
    let click_value = run_bridge_value(
        "dab_click",
        &json!({ "hwnd": hwnd, "x": click.x, "y": click.y }),
        Duration::from_secs(args.timeout_seconds),
    )?;
    validate_canary("dab_click", &click_value, true)?;
    let keys = if let Some(value) = value {
        format!("%{{DOWN}}{}{{ENTER}}", sendkeys_text(value))
    } else {
        let mut keys = "%{DOWN}{HOME}".to_string();
        for _ in 0..index.unwrap_or(0) {
            keys.push_str("{DOWN}");
        }
        keys.push_str("{ENTER}");
        keys
    };
    let key_value = run_bridge_value(
        "dab_send_keys",
        &json!({ "hwnd": hwnd, "keys": keys }),
        Duration::from_secs(args.timeout_seconds),
    )?;
    validate_canary("dab_send_keys", &key_value, true)?;
    Ok(json!({
        "ok": true,
        "window": map.get("window").cloned().unwrap_or(Value::Null),
        "matched": control,
        "clicked": { "x": click.x, "y": click.y, "mode": "semantic_dropdown" },
        "selection": {
            "label": label,
            "value": value,
            "index": index,
        },
        "click_result": compact_value(click_value),
        "keys_result": compact_value(key_value),
    }))
}

fn load_semantic_source(input: &Value, args: &Args, include_uia: bool) -> Result<SemanticSource> {
    if let Some(source_path) = input
        .get("source_path")
        .and_then(Value::as_str)
        .or(args.source_path.as_deref())
        .filter(|value| !value.trim().is_empty())
    {
        let path = PathBuf::from(source_path);
        let image = image::ImageReader::open(&path)
            .with_context(|| format!("failed to open source image {}", path.display()))?
            .decode()
            .with_context(|| format!("failed to decode source image {}", path.display()))?;
        return Ok(SemanticSource {
            image,
            window: None,
            source: json!({ "type": "image", "path": path.display().to_string() }),
            screen_offset: None,
            screenshot_ms: None,
            uia_elements: Vec::new(),
            uia_ms: None,
        });
    }

    let mut screenshot_input = input.as_object().cloned().unwrap_or_default();
    screenshot_input.insert("embed_image".to_string(), json!(false));
    let screenshot_started = Instant::now();
    let screenshot = run_bridge_value(
        "dab_screenshot",
        &Value::Object(screenshot_input),
        Duration::from_secs(args.timeout_seconds.max(45)),
    )?;
    validate_canary("dab_screenshot", &screenshot, true)?;
    let screenshot_ms = elapsed_ms(screenshot_started);
    let path = screenshot
        .get("screenshot")
        .and_then(|screenshot| screenshot.get("path"))
        .and_then(Value::as_str)
        .map(PathBuf::from)
        .context("semantic DAB screenshot did not include a path")?;
    let image = image::ImageReader::open(&path)
        .with_context(|| format!("failed to open screenshot {}", path.display()))?
        .decode()
        .with_context(|| format!("failed to decode screenshot {}", path.display()))?;
    let window = screenshot.get("window").cloned();
    let screen_offset = window.as_ref().and_then(window_screen_offset);
    let source = json!({
        "type": "window_capture",
        "path": path.display().to_string(),
        "coordinate_space": "window",
    });

    let (uia_elements, uia_ms) = if include_uia {
        let uia_started = Instant::now();
        let mut map_input = input.as_object().cloned().unwrap_or_default();
        if !map_input.contains_key("max_elements") {
            map_input.insert(
                "max_elements".to_string(),
                json!(semantic_max_candidates(input, args).max(80)),
            );
        }
        let uia = run_bridge_value(
            "dab_element_map",
            &Value::Object(map_input),
            Duration::from_secs(args.timeout_seconds.max(30)),
        )?;
        let elements = uia
            .get("elements")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        (elements, Some(elapsed_ms(uia_started)))
    } else {
        (Vec::new(), None)
    };

    Ok(SemanticSource {
        image,
        window,
        source,
        screen_offset,
        screenshot_ms: Some(screenshot_ms),
        uia_elements,
        uia_ms,
    })
}

fn semantic_click_target(
    input: &Value,
    map: &Value,
    control: &dab_semantic::SemanticControl,
) -> Result<(String, Point)> {
    let hwnd = input
        .get("hwnd")
        .and_then(Value::as_str)
        .map(str::to_string)
        .or_else(|| {
            map.get("window")
                .and_then(|window| window.get("hwnd"))
                .and_then(Value::as_str)
                .map(str::to_string)
        })
        .context("semantic control click needs an hwnd-backed window source")?;
    let click = control
        .screen_click_point
        .or_else(|| {
            map.get("window")
                .and_then(window_screen_offset)
                .map(|offset| Point {
                    x: control.click_point.x + offset.x,
                    y: control.click_point.y + offset.y,
                })
        })
        .context("semantic control did not include a screen click point")?;
    Ok((hwnd, click))
}

fn semantic_max_candidates(input: &Value, args: &Args) -> usize {
    let value = input
        .get("max_elements")
        .and_then(Value::as_u64)
        .or_else(|| input.get("limit").and_then(Value::as_u64))
        .unwrap_or(args.limit as u64);
    value.clamp(1, 200) as usize
}

fn window_screen_offset(window: &Value) -> Option<Point> {
    let rect = window.get("rect")?;
    Some(Point {
        x: rect.get("x").and_then(Value::as_i64)? as i32,
        y: rect.get("y").and_then(Value::as_i64)? as i32,
    })
}

fn semantic_output_has_control(value: &Value, kind: &str, label: &str) -> bool {
    let needle = label.to_ascii_lowercase();
    value
        .get("controls")
        .and_then(Value::as_array)
        .is_some_and(|controls| {
            controls.iter().any(|control| {
                control
                    .get("kind")
                    .and_then(Value::as_str)
                    .is_some_and(|candidate| dab_semantic::normalize_kind(candidate) == kind)
                    && control
                        .get("name")
                        .and_then(Value::as_str)
                        .map(str::to_ascii_lowercase)
                        .is_some_and(|name| name.contains(&needle))
            })
        })
}

fn sendkeys_text(value: &str) -> String {
    value
        .chars()
        .map(|ch| match ch {
            '+' | '^' | '%' | '~' | '(' | ')' | '[' | ']' | '{' | '}' => format!("{{{ch}}}"),
            _ => ch.to_string(),
        })
        .collect::<Vec<_>>()
        .join("")
}

fn elapsed_ms(started: Instant) -> f64 {
    let ms = started.elapsed().as_secs_f64() * 1000.0;
    (ms * 1000.0).round() / 1000.0
}

fn screenshot_path(case_name: &str, input: Value, args: &Args) -> Result<PathBuf> {
    let dir = PathBuf::from("reports").join("dab-screens");
    fs::create_dir_all(&dir)?;
    let path = dir.join(format!("{case_name}-{}.png", unique_id()));
    let mut map = input.as_object().cloned().unwrap_or_default();
    map.insert("path".to_string(), json!(path));
    map.insert("embed_image".to_string(), json!(false));
    let value = run_bridge_value(
        "dab_screenshot",
        &Value::Object(map),
        Duration::from_secs(args.timeout_seconds.max(45)),
    )?;
    validate_canary("dab_screenshot", &value, true)?;
    let reported = value
        .get("screenshot")
        .and_then(|screenshot| screenshot.get("path"))
        .and_then(Value::as_str)
        .map(PathBuf::from)
        .unwrap_or(path);
    Ok(reported)
}

fn create_blank_png(path: &PathBuf, width: u32, height: u32) -> Result<()> {
    let image = image::RgbaImage::from_pixel(width, height, image::Rgba([255, 255, 255, 255]));
    image
        .save(path)
        .with_context(|| format!("failed to save blank PNG {}", path.display()))
}

fn image_diff(
    before_path: &PathBuf,
    after_path: &PathBuf,
    crop: Crop,
    threshold: u32,
) -> Result<Value> {
    let before = image::ImageReader::open(before_path)
        .with_context(|| format!("failed to open {}", before_path.display()))?
        .decode()
        .with_context(|| format!("failed to decode {}", before_path.display()))?
        .to_rgba8();
    let after = image::ImageReader::open(after_path)
        .with_context(|| format!("failed to open {}", after_path.display()))?
        .decode()
        .with_context(|| format!("failed to decode {}", after_path.display()))?
        .to_rgba8();
    let width = before.width().min(after.width());
    let height = before.height().min(after.height());
    let x0 = crop.x.min(width);
    let y0 = crop.y.min(height);
    let x1 = x0.saturating_add(crop.width).min(width);
    let y1 = y0.saturating_add(crop.height).min(height);
    if x1 <= x0 || y1 <= y0 {
        bail!("empty image diff crop: {crop:?} against {width}x{height}");
    }

    let mut sampled_pixels = 0_u64;
    let mut changed_pixels = 0_u64;
    let mut total_delta = 0_u64;
    let mut max_delta = 0_u32;
    for y in y0..y1 {
        for x in x0..x1 {
            sampled_pixels += 1;
            let a = before.get_pixel(x, y).0;
            let b = after.get_pixel(x, y).0;
            let delta = (i32::from(a[0]) - i32::from(b[0])).unsigned_abs()
                + (i32::from(a[1]) - i32::from(b[1])).unsigned_abs()
                + (i32::from(a[2]) - i32::from(b[2])).unsigned_abs();
            total_delta += u64::from(delta);
            max_delta = max_delta.max(delta);
            if delta >= threshold {
                changed_pixels += 1;
            }
        }
    }
    let changed_ratio = changed_pixels as f64 / sampled_pixels as f64;
    Ok(json!({
        "before_path": before_path,
        "after_path": after_path,
        "crop": {
            "x": x0,
            "y": y0,
            "width": x1 - x0,
            "height": y1 - y0,
        },
        "threshold": threshold,
        "sampled_pixels": sampled_pixels,
        "changed_pixels": changed_pixels,
        "changed_ratio": changed_ratio,
        "total_delta": total_delta,
        "max_delta": max_delta,
    }))
}

fn probe_youtube_playback(
    window_x: i32,
    window_y: i32,
    video_crop: Crop,
    title: &str,
    args: &Args,
) -> Result<Value> {
    thread::sleep(Duration::from_secs(4));
    let before = screenshot_path("youtube-before", json!({ "title": title }), args)?;
    thread::sleep(Duration::from_secs(4));
    let after = screenshot_path("youtube-after", json!({ "title": title }), args)?;
    let mut autoplay_metrics = image_diff(&before, &after, video_crop, 24)?;
    if autoplay_metrics
        .get("changed_pixels")
        .and_then(Value::as_u64)
        .unwrap_or(0)
        >= 1_500
    {
        if let Some(map) = autoplay_metrics.as_object_mut() {
            map.insert("attempt".to_string(), json!("autoplay_muted"));
        }
        return Ok(autoplay_metrics);
    }

    let click_x = window_x + video_crop.x as i32 + (video_crop.width as i32 / 2);
    let click_y = window_y + video_crop.y as i32 + (video_crop.height as i32 / 2);
    let click = run_bridge_value(
        "dab_click",
        &json!({ "title": title, "x": click_x, "y": click_y }),
        Duration::from_secs(args.timeout_seconds),
    )?;
    validate_canary("dab_click", &click, true)?;
    thread::sleep(Duration::from_secs(2));
    let after_click = screenshot_path("youtube-after-click", json!({ "title": title }), args)?;
    thread::sleep(Duration::from_secs(4));
    let after_wait = screenshot_path("youtube-after-wait", json!({ "title": title }), args)?;
    let mut click_metrics = image_diff(&after_click, &after_wait, video_crop, 24)?;
    if let Some(map) = click_metrics.as_object_mut() {
        map.insert("attempt".to_string(), json!("after_center_click"));
        map.insert("click".to_string(), json!({ "x": click_x, "y": click_y }));
        map.insert("autoplay_probe".to_string(), autoplay_metrics);
    }
    Ok(click_metrics)
}

fn run_bridge_value(tool_name: &str, input: &Value, timeout: Duration) -> Result<Value> {
    let output = run_bridge(tool_name, input, timeout)?;
    parse_bridge_output(tool_name, &output)
}

fn run_bridge(tool_name: &str, input: &Value, timeout: Duration) -> Result<BridgeOutput> {
    let input_json = serde_json::to_vec(input)?;
    let input_b64 = STANDARD.encode(input_json);
    let script_path = std::env::temp_dir().join(format!(
        "codex-dab-bridge-{}-{}.ps1",
        std::process::id(),
        unique_id()
    ));
    fs::write(&script_path, BRIDGE_SCRIPT)
        .with_context(|| format!("failed to write bridge script to {}", script_path.display()))?;

    let mut child = match Command::new("powershell.exe")
        .args([
            "-NoLogo",
            "-NoProfile",
            "-NonInteractive",
            "-ExecutionPolicy",
            "Bypass",
            "-File",
        ])
        .arg(&script_path)
        .env("CODEX_DAB_TOOL", tool_name)
        .env("CODEX_DAB_INPUT_B64", input_b64)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
    {
        Ok(child) => child,
        Err(error) => {
            let _ = fs::remove_file(&script_path);
            return Err(error).context("failed to start powershell.exe DAB bridge");
        }
    };

    let started_at = Instant::now();
    loop {
        if child.try_wait()?.is_some() {
            break;
        }
        if started_at.elapsed() >= timeout {
            let _ = child.kill();
            let _ = child.wait();
            let _ = fs::remove_file(&script_path);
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
    let _ = fs::remove_file(&script_path);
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
    match tool_name {
        "dab_find_window" => {
            if !value.get("windows").is_some_and(Value::is_array) {
                bail!("dab_find_window did not return a windows array: {value}");
            }
        }
        "dab_terminal_tabs" | "dab_terminal_focus" => {
            if !value.get("tabs").is_some_and(Value::is_array) {
                bail!("{tool_name} did not return a tabs array: {value}");
            }
        }
        "dab_locate_visual" => {
            if !value.get("candidates").is_some_and(Value::is_array) {
                bail!("dab_locate_visual did not return a candidates array: {value}");
            }
        }
        "dab_element_map" => {
            if !value.get("controls").is_some_and(Value::is_array)
                || !value.get("elements").is_some_and(Value::is_array)
            {
                bail!("dab_element_map did not return controls/elements arrays: {value}");
            }
        }
        "dab_smart_click" => {
            if !value.get("clicked").is_some_and(Value::is_object) {
                bail!("dab_smart_click did not return clicked metadata: {value}");
            }
        }
        "dab_select_dropdown" => {
            if !value.get("selection").is_some_and(Value::is_object) {
                bail!("dab_select_dropdown did not return selection metadata: {value}");
            }
        }
        _ => {}
    }
    Ok(())
}

fn wait_for_window(title: &str, timeout: Duration) -> Result<Value> {
    let started_at = Instant::now();
    let input = json!({ "title": title, "limit": 1 });
    loop {
        let probe_timeout = Duration::from_secs(timeout.as_secs().clamp(12, 20));
        let value = run_bridge_value("dab_find_window", &input, probe_timeout)?;
        if let Some(window) = value
            .get("windows")
            .and_then(Value::as_array)
            .and_then(|windows| windows.first())
        {
            return Ok(window.clone());
        }
        if started_at.elapsed() >= timeout {
            bail!("timed out waiting for window title containing `{title}`");
        }
        thread::sleep(Duration::from_millis(250));
    }
}

fn wait_for_process(process: &str, timeout: Duration) -> Result<Value> {
    let started_at = Instant::now();
    let input = json!({ "process": process, "limit": 1 });
    loop {
        let probe_timeout = Duration::from_secs(timeout.as_secs().clamp(12, 20));
        let value = run_bridge_value("dab_find_window", &input, probe_timeout)?;
        if let Some(window) = value
            .get("windows")
            .and_then(Value::as_array)
            .and_then(|windows| windows.first())
        {
            return Ok(window.clone());
        }
        if started_at.elapsed() >= timeout {
            bail!("timed out waiting for process containing `{process}`");
        }
        thread::sleep(Duration::from_millis(250));
    }
}

fn wait_for_terminal_tab(tab_text: &str, timeout: Duration) -> Result<Value> {
    let started_at = Instant::now();
    let input = json!({ "process": "WindowsTerminal", "max_elements": 300 });
    loop {
        let value = run_bridge_value("dab_terminal_tabs", &input, Duration::from_secs(12))?;
        let tabs_match = value
            .get("tabs")
            .and_then(Value::as_array)
            .is_some_and(|tabs| {
                tabs.iter().any(|tab| {
                    tab.get("name")
                        .and_then(Value::as_str)
                        .is_some_and(|name| name.contains(tab_text))
                })
            });
        let text_matches = value
            .get("text")
            .and_then(Value::as_str)
            .is_some_and(|text| text.contains(tab_text));
        if tabs_match || text_matches {
            return Ok(value);
        }
        if started_at.elapsed() >= timeout {
            bail!("timed out waiting for terminal tab containing `{tab_text}`");
        }
        thread::sleep(Duration::from_millis(300));
    }
}

fn wait_for_any_window(candidates: &[Value], timeout: Duration) -> Result<Value> {
    let started_at = Instant::now();
    loop {
        for input in candidates {
            let probe_timeout = Duration::from_secs(timeout.as_secs().clamp(12, 20));
            let value = run_bridge_value("dab_find_window", input, probe_timeout)?;
            if let Some(window) = value
                .get("windows")
                .and_then(Value::as_array)
                .and_then(|windows| windows.first())
            {
                return Ok(window.clone());
            }
        }
        if started_at.elapsed() >= timeout {
            bail!("timed out waiting for any candidate window: {candidates:?}");
        }
        thread::sleep(Duration::from_millis(250));
    }
}

fn centered_points(window: &Value) -> (i32, i32, i32, i32) {
    let rect = window.get("rect").unwrap_or(&Value::Null);
    let x = rect.get("x").and_then(Value::as_i64).unwrap_or(100) as i32;
    let y = rect.get("y").and_then(Value::as_i64).unwrap_or(100) as i32;
    let width = rect.get("width").and_then(Value::as_i64).unwrap_or(300) as i32;
    let height = rect.get("height").and_then(Value::as_i64).unwrap_or(200) as i32;
    let center_x = x + (width / 2);
    let center_y = y + (height / 2);
    (center_x, center_y, center_x + 40, center_y + 20)
}

fn compact_value(mut value: Value) -> Value {
    strip_images(&mut value);
    value
}

fn strip_images(value: &mut Value) {
    match value {
        Value::Object(map) => {
            map.remove("image_url");
            for value in map.values_mut() {
                strip_images(value);
            }
        }
        Value::Array(values) => {
            for value in values {
                strip_images(value);
            }
        }
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => {}
    }
}

fn case_passed(value: &Value) -> bool {
    value
        .get("status")
        .and_then(Value::as_str)
        .is_some_and(|status| status == "passed")
}

fn case_passed_or_skipped(value: &Value) -> bool {
    value
        .get("status")
        .and_then(Value::as_str)
        .is_some_and(|status| status == "passed" || status == "skipped")
}

fn suite_ok(values: &[Value]) -> bool {
    values
        .iter()
        .all(|value| value.get("ok").and_then(Value::as_bool) == Some(true))
}

fn pass_result(case_name: &str, tool_name: &str, output: Value) -> Value {
    json!({
        "case": case_name,
        "tool": tool_name,
        "status": "passed",
        "output": compact_value(output),
    })
}

fn failed_result(case_name: &str, tool_name: &str, error: &str) -> Value {
    json!({
        "case": case_name,
        "tool": tool_name,
        "status": "failed",
        "error": error,
    })
}

fn skipped_result(case_name: &str, tool_name: &str, reason: &str) -> Value {
    json!({
        "case": case_name,
        "tool": tool_name,
        "status": "skipped",
        "reason": reason,
    })
}

fn command_path(command: &str) -> Option<PathBuf> {
    if let Some(path) = common_command_paths(command)
        .into_iter()
        .find(|path| path.exists())
    {
        return Some(path);
    }

    if let Ok(where_output) = Command::new("where.exe")
        .arg(command)
        .stderr(Stdio::null())
        .output()
    {
        if where_output.status.success()
            && let Some(first) = String::from_utf8_lossy(&where_output.stdout)
                .lines()
                .map(str::trim)
                .find(|line| !line.is_empty())
        {
            return Some(PathBuf::from(first));
        }
    }

    None
}

fn common_command_paths(command: &str) -> Vec<PathBuf> {
    let program_files = std::env::var_os("ProgramFiles")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(r"C:\Program Files"));
    let program_files_x86 = std::env::var_os("ProgramFiles(x86)")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(r"C:\Program Files (x86)"));
    let local_app_data = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(r"C:\Users\Oleh\AppData\Local"));

    match command.to_ascii_lowercase().as_str() {
        "msedge.exe" => vec![
            program_files_x86.join(r"Microsoft\Edge\Application\msedge.exe"),
            program_files.join(r"Microsoft\Edge\Application\msedge.exe"),
        ],
        "chrome.exe" => vec![
            program_files.join(r"Google\Chrome\Application\chrome.exe"),
            program_files_x86.join(r"Google\Chrome\Application\chrome.exe"),
        ],
        "notepad++" | "notepad++.exe" => vec![
            program_files.join(r"Notepad++\notepad++.exe"),
            program_files_x86.join(r"Notepad++\notepad++.exe"),
        ],
        "code" | "code.exe" => vec![
            local_app_data.join(r"Programs\Microsoft VS Code\Code.exe"),
            program_files.join(r"Microsoft VS Code\Code.exe"),
        ],
        _ => Vec::new(),
    }
}

fn first_existing_command(commands: &[&str]) -> Option<PathBuf> {
    for command in commands {
        if let Some(path) = command_path(command) {
            return Some(path);
        }
    }
    None
}

fn unique_id() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis()
}

fn escape_ps_single(value: &str) -> String {
    value.replace('\'', "''")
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

    #[test]
    fn compact_value_removes_nested_images() {
        let value = compact_value(json!({
            "ok": true,
            "image_url": "data:image/png;base64,abc",
            "screenshot": {
                "image_url": "data:image/png;base64,def",
                "path": "shot.png"
            }
        }));

        assert_eq!(
            value,
            json!({
                "ok": true,
                "screenshot": {
                    "path": "shot.png"
                }
            })
        );
    }
}
