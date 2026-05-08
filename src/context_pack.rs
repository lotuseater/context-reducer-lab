use crate::{
    approx_tokens, is_generated_path, normalize_slashes, prompt_terms, read_text_lossy, truncate,
};
use anyhow::Context;
use serde::Serialize;
use serde_json::Value;
use std::collections::hash_map::DefaultHasher;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

pub const PATH_BUDGETS: &[usize] = &[8, 16, 24, 32, 48];
const MAX_CASE_PROMPT_CHARS: usize = 6_000;
const MAX_BASELINE_CHARS: usize = 24_000;
const LARGE_OUTPUT_TOKEN_THRESHOLD: usize = 300;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum ContextCaseKind {
    RootTurn,
    SubagentPrompt,
}

#[derive(Debug, Clone, Serialize)]
pub struct ContextPackCase {
    pub case_id: String,
    pub kind: ContextCaseKind,
    pub session_path: String,
    pub session_id: String,
    pub cwd: String,
    pub prompt: String,
    pub baseline_context: String,
    pub baseline_tokens: usize,
    pub observed_tool_names: Vec<String>,
    pub observed_paths: Vec<String>,
    pub broad_searches: usize,
    pub shell_output_tokens: usize,
    pub hard_constraints: Vec<String>,
    pub available_paths: Vec<String>,
    pub artifact_sources: Vec<ArtifactSource>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ArtifactSource {
    pub source_id: String,
    pub source_kind: String,
    pub source_label: String,
    pub raw_tokens: usize,
    pub digest: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct ContextPackCandidate {
    pub variant: String,
    pub borrowed_from: String,
    pub path_budget: usize,
    pub text: String,
    pub tokens: usize,
    pub fallback_available: bool,
    pub freshness_available: bool,
    pub preserved_constraints: usize,
    pub required_constraints: usize,
    pub selected_paths: Vec<String>,
    pub source_ideas: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ContextPackRecord {
    pub case_id: String,
    pub case_kind: ContextCaseKind,
    pub session_path: String,
    pub variant: String,
    pub borrowed_from: String,
    pub path_budget: usize,
    pub baseline_tokens: usize,
    pub candidate_tokens: usize,
    pub saved_tokens: isize,
    pub saved_percent: f64,
    pub observed_path_hits: usize,
    pub observed_paths: usize,
    pub observed_path_hit_percent: f64,
    pub broad_searches: usize,
    pub fallback_available: bool,
    pub freshness_available: bool,
    pub preserved_constraints: usize,
    pub required_constraints: usize,
    pub verdict: String,
    pub notes: Vec<String>,
    pub selected_paths: Vec<String>,
    pub output_excerpt: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct ContextPackDecision {
    pub variant: String,
    pub records: usize,
    pub prompt_scope_candidates: usize,
    pub shadow_candidates: usize,
    pub needs_artifact: usize,
    pub discard: usize,
    pub avg_saved_percent: f64,
    pub avg_path_hit_percent: f64,
    pub recommendation: String,
}

#[derive(Debug, Default)]
struct SessionState {
    session_id: String,
    cwd: String,
    recent_outputs: Vec<ArtifactSource>,
    pending_shell_commands: HashMap<String, String>,
    active_root_case: Option<usize>,
}

pub fn recent_session_files(root: &Path, max_sessions: usize) -> anyhow::Result<Vec<PathBuf>> {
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

pub fn collect_jsonl_files(dir: &Path, files: &mut Vec<PathBuf>) -> anyhow::Result<()> {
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

pub fn parse_context_pack_cases(
    path: &Path,
    max_root_turns: usize,
    max_subagent_prompts: usize,
) -> anyhow::Result<Vec<ContextPackCase>> {
    let text = read_text_lossy(path)?;
    parse_context_pack_cases_from_str(path, &text, max_root_turns, max_subagent_prompts)
}

pub fn parse_context_pack_cases_from_str(
    path: &Path,
    text: &str,
    max_root_turns: usize,
    max_subagent_prompts: usize,
) -> anyhow::Result<Vec<ContextPackCase>> {
    let mut state = SessionState::default();
    let mut cases = Vec::<ContextPackCase>::new();
    let mut root_turns = 0usize;
    let mut subagent_prompts = 0usize;

    for line in text.lines() {
        let Ok(value) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        match value.get("type").and_then(Value::as_str) {
            Some("session_meta") => {
                if let Some(id) = value.pointer("/payload/id").and_then(Value::as_str) {
                    state.session_id = id.to_string();
                }
                if let Some(cwd) = value.pointer("/payload/cwd").and_then(Value::as_str) {
                    state.cwd = cwd.to_string();
                }
            }
            Some("response_item") => {
                let Some(payload) = value.get("payload") else {
                    continue;
                };
                match payload.get("type").and_then(Value::as_str) {
                    Some("message") => {
                        if payload.get("role").and_then(Value::as_str) == Some("user") {
                            state.active_root_case = None;
                            if root_turns < max_root_turns {
                                if let Some(prompt) = message_text(payload) {
                                    if should_keep_root_prompt(&prompt) {
                                        let case = build_case(
                                            path,
                                            &state,
                                            ContextCaseKind::RootTurn,
                                            root_turns,
                                            &prompt,
                                            &prompt,
                                        );
                                        cases.push(case);
                                        state.active_root_case = Some(cases.len() - 1);
                                        root_turns += 1;
                                    }
                                }
                            }
                        }
                    }
                    Some("function_call") => {
                        let name = payload
                            .get("name")
                            .and_then(Value::as_str)
                            .unwrap_or_default();
                        let arguments = payload
                            .get("arguments")
                            .and_then(Value::as_str)
                            .unwrap_or_default();
                        if let Some(index) = state.active_root_case {
                            update_case_from_call(&mut cases[index], name, arguments);
                        }
                        if name == "shell_command" {
                            if let (Some(call_id), Some(command)) = (
                                payload.get("call_id").and_then(Value::as_str),
                                shell_command_from_arguments(arguments),
                            ) {
                                state
                                    .pending_shell_commands
                                    .insert(call_id.to_string(), command);
                            }
                        }
                        if matches!(name, "spawn_agent" | "followup_task")
                            && subagent_prompts < max_subagent_prompts
                        {
                            if let Some(message) = collab_message_from_arguments(arguments) {
                                if should_keep_subagent_prompt(&message) {
                                    let case = build_case(
                                        path,
                                        &state,
                                        ContextCaseKind::SubagentPrompt,
                                        subagent_prompts,
                                        &message,
                                        &message,
                                    );
                                    cases.push(case);
                                    subagent_prompts += 1;
                                }
                            }
                        }
                    }
                    Some("function_call_output") => {
                        let call_id = payload
                            .get("call_id")
                            .and_then(Value::as_str)
                            .unwrap_or_default();
                        let output = payload
                            .get("output")
                            .and_then(Value::as_str)
                            .unwrap_or_default();
                        let output_tokens = approx_tokens(output);
                        if let Some(index) = state.active_root_case {
                            cases[index].shell_output_tokens += output_tokens;
                            if output_tokens >= LARGE_OUTPUT_TOKEN_THRESHOLD {
                                let artifact_index = cases[index].artifact_sources.len();
                                let source_label = state
                                    .pending_shell_commands
                                    .get(call_id)
                                    .cloned()
                                    .unwrap_or_else(|| call_id.to_string());
                                cases[index].artifact_sources.push(artifact_source(
                                    artifact_index,
                                    "tool_output",
                                    &source_label,
                                    output,
                                ));
                            }
                        }
                        if output_tokens >= LARGE_OUTPUT_TOKEN_THRESHOLD {
                            let source_label = state
                                .pending_shell_commands
                                .remove(call_id)
                                .unwrap_or_else(|| call_id.to_string());
                            state.recent_outputs.push(artifact_source(
                                state.recent_outputs.len(),
                                "tool_output",
                                &source_label,
                                output,
                            ));
                            if state.recent_outputs.len() > 8 {
                                state.recent_outputs.remove(0);
                            }
                        }
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }
    Ok(cases)
}

pub fn render_candidates(case: &ContextPackCase) -> Vec<ContextPackCandidate> {
    let mut candidates = vec![render_gsd2_artifact_pack(case)];
    for &budget in PATH_BUDGETS {
        candidates.push(render_graphify_scout_pack(case, budget));
        candidates.push(render_serena_symbol_pack(case, budget));
        candidates.push(render_hybrid_turn_pack(case, budget));
    }
    candidates
}

pub fn score_candidate(
    case: &ContextPackCase,
    candidate: ContextPackCandidate,
) -> ContextPackRecord {
    let observed = case
        .observed_paths
        .iter()
        .map(|path| normalize_slashes(path).to_ascii_lowercase())
        .collect::<BTreeSet<_>>();
    let selected = candidate
        .selected_paths
        .iter()
        .map(|path| normalize_slashes(path).to_ascii_lowercase())
        .collect::<BTreeSet<_>>();
    let observed_path_hits = observed.intersection(&selected).count();
    let observed_paths = observed.len();
    let observed_path_hit_percent = percent(observed_path_hits, observed_paths);
    let saved_tokens = case.baseline_tokens as isize - candidate.tokens as isize;
    let saved_percent = if case.baseline_tokens == 0 {
        0.0
    } else {
        saved_tokens as f64 * 100.0 / case.baseline_tokens as f64
    };
    let mut notes = Vec::new();
    if case.artifact_sources.is_empty() {
        notes.push("no large artifact source available".to_string());
    }
    if observed_paths == 0 {
        notes
            .push("no observed path evidence; not eligible for prompt-scope promotion".to_string());
    }
    if candidate.preserved_constraints < candidate.required_constraints {
        notes.push("candidate dropped hard constraints".to_string());
    }
    if candidate.tokens > case.baseline_tokens {
        notes.push("candidate is larger than baseline context".to_string());
    }
    let verdict = verdict_for(
        case,
        &candidate,
        saved_tokens,
        saved_percent,
        observed_path_hit_percent,
    );
    ContextPackRecord {
        case_id: case.case_id.clone(),
        case_kind: case.kind.clone(),
        session_path: case.session_path.clone(),
        variant: candidate.variant,
        borrowed_from: candidate.borrowed_from,
        path_budget: candidate.path_budget,
        baseline_tokens: case.baseline_tokens,
        candidate_tokens: candidate.tokens,
        saved_tokens,
        saved_percent,
        observed_path_hits,
        observed_paths,
        observed_path_hit_percent,
        broad_searches: case.broad_searches,
        fallback_available: candidate.fallback_available,
        freshness_available: candidate.freshness_available,
        preserved_constraints: candidate.preserved_constraints,
        required_constraints: candidate.required_constraints,
        verdict,
        notes,
        selected_paths: candidate.selected_paths,
        output_excerpt: truncate(&candidate.text, 1_800),
    }
}

pub fn summarize_decisions(records: &[ContextPackRecord]) -> Vec<ContextPackDecision> {
    let mut groups = BTreeMap::<String, Vec<&ContextPackRecord>>::new();
    for record in records {
        groups
            .entry(record.variant.clone())
            .or_default()
            .push(record);
    }
    groups
        .into_iter()
        .map(|(variant, records)| {
            let count = records.len();
            let prompt_scope_candidates = records
                .iter()
                .filter(|record| record.verdict == "prompt_scope_candidate")
                .count();
            let shadow_candidates = records
                .iter()
                .filter(|record| record.verdict == "shadow_candidate")
                .count();
            let needs_artifact = records
                .iter()
                .filter(|record| record.verdict == "needs_artifact")
                .count();
            let discard = records
                .iter()
                .filter(|record| record.verdict == "discard")
                .count();
            let avg_saved_percent = records
                .iter()
                .map(|record| record.saved_percent)
                .sum::<f64>()
                / count.max(1) as f64;
            let avg_path_hit_percent = records
                .iter()
                .map(|record| record.observed_path_hit_percent)
                .sum::<f64>()
                / count.max(1) as f64;
            let recommendation = if prompt_scope_candidates > 0
                && prompt_scope_candidates + shadow_candidates >= count.div_ceil(2)
            {
                "promote_to_prompt_modifier_if_canaries_pass".to_string()
            } else if shadow_candidates + prompt_scope_candidates >= count.div_ceil(3) {
                "keep_lab_candidate_improve_before_prompt_modifier".to_string()
            } else if needs_artifact > 0 && discard < count {
                "keep_lab_needs_artifact".to_string()
            } else {
                "discard_active_variant".to_string()
            };
            ContextPackDecision {
                variant,
                records: count,
                prompt_scope_candidates,
                shadow_candidates,
                needs_artifact,
                discard,
                avg_saved_percent,
                avg_path_hit_percent,
                recommendation,
            }
        })
        .collect()
}

fn build_case(
    path: &Path,
    state: &SessionState,
    kind: ContextCaseKind,
    ordinal: usize,
    prompt: &str,
    visible_prompt: &str,
) -> ContextPackCase {
    let prompt = truncate(prompt, MAX_CASE_PROMPT_CHARS);
    let mut baseline = visible_prompt.to_string();
    let mut artifact_sources = Vec::new();
    if !state.recent_outputs.is_empty() {
        baseline.push_str("\n\n<recent_large_outputs>\n");
        for source in &state.recent_outputs {
            baseline.push_str(&format!(
                "{} {} raw_tokens={} digest={}\n",
                source.source_kind, source.source_label, source.raw_tokens, source.digest
            ));
            artifact_sources.push(source.clone());
        }
        baseline.push_str("</recent_large_outputs>");
    }
    baseline = truncate(&baseline, MAX_BASELINE_CHARS);
    let hard_constraints = extract_hard_constraints(&prompt);
    let available_paths = extract_paths_from_text(&baseline)
        .into_iter()
        .collect::<Vec<_>>();
    let session_id = if state.session_id.is_empty() {
        "unknown".to_string()
    } else {
        state.session_id.clone()
    };
    let kind_label = match kind {
        ContextCaseKind::RootTurn => "root",
        ContextCaseKind::SubagentPrompt => "subagent",
    };
    ContextPackCase {
        case_id: format!("{session_id}:{kind_label}:{ordinal}"),
        kind,
        session_path: path.display().to_string(),
        session_id,
        cwd: state.cwd.clone(),
        prompt,
        baseline_tokens: approx_tokens(&baseline),
        baseline_context: baseline,
        observed_tool_names: Vec::new(),
        observed_paths: Vec::new(),
        broad_searches: 0,
        shell_output_tokens: 0,
        hard_constraints,
        available_paths,
        artifact_sources,
    }
}

fn update_case_from_call(case: &mut ContextPackCase, name: &str, arguments: &str) {
    if !name.is_empty() {
        case.observed_tool_names.push(name.to_string());
    }
    if name == "shell_command" {
        if let Some(command) = shell_command_from_arguments(arguments) {
            if is_broad_search_command(&command) {
                case.broad_searches += 1;
            }
            merge_paths(&mut case.observed_paths, extract_paths_from_text(&command));
        }
    } else {
        merge_paths(&mut case.observed_paths, extract_paths_from_text(arguments));
    }
}

fn render_gsd2_artifact_pack(case: &ContextPackCase) -> ContextPackCandidate {
    // GSD2-style idea: keep long raw context out of the prompt, but preserve a
    // durable handle that can reopen/search the exact source.
    let mut lines = vec![
        "<context_pack variant=\"gsd2_artifact_pack\">".to_string(),
        "PROMPT:".to_string(),
        case.prompt.clone(),
    ];
    render_constraints(&mut lines, &case.hard_constraints);
    lines.push("ARTIFACT_HANDLES:".to_string());
    if case.artifact_sources.is_empty() {
        lines.push("- none".to_string());
    } else {
        for source in &case.artifact_sources {
            lines.push(format!(
                "- id={} kind={} source={} raw_tokens={} digest={} freshness=session-jsonl",
                source.source_id,
                source.source_kind,
                source.source_label,
                source.raw_tokens,
                source.digest
            ));
        }
        lines.push("RAW_FALLBACK: reopen the session JSONL or source command before relying on omitted details.".to_string());
    }
    lines.push("</context_pack>".to_string());
    candidate(
        "gsd2_artifact_pack",
        "GSD2 artifact handles",
        0,
        lines,
        !case.artifact_sources.is_empty(),
        !case.artifact_sources.is_empty(),
        case,
    )
}

fn render_graphify_scout_pack(case: &ContextPackCase, path_budget: usize) -> ContextPackCandidate {
    // Graphify/CodeSight/Aider-style idea: give a small, source-path-backed map
    // of likely files instead of pushing the model into broad repo scans.
    let selected_paths = select_paths(case, path_budget);
    let mut lines = vec![
        format!("<context_pack variant=\"graphify_scout_pack\" path_budget=\"{path_budget}\">"),
        "PROMPT:".to_string(),
        case.prompt.clone(),
    ];
    render_constraints(&mut lines, &case.hard_constraints);
    lines.push("SCOUT_EVIDENCE:".to_string());
    if selected_paths.is_empty() {
        lines.push("- no path evidence found in prompt/history".to_string());
    } else {
        for path in &selected_paths {
            lines.push(format!("- {path}"));
        }
    }
    lines.push(
        "FRESHNESS: derived from prompt/session-visible context; read exact files before editing."
            .to_string(),
    );
    lines.push("</context_pack>".to_string());
    let mut result = candidate(
        "graphify_scout_pack",
        "Graphify / CodeSight / Aider repo map",
        path_budget,
        lines,
        true,
        true,
        case,
    );
    result.selected_paths = selected_paths;
    result
}

fn render_serena_symbol_pack(case: &ContextPackCase, path_budget: usize) -> ContextPackCandidate {
    // Serena-style idea: route by symbol-like anchors, but require exact source
    // reads before edits because this packet is only orientation.
    let selected_paths = select_paths(case, path_budget);
    let symbols = symbol_terms(&case.baseline_context);
    let mut lines = vec![
        format!("<context_pack variant=\"serena_symbol_pack\" path_budget=\"{path_budget}\">"),
        "PROMPT:".to_string(),
        case.prompt.clone(),
    ];
    render_constraints(&mut lines, &case.hard_constraints);
    lines.push("SYMBOL_SCOPE:".to_string());
    if symbols.is_empty() {
        lines.push("- no symbol-like anchors found".to_string());
    } else {
        for symbol in symbols.into_iter().take(16) {
            lines.push(format!("- {symbol}"));
        }
    }
    lines.push("LIKELY_FILES:".to_string());
    for path in &selected_paths {
        lines.push(format!("- {path}"));
    }
    lines.push("VERIFY: open exact source and references before editing.".to_string());
    lines.push("</context_pack>".to_string());
    let mut result = candidate(
        "serena_symbol_pack",
        "Serena symbol navigation",
        path_budget,
        lines,
        true,
        true,
        case,
    );
    result.selected_paths = selected_paths;
    result
}

fn render_hybrid_turn_pack(case: &ContextPackCase, path_budget: usize) -> ContextPackCandidate {
    // Hybrid pack: GSD2 handles + Graphify/Aider path map + Serena symbol hints
    // under one budgeted packet, matching what we would shadow in Codex.
    let selected_paths = select_paths(case, path_budget);
    let symbols = symbol_terms(&case.baseline_context);
    let mut lines = vec![
        format!("<context_pack variant=\"hybrid_turn_pack\" path_budget=\"{path_budget}\">"),
        "PROMPT:".to_string(),
        case.prompt.clone(),
    ];
    render_constraints(&mut lines, &case.hard_constraints);
    lines.push("ARTIFACT_HANDLES:".to_string());
    if case.artifact_sources.is_empty() {
        lines.push("- none".to_string());
    } else {
        for source in &case.artifact_sources {
            lines.push(format!(
                "- id={} source={} raw_tokens={} digest={} freshness=session-jsonl",
                source.source_id, source.source_label, source.raw_tokens, source.digest
            ));
        }
    }
    lines.push("FIRST_READS:".to_string());
    if selected_paths.is_empty() {
        lines.push("- no path evidence found".to_string());
    } else {
        for path in &selected_paths {
            lines.push(format!("- {path}"));
        }
    }
    lines.push("SYMBOL_HINTS:".to_string());
    for symbol in symbols.into_iter().take(10) {
        lines.push(format!("- {symbol}"));
    }
    lines.push("TOKEN_TIP: use artifact handles for raw details; avoid broad scans unless first reads miss.".to_string());
    lines.push(
        "VERIFICATION: read exact files before editing; rerun the smallest relevant check."
            .to_string(),
    );
    lines.push("</context_pack>".to_string());
    let mut result = candidate(
        "hybrid_turn_pack",
        "GSD2 + Graphify/Aider + Serena",
        path_budget,
        lines,
        !case.artifact_sources.is_empty() || !selected_paths.is_empty(),
        true,
        case,
    );
    result.selected_paths = selected_paths;
    result
}

fn candidate(
    variant: &str,
    borrowed_from: &str,
    path_budget: usize,
    lines: Vec<String>,
    fallback_available: bool,
    freshness_available: bool,
    case: &ContextPackCase,
) -> ContextPackCandidate {
    let text = lines.join("\n");
    let preserved_constraints = case
        .hard_constraints
        .iter()
        .filter(|constraint| text.contains(constraint.as_str()))
        .count();
    ContextPackCandidate {
        variant: variant.to_string(),
        borrowed_from: borrowed_from.to_string(),
        path_budget,
        tokens: approx_tokens(&text),
        text,
        fallback_available,
        freshness_available,
        preserved_constraints,
        required_constraints: case.hard_constraints.len(),
        selected_paths: Vec::new(),
        source_ideas: borrowed_from
            .split('+')
            .map(str::trim)
            .map(ToString::to_string)
            .collect(),
    }
}

fn verdict_for(
    case: &ContextPackCase,
    candidate: &ContextPackCandidate,
    saved_tokens: isize,
    saved_percent: f64,
    path_hit_percent: f64,
) -> String {
    if candidate.preserved_constraints < candidate.required_constraints {
        return "discard".to_string();
    }
    if saved_tokens < 0 && path_hit_percent < 40.0 {
        return "discard".to_string();
    }
    if !candidate.fallback_available && saved_tokens >= 500 {
        return "needs_artifact".to_string();
    }
    let meaningful_savings = saved_tokens >= 500 || saved_percent >= 20.0;
    let useful_paths = !case.observed_paths.is_empty() && path_hit_percent >= 40.0;
    if meaningful_savings
        && useful_paths
        && candidate.fallback_available
        && candidate.freshness_available
    {
        return "prompt_scope_candidate".to_string();
    }
    if meaningful_savings || path_hit_percent >= 40.0 {
        return "shadow_candidate".to_string();
    }
    "discard".to_string()
}

fn message_text(payload: &Value) -> Option<String> {
    let content = payload.get("content")?.as_array()?;
    let parts = content
        .iter()
        .filter_map(|part| {
            part.get("text")
                .and_then(Value::as_str)
                .or_else(|| part.get("input_text").and_then(Value::as_str))
                .or_else(|| part.get("output_text").and_then(Value::as_str))
        })
        .collect::<Vec<_>>();
    if parts.is_empty() {
        None
    } else {
        Some(parts.join("\n"))
    }
}

fn shell_command_from_arguments(arguments: &str) -> Option<String> {
    serde_json::from_str::<Value>(arguments)
        .ok()?
        .get("command")
        .and_then(Value::as_str)
        .map(ToString::to_string)
}

fn collab_message_from_arguments(arguments: &str) -> Option<String> {
    let parsed = serde_json::from_str::<Value>(arguments).ok()?;
    parsed
        .get("message")
        .and_then(Value::as_str)
        .or_else(|| parsed.get("prompt").and_then(Value::as_str))
        .map(ToString::to_string)
}

fn should_keep_root_prompt(prompt: &str) -> bool {
    let trimmed = prompt.trim();
    trimmed.len() >= 20
        && !trimmed.starts_with("# AGENTS.md instructions")
        && !trimmed.starts_with("<environment_context>")
}

fn should_keep_subagent_prompt(prompt: &str) -> bool {
    prompt.trim().len() >= 80
}

fn artifact_source(index: usize, kind: &str, label: &str, raw: &str) -> ArtifactSource {
    ArtifactSource {
        source_id: format!("artifact_{index:03}"),
        source_kind: kind.to_string(),
        source_label: truncate(label, 160),
        raw_tokens: approx_tokens(raw),
        digest: stable_digest(raw),
    }
}

fn stable_digest(text: &str) -> String {
    let mut hasher = DefaultHasher::new();
    text.hash(&mut hasher);
    format!("{:016x}", hasher.finish())
}

pub fn extract_hard_constraints(text: &str) -> Vec<String> {
    let mut constraints = BTreeSet::new();
    for line in text.lines() {
        let trimmed = line
            .trim()
            .trim_start_matches(|ch: char| {
                ch == '-' || ch == '*' || ch.is_ascii_digit() || ch == '.' || ch == ')'
            })
            .trim();
        let lower = trimmed.to_ascii_lowercase();
        if trimmed.len() >= 8
            && (lower.contains("do not")
                || lower.contains("don't")
                || lower.contains("never")
                || lower.contains("must")
                || lower.contains("only")
                || lower.contains("preserve")
                || lower.contains("verification")
                || lower.contains("do_not_inspect")
                || lower.contains("context_area")
                || lower.contains("first_reads")
                || lower.contains("token_tip")
                || lower.contains("handoff"))
        {
            constraints.insert(truncate(trimmed, 220));
        }
    }
    constraints.into_iter().take(16).collect()
}

fn render_constraints(lines: &mut Vec<String>, constraints: &[String]) {
    if constraints.is_empty() {
        return;
    }
    lines.push("REQUIRED_CONSTRAINTS:".to_string());
    for constraint in constraints {
        lines.push(format!("- {constraint}"));
    }
}

fn extract_paths_from_text(text: &str) -> BTreeSet<String> {
    let mut paths = BTreeSet::new();
    for raw in text.split(|ch: char| {
        ch.is_whitespace()
            || matches!(
                ch,
                '"' | '\'' | '`' | ',' | ';' | '(' | ')' | '[' | ']' | '{' | '}' | '<' | '>'
            )
    }) {
        let token = raw
            .trim()
            .trim_matches(|ch: char| matches!(ch, ':' | '.' | ',' | ';'));
        if looks_like_path(token) {
            paths.insert(normalize_slashes(token));
        }
    }
    paths.retain(|path| !is_generated_path(path));
    paths
}

fn looks_like_path(token: &str) -> bool {
    if token.len() < 5 || token.contains("://") {
        return false;
    }
    let normalized = normalize_slashes(token);
    let lower = normalized.to_ascii_lowercase();
    if lower.contains("/.git/") {
        return false;
    }
    let has_separator = normalized.contains('/');
    let has_known_extension = [
        ".rs", ".md", ".toml", ".json", ".ps1", ".py", ".ts", ".tsx", ".js", ".cpp", ".h", ".hpp",
        ".c", ".cs", ".java", ".go", ".yaml", ".yml",
    ]
    .iter()
    .any(|extension| lower.ends_with(extension));
    has_separator && has_known_extension
        || matches!(lower.as_str(), "cargo.toml" | "readme.md" | "agents.md")
}

fn merge_paths(target: &mut Vec<String>, paths: BTreeSet<String>) {
    let mut existing = target.iter().cloned().collect::<BTreeSet<_>>();
    for path in paths {
        if existing.insert(path.clone()) {
            target.push(path);
        }
    }
}

fn is_broad_search_command(command: &str) -> bool {
    let lower = command.to_ascii_lowercase();
    let trimmed = lower.trim_start();
    trimmed.starts_with("rg ")
        || trimmed == "rg"
        || trimmed.starts_with("grep ")
        || trimmed.contains("select-string")
        || trimmed.starts_with("get-childitem")
        || trimmed.starts_with("gci ")
        || trimmed.starts_with("dir ")
        || trimmed == "dir"
        || trimmed.starts_with("ls ")
        || trimmed == "ls"
}

fn select_paths(case: &ContextPackCase, budget: usize) -> Vec<String> {
    let mut scores = BTreeMap::<String, i64>::new();
    let terms = prompt_terms(&case.prompt)
        .into_iter()
        .collect::<BTreeSet<_>>();
    for path in &case.available_paths {
        let mut score = 10i64;
        let lower = path.to_ascii_lowercase();
        for term in &terms {
            if lower.contains(term) {
                score += 25;
            }
        }
        score += content_prompt_score(case, path, &terms);
        score += operational_path_boost(&case.prompt, path);
        if path.ends_with("Cargo.toml")
            || path.ends_with("README.md")
            || path.ends_with("AGENTS.md")
        {
            score += 5;
        }
        scores.insert(path.clone(), score);
    }
    for source in &case.artifact_sources {
        for path in extract_paths_from_text(&source.source_label) {
            *scores.entry(path).or_insert(0) += 15;
        }
    }
    let mut ranked = scores.into_iter().collect::<Vec<_>>();
    ranked.sort_by(|left, right| right.1.cmp(&left.1).then_with(|| left.0.cmp(&right.0)));
    ranked
        .into_iter()
        .take(budget)
        .map(|(path, _)| path)
        .collect()
}

fn content_prompt_score(case: &ContextPackCase, path: &str, terms: &BTreeSet<String>) -> i64 {
    if case.session_path != "live_prompt" || terms.is_empty() {
        return 0;
    }
    let full_path = Path::new(&case.cwd).join(path);
    let Ok(text) = read_text_lossy(&full_path) else {
        return 0;
    };
    let lower = truncate(&text, 80_000).to_ascii_lowercase();
    let mut hits = 0usize;
    for term in terms {
        if lower.contains(term) {
            hits += 1;
        }
    }
    hits.min(24) as i64 * 18
}

fn operational_path_boost(prompt: &str, path: &str) -> i64 {
    let prompt = prompt.to_ascii_lowercase();
    let path = path.to_ascii_lowercase();
    let mut boost = 0;
    if prompt.contains("context pack") || prompt.contains("context-pack") {
        if path.contains("context_pack") {
            boost += 400;
        }
    }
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
    if prompt.contains("bootstrap") || prompt.contains("installer") || prompt.contains("install") {
        if path.contains("install")
            || path.contains("bootstrap")
            || path.contains("setup")
            || path.contains("requirements")
            || path.ends_with(".bat")
            || path.ends_with(".cmd")
        {
            boost += 450;
        }
    }
    boost
}

fn symbol_terms(text: &str) -> Vec<String> {
    let mut symbols = BTreeMap::<String, usize>::new();
    for token in text.split(|ch: char| !ch.is_ascii_alphanumeric() && ch != '_') {
        if token.len() < 4 || token.len() > 80 {
            continue;
        }
        let looks_symbolic = token.contains('_')
            || token.chars().any(|ch| ch.is_ascii_uppercase())
                && token.chars().any(|ch| ch.is_ascii_lowercase());
        if looks_symbolic {
            *symbols.entry(token.to_string()).or_default() += 1;
        }
    }
    let mut ranked = symbols.into_iter().collect::<Vec<_>>();
    ranked.sort_by(|left, right| right.1.cmp(&left.1).then_with(|| left.0.cmp(&right.0)));
    ranked.into_iter().map(|(symbol, _)| symbol).collect()
}

fn percent(numerator: usize, denominator: usize) -> f64 {
    if denominator == 0 {
        0.0
    } else {
        numerator as f64 * 100.0 / denominator as f64
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_root_and_subagent_cases_from_jsonl() {
        let jsonl = r#"{"type":"session_meta","payload":{"id":"sess1","cwd":"C:\\repo"}}
{"type":"response_item","payload":{"type":"message","role":"user","content":[{"type":"input_text","text":"Find context pack files and do not edit anything"}]}}
{"type":"response_item","payload":{"type":"function_call","name":"shell_command","arguments":"{\"command\":\"rg -n context_pack src/bin/context_pack_compare.rs\"}","call_id":"c1"}}
{"type":"response_item","payload":{"type":"function_call_output","call_id":"c1","output":"src/bin/context_pack_compare.rs:1:fn main() {}\n"}}
{"type":"response_item","payload":{"type":"function_call","name":"spawn_agent","arguments":"{\"message\":\"CONTEXT_AREA: src only\\nDO_NOT_INSPECT: target\\nFIRST_READS: src/lib.rs\\nTOKEN_TIP: stay narrow\\nVERIFICATION: cargo test\\nHANDOFF: report files\"}","call_id":"c2"}}
"#;
        let cases = parse_context_pack_cases_from_str(
            Path::new("rollout.jsonl"),
            jsonl,
            /*max_root_turns*/ 5,
            /*max_subagent_prompts*/ 5,
        )
        .unwrap();
        assert_eq!(cases.len(), 2);
        assert_eq!(cases[0].kind, ContextCaseKind::RootTurn);
        assert_eq!(cases[1].kind, ContextCaseKind::SubagentPrompt);
        assert!(cases[0].broad_searches >= 1);
    }

    #[test]
    fn skipped_user_turn_clears_active_root_case() {
        let jsonl = r#"{"type":"session_meta","payload":{"id":"sess1","cwd":"C:\\repo"}}
{"type":"response_item","payload":{"type":"message","role":"user","content":[{"type":"input_text","text":"Find context pack files and do not edit anything"}]}}
{"type":"response_item","payload":{"type":"function_call","name":"shell_command","arguments":"{\"command\":\"rg -n context_pack src/context_pack.rs\"}","call_id":"c1"}}
{"type":"response_item","payload":{"type":"function_call_output","call_id":"c1","output":"src/context_pack.rs:1:pub mod context_pack;\n"}}
{"type":"response_item","payload":{"type":"message","role":"user","content":[{"type":"input_text","text":"go on"}]}}
{"type":"response_item","payload":{"type":"function_call","name":"shell_command","arguments":"{\"command\":\"rg -n unrelated src/after_skipped_turn.rs\"}","call_id":"c2"}}
{"type":"response_item","payload":{"type":"function_call_output","call_id":"c2","output":"src/after_skipped_turn.rs:1:fn unrelated() {}\n"}}
"#;
        let cases = parse_context_pack_cases_from_str(
            Path::new("rollout.jsonl"),
            jsonl,
            /*max_root_turns*/ 5,
            /*max_subagent_prompts*/ 5,
        )
        .unwrap();

        assert_eq!(cases.len(), 1);
        assert_eq!(cases[0].broad_searches, 1);
        assert!(
            cases[0]
                .observed_paths
                .contains(&"src/context_pack.rs".to_string())
        );
        assert!(
            !cases[0]
                .observed_paths
                .contains(&"src/after_skipped_turn.rs".to_string())
        );
        assert_eq!(cases[0].observed_tool_names, vec!["shell_command"]);
    }

    #[test]
    fn gsd2_pack_preserves_artifact_fallback_and_constraints() {
        let mut case = synthetic_case();
        case.artifact_sources.push(artifact_source(
            0,
            "tool_output",
            "cargo test",
            &"error[E0000]\n".repeat(400),
        ));
        case.baseline_tokens = 2_000;
        let candidate = render_gsd2_artifact_pack(&case);
        assert!(candidate.fallback_available);
        assert!(candidate.freshness_available);
        assert_eq!(
            candidate.preserved_constraints,
            candidate.required_constraints
        );
        let record = score_candidate(&case, candidate);
        assert_ne!(record.verdict, "discard");
    }

    #[test]
    fn path_budget_sweep_includes_more_than_twelve_candidates() {
        assert_eq!(PATH_BUDGETS, &[8, 16, 24, 32, 48]);
        assert!(PATH_BUDGETS.iter().any(|budget| *budget > 12));
    }

    #[test]
    fn graphify_pack_scores_available_paths_without_future_labels() {
        let mut case = synthetic_case();
        case.available_paths = vec![
            "src/context_pack.rs".to_string(),
            "src/bin/context_pack_compare.rs".to_string(),
        ];
        case.observed_paths = vec!["src/context_pack.rs".to_string()];
        let candidate = render_graphify_scout_pack(&case, 8);
        assert!(
            candidate
                .selected_paths
                .contains(&"src/context_pack.rs".to_string())
        );
        let record = score_candidate(&case, candidate);
        assert!(record.observed_path_hit_percent > 0.0);
    }

    #[test]
    fn zero_observed_paths_never_becomes_prompt_scope_candidate() {
        let mut case = synthetic_case();
        case.baseline_tokens = 5_000;
        case.hard_constraints.clear();
        case.available_paths = vec!["src/context_pack.rs".to_string()];
        case.observed_paths.clear();

        let candidate = render_graphify_scout_pack(&case, 8);
        let record = score_candidate(&case, candidate);

        assert_ne!(record.verdict, "prompt_scope_candidate");
        assert_eq!(record.verdict, "shadow_candidate");
        assert!(
            record
                .notes
                .iter()
                .any(|note| note.contains("no observed path evidence"))
        );
    }

    fn synthetic_case() -> ContextPackCase {
        let prompt = "Improve context_pack and do not edit unrelated files".to_string();
        ContextPackCase {
            case_id: "synthetic".to_string(),
            kind: ContextCaseKind::RootTurn,
            session_path: "rollout.jsonl".to_string(),
            session_id: "sess".to_string(),
            cwd: "C:/repo".to_string(),
            baseline_context: prompt.clone(),
            baseline_tokens: approx_tokens(&prompt),
            prompt,
            observed_tool_names: Vec::new(),
            observed_paths: Vec::new(),
            broad_searches: 0,
            shell_output_tokens: 0,
            hard_constraints: vec!["do not edit unrelated files".to_string()],
            available_paths: Vec::new(),
            artifact_sources: Vec::new(),
        }
    }
}
