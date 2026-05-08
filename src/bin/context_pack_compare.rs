use anyhow::Context;
use clap::Parser;
use context_reducer_lab::context_pack::{
    ContextPackCase, ContextPackDecision, ContextPackRecord, PATH_BUDGETS,
    parse_context_pack_cases, recent_session_files, render_candidates, score_candidate,
    summarize_decisions,
};
use context_reducer_lab::{
    current_lab_root, timestamp_label, write_json_report, write_markdown_report,
};
use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};

const DEFAULT_SESSIONS_ROOT: &str = r"C:\Users\Oleh\.codex\sessions";

#[derive(Debug, Parser)]
struct Args {
    #[arg(long, default_value = DEFAULT_SESSIONS_ROOT)]
    sessions_root: PathBuf,

    #[arg(long, default_value_t = 80)]
    max_sessions: usize,

    #[arg(long, default_value_t = 8)]
    max_root_turns_per_session: usize,

    #[arg(long, default_value_t = 8)]
    max_subagent_prompts_per_session: usize,

    #[arg(long, default_value_t = 160)]
    max_cases: usize,

    #[arg(long, default_value = "codex-context-pack-compare-2026-05-08")]
    report_name: String,

    #[arg(long)]
    write_raw_local: bool,
}

#[derive(Debug, Serialize)]
struct ContextPackReport {
    schema: &'static str,
    timestamp: String,
    sessions_scanned: usize,
    cases_scored: usize,
    root_turn_cases: usize,
    subagent_prompt_cases: usize,
    path_budgets: Vec<usize>,
    decisions: Vec<ContextPackDecision>,
    notes: Vec<String>,
}

#[derive(Debug, Serialize)]
struct RawContextPackReport<'a> {
    schema: &'static str,
    timestamp: &'a str,
    sessions_root: String,
    sessions_scanned: usize,
    cases_scored: usize,
    root_turn_cases: usize,
    subagent_prompt_cases: usize,
    path_budgets: Vec<usize>,
    records: &'a [ContextPackRecord],
    decisions: &'a [ContextPackDecision],
    notes: &'a [String],
}

fn main() -> anyhow::Result<()> {
    let args = Args::parse();
    let lab_root = current_lab_root()?;
    let timestamp = timestamp_label();
    let session_files = recent_session_files(&args.sessions_root, args.max_sessions)?;
    let mut cases = Vec::<ContextPackCase>::new();

    for session_file in &session_files {
        let mut session_cases = parse_context_pack_cases(
            session_file,
            args.max_root_turns_per_session,
            args.max_subagent_prompts_per_session,
        )
        .with_context(|| format!("failed to parse {}", session_file.display()))?;
        cases.append(&mut session_cases);
        if cases.len() >= args.max_cases {
            cases.truncate(args.max_cases);
            break;
        }
    }

    let mut records = Vec::<ContextPackRecord>::new();
    for case in &cases {
        for candidate in render_candidates(case) {
            records.push(score_candidate(case, candidate));
        }
    }

    let decisions = summarize_decisions(&records);
    let notes = report_notes();
    let root_turn_cases = cases
        .iter()
        .filter(|case| {
            matches!(
                case.kind,
                context_reducer_lab::context_pack::ContextCaseKind::RootTurn
            )
        })
        .count();
    let subagent_prompt_cases = cases.len().saturating_sub(root_turn_cases);
    let report = ContextPackReport {
        schema: "codex_context_pack_compare_v1",
        timestamp: timestamp.clone(),
        sessions_scanned: session_files.len(),
        cases_scored: cases.len(),
        root_turn_cases,
        subagent_prompt_cases,
        path_budgets: PATH_BUDGETS.to_vec(),
        decisions: decisions.clone(),
        notes: notes.clone(),
    };

    write_json_report(&lab_root, &args.report_name, &report)?;
    write_markdown_report(&lab_root, &args.report_name, &markdown_report(&report))?;
    if args.write_raw_local {
        write_raw_local_report(
            &lab_root,
            &args.report_name,
            &timestamp,
            &args.sessions_root,
            session_files.len(),
            cases.len(),
            root_turn_cases,
            subagent_prompt_cases,
            &records,
            &decisions,
            &notes,
        )?;
    }
    println!(
        "wrote reports/{}.json and reports/{}.md",
        args.report_name, args.report_name
    );
    Ok(())
}

fn report_notes() -> Vec<String> {
    vec![
        "This is a trace-replay score, not a direct command-output replacement benchmark.".to_string(),
        "Observed paths come from later tool calls and are used only for scoring, never for rendering candidate packs.".to_string(),
        "Prompt-visible use requires real Codex canaries; passing variants are intended for direct operational Codex prompt-modifier promotion.".to_string(),
        "Path budgets sweep 8/16/24/32/48 so the report can find the useful knee instead of assuming 12 candidates.".to_string(),
        "Public reports are sanitized aggregates. Raw replay records must be written only with --write-raw-local under ignored reports/local/.".to_string(),
    ]
}

fn markdown_report(report: &ContextPackReport) -> String {
    let mut lines = vec![
        "# Codex Context Pack Comparison".to_string(),
        String::new(),
        format!("- schema: `{}`", report.schema),
        format!("- timestamp: `{}`", report.timestamp),
        format!("- sessions scanned: {}", report.sessions_scanned),
        format!("- cases scored: {}", report.cases_scored),
        format!("- root turn cases: {}", report.root_turn_cases),
        format!("- subagent prompt cases: {}", report.subagent_prompt_cases),
        format!(
            "- path budgets: {}",
            report
                .path_budgets
                .iter()
                .map(usize::to_string)
                .collect::<Vec<_>>()
                .join(", ")
        ),
        String::new(),
        "## Decisions".to_string(),
        String::new(),
        "| variant | records | prompt candidates | shadow candidates | needs artifact | discard | avg saved % | avg path hit % | recommendation |".to_string(),
        "| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |".to_string(),
    ];
    for decision in &report.decisions {
        lines.push(format!(
            "| `{}` | {} | {} | {} | {} | {} | {:.1} | {:.1} | `{}` |",
            decision.variant,
            decision.records,
            decision.prompt_scope_candidates,
            decision.shadow_candidates,
            decision.needs_artifact,
            decision.discard,
            decision.avg_saved_percent,
            decision.avg_path_hit_percent,
            decision.recommendation
        ));
    }
    lines.extend([String::new(), "## Notes".to_string(), String::new()]);
    for note in &report.notes {
        lines.push(format!("- {note}"));
    }
    lines.join("\n")
}

#[allow(clippy::too_many_arguments)]
fn write_raw_local_report(
    lab_root: &Path,
    report_name: &str,
    timestamp: &str,
    sessions_root: &Path,
    sessions_scanned: usize,
    cases_scored: usize,
    root_turn_cases: usize,
    subagent_prompt_cases: usize,
    records: &[ContextPackRecord],
    decisions: &[ContextPackDecision],
    notes: &[String],
) -> anyhow::Result<()> {
    let dir = lab_root.join("reports").join("local");
    fs::create_dir_all(&dir)?;
    let path = dir.join(format!("{report_name}-raw.json"));
    let report = RawContextPackReport {
        schema: "codex_context_pack_compare_raw_v1",
        timestamp,
        sessions_root: sessions_root.display().to_string(),
        sessions_scanned,
        cases_scored,
        root_turn_cases,
        subagent_prompt_cases,
        path_budgets: PATH_BUDGETS.to_vec(),
        records,
        decisions,
        notes,
    };
    fs::write(&path, serde_json::to_string_pretty(&report)?)?;
    println!("wrote local raw replay records to {}", path.display());
    Ok(())
}
