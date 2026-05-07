use anyhow::Context;
use clap::Parser;
use context_reducer_lab::{
    append_jsonl, approx_tokens, current_lab_root, git_changed_paths, is_generated_path,
    normalize_slashes, repo_label, timestamp_label, write_json_report, write_markdown_report,
};
use serde::Serialize;
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

#[derive(Parser, Debug)]
struct Args {
    #[arg(long)]
    repo: PathBuf,
    #[arg(long)]
    prompt: String,
    #[arg(long, default_value_t = 12)]
    max_candidates: usize,
    #[arg(long, default_value_t = 1200)]
    max_output_tokens: usize,
    #[arg(long, default_value = "scout_lab")]
    report_name: String,
    #[arg(long)]
    json: bool,
}

#[derive(Debug, Clone, Serialize)]
struct Candidate {
    path: String,
    language: String,
    changed: bool,
    score: i64,
    anchors: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
struct ScoutReport {
    schema: &'static str,
    timestamp: String,
    repo: String,
    prompt: String,
    max_candidates: usize,
    max_output_tokens: usize,
    changed_path_count: usize,
    selected_changed_paths: Vec<String>,
    missed_changed_paths: Vec<String>,
    changed_coverage_percent: f64,
    packet_tokens: usize,
    generated_paths_seen: usize,
    selected: Vec<Candidate>,
    verdict: String,
    packet: String,
}

fn main() -> anyhow::Result<()> {
    let args = Args::parse();
    let repo = args
        .repo
        .canonicalize()
        .with_context(|| format!("repo does not exist: {}", args.repo.display()))?;
    let report = run_scout(
        &repo,
        &args.prompt,
        args.max_candidates,
        args.max_output_tokens,
    )?;
    let lab_root = current_lab_root()?;
    write_json_report(&lab_root, &args.report_name, &report)?;
    write_markdown_report(&lab_root, &args.report_name, &markdown_report(&report))?;
    append_jsonl(&lab_root, "scout_lab", &report)?;
    if args.json {
        println!("{}", serde_json::to_string_pretty(&report)?);
    } else {
        println!("{}", markdown_report(&report));
    }
    Ok(())
}

fn run_scout(
    repo: &Path,
    prompt: &str,
    max_candidates: usize,
    max_output_tokens: usize,
) -> anyhow::Result<ScoutReport> {
    let changed_paths = git_changed_paths(repo)?
        .into_iter()
        .filter(|path| !is_generated_path(path))
        .collect::<Vec<_>>();
    let changed_set = changed_paths.iter().cloned().collect::<BTreeSet<_>>();
    let prompt_tokens = prompt_tokens(prompt);
    let changed_focused = is_changed_focused(prompt);
    let mut generated_paths_seen = 0usize;
    let mut candidates = Vec::new();
    for entry in WalkDir::new(repo).follow_links(false).into_iter() {
        let entry = entry?;
        if !entry.file_type().is_file() {
            continue;
        }
        let relative = normalize_slashes(
            entry
                .path()
                .strip_prefix(repo)
                .unwrap_or(entry.path())
                .display()
                .to_string(),
        );
        if is_generated_path(&relative) {
            generated_paths_seen += 1;
            continue;
        }
        if let Some(candidate) = score_file(
            repo,
            &relative,
            &prompt_tokens,
            &changed_set,
            changed_focused,
        ) {
            candidates.push(candidate);
        }
    }
    candidates.sort_by(|left, right| {
        right
            .score
            .cmp(&left.score)
            .then_with(|| left.path.cmp(&right.path))
    });

    let mut selected = select_candidates(candidates, &changed_set, changed_focused, max_candidates);
    trim_to_token_budget(repo, prompt, &mut selected, &changed_set, max_output_tokens);
    let selected_changed_paths = selected
        .iter()
        .filter(|candidate| candidate.changed)
        .map(|candidate| candidate.path.clone())
        .collect::<BTreeSet<_>>();
    let missed_changed_paths = changed_set
        .difference(&selected_changed_paths)
        .cloned()
        .collect::<Vec<_>>();
    let selected_changed_paths = selected_changed_paths.into_iter().collect::<Vec<_>>();
    let changed_coverage_percent = if changed_set.is_empty() {
        100.0
    } else {
        selected_changed_paths.len() as f64 * 100.0 / changed_set.len() as f64
    };
    let packet = render_packet(
        repo,
        prompt,
        &selected,
        &selected_changed_paths,
        &missed_changed_paths,
    );
    let packet_tokens = approx_tokens(&packet);
    let verdict = if changed_set.len() <= max_candidates && changed_coverage_percent < 80.0 {
        "fail_changed_coverage"
    } else if packet_tokens > max_output_tokens {
        "fail_token_budget"
    } else {
        "pass"
    }
    .to_string();
    Ok(ScoutReport {
        schema: "context_reducer_lab.scout.v1",
        timestamp: timestamp_label(),
        repo: repo_label(repo),
        prompt: prompt.to_string(),
        max_candidates,
        max_output_tokens,
        changed_path_count: changed_set.len(),
        selected_changed_paths,
        missed_changed_paths,
        changed_coverage_percent,
        packet_tokens,
        generated_paths_seen,
        selected,
        verdict,
        packet,
    })
}

fn score_file(
    repo: &Path,
    relative: &str,
    prompt_tokens: &[String],
    changed_set: &BTreeSet<String>,
    changed_focused: bool,
) -> Option<Candidate> {
    let path = repo.join(relative);
    let metadata = fs::metadata(&path).ok()?;
    if metadata.len() > 1_500_000 {
        return None;
    }
    let language = language_for_path(relative);
    let content = fs::read_to_string(&path).unwrap_or_default();
    let lower_path = relative.to_ascii_lowercase();
    let lower_content = content.to_ascii_lowercase();
    let changed = changed_set.contains(relative);
    let mut score = 0i64;
    if changed {
        score += if changed_focused { 10_000 } else { 2_000 };
    }
    for token in prompt_tokens {
        if lower_path.contains(token) {
            score += 120;
        }
        if lower_content.contains(token) {
            score += 20;
        }
    }
    if important_repo_file(relative) {
        score += 80;
    }
    let anchors = anchors_for_content(&content, &language);
    score += anchors.len().min(8) as i64 * 8;
    if score == 0 && anchors.is_empty() {
        return None;
    }
    Some(Candidate {
        path: relative.to_string(),
        language,
        changed,
        score,
        anchors,
    })
}

fn select_candidates(
    candidates: Vec<Candidate>,
    changed_set: &BTreeSet<String>,
    changed_focused: bool,
    max_candidates: usize,
) -> Vec<Candidate> {
    if !changed_focused {
        return candidates.into_iter().take(max_candidates).collect();
    }
    let mut selected = Vec::new();
    let mut selected_paths = BTreeSet::new();
    for candidate in candidates.iter().filter(|candidate| candidate.changed) {
        if selected.len() >= max_candidates {
            break;
        }
        selected_paths.insert(candidate.path.clone());
        selected.push(candidate.clone());
    }
    for missing_changed_path in changed_set {
        if selected.len() >= max_candidates {
            break;
        }
        if selected_paths.contains(missing_changed_path) || is_generated_path(missing_changed_path)
        {
            continue;
        }
        selected_paths.insert(missing_changed_path.clone());
        selected.push(Candidate {
            path: missing_changed_path.clone(),
            language: language_for_path(missing_changed_path),
            changed: true,
            score: 9_000,
            anchors: Vec::new(),
        });
    }
    for candidate in candidates {
        if selected.len() >= max_candidates {
            break;
        }
        if selected_paths.insert(candidate.path.clone()) {
            selected.push(candidate);
        }
    }
    selected
}

fn trim_to_token_budget(
    repo: &Path,
    prompt: &str,
    selected: &mut Vec<Candidate>,
    changed_set: &BTreeSet<String>,
    max_output_tokens: usize,
) {
    loop {
        let selected_changed = selected
            .iter()
            .filter(|candidate| candidate.changed)
            .map(|candidate| candidate.path.clone())
            .collect::<BTreeSet<_>>();
        let selected_changed_paths = selected_changed.iter().cloned().collect::<Vec<_>>();
        let missed_changed_paths = changed_set
            .difference(&selected_changed)
            .cloned()
            .collect::<Vec<_>>();
        let packet = render_packet(
            repo,
            prompt,
            selected,
            &selected_changed_paths,
            &missed_changed_paths,
        );
        if approx_tokens(&packet) <= max_output_tokens {
            break;
        }
        let Some(index) = selected.iter().rposition(|candidate| !candidate.changed) else {
            break;
        };
        selected.remove(index);
    }
}

fn render_packet(
    repo: &Path,
    prompt: &str,
    selected: &[Candidate],
    selected_changed_paths: &[String],
    missed_changed_paths: &[String],
) -> String {
    let mut lines = vec![
        format!(
            "<repo_context_scout_lab repo=\"{}\" selected=\"{}\" selected_changed=\"{}\" missed_changed=\"{}\">",
            repo.file_name().unwrap_or_default().to_string_lossy(),
            selected.len(),
            selected_changed_paths.len(),
            missed_changed_paths.len()
        ),
        format!("prompt: {}", truncate(prompt, 140)),
    ];
    for (index, candidate) in selected.iter().enumerate() {
        lines.push(format!(
            "- {} score={} changed={} lang={}",
            candidate.path, candidate.score, candidate.changed, candidate.language
        ));
        let anchor_limit = if index < 8 { 1 } else { 0 };
        for anchor in candidate.anchors.iter().take(anchor_limit) {
            lines.push(format!("  {anchor}"));
        }
    }
    lines.push("</repo_context_scout_lab>".to_string());
    lines.join("\n")
}

fn prompt_tokens(prompt: &str) -> Vec<String> {
    prompt
        .split(|ch: char| !ch.is_ascii_alphanumeric() && ch != '_')
        .map(str::trim)
        .filter(|token| token.len() >= 3)
        .map(str::to_ascii_lowercase)
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}

fn is_changed_focused(prompt: &str) -> bool {
    let lower = prompt.to_ascii_lowercase();
    [
        "bug",
        "build",
        "change",
        "changes",
        "fix",
        "implement",
        "patch",
        "refactor",
        "review",
        "test",
        "update",
    ]
    .iter()
    .any(|needle| lower.contains(needle))
}

fn language_for_path(path: &str) -> String {
    let lower = path.to_ascii_lowercase();
    if lower.ends_with(".rs") {
        "rust"
    } else if lower.ends_with(".ps1") || lower.ends_with(".psm1") || lower.ends_with(".psd1") {
        "powershell"
    } else if lower.ends_with(".c")
        || lower.ends_with(".cc")
        || lower.ends_with(".cpp")
        || lower.ends_with(".cxx")
        || lower.ends_with(".h")
        || lower.ends_with(".hpp")
        || lower.ends_with(".hh")
        || lower.ends_with(".hxx")
    {
        "cpp"
    } else if lower.ends_with(".py") {
        "python"
    } else if lower.ends_with(".ts") || lower.ends_with(".tsx") || lower.ends_with(".js") {
        "typescript"
    } else if lower.ends_with(".toml") {
        "toml"
    } else if lower.ends_with(".md") {
        "markdown"
    } else {
        "unknown"
    }
    .to_string()
}

fn anchors_for_content(content: &str, language: &str) -> Vec<String> {
    content
        .lines()
        .map(str::trim)
        .filter(|line| match language {
            "rust" => {
                line.starts_with("pub ")
                    || line.starts_with("fn ")
                    || line.starts_with("impl ")
                    || line.starts_with("struct ")
                    || line.starts_with("enum ")
                    || line.starts_with("trait ")
                    || line.starts_with("use ")
            }
            "powershell" => {
                line.starts_with("function ")
                    || line.starts_with("param(")
                    || line.starts_with("class ")
                    || line.starts_with("Import-Module")
            }
            "cpp" => {
                line.starts_with("#include")
                    || line.starts_with("namespace ")
                    || line.starts_with("class ")
                    || line.starts_with("struct ")
                    || line.starts_with("enum ")
                    || (line.contains('(') && line.ends_with('{'))
            }
            "python" => {
                line.starts_with("def ")
                    || line.starts_with("async def ")
                    || line.starts_with("class ")
                    || line.starts_with("import ")
                    || line.starts_with("from ")
            }
            "typescript" => {
                line.starts_with("export ")
                    || line.starts_with("import ")
                    || line.starts_with("class ")
                    || line.starts_with("interface ")
                    || line.starts_with("function ")
            }
            _ => false,
        })
        .take(8)
        .map(|line| truncate(line, 160))
        .collect()
}

fn important_repo_file(path: &str) -> bool {
    matches!(
        path,
        "AGENTS.md" | "Cargo.toml" | "package.json" | "pyproject.toml" | "README.md"
    )
}

fn markdown_report(report: &ScoutReport) -> String {
    let mut lines = vec![
        "# Scout Lab".to_string(),
        String::new(),
        format!("- repo: `{}`", report.repo),
        format!("- verdict: `{}`", report.verdict),
        format!("- packet tokens: {}", report.packet_tokens),
        format!(
            "- changed coverage: {:.1}% ({}/{})",
            report.changed_coverage_percent,
            report.selected_changed_paths.len(),
            report.changed_path_count
        ),
        format!("- generated paths skipped: {}", report.generated_paths_seen),
        String::new(),
        "| path | score | changed | language |".to_string(),
        "| --- | ---: | --- | --- |".to_string(),
    ];
    for candidate in &report.selected {
        lines.push(format!(
            "| `{}` | {} | {} | {} |",
            candidate.path, candidate.score, candidate.changed, candidate.language
        ));
    }
    lines.join("\n")
}

fn truncate(text: &str, max_chars: usize) -> String {
    let mut output = String::new();
    for (index, ch) in text.chars().enumerate() {
        if index >= max_chars {
            output.push_str("...");
            break;
        }
        output.push(ch);
    }
    output
}
