pub mod context_pack;
pub mod dab_semantic;
pub mod prompt_reduce;
pub mod prototype_first;
pub mod workflow_batch;

use anyhow::Context;
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone)]
pub struct CommandOutput {
    pub code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
}

pub fn approx_tokens(text: &str) -> usize {
    text.chars().count().max(1).div_ceil(4)
}

pub fn run_command(repo: &Path, program: &str, args: &[String]) -> anyhow::Result<CommandOutput> {
    let output = Command::new(program)
        .current_dir(repo)
        .args(args)
        .output()
        .with_context(|| format!("failed to run {program} in {}", repo.display()))?;
    Ok(CommandOutput {
        code: output.status.code(),
        stdout: String::from_utf8_lossy(&output.stdout).to_string(),
        stderr: String::from_utf8_lossy(&output.stderr).to_string(),
    })
}

pub fn ensure_reports_dir(root: &Path) -> anyhow::Result<PathBuf> {
    let dir = root.join("reports");
    fs::create_dir_all(&dir).with_context(|| format!("failed to create {}", dir.display()))?;
    Ok(dir)
}

pub fn write_json_report<T: Serialize>(
    root: &Path,
    name: &str,
    value: &T,
) -> anyhow::Result<PathBuf> {
    let dir = ensure_reports_dir(root)?;
    let path = dir.join(format!("{name}.json"));
    let json = serde_json::to_string_pretty(value)?;
    fs::write(&path, json).with_context(|| format!("failed to write {}", path.display()))?;
    Ok(path)
}

pub fn write_markdown_report(root: &Path, name: &str, markdown: &str) -> anyhow::Result<PathBuf> {
    let dir = ensure_reports_dir(root)?;
    let path = dir.join(format!("{name}.md"));
    fs::write(&path, markdown).with_context(|| format!("failed to write {}", path.display()))?;
    Ok(path)
}

pub fn append_jsonl<T: Serialize>(root: &Path, name: &str, value: &T) -> anyhow::Result<PathBuf> {
    let dir = ensure_reports_dir(root)?;
    let path = dir.join(format!("{name}.jsonl"));
    let mut file = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
        .with_context(|| format!("failed to append {}", path.display()))?;
    writeln!(file, "{}", serde_json::to_string(value)?)?;
    Ok(path)
}

pub fn git_changed_paths(repo: &Path) -> anyhow::Result<Vec<String>> {
    let args = vec!["status".to_string(), "--porcelain=v1".to_string()];
    let output = run_command(repo, "git", &args)?;
    if output.code != Some(0) {
        return Ok(Vec::new());
    }
    let mut paths = BTreeSet::new();
    for line in output.stdout.lines() {
        if line.len() < 4 {
            continue;
        }
        let mut path = line[3..].trim().to_string();
        if let Some((_, renamed_to)) = path.rsplit_once(" -> ") {
            path = renamed_to.trim().to_string();
        }
        if !path.is_empty() {
            paths.insert(normalize_slashes(path));
        }
    }
    Ok(paths.into_iter().collect())
}

pub fn normalize_slashes(path: impl AsRef<str>) -> String {
    path.as_ref().replace('\\', "/")
}

pub fn truncate(text: &str, max_chars: usize) -> String {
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

pub fn read_text_lossy(path: &Path) -> anyhow::Result<String> {
    let bytes = fs::read(path).with_context(|| format!("failed to read {}", path.display()))?;
    Ok(String::from_utf8_lossy(&bytes).to_string())
}

pub fn language_for_path(path: &str) -> &'static str {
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
    } else if lower.ends_with(".bat") || lower.ends_with(".cmd") {
        "batch"
    } else if lower.ends_with(".toml") {
        "toml"
    } else if lower.ends_with(".md") {
        "markdown"
    } else if lower.ends_with(".json") {
        "json"
    } else {
        "unknown"
    }
}

pub fn prompt_terms(prompt: &str) -> Vec<String> {
    prompt
        .split(|ch: char| !ch.is_ascii_alphanumeric() && ch != '_')
        .map(str::trim)
        .filter(|token| token.len() >= 3)
        .map(str::to_ascii_lowercase)
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}

pub fn is_generated_path(path: &str) -> bool {
    let normalized = normalize_slashes(path).to_ascii_lowercase();
    let parts = normalized.split('/').collect::<Vec<_>>();
    parts.iter().any(|part| {
        matches!(
            *part,
            ".git"
                | ".cache"
                | ".gsd"
                | ".gradle"
                | ".idea"
                | ".next"
                | ".turbo"
                | ".venv"
                | "__pycache__"
                | "_deps"
                | "bazel-bin"
                | "bazel-out"
                | "bazel-testlogs"
                | "build"
                | "build_standalone"
                | "dist"
                | "logs"
                | "node_modules"
                | "out"
                | "target"
        ) || part.starts_with("cmake-build")
    })
}

pub fn is_candidate_file(path: &str) -> bool {
    matches!(
        language_for_path(path),
        "rust"
            | "powershell"
            | "cpp"
            | "python"
            | "typescript"
            | "batch"
            | "toml"
            | "markdown"
            | "json"
    )
}

pub fn important_repo_file(path: &str) -> bool {
    let lower = normalize_slashes(path).to_ascii_lowercase();
    matches!(
        lower.as_str(),
        "cargo.toml"
            | "cargo.lock"
            | "package.json"
            | "package-lock.json"
            | "pnpm-lock.yaml"
            | "yarn.lock"
            | "pyproject.toml"
            | "cmakelists.txt"
            | "readme.md"
            | "agents.md"
            | "build.rs"
    ) || lower.ends_with("/cargo.toml")
        || lower.ends_with("/cargo.lock")
        || lower.ends_with("/package.json")
        || lower.ends_with("/package-lock.json")
        || lower.ends_with("/pnpm-lock.yaml")
        || lower.ends_with("/yarn.lock")
        || lower.ends_with("/pyproject.toml")
        || lower.ends_with("/cmakelists.txt")
        || lower.ends_with("/readme.md")
        || lower.ends_with("/agents.md")
}

#[derive(Debug, Clone, Copy)]
pub struct OperationIntent {
    pub intent: &'static str,
    pub replacement_policy: &'static str,
    pub unsafe_to_replace_reason: &'static str,
    pub useful_when: &'static str,
    pub not_for: &'static str,
}

impl OperationIntent {
    pub fn direct_replacement_safe(self) -> bool {
        self.replacement_policy == "direct_only_when_original_is_summary"
    }
}

pub fn operation_intent(operation: &str) -> OperationIntent {
    match operation {
        "rg_file_set_digest" => OperationIntent {
            intent: "file_discovery",
            replacement_policy: "shadow_or_direct_file_set_only",
            unsafe_to_replace_reason: "full match lines are omitted unless the original command requested only files",
            useful_when: "deciding which files mention a pattern before targeted reads",
            not_for: "line evidence, surrounding code context, or exhaustive grep output",
        },
        "search_text" => OperationIntent {
            intent: "snippet_discovery",
            replacement_policy: "explicit_tool_or_shadow_only",
            unsafe_to_replace_reason: "grouping and caps can omit files or matches",
            useful_when: "finding representative matches that guide next file reads",
            not_for: "auditing every grep hit or preserving raw rg formatting",
        },
        "rg_count_digest" => OperationIntent {
            intent: "distribution_counting",
            replacement_policy: "shadow_only",
            unsafe_to_replace_reason: "match text and line numbers are intentionally omitted",
            useful_when: "estimating where a pattern is concentrated",
            not_for: "understanding the matched code or proving exact occurrences",
        },
        "rg_json_digest" | "select_string_digest" => OperationIntent {
            intent: "search_output_digest",
            replacement_policy: "shadow_only",
            unsafe_to_replace_reason: "structured/raw match details can be lost or summarized",
            useful_when: "summarizing large search outputs for routing",
            not_for: "exact command output, JSON consumers, or copyable diagnostics",
        },
        "rg_files_compact" | "directory_listing_compact" => OperationIntent {
            intent: "repo_inventory",
            replacement_policy: "shadow_only",
            unsafe_to_replace_reason: "path lists are capped and sampled when large",
            useful_when: "orienting to repo layout or selecting likely directories",
            not_for: "exhaustive file inventory or scripts that consume the raw list",
        },
        "file_outline" | "file_outline_lab" | "file_excerpt_digest" | "read_file_slice" => {
            OperationIntent {
                intent: "read_orientation",
                replacement_policy: "explicit_tool_or_shadow_only",
                unsafe_to_replace_reason: "body content can be omitted",
                useful_when: "choosing where in a file to read next",
                not_for: "editing without reading exact source",
            }
        }
        "git_diffstat_compact" => OperationIntent {
            intent: "git_summary",
            replacement_policy: "direct_only_when_original_is_summary",
            unsafe_to_replace_reason: "safe only for stat-shaped git diff commands",
            useful_when: "checking change size and touched files",
            not_for: "reviewing changed code hunks",
        },
        "git_changed_files" | "git_name_status_compact" | "git_numstat_compact" => {
            OperationIntent {
                intent: "git_changed_path_summary",
                replacement_policy: "shadow_only",
                unsafe_to_replace_reason: "status/numstat output may not satisfy hunk review intent",
                useful_when: "finding which files changed and rough change shape",
                not_for: "reviewing exact diff content",
            }
        }
        "git_status_compact" | "git_worktree_summary" => OperationIntent {
            intent: "worktree_status",
            replacement_policy: "discard",
            unsafe_to_replace_reason: "raw status is already compact and summaries lose path/staging detail",
            useful_when: "lab-only comparison of whether status summaries are ever smaller",
            not_for: "direct replacement or shadow promotion",
        },
        "diff_hunk_summary" | "git_filtered_diff_digest" => OperationIntent {
            intent: "diff_orientation",
            replacement_policy: "needs_artifact",
            unsafe_to_replace_reason: "hunk content is lossy without artifact-backed continuation",
            useful_when: "triaging where a large diff changed",
            not_for: "code review or patch reconstruction",
        },
        "git_history_digest" => OperationIntent {
            intent: "history_orientation",
            replacement_policy: "shadow_only",
            unsafe_to_replace_reason: "commit bodies, ordering details, and full stats can be omitted",
            useful_when: "finding likely recent commits or touched files",
            not_for: "audit trails that need exact git log output",
        },
        "run_check_digest" => OperationIntent {
            intent: "check_diagnostics",
            replacement_policy: "needs_artifact",
            unsafe_to_replace_reason: "successful context and non-diagnostic output can be omitted",
            useful_when: "surfacing likely build/test failures quickly",
            not_for: "full build logs, flaky timing analysis, or copied compiler output",
        },
        "process_table_compact" => OperationIntent {
            intent: "runtime_orientation",
            replacement_policy: "shadow_only",
            unsafe_to_replace_reason: "process rows and columns are summarized",
            useful_when: "checking whether relevant processes exist",
            not_for: "exact PID/table automation without raw output",
        },
        "session_find" | "session_discovery_compact" => OperationIntent {
            intent: "session_discovery",
            replacement_policy: "shadow_only",
            unsafe_to_replace_reason: "session excerpts are filtered and capped",
            useful_when: "finding likely recent sessions to inspect",
            not_for: "recovering exact transcript content without opening the artifact",
        },
        "project_file_index" | "context_scout_map" | "first_moves" => OperationIntent {
            intent: "path_selection",
            replacement_policy: "shadow_or_prompt_scoped_advice",
            unsafe_to_replace_reason: "ranked paths are hints, not complete context",
            useful_when: "choosing high-value first reads before broad exploration",
            not_for: "answering without reading the selected files",
        },
        "repo_context_prior" => OperationIntent {
            intent: "path_selection",
            replacement_policy: "shadow_only",
            unsafe_to_replace_reason: "historical/repo priors are hints, not validation evidence",
            useful_when: "comparing first-read ranking strategies",
            not_for: "direct prompt injection without real-session shadow wins",
        },
        "scoped_instruction_shards" => OperationIntent {
            intent: "instruction_scope",
            replacement_policy: "prompt_scope_candidate",
            unsafe_to_replace_reason: "global instructions can be lost if shard routing is wrong",
            useful_when: "selecting task-relevant instruction subsets",
            not_for: "removing mandatory global policy text without a hard safety gate",
        },
        "conversation_research_distillate" => OperationIntent {
            intent: "research_distillate",
            replacement_policy: "needs_artifact",
            unsafe_to_replace_reason: "source conversation evidence is summarized",
            useful_when: "turning long prior work into a navigable brief",
            not_for: "quote-level transcript recovery",
        },
        "artifact_handle_digest" => OperationIntent {
            intent: "artifact_handle",
            replacement_policy: "needs_artifact",
            unsafe_to_replace_reason: "digest requires artifact-backed raw output continuation",
            useful_when: "keeping large logs available without inlining them",
            not_for: "standalone direct output replacement",
        },
        "raw_required_files" | "read_required_files" | "rg" => OperationIntent {
            intent: "baseline",
            replacement_policy: "not_a_reducer",
            unsafe_to_replace_reason: "baseline command used for comparison",
            useful_when: "measuring reducer quality",
            not_for: "promotion as a reducer",
        },
        _ => OperationIntent {
            intent: "unknown",
            replacement_policy: "shadow_only",
            unsafe_to_replace_reason: "operation intent has not been classified",
            useful_when: "collecting evidence before promotion",
            not_for: "direct replacement",
        },
    }
}

pub fn render_compact_path_list(operation: &str, paths: &BTreeSet<String>, limit: usize) -> String {
    let selected_paths = select_diverse_path_sample(paths, limit);
    let omitted = paths.len().saturating_sub(selected_paths.len());
    let mut extension_counts = BTreeMap::<String, usize>::new();
    let mut group_counts = BTreeMap::<String, usize>::new();
    for path in paths {
        let extension = Path::new(path)
            .extension()
            .and_then(|extension| extension.to_str())
            .filter(|extension| !extension.is_empty())
            .unwrap_or("(none)")
            .to_string();
        *extension_counts.entry(extension).or_default() += 1;
        *group_counts.entry(path_group(path)).or_default() += 1;
    }
    let mut lines = vec![
        operation.to_string(),
        format!("paths_total: {}", paths.len()),
    ];
    if !extension_counts.is_empty() {
        lines.push(format!("extensions: {}", render_counts(&extension_counts)));
    }
    if !group_counts.is_empty() {
        lines.push(format!(
            "top_dirs: {}",
            render_top_counts(&group_counts, 12)
        ));
    }
    lines.push(format!(
        "paths: {} shown, {omitted} omitted",
        selected_paths.len()
    ));
    if omitted > 0 {
        lines.push("fallback_required: true".to_string());
        lines.push("fallback_reason: max_paths".to_string());
    }
    lines.extend(selected_paths);
    lines.join("\n")
}

pub fn path_list_from_plain_lines(text: &str) -> BTreeSet<String> {
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && looks_like_output_path(line))
        .map(normalize_slashes)
        .collect()
}

pub fn path_set_from_reducer_output(text: &str) -> BTreeSet<String> {
    text.lines()
        .filter_map(|line| {
            let trimmed = line.trim();
            if should_skip_reducer_line(trimmed) {
                return None;
            }
            if let Some(path) = trimmed.strip_prefix("file: ") {
                return looks_like_output_path(path).then(|| normalize_slashes(path.trim()));
            }
            if let Some(path) = trimmed.strip_prefix("- ") {
                return looks_like_output_path(path).then(|| normalize_slashes(path.trim()));
            }
            if let Some((path, _)) = split_rg_line(trimmed) {
                return Some(path);
            }
            if let Some(path) = split_count_digest_line(trimmed) {
                return Some(path);
            }
            if looks_like_output_path(trimmed) {
                return Some(normalize_slashes(trimmed));
            }
            None
        })
        .collect()
}

pub fn looks_like_output_path(text: &str) -> bool {
    let normalized = normalize_slashes(text.trim());
    if normalized.is_empty() {
        return false;
    }
    if normalized.contains('/') {
        return is_candidate_file(&normalized);
    }
    important_repo_file(&normalized) || is_candidate_file(&normalized)
}

fn select_diverse_path_sample(paths: &BTreeSet<String>, limit: usize) -> Vec<String> {
    if limit == 0 {
        return Vec::new();
    }
    let mut selected = Vec::new();
    let mut selected_set = BTreeSet::new();
    for path in paths.iter().filter(|path| important_repo_file(path)) {
        selected.push(path.clone());
        selected_set.insert(path.clone());
        if selected.len() >= limit {
            return selected;
        }
    }

    let mut grouped = BTreeMap::<String, Vec<String>>::new();
    for path in paths {
        if selected_set.contains(path) {
            continue;
        }
        grouped
            .entry(path_group(path))
            .or_default()
            .push(path.clone());
    }
    let mut offsets = BTreeMap::<String, usize>::new();
    while selected.len() < limit {
        let mut advanced = false;
        for group in grouped.keys().cloned().collect::<Vec<_>>() {
            if selected.len() >= limit {
                break;
            }
            let offset = offsets.get(&group).copied().unwrap_or_default();
            let Some(path) = grouped.get(&group).and_then(|paths| paths.get(offset)) else {
                continue;
            };
            selected.push(path.clone());
            selected_set.insert(path.clone());
            offsets.insert(group, offset + 1);
            advanced = true;
        }
        if !advanced {
            break;
        }
    }
    selected
}

fn path_group(path: &str) -> String {
    let normalized = normalize_slashes(path);
    let parts = normalized.split('/').collect::<Vec<_>>();
    match parts.as_slice() {
        [] | [_] => "(root)".to_string(),
        [first, _] => (*first).to_string(),
        [first, second, ..] => format!("{first}/{second}"),
    }
}

fn render_top_counts(counts: &BTreeMap<String, usize>, limit: usize) -> String {
    let mut items = counts.iter().collect::<Vec<_>>();
    items.sort_by(|left, right| right.1.cmp(left.1).then_with(|| left.0.cmp(right.0)));
    let omitted = items.len().saturating_sub(limit);
    let mut parts = items
        .into_iter()
        .take(limit)
        .map(|(key, value)| format!("{key}={value}"))
        .collect::<Vec<_>>();
    if omitted > 0 {
        parts.push(format!("...+{omitted}"));
    }
    parts.join(", ")
}

fn render_counts(counts: &BTreeMap<String, usize>) -> String {
    counts
        .iter()
        .map(|(key, value)| format!("{key}={value}"))
        .collect::<Vec<_>>()
        .join(", ")
}

fn should_skip_reducer_line(trimmed: &str) -> bool {
    if trimmed.is_empty() {
        return true;
    }
    matches!(
        trimmed,
        "context_scout_map"
            | "diff_hunk_summary"
            | "directory_listing_compact"
            | "file_excerpt_digest"
            | "file_outline"
            | "file_outline_lab"
            | "git_changed_files"
            | "git_diffstat_compact"
            | "git_filtered_diff_digest"
            | "git_history_digest"
            | "git_name_status_compact"
            | "git_numstat_compact"
            | "process_table_compact"
            | "project_file_index"
            | "rg_count_digest"
            | "rg_file_set_digest"
            | "rg_files_compact"
            | "rg_json_digest"
            | "run_check_digest"
            | "search_text"
            | "select_string_digest"
    ) || [
        "changed_paths:",
        "commits:",
        "diff_headers:",
        "directories_detected:",
        "entries:",
        "entries_total:",
        "extensions:",
        "fallback_reason:",
        "fallback_required:",
        "files:",
        "hunk_headers:",
        "lines_total:",
        "matches:",
        "matches_total:",
        "pattern:",
        "paths:",
        "paths_total:",
        "process_names:",
        "rows:",
        "rows_total:",
        "status:",
        "top_dirs:",
    ]
    .iter()
    .any(|prefix| trimmed.starts_with(prefix))
}

fn split_rg_line(line: &str) -> Option<(String, (String, String))> {
    let (path, rest) = line.split_once(':')?;
    let (line_number, text) = rest.split_once(':')?;
    Some((
        normalize_slashes(path),
        (line_number.to_string(), text.to_string()),
    ))
}

fn split_count_digest_line(line: &str) -> Option<String> {
    let (path, count) = line.rsplit_once(':')?;
    if looks_like_output_path(path.trim()) && count.trim().parse::<usize>().is_ok() {
        Some(normalize_slashes(path.trim()))
    } else {
        None
    }
}

pub fn repo_label(repo: &Path) -> String {
    repo.file_name()
        .map(|name| name.to_string_lossy().to_string())
        .unwrap_or_else(|| normalize_slashes(repo.display().to_string()))
}

pub fn timestamp_label() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or_default();
    secs.to_string()
}

pub fn current_lab_root() -> anyhow::Result<PathBuf> {
    std::env::current_dir().context("failed to get current directory")
}
