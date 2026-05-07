use anyhow::Context;
use clap::Parser;
use context_reducer_lab::{
    append_jsonl, approx_tokens, current_lab_root, normalize_slashes, repo_label, run_command,
    timestamp_label, write_json_report, write_markdown_report,
};
use serde::Serialize;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

const MAX_RENDERED_LINE_CHARS: usize = 220;

#[derive(Parser, Debug)]
struct Args {
    #[arg(long)]
    repo: PathBuf,
    #[arg(long)]
    pattern: String,
    #[arg(long = "path")]
    paths: Vec<String>,
    #[arg(long = "glob")]
    globs: Vec<String>,
    #[arg(long, default_value_t = 50)]
    max_files: usize,
    #[arg(long, default_value_t = 5)]
    max_matches_per_file: usize,
    #[arg(long, default_value = "search_text_lab")]
    report_name: String,
    #[arg(long)]
    json: bool,
}

#[derive(Debug, Clone, Serialize)]
struct SearchMatch {
    line_number: u64,
    line: String,
}

#[derive(Debug, Clone, Serialize)]
struct FileMatches {
    path: String,
    matches: Vec<SearchMatch>,
}

#[derive(Debug, Clone, Serialize)]
struct CandidateResult {
    files: Vec<FileMatches>,
    files_omitted_lower_bound: usize,
}

#[derive(Debug, Clone, Serialize)]
struct SearchReport {
    schema: &'static str,
    timestamp: String,
    repo: String,
    pattern: String,
    paths: Vec<String>,
    globs: Vec<String>,
    max_files: usize,
    max_matches_per_file: usize,
    baseline_tokens: usize,
    candidate_tokens: usize,
    saved_tokens: isize,
    saved_percent: f64,
    baseline_file_count: usize,
    candidate_file_count: usize,
    missing_baseline_files: Vec<String>,
    fallback_required: bool,
    fallback_reasons: Vec<String>,
    verdict: String,
    candidate_output: String,
}

fn main() -> anyhow::Result<()> {
    let args = Args::parse();
    let repo = args
        .repo
        .canonicalize()
        .with_context(|| format!("repo does not exist: {}", args.repo.display()))?;

    let baseline_text = run_rg_text(
        &repo,
        &args.pattern,
        &args.globs,
        &args.paths,
        /*max_matches_per_file*/ None,
    )?;
    let baseline_files = run_rg_file_set(&repo, &args.pattern, &args.globs, &args.paths)?;
    let candidate = run_candidate(
        &repo,
        &args.pattern,
        &args.globs,
        &args.paths,
        args.max_files,
        args.max_matches_per_file,
    )?;
    let candidate_output = render_candidate(
        &repo,
        &args.pattern,
        &args.globs,
        &args.paths,
        args.max_matches_per_file,
        &candidate,
    );
    let candidate_files = candidate
        .files
        .iter()
        .map(|file| file.path.clone())
        .collect::<BTreeSet<_>>();
    let missing_baseline_files = baseline_files
        .difference(&candidate_files)
        .cloned()
        .collect::<Vec<_>>();
    let baseline_tokens = approx_tokens(&baseline_text);
    let candidate_tokens = approx_tokens(&candidate_output);
    let saved_tokens = baseline_tokens as isize - candidate_tokens as isize;
    let saved_percent = if baseline_tokens == 0 {
        0.0
    } else {
        saved_tokens as f64 * 100.0 / baseline_tokens as f64
    };
    let fallback_reasons = fallback_reasons(&candidate, args.max_matches_per_file);
    let fallback_required = !fallback_reasons.is_empty();
    let verdict = if !missing_baseline_files.is_empty() && !fallback_required {
        "fail_missing_files"
    } else if fallback_required {
        "fallback_required"
    } else if saved_tokens >= 32 && saved_percent >= 30.0 {
        "pass"
    } else {
        "fail_savings"
    }
    .to_string();

    let report = SearchReport {
        schema: "context_reducer_lab.search_text.v1",
        timestamp: timestamp_label(),
        repo: repo_label(&repo),
        pattern: args.pattern,
        paths: args.paths,
        globs: args.globs,
        max_files: args.max_files,
        max_matches_per_file: args.max_matches_per_file,
        baseline_tokens,
        candidate_tokens,
        saved_tokens,
        saved_percent,
        baseline_file_count: baseline_files.len(),
        candidate_file_count: candidate_files.len(),
        missing_baseline_files,
        fallback_required,
        fallback_reasons,
        verdict,
        candidate_output,
    };

    let lab_root = current_lab_root()?;
    write_json_report(&lab_root, &args.report_name, &report)?;
    write_markdown_report(&lab_root, &args.report_name, &markdown_report(&report))?;
    append_jsonl(&lab_root, "search_text_lab", &report)?;
    if args.json {
        println!("{}", serde_json::to_string_pretty(&report)?);
    } else {
        println!("{}", markdown_report(&report));
    }
    Ok(())
}

fn run_rg_text(
    repo: &std::path::Path,
    pattern: &str,
    globs: &[String],
    paths: &[String],
    max_matches_per_file: Option<usize>,
) -> anyhow::Result<String> {
    let output = run_command(
        repo,
        "rg",
        &rg_args_text(pattern, globs, paths, max_matches_per_file),
    )?;
    if output.code == Some(0) || output.code == Some(1) {
        Ok(output.stdout)
    } else {
        anyhow::bail!("rg text failed: {}", output.stderr.trim());
    }
}

fn run_rg_file_set(
    repo: &std::path::Path,
    pattern: &str,
    globs: &[String],
    paths: &[String],
) -> anyhow::Result<BTreeSet<String>> {
    let output = run_command(repo, "rg", &rg_args_json(pattern, globs, paths, None))?;
    if output.code != Some(0) && output.code != Some(1) {
        anyhow::bail!("rg json failed: {}", output.stderr.trim());
    }
    Ok(parse_matches(&output.stdout)
        .into_keys()
        .collect::<BTreeSet<_>>())
}

fn run_candidate(
    repo: &std::path::Path,
    pattern: &str,
    globs: &[String],
    paths: &[String],
    max_files: usize,
    max_matches_per_file: usize,
) -> anyhow::Result<CandidateResult> {
    let output = run_command(
        repo,
        "rg",
        &rg_args_json(pattern, globs, paths, Some(max_matches_per_file + 1)),
    )?;
    if output.code != Some(0) && output.code != Some(1) {
        anyhow::bail!("rg candidate failed: {}", output.stderr.trim());
    }
    let parsed = parse_matches(&output.stdout);
    let mut files = Vec::new();
    let mut files_omitted_lower_bound = 0usize;
    for (path, matches) in parsed {
        if files.len() < max_files {
            files.push(FileMatches { path, matches });
        } else {
            files_omitted_lower_bound += 1;
        }
    }
    Ok(CandidateResult {
        files,
        files_omitted_lower_bound,
    })
}

fn rg_args_text(
    pattern: &str,
    globs: &[String],
    paths: &[String],
    max_matches_per_file: Option<usize>,
) -> Vec<String> {
    let mut args = vec![
        "-n".to_string(),
        "--color".to_string(),
        "never".to_string(),
        "--no-heading".to_string(),
    ];
    if let Some(max) = max_matches_per_file {
        args.push("--max-count".to_string());
        args.push(max.to_string());
    }
    add_globs_and_pattern(&mut args, pattern, globs, paths);
    args
}

fn rg_args_json(
    pattern: &str,
    globs: &[String],
    paths: &[String],
    max_matches_per_file: Option<usize>,
) -> Vec<String> {
    let mut args = vec![
        "--json".to_string(),
        "--line-number".to_string(),
        "--color".to_string(),
        "never".to_string(),
        "--max-columns".to_string(),
        MAX_RENDERED_LINE_CHARS.to_string(),
        "--max-columns-preview".to_string(),
    ];
    if let Some(max) = max_matches_per_file {
        args.push("--max-count".to_string());
        args.push(max.to_string());
    }
    add_globs_and_pattern(&mut args, pattern, globs, paths);
    args
}

fn add_globs_and_pattern(
    args: &mut Vec<String>,
    pattern: &str,
    globs: &[String],
    paths: &[String],
) {
    for glob in globs.iter().filter(|glob| !glob.is_empty()) {
        args.push("--glob".to_string());
        args.push(glob.clone());
    }
    args.push("--".to_string());
    args.push(pattern.to_string());
    args.extend(paths.iter().filter(|path| !path.is_empty()).cloned());
}

fn parse_matches(output: &str) -> BTreeMap<String, Vec<SearchMatch>> {
    let mut files = BTreeMap::<String, Vec<SearchMatch>>::new();
    for line in output.lines() {
        let Ok(value) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        if value.get("type").and_then(Value::as_str) != Some("match") {
            continue;
        }
        let Some(data) = value.get("data") else {
            continue;
        };
        let Some(path) = data
            .get("path")
            .and_then(|path| path.get("text"))
            .and_then(Value::as_str)
        else {
            continue;
        };
        let line_number = data
            .get("line_number")
            .and_then(Value::as_u64)
            .unwrap_or_default();
        let text = data
            .get("lines")
            .and_then(|lines| lines.get("text"))
            .and_then(Value::as_str)
            .unwrap_or_default()
            .trim_end()
            .to_string();
        files
            .entry(normalize_slashes(path))
            .or_default()
            .push(SearchMatch {
                line_number,
                line: text,
            });
    }
    files
}

fn render_candidate(
    repo: &std::path::Path,
    pattern: &str,
    globs: &[String],
    paths: &[String],
    max_matches_per_file: usize,
    result: &CandidateResult,
) -> String {
    let total_matches_shown = result
        .files
        .iter()
        .map(|file| file.matches.len().min(max_matches_per_file))
        .sum::<usize>();
    let matches_omitted_lower_bound = result
        .files
        .iter()
        .map(|file| file.matches.len().saturating_sub(max_matches_per_file))
        .sum::<usize>();
    let mut lines = vec![
        "search_text_lab".to_string(),
        format!(
            "repo: {}",
            repo.file_name().unwrap_or_default().to_string_lossy()
        ),
        format!("pattern: {}", truncate(pattern, 160)),
        format!("files: {}", result.files.len()),
        format!("matches: {total_matches_shown}"),
        format!("max_matches_per_file: {max_matches_per_file}"),
    ];
    if !globs.is_empty() {
        lines.push(format!("globs: {}", globs.join(", ")));
    }
    if !paths.is_empty() {
        lines.push(format!("paths: {}", paths.join(", ")));
    }
    let path_prefix = common_path_prefix(&result.files);
    if !path_prefix.is_empty() {
        lines.push(format!("path_prefix: {path_prefix}"));
    }
    let fallback = fallback_reasons(result, max_matches_per_file);
    if !fallback.is_empty() {
        lines.push("fallback_required: true".to_string());
        lines.push(format!("fallback_reason: {}", fallback.join(",")));
    }
    if matches_omitted_lower_bound > 0 {
        lines.push(format!(
            "matches_omitted_lower_bound: {matches_omitted_lower_bound}"
        ));
    }
    if result.files_omitted_lower_bound > 0 {
        lines.push(format!(
            "files_omitted_lower_bound: {}",
            result.files_omitted_lower_bound
        ));
    }
    let repeated_groups = repeated_line_groups(result, max_matches_per_file, &path_prefix);
    let grouped_positions = repeated_groups
        .values()
        .flat_map(|positions| positions.iter().cloned())
        .collect::<BTreeSet<_>>();
    for (line, positions) in repeated_groups {
        lines.push(format!(
            "text: {}",
            truncate(&line, MAX_RENDERED_LINE_CHARS)
        ));
        lines.push(format!("at: {}", positions.join(", ")));
    }
    for file in &result.files {
        let ungrouped = file
            .matches
            .iter()
            .take(max_matches_per_file)
            .filter(|search_match| {
                !grouped_positions.contains(&format!(
                    "{}:L{}",
                    render_path(&file.path, &path_prefix),
                    search_match.line_number
                ))
            })
            .collect::<Vec<_>>();
        if ungrouped.is_empty() {
            continue;
        }
        if ungrouped.len() == 1 {
            let search_match = ungrouped[0];
            lines.push(format!(
                "{}:L{} {}",
                render_path(&file.path, &path_prefix),
                search_match.line_number,
                truncate(&search_match.line, MAX_RENDERED_LINE_CHARS)
            ));
            continue;
        }
        lines.push(format!("file: {}", render_path(&file.path, &path_prefix)));
        for search_match in ungrouped {
            lines.push(format!(
                "L{} {}",
                search_match.line_number,
                truncate(&search_match.line, MAX_RENDERED_LINE_CHARS)
            ));
        }
    }
    lines.join("\n")
}

fn repeated_line_groups(
    result: &CandidateResult,
    max_matches_per_file: usize,
    path_prefix: &str,
) -> BTreeMap<String, Vec<String>> {
    let mut groups = BTreeMap::<String, Vec<String>>::new();
    for file in &result.files {
        for search_match in file.matches.iter().take(max_matches_per_file) {
            let line = search_match.line.trim().to_string();
            groups.entry(line).or_default().push(format!(
                "{}:L{}",
                render_path(&file.path, path_prefix),
                search_match.line_number
            ));
        }
    }
    groups
        .into_iter()
        .filter(|(_, positions)| positions.len() >= 3)
        .collect()
}

fn common_path_prefix(files: &[FileMatches]) -> String {
    let mut iter = files.iter().map(|file| file.path.as_str());
    let Some(first) = iter.next() else {
        return String::new();
    };
    let mut prefix = first.to_string();
    for path in iter {
        let mut byte_len = 0usize;
        for ((index, left), right) in prefix.char_indices().zip(path.chars()) {
            if left != right {
                break;
            }
            byte_len = index + left.len_utf8();
        }
        prefix.truncate(byte_len);
    }
    if let Some(index) = prefix.rfind('/') {
        prefix.truncate(index + 1);
    } else {
        prefix.clear();
    }
    if prefix.len() < 10 {
        return String::new();
    }
    prefix
}

fn render_path(path: &str, prefix: &str) -> String {
    path.strip_prefix(prefix).unwrap_or(path).to_string()
}

fn fallback_reasons(result: &CandidateResult, max_matches_per_file: usize) -> Vec<String> {
    let mut reasons = Vec::new();
    if result.files_omitted_lower_bound > 0 {
        reasons.push("max_files".to_string());
    }
    if result
        .files
        .iter()
        .any(|file| file.matches.len() > max_matches_per_file)
    {
        reasons.push("max_matches_per_file".to_string());
    }
    reasons
}

fn markdown_report(report: &SearchReport) -> String {
    format!(
        "# Search Text Lab\n\n- repo: `{}`\n- pattern: `{}`\n- verdict: `{}`\n- baseline tokens: {}\n- candidate tokens: {}\n- saved: {} ({:.1}%)\n- baseline files: {}\n- candidate files: {}\n- fallback: {}\n- missing baseline files: {}\n",
        report.repo,
        report.pattern,
        report.verdict,
        report.baseline_tokens,
        report.candidate_tokens,
        report.saved_tokens,
        report.saved_percent,
        report.baseline_file_count,
        report.candidate_file_count,
        report.fallback_required,
        report.missing_baseline_files.len()
    )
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
