use anyhow::Context;
use clap::Parser;
use context_reducer_lab::{
    approx_tokens, current_lab_root, git_changed_paths, important_repo_file, is_candidate_file,
    is_generated_path, normalize_slashes, prompt_terms, read_text_lossy, timestamp_label, truncate,
    write_json_report, write_markdown_report,
};
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::Instant;
use walkdir::{DirEntry, WalkDir};

const DEFAULT_CODEX_REPO: &str = "C:\\Users\\Oleh\\Documents\\GitHub\\open_ai\\codex";
const DEFAULT_SERIAL_REPO: &str =
    "C:\\Users\\Oleh\\Documents\\GitHub\\Serial_to_Google_Doc_topdown";
const DEFAULT_CLAUDE_HOOK_REPO: &str =
    "C:\\Users\\Oleh\\Documents\\GitHub\\Wizard_Erasmus\\dist\\graphify-scout-hook";
const DEFAULT_PATH_BUDGET: usize = 16;
const MAX_CONTENT_SCORE_FILES: usize = 256;
const MAX_READ_BYTES: usize = 32_000;
const WARM_RUNTIME_GATE_MS: u128 = 1_500;

#[derive(Parser, Debug)]
struct Args {
    #[arg(long, default_value = "cases/graphify_hook_use_cases.json")]
    cases: PathBuf,
    #[arg(long = "repo")]
    repos: Vec<String>,
    #[arg(long)]
    report_name: Option<String>,
    #[arg(long, default_value_t = DEFAULT_PATH_BUDGET)]
    max_candidates: usize,
    #[arg(long)]
    json: bool,
}

#[derive(Debug, Clone, Deserialize)]
struct SuiteCase {
    name: String,
    repo: String,
    family: String,
    prompt: String,
    required_paths: Vec<String>,
    patterns: Vec<String>,
    expected_graphify: Expectation,
    #[serde(default = "default_skip")]
    expected_search: Expectation,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
enum Expectation {
    Use,
    Skip,
}

fn default_skip() -> Expectation {
    Expectation::Skip
}

#[derive(Debug, Clone)]
struct RepoSpec {
    label: String,
    path: PathBuf,
}

#[derive(Debug, Clone)]
struct FileInfo {
    path: String,
    lower_path: String,
    text_lower: String,
    changed: bool,
    important: bool,
}

#[derive(Debug, Clone)]
struct Candidate {
    path: String,
    score: i64,
}

#[derive(Debug, Clone, Serialize)]
struct GraphifyHookReport {
    schema: &'static str,
    timestamp: String,
    cases_path: String,
    max_candidates: usize,
    records: Vec<GraphifyRecord>,
    summaries: Vec<StrategySummary>,
    promotion: PromotionDecision,
}

#[derive(Debug, Clone, Serialize)]
struct GraphifyRecord {
    case_name: String,
    family: String,
    repo: String,
    strategy: String,
    expected: Expectation,
    emitted: bool,
    baseline_tokens: usize,
    candidate_tokens: usize,
    saved_percent: f64,
    latency_ms: u128,
    coverage_percent: f64,
    selected_paths: Vec<String>,
    missing_required_paths: Vec<String>,
    negative_injection: bool,
    verdict: String,
    notes: Vec<String>,
    output_excerpt: String,
}

#[derive(Debug, Clone, Serialize)]
struct StrategySummary {
    strategy: String,
    records: usize,
    positive_records: usize,
    negative_records: usize,
    avg_positive_coverage: f64,
    avg_positive_saved_percent: f64,
    negative_injections: usize,
    fixed_current_misses: usize,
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

fn main() -> anyhow::Result<()> {
    let args = Args::parse();
    let lab_root = current_lab_root()?;
    let cases_path = absolutize(&lab_root, &args.cases);
    let cases = load_cases(&cases_path)?;
    let repos = load_repos(&args.repos, &lab_root);
    let timestamp = timestamp_label();
    let report_name = args
        .report_name
        .clone()
        .unwrap_or_else(|| format!("graphify-scout-hook-use-cases-{timestamp}"));

    let mut file_cache = BTreeMap::<String, Vec<FileInfo>>::new();
    let mut records = Vec::new();

    for case in &cases {
        let Some(repo) = repos.iter().find(|repo| repo.label == case.repo) else {
            records.push(missing_repo_record(case, &case.repo));
            continue;
        };
        if !repo.path.exists() {
            records.push(missing_repo_record(case, &repo.label));
            continue;
        }
        if !file_cache.contains_key(&repo.label) {
            file_cache.insert(repo.label.clone(), collect_files(&repo.path, &case.prompt)?);
        }
        let files = file_cache.get(&repo.label).expect("file cache populated");

        records.push(graphify_record(
            case,
            repo,
            "current_codex_graphify",
            case.expected_graphify,
            render_current_codex(case, repo, files, args.max_candidates),
        ));
        records.push(graphify_record(
            case,
            repo,
            "latest_claude_hook_shape",
            case.expected_graphify,
            render_latest_claude(case, repo, files, args.max_candidates),
        ));
        records.push(graphify_record(
            case,
            repo,
            "exact_path_short_circuit_only",
            case.expected_graphify,
            render_exact_path_short_circuit_only(case, repo, files, args.max_candidates),
        ));
        records.push(graphify_record(
            case,
            repo,
            "advisory_widened_graphify",
            case.expected_graphify,
            render_advisory_widened(case, repo, files, args.max_candidates),
        ));
        records.push(graphify_record(
            case,
            repo,
            "conservative_graphify_candidate",
            case.expected_graphify,
            render_conservative_candidate(case, repo, files, args.max_candidates),
        ));
        records.push(graphify_record(
            case,
            repo,
            "first_moves",
            case.expected_graphify,
            render_first_moves(case, repo, files, args.max_candidates),
        ));
        records.push(graphify_record(
            case,
            repo,
            "search_text",
            case.expected_search,
            render_search_text(case, repo, files, args.max_candidates),
        ));
    }

    let summaries = summarize(&records);
    let promotion = decide_promotion(&summaries);
    let report = GraphifyHookReport {
        schema: "context_reducer_lab.graphify_hook_compare.v1",
        timestamp,
        cases_path: cases_path.display().to_string(),
        max_candidates: args.max_candidates,
        records,
        summaries,
        promotion,
    };

    write_json_report(&lab_root, &report_name, &report)?;
    write_markdown_report(&lab_root, &report_name, &markdown_report(&report))?;
    if args.json {
        println!("{}", serde_json::to_string_pretty(&report)?);
    } else {
        println!("{}", markdown_report(&report));
    }
    Ok(())
}

#[derive(Debug, Clone)]
struct Rendered {
    selected_paths: Vec<String>,
    text: String,
    latency_ms: u128,
    notes: Vec<String>,
}

fn render_current_codex(
    case: &SuiteCase,
    _repo: &RepoSpec,
    files: &[FileInfo],
    budget: usize,
) -> Rendered {
    let start = Instant::now();
    if has_context_pack(&case.prompt) {
        return skipped(start, "existing <context_pack> detected");
    }
    if !should_render_current_codex(&case.prompt) {
        return skipped(start, "current Codex trigger skipped");
    }
    let selected = rank_graphify(case, files, budget, BoostSet::CurrentCodex);
    rendered_from_paths(
        start,
        selected,
        PackStyle::Current,
        vec!["current Codex trigger/scoring shape".to_string()],
    )
}

fn render_latest_claude(
    case: &SuiteCase,
    _repo: &RepoSpec,
    files: &[FileInfo],
    budget: usize,
) -> Rendered {
    let start = Instant::now();
    if !should_render_latest_hook(&case.prompt) || has_existing_pack_or_scout(&case.prompt) {
        return skipped(start, "latest Claude hook trigger skipped");
    }
    let explicit = resolve_explicit_paths(files, &case.prompt, ExplicitMode::ClaudeFirstMatch);
    if !explicit.is_empty() {
        return rendered_from_paths(
            start,
            explicit,
            PackStyle::Exact,
            vec!["latest hook exact-path short-circuit".to_string()],
        );
    }
    let selected = rank_graphify(case, files, budget, BoostSet::LatestClaude);
    rendered_from_paths(
        start,
        selected,
        PackStyle::Advisory,
        vec!["latest Claude hook shape".to_string()],
    )
}

fn render_exact_path_short_circuit_only(
    case: &SuiteCase,
    _repo: &RepoSpec,
    files: &[FileInfo],
    budget: usize,
) -> Rendered {
    let start = Instant::now();
    if has_existing_pack_or_scout(&case.prompt) {
        return skipped(start, "existing context/scout detected");
    }
    let explicit = resolve_explicit_paths(files, &case.prompt, ExplicitMode::AllMatches);
    if !explicit.is_empty() {
        return rendered_from_paths(
            start,
            explicit,
            PackStyle::Exact,
            vec!["exact path short-circuit with duplicate basename coverage".to_string()],
        );
    }
    if !should_render_current_codex(&case.prompt) {
        return skipped(start, "current Codex trigger skipped after no exact path");
    }
    let selected = rank_graphify(case, files, budget, BoostSet::CurrentCodex);
    rendered_from_paths(
        start,
        selected,
        PackStyle::Current,
        vec!["current Codex fallback after missing exact path".to_string()],
    )
}

fn render_advisory_widened(
    case: &SuiteCase,
    _repo: &RepoSpec,
    files: &[FileInfo],
    budget: usize,
) -> Rendered {
    let start = Instant::now();
    if !should_render_conservative_candidate(case, files, /*allow_exact*/ false) {
        return skipped(start, "conservative advisory trigger skipped");
    }
    let selected = rank_graphify(case, files, budget, BoostSet::Conservative);
    rendered_from_paths(
        start,
        selected,
        PackStyle::Advisory,
        vec!["advisory wording with conservative widened trigger".to_string()],
    )
}

fn render_conservative_candidate(
    case: &SuiteCase,
    _repo: &RepoSpec,
    files: &[FileInfo],
    budget: usize,
) -> Rendered {
    let start = Instant::now();
    if has_existing_pack_or_scout(&case.prompt) {
        return skipped(start, "existing context/scout detected");
    }
    let explicit = resolve_explicit_paths(files, &case.prompt, ExplicitMode::AllMatches);
    if !explicit.is_empty() {
        return rendered_from_paths(
            start,
            explicit,
            PackStyle::Exact,
            vec!["combined candidate exact path short-circuit".to_string()],
        );
    }
    if !should_render_conservative_candidate(case, files, /*allow_exact*/ false) {
        return skipped(start, "combined candidate trigger skipped");
    }
    let selected = rank_graphify(case, files, budget, BoostSet::Conservative);
    rendered_from_paths(
        start,
        selected,
        PackStyle::Advisory,
        vec!["combined candidate advisory scout".to_string()],
    )
}

fn render_first_moves(
    case: &SuiteCase,
    _repo: &RepoSpec,
    files: &[FileInfo],
    budget: usize,
) -> Rendered {
    let start = Instant::now();
    if has_existing_pack_or_scout(&case.prompt)
        || case.prompt.trim().split_whitespace().count() <= 2
    {
        return skipped(start, "first_moves-style prior skipped");
    }
    let mut candidates = files
        .iter()
        .filter_map(|file| {
            let prompt_lower = normalize_slashes(&case.prompt).to_ascii_lowercase();
            let file_name = file.lower_path.rsplit('/').next().unwrap_or_default();
            let terms = prompt_terms(&case.prompt);
            let mut score = 0;
            if prompt_lower.contains(&file.lower_path) {
                score += 1000;
            } else if file_name.len() >= 5 && prompt_lower.contains(file_name) {
                score += 300;
            }
            let path_hits = terms
                .iter()
                .filter(|term| file.lower_path.contains(term.as_str()))
                .count();
            if path_hits > 0 {
                score += path_hits as i64 * 65;
            }
            if file.changed {
                score += 90;
            }
            if file.important {
                score += 25;
            }
            (score > 0).then_some(Candidate {
                path: file.path.clone(),
                score,
            })
        })
        .collect::<Vec<_>>();
    sort_candidates(&mut candidates, budget);
    rendered_from_paths(
        start,
        candidates
            .into_iter()
            .map(|candidate| candidate.path)
            .collect(),
        PackStyle::FirstMoves,
        vec!["first_moves-style path prior".to_string()],
    )
}

fn render_search_text(
    case: &SuiteCase,
    _repo: &RepoSpec,
    files: &[FileInfo],
    budget: usize,
) -> Rendered {
    let start = Instant::now();
    if case.expected_search == Expectation::Skip {
        return skipped(start, "search_text not relevant for this case");
    }
    let mut scores = BTreeMap::<String, i64>::new();
    for pattern in &case.patterns {
        let pattern_lower = pattern.to_ascii_lowercase();
        for file in files {
            if file.lower_path.contains(&pattern_lower) || file.text_lower.contains(&pattern_lower)
            {
                *scores.entry(file.path.clone()).or_insert(0) += 500;
            }
        }
    }
    let mut selected = scores.into_iter().collect::<Vec<_>>();
    selected.sort_by(|left, right| right.1.cmp(&left.1).then_with(|| left.0.cmp(&right.0)));
    let paths = selected
        .into_iter()
        .take(budget)
        .map(|(path, _)| path)
        .collect::<Vec<_>>();
    rendered_from_paths(
        start,
        paths,
        PackStyle::SearchText,
        vec!["search_text-style grouped code search baseline".to_string()],
    )
}

fn rendered_from_paths(
    start: Instant,
    selected_paths: Vec<String>,
    style: PackStyle,
    notes: Vec<String>,
) -> Rendered {
    if selected_paths.is_empty() {
        return Rendered {
            selected_paths,
            text: String::new(),
            latency_ms: start.elapsed().as_millis(),
            notes,
        };
    }
    let text = match style {
        PackStyle::Current => render_current_pack(&selected_paths),
        PackStyle::Advisory => render_advisory_pack(&selected_paths),
        PackStyle::Exact => render_exact_pack(&selected_paths),
        PackStyle::FirstMoves => render_path_list("FIRST_MOVES_EVIDENCE", &selected_paths),
        PackStyle::SearchText => render_path_list("search_text", &selected_paths),
    };
    Rendered {
        selected_paths,
        text,
        latency_ms: start.elapsed().as_millis(),
        notes,
    }
}

fn skipped(start: Instant, reason: &str) -> Rendered {
    Rendered {
        selected_paths: Vec::new(),
        text: String::new(),
        latency_ms: start.elapsed().as_millis(),
        notes: vec![format!("skipped: {reason}")],
    }
}

#[derive(Debug, Clone, Copy)]
enum PackStyle {
    Current,
    Advisory,
    Exact,
    FirstMoves,
    SearchText,
}

#[derive(Debug, Clone, Copy)]
enum BoostSet {
    CurrentCodex,
    LatestClaude,
    Conservative,
}

#[derive(Debug, Clone, Copy)]
enum ExplicitMode {
    ClaudeFirstMatch,
    AllMatches,
}

fn graphify_record(
    case: &SuiteCase,
    repo: &RepoSpec,
    strategy: &str,
    expected: Expectation,
    rendered: Rendered,
) -> GraphifyRecord {
    let raw_context = raw_required_context(repo, case);
    let baseline_tokens = approx_tokens(if raw_context.is_empty() {
        &case.prompt
    } else {
        &raw_context
    });
    let candidate_tokens = if rendered.text.is_empty() {
        0
    } else {
        approx_tokens(&rendered.text)
    };
    let saved_percent = if baseline_tokens == 0 {
        0.0
    } else {
        (baseline_tokens as isize - candidate_tokens as isize) as f64 * 100.0
            / baseline_tokens as f64
    };
    let selected = rendered.selected_paths.iter().collect::<BTreeSet<_>>();
    let missing = case
        .required_paths
        .iter()
        .filter(|path| !selected.contains(path))
        .cloned()
        .collect::<Vec<_>>();
    let coverage_percent = if case.required_paths.is_empty() {
        if rendered.selected_paths.is_empty() {
            100.0
        } else {
            0.0
        }
    } else {
        (case.required_paths.len() - missing.len()) as f64 * 100.0
            / case.required_paths.len() as f64
    };
    let emitted = !rendered.selected_paths.is_empty();
    let negative_injection = expected == Expectation::Skip && emitted;
    let verdict = if negative_injection {
        "reject_negative_injection"
    } else if expected == Expectation::Skip {
        "pass_skip"
    } else if !emitted {
        "miss_no_packet"
    } else if coverage_percent >= 80.0 {
        "pass"
    } else if coverage_percent > 0.0 {
        "partial"
    } else {
        "miss"
    }
    .to_string();
    GraphifyRecord {
        case_name: case.name.clone(),
        family: case.family.clone(),
        repo: repo.label.clone(),
        strategy: strategy.to_string(),
        expected,
        emitted,
        baseline_tokens,
        candidate_tokens,
        saved_percent,
        latency_ms: rendered.latency_ms,
        coverage_percent,
        selected_paths: rendered.selected_paths,
        missing_required_paths: missing,
        negative_injection,
        verdict,
        notes: rendered.notes,
        output_excerpt: truncate(&rendered.text, 1200),
    }
}

fn rank_graphify(
    case: &SuiteCase,
    files: &[FileInfo],
    budget: usize,
    boost_set: BoostSet,
) -> Vec<String> {
    let terms = prompt_terms(&case.prompt)
        .into_iter()
        .collect::<BTreeSet<_>>();
    let mut candidates = files
        .iter()
        .map(|file| Candidate {
            path: file.path.clone(),
            score: path_prompt_score(file, &terms)
                + operational_boost(boost_set, &case.prompt, &file.path),
        })
        .collect::<Vec<_>>();
    candidates.sort_by(|left, right| {
        right
            .score
            .cmp(&left.score)
            .then_with(|| left.path.cmp(&right.path))
    });
    for candidate in candidates.iter_mut().take(MAX_CONTENT_SCORE_FILES) {
        if let Some(file) = files.iter().find(|file| file.path == candidate.path) {
            candidate.score += content_prompt_score(file, &terms);
        }
    }
    sort_candidates(&mut candidates, budget);
    candidates
        .into_iter()
        .filter(|candidate| candidate.score > 0)
        .map(|candidate| candidate.path)
        .collect()
}

fn sort_candidates(candidates: &mut Vec<Candidate>, budget: usize) {
    candidates.sort_by(|left, right| {
        right
            .score
            .cmp(&left.score)
            .then_with(|| left.path.cmp(&right.path))
    });
    candidates.truncate(budget.max(1));
}

fn path_prompt_score(file: &FileInfo, terms: &BTreeSet<String>) -> i64 {
    terms
        .iter()
        .filter(|term| file.lower_path.contains(term.as_str()))
        .count()
        .min(24) as i64
        * 25
}

fn content_prompt_score(file: &FileInfo, terms: &BTreeSet<String>) -> i64 {
    terms
        .iter()
        .filter(|term| file.text_lower.contains(term.as_str()))
        .count()
        .min(24) as i64
        * 18
}

fn operational_boost(boost_set: BoostSet, prompt: &str, path: &str) -> i64 {
    let prompt = prompt.to_ascii_lowercase();
    let path = path.to_ascii_lowercase();
    let mut boost = 0;
    if prompt.contains("context pack") || prompt.contains("context-pack") {
        if path.contains("context_pack") || path.contains("context-pack") {
            boost += 400;
        }
    }
    if prompt.contains("first moves") || prompt.contains("first_moves") {
        if path.contains("first_moves") {
            boost += 250;
        }
    }
    if prompt.contains("hook")
        && (path.contains("/hooks/") || path.contains("_hook.py") || path.contains("_hook.ps1"))
    {
        boost += 350;
    }
    if matches!(boost_set, BoostSet::CurrentCodex | BoostSet::Conservative) {
        if prompt.contains("fresh root")
            || prompt.contains("fresh turn")
            || prompt.contains("root turn")
        {
            if path.ends_with("core/src/session/turn.rs") {
                boost += 500;
            }
            if path.ends_with("core/src/session/first_moves.rs") {
                boost += 300;
            }
        }
        if prompt.contains("spawn_agent") || prompt.contains("spawn agent") {
            if path.ends_with("core/src/tools/handlers/multi_agents_v2/spawn.rs") {
                boost += 500;
            }
            if path.ends_with("tools/src/agent_tool.rs") {
                boost += 350;
            }
        }
    }
    boost
}

fn should_render_current_codex(prompt: &str) -> bool {
    let lower = prompt.to_ascii_lowercase();
    let taskish = [
        "implement",
        "fix",
        "review",
        "debug",
        "test",
        "identify",
        "find",
        "inspect",
        "where",
        "which files",
        "what files",
        "map",
        "explore",
        "codebase",
        "repo",
        "project",
        "integrate",
        "bootstrap",
        "installer",
        "spawn_agent",
        "fresh turn",
        "context pack",
    ]
    .iter()
    .any(|needle| lower.contains(needle));
    taskish && prompt_terms(prompt).len() >= 2
}

fn should_render_latest_hook(prompt: &str) -> bool {
    if prompt.trim().is_empty() || prompt_terms(prompt).len() < 2 {
        return false;
    }
    is_taskish_latest(prompt)
        || is_explicit_repo_routing(prompt)
        || has_path_extension(prompt)
        || has_directory_path(prompt)
}

fn should_render_conservative_candidate(
    case: &SuiteCase,
    files: &[FileInfo],
    allow_exact: bool,
) -> bool {
    if has_existing_pack_or_scout(&case.prompt) || prompt_terms(&case.prompt).len() < 2 {
        return false;
    }
    if allow_exact
        && !resolve_explicit_paths(files, &case.prompt, ExplicitMode::AllMatches).is_empty()
    {
        return true;
    }
    if is_docs_or_report_broad_task(&case.prompt) || is_broad_common_search(case) {
        return false;
    }
    if is_weak_single_symbol_prompt(&case.prompt) {
        return false;
    }
    should_render_latest_hook(&case.prompt)
}

fn is_taskish_latest(prompt: &str) -> bool {
    let verb_re = Regex::new(
        r"(?i)\b(?:implement|fix|review|debug|test|tests|verify|validate|ensure|confirm|convert|refactor|remove|delete|wire|trace|audit|port|rewrite|rename|move|split|merge|fold|extract|introduce|drop|clean|prune|purge|sync|align|mirror|build|compile|rebuild|integrate|bootstrap|installer|identify|find|inspect|explore|show|list|check|tell|explain|describe|summarize|summarise|outline|compare|scan|study|analyze|analyse|diagnose|investigate|facade|kernel|pipeline|workflow|module|function|class|method|symbol|hook|codebase|repo|project)\b",
    )
    .expect("valid regex");
    if verb_re.is_match(prompt) {
        return true;
    }
    let lower = prompt.to_ascii_lowercase();
    [
        "where is",
        "where should",
        "where does",
        "where do ",
        "what is the",
        "what does",
        "what do ",
        "which files",
        "what files",
        "how does",
        "how do ",
        "how is ",
        "how are ",
        "why does",
        "why do ",
        "why is",
        "when does",
        "when do ",
        "spawn_agent",
        "fresh turn",
        "context pack",
        "context-pack",
        "report on",
        "report about",
        "look at",
        "walk through",
    ]
    .iter()
    .any(|needle| lower.contains(needle))
}

fn is_explicit_repo_routing(prompt: &str) -> bool {
    let lower = prompt.to_ascii_lowercase();
    [
        "map this repo",
        "map the repo",
        "map this codebase",
        "explore this repo",
        "inspect this repo",
        "inspect the repo",
        "inspect the codebase",
        "where is ",
        "where should ",
        "which files",
        "what files",
        "repo exploration",
        "codebase exploration",
    ]
    .iter()
    .any(|needle| lower.contains(needle))
}

fn has_path_extension(prompt: &str) -> bool {
    file_path_re().is_match(prompt)
}

fn has_directory_path(prompt: &str) -> bool {
    Regex::new(r"[\\/][A-Za-z0-9_.\-]+[\\/][A-Za-z0-9_.\-]+")
        .expect("valid regex")
        .is_match(prompt)
}

fn file_path_re() -> Regex {
    Regex::new(
        r"(?i)(?:^|[^A-Za-z0-9_])((?:[A-Za-z0-9_.\-]+[\\/])*[A-Za-z0-9_.\-]+\.(?:py|cpp|cc|cxx|c|h|hpp|hxx|hh|rs|ts|tsx|js|jsx|go|java|kt|swift|rb|php|cs|fs|ml|mli|ex|exs|md|toml|yaml|yml|json|xml|sh|bat|cmd|ps1|psm1|psd1|sql)\b)",
    )
    .expect("valid regex")
}

fn has_context_pack(prompt: &str) -> bool {
    prompt.to_ascii_lowercase().contains("<context_pack")
}

fn has_existing_pack_or_scout(prompt: &str) -> bool {
    let lower = prompt.to_ascii_lowercase();
    has_context_pack(prompt)
        || lower.contains("scout_evidence:")
        || lower.contains("scout_hint")
        || lower.contains("exact_match")
        || lower.contains("first_moves_evidence:")
        || lower.contains("context_scout_evidence:")
}

fn is_docs_or_report_broad_task(prompt: &str) -> bool {
    let lower = prompt.to_ascii_lowercase();
    let docs = ["docs", "report", "reports", "markdown", "prose"]
        .iter()
        .any(|term| lower.contains(term));
    let code = [
        ".rs", ".py", ".cpp", ".ts", "function", "class", "method", "symbol", "code",
    ]
    .iter()
    .any(|term| lower.contains(term));
    docs && !code && !has_path_extension(prompt)
}

fn is_broad_common_search(case: &SuiteCase) -> bool {
    let lower = case.prompt.to_ascii_lowercase();
    let broad_terms = ["config", "error", "test", "todo", "readme", "use", "mod"];
    lower.contains("search broadly")
        || (case.patterns.len() == 1
            && broad_terms
                .iter()
                .any(|term| case.patterns[0].eq_ignore_ascii_case(term)))
}

fn is_weak_single_symbol_prompt(prompt: &str) -> bool {
    let lower = prompt.to_ascii_lowercase();
    let weak_intro = lower.starts_with("tell me about ")
        || lower.starts_with("what is ")
        || lower.starts_with("what does ");
    if !weak_intro {
        return false;
    }
    let tokens = prompt_terms(prompt);
    let symbolish = tokens
        .iter()
        .filter(|token| token.contains('_') || token.chars().any(|ch| ch.is_ascii_uppercase()))
        .count();
    symbolish == 1 && tokens.len() <= 4
}

fn resolve_explicit_paths(files: &[FileInfo], prompt: &str, mode: ExplicitMode) -> Vec<String> {
    let mut matches = Vec::new();
    let mut seen = BTreeSet::new();
    let regex = file_path_re();
    for capture in regex.captures_iter(prompt) {
        let Some(hit) = capture.get(1) else {
            continue;
        };
        let token = normalize_slashes(hit.as_str()).to_ascii_lowercase();
        if token.contains('/') {
            if let Some(file) = files.iter().find(|file| file.lower_path == token) {
                push_unique(&mut matches, &mut seen, file.path.clone());
            }
            continue;
        }
        let basename = token;
        let mut basename_matches = files
            .iter()
            .filter(|file| {
                file.lower_path
                    .rsplit('/')
                    .next()
                    .is_some_and(|name| name == basename)
            })
            .map(|file| file.path.clone())
            .collect::<Vec<_>>();
        basename_matches.sort();
        for path in basename_matches {
            push_unique(&mut matches, &mut seen, path);
            if matches.len() >= 3 || matches!(mode, ExplicitMode::ClaudeFirstMatch) {
                return matches;
            }
        }
    }
    matches
}

fn push_unique(paths: &mut Vec<String>, seen: &mut BTreeSet<String>, path: String) {
    if seen.insert(path.clone()) {
        paths.push(path);
    }
}

fn render_current_pack(paths: &[String]) -> String {
    let mut lines = vec![
        "<context_pack variant=\"graphify_scout_pack\" source=\"current_codex_graphify\">"
            .to_string(),
        "SCOUT_EVIDENCE:".to_string(),
    ];
    for path in paths {
        lines.push(format!("- {path}"));
    }
    lines.push("FIRST_READS: read the listed paths first when they fit the task.".to_string());
    lines.push(
        "FRESHNESS: derived from current repo scan; read exact files before editing.".to_string(),
    );
    lines.push("VERIFICATION: treat these paths as first reads, not answers.".to_string());
    lines.push("</context_pack>".to_string());
    lines.join("\n")
}

fn render_advisory_pack(paths: &[String]) -> String {
    let mut lines = vec![
        "<context_pack variant=\"graphify_scout_pack\" source=\"graphify_hook_compare\">"
            .to_string(),
        "SCOUT_HINT (candidate paths from a static term-matching heuristic):".to_string(),
    ];
    for path in paths {
        lines.push(format!("- {path}"));
    }
    lines.push(
        "USAGE: open these only if existing context is insufficient; do not pre-emptively read multiple listed paths."
            .to_string(),
    );
    lines.push(
        "FRESHNESS: derived from current repo scan; read exact files before editing.".to_string(),
    );
    lines.push("</context_pack>".to_string());
    lines.join("\n")
}

fn render_exact_pack(paths: &[String]) -> String {
    let mut lines = vec![
        "<context_pack variant=\"graphify_scout_pack\" source=\"graphify_hook_compare\" mode=\"exact\">"
            .to_string(),
        "EXACT_MATCH (user named this in the prompt):".to_string(),
    ];
    for path in paths {
        lines.push(format!("- {path}"));
    }
    lines
        .push("NOTE: user explicitly referenced this path; no scout shortlist needed.".to_string());
    lines.push("</context_pack>".to_string());
    lines.join("\n")
}

fn render_path_list(label: &str, paths: &[String]) -> String {
    let mut lines = vec![label.to_string()];
    for path in paths {
        lines.push(format!("- {path}"));
    }
    lines.join("\n")
}

fn collect_files(repo: &Path, prompt: &str) -> anyhow::Result<Vec<FileInfo>> {
    let changed_paths = git_changed_paths(repo)
        .unwrap_or_default()
        .into_iter()
        .collect::<BTreeSet<_>>();
    let mut files = Vec::new();
    for entry in WalkDir::new(repo)
        .follow_links(false)
        .into_iter()
        .filter_entry(|entry| should_visit_entry(repo, entry, prompt))
    {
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
        if is_low_value_path(&rel, prompt) || is_generated_path(&rel) || !is_candidate_file(&rel) {
            continue;
        }
        let metadata = entry.metadata()?;
        if metadata.len() > 1_500_000 {
            continue;
        }
        let text = read_limited_text(entry.path()).unwrap_or_default();
        let lower_path = rel.to_ascii_lowercase();
        files.push(FileInfo {
            path: rel.clone(),
            lower_path,
            text_lower: text.to_ascii_lowercase(),
            changed: changed_paths.contains(&rel),
            important: important_repo_file(&rel),
        });
    }
    Ok(files)
}

fn read_limited_text(path: &Path) -> anyhow::Result<String> {
    let bytes = std::fs::read(path)?;
    let len = bytes.len().min(MAX_READ_BYTES);
    Ok(String::from_utf8_lossy(&bytes[..len]).to_string())
}

fn should_visit_entry(repo: &Path, entry: &DirEntry, prompt: &str) -> bool {
    if entry.depth() == 0 || !entry.file_type().is_dir() {
        return true;
    }
    let Ok(rel) = entry.path().strip_prefix(repo) else {
        return false;
    };
    let path = normalize_slashes(rel.display().to_string());
    !is_generated_path(&path) && !is_low_value_path(&path, prompt)
}

fn is_low_value_path(path: &str, prompt: &str) -> bool {
    let lower = normalize_slashes(path).to_ascii_lowercase();
    if lower == "reports" || lower.starts_with("reports/") {
        return !prompt_explicitly_mentions_path(prompt, path);
    }
    lower.starts_with("docs/_generated")
        || lower.contains("/_generated_")
        || lower.contains("/pytest-tempfiles/")
        || lower.contains("/.codex-test-temp/")
        || lower.contains("/current_scout_cache/")
        || lower.contains("/op-compare-")
}

fn prompt_explicitly_mentions_path(prompt: &str, path: &str) -> bool {
    normalize_slashes(prompt)
        .to_ascii_lowercase()
        .contains(&normalize_slashes(path).to_ascii_lowercase())
}

fn load_cases(path: &Path) -> anyhow::Result<Vec<SuiteCase>> {
    let text =
        read_text_lossy(path).with_context(|| format!("failed to read {}", path.display()))?;
    serde_json::from_str(&text).with_context(|| format!("failed to parse {}", path.display()))
}

fn load_repos(overrides: &[String], lab_root: &Path) -> Vec<RepoSpec> {
    let mut repos = BTreeMap::from([
        ("codex".to_string(), PathBuf::from(DEFAULT_CODEX_REPO)),
        ("context-reducer-lab".to_string(), lab_root.to_path_buf()),
        (
            "Serial_to_Google_Doc_topdown".to_string(),
            PathBuf::from(DEFAULT_SERIAL_REPO),
        ),
        (
            "claude_hook".to_string(),
            PathBuf::from(DEFAULT_CLAUDE_HOOK_REPO),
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

fn raw_required_context(repo: &RepoSpec, case: &SuiteCase) -> String {
    let mut output = String::new();
    for path in &case.required_paths {
        output.push_str(&format!("===== {path} =====\n"));
        match read_text_lossy(&repo.path.join(path)) {
            Ok(text) => output.push_str(&text),
            Err(err) => output.push_str(&format!("ERROR: {err}\n")),
        }
        output.push('\n');
    }
    output
}

fn missing_repo_record(case: &SuiteCase, repo: &str) -> GraphifyRecord {
    GraphifyRecord {
        case_name: case.name.clone(),
        family: case.family.clone(),
        repo: repo.to_string(),
        strategy: "suite".to_string(),
        expected: case.expected_graphify,
        emitted: false,
        baseline_tokens: 0,
        candidate_tokens: 0,
        saved_percent: 0.0,
        latency_ms: 0,
        coverage_percent: 0.0,
        selected_paths: Vec::new(),
        missing_required_paths: case.required_paths.clone(),
        negative_injection: false,
        verdict: "missing_repo".to_string(),
        notes: vec!["repo missing".to_string()],
        output_excerpt: String::new(),
    }
}

fn summarize(records: &[GraphifyRecord]) -> Vec<StrategySummary> {
    let current = records
        .iter()
        .filter(|record| record.strategy == "current_codex_graphify")
        .map(|record| (&record.case_name, record.coverage_percent))
        .collect::<BTreeMap<_, _>>();
    let mut by_strategy = BTreeMap::<String, Vec<&GraphifyRecord>>::new();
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
                .filter(|record| record.expected == Expectation::Use)
                .collect::<Vec<_>>();
            let negatives = records
                .iter()
                .copied()
                .filter(|record| record.expected == Expectation::Skip)
                .collect::<Vec<_>>();
            let avg_positive_coverage = avg(positives.iter().map(|record| record.coverage_percent));
            let avg_positive_saved_percent =
                avg(positives.iter().map(|record| record.saved_percent));
            let negative_injections = negatives
                .iter()
                .filter(|record| record.negative_injection)
                .count();
            let fixed_current_misses = positives
                .iter()
                .filter(|record| {
                    record.coverage_percent >= 80.0
                        && current.get(&record.case_name).copied().unwrap_or_default() < 80.0
                })
                .count();
            let max_latency_ms = records
                .iter()
                .map(|record| record.latency_ms)
                .max()
                .unwrap_or_default();
            let verdict = if negative_injections > 0 {
                "reject_negative_case_regression"
            } else if avg_positive_coverage >= 80.0 {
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
                avg_positive_saved_percent,
                negative_injections,
                fixed_current_misses,
                max_latency_ms,
                verdict: verdict.to_string(),
            }
        })
        .collect()
}

fn decide_promotion(summaries: &[StrategySummary]) -> PromotionDecision {
    let current = summaries
        .iter()
        .find(|summary| summary.strategy == "current_codex_graphify");
    let candidate = summaries
        .iter()
        .find(|summary| summary.strategy == "conservative_graphify_candidate");
    let Some(candidate) = candidate else {
        return PromotionDecision {
            promote: false,
            recommended_strategy: "current_codex_graphify".to_string(),
            reason: "candidate summary missing".to_string(),
            thresholds: promotion_thresholds(),
        };
    };
    let current_coverage = current
        .map(|summary| summary.avg_positive_coverage)
        .unwrap_or_default();
    let improvement = candidate.avg_positive_coverage - current_coverage;
    let promote = candidate.negative_injections == 0
        && candidate.avg_positive_coverage >= current_coverage
        && (improvement >= 15.0 || candidate.fixed_current_misses >= 2)
        && candidate.max_latency_ms <= WARM_RUNTIME_GATE_MS;
    let reason = if promote {
        format!(
            "candidate cleared gate: coverage {:.1}% vs current {:.1}%, improvement {improvement:.1}pp, fixed current misses {}, negative injections {}, max latency {}ms",
            candidate.avg_positive_coverage,
            current_coverage,
            candidate.fixed_current_misses,
            candidate.negative_injections,
            candidate.max_latency_ms
        )
    } else {
        format!(
            "do not promote: candidate coverage {:.1}% vs current {:.1}%, improvement {improvement:.1}pp, fixed current misses {}, negative injections {}, max latency {}ms",
            candidate.avg_positive_coverage,
            current_coverage,
            candidate.fixed_current_misses,
            candidate.negative_injections,
            candidate.max_latency_ms
        )
    };
    PromotionDecision {
        promote,
        recommended_strategy: if promote {
            "conservative_graphify_candidate".to_string()
        } else {
            "current_codex_graphify".to_string()
        },
        reason,
        thresholds: promotion_thresholds(),
    }
}

fn promotion_thresholds() -> Vec<String> {
    vec![
        "zero negative injections".to_string(),
        "preserve current Codex positive coverage".to_string(),
        "improve positive-family coverage by >= 15pp or fix >= 2 current misses".to_string(),
        "warm runtime <= 1.5s".to_string(),
        "default path budget remains 16".to_string(),
    ]
}

fn avg(values: impl Iterator<Item = f64>) -> f64 {
    let values = values.collect::<Vec<_>>();
    if values.is_empty() {
        0.0
    } else {
        values.iter().sum::<f64>() / values.len() as f64
    }
}

fn markdown_report(report: &GraphifyHookReport) -> String {
    let mut lines = vec![
        "# Graphify Scout Hook Use-Case Benchmark".to_string(),
        String::new(),
        format!("- timestamp: `{}`", report.timestamp),
        format!("- cases: `{}`", report.cases_path),
        format!("- max_candidates: `{}`", report.max_candidates),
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
        "## Strategy Summary".to_string(),
        String::new(),
        "| strategy | positive coverage | saved | negative injections | fixed current misses | max latency | verdict |".to_string(),
        "| --- | ---: | ---: | ---: | ---: | ---: | --- |".to_string(),
    ];
    for summary in &report.summaries {
        lines.push(format!(
            "| `{}` | {:.1}% | {:.1}% | {} | {} | {}ms | `{}` |",
            summary.strategy,
            summary.avg_positive_coverage,
            summary.avg_positive_saved_percent,
            summary.negative_injections,
            summary.fixed_current_misses,
            summary.max_latency_ms,
            summary.verdict
        ));
    }
    lines.extend([
        String::new(),
        "## Case Records".to_string(),
        String::new(),
        "| case | family | strategy | expected | emitted | coverage | saved | latency | verdict | missing |".to_string(),
        "| --- | --- | --- | --- | ---: | ---: | ---: | ---: | --- | --- |".to_string(),
    ]);
    for record in &report.records {
        lines.push(format!(
            "| `{}` | `{}` | `{}` | `{:?}` | {} | {:.1}% | {:.1}% | {}ms | `{}` | {} |",
            record.case_name,
            record.family,
            record.strategy,
            record.expected,
            record.emitted,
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
        "- `latest_claude_hook_shape` mirrors the current Claude hook behavior, including exact mode and advisory wording.".to_string(),
        "- The latest Claude hook also adds a 5-minute inventory cache; this benchmark uses one shared per-repo inventory per run, so latency numbers represent warm-cache candidate behavior rather than first-turn cold filesystem walks.".to_string(),
        "- `conservative_graphify_candidate` keeps the useful exact/advisory deltas but skips docs/report, broad common search, and weak verb-plus-single-symbol prompts.".to_string(),
        "- `search_text` is only considered on code-search cases.".to_string(),
    ]);
    lines.join("\n")
}

fn absolutize(root: &Path, path: &Path) -> PathBuf {
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        root.join(path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn case(prompt: &str) -> SuiteCase {
        SuiteCase {
            name: "case".to_string(),
            repo: "repo".to_string(),
            family: "test".to_string(),
            prompt: prompt.to_string(),
            required_paths: Vec::new(),
            patterns: Vec::new(),
            expected_graphify: Expectation::Use,
            expected_search: Expectation::Skip,
        }
    }

    #[test]
    fn current_substring_trigger_matches_contest_but_conservative_does_not() {
        let c = case("The context contest pack result was inconclusive.");
        assert!(should_render_current_codex(&c.prompt));
        assert!(!should_render_conservative_candidate(&c, &[], false));
    }

    #[test]
    fn conservative_skips_weak_single_symbol_prompt() {
        let c = case("tell me about run_pipeline_kernel_mode");
        assert!(!should_render_conservative_candidate(&c, &[], false));
    }

    #[test]
    fn explicit_paths_can_return_duplicate_basenames() {
        let files = vec![
            FileInfo {
                path: "core/pipeline_runner.cpp".to_string(),
                lower_path: "core/pipeline_runner.cpp".to_string(),
                text_lower: String::new(),
                changed: false,
                important: false,
            },
            FileInfo {
                path: "src/pipeline_runner.cpp".to_string(),
                lower_path: "src/pipeline_runner.cpp".to_string(),
                text_lower: String::new(),
                changed: false,
                important: false,
            },
        ];
        let paths = resolve_explicit_paths(
            &files,
            "What does pipeline_runner.cpp do?",
            ExplicitMode::AllMatches,
        );
        assert_eq!(
            paths,
            vec![
                "core/pipeline_runner.cpp".to_string(),
                "src/pipeline_runner.cpp".to_string()
            ]
        );
    }
}
