use anyhow::Context;
use clap::Parser;
use context_reducer_lab::prompt_reduce::{
    PromptPacket, PromptReduceConfig, PromptReduceReport, load_fixture_packets, markdown_report,
    markdown_turn_audit_report, prompt_packets_from_session, prompt_turn_audit_from_sessions,
    recent_session_files, reduce_prompt_packet, write_reduced_packet,
};
use context_reducer_lab::{
    current_lab_root, timestamp_label, write_json_report, write_markdown_report,
};
use serde::Serialize;
use std::path::PathBuf;

const DEFAULT_SESSIONS_ROOT: &str = r"C:\Users\Oleh\.codex\sessions";

#[derive(Debug, Parser)]
struct Args {
    #[arg(long, default_value = "cases/prompt_reduce_fixtures.json")]
    fixtures: PathBuf,

    #[arg(long)]
    input: Vec<PathBuf>,

    #[arg(long, default_value = DEFAULT_SESSIONS_ROOT)]
    sessions_root: PathBuf,

    #[arg(long, default_value_t = 0)]
    max_sessions: usize,

    #[arg(long, default_value = "2026-05-16")]
    since: String,

    #[arg(long, default_value = "2026-05-18")]
    until: String,

    #[arg(long)]
    audit_turns: bool,

    #[arg(long)]
    artifact_dir: Option<PathBuf>,

    #[arg(long, default_value = "prompt_reduce_lab")]
    report_name: String,

    #[arg(long, default_value_t = 2_000)]
    min_reduce_chars: usize,

    #[arg(long, default_value_t = 12)]
    path_list_threshold: usize,

    #[arg(long, default_value_t = 128)]
    min_saved_tokens: usize,

    #[arg(long, default_value_t = 4)]
    preserve_recent_items: usize,

    #[arg(long)]
    json: bool,
}

#[derive(Debug, Serialize)]
struct LabReport {
    schema: &'static str,
    artifact_dir: String,
    reports: Vec<PromptReduceReport>,
}

fn main() -> anyhow::Result<()> {
    let args = Args::parse();
    let lab_root = current_lab_root()?;
    let artifact_dir = args.artifact_dir.unwrap_or_else(|| {
        lab_root
            .join("reports")
            .join(format!("prompt-reduce-artifacts-{}", timestamp_label()))
    });
    let config = PromptReduceConfig {
        artifact_dir: artifact_dir.clone(),
        min_reduce_chars: args.min_reduce_chars,
        path_list_threshold: args.path_list_threshold,
        min_saved_tokens: args.min_saved_tokens,
        preserve_recent_items: args.preserve_recent_items,
    };

    if args.audit_turns {
        let audit = prompt_turn_audit_from_sessions(
            &args.sessions_root,
            &args.since,
            &args.until,
            args.max_sessions,
            &config,
        )?;
        write_json_report(&lab_root, &args.report_name, &audit)?;
        let markdown = markdown_turn_audit_report(&audit);
        write_markdown_report(&lab_root, &args.report_name, &markdown)?;
        if args.json {
            println!("{}", serde_json::to_string_pretty(&audit)?);
        } else {
            println!("{markdown}");
        }
        return Ok(());
    }

    let mut packets = Vec::<PromptPacket>::new();
    if args.fixtures.exists() {
        packets.extend(
            load_fixture_packets(&args.fixtures)
                .with_context(|| format!("loading fixtures {}", args.fixtures.display()))?,
        );
    }
    for input in &args.input {
        let text = std::fs::read_to_string(input)
            .with_context(|| format!("failed to read {}", input.display()))?;
        let case_id = input
            .file_stem()
            .and_then(|stem| stem.to_str())
            .unwrap_or("input")
            .to_string();
        packets.push(PromptPacket {
            case_id,
            items: vec![context_reducer_lab::prompt_reduce::PromptPacketItem {
                id: "input".to_string(),
                source: "input_file".to_string(),
                text,
                text_lines: Vec::new(),
            }],
        });
    }
    if args.max_sessions > 0 {
        for path in recent_session_files(&args.sessions_root, args.max_sessions)? {
            if let Some(packet) = prompt_packets_from_session(&path)
                .with_context(|| format!("parsing session {}", path.display()))?
            {
                packets.push(packet);
            }
        }
    }

    anyhow::ensure!(
        !packets.is_empty(),
        "no prompt packets found; provide fixtures, --input, or --max-sessions"
    );

    let mut reports = Vec::new();
    for packet in &packets {
        let (reduced_packet, mut report) = reduce_prompt_packet(packet, &config)?;
        let reduced_packet_path = write_reduced_packet(&artifact_dir, &reduced_packet)?;
        report.reduced_packet_path = Some(reduced_packet_path.display().to_string());
        reports.push(report);
    }

    let lab_report = LabReport {
        schema: "prompt_reduce_lab_run_v1",
        artifact_dir: artifact_dir.display().to_string(),
        reports,
    };
    write_json_report(&lab_root, &args.report_name, &lab_report)?;
    let markdown = markdown_report(&lab_report.reports, &artifact_dir);
    write_markdown_report(&lab_root, &args.report_name, &markdown)?;

    if args.json {
        println!("{}", serde_json::to_string_pretty(&lab_report)?);
    } else {
        println!("{markdown}");
    }
    Ok(())
}
