use anyhow::Context;
use clap::Parser;
use context_reducer_lab::prototype_first::{
    PrototypeFirstCaseRecord, decide_prototype_first, evaluate_case, parse_cases_json,
};
use serde::Serialize;
use std::fs;
use std::path::PathBuf;

#[derive(Parser, Debug)]
struct Args {
    #[arg(long, default_value = "cases/prototype_first_cases.json")]
    cases: PathBuf,
    #[arg(long)]
    prompt: Option<String>,
    #[arg(long = "signal")]
    signals: Vec<String>,
    #[arg(long)]
    json: bool,
}

#[derive(Debug, Serialize)]
struct DemoReport {
    schema: &'static str,
    records: Vec<PrototypeFirstCaseRecord>,
    passed: usize,
    failed: usize,
}

fn main() -> anyhow::Result<()> {
    let args = Args::parse();

    if let Some(prompt) = args.prompt.as_deref() {
        let decision = decide_prototype_first(prompt, &args.signals);
        if args.json {
            println!("{}", serde_json::to_string_pretty(&decision)?);
        } else {
            println!(
                "prototype_first_policy: {}",
                decision.prototype_first_policy
            );
            println!("scope: {}", decision.scope);
            println!("actions: {}", decision.actions.join(", "));
            println!("reasons: {}", decision.reasons.join("; "));
        }
        return Ok(());
    }

    let json = fs::read_to_string(&args.cases)
        .with_context(|| format!("failed to read {}", args.cases.display()))?;
    let cases = parse_cases_json(&json)
        .with_context(|| format!("failed to parse {}", args.cases.display()))?;
    let records = cases.cases.iter().map(evaluate_case).collect::<Vec<_>>();
    let failed = records.iter().filter(|record| !record.passed).count();
    let report = DemoReport {
        schema: "context-reducer-lab.prototype_first_demo.v1",
        passed: records.len().saturating_sub(failed),
        failed,
        records,
    };

    if args.json {
        println!("{}", serde_json::to_string_pretty(&report)?);
    } else {
        println!(
            "prototype_first_demo: {} passed, {} failed",
            report.passed, report.failed
        );
        for record in &report.records {
            println!(
                "- {}: {} scope={} actions={}",
                if record.passed { "PASS" } else { "FAIL" },
                record.name,
                record.decision.scope,
                record.decision.actions.join(",")
            );
        }
    }

    if failed > 0 {
        anyhow::bail!("{failed} prototype-first case(s) failed");
    }
    Ok(())
}
