use anyhow::Context;
use clap::Parser;
use context_reducer_lab::{
    approx_tokens, current_lab_root, read_text_lossy, timestamp_label, write_json_report,
    write_markdown_report,
};
use serde::Serialize;
use serde_json::Value;
use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

const DEFAULT_SESSIONS_ROOT: &str = r"C:\Users\Oleh\.codex\sessions";

#[derive(Debug, Parser)]
struct Args {
    #[arg(long, default_value = DEFAULT_SESSIONS_ROOT)]
    sessions_root: PathBuf,

    #[arg(long, default_value_t = 80)]
    max_sessions: usize,

    #[arg(long, default_value = "strategy-compare-2026-05-08")]
    report_name: String,
}

#[derive(Debug, Serialize)]
struct StrategyReport {
    schema: &'static str,
    timestamp: String,
    sessions_root: String,
    sessions_scanned: usize,
    shell_commands: usize,
    base_instruction_tokens: usize,
    family_evidence: Vec<FamilyEvidence>,
    strategies: Vec<StrategyRecord>,
}

#[derive(Debug, Default, Clone, Serialize)]
struct FamilyEvidence {
    family: String,
    commands: usize,
    command_tokens: usize,
    output_tokens: usize,
}

#[derive(Debug, Serialize)]
struct StrategyRecord {
    strategy: &'static str,
    borrowed_from: &'static str,
    use_cases: &'static str,
    evidence_families: Vec<&'static str>,
    evidence_commands: usize,
    evidence_output_tokens: usize,
    direct_replacement_safe: bool,
    promotion_state: &'static str,
    useful_when: &'static str,
    not_for: &'static str,
    test_path: &'static str,
    blocker: &'static str,
}

#[derive(Debug)]
struct CommandSample {
    command: String,
    output: String,
}

fn main() -> anyhow::Result<()> {
    let args = Args::parse();
    let lab_root = current_lab_root()?;
    let session_files = recent_session_files(&args.sessions_root, args.max_sessions)?;
    let mut samples = Vec::new();
    let mut base_instruction_tokens = 0usize;

    for session_file in &session_files {
        let (mut session_samples, session_instruction_tokens) = parse_session_file(session_file)
            .with_context(|| format!("failed to parse {}", session_file.display()))?;
        samples.append(&mut session_samples);
        base_instruction_tokens += session_instruction_tokens;
    }

    let families = family_evidence(&samples);
    let strategies = strategy_records(&families, base_instruction_tokens);
    let report = StrategyReport {
        schema: "context_reducer_strategy_compare_v1",
        timestamp: timestamp_label(),
        sessions_root: args.sessions_root.display().to_string(),
        sessions_scanned: session_files.len(),
        shell_commands: samples.len(),
        base_instruction_tokens,
        family_evidence: families.values().cloned().collect(),
        strategies,
    };

    write_json_report(&lab_root, &args.report_name, &report)?;
    write_markdown_report(&lab_root, &args.report_name, &markdown_report(&report))?;
    println!(
        "wrote reports/{}.json and reports/{}.md",
        args.report_name, args.report_name
    );
    Ok(())
}

fn recent_session_files(root: &Path, max_sessions: usize) -> anyhow::Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    collect_jsonl_files(root, &mut files)?;
    files.sort_by_key(|path| {
        fs::metadata(path)
            .and_then(|metadata| metadata.modified())
            .unwrap_or(SystemTime::UNIX_EPOCH)
    });
    files.reverse();
    files.truncate(max_sessions);
    Ok(files)
}

fn collect_jsonl_files(dir: &Path, files: &mut Vec<PathBuf>) -> anyhow::Result<()> {
    if !dir.exists() {
        return Ok(());
    }
    for entry in fs::read_dir(dir).with_context(|| format!("failed to read {}", dir.display()))? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            collect_jsonl_files(&path, files)?;
        } else if path.extension().and_then(|extension| extension.to_str()) == Some("jsonl") {
            files.push(path);
        }
    }
    Ok(())
}

fn parse_session_file(path: &Path) -> anyhow::Result<(Vec<CommandSample>, usize)> {
    let text = read_text_lossy(path)?;
    let mut pending_commands = HashMap::<String, String>::new();
    let mut samples = Vec::new();
    let mut base_instruction_tokens = 0usize;

    for line in text.lines() {
        let Ok(value) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        if value.get("type").and_then(Value::as_str) == Some("session_meta") {
            if let Some(text) = value
                .pointer("/payload/base_instructions/text")
                .and_then(Value::as_str)
            {
                base_instruction_tokens += approx_tokens(text);
            }
            continue;
        }

        if value.get("type").and_then(Value::as_str) != Some("response_item") {
            continue;
        }
        let Some(payload) = value.get("payload") else {
            continue;
        };
        match payload.get("type").and_then(Value::as_str) {
            Some("function_call")
                if payload.get("name").and_then(Value::as_str) == Some("shell_command") =>
            {
                let Some(call_id) = payload.get("call_id").and_then(Value::as_str) else {
                    continue;
                };
                if let Some(command) = shell_command_from_arguments(payload) {
                    pending_commands.insert(call_id.to_string(), command);
                }
            }
            Some("function_call_output") => {
                let Some(call_id) = payload.get("call_id").and_then(Value::as_str) else {
                    continue;
                };
                let Some(command) = pending_commands.remove(call_id) else {
                    continue;
                };
                let output = payload
                    .get("output")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_string();
                samples.push(CommandSample { command, output });
            }
            _ => {}
        }
    }
    Ok((samples, base_instruction_tokens))
}

fn shell_command_from_arguments(payload: &Value) -> Option<String> {
    let arguments = payload.get("arguments")?.as_str()?;
    let parsed = serde_json::from_str::<Value>(arguments).ok()?;
    parsed
        .get("command")
        .and_then(Value::as_str)
        .map(ToString::to_string)
}

fn family_evidence(samples: &[CommandSample]) -> BTreeMap<String, FamilyEvidence> {
    let mut families = BTreeMap::<String, FamilyEvidence>::new();
    for sample in samples {
        let family = classify_command_family(&sample.command);
        let entry = families
            .entry(family.to_string())
            .or_insert_with(|| FamilyEvidence {
                family: family.to_string(),
                ..FamilyEvidence::default()
            });
        entry.commands += 1;
        entry.command_tokens += approx_tokens(&sample.command);
        entry.output_tokens += approx_tokens(&sample.output);
    }
    families
}

fn classify_command_family(command: &str) -> &'static str {
    let lower = command.to_ascii_lowercase();
    let primary = primary_shell_segment(&lower);
    if lower.contains("dab_") || lower.contains("desktop automation") {
        return "gui_dab";
    }
    if primary_looks_like_check(primary) {
        return "check_build";
    }
    if primary.starts_with("git status") {
        return "git_status";
    }
    if lower.contains("git diff") {
        return "git_diff";
    }
    if lower.contains("git log") || lower.contains("git show") {
        return "git_history";
    }
    if lower.contains(".codex\\sessions")
        || lower.contains(".codex/sessions")
        || lower.contains("history.jsonl")
    {
        return "session_discovery";
    }
    if lower.contains("rg --files")
        || primary.starts_with("git ls-files")
        || primary.starts_with("get-childitem")
        || primary.starts_with("gci")
        || primary.starts_with("dir ")
        || primary == "dir"
        || primary.starts_with("ls ")
        || primary == "ls"
        || primary.starts_with("find ")
        || primary.starts_with("fd ")
        || primary.starts_with("tree")
    {
        return "listing_inventory";
    }
    if primary.starts_with("rg ")
        || primary == "rg"
        || lower.contains("select-string")
        || lower.contains("git grep")
        || primary.starts_with("grep ")
        || primary.starts_with("findstr ")
    {
        return "search";
    }
    if primary.starts_with("get-content")
        || primary.starts_with("gc ")
        || primary.starts_with("cat ")
        || primary.starts_with("type ")
    {
        if lower.contains("select-object")
            || lower.contains("| head")
            || lower.contains("| tail")
            || lower.contains("-totalcount")
            || lower.contains("-first")
            || lower.contains("-last")
        {
            return "read_excerpt";
        }
        return "read_full";
    }
    if primary.starts_with("get-process")
        || primary.starts_with("gps")
        || primary.starts_with("ps ")
        || primary == "ps"
        || primary.starts_with("tasklist")
    {
        return "process_runtime";
    }
    "other"
}

fn primary_shell_segment(command: &str) -> &str {
    let mut end = command.len();
    for marker in ["&&", "||", "|", ";", "\n", "\r"] {
        if let Some(index) = command.find(marker) {
            end = end.min(index);
        }
    }
    command[..end].trim()
}

fn primary_looks_like_check(primary: &str) -> bool {
    primary.starts_with("cargo test")
        || primary.starts_with("cargo check")
        || primary.starts_with("cargo build")
        || primary.starts_with("cargo clippy")
        || primary.starts_with("cargo fmt")
        || primary.starts_with("pytest")
        || primary.starts_with("npm test")
        || primary.starts_with("npm run build")
        || primary.starts_with("pnpm test")
        || primary.starts_with("pnpm build")
        || primary.starts_with("yarn test")
        || primary.starts_with("go test")
        || primary.starts_with("go build")
        || primary.starts_with("dotnet test")
        || primary.starts_with("dotnet build")
        || primary.starts_with("mvn test")
        || primary.starts_with("mvn verify")
        || primary.starts_with("gradle test")
        || primary.starts_with("gradlew test")
        || primary.starts_with("make test")
        || primary.starts_with("make check")
        || primary.starts_with("cmake --build")
        || primary.starts_with("ctest")
        || primary.starts_with("ninja")
        || primary.starts_with("msbuild")
        || primary.starts_with("xcodebuild")
        || primary.contains("build-local-codex.ps1")
        || primary.starts_with("git diff --check")
}

fn strategy_records(
    families: &BTreeMap<String, FamilyEvidence>,
    base_instruction_tokens: usize,
) -> Vec<StrategyRecord> {
    vec![
        strategy(
            "artifact_chain",
            "GSD2",
            "build/test diagnostics; long search/log output; long-session resume",
            &[
                "check_build",
                "git_diff",
                "git_history",
                "search",
                "session_discovery",
            ],
            families,
            true,
            "shadow_artifact_required",
            "raw command output is large but must remain recoverable by handle",
            "small exact outputs or direct replacement without artifact_read/search",
            "replay recent sessions and compare raw output tokens with digest+artifact handles",
            "native artifact_read and artifact_search APIs",
        ),
        strategy(
            "context_index",
            "Graphify / CodeSight / Aider repo map",
            "cold-start discovery; architecture orientation; review blast-radius",
            &[
                "listing_inventory",
                "search",
                "read_excerpt",
                "read_full",
                "git_history",
            ],
            families,
            false,
            "first_moves_scout_shadow",
            "choosing first reads or narrowing broad repo exploration from prompt terms",
            "freshness-sensitive edits unless dirty/index invalidation is proven",
            "shadow first_moves/scout records against later file-hit telemetry",
            "fast invalidation, source-path evidence, and raw-read fallback",
        ),
        strategy(
            "semantic_symbol",
            "Serena",
            "code-edit localization; references; API surface review",
            &["search", "read_excerpt", "read_full", "git_diff"],
            families,
            false,
            "explicit_tool_or_shadow",
            "a symbol/reference answer can route the next exact read",
            "editing without opening exact source or when language services are stale",
            "compare symbol packets against grep+read sequences in Rust cases",
            "language-server freshness and precise source locations",
        ),
        StrategyRecord {
            strategy: "context_compiler",
            borrowed_from: "SR2",
            use_cases: "stable prompt prefix; budget trace; fallback-aware context packing",
            evidence_families: vec!["base_instructions"],
            evidence_commands: 0,
            evidence_output_tokens: base_instruction_tokens,
            direct_replacement_safe: false,
            promotion_state: "prompt_scope_candidate",
            useful_when: "the same instruction/history layers are repeated across turns",
            not_for: "removing mandatory policy text or hiding tool outputs",
            test_path: "record prompt-layer token deltas and fallback reasons in real sessions",
            blocker: "hard safety gate for mandatory instructions and layer freshness",
        },
        StrategyRecord {
            strategy: "instruction_shards",
            borrowed_from: "Aspens",
            use_cases: "repo/path scoped instructions; skill activation; tool-specific rules",
            evidence_families: vec!["base_instructions"],
            evidence_commands: 0,
            evidence_output_tokens: base_instruction_tokens,
            direct_replacement_safe: false,
            promotion_state: "prompt_scope_candidate",
            useful_when: "large global instructions can be replaced by exact scoped shards",
            not_for: "policy or safety rules that must always load",
            test_path: "shadow selected shard set per turn and compare with files/tools touched",
            blocker: "authoritative shard source and always-on policy separation",
        },
        strategy(
            "distillate",
            "BMAD",
            "research synthesis; long-session resume; handoff",
            &["session_discovery", "read_full", "read_excerpt", "search"],
            families,
            true,
            "needs_artifact",
            "a consumer-specific brief avoids replaying long prior work",
            "quote-level transcript recovery or source-free decisions",
            "replay recent session summaries against actual follow-up file/tool hits",
            "source artifact handles and required-fact checks",
        ),
        strategy(
            "snapshot_preview",
            "Repomix",
            "handoff; review context bundle; selected-context preview",
            &["listing_inventory", "read_full", "read_excerpt", "search"],
            families,
            true,
            "shadow_tool_candidate",
            "a bounded snapshot is cheaper than repeated broad file reads",
            "live editing unless the snapshot exposes exact freshness/source metadata",
            "compare selected snapshot token tree with raw file-read chains",
            "incremental freshness checks and raw file fallback",
        ),
    ]
}

fn strategy(
    name: &'static str,
    borrowed_from: &'static str,
    use_cases: &'static str,
    evidence_families: &[&'static str],
    families: &BTreeMap<String, FamilyEvidence>,
    fallback_required: bool,
    promotion_state: &'static str,
    useful_when: &'static str,
    not_for: &'static str,
    test_path: &'static str,
    blocker: &'static str,
) -> StrategyRecord {
    let evidence_commands = sum_family_commands(families, evidence_families);
    let evidence_output_tokens = sum_family_output_tokens(families, evidence_families);
    StrategyRecord {
        strategy: name,
        borrowed_from,
        use_cases,
        evidence_families: evidence_families.to_vec(),
        evidence_commands,
        evidence_output_tokens,
        direct_replacement_safe: false,
        promotion_state: if fallback_required {
            promotion_state
        } else {
            "shadow_only"
        },
        useful_when,
        not_for,
        test_path,
        blocker,
    }
}

fn sum_family_commands(families: &BTreeMap<String, FamilyEvidence>, names: &[&str]) -> usize {
    names
        .iter()
        .filter_map(|name| families.get(*name))
        .map(|family| family.commands)
        .sum()
}

fn sum_family_output_tokens(families: &BTreeMap<String, FamilyEvidence>, names: &[&str]) -> usize {
    names
        .iter()
        .filter_map(|name| families.get(*name))
        .map(|family| family.output_tokens)
        .sum()
}

fn markdown_report(report: &StrategyReport) -> String {
    let mut lines = vec![
        "# Strategy Comparison".to_string(),
        String::new(),
        format!("- schema: `{}`", report.schema),
        format!("- timestamp: `{}`", report.timestamp),
        format!("- sessions root: `{}`", report.sessions_root),
        format!("- sessions scanned: {}", report.sessions_scanned),
        format!(
            "- shell commands paired with outputs: {}",
            report.shell_commands
        ),
        format!(
            "- base instruction tokens observed: {}",
            report.base_instruction_tokens
        ),
        String::new(),
        "## Command Evidence".to_string(),
        String::new(),
        "| family | commands | command tokens | output tokens |".to_string(),
        "| --- | ---: | ---: | ---: |".to_string(),
    ];
    for family in &report.family_evidence {
        lines.push(format!(
            "| `{}` | {} | {} | {} |",
            family.family, family.commands, family.command_tokens, family.output_tokens
        ));
    }
    lines.extend([
        String::new(),
        "## Strategy Decisions".to_string(),
        String::new(),
        "| strategy | borrowed from | use cases | evidence commands | output tokens | state | blocker |".to_string(),
        "| --- | --- | --- | ---: | ---: | --- | --- |".to_string(),
    ]);
    for strategy in &report.strategies {
        lines.push(format!(
            "| `{}` | {} | {} | {} | {} | `{}` | {} |",
            strategy.strategy,
            strategy.borrowed_from,
            strategy.use_cases,
            strategy.evidence_commands,
            strategy.evidence_output_tokens,
            strategy.promotion_state,
            strategy.blocker
        ));
    }
    lines.extend([
        String::new(),
        "## Use-Case Notes".to_string(),
        String::new(),
    ]);
    for strategy in &report.strategies {
        lines.push(format!(
            "- `{}` is useful when {}; not for {}. Test via: {}.",
            strategy.strategy, strategy.useful_when, strategy.not_for, strategy.test_path
        ));
    }
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filtered_check_pipeline_counts_as_check_build() {
        assert_eq!(
            classify_command_family("cargo test 2>&1 | Select-String error"),
            "check_build"
        );
    }

    #[test]
    fn search_for_check_text_stays_search_family() {
        assert_eq!(
            classify_command_family("grep -R 'go test' codex-rs"),
            "search"
        );
    }

    #[test]
    fn session_paths_count_as_session_discovery() {
        assert_eq!(
            classify_command_family(
                "Get-ChildItem C:\\Users\\Oleh\\.codex\\sessions -Recurse -Filter *.jsonl"
            ),
            "session_discovery"
        );
    }
}
