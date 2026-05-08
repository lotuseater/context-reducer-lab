use anyhow::Context;
use clap::Parser;
use context_reducer_lab::{
    append_jsonl, approx_tokens, current_lab_root, git_changed_paths, important_repo_file,
    is_candidate_file, is_generated_path, normalize_slashes, path_set_from_reducer_output,
    prompt_terms, read_text_lossy, timestamp_label, truncate, write_json_report,
    write_markdown_report,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};
use walkdir::WalkDir;

const DEFAULT_CODEX_REPO: &str = "C:\\Users\\Oleh\\Documents\\GitHub\\open_ai\\codex";
const DEFAULT_SERENA_REPO: &str =
    "C:\\Users\\Oleh\\Documents\\GitHub\\agent-context-tools-lab\\serena";
const DEFAULT_SERIAL_REPO: &str =
    "C:\\Users\\Oleh\\Documents\\GitHub\\Serial_to_Google_Doc_topdown";
const SERENA_COLD_LIMIT_MS: u128 = 120_000;
const SERENA_WARM_LIMIT_MS: u128 = 20_000;

#[derive(Parser, Debug)]
struct Args {
    #[arg(long, default_value = "cases/serena_benchmark_cases.json")]
    cases: PathBuf,
    #[arg(long = "repo")]
    repos: Vec<String>,
    #[arg(long)]
    serena_python: Option<PathBuf>,
    #[arg(long, default_value = "scripts/serena_symbol_probe.py")]
    serena_probe: PathBuf,
    #[arg(long)]
    report_name: Option<String>,
    #[arg(long, default_value_t = 16)]
    max_candidates: usize,
    #[arg(long, default_value_t = 120)]
    serena_timeout_seconds: u64,
    #[arg(long)]
    json: bool,
}

#[derive(Debug, Clone, Deserialize)]
struct SuiteCase {
    name: String,
    repo: String,
    prompt: String,
    required_paths: Vec<String>,
    patterns: Vec<String>,
    expected_serena: SerenaExpectation,
    #[serde(default = "default_skip_expectation")]
    expected_serena_search: SerenaExpectation,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
enum SerenaExpectation {
    Use,
    Skip,
}

fn default_skip_expectation() -> SerenaExpectation {
    SerenaExpectation::Skip
}

#[derive(Debug, Clone)]
struct RepoSpec {
    label: String,
    path: PathBuf,
}

#[derive(Debug, Clone)]
struct FileInfo {
    path: String,
    text_lower: String,
    changed: bool,
}

#[derive(Debug, Clone)]
struct Candidate {
    path: String,
    score: f64,
    reasons: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
struct SerenaCompareReport {
    schema: &'static str,
    timestamp: String,
    cases_path: String,
    serena_python: String,
    probe_path: String,
    max_candidates: usize,
    records: Vec<SerenaRecord>,
    summaries: Vec<StrategySummary>,
    promotion: PromotionDecision,
    search_promotion: PromotionDecision,
}

#[derive(Debug, Clone, Serialize)]
struct SerenaRecord {
    case_name: String,
    repo: String,
    strategy: String,
    expected_serena: SerenaExpectation,
    gate: GateDecision,
    baseline_tokens: usize,
    candidate_tokens: usize,
    saved_percent: f64,
    latency_ms: u128,
    coverage_percent: f64,
    selected_paths: Vec<String>,
    missing_required_paths: Vec<String>,
    verdict: String,
    notes: Vec<String>,
    errors: Vec<String>,
    output_excerpt: String,
}

#[derive(Debug, Clone, Serialize)]
struct StrategySummary {
    strategy: String,
    records: usize,
    positive_records: usize,
    negative_records: usize,
    avg_positive_coverage: f64,
    avg_saved_percent: f64,
    negative_prompt_injections: usize,
    serena_successes: usize,
    max_latency_ms: u128,
    verdict: String,
}

#[derive(Debug, Clone, Serialize)]
struct PromotionDecision {
    promote: bool,
    recommended_strategy: String,
    reason: String,
    thresholds: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
struct GateDecision {
    use_serena: bool,
    reason: String,
}

#[derive(Debug, Clone)]
struct ProcessResult {
    code: Option<i32>,
    stdout: String,
    stderr: String,
    timed_out: bool,
    latency_ms: u128,
}

fn main() -> anyhow::Result<()> {
    let args = Args::parse();
    let lab_root = current_lab_root()?;
    let cases_path = absolutize(&lab_root, &args.cases);
    let probe_path = absolutize(&lab_root, &args.serena_probe);
    let cases = load_cases(&cases_path)?;
    let repos = load_repos(&args.repos, &lab_root);
    let serena_python = args
        .serena_python
        .clone()
        .unwrap_or_else(default_serena_python);

    let timestamp = timestamp_label();
    let report_name = args
        .report_name
        .clone()
        .unwrap_or_else(|| format!("serena-compare-{timestamp}"));
    let artifact_dir = lab_root.join("reports").join(&report_name);
    fs::create_dir_all(&artifact_dir)
        .with_context(|| format!("failed to create {}", artifact_dir.display()))?;

    let mut records = Vec::new();
    let mut file_cache = BTreeMap::<String, Vec<FileInfo>>::new();

    for case in &cases {
        let Some(repo) = repos.iter().find(|repo| repo.label == case.repo) else {
            records.push(skipped_record(case, &case.repo, "missing_repo"));
            continue;
        };
        if !repo.path.exists() {
            records.push(skipped_record(case, &repo.label, "repo_path_missing"));
            continue;
        }
        if !file_cache.contains_key(&repo.label) {
            file_cache.insert(repo.label.clone(), collect_files(&repo.path)?);
        }
        let files = file_cache.get(&repo.label).expect("file cache populated");
        let case_dir = artifact_dir.join(format!("{}__{}", repo.label, safe_name(&case.name)));
        fs::create_dir_all(&case_dir)
            .with_context(|| format!("failed to create {}", case_dir.display()))?;

        let first_moves = rank_first_moves(case, files, args.max_candidates);
        let graphify = rank_graphify_scout(case, files, args.max_candidates);
        let hybrid_seed = graphify
            .iter()
            .filter(|candidate| is_symbol_analyzable_path(&candidate.path))
            .take(12)
            .map(|candidate| candidate.path.clone())
            .collect::<Vec<_>>();

        records.push(path_record(
            case,
            repo,
            "first_moves",
            &first_moves,
            0,
            Vec::new(),
            Vec::new(),
            "repo-history/path-prior style first-read ranking",
        ));
        records.push(path_record(
            case,
            repo,
            "graphify_scout",
            &graphify,
            0,
            Vec::new(),
            Vec::new(),
            "Graphify/Aider-style repo-map scout using prompt terms, symbols, and path structure",
        ));

        records.push(serena_record(
            case,
            repo,
            "serena",
            &serena_python,
            &probe_path,
            &case_dir,
            &[],
            args.serena_timeout_seconds,
        ));
        records.push(serena_record(
            case,
            repo,
            "hybrid_graphify_serena",
            &serena_python,
            &probe_path,
            &case_dir,
            &hybrid_seed,
            args.serena_timeout_seconds,
        ));

        records.push(rg_search_record(case, repo, "rg_raw_search", false));
        records.push(rg_search_record(case, repo, "search_text", true));
        records.push(serena_search_record(
            case,
            repo,
            "serena_search_tool",
            &serena_python,
            &probe_path,
            &case_dir,
            false,
            args.serena_timeout_seconds,
        ));
        records.push(serena_search_record(
            case,
            repo,
            "serena_search_symbol_chain",
            &serena_python,
            &probe_path,
            &case_dir,
            true,
            args.serena_timeout_seconds,
        ));
    }

    let summaries = summarize(&records);
    let promotion = decide_promotion(&summaries);
    let search_promotion = decide_search_promotion(&summaries);
    let report = SerenaCompareReport {
        schema: "context_reducer_lab.serena_compare.v1",
        timestamp,
        cases_path: cases_path.display().to_string(),
        serena_python: serena_python.display().to_string(),
        probe_path: probe_path.display().to_string(),
        max_candidates: args.max_candidates,
        records,
        summaries,
        promotion,
        search_promotion,
    };

    let json_path = write_json_report(&lab_root, &report_name, &report)?;
    let md_path = write_markdown_report(&lab_root, &report_name, &markdown_report(&report))?;
    append_jsonl(&lab_root, "serena_compare", &report)?;

    if args.json {
        println!("{}", serde_json::to_string_pretty(&report)?);
    } else {
        println!("{}", markdown_report(&report));
        println!();
        println!("JSON: {}", json_path.display());
        println!("Markdown: {}", md_path.display());
    }
    Ok(())
}

fn absolutize(root: &Path, path: &Path) -> PathBuf {
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        root.join(path)
    }
}

fn default_serena_python() -> PathBuf {
    let appdata = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("C:\\Users\\Oleh\\AppData\\Roaming"));
    let uv_python = appdata
        .join("uv")
        .join("tools")
        .join("serena-agent")
        .join("Scripts")
        .join("python.exe");
    if uv_python.exists() {
        uv_python
    } else {
        PathBuf::from("python")
    }
}

fn load_cases(path: &Path) -> anyhow::Result<Vec<SuiteCase>> {
    let content =
        read_text_lossy(path).with_context(|| format!("failed to load {}", path.display()))?;
    serde_json::from_str(&content).with_context(|| format!("failed to parse {}", path.display()))
}

fn load_repos(overrides: &[String], lab_root: &Path) -> Vec<RepoSpec> {
    let mut repos = BTreeMap::from([
        ("codex".to_string(), PathBuf::from(DEFAULT_CODEX_REPO)),
        ("serena".to_string(), PathBuf::from(DEFAULT_SERENA_REPO)),
        ("context-reducer-lab".to_string(), lab_root.to_path_buf()),
        (
            "Serial_to_Google_Doc_topdown".to_string(),
            PathBuf::from(DEFAULT_SERIAL_REPO),
        ),
    ]);
    for override_spec in overrides {
        if let Some((label, path)) = override_spec.split_once('=') {
            repos.insert(label.to_string(), PathBuf::from(path));
        }
    }
    repos
        .into_iter()
        .map(|(label, path)| RepoSpec { label, path })
        .collect()
}

fn collect_files(repo: &Path) -> anyhow::Result<Vec<FileInfo>> {
    let changed_paths = git_changed_paths(repo)
        .unwrap_or_default()
        .into_iter()
        .collect::<BTreeSet<_>>();
    let mut files = Vec::new();
    for entry in WalkDir::new(repo).follow_links(false).into_iter() {
        let entry = entry?;
        if !entry.file_type().is_file() {
            continue;
        }
        let rel = normalize_slashes(
            entry
                .path()
                .strip_prefix(repo)
                .unwrap_or(entry.path())
                .display()
                .to_string(),
        );
        if is_generated_path(&rel) || !is_candidate_file(&rel) {
            continue;
        }
        let metadata = entry.metadata()?;
        if metadata.len() > 1_500_000 {
            continue;
        }
        let content = read_text_lossy(entry.path()).unwrap_or_default();
        let lower_content = content.to_ascii_lowercase();
        files.push(FileInfo {
            path: rel.clone(),
            text_lower: lower_content,
            changed: changed_paths.contains(&rel),
        });
    }
    Ok(files)
}

fn rank_first_moves(case: &SuiteCase, files: &[FileInfo], max_candidates: usize) -> Vec<Candidate> {
    let prompt_lower = normalize_slashes(&case.prompt).to_ascii_lowercase();
    let terms = prompt_terms(&case.prompt);
    let mut candidates = files
        .iter()
        .filter_map(|file| {
            let lower_path = file.path.to_ascii_lowercase();
            let file_name = lower_path.rsplit('/').next().unwrap_or_default();
            let mut score = 0.0;
            let mut reasons = Vec::new();
            if prompt_lower.contains(&lower_path) {
                score += 1000.0;
                reasons.push("explicit path mention".to_string());
            } else if file_name.len() >= 5 && prompt_lower.contains(file_name) {
                score += 300.0;
                reasons.push("filename mention".to_string());
            }
            let path_hits = terms
                .iter()
                .filter(|term| lower_path.contains(term.as_str()))
                .count();
            if path_hits > 0 {
                score += path_hits as f64 * 65.0;
                reasons.push("prompt/path term overlap".to_string());
            }
            if file.changed {
                score += 90.0;
                reasons.push("changed path".to_string());
            }
            if important_repo_file(&file.path) {
                score += 25.0;
                reasons.push("repo entrypoint".to_string());
            }
            if score <= 0.0 {
                return None;
            }
            Some(Candidate {
                path: file.path.clone(),
                score,
                reasons,
            })
        })
        .collect::<Vec<_>>();
    sort_candidates(&mut candidates, max_candidates);
    candidates
}

fn rank_graphify_scout(
    case: &SuiteCase,
    files: &[FileInfo],
    max_candidates: usize,
) -> Vec<Candidate> {
    let prompt_term_list = prompt_terms(&case.prompt);
    let pattern_terms = case
        .patterns
        .iter()
        .flat_map(|pattern| prompt_terms(pattern))
        .collect::<BTreeSet<_>>();
    let mut candidates = files
        .iter()
        .filter_map(|file| {
            let lower_path = file.path.to_ascii_lowercase();
            let mut score = 0.0;
            let mut reasons = Vec::new();
            for pattern in &case.patterns {
                let pattern_lower = pattern.to_ascii_lowercase();
                if lower_path.contains(&pattern_lower) || file.text_lower.contains(&pattern_lower) {
                    score += 400.0;
                    reasons.push(format!("pattern `{pattern}`"));
                }
            }
            let content_hits = prompt_term_list
                .iter()
                .chain(pattern_terms.iter())
                .filter(|term| {
                    lower_path.contains(term.as_str()) || file.text_lower.contains(term.as_str())
                })
                .count();
            if content_hits > 0 {
                score += content_hits as f64 * 35.0;
                reasons.push("prompt/content term overlap".to_string());
            }
            let prompt_hits = prompt_term_list
                .iter()
                .filter(|term| {
                    lower_path.contains(term.as_str()) || file.text_lower.contains(term.as_str())
                })
                .count();
            if prompt_hits > 0 {
                score += prompt_hits as f64 * 40.0;
            }
            if file.changed {
                score += 60.0;
                reasons.push("changed path".to_string());
            }
            if score <= 0.0 {
                return None;
            }
            Some(Candidate {
                path: file.path.clone(),
                score,
                reasons,
            })
        })
        .collect::<Vec<_>>();
    sort_candidates(&mut candidates, max_candidates);
    candidates
}

fn sort_candidates(candidates: &mut Vec<Candidate>, max_candidates: usize) {
    candidates.sort_by(|left, right| {
        right
            .score
            .partial_cmp(&left.score)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| left.path.cmp(&right.path))
    });
    candidates.truncate(max_candidates);
}

fn rg_search_record(
    case: &SuiteCase,
    repo: &RepoSpec,
    strategy: &str,
    capped: bool,
) -> SerenaRecord {
    let start = Instant::now();
    let mut selected = BTreeSet::<String>::new();
    let mut raw_output = String::new();
    let mut errors = Vec::new();
    let mut notes = Vec::new();
    for pattern in &case.patterns {
        let output = run_rg_pattern(&repo.path, pattern, Duration::from_secs(45));
        if output.timed_out {
            errors.push(format!("rg_timed_out:{pattern}"));
        }
        if !matches!(output.code, Some(0) | Some(1)) {
            errors.push(format!("rg_exit_{:?}:{pattern}", output.code));
        }
        if !output.stderr.trim().is_empty() {
            notes.push(format!(
                "stderr:{pattern}:{}",
                truncate(output.stderr.trim(), 300)
            ));
        }
        if capped {
            let rendered = render_search_text_like(pattern, &output.stdout, 50, 5);
            selected.extend(path_set_from_reducer_output(&rendered));
            raw_output.push_str(&rendered);
        } else {
            selected.extend(paths_from_rg_text(&output.stdout));
            raw_output.push_str(&output.stdout);
        }
        raw_output.push('\n');
    }
    let description = if capped {
        "current Codex-style grouped/capped search_text output"
    } else {
        "raw rg -n output currently used by agents for code search"
    };
    let mut notes = notes;
    notes.push(description.to_string());
    record_from_paths_with_tokens(
        case,
        repo,
        strategy,
        GateDecision {
            use_serena: false,
            reason: "non-serena search baseline".to_string(),
        },
        selected.into_iter().collect(),
        start.elapsed().as_millis(),
        notes,
        errors,
        truncate(&raw_output, 3000),
        Some(approx_tokens(&raw_output)),
        case.expected_serena_search,
    )
}

fn serena_search_record(
    case: &SuiteCase,
    repo: &RepoSpec,
    strategy: &str,
    serena_python: &Path,
    probe_path: &Path,
    case_dir: &Path,
    chain_symbols: bool,
    timeout_seconds: u64,
) -> SerenaRecord {
    let gate = serena_search_gate(case);
    if !gate.use_serena {
        return strategy_skipped_record_with_expectation(
            case,
            repo,
            strategy,
            gate,
            case.expected_serena_search,
        );
    }

    let cache_dir = case_dir.join(format!("{strategy}_cache"));
    let mut args = vec![
        probe_path.display().to_string(),
        "--repo".to_string(),
        repo.path.display().to_string(),
        "--project-cache-root".to_string(),
        cache_dir.display().to_string(),
    ];
    for pattern in &case.patterns {
        args.push("--search-pattern".to_string());
        args.push(pattern.to_string());
        if chain_symbols {
            args.push("--symbol".to_string());
            args.push(pattern.to_string());
        }
    }
    if chain_symbols {
        args.push("--chain-symbols".to_string());
    }
    let process = run_process_timeout(
        serena_python,
        &args,
        &repo.path,
        Duration::from_secs(timeout_seconds),
    );
    let mut notes = Vec::new();
    let mut errors = Vec::new();
    let mut selected = BTreeSet::new();
    let mut output_excerpt = truncate(&process.stdout, 3000);
    let mut candidate_tokens: Option<usize> = None;

    if process.timed_out {
        errors.push(format!("serena_search_timed_out_after_{timeout_seconds}s"));
    }
    if process.code != Some(0) {
        errors.push(format!("serena_search_exit_{:?}", process.code));
    }
    if !process.stderr.trim().is_empty() {
        notes.push(format!("stderr: {}", truncate(process.stderr.trim(), 600)));
    }
    if let Ok(value) = serde_json::from_str::<Value>(&process.stdout) {
        for path in json_string_array(value.get("selected_paths")) {
            selected.insert(path);
        }
        for note in json_string_array(value.get("notes")) {
            notes.push(note);
        }
        for error in json_string_array(value.get("errors")) {
            errors.push(error);
        }
        if let Some(value_latency) = value.get("latency_ms").and_then(Value::as_u64) {
            notes.push(format!("probe_reported_latency_ms={value_latency}"));
        }
        if let Some(chars) = value.get("output_chars").and_then(Value::as_u64) {
            candidate_tokens = Some((chars as usize).max(1).div_ceil(4));
        }
        output_excerpt = truncate(
            &serde_json::to_string_pretty(&value).unwrap_or_default(),
            3000,
        );
    } else if !process.stdout.trim().is_empty() {
        errors.push("serena_search_stdout_not_json".to_string());
    }

    record_from_paths_with_tokens(
        case,
        repo,
        strategy,
        gate,
        selected.into_iter().collect(),
        process.latency_ms,
        notes,
        errors,
        output_excerpt,
        candidate_tokens,
        case.expected_serena_search,
    )
}

fn run_rg_pattern(repo: &Path, pattern: &str, timeout: Duration) -> ProcessResult {
    let args = vec![
        "-n".to_string(),
        "--glob".to_string(),
        "!target".to_string(),
        "--glob".to_string(),
        "!node_modules".to_string(),
        "--glob".to_string(),
        "!.git".to_string(),
        pattern.to_string(),
    ];
    run_process_timeout(Path::new("rg"), &args, repo, timeout)
}

fn paths_from_rg_text(text: &str) -> BTreeSet<String> {
    text.lines()
        .filter_map(|line| {
            let (path, rest) = line.split_once(':')?;
            let (_line_number, _match_text) = rest.split_once(':')?;
            Some(normalize_slashes(path.trim()))
        })
        .filter(|path| !path.is_empty())
        .collect()
}

fn render_search_text_like(
    pattern: &str,
    raw: &str,
    max_files: usize,
    max_matches_per_file: usize,
) -> String {
    let mut by_file = BTreeMap::<String, Vec<(String, String)>>::new();
    for line in raw.lines() {
        let Some((path, rest)) = line.split_once(':') else {
            continue;
        };
        let Some((line_number, text)) = rest.split_once(':') else {
            continue;
        };
        by_file
            .entry(normalize_slashes(path.trim()))
            .or_default()
            .push((line_number.to_string(), text.to_string()));
    }
    let mut lines = vec![
        "search_text".to_string(),
        format!("pattern: {pattern}"),
        format!("files: {}", by_file.len()),
        format!("max_matches_per_file: {max_matches_per_file}"),
    ];
    let omitted_files = by_file.len().saturating_sub(max_files);
    for (path, matches) in by_file.iter().take(max_files) {
        lines.push(format!("file: {path}"));
        for (line_number, text) in matches.iter().take(max_matches_per_file) {
            lines.push(format!("  L{line_number} {}", truncate(text.trim(), 220)));
        }
        let omitted = matches.len().saturating_sub(max_matches_per_file);
        if omitted > 0 {
            lines.push(format!("  matches_omitted_lower_bound: {omitted}"));
        }
    }
    if omitted_files > 0 {
        lines.push(format!("files_omitted_lower_bound: {omitted_files}"));
    }
    lines.join("\n")
}

fn is_symbol_analyzable_path(path: &str) -> bool {
    let lower = path.to_ascii_lowercase();
    matches!(
        Path::new(&lower).extension().and_then(|ext| ext.to_str()),
        Some("rs" | "py" | "ts" | "tsx" | "js" | "cpp" | "c" | "h" | "hpp")
    )
}

fn serena_record(
    case: &SuiteCase,
    repo: &RepoSpec,
    strategy: &str,
    serena_python: &Path,
    probe_path: &Path,
    case_dir: &Path,
    candidate_paths: &[String],
    timeout_seconds: u64,
) -> SerenaRecord {
    let gate = serena_gate(case);
    if !gate.use_serena {
        return strategy_skipped_record(case, repo, strategy, gate);
    }

    let start = Instant::now();
    let cache_dir = case_dir.join(format!("{strategy}_cache"));
    let mut args = vec![
        probe_path.display().to_string(),
        "--repo".to_string(),
        repo.path.display().to_string(),
        "--project-cache-root".to_string(),
        cache_dir.display().to_string(),
    ];
    for pattern in case.patterns.iter().take(8) {
        args.push("--symbol".to_string());
        args.push(pattern.to_string());
    }
    for path in candidate_paths.iter().take(12) {
        args.push("--candidate-path".to_string());
        args.push(path.to_string());
    }
    let process = run_process_timeout(
        serena_python,
        &args,
        &repo.path,
        Duration::from_secs(timeout_seconds),
    );
    let latency_ms = process.latency_ms.max(start.elapsed().as_millis());
    let mut notes = Vec::new();
    let mut errors = Vec::new();
    let mut selected = BTreeSet::new();
    let mut output_excerpt = truncate(&process.stdout, 3000);
    let mut candidate_tokens: Option<usize> = None;

    if process.timed_out {
        errors.push(format!("serena_probe_timed_out_after_{timeout_seconds}s"));
    }
    if process.code != Some(0) {
        errors.push(format!("serena_probe_exit_{:?}", process.code));
    }
    if !process.stderr.trim().is_empty() {
        notes.push(format!("stderr: {}", truncate(process.stderr.trim(), 600)));
    }
    if let Ok(value) = serde_json::from_str::<Value>(&process.stdout) {
        for path in json_string_array(value.get("selected_paths")) {
            selected.insert(path);
        }
        for note in json_string_array(value.get("notes")) {
            notes.push(note);
        }
        for error in json_string_array(value.get("errors")) {
            errors.push(error);
        }
        if let Some(value_latency) = value.get("latency_ms").and_then(Value::as_u64) {
            notes.push(format!("probe_reported_latency_ms={value_latency}"));
        }
        if let Some(chars) = value.get("output_chars").and_then(Value::as_u64) {
            candidate_tokens = Some((chars as usize).max(1).div_ceil(4));
        }
        output_excerpt = truncate(
            &serde_json::to_string_pretty(&value).unwrap_or_default(),
            3000,
        );
    } else if !process.stdout.trim().is_empty() {
        errors.push("serena_probe_stdout_not_json".to_string());
    }

    for path in candidate_paths {
        selected.insert(path.clone());
    }
    let selected_paths = selected.into_iter().take(16).collect::<Vec<_>>();
    record_from_paths_with_tokens(
        case,
        repo,
        strategy,
        gate,
        selected_paths,
        latency_ms,
        notes,
        errors,
        output_excerpt,
        candidate_tokens,
        case.expected_serena,
    )
}

fn run_process_timeout(
    program: &Path,
    args: &[String],
    cwd: &Path,
    timeout: Duration,
) -> ProcessResult {
    let start = Instant::now();
    let mut child = match Command::new(program)
        .current_dir(cwd)
        .args(args)
        .env("SERENA_USAGE_REPORTING", "false")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
    {
        Ok(child) => child,
        Err(err) => {
            return ProcessResult {
                code: None,
                stdout: String::new(),
                stderr: format!("spawn failed: {err}"),
                timed_out: false,
                latency_ms: start.elapsed().as_millis(),
            };
        }
    };
    let mut stdout_handle = child
        .stdout
        .take()
        .map(|stdout| thread::spawn(move || read_pipe_to_string(stdout)));
    let mut stderr_handle = child
        .stderr
        .take()
        .map(|stderr| thread::spawn(move || read_pipe_to_string(stderr)));
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                let stdout = join_pipe_reader(stdout_handle.take());
                let stderr = join_pipe_reader(stderr_handle.take());
                return ProcessResult {
                    code: status.code(),
                    stdout,
                    stderr,
                    timed_out: false,
                    latency_ms: start.elapsed().as_millis(),
                };
            }
            Ok(None) if start.elapsed() >= timeout => {
                let _ = child.kill();
                let status = child.wait().ok();
                let stdout = join_pipe_reader(stdout_handle.take());
                let stderr = join_pipe_reader(stderr_handle.take());
                return ProcessResult {
                    code: status.and_then(|status| status.code()),
                    stdout,
                    stderr,
                    timed_out: true,
                    latency_ms: start.elapsed().as_millis(),
                };
            }
            Ok(None) => thread::sleep(Duration::from_millis(100)),
            Err(err) => {
                let _ = child.kill();
                let _ = child.wait();
                let stdout = join_pipe_reader(stdout_handle.take());
                let stderr = append_process_error(join_pipe_reader(stderr_handle.take()), err);
                return ProcessResult {
                    code: None,
                    stdout,
                    stderr,
                    timed_out: false,
                    latency_ms: start.elapsed().as_millis(),
                };
            }
        }
    }
}

fn read_pipe_to_string<R: Read>(mut pipe: R) -> String {
    let mut buffer = Vec::new();
    match pipe.read_to_end(&mut buffer) {
        Ok(_) => String::from_utf8_lossy(&buffer).to_string(),
        Err(err) => format!("pipe read failed: {err}"),
    }
}

fn join_pipe_reader(handle: Option<thread::JoinHandle<String>>) -> String {
    match handle {
        Some(handle) => handle
            .join()
            .unwrap_or_else(|_| "pipe reader panicked".to_string()),
        None => String::new(),
    }
}

fn append_process_error(mut stderr: String, err: std::io::Error) -> String {
    if !stderr.is_empty() && !stderr.ends_with('\n') {
        stderr.push('\n');
    }
    stderr.push_str(&format!("wait failed: {err}"));
    stderr
}

fn path_record(
    case: &SuiteCase,
    repo: &RepoSpec,
    strategy: &str,
    candidates: &[Candidate],
    latency_ms: u128,
    notes: Vec<String>,
    errors: Vec<String>,
    description: &str,
) -> SerenaRecord {
    let selected_paths = candidates
        .iter()
        .map(|candidate| candidate.path.clone())
        .collect::<Vec<_>>();
    let output = render_candidate_packet(strategy, description, candidates);
    record_from_paths_with_tokens(
        case,
        repo,
        strategy,
        GateDecision {
            use_serena: false,
            reason: "non-serena baseline".to_string(),
        },
        selected_paths,
        latency_ms,
        notes,
        errors,
        output,
        None,
        case.expected_serena,
    )
}

#[allow(clippy::too_many_arguments)]
fn record_from_paths_with_tokens(
    case: &SuiteCase,
    repo: &RepoSpec,
    strategy: &str,
    gate: GateDecision,
    selected_paths: Vec<String>,
    latency_ms: u128,
    notes: Vec<String>,
    errors: Vec<String>,
    output_excerpt: String,
    candidate_tokens_override: Option<usize>,
    expected: SerenaExpectation,
) -> SerenaRecord {
    let selected = selected_paths.iter().cloned().collect::<BTreeSet<_>>();
    let missing_required_paths = case
        .required_paths
        .iter()
        .filter(|path| !selected.contains(*path))
        .cloned()
        .collect::<Vec<_>>();
    let coverage_percent = if case.required_paths.is_empty() {
        100.0
    } else {
        (case.required_paths.len() - missing_required_paths.len()) as f64 * 100.0
            / case.required_paths.len() as f64
    };
    let baseline_tokens = approx_tokens(&raw_required_context(repo, case));
    let candidate_tokens =
        candidate_tokens_override.unwrap_or_else(|| approx_tokens(&output_excerpt));
    let saved_percent = if baseline_tokens == 0 {
        0.0
    } else {
        (baseline_tokens as isize - candidate_tokens as isize) as f64 * 100.0
            / baseline_tokens as f64
    };
    let verdict = if !errors.is_empty() {
        "error"
    } else if expected == SerenaExpectation::Skip && gate.use_serena {
        "negative_injection"
    } else if coverage_percent >= 80.0 && saved_percent >= 50.0 {
        "pass"
    } else if coverage_percent >= 50.0 {
        "partial"
    } else {
        "miss"
    };
    SerenaRecord {
        case_name: case.name.clone(),
        repo: repo.label.clone(),
        strategy: strategy.to_string(),
        expected_serena: expected,
        gate,
        baseline_tokens,
        candidate_tokens,
        saved_percent,
        latency_ms,
        coverage_percent,
        selected_paths,
        missing_required_paths,
        verdict: verdict.to_string(),
        notes,
        errors,
        output_excerpt,
    }
}

fn render_candidate_packet(strategy: &str, description: &str, candidates: &[Candidate]) -> String {
    let mut lines = vec![
        format!("{strategy}: {description}"),
        "selected_paths:".to_string(),
    ];
    for candidate in candidates {
        lines.push(format!(
            "- {} ({:.1}) {}",
            candidate.path,
            candidate.score,
            candidate.reasons.join(", ")
        ));
    }
    lines.push("fallback: read exact source before editing".to_string());
    lines.join("\n")
}

fn raw_required_context(repo: &RepoSpec, case: &SuiteCase) -> String {
    let mut output = String::new();
    for path in &case.required_paths {
        let abs = repo.path.join(path);
        output.push_str(&format!("===== {path} =====\n"));
        match read_text_lossy(&abs) {
            Ok(text) => output.push_str(&text),
            Err(err) => output.push_str(&format!("ERROR: {err}\n")),
        }
        output.push('\n');
    }
    output
}

fn strategy_skipped_record(
    case: &SuiteCase,
    repo: &RepoSpec,
    strategy: &str,
    gate: GateDecision,
) -> SerenaRecord {
    strategy_skipped_record_with_expectation(case, repo, strategy, gate, case.expected_serena)
}

fn strategy_skipped_record_with_expectation(
    case: &SuiteCase,
    repo: &RepoSpec,
    strategy: &str,
    gate: GateDecision,
    expected: SerenaExpectation,
) -> SerenaRecord {
    record_from_paths_with_tokens(
        case,
        repo,
        strategy,
        gate.clone(),
        Vec::new(),
        0,
        vec![format!("skipped: {}", gate.reason)],
        Vec::new(),
        format!("{strategy} skipped: {}", gate.reason),
        None,
        expected,
    )
}

fn skipped_record(case: &SuiteCase, repo: &str, reason: &str) -> SerenaRecord {
    SerenaRecord {
        case_name: case.name.clone(),
        repo: repo.to_string(),
        strategy: "suite".to_string(),
        expected_serena: case.expected_serena,
        gate: GateDecision {
            use_serena: false,
            reason: reason.to_string(),
        },
        baseline_tokens: 0,
        candidate_tokens: 0,
        saved_percent: 0.0,
        latency_ms: 0,
        coverage_percent: 0.0,
        selected_paths: Vec::new(),
        missing_required_paths: case.required_paths.clone(),
        verdict: "skipped".to_string(),
        notes: Vec::new(),
        errors: vec![reason.to_string()],
        output_excerpt: String::new(),
    }
}

fn serena_gate(case: &SuiteCase) -> GateDecision {
    let prompt = case.prompt.to_ascii_lowercase();
    let normalized = normalize_slashes(&prompt);
    if prompt.trim().split_whitespace().count() <= 3 {
        return GateDecision {
            use_serena: false,
            reason: "short continuation prompt".to_string(),
        };
    }
    if normalized.contains("read only ")
        || normalized.contains(" only ")
            && normalized.contains('.')
            && (normalized.contains(".rs")
                || normalized.contains(".md")
                || normalized.contains(".ps1"))
    {
        return GateDecision {
            use_serena: false,
            reason: "exact-file prompt".to_string(),
        };
    }
    if ["summarize", "docs", "report", "markdown", "compare them"]
        .iter()
        .any(|term| prompt.contains(term))
        && !["reference", "symbol", "call", "function", "class", "method"]
            .iter()
            .any(|term| prompt.contains(term))
    {
        return GateDecision {
            use_serena: false,
            reason: "docs/report task".to_string(),
        };
    }
    if [
        "build script",
        "bootstrap",
        "powershell",
        "config",
        "installer",
    ]
    .iter()
    .any(|term| prompt.contains(term))
    {
        return GateDecision {
            use_serena: false,
            reason: "script/config task".to_string(),
        };
    }
    let symbolish_pattern = case
        .patterns
        .iter()
        .any(|pattern| pattern.contains('_') || pattern.chars().any(|ch| ch.is_ascii_uppercase()));
    let symbolish_prompt = [
        "symbol",
        "reference",
        "refs",
        "caller",
        "calls",
        "trace",
        "method",
        "function",
        "class",
        "where codex",
        "where ",
        "inspect",
    ]
    .iter()
    .any(|term| prompt.contains(term));
    if symbolish_pattern && symbolish_prompt {
        GateDecision {
            use_serena: true,
            reason: "code symbol/reference task".to_string(),
        }
    } else {
        GateDecision {
            use_serena: false,
            reason: "no strong symbol/reference signal".to_string(),
        }
    }
}

fn serena_search_gate(case: &SuiteCase) -> GateDecision {
    if case.expected_serena_search == SerenaExpectation::Skip {
        return GateDecision {
            use_serena: false,
            reason: "case marked as not useful for Serena search".to_string(),
        };
    }
    let prompt = case.prompt.to_ascii_lowercase();
    if prompt.trim().split_whitespace().count() <= 3 {
        return GateDecision {
            use_serena: false,
            reason: "short continuation prompt".to_string(),
        };
    }
    if ["docs", "report", "markdown", "prose"]
        .iter()
        .any(|term| prompt.contains(term))
    {
        return GateDecision {
            use_serena: false,
            reason: "docs/report search".to_string(),
        };
    }
    let broad_terms = ["config", "error", "test", "todo", "readme", "use", "mod"];
    if case.patterns.len() == 1
        && broad_terms
            .iter()
            .any(|term| case.patterns[0].eq_ignore_ascii_case(term))
    {
        return GateDecision {
            use_serena: false,
            reason: "broad/common search term".to_string(),
        };
    }
    let symbolish = case
        .patterns
        .iter()
        .any(|pattern| pattern.contains('_') || pattern.chars().any(|ch| ch.is_ascii_uppercase()));
    if symbolish {
        GateDecision {
            use_serena: true,
            reason: "symbol-like code search".to_string(),
        }
    } else {
        GateDecision {
            use_serena: false,
            reason: "plain text search is better handled by rg/search_text".to_string(),
        }
    }
}

fn json_string_array(value: Option<&Value>) -> Vec<String> {
    value
        .and_then(Value::as_array)
        .map(|array| {
            array
                .iter()
                .filter_map(Value::as_str)
                .map(|value| value.replace('\\', "/"))
                .collect::<Vec<_>>()
        })
        .unwrap_or_default()
}

fn summarize(records: &[SerenaRecord]) -> Vec<StrategySummary> {
    let mut by_strategy = BTreeMap::<String, Vec<&SerenaRecord>>::new();
    for record in records {
        by_strategy
            .entry(record.strategy.clone())
            .or_default()
            .push(record);
    }
    by_strategy
        .into_iter()
        .map(|(strategy, records)| {
            let positives = records
                .iter()
                .copied()
                .filter(|record| record.expected_serena == SerenaExpectation::Use)
                .collect::<Vec<_>>();
            let negatives = records
                .iter()
                .copied()
                .filter(|record| record.expected_serena == SerenaExpectation::Skip)
                .collect::<Vec<_>>();
            let avg_positive_coverage = avg(positives.iter().map(|record| record.coverage_percent));
            let avg_saved_percent = if positives.is_empty() {
                avg(records.iter().map(|record| record.saved_percent))
            } else {
                avg(positives.iter().map(|record| record.saved_percent))
            };
            let negative_prompt_injections = negatives
                .iter()
                .filter(|record| record.gate.use_serena && !record.selected_paths.is_empty())
                .count();
            let serena_successes = records
                .iter()
                .filter(|record| {
                    record.gate.use_serena
                        && record.errors.is_empty()
                        && !record.selected_paths.is_empty()
                })
                .count();
            let max_latency_ms = records
                .iter()
                .map(|record| record.latency_ms)
                .max()
                .unwrap_or_default();
            let verdict = if negative_prompt_injections > 0 {
                "reject_negative_case_regression"
            } else if avg_positive_coverage >= 80.0 && avg_saved_percent >= 50.0 {
                "promotion_candidate"
            } else {
                "shadow_or_discard"
            };
            StrategySummary {
                strategy,
                records: records.len(),
                positive_records: positives.len(),
                negative_records: negatives.len(),
                avg_positive_coverage,
                avg_saved_percent,
                negative_prompt_injections,
                serena_successes,
                max_latency_ms,
                verdict: verdict.to_string(),
            }
        })
        .collect()
}

fn avg(values: impl Iterator<Item = f64>) -> f64 {
    let values = values.collect::<Vec<_>>();
    if values.is_empty() {
        0.0
    } else {
        values.iter().sum::<f64>() / values.len() as f64
    }
}

fn decide_promotion(summaries: &[StrategySummary]) -> PromotionDecision {
    let graphify = summaries
        .iter()
        .find(|summary| summary.strategy == "graphify_scout");
    let hybrid = summaries
        .iter()
        .find(|summary| summary.strategy == "hybrid_graphify_serena");
    let Some(hybrid) = hybrid else {
        return PromotionDecision {
            promote: false,
            recommended_strategy: "graphify_scout".to_string(),
            reason: "hybrid benchmark was unavailable".to_string(),
            thresholds: promotion_thresholds(),
        };
    };
    let graphify_coverage = graphify
        .map(|summary| summary.avg_positive_coverage)
        .unwrap_or_default();
    let improvement = hybrid.avg_positive_coverage - graphify_coverage;
    let latency_ok = hybrid.max_latency_ms <= SERENA_COLD_LIMIT_MS
        && hybrid.max_latency_ms <= SERENA_WARM_LIMIT_MS * 2;
    let promote = hybrid.avg_positive_coverage >= 80.0
        && improvement >= 15.0
        && hybrid.avg_saved_percent >= 50.0
        && hybrid.negative_prompt_injections == 0
        && hybrid.serena_successes > 0
        && latency_ok;
    let reason = if promote {
        format!(
            "hybrid cleared the gate: coverage {:.1}%, +{improvement:.1}pp over graphify, saved {:.1}%",
            hybrid.avg_positive_coverage, hybrid.avg_saved_percent
        )
    } else {
        format!(
            "do not promote Serena by default: hybrid coverage {:.1}%, graphify coverage {:.1}%, improvement {improvement:.1}pp, saved {:.1}%, serena_successes {}, negative injections {}, max latency {}ms",
            hybrid.avg_positive_coverage,
            graphify_coverage,
            hybrid.avg_saved_percent,
            hybrid.serena_successes,
            hybrid.negative_prompt_injections,
            hybrid.max_latency_ms
        )
    };
    PromotionDecision {
        promote,
        recommended_strategy: if promote {
            "hybrid_graphify_serena".to_string()
        } else {
            "graphify_scout".to_string()
        },
        reason,
        thresholds: promotion_thresholds(),
    }
}

fn decide_search_promotion(summaries: &[StrategySummary]) -> PromotionDecision {
    let search_text = summaries
        .iter()
        .find(|summary| summary.strategy == "search_text");
    let serena_search = summaries
        .iter()
        .filter(|summary| {
            matches!(
                summary.strategy.as_str(),
                "serena_search_tool" | "serena_search_symbol_chain"
            )
        })
        .max_by(|left, right| {
            left.avg_positive_coverage
                .partial_cmp(&right.avg_positive_coverage)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| {
                    left.avg_saved_percent
                        .partial_cmp(&right.avg_saved_percent)
                        .unwrap_or(std::cmp::Ordering::Equal)
                })
        });
    let Some(serena_search) = serena_search else {
        return PromotionDecision {
            promote: false,
            recommended_strategy: "search_text".to_string(),
            reason: "Serena search benchmark was unavailable".to_string(),
            thresholds: search_promotion_thresholds(),
        };
    };
    let baseline_coverage = search_text
        .map(|summary| summary.avg_positive_coverage)
        .unwrap_or_default();
    let improvement = serena_search.avg_positive_coverage - baseline_coverage;
    let promote = serena_search.avg_positive_coverage >= 80.0
        && improvement >= 15.0
        && serena_search.avg_saved_percent >= 30.0
        && serena_search.negative_prompt_injections == 0
        && serena_search.serena_successes > 0
        && serena_search.max_latency_ms <= SERENA_WARM_LIMIT_MS;
    let reason = if promote {
        format!(
            "{} cleared search gate: coverage {:.1}%, +{improvement:.1}pp over search_text, saved {:.1}%",
            serena_search.strategy,
            serena_search.avg_positive_coverage,
            serena_search.avg_saved_percent
        )
    } else {
        format!(
            "do not add a Serena search tool yet: best Serena search `{}` coverage {:.1}%, search_text coverage {:.1}%, improvement {improvement:.1}pp, saved {:.1}%, successes {}, negative injections {}, max latency {}ms",
            serena_search.strategy,
            serena_search.avg_positive_coverage,
            baseline_coverage,
            serena_search.avg_saved_percent,
            serena_search.serena_successes,
            serena_search.negative_prompt_injections,
            serena_search.max_latency_ms
        )
    };
    PromotionDecision {
        promote,
        recommended_strategy: if promote {
            serena_search.strategy.clone()
        } else {
            "search_text".to_string()
        },
        reason,
        thresholds: search_promotion_thresholds(),
    }
}

fn promotion_thresholds() -> Vec<String> {
    vec![
        "positive coverage >= 80%".to_string(),
        "hybrid/Serena improves over best non-Serena baseline by >= 15 percentage points"
            .to_string(),
        "token savings >= 50% versus raw required-file context".to_string(),
        "zero prompt-visible injections on negative cases".to_string(),
        "at least one successful real Serena semantic result".to_string(),
        "latency stays below benchmark gate".to_string(),
    ]
}

fn search_promotion_thresholds() -> Vec<String> {
    vec![
        "positive code-search coverage >= 80%".to_string(),
        "Serena search improves over search_text by >= 15 percentage points".to_string(),
        "token savings >= 30% versus raw rg output or raw required-file context".to_string(),
        "zero prompt-visible injections on negative search cases".to_string(),
        "at least one successful real Serena search result".to_string(),
        "warm search latency <= 20s".to_string(),
    ]
}

fn markdown_report(report: &SerenaCompareReport) -> String {
    let mut lines = vec![
        "# Serena Compare Benchmark".to_string(),
        String::new(),
        format!("- timestamp: `{}`", report.timestamp),
        format!("- cases: `{}`", report.cases_path),
        format!("- serena_python: `{}`", report.serena_python),
        format!("- probe: `{}`", report.probe_path),
        String::new(),
        "## Promotion Decision".to_string(),
        String::new(),
        format!("- promote: `{}`", report.promotion.promote),
        format!(
            "- recommended_strategy: `{}`",
            report.promotion.recommended_strategy
        ),
        format!("- reason: {}", report.promotion.reason),
        String::new(),
        "## Search Tool Decision".to_string(),
        String::new(),
        format!("- promote: `{}`", report.search_promotion.promote),
        format!(
            "- recommended_strategy: `{}`",
            report.search_promotion.recommended_strategy
        ),
        format!("- reason: {}", report.search_promotion.reason),
        String::new(),
        "## Strategy Summary".to_string(),
        String::new(),
        "| strategy | positive coverage | saved | negative injections | serena successes | max latency | verdict |".to_string(),
        "| --- | ---: | ---: | ---: | ---: | ---: | --- |".to_string(),
    ];
    for summary in &report.summaries {
        lines.push(format!(
            "| `{}` | {:.1}% | {:.1}% | {} | {} | {}ms | `{}` |",
            summary.strategy,
            summary.avg_positive_coverage,
            summary.avg_saved_percent,
            summary.negative_prompt_injections,
            summary.serena_successes,
            summary.max_latency_ms,
            summary.verdict
        ));
    }
    lines.extend([
        String::new(),
        "## Case Records".to_string(),
        String::new(),
        "| case | strategy | expected | gate | coverage | saved | latency | verdict | missing |"
            .to_string(),
        "| --- | --- | --- | --- | ---: | ---: | ---: | --- | --- |".to_string(),
    ]);
    for record in &report.records {
        lines.push(format!(
            "| `{}` | `{}` | `{:?}` | {} | {:.1}% | {:.1}% | {}ms | `{}` | {} |",
            record.case_name,
            record.strategy,
            record.expected_serena,
            if record.gate.use_serena {
                "use"
            } else {
                "skip"
            },
            record.coverage_percent,
            record.saved_percent,
            record.latency_ms,
            record.verdict,
            if record.missing_required_paths.is_empty() {
                "-".to_string()
            } else {
                record.missing_required_paths.join("<br>")
            }
        ));
    }
    lines.extend([
        String::new(),
        "## Notes".to_string(),
        String::new(),
        "- `graphify_scout` is the lab's Graphify/Aider-style repo-map scout baseline, matching the previously promoted context-pack behavior rather than requiring Graphify's Python runtime.".to_string(),
        "- `serena` and `hybrid_graphify_serena` call the freshly installed local Serena through the bounded `serena_symbol_probe.py` process.".to_string(),
        "- A promoted packet must still require exact source reads before edits.".to_string(),
    ]);
    lines.join("\n")
}

fn safe_name(name: &str) -> String {
    name.chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() || ch == '-' || ch == '_' {
                ch
            } else {
                '_'
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn case(prompt: &str, patterns: &[&str], expected_serena: SerenaExpectation) -> SuiteCase {
        SuiteCase {
            name: "case".to_string(),
            repo: "repo".to_string(),
            prompt: prompt.to_string(),
            required_paths: Vec::new(),
            patterns: patterns.iter().map(|value| value.to_string()).collect(),
            expected_serena,
            expected_serena_search: expected_serena,
        }
    }

    #[test]
    fn serena_gate_uses_symbol_reference_prompts() {
        let gate = serena_gate(&case(
            "Trace callers of render_graphify_scout_pack and find references",
            &["render_graphify_scout_pack"],
            SerenaExpectation::Use,
        ));
        assert!(gate.use_serena, "{gate:?}");
    }

    #[test]
    fn serena_gate_skips_docs_reports_and_exact_files() {
        let docs = serena_gate(&case(
            "Summarize the Serena docs and compare the report",
            &["Serena"],
            SerenaExpectation::Skip,
        ));
        assert!(!docs.use_serena, "{docs:?}");

        let exact = serena_gate(&case(
            "Read only codex-rs/context-pack/src/lib.rs and explain it",
            &["render_graphify_scout_pack"],
            SerenaExpectation::Skip,
        ));
        assert!(!exact.use_serena, "{exact:?}");
    }

    #[test]
    fn serena_search_gate_uses_symbolish_code_search_and_skips_broad_terms() {
        let mut symbol_case = case(
            "Search code for render_graphify_scout_pack usages",
            &["render_graphify_scout_pack"],
            SerenaExpectation::Skip,
        );
        symbol_case.expected_serena_search = SerenaExpectation::Use;
        assert!(serena_search_gate(&symbol_case).use_serena);

        let broad = case(
            "Search broadly for config",
            &["config"],
            SerenaExpectation::Skip,
        );
        assert!(!serena_search_gate(&broad).use_serena);
    }

    #[test]
    fn rank_graphify_scout_recomputes_prompt_hits_per_case() {
        let files = vec![
            FileInfo {
                path: "src/alpha.rs".to_string(),
                text_lower: "alpha marker".to_string(),
                changed: false,
            },
            FileInfo {
                path: "src/beta.rs".to_string(),
                text_lower: "beta marker".to_string(),
                changed: false,
            },
        ];

        let alpha = rank_graphify_scout(
            &case("Find alpha", &[], SerenaExpectation::Skip),
            &files,
            16,
        );
        assert_eq!(alpha[0].path, "src/alpha.rs");

        let beta = rank_graphify_scout(
            &case("Find beta", &[], SerenaExpectation::Skip),
            &files,
            16,
        );
        assert_eq!(beta[0].path, "src/beta.rs");
    }

    #[test]
    fn run_process_timeout_drains_large_stdout() {
        #[cfg(windows)]
        let (program, args) = (
            Path::new("powershell.exe"),
            vec![
                "-NoProfile".to_string(),
                "-ExecutionPolicy".to_string(),
                "Bypass".to_string(),
                "-Command".to_string(),
                "[Console]::Out.Write([string]::new([char]120, 250000))".to_string(),
            ],
        );

        #[cfg(not(windows))]
        let (program, args) = (
            Path::new("sh"),
            vec![
                "-c".to_string(),
                "head -c 250000 /dev/zero | tr '\\0' x".to_string(),
            ],
        );

        let result = run_process_timeout(program, &args, Path::new("."), Duration::from_secs(10));

        assert!(!result.timed_out, "{result:?}");
        assert_eq!(result.code, Some(0), "{result:?}");
        assert_eq!(result.stdout.len(), 250_000);
    }

    #[test]
    fn promotion_requires_serena_improvement_over_graphify() {
        let summaries = vec![
            StrategySummary {
                strategy: "graphify_scout".to_string(),
                records: 4,
                positive_records: 2,
                negative_records: 2,
                avg_positive_coverage: 85.0,
                avg_saved_percent: 90.0,
                negative_prompt_injections: 0,
                serena_successes: 0,
                max_latency_ms: 0,
                verdict: "promotion_candidate".to_string(),
            },
            StrategySummary {
                strategy: "hybrid_graphify_serena".to_string(),
                records: 4,
                positive_records: 2,
                negative_records: 2,
                avg_positive_coverage: 90.0,
                avg_saved_percent: 90.0,
                negative_prompt_injections: 0,
                serena_successes: 2,
                max_latency_ms: 10_000,
                verdict: "promotion_candidate".to_string(),
            },
        ];
        assert!(!decide_promotion(&summaries).promote);
    }
}
