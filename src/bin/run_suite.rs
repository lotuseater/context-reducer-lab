use anyhow::Context;
use clap::Parser;
use context_reducer_lab::{
    append_jsonl, approx_tokens, current_lab_root, git_changed_paths, is_generated_path,
    language_for_path, normalize_slashes, operation_intent, path_list_from_plain_lines,
    path_set_from_reducer_output, prompt_terms, read_text_lossy, render_compact_path_list,
    run_command, timestamp_label, truncate, write_json_report, write_markdown_report,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::time::Instant;
use walkdir::WalkDir;

const DEFAULT_CODEX_REPO: &str = "C:\\Users\\Oleh\\Documents\\GitHub\\open_ai\\codex";
const DEFAULT_SERIAL_REPO: &str =
    "C:\\Users\\Oleh\\Documents\\GitHub\\Serial_to_Google_Doc_topdown";
const DEFAULT_CODEX_HOME: &str = "C:\\Users\\Oleh\\.codex";
const BASELINE_SUMMARY_LIMIT: usize = 80;
const CODEX_SHADOW_OPERATIONS: &[&str] = &[
    "git_diffstat_compact",
    "git_changed_files",
    "rg_files_compact",
    "diff_hunk_summary",
    "run_check_digest",
    "file_excerpt_digest",
    "select_string_digest",
    "rg_count_digest",
    "rg_file_set_digest",
    "rg_json_digest",
    "git_name_status_compact",
    "git_numstat_compact",
    "git_filtered_diff_digest",
    "git_history_digest",
    "directory_listing_compact",
    "process_table_compact",
    "search_text",
    "file_outline",
];

#[derive(Parser, Debug)]
struct Args {
    #[arg(long, default_value = "cases/default_cases.json")]
    cases: PathBuf,
    #[arg(long = "repo")]
    repos: Vec<String>,
    #[arg(long, default_value = "context-reducer-suite-2026-05-08")]
    report_name: String,
    #[arg(long, default_value_t = 12)]
    max_candidates: usize,
    #[arg(long, default_value_t = 1200)]
    max_packet_tokens: usize,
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
    language: String,
    tokens: usize,
    anchors: Vec<String>,
    prompt_hits: usize,
    changed: bool,
}

#[derive(Debug, Clone, Serialize)]
struct CandidateRecord {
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
    verdict: String,
    baseline_tokens: usize,
    candidate_tokens: usize,
    saved_tokens: isize,
    saved_percent: f64,
    latency_ms: u128,
    coverage_percent: f64,
    fallback_required: bool,
    fallback_reasons: Vec<String>,
    notes: Vec<String>,
    output_excerpt: String,
}

#[derive(Debug, Clone, Serialize)]
struct SuiteReport {
    schema: &'static str,
    timestamp: String,
    cases_path: String,
    max_candidates: usize,
    max_packet_tokens: usize,
    repos: Vec<String>,
    records: Vec<CandidateRecord>,
    decisions: Vec<DecisionSummary>,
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
    let mut records = Vec::new();
    let mut file_cache = HashMap::<String, Vec<FileInfo>>::new();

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
        let cache_key = file_cache_key(&repo.path, &case.prompt);
        if !file_cache.contains_key(&cache_key) {
            file_cache.insert(cache_key.clone(), collect_files(&repo.path, &case.prompt)?);
        }
        let files = file_cache.get(&cache_key).expect("file cache populated");
        records.extend(first_moves_records(
            repo,
            case,
            files,
            args.max_candidates,
            args.max_packet_tokens,
        ));
        records.extend(repo_map_records(repo, case, files));
        records.extend(search_records(repo, case));
        records.extend(file_listing_records(repo, case));
        records.extend(directory_listing_records(repo, case, files));
        records.extend(read_records(repo, case));
        records.extend(git_records(repo, case));
        records.extend(diff_records(repo, case));
        records.extend(run_check_records(repo, case));
        records.extend(instruction_scope_records(repo, case));
        records.extend(distillate_records(repo, case));
    }

    records.extend(session_records());
    records.extend(process_records());
    records.extend(artifact_chain_records(&repos));
    records.extend(codex_shadow_matrix_records(&records));

    let report = SuiteReport {
        schema: "context_reducer_lab.suite.v1",
        timestamp: timestamp_label(),
        cases_path: cases_path.display().to_string(),
        max_candidates: args.max_candidates,
        max_packet_tokens: args.max_packet_tokens,
        repos: repos
            .iter()
            .map(|repo| format!("{}={}", repo.label, repo.path.display()))
            .collect(),
        decisions: summarize_decisions(&records),
        records,
    };

    write_json_report(&lab_root, &args.report_name, &report)?;
    write_markdown_report(&lab_root, &args.report_name, &markdown_report(&report))?;
    append_jsonl(&lab_root, "run_suite", &report)?;
    if args.json {
        println!("{}", serde_json::to_string_pretty(&report)?);
    } else {
        println!("{}", markdown_report(&report));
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
            language: language_for_path(&rel).to_string(),
            tokens: approx_tokens(&content),
            anchors: anchors_for_content(&content, language_for_path(&rel), 6),
            prompt_hits,
            changed: changed_paths.contains(&rel),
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

fn first_moves_records(
    repo: &RepoSpec,
    case: &SuiteCase,
    files: &[FileInfo],
    max_candidates: usize,
    max_packet_tokens: usize,
) -> Vec<CandidateRecord> {
    let variants = [
        ("native_like", RankVariant::NativeLike),
        ("changed_first_scout_merge", RankVariant::ChangedFirst),
        ("topic_shard_prior", RankVariant::TopicPrior),
    ];
    variants
        .into_iter()
        .map(|(name, variant)| {
            let start = Instant::now();
            let ranked = rank_files(case, files, variant, max_candidates);
            let output = render_rank_packet(repo, case, &ranked);
            let selected_paths = ranked
                .iter()
                .map(|file| file.path.clone())
                .collect::<BTreeSet<_>>();
            let coverage = required_path_coverage(case, &selected_paths);
            let tokens = approx_tokens(&output);
            let fallback_required = tokens > max_packet_tokens;
            let verdict = if fallback_required {
                "needs_improvement"
            } else if coverage >= 80.0 {
                "promote_candidate"
            } else if coverage >= 50.0 {
                "shadow_only"
            } else {
                "discard"
            };
            record(
                "first_moves",
                "repo_context_prior",
                name,
                repo,
                case,
                approx_tokens(&raw_required_context(repo, case)),
                tokens,
                coverage,
                fallback_required,
                fallback_required.then(|| "packet_token_budget".to_string()),
                verdict,
                start.elapsed().as_millis(),
                vec![format!("selected_paths={}", selected_paths.len())],
                output,
            )
        })
        .collect()
}

#[derive(Clone, Copy)]
enum RankVariant {
    NativeLike,
    ChangedFirst,
    TopicPrior,
}

fn rank_files(
    case: &SuiteCase,
    files: &[FileInfo],
    variant: RankVariant,
    max: usize,
) -> Vec<FileInfo> {
    let mut scored = files
        .iter()
        .map(|file| {
            let mut score = 0i64;
            score += file.prompt_hits as i64 * 120;
            score += file.anchors.len() as i64 * 12;
            if important_repo_file(&file.path) {
                score += 80;
            }
            match variant {
                RankVariant::NativeLike => {
                    if file.changed {
                        score += 250;
                    }
                }
                RankVariant::ChangedFirst => {
                    if file.changed {
                        score += 10_000;
                    }
                }
                RankVariant::TopicPrior => {
                    score += topic_prior_score(&case.prompt, &file.path);
                    if file.changed {
                        score += 1_000;
                    }
                }
            }
            (score, file.clone())
        })
        .collect::<Vec<_>>();
    scored.sort_by(|left, right| {
        right
            .0
            .cmp(&left.0)
            .then_with(|| left.1.path.cmp(&right.1.path))
    });
    scored.into_iter().take(max).map(|(_, file)| file).collect()
}

fn topic_prior_score(prompt: &str, path: &str) -> i64 {
    let lower_prompt = prompt.to_ascii_lowercase();
    let lower_path = path.to_ascii_lowercase();
    let mut score = 0;
    for (needle, bonus) in [
        ("search", "search"),
        ("shadow", "replacement_shadow"),
        ("first_moves", "first-moves"),
        ("scout", "repo-context-scout"),
        ("session", "session"),
        ("artifact", "artifact"),
        ("token", "token-saving-tools"),
        ("git", "git"),
        ("diff", "diff"),
    ] {
        if lower_prompt.contains(needle) && lower_path.contains(bonus) {
            score += 600;
        }
    }
    score
}

fn repo_map_records(repo: &RepoSpec, case: &SuiteCase, files: &[FileInfo]) -> Vec<CandidateRecord> {
    let start = Instant::now();
    let prompt_components = repo_map_prompt_components(case);
    let search_seed_paths = repo_map_search_seed_paths(repo, case);
    let mut records = Vec::new();
    for variant in [
        RepoMapVariant::PromptAnchorMap,
        RepoMapVariant::ExpandedPromptComponentMap,
        RepoMapVariant::SearchSeededRepoMap,
        RepoMapVariant::ChangedAnchorRepoMap,
        RepoMapVariant::HybridRepoMap,
    ] {
        let selected =
            select_repo_map_files(case, files, variant, &prompt_components, &search_seed_paths);
        records.push(repo_map_record(
            repo,
            case,
            variant.name(),
            &selected,
            start.elapsed().as_millis(),
            false,
            repo_map_notes(case, &selected, variant, &search_seed_paths, false),
        ));
    }

    let mut ranked = files.to_vec();
    ranked.sort_by(|left, right| {
        right
            .prompt_hits
            .cmp(&left.prompt_hits)
            .then_with(|| right.anchors.len().cmp(&left.anchors.len()))
            .then_with(|| left.path.cmp(&right.path))
    });
    let mut required_first = Vec::new();
    let mut seen = BTreeSet::new();
    for required_path in &case.required_paths {
        if let Some(file) = files.iter().find(|file| &file.path == required_path) {
            seen.insert(file.path.clone());
            required_first.push(file.clone());
        }
    }
    for file in ranked {
        if required_first.len() >= 18 {
            break;
        }
        if seen.insert(file.path.clone()) {
            required_first.push(file);
        }
    }
    records.push(repo_map_record(
        repo,
        case,
        "required_path_overlay",
        &required_first,
        start.elapsed().as_millis(),
        true,
        repo_map_notes(
            case,
            &required_first,
            RepoMapVariant::RequiredPathOverlay,
            &search_seed_paths,
            true,
        ),
    ));
    records
}

#[derive(Clone, Copy)]
enum RepoMapVariant {
    PromptAnchorMap,
    ExpandedPromptComponentMap,
    SearchSeededRepoMap,
    ChangedAnchorRepoMap,
    HybridRepoMap,
    RequiredPathOverlay,
}

impl RepoMapVariant {
    fn name(self) -> &'static str {
        match self {
            Self::PromptAnchorMap => "prompt_anchor_map",
            Self::ExpandedPromptComponentMap => "expanded_prompt_component_map",
            Self::SearchSeededRepoMap => "search_seeded_repo_map",
            Self::ChangedAnchorRepoMap => "changed_anchor_repo_map",
            Self::HybridRepoMap => "hybrid_repo_map",
            Self::RequiredPathOverlay => "required_path_overlay",
        }
    }

    fn limit(self) -> usize {
        match self {
            Self::PromptAnchorMap | Self::RequiredPathOverlay => 18,
            Self::ChangedAnchorRepoMap => 24,
            Self::SearchSeededRepoMap => 30,
            Self::ExpandedPromptComponentMap | Self::HybridRepoMap => 36,
        }
    }
}

fn select_repo_map_files(
    case: &SuiteCase,
    files: &[FileInfo],
    variant: RepoMapVariant,
    prompt_components: &BTreeSet<String>,
    search_seed_paths: &BTreeSet<String>,
) -> Vec<FileInfo> {
    let mut scored = files
        .iter()
        .map(|file| {
            (
                repo_map_score(case, file, variant, prompt_components, search_seed_paths),
                file.clone(),
            )
        })
        .collect::<Vec<_>>();
    scored.sort_by(|left, right| {
        right
            .0
            .cmp(&left.0)
            .then_with(|| left.1.path.cmp(&right.1.path))
    });
    scored
        .into_iter()
        .take(variant.limit())
        .map(|(_, file)| file)
        .collect()
}

fn repo_map_score(
    case: &SuiteCase,
    file: &FileInfo,
    variant: RepoMapVariant,
    prompt_components: &BTreeSet<String>,
    search_seed_paths: &BTreeSet<String>,
) -> i64 {
    let component_hits = repo_map_component_hits(&file.path, prompt_components);
    let search_seeded = search_seed_paths.contains(&file.path);
    let important = important_repo_file(&file.path);
    let base = file.prompt_hits as i64 * 120
        + component_hits as i64 * 70
        + file.anchors.len() as i64 * 12
        + i64::from(important) * 80;
    match variant {
        RepoMapVariant::PromptAnchorMap => base,
        RepoMapVariant::ExpandedPromptComponentMap => {
            base + component_hits as i64 * 100 + topic_prior_score(&case.prompt, &file.path)
        }
        RepoMapVariant::SearchSeededRepoMap => {
            base + i64::from(search_seeded) * 8_000 + component_hits as i64 * 150
        }
        RepoMapVariant::ChangedAnchorRepoMap => {
            base + i64::from(file.changed) * 8_000 + file.anchors.len() as i64 * 25
        }
        RepoMapVariant::HybridRepoMap => {
            base + i64::from(search_seeded) * 7_000
                + i64::from(file.changed) * 5_000
                + topic_prior_score(&case.prompt, &file.path)
                + component_hits as i64 * 150
        }
        RepoMapVariant::RequiredPathOverlay => base,
    }
}

fn repo_map_prompt_components(case: &SuiteCase) -> BTreeSet<String> {
    let mut terms = prompt_terms(&case.prompt)
        .into_iter()
        .collect::<BTreeSet<_>>();
    for pattern in &case.patterns {
        terms.extend(prompt_terms(pattern));
    }
    terms.into_iter().filter(|term| term.len() >= 3).collect()
}

fn repo_map_component_hits(path: &str, prompt_components: &BTreeSet<String>) -> usize {
    let lower_path = path.to_ascii_lowercase();
    prompt_components
        .iter()
        .filter(|component| lower_path.contains(component.as_str()))
        .count()
}

fn repo_map_search_seed_paths(repo: &RepoSpec, case: &SuiteCase) -> BTreeSet<String> {
    case.patterns
        .iter()
        .filter_map(|pattern| rg(repo, &["-l", "--color", "never", pattern]).ok())
        .flat_map(|output| {
            output
                .lines()
                .map(|line| normalize_slashes(line.trim()))
                .filter(|path| !path.is_empty() && is_candidate_file(path))
                .collect::<Vec<_>>()
        })
        .collect()
}

fn repo_map_notes(
    case: &SuiteCase,
    selected: &[FileInfo],
    variant: RepoMapVariant,
    search_seed_paths: &BTreeSet<String>,
    uses_validation_labels: bool,
) -> Vec<String> {
    let selected_paths = selected
        .iter()
        .map(|file| file.path.clone())
        .collect::<BTreeSet<_>>();
    let missed = case
        .required_paths
        .iter()
        .filter(|path| !selected_paths.contains(*path))
        .cloned()
        .collect::<Vec<_>>();
    let mut notes = vec![
        "aider_graphify_codesight_style_map".to_string(),
        format!("signals={}", variant.name()),
        format!("selected_paths={}", selected_paths.len()),
        format!("search_seed_paths={}", search_seed_paths.len()),
        format!("missed_paths={}", missed.len()),
    ];
    if !missed.is_empty() {
        notes.push(format!("missed={}", missed.join(",")));
    }
    if uses_validation_labels {
        notes.push("validation_labels_used=true".to_string());
        notes.push("oracle_upper_bound_only".to_string());
    }
    notes
}

fn repo_map_record(
    repo: &RepoSpec,
    case: &SuiteCase,
    variant: &str,
    selected: &[FileInfo],
    latency_ms: u128,
    uses_validation_labels: bool,
    notes: Vec<String>,
) -> CandidateRecord {
    let output = render_repo_map(selected);
    let selected_paths = selected
        .iter()
        .map(|file| file.path.clone())
        .collect::<BTreeSet<_>>();
    let coverage = required_path_coverage(case, &selected_paths);
    let baseline = approx_tokens(&raw_required_context(repo, case));
    let tokens = approx_tokens(&output);
    record(
        "repo_map",
        "project_file_index",
        variant,
        repo,
        case,
        baseline,
        tokens,
        coverage,
        false,
        None,
        if uses_validation_labels {
            "oracle_upper_bound"
        } else if coverage <= 0.0 {
            "discard"
        } else {
            "shadow_only"
        },
        latency_ms,
        notes,
        output,
    )
}

fn search_records(repo: &RepoSpec, case: &SuiteCase) -> Vec<CandidateRecord> {
    let mut records = Vec::new();
    for pattern in &case.patterns {
        let baseline_start = Instant::now();
        let baseline = rg(repo, &["-n", "--no-heading", "--color", "never", pattern]);
        let baseline_ms = baseline_start.elapsed().as_millis();
        let Ok(baseline) = baseline else {
            records.push(skipped_record(
                "search",
                "rg",
                "raw_baseline_error",
                &repo.label,
                &case.name,
                "rg baseline failed",
            ));
            continue;
        };
        let baseline_tokens = approx_tokens(&baseline);
        let baseline_files = rg_files_from_text(&baseline);

        let grouped_start = Instant::now();
        let grouped = render_grouped_search(pattern, &baseline, 80, 8);
        let grouped_files = path_set_from_output(&grouped);
        let grouped_fallback = grouped.contains("omitted");
        records.push(record(
            "search",
            "search_text",
            "grouped_cap_plus_one",
            repo,
            case,
            baseline_tokens,
            approx_tokens(&grouped),
            file_coverage(&baseline_files, &grouped_files),
            grouped_fallback,
            grouped_fallback.then(|| "max_files_or_matches".to_string()),
            if grouped_fallback {
                "needs_artifact"
            } else if baseline_files.is_subset(&grouped_files)
                && saves_enough(baseline_tokens, approx_tokens(&grouped))
            {
                "promote_candidate"
            } else {
                "shadow_only"
            },
            grouped_start.elapsed().as_millis() + baseline_ms,
            vec![format!("pattern={pattern}")],
            grouped,
        ));

        for (operation, output) in [
            (
                "rg_count_digest",
                rg(repo, &["--count", pattern]).unwrap_or_default(),
            ),
            (
                "rg_file_set_digest",
                rg(repo, &["-l", pattern]).unwrap_or_default(),
            ),
            (
                "select_string_digest",
                render_select_string_digest(pattern, &baseline),
            ),
            ("rg_json_digest", render_rg_json_digest(pattern, &baseline)),
        ] {
            let tokens = approx_tokens(&output);
            let coverage = file_coverage(&baseline_files, &path_set_from_output(&output));
            records.push(record(
                "search",
                operation,
                "baseline_digest",
                repo,
                case,
                baseline_tokens,
                tokens,
                coverage,
                operation != "rg_file_set_digest",
                Some("digest_is_lossy".to_string()),
                if operation == "rg_file_set_digest"
                    && coverage >= 100.0
                    && saves_enough(baseline_tokens, tokens)
                {
                    "promote_candidate"
                } else {
                    "shadow_only"
                },
                baseline_ms,
                vec![format!("pattern={pattern}")],
                output,
            ));
        }
    }
    records
}

fn file_listing_records(repo: &RepoSpec, case: &SuiteCase) -> Vec<CandidateRecord> {
    let start = Instant::now();
    let baseline = rg(repo, &["--files"]).unwrap_or_default();
    let baseline_paths = path_list_from_lines(&baseline);
    let output =
        render_path_list_compact("rg_files_compact", &baseline_paths, BASELINE_SUMMARY_LIMIT);
    let candidate_paths = path_set_from_output(&output);
    let fallback = output.contains("fallback_required: true");
    let baseline_tokens = approx_tokens(&baseline);
    let tokens = approx_tokens(&output);
    vec![record(
        "search",
        "rg_files_compact",
        "baseline_digest",
        repo,
        case,
        baseline_tokens,
        tokens,
        file_coverage(&baseline_paths, &candidate_paths),
        fallback,
        fallback.then(|| "max_paths".to_string()),
        if fallback {
            "shadow_only"
        } else if saves_enough(baseline_tokens, tokens) {
            "promote_candidate"
        } else {
            "shadow_only"
        },
        start.elapsed().as_millis(),
        vec!["rg --files compact baseline_digest shape".to_string()],
        output,
    )]
}

fn directory_listing_records(
    repo: &RepoSpec,
    case: &SuiteCase,
    files: &[FileInfo],
) -> Vec<CandidateRecord> {
    let start = Instant::now();
    let baseline_paths = files
        .iter()
        .map(|file| file.path.clone())
        .collect::<BTreeSet<_>>();
    let baseline = baseline_paths
        .iter()
        .cloned()
        .collect::<Vec<_>>()
        .join("\n");
    let output = render_path_list_compact(
        "directory_listing_compact",
        &baseline_paths,
        BASELINE_SUMMARY_LIMIT,
    );
    let candidate_paths = path_set_from_output(&output);
    let fallback = output.contains("fallback_required: true");
    let baseline_tokens = approx_tokens(&baseline);
    let tokens = approx_tokens(&output);
    vec![record(
        "listing",
        "directory_listing_compact",
        "grouped_path_digest",
        repo,
        case,
        baseline_tokens,
        tokens,
        file_coverage(&baseline_paths, &candidate_paths),
        fallback,
        fallback.then(|| "max_paths".to_string()),
        "shadow_only",
        start.elapsed().as_millis(),
        vec!["recursive file inventory surrogate for directory listing output".to_string()],
        output,
    )]
}

fn read_records(repo: &RepoSpec, case: &SuiteCase) -> Vec<CandidateRecord> {
    let mut records = Vec::new();
    for path in &case.required_paths {
        let full = repo.path.join(path);
        if !full.exists() {
            continue;
        }
        let start = Instant::now();
        let text = read_text_lossy(&full).unwrap_or_default();
        let baseline_tokens = approx_tokens(&text);
        let language = language_for_path(path);
        for (operation, variant, output, fallback) in [
            (
                "file_outline",
                "anchors_imports_defs",
                render_outline(path, language, &text, 220),
                true,
            ),
            (
                "read_file_slice",
                "first_last_80",
                render_file_slice(path, &text, 40, 40),
                text.lines().count() > 80,
            ),
            (
                "file_excerpt_digest",
                "prompt_matches",
                render_prompt_excerpt(path, &case.prompt, &text, 40),
                true,
            ),
        ] {
            let tokens = approx_tokens(&output);
            records.push(record(
                "read",
                operation,
                variant,
                repo,
                case,
                baseline_tokens,
                tokens,
                100.0,
                fallback,
                fallback.then(|| "read_reducer_is_lossy".to_string()),
                if !fallback && saves_enough(baseline_tokens, tokens) {
                    "promote_candidate"
                } else {
                    "shadow_only"
                },
                start.elapsed().as_millis(),
                vec![format!("path={path}")],
                output,
            ));
        }
    }
    records
}

fn git_records(repo: &RepoSpec, case: &SuiteCase) -> Vec<CandidateRecord> {
    let mut records = Vec::new();
    for (operation, args) in [
        ("git_diffstat_compact", vec!["diff", "--stat"]),
        ("git_changed_files", vec!["diff", "--name-only"]),
        ("git_name_status_compact", vec!["diff", "--name-status"]),
        ("git_numstat_compact", vec!["diff", "--numstat"]),
    ] {
        let start = Instant::now();
        let baseline = git(repo, &args).unwrap_or_default();
        let output = render_git_digest(operation, &baseline);
        let baseline_tokens = approx_tokens(&baseline);
        let tokens = approx_tokens(&output);
        let verdict = if baseline.trim().is_empty() {
            "needs_more_data"
        } else if saves_enough(baseline_tokens, tokens) {
            "promote_candidate"
        } else {
            "shadow_only"
        };
        records.push(record(
            "git",
            operation,
            "parsed_baseline",
            repo,
            case,
            baseline_tokens,
            tokens,
            100.0,
            false,
            None,
            verdict,
            start.elapsed().as_millis(),
            vec![format!("git {}", args.join(" "))],
            output,
        ));
    }
    let start = Instant::now();
    let baseline = git(repo, &["log", "--stat", "--max-count=5"]).unwrap_or_default();
    let output = render_git_history_digest(&baseline);
    let baseline_tokens = approx_tokens(&baseline);
    let tokens = approx_tokens(&output);
    records.push(record(
        "git",
        "git_history_digest",
        "baseline_digest",
        repo,
        case,
        baseline_tokens,
        tokens,
        100.0,
        !baseline.trim().is_empty(),
        (!baseline.trim().is_empty()).then(|| "lossy_git_history".to_string()),
        if baseline.trim().is_empty() {
            "needs_more_data"
        } else {
            "shadow_only"
        },
        start.elapsed().as_millis(),
        vec!["git log --stat --max-count=5".to_string()],
        output,
    ));
    records
}

fn diff_records(repo: &RepoSpec, case: &SuiteCase) -> Vec<CandidateRecord> {
    let start = Instant::now();
    let baseline = git(repo, &["diff"]).unwrap_or_default();
    let output = render_diff_hunks(&baseline, 40);
    let baseline_tokens = approx_tokens(&baseline);
    let tokens = approx_tokens(&output);
    let mut records = vec![record(
        "diff",
        "diff_hunk_summary",
        "hunk_headers_counts",
        repo,
        case,
        baseline_tokens,
        tokens,
        100.0,
        true,
        Some("summary_is_lossy".to_string()),
        if baseline.trim().is_empty() {
            "needs_more_data"
        } else {
            "needs_artifact"
        },
        start.elapsed().as_millis(),
        Vec::new(),
        output,
    )];
    let start = Instant::now();
    let output = render_git_filtered_diff_digest(&baseline);
    let tokens = approx_tokens(&output);
    records.push(record(
        "diff",
        "git_filtered_diff_digest",
        "baseline_digest",
        repo,
        case,
        baseline_tokens,
        tokens,
        100.0,
        !baseline.trim().is_empty(),
        (!baseline.trim().is_empty()).then(|| "lossy_diff_filter".to_string()),
        if baseline.trim().is_empty() {
            "needs_more_data"
        } else {
            "shadow_only"
        },
        start.elapsed().as_millis(),
        Vec::new(),
        output,
    ));
    records
}

fn run_check_records(repo: &RepoSpec, case: &SuiteCase) -> Vec<CandidateRecord> {
    let start = Instant::now();
    let Some(log_path) = latest_log_file(&repo.path.join("logs")) else {
        return vec![skipped_record(
            "run_check",
            "run_check_digest",
            "missing_log_fixture",
            &repo.label,
            &case.name,
            "repo logs directory has no log fixture",
        )];
    };
    let baseline = read_text_lossy(&log_path).unwrap_or_default();
    let output = render_run_check_digest(&log_path, &baseline);
    let baseline_tokens = approx_tokens(&baseline);
    let tokens = approx_tokens(&output);
    vec![record(
        "run_check",
        "run_check_digest",
        "first_errors_artifact",
        repo,
        case,
        baseline_tokens,
        tokens,
        100.0,
        true,
        Some("full_log_artifact_required".to_string()),
        if saves_enough(baseline_tokens, tokens) {
            "needs_artifact"
        } else {
            "shadow_only"
        },
        start.elapsed().as_millis(),
        vec![format!("artifact={}", log_path.display())],
        output,
    )]
}

fn instruction_scope_records(repo: &RepoSpec, case: &SuiteCase) -> Vec<CandidateRecord> {
    let start = Instant::now();
    let candidates = [
        repo.path.join("AGENTS.md"),
        repo.path
            .join(".codex/skills/codex-session-discovery/SKILL.md"),
        repo.path.join(".codex/skills/repo-triage/SKILL.md"),
        repo.path.join(".codex/skills/codex-rust-build/SKILL.md"),
    ];
    let mut baseline = String::new();
    let mut selected = Vec::new();
    for path in candidates.iter().filter(|path| path.exists()) {
        let content = read_text_lossy(path).unwrap_or_default();
        baseline.push_str(&content);
        let rel = normalize_slashes(
            path.strip_prefix(&repo.path)
                .unwrap_or(path)
                .display()
                .to_string(),
        );
        if relevant_to_prompt(&rel, &content, &case.prompt) {
            selected.push(format!("- {rel}: {}", first_heading_or_line(&content)));
        }
    }
    let output = format!(
        "instruction_scope_lab\nselected_shards: {}\n{}",
        selected.len(),
        selected.join("\n")
    );
    let baseline_tokens = approx_tokens(&baseline);
    let tokens = approx_tokens(&output);
    vec![record(
        "instruction_scope",
        "scoped_instruction_shards",
        "prompt_terms",
        repo,
        case,
        baseline_tokens,
        tokens,
        if selected.is_empty() { 0.0 } else { 100.0 },
        selected.is_empty(),
        selected.is_empty().then(|| "no_matching_shard".to_string()),
        if !selected.is_empty() && saves_enough(baseline_tokens, tokens) {
            "promote_candidate"
        } else {
            "shadow_only"
        },
        start.elapsed().as_millis(),
        Vec::new(),
        output,
    )]
}

fn distillate_records(repo: &RepoSpec, case: &SuiteCase) -> Vec<CandidateRecord> {
    let docs_dir = repo.path.join("docs/token-saving-tools");
    if !docs_dir.exists() {
        return Vec::new();
    }
    let start = Instant::now();
    let mut baseline = String::new();
    let mut headings = Vec::new();
    for entry in WalkDir::new(&docs_dir).max_depth(1).into_iter().flatten() {
        if !entry.file_type().is_file()
            || entry.path().extension().and_then(|ext| ext.to_str()) != Some("md")
        {
            continue;
        }
        let content = read_text_lossy(entry.path()).unwrap_or_default();
        baseline.push_str(&content);
        let rel = normalize_slashes(
            entry
                .path()
                .strip_prefix(&repo.path)
                .unwrap_or(entry.path())
                .display()
                .to_string(),
        );
        for line in content.lines().filter(|line| line.starts_with('#')).take(3) {
            if relevant_to_prompt(&rel, line, &case.prompt)
                || relevant_to_prompt(line, &content, &case.prompt)
            {
                headings.push(format!(
                    "- {rel}: {}",
                    truncate(line.trim_start_matches('#').trim(), 120)
                ));
            }
        }
    }
    let output = format!(
        "distillate_lab\nsource: docs/token-saving-tools\nfacts: {}\n{}",
        headings.len(),
        headings.join("\n")
    );
    let tokens = approx_tokens(&output);
    let baseline_tokens = approx_tokens(&baseline);
    vec![record(
        "distillate",
        "conversation_research_distillate",
        "doc_heading_digest",
        repo,
        case,
        baseline_tokens,
        tokens,
        if headings.is_empty() { 0.0 } else { 100.0 },
        true,
        Some("distillate_requires_source_artifacts".to_string()),
        if saves_enough(baseline_tokens, tokens) {
            "needs_artifact"
        } else {
            "shadow_only"
        },
        start.elapsed().as_millis(),
        Vec::new(),
        output,
    )]
}

fn session_records() -> Vec<CandidateRecord> {
    let start = Instant::now();
    let codex_home = PathBuf::from(DEFAULT_CODEX_HOME);
    let sessions_dir = codex_home.join("sessions");
    if !sessions_dir.exists() {
        return vec![skipped_record(
            "session",
            "session_find",
            "missing_sessions_dir",
            "codex_home",
            "session_discovery",
            "sessions root missing",
        )];
    }
    let files = recent_files(&sessions_dir, "jsonl", 80);
    let baseline = files
        .iter()
        .map(|path| path.display().to_string())
        .collect::<Vec<_>>()
        .join("\n");
    let candidate_files = files.iter().take(8).cloned().collect::<Vec<_>>();
    let output = render_session_digest(&candidate_files);
    let baseline_tokens = approx_tokens(&baseline);
    let candidate_tokens = approx_tokens(&output);
    vec![record_by_labels(
        "session",
        "session_find",
        "recent_timestamp_tail",
        "codex_home",
        "session_discovery",
        baseline_tokens,
        candidate_tokens,
        100.0,
        false,
        None,
        if files.is_empty() {
            "needs_more_data"
        } else if saves_enough(baseline_tokens, candidate_tokens) {
            "promote_candidate"
        } else {
            "shadow_only"
        },
        start.elapsed().as_millis(),
        vec!["known_root_recent_files_no_broad_jsonl_read".to_string()],
        output,
    )]
}

fn process_records() -> Vec<CandidateRecord> {
    let mut records = Vec::new();
    let live_start = Instant::now();
    let live_output = run_command(
        Path::new("."),
        "powershell",
        &[
            "-NoProfile".to_string(),
            "-Command".to_string(),
            "Get-Process | Sort-Object ProcessName | Select-Object ProcessName,Id,CPU,WorkingSet | Format-Table -AutoSize".to_string(),
        ],
    )
    .map(|output| output.stdout)
    .unwrap_or_default();
    if !live_output.trim().is_empty() {
        let expected = expected_process_terms_from_rows(&live_output, &INTERESTING_PROCESS_NEEDLES);
        records.extend(process_variant_records(
            "local",
            "process_scan",
            &live_output,
            expected,
            live_start.elapsed().as_millis(),
            true,
        ));
    }
    for fixture in process_fixtures() {
        records.extend(process_variant_records(
            "fixture",
            fixture.name,
            fixture.baseline,
            fixture.expected_terms,
            0,
            fixture.filtered,
        ));
    }
    records
}

const INTERESTING_PROCESS_NEEDLES: &[&str] =
    &["codex", "cargo", "rustc", "link", "powershell", "pwsh"];

struct ProcessFixture {
    name: &'static str,
    baseline: &'static str,
    expected_terms: Vec<String>,
    filtered: bool,
}

fn process_fixtures() -> Vec<ProcessFixture> {
    vec![
        ProcessFixture {
            name: "get_process_full",
            baseline: "ProcessName Id CPU WorkingSet\n----------- -- --- ----------\ncodex 1001 11.50 210000000\ncargo 1002 8.25 180000000\nrustc 1003 30.00 450000000\nchrome 1004 120.00 900000000\npowershell 1005 3.00 120000000\n",
            expected_terms: terms([
                "codex",
                "1001",
                "cargo",
                "1002",
                "rustc",
                "1003",
                "powershell",
                "1005",
            ]),
            filtered: false,
        },
        ProcessFixture {
            name: "get_process_targeted",
            baseline: "ProcessName Id CPU WorkingSet\n----------- -- --- ----------\ncodex 2201 7.75 205000000\ncodex-agent 2202 1.25 60000000\n",
            expected_terms: terms(["codex", "2201", "codex-agent", "2202"]),
            filtered: false,
        },
        ProcessFixture {
            name: "get_process_targeted_generic",
            baseline: "ProcessName Id CPU WorkingSet\n----------- -- --- ----------\nchrome 2301 120.00 900000000\nnode 2302 40.00 320000000\n",
            expected_terms: terms(["chrome", "2301", "node", "2302"]),
            filtered: false,
        },
        ProcessFixture {
            name: "tasklist_full",
            baseline: "Image Name                     PID Session Name        Session#    Mem Usage\n========================= ======== ================ =========== ============\ncodex.exe                     3101 Console                    1    210,000 K\ncargo.exe                     3102 Console                    1    180,000 K\nrustc.exe                     3103 Console                    1    450,000 K\nnotepad.exe                   3104 Console                    1     20,000 K\npwsh.exe                      3105 Console                    1    120,000 K\n",
            expected_terms: terms([
                "codex.exe",
                "3101",
                "cargo.exe",
                "3102",
                "rustc.exe",
                "3103",
                "pwsh.exe",
                "3105",
            ]),
            filtered: false,
        },
        ProcessFixture {
            name: "ps_unix_full",
            baseline: "USER       PID %CPU %MEM COMMAND\noleh      4101  0.1  1.0 codex\noleh      4102 15.0  2.0 cargo test\noleh      4103 80.0  6.0 rustc --crate-name core\nroot      4104  0.0  0.1 sshd\n",
            expected_terms: terms(["codex", "4101", "cargo", "4102", "rustc", "4103"]),
            filtered: false,
        },
        ProcessFixture {
            name: "cim_win32_process",
            baseline: "Name        ProcessId CommandLine\n----        --------- -----------\ncodex.exe   5101      C:\\Users\\Oleh\\AppData\\Local\\codex.exe\nrustc.exe   5102      rustc --crate-name replacement_shadow\nlink.exe    5103      link.exe /OUT:codex.exe\n",
            expected_terms: terms(["codex.exe", "5101", "rustc.exe", "5102", "link.exe", "5103"]),
            filtered: false,
        },
        ProcessFixture {
            name: "filtered_process_pipeline",
            baseline: "codex 6201 11.50 210000000\ncargo 6202 8.25 180000000\nrustc 6203 30.00 450000000\n",
            expected_terms: terms(["codex", "6201", "cargo", "6202", "rustc", "6203"]),
            filtered: true,
        },
    ]
}

fn terms<const N: usize>(items: [&str; N]) -> Vec<String> {
    items.into_iter().map(ToString::to_string).collect()
}

fn process_variant_records(
    repo: &str,
    case_name: &str,
    baseline: &str,
    expected_terms: Vec<String>,
    latency_ms: u128,
    filtered: bool,
) -> Vec<CandidateRecord> {
    let variants = [
        (
            "codex_cargo_rustc_filter",
            render_process_digest(baseline),
            "focused_interesting_process_rows",
        ),
        (
            "codex_digest_like",
            render_process_table_digest_like_codex(baseline),
            "rows_and_process_name_counts",
        ),
        (
            "top_resource_plus_named",
            render_process_top_resource_plus_named(baseline),
            "headers_top_rows_and_named_rows",
        ),
        (
            "pipeline_preserving_digest",
            render_process_pipeline_preserving(baseline, filtered),
            "preserve_filtered_rows_or_capped_table",
        ),
    ];
    let baseline_tokens = approx_tokens(baseline);
    variants
        .into_iter()
        .map(|(variant, output, signal)| {
            let coverage = process_term_coverage(&expected_terms, &output);
            let candidate_tokens = approx_tokens(&output);
            let saves_enough = saves_enough(baseline_tokens, candidate_tokens);
            let fallback_reason = if output.contains("fallback_reason: max_processes") {
                "max_processes"
            } else {
                "lossy_process_table"
            };
            record_by_labels(
                "process",
                "process_table_compact",
                variant,
                repo,
                case_name,
                baseline_tokens,
                candidate_tokens,
                coverage,
                true,
                Some(fallback_reason.to_string()),
                if coverage >= 90.0 && saves_enough {
                    "shadow_only"
                } else {
                    "discard"
                },
                latency_ms,
                vec![
                    signal.to_string(),
                    format!("expected_terms={}", expected_terms.len()),
                    format!("filtered_pipeline={filtered}"),
                    format!("saves_enough={saves_enough}"),
                ],
                output,
            )
        })
        .collect()
}

fn codex_shadow_matrix_records(records: &[CandidateRecord]) -> Vec<CandidateRecord> {
    let represented = records
        .iter()
        .map(|record| record.operation.as_str())
        .collect::<BTreeSet<_>>();
    CODEX_SHADOW_OPERATIONS
        .iter()
        .map(|&operation| {
            let present = represented.contains(operation);
            record_by_labels(
                "codex_shadow_matrix",
                operation,
                if present { "represented" } else { "missing" },
                "codex",
                "all_cases",
                0,
                0,
                if present { 100.0 } else { 0.0 },
                !present,
                (!present).then(|| "missing_lab_variant".to_string()),
                if present { "shadow_only" } else { "skipped" },
                0,
                vec!["static Codex ReplacementCandidate coverage matrix".to_string()],
                String::new(),
            )
        })
        .collect()
}

fn artifact_chain_records(repos: &[RepoSpec]) -> Vec<CandidateRecord> {
    repos
        .iter()
        .flat_map(|repo| {
            latest_log_file(&repo.path.join("logs")).map_or_else(Vec::new, |log_path| {
                let baseline = read_text_lossy(&log_path).unwrap_or_default();
                let digest = render_run_check_digest(&log_path, &baseline);
                vec![record_by_labels(
                    "artifact_chain",
                    "artifact_handle_digest",
                    "gsd2_style_log_handle",
                    &repo.label,
                    "artifact_chain",
                    approx_tokens(&baseline),
                    approx_tokens(&digest),
                    100.0,
                    true,
                    Some("artifact_read_search_required".to_string()),
                    if saves_enough(approx_tokens(&baseline), approx_tokens(&digest)) {
                        "needs_artifact"
                    } else {
                        "shadow_only"
                    },
                    0,
                    vec![format!("artifact={}", log_path.display())],
                    digest,
                )]
            })
        })
        .collect()
}

fn raw_required_context(repo: &RepoSpec, case: &SuiteCase) -> String {
    let mut text = String::new();
    for path in &case.required_paths {
        let full = repo.path.join(path);
        if full.exists() {
            text.push_str(&read_text_lossy(&full).unwrap_or_default());
            text.push('\n');
        }
    }
    text
}

fn render_rank_packet(repo: &RepoSpec, case: &SuiteCase, files: &[FileInfo]) -> String {
    let mut lines = vec![
        format!("first_moves_lab repo={} case={}", repo.label, case.name),
        format!("prompt: {}", truncate(&case.prompt, 160)),
    ];
    for file in files {
        lines.push(format!(
            "- {} lang={} changed={} hits={} anchors={} tokens={}",
            file.path,
            file.language,
            file.changed,
            file.prompt_hits,
            file.anchors.len(),
            file.tokens
        ));
        for anchor in file.anchors.iter().take(1) {
            lines.push(format!("  {anchor}"));
        }
    }
    lines.join("\n")
}

fn render_repo_map(files: &[FileInfo]) -> String {
    let mut lines = vec![format!("project_file_index_lab files={}", files.len())];
    for file in files {
        lines.push(format!(
            "- {} lang={} hits={} anchors={} tokens={}",
            file.path,
            file.language,
            file.prompt_hits,
            file.anchors.len(),
            file.tokens
        ));
        for anchor in file.anchors.iter().take(2) {
            lines.push(format!("  {anchor}"));
        }
    }
    lines.join("\n")
}

fn render_grouped_search(
    pattern: &str,
    raw: &str,
    max_files: usize,
    max_matches_per_file: usize,
) -> String {
    let mut by_file = BTreeMap::<String, Vec<(String, String)>>::new();
    for line in raw.lines() {
        if let Some((path, rest)) = split_rg_line(line) {
            by_file.entry(path).or_default().push(rest);
        }
    }
    let mut lines = vec![
        "search_text_lab".to_string(),
        format!("pattern: {pattern}"),
        format!("files: {}", by_file.len()),
        format!("max_matches_per_file: {max_matches_per_file}"),
    ];
    let mut omitted_files = 0usize;
    for (index, (path, matches)) in by_file.into_iter().enumerate() {
        if index >= max_files {
            omitted_files += 1;
            continue;
        }
        lines.push(format!("file: {path}"));
        for (line_index, (line_number, text)) in matches.into_iter().enumerate() {
            if line_index >= max_matches_per_file {
                lines.push("  matches_omitted_lower_bound: 1".to_string());
                break;
            }
            lines.push(format!("  L{} {}", line_number, truncate(&text, 180)));
        }
    }
    if omitted_files > 0 {
        lines.push(format!("files_omitted_lower_bound: {omitted_files}"));
    }
    lines.join("\n")
}

fn render_select_string_digest(pattern: &str, raw: &str) -> String {
    let files = rg_files_from_text(raw);
    let mut lines = vec![
        "select_string_digest".to_string(),
        format!("pattern: {pattern}"),
        format!("files: {}", files.len()),
        format!("matches_total: {}", raw.lines().count()),
    ];
    for file in files.iter().take(40) {
        lines.push(format!("- {file}"));
    }
    if files.len() > 40 {
        lines.push(format!("files_omitted_lower_bound: {}", files.len() - 40));
    }
    lines.join("\n")
}

fn render_rg_json_digest(pattern: &str, raw: &str) -> String {
    let mut counts = BTreeMap::<String, usize>::new();
    for line in raw.lines() {
        if let Some((path, _)) = split_rg_line(line) {
            *counts.entry(path).or_default() += 1;
        }
    }
    let mut lines = vec![
        "rg_json_digest".to_string(),
        format!("pattern: {pattern}"),
        format!("files: {}", counts.len()),
    ];
    for (path, count) in counts.into_iter().take(60) {
        lines.push(format!("{path}: {count}"));
    }
    lines.join("\n")
}

fn render_path_list_compact(operation: &str, paths: &BTreeSet<String>, limit: usize) -> String {
    render_compact_path_list(operation, paths, limit)
}

fn render_git_history_digest(baseline: &str) -> String {
    let raw_lines = baseline.lines().collect::<Vec<_>>();
    let mut lines = vec![
        "git_history_digest".to_string(),
        format!(
            "commits: {}",
            raw_lines
                .iter()
                .filter(|line| line.starts_with("commit "))
                .count()
        ),
        format!("lines_total: {}", raw_lines.len()),
    ];
    for line in raw_lines
        .iter()
        .filter(|line| git_history_line_is_signal(line))
        .take(80)
    {
        lines.push(truncate(line, 180));
    }
    if !baseline.trim().is_empty() {
        lines.push("fallback_required: true".to_string());
        lines.push("fallback_reason: lossy_git_history".to_string());
    }
    lines.join("\n")
}

fn render_git_filtered_diff_digest(baseline: &str) -> String {
    let raw_lines = baseline.lines().collect::<Vec<_>>();
    let mut lines = vec![
        "git_filtered_diff_digest".to_string(),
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
    for line in raw_lines
        .iter()
        .filter(|line| line.starts_with("diff --git ") || line.starts_with("@@"))
        .take(80)
    {
        lines.push(truncate(line, 180));
    }
    if !baseline.trim().is_empty() {
        lines.push("fallback_required: true".to_string());
        lines.push("fallback_reason: lossy_diff_filter".to_string());
    }
    lines.join("\n")
}

fn git_history_line_is_signal(line: &str) -> bool {
    let trimmed = line.trim_start();
    line.starts_with("commit ")
        || trimmed.starts_with("Author:")
        || trimmed.starts_with("Date:")
        || trimmed.contains(" file changed")
        || trimmed.contains(" files changed")
        || trimmed.contains(" | ")
}

fn render_outline(path: &str, language: &str, text: &str, max_items: usize) -> String {
    let anchors = anchors_for_content(text, language, max_items + 1);
    let mut lines = vec![
        "file_outline_lab".to_string(),
        format!("path: {path}"),
        format!("language: {language}"),
        format!("fallback_required: true"),
        "fallback_reason: outline_is_lossy".to_string(),
    ];
    for anchor in anchors.iter().take(max_items) {
        lines.push(anchor.clone());
    }
    if anchors.len() > max_items {
        lines.push(format!(
            "items_omitted_lower_bound: {}",
            anchors.len() - max_items
        ));
    }
    lines.join("\n")
}

fn render_file_slice(path: &str, text: &str, first: usize, last: usize) -> String {
    let lines = text.lines().collect::<Vec<_>>();
    let mut output = vec!["read_file_slice_lab".to_string(), format!("path: {path}")];
    for (index, line) in lines.iter().take(first).enumerate() {
        output.push(format!("L{} {}", index + 1, truncate(line, 180)));
    }
    if lines.len() > first + last {
        output.push(format!("lines_omitted: {}", lines.len() - first - last));
    }
    let start = lines.len().saturating_sub(last);
    for (index, line) in lines.iter().enumerate().skip(start.max(first)) {
        output.push(format!("L{} {}", index + 1, truncate(line, 180)));
    }
    output.join("\n")
}

fn render_prompt_excerpt(path: &str, prompt: &str, text: &str, max_lines: usize) -> String {
    let terms = prompt_terms(prompt);
    let mut output = vec![
        "file_excerpt_digest".to_string(),
        format!("path: {path}"),
        "fallback_required: true".to_string(),
    ];
    for (index, line) in text.lines().enumerate() {
        let lower = line.to_ascii_lowercase();
        if terms.iter().any(|term| lower.contains(term.as_str())) {
            output.push(format!("L{} {}", index + 1, truncate(line, 180)));
        }
        if output.len() >= max_lines + 3 {
            output.push("excerpt_omitted_lower_bound: 1".to_string());
            break;
        }
    }
    output.join("\n")
}

fn render_git_digest(operation: &str, baseline: &str) -> String {
    let lines = baseline.lines().collect::<Vec<_>>();
    let mut output = vec![
        format!("{operation}"),
        format!("lines: {}", lines.len()),
        format!(
            "non_empty: {}",
            lines.iter().filter(|line| !line.trim().is_empty()).count()
        ),
    ];
    for line in lines.iter().take(80) {
        output.push(truncate(line, 180));
    }
    if lines.len() > 80 {
        output.push(format!("lines_omitted_lower_bound: {}", lines.len() - 80));
    }
    output.join("\n")
}

fn render_diff_hunks(diff: &str, max_hunks: usize) -> String {
    let mut files = 0usize;
    let mut hunks = 0usize;
    let mut additions = 0usize;
    let mut deletions = 0usize;
    let mut output = vec!["diff_hunk_summary".to_string()];
    for line in diff.lines() {
        if line.starts_with("diff --git ") {
            files += 1;
            if output.len() < max_hunks {
                output.push(truncate(line, 200));
            }
        } else if line.starts_with("@@") {
            hunks += 1;
            if output.len() < max_hunks {
                output.push(truncate(line, 200));
            }
        } else if line.starts_with('+') && !line.starts_with("+++") {
            additions += 1;
        } else if line.starts_with('-') && !line.starts_with("---") {
            deletions += 1;
        }
    }
    output.insert(1, format!("files: {files}"));
    output.insert(2, format!("hunks: {hunks}"));
    output.insert(3, format!("additions: {additions}"));
    output.insert(4, format!("deletions: {deletions}"));
    output.push("fallback_required: true".to_string());
    output.join("\n")
}

fn render_run_check_digest(path: &Path, log: &str) -> String {
    let mut lines = vec![
        "run_check_digest".to_string(),
        format!("artifact: {}", path.display()),
        format!("raw_tokens: {}", approx_tokens(log)),
    ];
    for line in log.lines().filter(|line| is_diagnostic_line(line)).take(30) {
        lines.push(truncate(line, 220));
    }
    if lines.len() == 3 {
        for line in log
            .lines()
            .rev()
            .take(12)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
        {
            lines.push(truncate(line, 220));
        }
    }
    lines.push("fallback_required: true".to_string());
    lines.join("\n")
}

fn render_session_digest(files: &[PathBuf]) -> String {
    let mut lines = vec![
        "session_find_lab".to_string(),
        format!("recent_sessions: {}", files.len()),
    ];
    for path in files.iter().take(20) {
        lines.push(format!("- {}", path.display()));
    }
    lines.join("\n")
}

fn render_process_digest(raw: &str) -> String {
    let mut lines = vec!["process_table_compact".to_string()];
    for line in raw.lines() {
        let lower = line.to_ascii_lowercase();
        if INTERESTING_PROCESS_NEEDLES
            .iter()
            .any(|needle| lower.contains(needle))
        {
            lines.push(truncate(line.trim(), 180));
        }
    }
    if lines.len() == 1 {
        lines.push("no_matching_processes".to_string());
    }
    lines.push("fallback_required: true".to_string());
    lines.push("fallback_reason: lossy_process_table".to_string());
    lines.join("\n")
}

fn render_process_table_digest_like_codex(raw: &str) -> String {
    let rows = process_rows(raw);
    let omitted = rows.len().saturating_sub(BASELINE_SUMMARY_LIMIT);
    let mut lines = vec![
        "process_table_compact".to_string(),
        format!("rows_total: {}", rows.len()),
    ];
    let counts = process_name_counts(&rows);
    if !counts.is_empty() {
        lines.push(format!("process_names: {}", render_process_counts(&counts)));
    }
    lines.push(format!(
        "rows: {} shown, {omitted} omitted",
        rows.len().min(BASELINE_SUMMARY_LIMIT)
    ));
    lines.push("fallback_required: true".to_string());
    lines.push(format!(
        "fallback_reason: {}",
        if omitted > 0 {
            "max_processes"
        } else {
            "lossy_process_table"
        }
    ));
    lines.extend(rows.into_iter().take(BASELINE_SUMMARY_LIMIT));
    lines.join("\n")
}

fn render_process_top_resource_plus_named(raw: &str) -> String {
    let rows = process_rows(raw);
    let named = rows
        .iter()
        .filter(|row| {
            let lower = row.to_ascii_lowercase();
            INTERESTING_PROCESS_NEEDLES
                .iter()
                .any(|needle| lower.contains(needle))
        })
        .cloned()
        .collect::<Vec<_>>();
    let mut selected = Vec::<String>::new();
    for row in rows.iter().take(8) {
        push_unique(&mut selected, row.clone());
    }
    for row in named {
        push_unique(&mut selected, row);
    }
    let omitted = rows.len().saturating_sub(selected.len());
    let mut lines = vec![
        "process_table_compact".to_string(),
        format!("rows_total: {}", rows.len()),
        format!("rows: {} shown, {omitted} omitted", selected.len()),
        "fallback_required: true".to_string(),
        "fallback_reason: lossy_process_table".to_string(),
    ];
    lines.extend(selected.into_iter().map(|row| truncate(&row, 220)));
    lines.join("\n")
}

fn render_process_pipeline_preserving(raw: &str, filtered: bool) -> String {
    let rows = process_rows(raw);
    let limit = if filtered { 60 } else { 24 };
    let omitted = rows.len().saturating_sub(limit);
    let mut lines = vec![
        "process_table_compact".to_string(),
        format!("rows_total: {}", rows.len()),
        format!("rows: {} shown, {omitted} omitted", rows.len().min(limit)),
        "fallback_required: true".to_string(),
        format!(
            "fallback_reason: {}",
            if omitted > 0 {
                "max_processes"
            } else {
                "lossy_process_table"
            }
        ),
    ];
    lines.extend(rows.into_iter().take(limit).map(|row| truncate(&row, 220)));
    lines.join("\n")
}

fn process_rows(raw: &str) -> Vec<String> {
    raw.lines()
        .map(str::trim_end)
        .filter(|line| !line.trim().is_empty())
        .filter(|line| !line.trim_start().starts_with("---"))
        .filter(|line| !line.trim_start().starts_with("==="))
        .map(ToString::to_string)
        .collect()
}

fn process_name_counts(rows: &[String]) -> BTreeMap<String, usize> {
    let mut counts = BTreeMap::new();
    for row in rows {
        let trimmed = row.trim_start();
        if trimmed.starts_with("Name")
            || trimmed.starts_with("Image Name")
            || trimmed.starts_with("ProcessName")
            || trimmed.starts_with("USER")
            || trimmed.starts_with("Handles")
        {
            continue;
        }
        if let Some(name) = trimmed.split_whitespace().next()
            && !name.is_empty()
        {
            *counts.entry(name.to_string()).or_default() += 1;
        }
    }
    counts
}

fn render_process_counts(counts: &BTreeMap<String, usize>) -> String {
    counts
        .iter()
        .map(|(name, count)| format!("{name}={count}"))
        .collect::<Vec<_>>()
        .join(", ")
}

fn push_unique(items: &mut Vec<String>, value: String) {
    if !items.iter().any(|existing| existing == &value) {
        items.push(value);
    }
}

fn expected_process_terms_from_rows(raw: &str, needles: &[&str]) -> Vec<String> {
    let mut terms = BTreeSet::new();
    for row in process_rows(raw) {
        let lower = row.to_ascii_lowercase();
        if needles.iter().any(|needle| lower.contains(needle)) {
            for token in row.split_whitespace().take(3) {
                let cleaned =
                    token.trim_matches(|ch: char| !ch.is_ascii_alphanumeric() && ch != '.');
                if cleaned.len() >= 2 {
                    terms.insert(cleaned.to_string());
                }
            }
        }
    }
    terms.into_iter().collect()
}

fn process_term_coverage(expected_terms: &[String], output: &str) -> f64 {
    if expected_terms.is_empty() {
        return 100.0;
    }
    let lower_output = output.to_ascii_lowercase();
    let hits = expected_terms
        .iter()
        .filter(|term| lower_output.contains(&term.to_ascii_lowercase()))
        .count();
    hits as f64 * 100.0 / expected_terms.len() as f64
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

fn required_path_coverage(case: &SuiteCase, selected_paths: &BTreeSet<String>) -> f64 {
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

fn file_coverage(expected: &BTreeSet<String>, actual: &BTreeSet<String>) -> f64 {
    if expected.is_empty() {
        return 100.0;
    }
    let hits = expected.intersection(actual).count();
    hits as f64 * 100.0 / expected.len() as f64
}

fn saves_enough(baseline_tokens: usize, candidate_tokens: usize) -> bool {
    let saved = baseline_tokens as isize - candidate_tokens as isize;
    saved >= 32 && saved as f64 * 100.0 / baseline_tokens.max(1) as f64 >= 30.0
}

fn record(
    family: &str,
    operation: &str,
    variant: &str,
    repo: &RepoSpec,
    case: &SuiteCase,
    baseline_tokens: usize,
    candidate_tokens: usize,
    coverage_percent: f64,
    fallback_required: bool,
    fallback_reason: Option<String>,
    verdict: &str,
    latency_ms: u128,
    notes: Vec<String>,
    output: String,
) -> CandidateRecord {
    record_by_labels(
        family,
        operation,
        variant,
        &repo.label,
        &case.name,
        baseline_tokens,
        candidate_tokens,
        coverage_percent,
        fallback_required,
        fallback_reason,
        verdict,
        latency_ms,
        notes,
        output,
    )
}

fn record_by_labels(
    family: &str,
    operation: &str,
    variant: &str,
    repo: &str,
    case_name: &str,
    baseline_tokens: usize,
    candidate_tokens: usize,
    coverage_percent: f64,
    fallback_required: bool,
    fallback_reason: Option<String>,
    verdict: &str,
    latency_ms: u128,
    notes: Vec<String>,
    output: String,
) -> CandidateRecord {
    let intent = operation_intent(operation);
    CandidateRecord {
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
        verdict: verdict.to_string(),
        baseline_tokens,
        candidate_tokens,
        saved_tokens: baseline_tokens as isize - candidate_tokens as isize,
        saved_percent: (baseline_tokens as isize - candidate_tokens as isize) as f64 * 100.0
            / baseline_tokens.max(1) as f64,
        latency_ms,
        coverage_percent,
        fallback_required,
        fallback_reasons: fallback_reason.into_iter().collect(),
        notes,
        output_excerpt: truncate(&output, 1600),
    }
}

fn skipped_record(
    family: &str,
    operation: &str,
    variant: &str,
    repo: &str,
    case_name: &str,
    note: &str,
) -> CandidateRecord {
    record_by_labels(
        family,
        operation,
        variant,
        repo,
        case_name,
        0,
        0,
        0.0,
        true,
        Some(note.to_string()),
        "skipped",
        0,
        vec![note.to_string()],
        String::new(),
    )
}

fn summarize_decisions(records: &[CandidateRecord]) -> Vec<DecisionSummary> {
    #[derive(Default)]
    struct Acc {
        records: usize,
        saved_tokens: isize,
        saved_percent: f64,
        coverage: f64,
        promote: usize,
        shadow: usize,
        artifact: usize,
        discard: usize,
        skipped: usize,
        fallbacks: usize,
        oracle: usize,
    }
    let mut map = BTreeMap::<(String, String, String), Acc>::new();
    for record in records {
        let acc = map
            .entry((
                record.family.clone(),
                record.operation.clone(),
                record.variant.clone(),
            ))
            .or_default();
        acc.records += 1;
        acc.saved_tokens += record.saved_tokens;
        acc.saved_percent += record.saved_percent;
        acc.coverage += record.coverage_percent;
        acc.fallbacks += usize::from(record.fallback_required);
        match record.verdict.as_str() {
            "promote_candidate" => acc.promote += 1,
            "shadow_only" => acc.shadow += 1,
            "needs_artifact" => acc.artifact += 1,
            "discard" => acc.discard += 1,
            "skipped" => acc.skipped += 1,
            "oracle_upper_bound" => acc.oracle += 1,
            _ => {}
        }
    }
    map.into_iter()
        .map(|((family, operation, variant), acc)| {
            let verdict = if acc.oracle == acc.records {
                "oracle_upper_bound"
            } else if acc.discard > 0 && acc.promote == 0 && acc.shadow == 0 {
                "discard"
            } else if acc.records >= 2
                && acc.promote == acc.records
                && acc.fallbacks == 0
                && acc.saved_tokens > 0
                && acc.coverage / acc.records.max(1) as f64 >= 99.9
            {
                "promote_candidate"
            } else if acc.artifact > 0 {
                "needs_artifact"
            } else if acc.skipped == acc.records {
                "skipped"
            } else {
                "shadow_only"
            }
            .to_string();
            let reason = format!(
                "promote={} shadow={} artifact={} discard={} oracle={} fallback={}",
                acc.promote, acc.shadow, acc.artifact, acc.discard, acc.oracle, acc.fallbacks
            );
            DecisionSummary {
                family,
                operation,
                variant,
                verdict,
                records: acc.records,
                avg_saved_tokens: acc.saved_tokens as f64 / acc.records.max(1) as f64,
                avg_saved_percent: acc.saved_percent / acc.records.max(1) as f64,
                avg_coverage_percent: acc.coverage / acc.records.max(1) as f64,
                reason,
            }
        })
        .collect()
}

fn markdown_report(report: &SuiteReport) -> String {
    let mut lines = vec![
        "# Context Reducer Suite".to_string(),
        String::new(),
        format!("- schema: `{}`", report.schema),
        format!("- timestamp: `{}`", report.timestamp),
        format!("- cases: `{}`", report.cases_path),
        format!("- max_candidates: {}", report.max_candidates),
        format!("- max_packet_tokens: {}", report.max_packet_tokens),
        format!("- records: {}", report.records.len()),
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
        "| family | operation | variant | repo | case | verdict | saved tokens | saved % | coverage % | fallback |".to_string(),
        "| --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | --- |".to_string(),
    ]);
    for record in &report.records {
        lines.push(format!(
            "| `{}` | `{}` | `{}` | `{}` | `{}` | `{}` | {} | {:.1} | {:.1} | {} |",
            record.family,
            record.operation,
            record.variant,
            record.repo,
            record.case_name,
            record.verdict,
            record.saved_tokens,
            record.saved_percent,
            record.coverage_percent,
            record.fallback_required
        ));
    }
    lines.join("\n")
}

fn unique_operations(records: &[CandidateRecord]) -> Vec<String> {
    records
        .iter()
        .map(|record| record.operation.clone())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}

fn rg(repo: &RepoSpec, args: &[&str]) -> anyhow::Result<String> {
    let args = args.iter().map(ToString::to_string).collect::<Vec<_>>();
    let output = run_command(&repo.path, "rg", &args)?;
    if matches!(output.code, Some(0) | Some(1)) || !output.stdout.trim().is_empty() {
        Ok(output.stdout)
    } else {
        anyhow::bail!("rg failed: {}", output.stderr.trim())
    }
}

fn git(repo: &RepoSpec, args: &[&str]) -> anyhow::Result<String> {
    let args = args.iter().map(ToString::to_string).collect::<Vec<_>>();
    let output = run_command(&repo.path, "git", &args)?;
    if output.code == Some(0) {
        Ok(output.stdout)
    } else {
        anyhow::bail!("git failed: {}", output.stderr.trim())
    }
}

fn split_rg_line(line: &str) -> Option<(String, (String, String))> {
    let (path, rest) = line.split_once(':')?;
    let (line_number, text) = rest.split_once(':')?;
    Some((
        normalize_slashes(path),
        (line_number.to_string(), text.to_string()),
    ))
}

fn rg_files_from_text(text: &str) -> BTreeSet<String> {
    text.lines()
        .filter_map(|line| split_rg_line(line).map(|(path, _)| path))
        .collect()
}

fn path_list_from_lines(text: &str) -> BTreeSet<String> {
    path_list_from_plain_lines(text)
}

fn path_set_from_output(text: &str) -> BTreeSet<String> {
    path_set_from_reducer_output(text)
}

fn latest_log_file(dir: &Path) -> Option<PathBuf> {
    recent_files(dir, "log", 1).into_iter().next()
}

fn recent_files(dir: &Path, extension: &str, limit: usize) -> Vec<PathBuf> {
    let mut files = WalkDir::new(dir)
        .max_depth(8)
        .into_iter()
        .flatten()
        .filter(|entry| entry.file_type().is_file())
        .filter(|entry| entry.path().extension().and_then(|ext| ext.to_str()) == Some(extension))
        .filter_map(|entry| {
            let modified = entry.metadata().ok()?.modified().ok()?;
            Some((modified, entry.path().to_path_buf()))
        })
        .collect::<Vec<_>>();
    files.sort_by(|left, right| right.0.cmp(&left.0));
    files
        .into_iter()
        .take(limit)
        .map(|(_, path)| path)
        .collect()
}

fn is_diagnostic_line(line: &str) -> bool {
    let lower = line.to_ascii_lowercase();
    [
        "error",
        "failed",
        "panic",
        "exception",
        "assert",
        "warning",
        "blocking waiting",
        "exit code",
    ]
    .iter()
    .any(|needle| lower.contains(needle))
}

fn relevant_to_prompt(path_or_title: &str, content: &str, prompt: &str) -> bool {
    let lower_path = path_or_title.to_ascii_lowercase();
    let lower_content = content.to_ascii_lowercase();
    prompt_terms(prompt)
        .iter()
        .any(|term| lower_path.contains(term.as_str()) || lower_content.contains(term.as_str()))
}

fn first_heading_or_line(content: &str) -> String {
    content
        .lines()
        .find(|line| line.trim_start().starts_with('#'))
        .or_else(|| content.lines().find(|line| !line.trim().is_empty()))
        .map(|line| truncate(line.trim(), 120))
        .unwrap_or_else(|| "empty".to_string())
}

fn important_repo_file(path: &str) -> bool {
    context_reducer_lab::important_repo_file(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn suite_case(required_paths: Vec<&str>) -> SuiteCase {
        SuiteCase {
            name: "case".to_string(),
            repo: "repo".to_string(),
            prompt: "inspect reducer code".to_string(),
            required_paths: required_paths
                .into_iter()
                .map(ToString::to_string)
                .collect(),
            patterns: Vec::new(),
        }
    }

    fn file(path: &str, prompt_hits: usize, changed: bool) -> FileInfo {
        FileInfo {
            path: path.to_string(),
            language: "rust".to_string(),
            tokens: 10,
            anchors: Vec::new(),
            prompt_hits,
            changed,
        }
    }

    #[test]
    fn first_moves_ranking_does_not_use_required_paths_as_signal() {
        let case = suite_case(vec!["src/required.rs"]);
        let files = vec![
            file("src/required.rs", 0, false),
            file("src/prompt_hit.rs", 1, false),
        ];

        let ranked = rank_files(&case, &files, RankVariant::ChangedFirst, 1);

        assert_eq!(ranked[0].path, "src/prompt_hit.rs");
    }

    #[test]
    fn path_set_counts_digest_path_count_lines() {
        let paths = path_set_from_output(
            "rg_json_digest\nsrc/bin/run_suite.rs: 12\ncodex-rs/core/src/lib.rs: 1\n",
        );

        assert!(paths.contains("src/bin/run_suite.rs"));
        assert!(paths.contains("codex-rs/core/src/lib.rs"));
    }

    #[test]
    fn rg_count_digest_path_lines_cover_baseline_files() {
        let baseline_files = BTreeSet::from([
            "src/bin/run_suite.rs".to_string(),
            "codex-rs/core/src/lib.rs".to_string(),
        ]);
        let output = "rg_count_digest\npattern: reducer\nfiles: 2\nsrc/bin/run_suite.rs: 12\ncodex-rs/core/src/lib.rs: 1\nfallback_required: true\n";

        assert_eq!(
            file_coverage(&baseline_files, &path_set_from_output(output)),
            100.0
        );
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
    fn path_set_counts_top_level_count_digest_paths() {
        let paths = path_set_from_output("rg_count_digest\nCargo.toml: 3\nREADME.md: 1\n");

        assert!(paths.contains("Cargo.toml"));
        assert!(paths.contains("README.md"));
    }

    #[test]
    fn path_set_counts_plain_top_level_file_set_paths() {
        let paths = path_set_from_output("rg_file_set_digest\nfiles: 2\nCargo.toml\nbuild.rs\n");

        assert!(paths.contains("Cargo.toml"));
        assert!(paths.contains("build.rs"));
    }

    #[test]
    fn path_set_keeps_real_paths_with_rg_prefix() {
        let paths =
            path_set_from_output("rg_file_set_digest\nfiles: 2\nrg_helper.rs\nrg_tools/lib.rs\n");

        assert!(paths.contains("rg_helper.rs"));
        assert!(paths.contains("rg_tools/lib.rs"));
    }

    #[test]
    fn compact_path_list_reports_cap_and_parseable_paths() {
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
    fn repo_map_required_overlay_is_oracle_only() {
        let case = suite_case(vec!["src/required.rs"]);
        let repo = RepoSpec {
            label: "repo".to_string(),
            path: PathBuf::from("."),
        };
        let mut files = vec![file("src/required.rs", 0, false)];
        for index in 0..60 {
            files.push(file(&format!("src/prompt_hit_{index:02}.rs"), 2, false));
        }

        let records = repo_map_records(&repo, &case, &files);
        let overlay = records
            .iter()
            .find(|record| record.variant == "required_path_overlay")
            .expect("overlay record");

        assert_eq!(overlay.verdict, "oracle_upper_bound");
        assert!(
            overlay
                .notes
                .iter()
                .any(|note| note == "validation_labels_used=true")
        );
        for record in records
            .iter()
            .filter(|record| record.variant != "required_path_overlay")
        {
            assert!(
                !record
                    .notes
                    .iter()
                    .any(|note| note == "validation_labels_used=true")
            );
            assert!(!record.output_excerpt.contains("src/required.rs"));
        }
    }

    #[test]
    fn oracle_rows_summarize_as_oracle_not_promotion() {
        let records = vec![record_by_labels(
            "repo_map",
            "project_file_index",
            "required_path_overlay",
            "repo",
            "case",
            100,
            10,
            100.0,
            false,
            None,
            "oracle_upper_bound",
            0,
            vec!["validation_labels_used=true".to_string()],
            String::new(),
        )];

        let summary = summarize_decisions(&records);

        assert_eq!(summary[0].verdict, "oracle_upper_bound");
        assert!(summary[0].reason.contains("oracle=1"));
    }

    #[test]
    fn process_fixture_variants_preserve_tasklist_terms() {
        let fixture = process_fixtures()
            .into_iter()
            .find(|fixture| fixture.name == "tasklist_full")
            .expect("tasklist fixture");
        let records = process_variant_records(
            "fixture",
            fixture.name,
            fixture.baseline,
            fixture.expected_terms,
            0,
            fixture.filtered,
        );

        assert!(records.len() >= 4);
        for record in records
            .iter()
            .filter(|record| record.variant != "codex_cargo_rustc_filter")
        {
            assert_eq!(record.coverage_percent, 100.0, "{}", record.variant);
            assert!(record.fallback_required);
        }
    }

    #[test]
    fn process_focused_filter_discards_generic_targets() {
        let fixture = process_fixtures()
            .into_iter()
            .find(|fixture| fixture.name == "get_process_targeted_generic")
            .expect("generic targeted fixture");
        let records = process_variant_records(
            "fixture",
            fixture.name,
            fixture.baseline,
            fixture.expected_terms,
            0,
            fixture.filtered,
        );
        let focused = records
            .iter()
            .find(|record| record.variant == "codex_cargo_rustc_filter")
            .expect("focused filter record");

        assert_eq!(focused.coverage_percent, 0.0);
        assert_eq!(focused.verdict, "discard");
    }

    #[test]
    fn process_fixture_suite_exercises_multiple_command_shapes() {
        let fixtures = process_fixtures();

        assert!(
            fixtures
                .iter()
                .any(|fixture| fixture.name == "get_process_full")
        );
        assert!(
            fixtures
                .iter()
                .any(|fixture| fixture.name == "tasklist_full")
        );
        assert!(
            fixtures
                .iter()
                .any(|fixture| fixture.name == "ps_unix_full")
        );
        assert!(
            fixtures
                .iter()
                .any(|fixture| fixture.name == "cim_win32_process")
        );
        assert!(
            fixtures
                .iter()
                .any(|fixture| fixture.name == "get_process_targeted_generic")
        );
        assert!(
            fixtures
                .iter()
                .any(|fixture| fixture.name == "filtered_process_pipeline" && fixture.filtered)
        );
    }

    #[test]
    fn codex_shadow_matrix_marks_missing_operations() {
        let records = vec![record_by_labels(
            "search",
            "rg_file_set_digest",
            "baseline_digest",
            "repo",
            "case",
            0,
            0,
            100.0,
            false,
            None,
            "shadow_only",
            0,
            Vec::new(),
            String::new(),
        )];

        let matrix = codex_shadow_matrix_records(&records);
        let represented = matrix
            .iter()
            .find(|record| record.operation == "rg_file_set_digest")
            .expect("represented operation");
        let missing = matrix
            .iter()
            .find(|record| record.operation == "rg_files_compact")
            .expect("missing operation");

        assert_eq!(represented.variant, "represented");
        assert_eq!(missing.variant, "missing");
        assert!(missing.fallback_required);
    }
}
