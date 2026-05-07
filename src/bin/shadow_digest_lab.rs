use anyhow::Context;
use clap::Parser;
use context_reducer_lab::{
    append_jsonl, current_lab_root, timestamp_label, write_json_report, write_markdown_report,
};
use serde::Serialize;
use serde_json::Value;
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

#[derive(Parser, Debug)]
struct Args {
    #[arg(
        long,
        default_value = "C:\\Users\\Oleh\\.codex\\log\\replacement-shadow"
    )]
    log_dir: PathBuf,
    #[arg(long, default_value_t = 5)]
    min_records: usize,
    #[arg(long, default_value_t = 32)]
    min_saved_tokens: isize,
    #[arg(long, default_value_t = 30.0)]
    min_saved_percent: f64,
    #[arg(long, default_value = "shadow_digest_lab")]
    report_name: String,
    #[arg(long)]
    json: bool,
}

#[derive(Debug, Default)]
struct GroupAccumulator {
    records: usize,
    errors: usize,
    fallbacks: usize,
    saved_tokens_sum: isize,
    saved_percent_sum: f64,
}

#[derive(Debug, Clone, Serialize)]
struct GroupReport {
    operation: String,
    strategy: String,
    command_kind: String,
    records: usize,
    errors: usize,
    fallbacks: usize,
    avg_saved_tokens: f64,
    avg_saved_percent: f64,
    recommendation: String,
}

#[derive(Debug, Clone, Serialize)]
struct DigestReport {
    schema: &'static str,
    timestamp: String,
    log_dir: String,
    record_count: usize,
    parse_errors: usize,
    groups: Vec<GroupReport>,
}

fn main() -> anyhow::Result<()> {
    let args = Args::parse();
    let log_dir = args
        .log_dir
        .canonicalize()
        .with_context(|| format!("log dir does not exist: {}", args.log_dir.display()))?;
    let report = analyze_logs(
        &log_dir,
        args.min_records,
        args.min_saved_tokens,
        args.min_saved_percent,
    )?;
    let lab_root = current_lab_root()?;
    write_json_report(&lab_root, &args.report_name, &report)?;
    write_markdown_report(&lab_root, &args.report_name, &markdown_report(&report))?;
    append_jsonl(&lab_root, "shadow_digest_lab", &report)?;
    if args.json {
        println!("{}", serde_json::to_string_pretty(&report)?);
    } else {
        println!("{}", markdown_report(&report));
    }
    Ok(())
}

fn analyze_logs(
    log_dir: &std::path::Path,
    min_records: usize,
    min_saved_tokens: isize,
    min_saved_percent: f64,
) -> anyhow::Result<DigestReport> {
    let mut groups = BTreeMap::<(String, String, String), GroupAccumulator>::new();
    let mut record_count = 0usize;
    let mut parse_errors = 0usize;
    for entry in fs::read_dir(log_dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.extension().and_then(|ext| ext.to_str()) != Some("jsonl") {
            continue;
        }
        let content = fs::read_to_string(&path)?;
        for line in content.lines().filter(|line| !line.trim().is_empty()) {
            let Ok(value) = serde_json::from_str::<Value>(line) else {
                parse_errors += 1;
                continue;
            };
            record_count += 1;
            let operation = string_prop(
                &value,
                &[
                    "replacement_operation",
                    "operation",
                    "replacement",
                    "candidate",
                ],
            )
            .unwrap_or_else(|| "unknown".to_string());
            let strategy = string_prop(&value, &["shadow_strategy", "strategy"])
                .unwrap_or_else(|| "legacy_unknown".to_string());
            let command = string_prop(&value, &["baseline_command", "command"]).unwrap_or_default();
            let command_kind = string_prop(&value, &["command_kind", "kind"])
                .unwrap_or_else(|| command_kind(&command));
            let saved_tokens = number_prop(
                &value,
                &[
                    "saved_model_visible_tokens",
                    "saved_estimated_tokens",
                    "saved_tokens",
                ],
            )
            .unwrap_or_default() as isize;
            let saved_percent = number_prop(
                &value,
                &[
                    "saved_model_visible_percent",
                    "saved_percent",
                    "saved_estimated_percent",
                ],
            )
            .unwrap_or_default();
            let has_error = non_null_prop(&value, &["replacement_error", "error"]);
            let fallback = bool_prop(
                &value,
                &["replacement_fallback_required", "fallback_required"],
            )
            .unwrap_or(false);
            let group = groups
                .entry((operation, strategy, command_kind))
                .or_default();
            group.records += 1;
            group.saved_tokens_sum += saved_tokens;
            group.saved_percent_sum += saved_percent;
            if has_error {
                group.errors += 1;
            }
            if fallback {
                group.fallbacks += 1;
            }
        }
    }
    let mut groups = groups
        .into_iter()
        .map(|((operation, strategy, command_kind), group)| {
            let avg_saved_tokens = group.saved_tokens_sum as f64 / group.records.max(1) as f64;
            let avg_saved_percent = group.saved_percent_sum / group.records.max(1) as f64;
            let recommendation = recommendation(
                &operation,
                group.records,
                group.errors,
                group.fallbacks,
                avg_saved_tokens,
                avg_saved_percent,
                min_records,
                min_saved_tokens,
                min_saved_percent,
            );
            GroupReport {
                operation,
                strategy,
                command_kind,
                records: group.records,
                errors: group.errors,
                fallbacks: group.fallbacks,
                avg_saved_tokens,
                avg_saved_percent,
                recommendation,
            }
        })
        .collect::<Vec<_>>();
    groups.sort_by(|left, right| {
        right
            .avg_saved_tokens
            .partial_cmp(&left.avg_saved_tokens)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    Ok(DigestReport {
        schema: "context_reducer_lab.shadow_digest.v1",
        timestamp: timestamp_label(),
        log_dir: log_dir.display().to_string(),
        record_count,
        parse_errors,
        groups,
    })
}

fn recommendation(
    operation: &str,
    records: usize,
    errors: usize,
    fallbacks: usize,
    avg_saved_tokens: f64,
    avg_saved_percent: f64,
    min_records: usize,
    min_saved_tokens: isize,
    min_saved_percent: f64,
) -> String {
    if matches!(operation, "git_status_compact" | "git_worktree_summary") {
        return "removed_rejected".to_string();
    }
    if errors > 0 || fallbacks > 0 {
        return "keep_shadow_only".to_string();
    }
    if records >= min_records
        && avg_saved_tokens >= min_saved_tokens as f64
        && avg_saved_percent >= min_saved_percent
    {
        return "promote_candidate".to_string();
    }
    "needs_more_data".to_string()
}

fn string_prop(value: &Value, names: &[&str]) -> Option<String> {
    names.iter().find_map(|name| {
        value
            .get(*name)
            .and_then(Value::as_str)
            .map(ToString::to_string)
    })
}

fn number_prop(value: &Value, names: &[&str]) -> Option<f64> {
    names
        .iter()
        .find_map(|name| value.get(*name).and_then(Value::as_f64))
}

fn bool_prop(value: &Value, names: &[&str]) -> Option<bool> {
    names
        .iter()
        .find_map(|name| value.get(*name).and_then(Value::as_bool))
}

fn non_null_prop(value: &Value, names: &[&str]) -> bool {
    names
        .iter()
        .any(|name| value.get(*name).is_some_and(|value| !value.is_null()))
}

fn command_kind(command: &str) -> String {
    let normalized = command.to_ascii_lowercase();
    if normalized.starts_with("git status") {
        "git_status"
    } else if normalized.starts_with("git diff") && normalized.contains("--stat") {
        "git_diff_stat"
    } else if normalized.starts_with("git diff") && normalized.contains("--name-only") {
        "git_diff_name_only"
    } else if normalized.starts_with("git diff") {
        "git_diff"
    } else if normalized.starts_with("rg ") && normalized.contains("--count") {
        "rg_count"
    } else if normalized.starts_with("rg ") && normalized.contains(" -l") {
        "rg_file_set"
    } else if normalized.starts_with("rg ") {
        "rg"
    } else if normalized.starts_with("cargo ")
        || normalized.starts_with("just ")
        || normalized.contains("cargo build")
    {
        "run_check"
    } else {
        "unknown"
    }
    .to_string()
}

fn markdown_report(report: &DigestReport) -> String {
    let mut lines = vec![
        "# Shadow Digest Lab".to_string(),
        String::new(),
        format!("- log dir: `{}`", report.log_dir),
        format!("- records: {}", report.record_count),
        format!("- parse errors: {}", report.parse_errors),
        String::new(),
        "| operation | strategy | command | records | errors | fallbacks | saved tokens | saved % | recommendation |".to_string(),
        "| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | --- |".to_string(),
    ];
    for group in &report.groups {
        lines.push(format!(
            "| `{}` | `{}` | `{}` | {} | {} | {} | {:.1} | {:.1} | `{}` |",
            group.operation,
            group.strategy,
            group.command_kind,
            group.records,
            group.errors,
            group.fallbacks,
            group.avg_saved_tokens,
            group.avg_saved_percent,
            group.recommendation
        ));
    }
    lines.join("\n")
}
