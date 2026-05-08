use anyhow::Context;
use clap::Parser;
use context_reducer_lab::{
    approx_tokens, current_lab_root, git_changed_paths, is_generated_path, language_for_path,
    normalize_slashes, operation_intent, path_list_from_plain_lines, path_set_from_reducer_output,
    prompt_terms, read_text_lossy, render_compact_path_list, run_command, timestamp_label,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Instant;
use walkdir::WalkDir;

const DEFAULT_CODEX_REPO: &str = "C:\\Users\\Oleh\\Documents\\GitHub\\open_ai\\codex";
const DEFAULT_SERIAL_REPO: &str =
    "C:\\Users\\Oleh\\Documents\\GitHub\\Serial_to_Google_Doc_topdown";
const DEFAULT_SCOUT_SCRIPT: &str =
    "C:\\Users\\Oleh\\Documents\\GitHub\\open_ai\\codex\\scripts\\context-scout-map.ps1";
const BASELINE_SUMMARY_LIMIT: usize = 80;

#[derive(Parser, Debug)]
struct Args {
    #[arg(long, default_value = "cases/default_cases.json")]
    cases: PathBuf,
    #[arg(long = "repo")]
    repos: Vec<String>,
    #[arg(long, default_value = DEFAULT_SCOUT_SCRIPT)]
    scout_script: PathBuf,
    #[arg(long)]
    report_name: Option<String>,
    #[arg(long, default_value_t = 24)]
    max_candidates: usize,
    #[arg(long, default_value_t = 1200)]
    max_packet_tokens: usize,
    #[arg(long, default_value_t = 50)]
    max_search_files: usize,
    #[arg(long, default_value_t = 5)]
    max_matches_per_file: usize,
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
}

#[derive(Debug, Clone)]
struct RepoSpec {
    label: String,
    path: PathBuf,
}

#[derive(Debug, Clone)]
struct FileInfo {
    path: String,
    anchors: Vec<String>,
    prompt_hits: usize,
    changed: bool,
    path_terms: BTreeSet<String>,
}

#[derive(Debug, Clone, Serialize)]
struct OpCompareReport {
    schema: &'static str,
    timestamp: String,
    cases_path: String,
    artifact_dir: String,
    max_candidates: usize,
    max_packet_tokens: usize,
    repos: Vec<String>,
    records: Vec<OpRecord>,
    decisions: Vec<DecisionSummary>,
}

#[derive(Debug, Clone, Serialize)]
struct OpRecord {
    family: String,
    operation: String,
    variant: String,
    intent: String,
    useful_when: String,
    not_for: String,
    direct_replacement_safe: bool,
    replacement_policy: String,
    unsafe_to_replace_reason: String,
    repo: String,
    case_name: String,
    baseline_tokens: usize,
    candidate_tokens: usize,
    saved_tokens: isize,
    saved_percent: f64,
    latency_ms: u128,
    coverage_percent: f64,
    fallback_required: bool,
    fallback_reasons: Vec<String>,
    verdict: String,
    selected_paths: Vec<String>,
    missing_required_paths: Vec<String>,
    artifact_paths: Vec<String>,
    notes: Vec<String>,
    output_excerpt: String,
}

#[derive(Debug, Clone, Serialize)]
struct DecisionSummary {
    family: String,
    operation: String,
    variant: String,
    verdict: String,
    records: usize,
    avg_saved_tokens: f64,
    avg_saved_percent: f64,
    avg_coverage_percent: f64,
    reason: String,
}

#[derive(Debug, Clone)]
struct PathCandidate {
    path: String,
    score: f64,
    reasons: Vec<String>,
}

#[derive(Debug, Clone, Copy)]
enum FirstMovesVariant {
    CurrentSource,
    LabNative,
    PathLexical,
    ComponentSweep,
}

#[derive(Debug, Clone)]
struct SearchMatch {
    line_number: u64,
    line: String,
}

#[derive(Debug, Clone)]
struct RgBaseline {
    raw_text: String,
    matches: BTreeMap<String, Vec<SearchMatch>>,
    files: BTreeSet<String>,
    fallback_reasons: Vec<String>,
}

#[derive(Debug, Clone)]
struct ScoutCapture {
    records: Vec<CurrentScoutRecord>,
    artifact_paths: Vec<String>,
    notes: Vec<String>,
}

#[derive(Debug, Clone)]
struct CurrentScoutRecord {
    name: String,
    candidate_tokens: usize,
    selected_paths: Vec<String>,
    packet: String,
    notes: Vec<String>,
}

fn main() -> anyhow::Result<()> {
    let args = Args::parse();
    let lab_root = current_lab_root()?;
    let cases_path = if args.cases.is_absolute() {
        args.cases.clone()
    } else {
        lab_root.join(&args.cases)
    };
    let cases = load_cases(&cases_path)?;
    let repos = load_repos(&args.repos);
    let timestamp = timestamp_label();
    let report_name = args
        .report_name
        .clone()
        .unwrap_or_else(|| format!("op-compare-{timestamp}"));
    let reports_dir = lab_root.join("reports");
    let artifact_dir = reports_dir.join(&report_name);
    fs::create_dir_all(&artifact_dir)
        .with_context(|| format!("failed to create {}", artifact_dir.display()))?;

    let mut records = Vec::new();
    let mut file_cache = HashMap::<String, Vec<FileInfo>>::new();
    let mut scout_cache = HashMap::<String, ScoutCapture>::new();

    for case in &cases {
        let Some(repo) = repos.iter().find(|repo| repo.label == case.repo) else {
            records.push(skipped_record(
                "suite",
                "case_repo",
                "missing_repo",
                &case.repo,
                &case.name,
                "configured repo was not found",
            ));
            continue;
        };
        if !repo.path.exists() {
            records.push(skipped_record(
                "suite",
                "case_repo",
                "missing_path",
                &repo.label,
                &case.name,
                "repo path does not exist",
            ));
            continue;
        }

        let case_dir = artifact_dir.join(format!("{}__{}", repo.label, safe_name(&case.name)));
        fs::create_dir_all(&case_dir)
            .with_context(|| format!("failed to create {}", case_dir.display()))?;
        let cache_key = file_cache_key(&repo.path, &case.prompt);
        if !file_cache.contains_key(&cache_key) {
            file_cache.insert(cache_key.clone(), collect_files(&repo.path, &case.prompt)?);
        }
        let files = file_cache.get(&cache_key).expect("file cache populated");

        records.push(raw_required_record(repo, case, &case_dir));
        records.extend(search_records(
            repo,
            case,
            &case_dir,
            args.max_search_files,
            args.max_matches_per_file,
        ));
        records.extend(codex_shadow_candidate_records(repo, case, files, &case_dir));

        let scout_key = format!(
            "{}\n{}\n{}",
            repo.path.display(),
            case.prompt,
            args.max_packet_tokens
        );
        if !scout_cache.contains_key(&scout_key) {
            scout_cache.insert(
                scout_key.clone(),
                capture_current_scout(
                    repo,
                    case,
                    &args.scout_script,
                    &case_dir,
                    args.max_candidates,
                    args.max_packet_tokens,
                ),
            );
        }
        let scout = scout_cache.get(&scout_key).expect("scout cache populated");
        records.extend(current_scout_records(
            repo,
            case,
            scout,
            args.max_packet_tokens,
        ));

        let current_first_moves = rank_first_moves(
            case,
            files,
            FirstMovesVariant::CurrentSource,
            args.max_candidates,
        );
        records.push(path_record(
            "first_moves",
            "current_codex_source",
            "source_extracted",
            repo,
            case,
            &current_first_moves,
            render_first_moves_packet("current_codex_source", repo, case, &current_first_moves),
            args.max_packet_tokens,
            vec!["extracted from codex-rs/first-moves/src/predict.rs scoring shape".to_string()],
        ));
        for (variant_name, variant) in [
            ("lab_native_like", FirstMovesVariant::LabNative),
            ("path_lexical", FirstMovesVariant::PathLexical),
            ("component_sweep", FirstMovesVariant::ComponentSweep),
        ] {
            let ranked = rank_first_moves(case, files, variant, args.max_candidates);
            records.push(path_record(
                "first_moves",
                "lab_alternative",
                variant_name,
                repo,
                case,
                &ranked,
                render_first_moves_packet(variant_name, repo, case, &ranked),
                args.max_packet_tokens,
                vec!["validation-only lab alternative; no required_paths scoring".to_string()],
            ));
        }

        for (variant_name, ranked, notes) in
            search_seeded_first_moves_variants(repo, case, files, args.max_candidates)
        {
            records.push(path_record(
                "first_moves",
                "existing_tool_seeded",
                &variant_name,
                repo,
                case,
                &ranked,
                render_first_moves_packet(&variant_name, repo, case, &ranked),
                args.max_packet_tokens,
                notes,
            ));
        }

        let merged = merge_first_moves_and_scout(
            case,
            files,
            &current_first_moves,
            scout,
            args.max_candidates,
        );
        records.push(path_record(
            "first_moves",
            "first_moves_scout_merge",
            "real_signal_merge",
            repo,
            case,
            &merged,
            render_first_moves_packet("real_signal_merge", repo, case, &merged),
            args.max_packet_tokens,
            vec![
                "merge order: explicit prompt paths, changed paths, current first_moves, scout paths"
                    .to_string(),
                "required_paths used only for scoring after selection".to_string(),
            ],
        ));
    }

    let report = OpCompareReport {
        schema: "context_reducer_lab.op_compare.v1",
        timestamp,
        cases_path: cases_path.display().to_string(),
        artifact_dir: artifact_dir.display().to_string(),
        max_candidates: args.max_candidates,
        max_packet_tokens: args.max_packet_tokens,
        repos: repos
            .iter()
            .map(|repo| format!("{}={}", repo.label, repo.path.display()))
            .collect(),
        decisions: summarize_decisions(&records),
        records,
    };

    let json_path = reports_dir.join(format!("{report_name}.json"));
    let md_path = reports_dir.join(format!("{report_name}.md"));
    let json = serde_json::to_string_pretty(&report)?;
    fs::write(&json_path, json)
        .with_context(|| format!("failed to write {}", json_path.display()))?;
    let markdown = markdown_report(&report);
    fs::write(&md_path, &markdown)
        .with_context(|| format!("failed to write {}", md_path.display()))?;
    append_jsonl(&reports_dir, "op_compare", &report)?;

    if args.json {
        println!("{}", serde_json::to_string_pretty(&report)?);
    } else {
        println!("{markdown}");
    }
    Ok(())
}

fn load_cases(path: &Path) -> anyhow::Result<Vec<SuiteCase>> {
    let content =
        read_text_lossy(path).with_context(|| format!("failed to load {}", path.display()))?;
    serde_json::from_str(&content).with_context(|| format!("failed to parse {}", path.display()))
}

fn load_repos(overrides: &[String]) -> Vec<RepoSpec> {
    let mut repos = BTreeMap::from([
        ("codex".to_string(), PathBuf::from(DEFAULT_CODEX_REPO)),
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

fn collect_files(repo: &Path, prompt: &str) -> anyhow::Result<Vec<FileInfo>> {
    let changed_paths = git_changed_paths(repo)
        .unwrap_or_default()
        .into_iter()
        .filter(|path| !is_generated_path(path))
        .collect::<BTreeSet<_>>();
    let prompt_terms = prompt_terms(prompt);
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
        let lower_path = rel.to_ascii_lowercase();
        let lower_content = content.to_ascii_lowercase();
        let prompt_hits = prompt_terms
            .iter()
            .filter(|term| {
                lower_path.contains(term.as_str()) || lower_content.contains(term.as_str())
            })
            .count();
        files.push(FileInfo {
            path: rel.clone(),
            anchors: anchors_for_content(&content, language_for_path(&rel), 6),
            prompt_hits,
            changed: changed_paths.contains(&rel),
            path_terms: path_terms(&rel),
        });
    }
    Ok(files)
}

fn file_cache_key(repo: &Path, prompt: &str) -> String {
    format!("{}\n{}", repo.display(), prompt)
}

fn is_candidate_file(path: &str) -> bool {
    context_reducer_lab::is_candidate_file(path)
}

fn raw_required_record(repo: &RepoSpec, case: &SuiteCase, case_dir: &Path) -> OpRecord {
    let start = Instant::now();
    let output = raw_required_context(repo, case);
    let artifact_path = case_dir.join("raw_required_context.txt");
    let artifact_paths = write_artifact(&artifact_path, &output);
    let selected_paths = case.required_paths.clone();
    let selected_set = selected_paths.iter().cloned().collect::<BTreeSet<_>>();
    let missing_required_paths = missing_required_paths(case, &selected_set);
    let tokens = approx_tokens(&output);
    let intent = operation_intent("read_required_files");
    OpRecord {
        family: "current_op".to_string(),
        operation: "read_required_files".to_string(),
        variant: "whole_file_baseline".to_string(),
        intent: intent.intent.to_string(),
        useful_when: intent.useful_when.to_string(),
        not_for: intent.not_for.to_string(),
        direct_replacement_safe: intent.direct_replacement_safe(),
        replacement_policy: intent.replacement_policy.to_string(),
        unsafe_to_replace_reason: intent.unsafe_to_replace_reason.to_string(),
        repo: repo.label.clone(),
        case_name: case.name.clone(),
        baseline_tokens: tokens,
        candidate_tokens: tokens,
        saved_tokens: 0,
        saved_percent: 0.0,
        latency_ms: start.elapsed().as_millis(),
        coverage_percent: coverage_percent(case, &selected_set),
        fallback_required: false,
        fallback_reasons: Vec::new(),
        verdict: if missing_required_paths.is_empty() {
            "baseline".to_string()
        } else {
            "missing_required_fixture".to_string()
        },
        selected_paths,
        missing_required_paths,
        artifact_paths,
        notes: vec!["raw full-file context for required case paths".to_string()],
        output_excerpt: truncate(&output, 3_000),
    }
}

fn search_records(
    repo: &RepoSpec,
    case: &SuiteCase,
    case_dir: &Path,
    max_files: usize,
    max_matches_per_file: usize,
) -> Vec<OpRecord> {
    let mut records = Vec::new();
    for (pattern_index, pattern) in case.patterns.iter().enumerate() {
        let start = Instant::now();
        let baseline = match capture_rg_baseline(&repo.path, pattern) {
            Ok(baseline) => baseline,
            Err(err) => {
                records.push(skipped_record(
                    "search",
                    "rg",
                    "raw_baseline_error",
                    &repo.label,
                    &case.name,
                    &format!("rg baseline failed for pattern {pattern}: {err}"),
                ));
                continue;
            }
        };
        let raw_path = case_dir.join(format!("rg_raw_{pattern_index}.txt"));
        let raw_artifacts = write_artifact(&raw_path, &baseline.raw_text);
        let baseline_files = baseline.files.clone();
        let baseline_tokens = approx_tokens(&baseline.raw_text);
        let baseline_fallback = !baseline.fallback_reasons.is_empty();
        records.push(search_record(
            repo,
            case,
            pattern,
            "current_op",
            "raw_rg",
            "rg_n_baseline",
            baseline_tokens,
            baseline.raw_text.clone(),
            baseline_files.clone(),
            baseline_files.clone(),
            baseline_fallback,
            baseline.fallback_reasons.clone(),
            raw_artifacts,
            start.elapsed().as_millis(),
            vec!["current direct rg -n output".to_string()],
        ));

        let start = Instant::now();
        let file_set_output = render_file_set_digest(pattern, &baseline_files);
        let file_set_path = case_dir.join(format!("rg_file_set_digest_{pattern_index}.txt"));
        let file_set_artifacts = write_artifact(&file_set_path, &file_set_output);
        records.push(search_record(
            repo,
            case,
            pattern,
            "search",
            "rg_file_set_digest",
            "baseline_digest",
            baseline_tokens,
            file_set_output,
            baseline_files.clone(),
            baseline_files.clone(),
            baseline_fallback,
            baseline.fallback_reasons.clone(),
            file_set_artifacts,
            start.elapsed().as_millis(),
            vec!["file-set preserving digest; content is intentionally lossy".to_string()],
        ));

        let start = Instant::now();
        let count_output = render_count_digest(pattern, &baseline.matches);
        let count_path = case_dir.join(format!("rg_count_digest_{pattern_index}.txt"));
        let count_artifacts = write_artifact(&count_path, &count_output);
        let mut count_fallback_reasons = baseline.fallback_reasons.clone();
        count_fallback_reasons.push("digest_is_lossy".to_string());
        records.push(search_record(
            repo,
            case,
            pattern,
            "search",
            "rg_count_digest",
            "path_count_digest",
            baseline_tokens,
            count_output,
            baseline_files.clone(),
            baseline_files.clone(),
            true,
            count_fallback_reasons,
            count_artifacts,
            start.elapsed().as_millis(),
            vec!["path/count output for quick routing only".to_string()],
        ));

        let start = Instant::now();
        let (search_text_output, candidate_files, fallback_reasons) =
            render_search_text(pattern, &baseline.matches, max_files, max_matches_per_file);
        let search_text_path = case_dir.join(format!("search_text_{pattern_index}.txt"));
        let search_text_artifacts = write_artifact(&search_text_path, &search_text_output);
        let mut search_fallback_reasons = baseline.fallback_reasons.clone();
        search_fallback_reasons.extend(fallback_reasons);
        records.push(search_record(
            repo,
            case,
            pattern,
            "search",
            "search_text",
            "grouped_cap_plus_one",
            baseline_tokens,
            search_text_output,
            baseline_files.clone(),
            candidate_files,
            !search_fallback_reasons.is_empty(),
            search_fallback_reasons,
            search_text_artifacts,
            start.elapsed().as_millis(),
            vec!["current/lab capped grouped search_text shape".to_string()],
        ));
    }
    records
}

#[allow(clippy::too_many_arguments)]
fn search_record(
    repo: &RepoSpec,
    case: &SuiteCase,
    pattern: &str,
    family: &str,
    operation: &str,
    variant: &str,
    baseline_tokens: usize,
    candidate_output: String,
    baseline_files: BTreeSet<String>,
    candidate_files: BTreeSet<String>,
    fallback_required: bool,
    fallback_reasons: Vec<String>,
    artifact_paths: Vec<String>,
    latency_ms: u128,
    notes: Vec<String>,
) -> OpRecord {
    let candidate_tokens = approx_tokens(&candidate_output);
    let selected_paths = candidate_files.iter().cloned().collect::<Vec<_>>();
    let missing_files = baseline_files
        .difference(&candidate_files)
        .cloned()
        .collect::<Vec<_>>();
    let coverage = if baseline_files.is_empty() {
        100.0
    } else {
        (baseline_files.len() - missing_files.len()) as f64 * 100.0 / baseline_files.len() as f64
    };
    let saved_tokens = baseline_tokens as isize - candidate_tokens as isize;
    let saved_percent = saved_percent(baseline_tokens, saved_tokens);
    let mut notes = notes;
    notes.push(format!("pattern={pattern}"));
    let intent = operation_intent(operation);
    OpRecord {
        family: family.to_string(),
        operation: operation.to_string(),
        variant: variant.to_string(),
        intent: intent.intent.to_string(),
        useful_when: intent.useful_when.to_string(),
        not_for: intent.not_for.to_string(),
        direct_replacement_safe: intent.direct_replacement_safe(),
        replacement_policy: intent.replacement_policy.to_string(),
        unsafe_to_replace_reason: intent.unsafe_to_replace_reason.to_string(),
        repo: repo.label.clone(),
        case_name: case.name.clone(),
        baseline_tokens,
        candidate_tokens,
        saved_tokens,
        saved_percent,
        latency_ms,
        coverage_percent: coverage,
        fallback_required,
        fallback_reasons,
        verdict: search_verdict(coverage, fallback_required, saved_tokens, saved_percent),
        selected_paths,
        missing_required_paths: missing_files,
        artifact_paths,
        notes,
        output_excerpt: truncate(&candidate_output, 3_000),
    }
}

fn codex_shadow_candidate_records(
    repo: &RepoSpec,
    case: &SuiteCase,
    files: &[FileInfo],
    case_dir: &Path,
) -> Vec<OpRecord> {
    let mut records = Vec::new();

    let start = Instant::now();
    match run_rg_files(&repo.path) {
        Ok(raw_files) => {
            let baseline_paths = path_list_from_lines(&raw_files);
            let candidate_output = render_path_list_compact(
                "rg_files_compact",
                &baseline_paths,
                BASELINE_SUMMARY_LIMIT,
            );
            let candidate_paths = path_set_from_output(&candidate_output);
            let artifacts =
                write_artifact(&case_dir.join("rg_files_compact.txt"), &candidate_output);
            records.push(file_set_record(
                repo,
                case,
                "search",
                "rg_files_compact",
                "baseline_digest",
                raw_files,
                candidate_output,
                baseline_paths,
                candidate_paths,
                start.elapsed().as_millis(),
                artifacts,
                vec!["Codex ReplacementCandidate::RgFilesCompact baseline digest".to_string()],
            ));
        }
        Err(err) => records.push(skipped_record(
            "search",
            "rg_files_compact",
            "raw_baseline_error",
            &repo.label,
            &case.name,
            &format!("rg --files failed: {err}"),
        )),
    }

    let start = Instant::now();
    let baseline_paths = files
        .iter()
        .map(|file| file.path.clone())
        .collect::<BTreeSet<_>>();
    let raw_listing = baseline_paths
        .iter()
        .cloned()
        .collect::<Vec<_>>()
        .join("\n");
    let candidate_output = render_path_list_compact(
        "directory_listing_compact",
        &baseline_paths,
        BASELINE_SUMMARY_LIMIT,
    );
    let candidate_paths = path_set_from_output(&candidate_output);
    let artifacts = write_artifact(
        &case_dir.join("directory_listing_compact.txt"),
        &candidate_output,
    );
    records.push(file_set_record(
        repo,
        case,
        "listing",
        "directory_listing_compact",
        "grouped_path_digest",
        raw_listing,
        candidate_output,
        baseline_paths,
        candidate_paths,
        start.elapsed().as_millis(),
        artifacts,
        vec!["file-inventory surrogate for recursive directory listing".to_string()],
    ));

    let start = Instant::now();
    match run_git(&repo.path, &["log", "--stat", "--max-count=5"]) {
        Ok(raw_history) => {
            let baseline_paths = git_history_paths(&raw_history);
            let candidate_output = render_git_history_digest(&raw_history);
            let candidate_paths = path_set_from_output(&candidate_output);
            let artifacts =
                write_artifact(&case_dir.join("git_history_digest.txt"), &candidate_output);
            records.push(file_set_record(
                repo,
                case,
                "git",
                "git_history_digest",
                "baseline_digest",
                raw_history,
                candidate_output,
                baseline_paths,
                candidate_paths,
                start.elapsed().as_millis(),
                artifacts,
                vec!["Codex ReplacementCandidate::GitHistoryDigest lossy digest".to_string()],
            ));
        }
        Err(err) => records.push(skipped_record(
            "git",
            "git_history_digest",
            "raw_baseline_error",
            &repo.label,
            &case.name,
            &format!("git log --stat failed: {err}"),
        )),
    }

    let start = Instant::now();
    match run_git(&repo.path, &["diff"]) {
        Ok(raw_diff) => {
            let baseline_paths = diff_paths(&raw_diff);
            let candidate_output = render_git_filtered_diff_digest(&raw_diff);
            let candidate_paths = path_set_from_output(&candidate_output);
            let artifacts = write_artifact(
                &case_dir.join("git_filtered_diff_digest.txt"),
                &candidate_output,
            );
            records.push(file_set_record(
                repo,
                case,
                "diff",
                "git_filtered_diff_digest",
                "baseline_digest",
                raw_diff,
                candidate_output,
                baseline_paths,
                candidate_paths,
                start.elapsed().as_millis(),
                artifacts,
                vec!["Codex ReplacementCandidate::GitFilteredDiffDigest lossy digest".to_string()],
            ));
        }
        Err(err) => records.push(skipped_record(
            "diff",
            "git_filtered_diff_digest",
            "raw_baseline_error",
            &repo.label,
            &case.name,
            &format!("git diff failed: {err}"),
        )),
    }

    records
}

#[allow(clippy::too_many_arguments)]
fn file_set_record(
    repo: &RepoSpec,
    case: &SuiteCase,
    family: &str,
    operation: &str,
    variant: &str,
    baseline_output: String,
    candidate_output: String,
    baseline_paths: BTreeSet<String>,
    candidate_paths: BTreeSet<String>,
    latency_ms: u128,
    artifact_paths: Vec<String>,
    notes: Vec<String>,
) -> OpRecord {
    let fallback_required = candidate_output.contains("fallback_required: true");
    let fallback_reasons = if fallback_required {
        vec!["candidate_marked_fallback_required".to_string()]
    } else {
        Vec::new()
    };
    let baseline_tokens = approx_tokens(&baseline_output);
    let candidate_tokens = approx_tokens(&candidate_output);
    let selected_paths = candidate_paths.iter().cloned().collect::<Vec<_>>();
    let missing_paths = baseline_paths
        .difference(&candidate_paths)
        .cloned()
        .collect::<Vec<_>>();
    let coverage = if baseline_paths.is_empty() {
        100.0
    } else {
        (baseline_paths.len() - missing_paths.len()) as f64 * 100.0 / baseline_paths.len() as f64
    };
    let saved_tokens = baseline_tokens as isize - candidate_tokens as isize;
    let saved_percent = saved_percent(baseline_tokens, saved_tokens);
    let intent = operation_intent(operation);
    OpRecord {
        family: family.to_string(),
        operation: operation.to_string(),
        variant: variant.to_string(),
        intent: intent.intent.to_string(),
        useful_when: intent.useful_when.to_string(),
        not_for: intent.not_for.to_string(),
        direct_replacement_safe: intent.direct_replacement_safe(),
        replacement_policy: intent.replacement_policy.to_string(),
        unsafe_to_replace_reason: intent.unsafe_to_replace_reason.to_string(),
        repo: repo.label.clone(),
        case_name: case.name.clone(),
        baseline_tokens,
        candidate_tokens,
        saved_tokens,
        saved_percent,
        latency_ms,
        coverage_percent: coverage,
        fallback_required,
        fallback_reasons,
        verdict: search_verdict(coverage, fallback_required, saved_tokens, saved_percent),
        selected_paths,
        missing_required_paths: missing_paths,
        artifact_paths,
        notes,
        output_excerpt: truncate(&candidate_output, 3_000),
    }
}

fn capture_current_scout(
    repo: &RepoSpec,
    case: &SuiteCase,
    scout_script: &Path,
    case_dir: &Path,
    max_candidates: usize,
    max_packet_tokens: usize,
) -> ScoutCapture {
    if !scout_script.is_file() {
        return ScoutCapture {
            records: Vec::new(),
            artifact_paths: Vec::new(),
            notes: vec![format!(
                "scout script not found: {}",
                scout_script.display()
            )],
        };
    }
    let scout_cache = case_dir.join("current_scout_cache");
    let _ = fs::create_dir_all(&scout_cache);
    let build_args = vec![
        "-NoProfile".to_string(),
        "-ExecutionPolicy".to_string(),
        "Bypass".to_string(),
        "-File".to_string(),
        scout_script.display().to_string(),
        "-Mode".to_string(),
        "Build".to_string(),
        "-Project".to_string(),
        repo.path.display().to_string(),
        "-Prompt".to_string(),
        case.prompt.clone(),
        "-CacheRoot".to_string(),
        scout_cache.display().to_string(),
        "-MaxOutputItems".to_string(),
        max_candidates.to_string(),
        "-MaxOutputTokens".to_string(),
        max_packet_tokens.to_string(),
        "-SkipExternalTools".to_string(),
        "-Json".to_string(),
    ];
    let mut notes = Vec::new();
    match run_command(&repo.path, "powershell", &build_args) {
        Ok(output) => {
            let build_path = case_dir.join("current_scout_build.json");
            notes.extend(write_artifact(&build_path, &tool_output_text(&output)));
            if output.code != Some(0) {
                notes.push(format!("scout Build exited {:?}", output.code));
            }
        }
        Err(err) => {
            notes.push(format!("scout Build failed: {err}"));
        }
    }
    let bench_args = vec![
        "-NoProfile".to_string(),
        "-ExecutionPolicy".to_string(),
        "Bypass".to_string(),
        "-File".to_string(),
        scout_script.display().to_string(),
        "-Mode".to_string(),
        "Bench".to_string(),
        "-Project".to_string(),
        repo.path.display().to_string(),
        "-Prompt".to_string(),
        case.prompt.clone(),
        "-CacheRoot".to_string(),
        scout_cache.display().to_string(),
        "-MaxOutputItems".to_string(),
        max_candidates.to_string(),
        "-MaxOutputTokens".to_string(),
        max_packet_tokens.to_string(),
        "-SkipExternalTools".to_string(),
        "-Json".to_string(),
    ];
    let bench = match run_command(&repo.path, "powershell", &bench_args) {
        Ok(output) => output,
        Err(err) => {
            notes.push(format!("scout Bench failed: {err}"));
            return ScoutCapture {
                records: Vec::new(),
                artifact_paths: Vec::new(),
                notes,
            };
        }
    };
    let bench_path = case_dir.join("current_scout_bench.json");
    let mut artifact_paths = write_artifact(&bench_path, &tool_output_text(&bench));
    if bench.code != Some(0) {
        notes.push(format!("scout Bench exited {:?}", bench.code));
        return ScoutCapture {
            records: Vec::new(),
            artifact_paths,
            notes,
        };
    }
    let parsed: Value = match serde_json::from_str(&bench.stdout) {
        Ok(value) => value,
        Err(err) => {
            notes.push(format!("failed to parse scout Bench JSON: {err}"));
            return ScoutCapture {
                records: Vec::new(),
                artifact_paths,
                notes,
            };
        }
    };
    let mut records = Vec::new();
    if let Some(candidates) = parsed.get("candidates").and_then(Value::as_array) {
        for candidate in candidates {
            let name = candidate
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or("unknown_scout")
                .to_string();
            let packet = candidate
                .get("packet")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string();
            let selected_paths = json_string_array(candidate.get("candidate_paths"));
            let candidate_tokens = candidate
                .get("model_visible_tokens")
                .and_then(Value::as_u64)
                .map(|value| value as usize)
                .unwrap_or_else(|| approx_tokens(&packet));
            let packet_path = case_dir.join(format!("current_scout_{}.txt", safe_name(&name)));
            artifact_paths.extend(write_artifact(&packet_path, &packet));
            records.push(CurrentScoutRecord {
                name,
                candidate_tokens,
                selected_paths,
                packet,
                notes: json_string_array(candidate.get("warnings")),
            });
        }
    }
    ScoutCapture {
        records,
        artifact_paths,
        notes,
    }
}

fn current_scout_records(
    repo: &RepoSpec,
    case: &SuiteCase,
    scout: &ScoutCapture,
    max_packet_tokens: usize,
) -> Vec<OpRecord> {
    if scout.records.is_empty() {
        return vec![skipped_record(
            "current_scout",
            "context_scout_map",
            "unavailable",
            &repo.label,
            &case.name,
            &scout.notes.join("; "),
        )];
    }
    scout
        .records
        .iter()
        .map(|record| {
            let selected = record
                .selected_paths
                .iter()
                .cloned()
                .collect::<BTreeSet<_>>();
            let missing_required_paths = missing_required_paths(case, &selected);
            let coverage = coverage_percent(case, &selected);
            let baseline_tokens = approx_tokens(&raw_required_context(repo, case));
            let candidate_tokens = record.candidate_tokens;
            let saved_tokens = baseline_tokens as isize - candidate_tokens as isize;
            let saved_percent = saved_percent(baseline_tokens, saved_tokens);
            let fallback_required = candidate_tokens > max_packet_tokens;
            let fallback_reasons = fallback_required
                .then(|| "max_packet_tokens".to_string())
                .into_iter()
                .collect::<Vec<_>>();
            let intent = operation_intent("context_scout_map");
            OpRecord {
                family: "current_scout".to_string(),
                operation: "context_scout_map".to_string(),
                variant: record.name.clone(),
                intent: intent.intent.to_string(),
                useful_when: intent.useful_when.to_string(),
                not_for: intent.not_for.to_string(),
                direct_replacement_safe: intent.direct_replacement_safe(),
                replacement_policy: intent.replacement_policy.to_string(),
                unsafe_to_replace_reason: intent.unsafe_to_replace_reason.to_string(),
                repo: repo.label.clone(),
                case_name: case.name.clone(),
                baseline_tokens,
                candidate_tokens,
                saved_tokens,
                saved_percent,
                latency_ms: 0,
                coverage_percent: coverage,
                fallback_required,
                fallback_reasons,
                verdict: path_verdict(coverage, fallback_required, saved_tokens, saved_percent),
                selected_paths: record.selected_paths.clone(),
                missing_required_paths,
                artifact_paths: scout.artifact_paths.clone(),
                notes: record
                    .notes
                    .iter()
                    .cloned()
                    .chain(scout.notes.iter().cloned())
                    .collect(),
                output_excerpt: truncate(&record.packet, 3_000),
            }
        })
        .collect()
}

fn rank_first_moves(
    case: &SuiteCase,
    files: &[FileInfo],
    variant: FirstMovesVariant,
    max_candidates: usize,
) -> Vec<PathCandidate> {
    if matches!(variant, FirstMovesVariant::ComponentSweep) {
        return rank_component_sweep(
            case,
            files,
            max_candidates,
            false,
            &expanded_query_terms(&case.prompt),
        );
    }

    let prompt_terms = prompt_terms(&case.prompt)
        .into_iter()
        .collect::<BTreeSet<_>>();
    let prompt_lower = case.prompt.to_ascii_lowercase().replace('\\', "/");
    let intent = detect_intent(&case.prompt);
    let mut candidates = files
        .iter()
        .filter_map(|file| {
            let mut score = match variant {
                FirstMovesVariant::CurrentSource => current_baseline_score(&file.path),
                _ => 0.0,
            };
            let mut reasons = Vec::new();
            match variant {
                FirstMovesVariant::CurrentSource => {
                    let rel_lower = file.path.to_ascii_lowercase();
                    let name = rel_lower.rsplit('/').next().unwrap_or_default();
                    if prompt_lower.contains(&rel_lower) {
                        score += 0.75;
                        reasons.push("explicit path mention".to_string());
                    } else if prompt_lower.contains(name) && name.len() >= 5 {
                        score += 0.35;
                        reasons.push("explicit filename mention".to_string());
                    }
                    let overlap = prompt_terms.intersection(&file.path_terms).count();
                    if overlap > 0 {
                        score += (overlap as f64 * 0.06).min(0.24);
                        reasons.push("prompt/path term overlap".to_string());
                    }
                    if let Some((boost, reason)) = intent_boost(intent, &rel_lower) {
                        score += boost;
                        reasons.push(reason.to_string());
                    }
                    if score < 0.25 {
                        return None;
                    }
                }
                FirstMovesVariant::LabNative => {
                    score += file.prompt_hits as f64 * 120.0;
                    score += file.anchors.len() as f64 * 12.0;
                    if important_repo_file(&file.path) {
                        score += 80.0;
                    }
                    if file.changed {
                        score += 250.0;
                        reasons.push("changed".to_string());
                    }
                }
                FirstMovesVariant::PathLexical => {
                    score += lexical_path_score(case, file, false, &mut reasons);
                    if score <= 0.0 {
                        return None;
                    }
                }
                FirstMovesVariant::ComponentSweep => {
                    unreachable!("component sweep variants return before per-file scoring")
                }
            }
            if reasons.is_empty() {
                reasons.push("repo structure baseline".to_string());
            }
            Some(PathCandidate {
                path: file.path.clone(),
                score,
                reasons,
            })
        })
        .collect::<Vec<_>>();
    candidates.sort_by(|left, right| {
        right
            .score
            .partial_cmp(&left.score)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| left.path.cmp(&right.path))
    });
    candidates.truncate(max_candidates);
    candidates
}

fn search_seeded_first_moves_variants(
    repo: &RepoSpec,
    case: &SuiteCase,
    files: &[FileInfo],
    max_candidates: usize,
) -> Vec<(String, Vec<PathCandidate>, Vec<String>)> {
    let search_component = rank_search_seeded(repo, case, files, max_candidates, true);
    vec![(
        "search_seeded_component_merge".to_string(),
        search_component.0,
        search_component.1,
    )]
}

fn rank_search_seeded(
    repo: &RepoSpec,
    case: &SuiteCase,
    files: &[FileInfo],
    max_candidates: usize,
    include_component_sweep: bool,
) -> (Vec<PathCandidate>, Vec<String>) {
    let by_path = files
        .iter()
        .map(|file| (file.path.clone(), file))
        .collect::<BTreeMap<_, _>>();
    let mut scored = BTreeMap::<String, PathCandidate>::new();
    let mut notes = vec![
        "seeded from current rg-style pattern matches; required_paths used only for scoring"
            .to_string(),
    ];

    for pattern in &case.patterns {
        match capture_rg_baseline(&repo.path, pattern) {
            Ok(baseline) => {
                if !baseline.fallback_reasons.is_empty() {
                    notes.push(format!(
                        "pattern `{pattern}` fallback: {}",
                        baseline.fallback_reasons.join(",")
                    ));
                }
                for (path, matches) in baseline.matches {
                    if !by_path.contains_key(&path) {
                        continue;
                    }
                    let file = by_path.get(&path).expect("checked above");
                    let mut reasons = Vec::new();
                    let lexical = lexical_path_score(case, file, false, &mut reasons);
                    add_signal(
                        &mut scored,
                        &path,
                        20_000.0 + matches.len() as f64 * 25.0 + lexical,
                        &format!("rg pattern `{pattern}`"),
                    );
                    for reason in reasons {
                        add_reason(&mut scored, &path, &reason);
                    }
                }
            }
            Err(err) => notes.push(format!("pattern `{pattern}` failed: {err}")),
        }
    }

    if include_component_sweep {
        let mut terms = expanded_query_terms(&case.prompt);
        for pattern in &case.patterns {
            terms.extend(expanded_query_terms(pattern));
        }
        for candidate in rank_component_sweep(case, files, max_candidates, false, &terms) {
            add_signal(
                &mut scored,
                &candidate.path,
                10_000.0 + candidate.score,
                "component sweep merge",
            );
            for reason in candidate.reasons {
                add_reason(&mut scored, &candidate.path, &reason);
            }
        }
        for candidate in
            rank_first_moves(case, files, FirstMovesVariant::PathLexical, max_candidates)
        {
            add_signal(
                &mut scored,
                &candidate.path,
                8_000.0 + candidate.score,
                "path lexical merge",
            );
            for reason in candidate.reasons {
                add_reason(&mut scored, &candidate.path, &reason);
            }
        }
    }

    let mut candidates = scored.into_values().collect::<Vec<_>>();
    candidates.sort_by(|left, right| {
        right
            .score
            .partial_cmp(&left.score)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| left.path.cmp(&right.path))
    });
    candidates.truncate(max_candidates);
    (candidates, notes)
}

fn rank_component_sweep(
    case: &SuiteCase,
    files: &[FileInfo],
    max_candidates: usize,
    code_bias: bool,
    terms: &BTreeSet<String>,
) -> Vec<PathCandidate> {
    let mut scored = BTreeMap::<String, PathCandidate>::new();
    let mut ranked_terms = terms
        .iter()
        .filter(|term| valuable_query_term(term))
        .cloned()
        .collect::<Vec<_>>();
    ranked_terms.sort_by(|left, right| {
        query_term_priority(right)
            .cmp(&query_term_priority(left))
            .then_with(|| left.cmp(right))
    });
    let mut diverse_paths = BTreeSet::<String>::new();

    for term in ranked_terms {
        let mut term_matches = files
            .iter()
            .filter_map(|file| {
                let path_score = component_match_score(&term, &file.path);
                if path_score <= 0.0 {
                    return None;
                }
                let mut reasons = Vec::new();
                let lexical = lexical_path_score(case, file, code_bias, &mut reasons);
                let total = path_score
                    + lexical
                    + file.prompt_hits as f64 * 20.0
                    + file.anchors.len() as f64 * 3.0
                    + source_role_score(case, &file.path, code_bias);
                Some((file, total, reasons))
            })
            .collect::<Vec<_>>();
        term_matches.sort_by(|left, right| {
            right
                .1
                .partial_cmp(&left.1)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| left.0.path.cmp(&right.0.path))
        });
        for (file, score, reasons) in term_matches.into_iter().take(1) {
            let diversity_boost = if diverse_paths.len() < max_candidates
                && diverse_paths.insert(file.path.clone())
            {
                50_000.0 - diverse_paths.len() as f64 * 100.0
            } else {
                0.0
            };
            add_signal(
                &mut scored,
                &file.path,
                diversity_boost + query_term_priority(&term) as f64 * 100.0 + score,
                &format!("component `{term}`"),
            );
            for reason in reasons {
                add_reason(&mut scored, &file.path, &reason);
            }
        }
    }

    let mut candidates = scored.into_values().collect::<Vec<_>>();
    candidates.sort_by(|left, right| {
        right
            .score
            .partial_cmp(&left.score)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| left.path.cmp(&right.path))
    });
    candidates.truncate(max_candidates);
    candidates
}

fn merge_first_moves_and_scout(
    case: &SuiteCase,
    files: &[FileInfo],
    current_first_moves: &[PathCandidate],
    scout: &ScoutCapture,
    max_candidates: usize,
) -> Vec<PathCandidate> {
    let mut scored = BTreeMap::<String, PathCandidate>::new();
    let by_path = files
        .iter()
        .map(|file| (file.path.clone(), file))
        .collect::<BTreeMap<_, _>>();
    let prompt_lower = case.prompt.to_ascii_lowercase().replace('\\', "/");
    for file in files {
        if prompt_lower.contains(&file.path.to_ascii_lowercase()) {
            add_signal(&mut scored, &file.path, 100_000.0, "explicit path mention");
        }
    }
    let mut changed_files = files.iter().filter(|file| file.changed).collect::<Vec<_>>();
    changed_files.sort_by(|left, right| {
        right
            .prompt_hits
            .cmp(&left.prompt_hits)
            .then_with(|| right.anchors.len().cmp(&left.anchors.len()))
            .then_with(|| left.path.cmp(&right.path))
    });
    for file in changed_files
        .iter()
        .copied()
        .filter(|file| file.prompt_hits > 0 || important_repo_file(&file.path))
    {
        add_signal(
            &mut scored,
            &file.path,
            8_000.0 + file.prompt_hits as f64 * 120.0 + file.anchors.len() as f64 * 12.0,
            "prompt-matching changed path",
        );
    }
    for (index, candidate) in current_first_moves.iter().enumerate() {
        let rank_bonus = current_first_moves.len().saturating_sub(index) as f64 * 50.0;
        add_signal(
            &mut scored,
            &candidate.path,
            10_000.0 + rank_bonus + candidate.score,
            "current first_moves",
        );
        for reason in &candidate.reasons {
            add_reason(&mut scored, &candidate.path, reason);
        }
    }
    for (index, path) in scout_paths(scout).into_iter().enumerate() {
        let score = by_path
            .get(path.as_str())
            .map(|file| file.prompt_hits as f64 * 120.0 + file.anchors.len() as f64 * 12.0)
            .unwrap_or_default();
        let rank_bonus = max_candidates.saturating_sub(index) as f64 * 40.0;
        add_signal(
            &mut scored,
            &path,
            9_000.0 + rank_bonus + score,
            "current scout",
        );
    }
    for file in changed_files {
        add_signal(
            &mut scored,
            &file.path,
            1_000.0 + file.prompt_hits as f64 * 120.0,
            "remaining changed path",
        );
    }
    let mut merged = scored.into_values().collect::<Vec<_>>();
    merged.sort_by(|left, right| {
        right
            .score
            .partial_cmp(&left.score)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| left.path.cmp(&right.path))
    });
    merged.truncate(max_candidates);
    merged
}

fn add_signal(scored: &mut BTreeMap<String, PathCandidate>, path: &str, score: f64, reason: &str) {
    let entry = scored
        .entry(path.to_string())
        .or_insert_with(|| PathCandidate {
            path: path.to_string(),
            score: 0.0,
            reasons: Vec::new(),
        });
    entry.score += score;
    if !entry.reasons.iter().any(|existing| existing == reason) {
        entry.reasons.push(reason.to_string());
    }
}

fn add_reason(scored: &mut BTreeMap<String, PathCandidate>, path: &str, reason: &str) {
    let Some(entry) = scored.get_mut(path) else {
        return;
    };
    if !entry.reasons.iter().any(|existing| existing == reason) {
        entry.reasons.push(reason.to_string());
    }
}

fn scout_paths(scout: &ScoutCapture) -> Vec<String> {
    let preferred = [
        "hybrid_ranked_scout",
        "changed_area_scout",
        "symbol_graph_lite_scout",
        "topic_catalog_scout",
        "inventory_anchor_scout",
    ];
    let mut paths = Vec::new();
    for name in preferred {
        if let Some(record) = scout.records.iter().find(|record| record.name == name) {
            paths.extend(record.selected_paths.iter().cloned());
        }
    }
    let mut seen = BTreeSet::new();
    paths
        .into_iter()
        .filter(|path| seen.insert(path.clone()))
        .collect()
}

fn path_record(
    family: &str,
    operation: &str,
    variant: &str,
    repo: &RepoSpec,
    case: &SuiteCase,
    candidates: &[PathCandidate],
    output: String,
    max_packet_tokens: usize,
    notes: Vec<String>,
) -> OpRecord {
    let selected_paths = candidates
        .iter()
        .map(|candidate| candidate.path.clone())
        .collect::<Vec<_>>();
    let selected_set = selected_paths.iter().cloned().collect::<BTreeSet<_>>();
    let missing_required_paths = missing_required_paths(case, &selected_set);
    let baseline_tokens = approx_tokens(&raw_required_context(repo, case));
    let candidate_tokens = approx_tokens(&output);
    let saved_tokens = baseline_tokens as isize - candidate_tokens as isize;
    let saved_percent = saved_percent(baseline_tokens, saved_tokens);
    let fallback_required = candidate_tokens > max_packet_tokens;
    let fallback_reasons = fallback_required
        .then(|| "packet_token_budget".to_string())
        .into_iter()
        .collect::<Vec<_>>();
    let coverage = coverage_percent(case, &selected_set);
    let intent = operation_intent(operation);
    OpRecord {
        family: family.to_string(),
        operation: operation.to_string(),
        variant: variant.to_string(),
        intent: intent.intent.to_string(),
        useful_when: intent.useful_when.to_string(),
        not_for: intent.not_for.to_string(),
        direct_replacement_safe: intent.direct_replacement_safe(),
        replacement_policy: intent.replacement_policy.to_string(),
        unsafe_to_replace_reason: intent.unsafe_to_replace_reason.to_string(),
        repo: repo.label.clone(),
        case_name: case.name.clone(),
        baseline_tokens,
        candidate_tokens,
        saved_tokens,
        saved_percent,
        latency_ms: 0,
        coverage_percent: coverage,
        fallback_required,
        fallback_reasons,
        verdict: path_verdict(coverage, fallback_required, saved_tokens, saved_percent),
        selected_paths,
        missing_required_paths,
        artifact_paths: Vec::new(),
        notes,
        output_excerpt: truncate(&output, 3_000),
    }
}

fn render_first_moves_packet(
    variant: &str,
    repo: &RepoSpec,
    case: &SuiteCase,
    candidates: &[PathCandidate],
) -> String {
    let mut lines = vec![
        "<first_moves_compare>".to_string(),
        format!(
            "variant: {variant}; repo: {}; case: {}",
            repo.label, case.name
        ),
        "recommended_reads:".to_string(),
    ];
    for candidate in candidates {
        lines.push(format!(
            "- {} ({:.2}) - {}",
            candidate.path,
            candidate.score,
            candidate.reasons.join(", ")
        ));
    }
    lines.push("</first_moves_compare>".to_string());
    lines.join("\n")
}

fn capture_rg_baseline(repo: &Path, pattern: &str) -> anyhow::Result<RgBaseline> {
    let output = run_rg_text(repo, pattern)?;
    let mut fallback_reasons = Vec::new();
    if !matches!(output.code, Some(0) | Some(1)) {
        fallback_reasons.push(format!(
            "rg_text_nonzero_exit_{}",
            output
                .code
                .map(|code| code.to_string())
                .unwrap_or_else(|| "signal".to_string())
        ));
    }

    let (matches, match_fallback_reasons) =
        matches_or_text_fallback(&output.stdout, run_rg_matches(repo, pattern));
    fallback_reasons.extend(match_fallback_reasons);
    let files = matches.keys().cloned().collect::<BTreeSet<_>>();
    if files.is_empty() && !output.stdout.trim().is_empty() {
        fallback_reasons.push("baseline_files_empty_after_parse".to_string());
    }

    Ok(RgBaseline {
        raw_text: output.stdout,
        matches,
        files,
        fallback_reasons,
    })
}

fn run_rg_files(repo: &Path) -> anyhow::Result<String> {
    let output = run_command(repo, "rg", &["--files".to_string()])?;
    if output.code == Some(0) || !output.stdout.trim().is_empty() {
        Ok(output.stdout)
    } else {
        anyhow::bail!("rg --files failed: {}", output.stderr.trim());
    }
}

fn run_git(repo: &Path, args: &[&str]) -> anyhow::Result<String> {
    let args = args.iter().map(ToString::to_string).collect::<Vec<_>>();
    let output = run_command(repo, "git", &args)?;
    if output.code == Some(0) {
        Ok(output.stdout)
    } else {
        anyhow::bail!("git failed: {}", output.stderr.trim());
    }
}

fn run_rg_text(repo: &Path, pattern: &str) -> anyhow::Result<context_reducer_lab::CommandOutput> {
    let output = run_command(repo, "rg", &["-n".to_string(), pattern.to_string()])?;
    if matches!(output.code, Some(0) | Some(1)) || !output.stdout.trim().is_empty() {
        Ok(output)
    } else {
        anyhow::bail!("rg -n failed: {}", output.stderr.trim());
    }
}

fn run_rg_matches(
    repo: &Path,
    pattern: &str,
) -> anyhow::Result<BTreeMap<String, Vec<SearchMatch>>> {
    let output = run_command(
        repo,
        "rg",
        &[
            "--json".to_string(),
            "--line-number".to_string(),
            pattern.to_string(),
        ],
    )?;
    if output.code != Some(0) && output.code != Some(1) {
        anyhow::bail!("rg --json failed: {}", output.stderr.trim());
    }
    Ok(parse_rg_json_matches(&output.stdout))
}

fn matches_or_text_fallback(
    raw_text: &str,
    matches_result: anyhow::Result<BTreeMap<String, Vec<SearchMatch>>>,
) -> (BTreeMap<String, Vec<SearchMatch>>, Vec<String>) {
    let text_matches = parse_rg_text_matches(raw_text);
    match matches_result {
        Ok(matches) if !matches.is_empty() || text_matches.is_empty() => (matches, Vec::new()),
        Ok(_) => (
            text_matches,
            vec!["rg_json_empty_text_fallback".to_string()],
        ),
        Err(err) if !text_matches.is_empty() => (
            text_matches,
            vec![format!("rg_json_failed_text_fallback: {err}")],
        ),
        Err(err) => (BTreeMap::new(), vec![format!("rg_json_failed: {err}")]),
    }
}

fn parse_rg_text_matches(text: &str) -> BTreeMap<String, Vec<SearchMatch>> {
    let mut matches = BTreeMap::<String, Vec<SearchMatch>>::new();
    for line in text.lines() {
        let Some((path, rest)) = line.split_once(':') else {
            continue;
        };
        let Some((line_number, line_text)) = rest.split_once(':') else {
            continue;
        };
        let Ok(line_number) = line_number.parse::<u64>() else {
            continue;
        };
        matches
            .entry(normalize_slashes(path))
            .or_default()
            .push(SearchMatch {
                line_number,
                line: line_text.to_string(),
            });
    }
    matches
}

fn parse_rg_json_matches(text: &str) -> BTreeMap<String, Vec<SearchMatch>> {
    let mut matches = BTreeMap::<String, Vec<SearchMatch>>::new();
    for line in text.lines() {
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
        let line_text = data
            .get("lines")
            .and_then(|lines| lines.get("text"))
            .and_then(Value::as_str)
            .unwrap_or_default()
            .trim_end()
            .to_string();
        matches
            .entry(normalize_slashes(path))
            .or_default()
            .push(SearchMatch {
                line_number,
                line: line_text,
            });
    }
    matches
}

fn path_list_from_lines(text: &str) -> BTreeSet<String> {
    path_list_from_plain_lines(text)
}

fn path_set_from_output(text: &str) -> BTreeSet<String> {
    path_set_from_reducer_output(text)
}

fn git_history_paths(text: &str) -> BTreeSet<String> {
    text.lines()
        .filter_map(|line| {
            let trimmed = line.trim();
            let (path, _) = trimmed.split_once('|')?;
            let path = normalize_slashes(path.trim());
            looks_like_output_path(&path).then_some(path)
        })
        .collect()
}

fn diff_paths(text: &str) -> BTreeSet<String> {
    text.lines()
        .filter_map(|line| {
            let rest = line.strip_prefix("diff --git ")?;
            let (_, right) = rest.split_once(' ')?;
            let path = right.strip_prefix("b/").unwrap_or(right);
            let path = normalize_slashes(path.trim());
            looks_like_output_path(&path).then_some(path)
        })
        .collect()
}

fn looks_like_output_path(text: &str) -> bool {
    context_reducer_lab::looks_like_output_path(text)
}

fn render_file_set_digest(pattern: &str, files: &BTreeSet<String>) -> String {
    let mut lines = vec![
        "rg_file_set_digest".to_string(),
        format!("pattern: {pattern}"),
        format!("files: {}", files.len()),
    ];
    for file in files {
        lines.push(file.clone());
    }
    lines.join("\n")
}

fn render_count_digest(pattern: &str, matches: &BTreeMap<String, Vec<SearchMatch>>) -> String {
    let mut lines = vec![
        "rg_count_digest".to_string(),
        format!("pattern: {pattern}"),
        format!("files: {}", matches.len()),
    ];
    for (path, file_matches) in matches {
        lines.push(format!("{}: {}", path, file_matches.len()));
    }
    lines.push("fallback_required: true".to_string());
    lines.join("\n")
}

fn render_path_list_compact(operation: &str, paths: &BTreeSet<String>, limit: usize) -> String {
    render_compact_path_list(operation, paths, limit)
}

fn render_git_history_digest(baseline: &str) -> String {
    let raw_lines = baseline.lines().collect::<Vec<_>>();
    let paths = git_history_paths(baseline);
    let mut lines = vec![
        "git_history_digest".to_string(),
        format!(
            "commits: {}",
            raw_lines
                .iter()
                .filter(|line| line.starts_with("commit "))
                .count()
        ),
        format!("changed_paths: {}", paths.len()),
        format!("lines_total: {}", raw_lines.len()),
    ];
    lines.extend(
        paths
            .iter()
            .take(BASELINE_SUMMARY_LIMIT)
            .map(|path| format!("- {path}")),
    );
    if !baseline.trim().is_empty() {
        lines.push("fallback_required: true".to_string());
        lines.push("fallback_reason: lossy_git_history".to_string());
    }
    lines.join("\n")
}

fn render_git_filtered_diff_digest(baseline: &str) -> String {
    let raw_lines = baseline.lines().collect::<Vec<_>>();
    let paths = diff_paths(baseline);
    let mut lines = vec![
        "git_filtered_diff_digest".to_string(),
        format!("changed_paths: {}", paths.len()),
        format!("lines_total: {}", raw_lines.len()),
        format!(
            "diff_headers: {}",
            raw_lines
                .iter()
                .filter(|line| line.starts_with("diff --git "))
                .count()
        ),
        format!(
            "hunk_headers: {}",
            raw_lines
                .iter()
                .filter(|line| line.starts_with("@@"))
                .count()
        ),
    ];
    lines.extend(
        paths
            .iter()
            .take(BASELINE_SUMMARY_LIMIT)
            .map(|path| format!("- {path}")),
    );
    if !baseline.trim().is_empty() {
        lines.push("fallback_required: true".to_string());
        lines.push("fallback_reason: lossy_diff_filter".to_string());
    }
    lines.join("\n")
}

fn render_search_text(
    pattern: &str,
    matches: &BTreeMap<String, Vec<SearchMatch>>,
    max_files: usize,
    max_matches_per_file: usize,
) -> (String, BTreeSet<String>, Vec<String>) {
    let mut lines = vec![
        "search_text".to_string(),
        format!("pattern: {pattern}"),
        format!("files: {}", matches.len()),
        format!("max_matches_per_file: {max_matches_per_file}"),
    ];
    let mut candidate_files = BTreeSet::new();
    let mut files_omitted = 0usize;
    let mut matches_omitted = 0usize;
    for (index, (path, file_matches)) in matches.iter().enumerate() {
        if index >= max_files {
            files_omitted += 1;
            continue;
        }
        candidate_files.insert(path.clone());
        lines.push(format!("file: {path}"));
        for search_match in file_matches.iter().take(max_matches_per_file) {
            lines.push(format!(
                "  L{} {}",
                search_match.line_number,
                truncate(&search_match.line, 220)
            ));
        }
        if file_matches.len() > max_matches_per_file {
            matches_omitted += file_matches.len() - max_matches_per_file;
            lines.push(format!(
                "  matches_omitted_lower_bound: {}",
                file_matches.len() - max_matches_per_file
            ));
        }
    }
    let mut fallback_reasons = Vec::new();
    if files_omitted > 0 {
        fallback_reasons.push("max_files".to_string());
        lines.push(format!("files_omitted_lower_bound: {files_omitted}"));
    }
    if matches_omitted > 0 {
        fallback_reasons.push("max_matches_per_file".to_string());
        lines.push(format!("matches_omitted_lower_bound: {matches_omitted}"));
    }
    if !fallback_reasons.is_empty() {
        lines.push("fallback_required: true".to_string());
        lines.push(format!("fallback_reason: {}", fallback_reasons.join(",")));
    }
    (lines.join("\n"), candidate_files, fallback_reasons)
}

fn raw_required_context(repo: &RepoSpec, case: &SuiteCase) -> String {
    let mut text = String::new();
    for rel in &case.required_paths {
        let full = repo.path.join(rel);
        text.push_str(&format!("===== {rel} =====\n"));
        text.push_str(&read_text_lossy(&full).unwrap_or_else(|err| format!("missing: {err}\n")));
        text.push('\n');
    }
    text
}

fn anchors_for_content(text: &str, language: &str, max_items: usize) -> Vec<String> {
    text.lines()
        .enumerate()
        .filter_map(|(index, line)| {
            let trimmed = line.trim();
            let is_anchor = match language {
                "rust" => {
                    trimmed.starts_with("use ")
                        || trimmed.starts_with("pub ")
                        || trimmed.starts_with("fn ")
                        || trimmed.starts_with("impl ")
                        || trimmed.starts_with("struct ")
                        || trimmed.starts_with("enum ")
                        || trimmed.starts_with("trait ")
                }
                "powershell" => {
                    trimmed.starts_with("param(")
                        || trimmed.starts_with("function ")
                        || trimmed.starts_with("class ")
                        || trimmed.starts_with("Import-Module")
                }
                "cpp" => {
                    trimmed.starts_with("#include")
                        || trimmed.starts_with("namespace ")
                        || trimmed.starts_with("class ")
                        || trimmed.starts_with("struct ")
                        || trimmed.starts_with("enum ")
                        || (trimmed.contains('(') && trimmed.ends_with('{'))
                }
                "python" => {
                    trimmed.starts_with("def ")
                        || trimmed.starts_with("async def ")
                        || trimmed.starts_with("class ")
                        || trimmed.starts_with("import ")
                        || trimmed.starts_with("from ")
                }
                "typescript" => {
                    trimmed.starts_with("export ")
                        || trimmed.starts_with("import ")
                        || trimmed.starts_with("class ")
                        || trimmed.starts_with("interface ")
                        || trimmed.starts_with("function ")
                }
                "markdown" => trimmed.starts_with('#'),
                _ => false,
            };
            is_anchor.then(|| format!("L{} {}", index + 1, truncate(trimmed, 180)))
        })
        .take(max_items)
        .collect()
}

fn current_baseline_score(path: &str) -> f64 {
    let rel = path.to_ascii_lowercase();
    let name = rel.rsplit('/').next().unwrap_or_default();
    if name == "agents.md" {
        0.05
    } else if matches!(
        name,
        "readme.md" | "cargo.toml" | "package.json" | "pyproject.toml" | "cmakelists.txt"
    ) {
        0.18
    } else if rel.contains("/src/") || rel.starts_with("src/") {
        0.12
    } else if rel.contains("/tests/") || rel.starts_with("tests/") {
        0.10
    } else {
        0.04
    }
}

#[derive(Clone, Copy)]
enum Intent {
    BuildTest,
    Cache,
    Debug,
    FirstMoves,
    GuiAutomation,
    Implement,
    Review,
    Research,
    General,
}

fn detect_intent(prompt: &str) -> Intent {
    let lower = prompt.to_ascii_lowercase();
    if lower.contains("first_moves")
        || lower.contains("first moves")
        || lower.contains("first-moves")
    {
        Intent::FirstMoves
    } else if lower.contains("dab")
        || lower.contains("gui")
        || lower.contains("automation harness")
        || lower.contains("desktop automation")
    {
        Intent::GuiAutomation
    } else if lower.contains("cache") {
        Intent::Cache
    } else if lower.contains("build") || lower.contains("test") || lower.contains("cargo") {
        Intent::BuildTest
    } else if lower.contains("review") {
        Intent::Review
    } else if lower.contains("bug") || lower.contains("fix") || lower.contains("debug") {
        Intent::Debug
    } else if lower.contains("research") || lower.contains("docs") {
        Intent::Research
    } else if lower.contains("implement") || lower.contains("add ") || lower.contains("change ") {
        Intent::Implement
    } else {
        Intent::General
    }
}

fn intent_boost(intent: Intent, rel: &str) -> Option<(f64, &'static str)> {
    match intent {
        Intent::FirstMoves => {
            if rel.contains("first-moves")
                || rel.contains("first_moves")
                || rel.contains("session/turn.rs")
                || rel.contains("tool_registry_plan")
                || rel.contains("mcp_tool_exposure")
            {
                Some((0.48, "first-moves implementation intent"))
            } else if rel.contains("config") {
                Some((0.20, "first-moves config intent"))
            } else {
                None
            }
        }
        Intent::GuiAutomation => {
            if rel.contains("desktop_automation") || rel.contains("desktop-automation") {
                Some((0.45, "desktop automation intent"))
            } else if rel.contains("tool_registry") || rel.contains("handler") {
                Some((0.20, "automation tool wiring intent"))
            } else {
                None
            }
        }
        Intent::Cache => {
            if rel.contains("cache") || rel.contains("operation_cache") {
                Some((0.42, "cache intent"))
            } else {
                None
            }
        }
        Intent::BuildTest => {
            if rel.ends_with("cargo.toml")
                || rel.ends_with("build.bazel")
                || rel.contains("scripts/build")
                || rel.contains("tests")
            {
                Some((0.34, "build/test intent"))
            } else {
                None
            }
        }
        Intent::Review => {
            if rel.contains("review") || rel.contains("tests") {
                Some((0.26, "review intent"))
            } else {
                None
            }
        }
        Intent::Debug => {
            if rel.contains("tests") || rel.contains("handler") || rel.contains("registry") {
                Some((0.22, "debug intent"))
            } else {
                None
            }
        }
        Intent::Research => {
            if rel.starts_with("docs/") || rel.ends_with("readme.md") {
                Some((0.26, "research/docs intent"))
            } else {
                None
            }
        }
        Intent::Implement => {
            if rel.contains("src/") || rel.contains("tool") || rel.contains("config") {
                Some((0.14, "implementation intent"))
            } else {
                None
            }
        }
        Intent::General => None,
    }
}

fn lexical_path_score(
    case: &SuiteCase,
    file: &FileInfo,
    code_bias: bool,
    reasons: &mut Vec<String>,
) -> f64 {
    let mut score = 0.0;
    let mut matched_terms = 0usize;
    for term in expanded_query_terms(&case.prompt) {
        if !valuable_query_term(&term) {
            continue;
        }
        let term_score = component_match_score(&term, &file.path);
        if term_score <= 0.0 {
            continue;
        }
        matched_terms += 1;
        score += term_score;
        if reasons.len() < 4 {
            reasons.push(format!("path component `{term}`"));
        }
    }
    if matched_terms == 0 {
        return 0.0;
    }
    score += file.prompt_hits as f64 * 25.0;
    score += file.anchors.len() as f64 * 3.0;
    if file.changed {
        score += 120.0;
        reasons.push("changed".to_string());
    }
    if important_repo_file(&file.path) {
        score += 40.0;
    }
    score + source_role_score(case, &file.path, code_bias)
}

fn source_role_score(case: &SuiteCase, path: &str, code_bias: bool) -> f64 {
    let lower_path = path.to_ascii_lowercase();
    let prompt = case.prompt.to_ascii_lowercase();
    let mut score = 0.0;
    if lower_path.contains("/src/") || lower_path.starts_with("src/") {
        score += 90.0;
    }
    if lower_path.contains("/handlers/") || lower_path.contains("context_ops") {
        score += 60.0;
    }
    if lower_path.contains("/docs/") || lower_path.starts_with("docs/") {
        score += if matches!(detect_intent(&case.prompt), Intent::Research) {
            120.0
        } else {
            15.0
        };
    }
    if lower_path.starts_with("docs/_generated") || lower_path.contains("/docs/_generated") {
        score -= 2_500.0;
    }
    if lower_path.contains("context-reducer-lab-results")
        || lower_path.contains("post-deploy")
        || lower_path.contains("benchmark-results")
    {
        score -= 180.0;
    }
    if lower_path.contains("/.codex/skills/")
        || lower_path.starts_with(".codex/skills/")
        || lower_path.contains("/skills/")
    {
        if prompt.contains("session") || prompt.contains("log") || prompt.contains("tool") {
            score += 180.0;
        }
    }
    if lower_path.ends_with("/predict.rs") || lower_path.ends_with("/rank.rs") {
        score += 110.0;
    }
    if prompt.contains("scout")
        && lower_path.contains("repo-context-scout")
        && lower_path.ends_with("/rank.rs")
    {
        score += 650.0;
    }
    if prompt.contains("token-saving") && lower_path.contains("token-saving-tools") {
        score += 120.0;
        if lower_path.contains("plan") {
            score += 320.0;
        }
    }
    if (prompt.contains("c++") || prompt.contains("cpp") || prompt.contains("facade"))
        && lower_path.starts_with("c_core/src/")
    {
        score += 420.0;
    }
    if (prompt.contains("c++") || prompt.contains("cpp")) && lower_path.starts_with("tools/") {
        score -= 320.0;
    }
    if prompt.contains("facade") && lower_path.contains("facade_helpers") {
        score += 360.0;
    }
    if prompt.contains("wrapper") && lower_path.contains("wrappers") {
        score += 360.0;
    }
    if prompt.contains("import") && lower_path.contains("module_setup") {
        score += 360.0;
    }
    if lower_path.ends_with("/search_text.rs") || lower_path.ends_with("/replacement_shadow.rs") {
        score += 130.0;
    }
    if lower_path.ends_with(".cpp") || lower_path.ends_with(".rs") {
        score += if code_bias { 120.0 } else { 35.0 };
    } else if code_bias
        && lower_path.ends_with(".md")
        && !matches!(detect_intent(&case.prompt), Intent::Research)
    {
        score -= 35.0;
    }
    score
}

fn component_match_score(term: &str, path: &str) -> f64 {
    let normalized_path = normalize_component_text(path);
    let file_name = path.rsplit('/').next().unwrap_or(path);
    let stem = file_name.split('.').next().unwrap_or(file_name);
    let normalized_stem = normalize_component_text(stem);
    let normalized_term = normalize_component_text(term);
    if normalized_term.len() < 3 {
        return 0.0;
    }

    let mut score = 0.0;
    if normalized_stem == normalized_term {
        score += 900.0;
    } else if component_contains(&normalized_stem, &normalized_term) {
        score += 620.0;
    } else if component_contains(&normalized_path, &normalized_term) {
        score += 320.0;
    }
    if normalized_term.contains('_') {
        score *= 1.35;
    } else if normalized_term.len() <= 4 {
        score *= 0.72;
    }
    score
}

fn component_contains(haystack: &str, needle: &str) -> bool {
    if haystack == needle || haystack.contains(needle) {
        return true;
    }
    let singular = singularize(needle);
    singular != needle && haystack.contains(&singular)
}

fn expanded_query_terms(text: &str) -> BTreeSet<String> {
    let ordered = ordered_terms(text);
    let mut terms = BTreeSet::new();
    for term in &ordered {
        add_query_term(&mut terms, term);
        for part in term.split('_') {
            add_query_term(&mut terms, part);
        }
    }
    for window_size in [2usize, 3] {
        for window in ordered.windows(window_size) {
            add_query_term(&mut terms, &window.join("_"));
        }
    }
    terms
}

fn add_query_term(terms: &mut BTreeSet<String>, raw: &str) {
    let normalized = normalize_component_text(raw);
    if normalized.len() < 3 {
        return;
    }
    terms.insert(normalized.clone());
    let singular = singularize(&normalized);
    if singular.len() >= 3 {
        terms.insert(singular);
    }
    for embedded in [
        "artifact", "facade", "import", "module", "owned", "python", "ref", "session", "wrapper",
    ] {
        if normalized.contains(embedded) {
            terms.insert(embedded.to_string());
        }
    }
}

fn ordered_terms(text: &str) -> Vec<String> {
    text.split(|ch: char| !ch.is_ascii_alphanumeric() && ch != '_')
        .map(str::trim)
        .filter(|term| term.len() >= 3)
        .map(normalize_component_text)
        .filter(|term| !term.is_empty())
        .collect()
}

fn normalize_component_text(text: &str) -> String {
    let mut output = String::new();
    let mut previous_sep = false;
    for ch in text.chars().flat_map(char::to_lowercase) {
        if ch.is_ascii_alphanumeric() {
            output.push(ch);
            previous_sep = false;
        } else if ch == '_' || ch == '-' || ch == '/' || ch == '\\' || ch == '.' {
            if !previous_sep && !output.is_empty() {
                output.push('_');
            }
            previous_sep = true;
        }
    }
    output.trim_matches('_').to_string()
}

fn singularize(term: &str) -> String {
    if term.ends_with("ies") && term.len() > 4 {
        format!("{}y", &term[..term.len() - 3])
    } else if (term.ends_with("ses")
        || term.ends_with("xes")
        || term.ends_with("zes")
        || term.ends_with("ches")
        || term.ends_with("shes"))
        && term.len() > 4
    {
        term[..term.len() - 2].to_string()
    } else if term.ends_with('s') && term.len() > 3 {
        term[..term.len() - 1].to_string()
    } else {
        term.to_string()
    }
}

fn valuable_query_term(term: &str) -> bool {
    !matches!(
        term,
        "add"
            | "and"
            | "broad"
            | "codex"
            | "current"
            | "find"
            | "for"
            | "from"
            | "improve"
            | "inspect"
            | "latest"
            | "operations"
            | "operation"
            | "project"
            | "serial"
            | "saving"
            | "the"
            | "token"
            | "tool"
            | "tools"
            | "without"
            | "doc"
            | "docs"
    )
}

fn query_term_priority(term: &str) -> usize {
    let mut priority = term.len();
    if matches!(
        term,
        "bmad"
            | "facade"
            | "first_moves"
            | "graphify"
            | "gsd2"
            | "repo_context_scout"
            | "replacement_shadow"
            | "scout"
            | "search_text"
            | "serena"
            | "session"
            | "token_saving"
            | "wrapper"
    ) {
        priority += 28;
    }
    if term.contains('_') {
        priority += 20;
    }
    if term.len() <= 4 {
        priority = priority.saturating_sub(3);
    }
    priority
}

fn important_repo_file(path: &str) -> bool {
    context_reducer_lab::important_repo_file(path)
}

fn path_terms(path: &str) -> BTreeSet<String> {
    path.split(|ch: char| !ch.is_ascii_alphanumeric() && ch != '_')
        .map(str::trim)
        .filter(|term| term.len() >= 3)
        .map(str::to_ascii_lowercase)
        .collect()
}

fn json_string_array(value: Option<&Value>) -> Vec<String> {
    value
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(Value::as_str)
                .map(normalize_slashes)
                .collect()
        })
        .unwrap_or_default()
}

fn missing_required_paths(case: &SuiteCase, selected_paths: &BTreeSet<String>) -> Vec<String> {
    case.required_paths
        .iter()
        .filter(|path| !selected_paths.contains(*path))
        .cloned()
        .collect()
}

fn coverage_percent(case: &SuiteCase, selected_paths: &BTreeSet<String>) -> f64 {
    if case.required_paths.is_empty() {
        return 100.0;
    }
    let hits = case
        .required_paths
        .iter()
        .filter(|path| selected_paths.contains(*path))
        .count();
    hits as f64 * 100.0 / case.required_paths.len() as f64
}

fn saved_percent(baseline_tokens: usize, saved_tokens: isize) -> f64 {
    if baseline_tokens == 0 {
        0.0
    } else {
        saved_tokens as f64 * 100.0 / baseline_tokens as f64
    }
}

fn path_verdict(
    coverage_percent: f64,
    fallback_required: bool,
    saved_tokens: isize,
    saved_percent: f64,
) -> String {
    if fallback_required {
        "needs_improvement".to_string()
    } else if coverage_percent >= 80.0 && saved_tokens >= 32 && saved_percent >= 30.0 {
        "shadow_candidate".to_string()
    } else if coverage_percent >= 50.0 {
        "shadow_only".to_string()
    } else {
        "discard".to_string()
    }
}

fn search_verdict(
    coverage_percent: f64,
    fallback_required: bool,
    saved_tokens: isize,
    saved_percent: f64,
) -> String {
    if coverage_percent < 100.0 && !fallback_required {
        "fail_missing_files".to_string()
    } else if fallback_required {
        "fallback_required".to_string()
    } else if saved_tokens >= 32 && saved_percent >= 30.0 {
        "shadow_candidate".to_string()
    } else {
        "fail_savings".to_string()
    }
}

fn summarize_decisions(records: &[OpRecord]) -> Vec<DecisionSummary> {
    let mut groups = BTreeMap::<(String, String, String), Vec<&OpRecord>>::new();
    for record in records {
        groups
            .entry((
                record.family.clone(),
                record.operation.clone(),
                record.variant.clone(),
            ))
            .or_default()
            .push(record);
    }
    groups
        .into_iter()
        .map(|((family, operation, variant), records)| {
            let count = records.len();
            let avg_saved_tokens =
                records.iter().map(|record| record.saved_tokens as f64).sum::<f64>()
                    / count as f64;
            let avg_saved_percent =
                records.iter().map(|record| record.saved_percent).sum::<f64>() / count as f64;
            let avg_coverage_percent =
                records.iter().map(|record| record.coverage_percent).sum::<f64>() / count as f64;
            let fallback_count = records
                .iter()
                .filter(|record| record.fallback_required)
                .count();
            let shadow_count = records
                .iter()
                .filter(|record| record.verdict == "shadow_candidate")
                .count();
            let verdict = if shadow_count == count {
                "promote_shadow".to_string()
            } else if shadow_count > 0 {
                "keep_shadow_collect_more".to_string()
            } else if fallback_count > 0 {
                "needs_artifact_or_caps".to_string()
            } else if avg_coverage_percent >= 50.0 {
                "shadow_only".to_string()
            } else {
                "discard".to_string()
            };
            DecisionSummary {
                family,
                operation,
                variant,
                verdict,
                records: count,
                avg_saved_tokens,
                avg_saved_percent,
                avg_coverage_percent,
                reason: format!(
                    "shadow_candidate={shadow_count} fallback={fallback_count} avg_coverage={avg_coverage_percent:.1}"
                ),
            }
        })
        .collect()
}

fn markdown_report(report: &OpCompareReport) -> String {
    let mut lines = vec![
        "# Current Operation Comparison".to_string(),
        String::new(),
        format!("Generated: {}", report.timestamp),
        format!("Artifacts: {}", report.artifact_dir),
        format!("Max candidates: {}", report.max_candidates),
        format!("Max packet tokens: {}", report.max_packet_tokens),
        String::new(),
        "## Intent Policy".to_string(),
        String::new(),
        "| operation | intent | replacement policy | useful when | not for |".to_string(),
        "| --- | --- | --- | --- | --- |".to_string(),
    ];
    for operation in unique_operations(&report.records) {
        let intent = operation_intent(&operation);
        lines.push(format!(
            "| `{}` | `{}` | `{}` | {} | {} |",
            operation, intent.intent, intent.replacement_policy, intent.useful_when, intent.not_for
        ));
    }
    lines.extend([
        String::new(),
        "## Decisions".to_string(),
        String::new(),
        "| family | operation | variant | verdict | records | avg saved tokens | avg saved % | avg coverage % | reason |".to_string(),
        "| --- | --- | --- | --- | ---: | ---: | ---: | ---: | --- |".to_string(),
    ]);
    for decision in &report.decisions {
        lines.push(format!(
            "| `{}` | `{}` | `{}` | `{}` | {} | {:.1} | {:.1} | {:.1} | {} |",
            decision.family,
            decision.operation,
            decision.variant,
            decision.verdict,
            decision.records,
            decision.avg_saved_tokens,
            decision.avg_saved_percent,
            decision.avg_coverage_percent,
            decision.reason
        ));
    }
    lines.extend([
        String::new(),
        "## Records".to_string(),
        String::new(),
        "| family | operation | variant | repo | case | verdict | saved tokens | saved % | coverage % | fallback | missing |".to_string(),
        "| --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | --- | ---: |".to_string(),
    ]);
    for record in &report.records {
        lines.push(format!(
            "| `{}` | `{}` | `{}` | `{}` | `{}` | `{}` | {} | {:.1} | {:.1} | {} | {} |",
            record.family,
            record.operation,
            record.variant,
            record.repo,
            record.case_name,
            record.verdict,
            record.saved_tokens,
            record.saved_percent,
            record.coverage_percent,
            record.fallback_required,
            record.missing_required_paths.len()
        ));
    }
    lines.join("\n")
}

fn unique_operations(records: &[OpRecord]) -> Vec<String> {
    records
        .iter()
        .map(|record| record.operation.clone())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}

fn write_artifact(path: &Path, text: &str) -> Vec<String> {
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    match fs::write(path, text) {
        Ok(()) => vec![path.display().to_string()],
        Err(err) => vec![format!("failed to write {}: {err}", path.display())],
    }
}

fn append_jsonl<T: Serialize>(
    reports_dir: &Path,
    name: &str,
    value: &T,
) -> anyhow::Result<PathBuf> {
    let path = reports_dir.join(format!("{name}.jsonl"));
    let mut file = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
        .with_context(|| format!("failed to append {}", path.display()))?;
    use std::io::Write;
    writeln!(file, "{}", serde_json::to_string(value)?)?;
    Ok(path)
}

fn tool_output_text(output: &context_reducer_lab::CommandOutput) -> String {
    format!(
        "exit_code: {:?}\nstdout:\n{}\nstderr:\n{}",
        output.code, output.stdout, output.stderr
    )
}

fn skipped_record(
    family: &str,
    operation: &str,
    variant: &str,
    repo: &str,
    case_name: &str,
    reason: &str,
) -> OpRecord {
    let intent = operation_intent(operation);
    OpRecord {
        family: family.to_string(),
        operation: operation.to_string(),
        variant: variant.to_string(),
        intent: intent.intent.to_string(),
        useful_when: intent.useful_when.to_string(),
        not_for: intent.not_for.to_string(),
        direct_replacement_safe: intent.direct_replacement_safe(),
        replacement_policy: intent.replacement_policy.to_string(),
        unsafe_to_replace_reason: intent.unsafe_to_replace_reason.to_string(),
        repo: repo.to_string(),
        case_name: case_name.to_string(),
        baseline_tokens: 0,
        candidate_tokens: 0,
        saved_tokens: 0,
        saved_percent: 0.0,
        latency_ms: 0,
        coverage_percent: 0.0,
        fallback_required: true,
        fallback_reasons: vec![reason.to_string()],
        verdict: "skipped".to_string(),
        selected_paths: Vec::new(),
        missing_required_paths: Vec::new(),
        artifact_paths: Vec::new(),
        notes: vec![reason.to_string()],
        output_excerpt: reason.to_string(),
    }
}

fn safe_name(value: &str) -> String {
    let safe = value
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() || matches!(ch, '.' | '_' | '-') {
                ch
            } else {
                '-'
            }
        })
        .collect::<String>()
        .trim_matches('-')
        .to_string();
    if safe.is_empty() {
        "item".to_string()
    } else {
        safe
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    fn file(path: &str, changed: bool) -> FileInfo {
        FileInfo {
            path: path.to_string(),
            anchors: Vec::new(),
            prompt_hits: 0,
            changed,
            path_terms: path_terms(path),
        }
    }

    #[test]
    fn merge_prefers_explicit_current_scout_then_generic_changed_paths() {
        let case = SuiteCase {
            name: "case".to_string(),
            repo: "repo".to_string(),
            prompt: "inspect src/explicit.rs".to_string(),
            required_paths: vec![],
            patterns: vec![],
        };
        let files = vec![
            file("src/explicit.rs", false),
            file("src/changed.rs", true),
            file("src/current.rs", false),
            file("src/scout.rs", false),
        ];
        let current = vec![PathCandidate {
            path: "src/current.rs".to_string(),
            score: 0.9,
            reasons: vec!["current".to_string()],
        }];
        let scout = ScoutCapture {
            records: vec![CurrentScoutRecord {
                name: "hybrid_ranked_scout".to_string(),
                candidate_tokens: 1,
                selected_paths: vec!["src/scout.rs".to_string()],
                packet: String::new(),
                notes: Vec::new(),
            }],
            artifact_paths: Vec::new(),
            notes: Vec::new(),
        };

        let merged = merge_first_moves_and_scout(&case, &files, &current, &scout, 4);
        let paths = merged.into_iter().map(|item| item.path).collect::<Vec<_>>();

        assert_eq!(
            paths,
            vec![
                "src/explicit.rs",
                "src/current.rs",
                "src/scout.rs",
                "src/changed.rs"
            ]
        );
    }

    #[test]
    fn merge_does_not_let_many_generic_changed_paths_starve_current_hits() {
        let case = SuiteCase {
            name: "case".to_string(),
            repo: "repo".to_string(),
            prompt: "summarize token saving research".to_string(),
            required_paths: vec![],
            patterns: vec![],
        };
        let mut files = (0..20)
            .map(|idx| file(&format!("src/changed_{idx}.rs"), true))
            .collect::<Vec<_>>();
        files.push(file("docs/token-saving-tools/README.md", false));
        let current = vec![PathCandidate {
            path: "docs/token-saving-tools/README.md".to_string(),
            score: 0.9,
            reasons: vec!["current".to_string()],
        }];
        let scout = ScoutCapture {
            records: Vec::new(),
            artifact_paths: Vec::new(),
            notes: Vec::new(),
        };

        let merged = merge_first_moves_and_scout(&case, &files, &current, &scout, 12);
        let paths = merged.into_iter().map(|item| item.path).collect::<Vec<_>>();

        assert!(paths.contains(&"docs/token-saving-tools/README.md".to_string()));
    }

    #[test]
    fn current_scout_records_mark_packets_over_token_budget_as_fallback() {
        let repo = RepoSpec {
            label: "repo".to_string(),
            path: PathBuf::from("."),
        };
        let case = SuiteCase {
            name: "case".to_string(),
            repo: "repo".to_string(),
            prompt: "inspect src/lib.rs".to_string(),
            required_paths: vec!["src/lib.rs".to_string()],
            patterns: vec![],
        };
        let scout = ScoutCapture {
            records: vec![CurrentScoutRecord {
                name: "hybrid_ranked_scout".to_string(),
                candidate_tokens: 11,
                selected_paths: vec!["src/lib.rs".to_string()],
                packet: "large packet".to_string(),
                notes: Vec::new(),
            }],
            artifact_paths: Vec::new(),
            notes: Vec::new(),
        };

        let records = current_scout_records(&repo, &case, &scout, 10);

        assert_eq!(records.len(), 1);
        assert!(records[0].fallback_required);
        assert_eq!(records[0].fallback_reasons, vec!["max_packet_tokens"]);
        assert_eq!(records[0].verdict, "needs_improvement");
    }

    #[test]
    fn current_first_moves_source_extracts_explicit_path() {
        let case = SuiteCase {
            name: "case".to_string(),
            repo: "repo".to_string(),
            prompt: "please inspect src/lib.rs".to_string(),
            required_paths: vec![],
            patterns: vec![],
        };
        let files = vec![file("src/lib.rs", false), file("src/other.rs", false)];

        let ranked = rank_first_moves(&case, &files, FirstMovesVariant::CurrentSource, 2);

        assert_eq!(ranked[0].path, "src/lib.rs");
        assert!(
            ranked[0]
                .reasons
                .iter()
                .any(|reason| reason.contains("explicit path"))
        );
    }

    #[test]
    fn expanded_query_terms_preserve_compounds_and_singulars() {
        let terms = expanded_query_terms("Improve first_moves search-text facades wrappers");

        assert!(terms.contains("first_moves"));
        assert!(terms.contains("search_text"));
        assert!(terms.contains("facade"));
        assert!(terms.contains("wrapper"));
    }

    #[test]
    fn component_sweep_diversifies_across_prompt_components() {
        let case = SuiteCase {
            name: "case".to_string(),
            repo: "repo".to_string(),
            prompt: "Improve first_moves search_text scout replacement_shadow token-saving docs"
                .to_string(),
            required_paths: vec![],
            patterns: vec![],
        };
        let files = vec![
            file("codex-rs/first-moves/src/predict.rs", false),
            file(
                "codex-rs/core/src/tools/handlers/context_ops/search_text.rs",
                false,
            ),
            file(
                "codex-rs/core/src/tools/handlers/replacement_shadow.rs",
                false,
            ),
            file("codex-rs/repo-context-scout/src/rank.rs", false),
            file(
                "docs/token-saving-tools/codex-fork-token-saving-plan.md",
                false,
            ),
            file("codex-rs/core/src/session/first_moves.rs", false),
        ];

        let ranked = rank_first_moves(&case, &files, FirstMovesVariant::ComponentSweep, 5);
        let paths = ranked
            .into_iter()
            .map(|candidate| candidate.path)
            .collect::<BTreeSet<_>>();

        assert!(paths.contains("codex-rs/core/src/tools/handlers/context_ops/search_text.rs"));
        assert!(paths.contains("codex-rs/core/src/tools/handlers/replacement_shadow.rs"));
        assert!(paths.contains("codex-rs/repo-context-scout/src/rank.rs"));
        assert!(paths.contains("docs/token-saving-tools/codex-fork-token-saving-plan.md"));
    }

    #[test]
    fn file_cache_key_is_prompt_scoped() {
        let repo = Path::new("repo");

        assert_ne!(
            file_cache_key(repo, "inspect reducer code"),
            file_cache_key(repo, "inspect session crash")
        );
    }

    #[test]
    fn rg_json_failure_uses_text_matches_instead_of_empty_baseline() {
        let raw_text = "src/lib.rs:10:needle\nsrc/main.rs:3:needle\n";

        let (matches, fallback_reasons) =
            matches_or_text_fallback(raw_text, Err(anyhow::anyhow!("json failed")));

        assert_eq!(matches.len(), 2);
        assert!(matches.contains_key("src/lib.rs"));
        assert!(matches.contains_key("src/main.rs"));
        assert!(
            fallback_reasons
                .iter()
                .any(|reason| reason.starts_with("rg_json_failed_text_fallback"))
        );
    }

    #[test]
    fn compact_path_list_is_parseable_and_fallback_marked_when_capped() {
        let paths = BTreeSet::from([
            "src/a.rs".to_string(),
            "src/b.rs".to_string(),
            "src/c.rs".to_string(),
        ]);

        let output = render_path_list_compact("rg_files_compact", &paths, 2);
        let parsed = path_set_from_output(&output);

        assert!(output.contains("fallback_required: true"));
        assert_eq!(
            parsed,
            BTreeSet::from(["src/a.rs".to_string(), "src/b.rs".to_string()])
        );
    }

    #[test]
    fn compact_path_list_samples_across_groups() {
        let paths = BTreeSet::from([
            "AGENTS.md".to_string(),
            "alpha/one.rs".to_string(),
            "alpha/two.rs".to_string(),
            "beta/one.rs".to_string(),
            "beta/two.rs".to_string(),
            "gamma/one.rs".to_string(),
        ]);

        let output = render_path_list_compact("rg_files_compact", &paths, 4);
        let parsed = path_set_from_output(&output);

        assert!(output.contains("top_dirs:"));
        assert_eq!(
            parsed,
            BTreeSet::from([
                "AGENTS.md".to_string(),
                "alpha/one.rs".to_string(),
                "beta/one.rs".to_string(),
                "gamma/one.rs".to_string(),
            ])
        );
    }

    #[test]
    fn git_history_and_diff_digests_emit_parseable_paths() {
        let history = render_git_history_digest(
            "commit abc\n src/lib.rs | 2 +-\n README.md | 1 +\n 2 files changed\n",
        );
        let diff =
            render_git_filtered_diff_digest("diff --git a/src/lib.rs b/src/lib.rs\n@@ -1 +1 @@\n");

        assert!(path_set_from_output(&history).contains("src/lib.rs"));
        assert!(path_set_from_output(&history).contains("README.md"));
        assert!(path_set_from_output(&diff).contains("src/lib.rs"));
        assert!(history.contains("fallback_reason: lossy_git_history"));
        assert!(diff.contains("fallback_reason: lossy_diff_filter"));
    }
}
