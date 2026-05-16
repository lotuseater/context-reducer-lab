use crate::{
    approx_tokens, normalize_slashes, path_list_from_plain_lines, render_compact_path_list,
    truncate,
};
use anyhow::Context;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha1::{Digest, Sha1};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

const DEFAULT_MIN_REDUCE_CHARS: usize = 2_000;
const DEFAULT_PATH_LIST_THRESHOLD: usize = 12;
const DEFAULT_MIN_SAVED_TOKENS: usize = 128;
const DEFAULT_PRESERVE_RECENT_ITEMS: usize = 4;
const EXCERPT_CHARS: usize = 220;

#[derive(Debug, Clone)]
pub struct PromptReduceConfig {
    pub artifact_dir: PathBuf,
    pub min_reduce_chars: usize,
    pub path_list_threshold: usize,
    pub min_saved_tokens: usize,
    pub preserve_recent_items: usize,
}

impl PromptReduceConfig {
    pub fn new(artifact_dir: PathBuf) -> Self {
        Self {
            artifact_dir,
            min_reduce_chars: DEFAULT_MIN_REDUCE_CHARS,
            path_list_threshold: DEFAULT_PATH_LIST_THRESHOLD,
            min_saved_tokens: DEFAULT_MIN_SAVED_TOKENS,
            preserve_recent_items: DEFAULT_PRESERVE_RECENT_ITEMS,
        }
    }
}

pub fn estimate_serialized_text_tokens<T: Serialize>(value: &T) -> usize {
    let mut value = serde_json::to_value(value).unwrap_or(Value::Null);
    redact_input_image_urls_for_text_estimate(&mut value);
    serde_json::to_string(&value)
        .map(|text| approx_tokens(&text))
        .unwrap_or_default()
}

fn redact_input_image_urls_for_text_estimate(value: &mut Value) {
    match value {
        Value::Array(items) => {
            for item in items {
                redact_input_image_urls_for_text_estimate(item);
            }
        }
        Value::Object(map) => {
            if map.get("type").and_then(Value::as_str) == Some("input_image")
                && let Some(Value::String(image_url)) = map.get_mut("image_url")
            {
                *image_url = image_text_estimate_placeholder(image_url);
            }
            for value in map.values_mut() {
                redact_input_image_urls_for_text_estimate(value);
            }
        }
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => {}
    }
}

fn image_text_estimate_placeholder(image_url: &str) -> String {
    format!(
        "[image omitted from text-token estimate: {} chars]",
        image_url.chars().count()
    )
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct PromptPacket {
    pub case_id: String,
    pub items: Vec<PromptPacketItem>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct PromptPacketItem {
    pub id: String,
    pub source: String,
    #[serde(default)]
    pub text: String,
    #[serde(default)]
    pub text_lines: Vec<String>,
}

impl PromptPacketItem {
    pub fn merged_text(&self) -> String {
        if !self.text.is_empty() {
            self.text.clone()
        } else {
            self.text_lines.join("\n")
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct ReducedPromptPacket {
    pub case_id: String,
    pub items: Vec<ReducedPromptItem>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ReducedPromptItem {
    pub id: String,
    pub source: String,
    pub text: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct PromptReduceReport {
    pub schema: &'static str,
    pub case_id: String,
    pub item_count: usize,
    pub original_chars: usize,
    pub reduced_chars: usize,
    pub original_tokens: usize,
    pub reduced_tokens: usize,
    pub saved_tokens: isize,
    pub saved_percent: f64,
    pub artifacts: usize,
    pub forbidden_reductions: usize,
    pub reduced_packet_path: Option<String>,
    pub decisions: Vec<ReductionDecision>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ReductionDecision {
    pub item_id: String,
    pub source: String,
    pub action: ReductionAction,
    pub reason: String,
    pub original_chars: usize,
    pub reduced_chars: usize,
    pub original_tokens: usize,
    pub reduced_tokens: usize,
    pub saved_tokens: isize,
    pub sha1: String,
    pub artifact_path: Option<String>,
    pub note: String,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ReductionAction {
    Preserved,
    Reduced,
    Omitted,
}

#[derive(Debug, Clone)]
struct CandidateReduction {
    reason: &'static str,
    digest: String,
    disposition: CandidateDisposition,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
enum CandidateDisposition {
    ArtifactReplacement,
    OmitFromPrompt,
}

pub fn reduce_prompt_packet(
    packet: &PromptPacket,
    config: &PromptReduceConfig,
) -> anyhow::Result<(ReducedPromptPacket, PromptReduceReport)> {
    fs::create_dir_all(&config.artifact_dir)
        .with_context(|| format!("failed to create {}", config.artifact_dir.display()))?;

    let mut seen_hashes = HashMap::<String, String>::new();
    let mut reduced_items = Vec::with_capacity(packet.items.len());
    let mut decisions = Vec::with_capacity(packet.items.len());
    let mut artifact_count = 0usize;

    let recent_item_start = packet
        .items
        .len()
        .saturating_sub(config.preserve_recent_items);
    for (index, item) in packet.items.iter().enumerate() {
        let original = item.merged_text();
        let sha1 = sha1_hex(&original);
        let original_chars = original.chars().count();
        let original_tokens = approx_tokens(&original);

        let exact_preserve_reason = exact_preserve_reason(&item.source, &original);
        let recent_prompt_item = index >= recent_item_start;
        let candidate = classify_candidate(
            &item.source,
            &original,
            config,
            &seen_hashes,
            exact_preserve_reason,
            recent_prompt_item,
        );

        let (action, reason, replacement, artifact_path, note, include_in_prompt) =
            if recent_prompt_item && candidate.is_none() {
                (
                    ReductionAction::Preserved,
                    "recent_prompt_item".to_string(),
                    original.clone(),
                    None,
                    "kept inline so the next model step can use fresh context".to_string(),
                    true,
                )
            } else if let Some(preserve_reason) =
                exact_preserve_reason.filter(|_| candidate.is_none())
            {
                (
                    ReductionAction::Preserved,
                    preserve_reason.to_string(),
                    original.clone(),
                    None,
                    "exact evidence must remain inline".to_string(),
                    true,
                )
            } else if let Some(candidate) = candidate {
                let artifact_path = artifact_path_for(
                    &config.artifact_dir,
                    &packet.case_id,
                    index,
                    candidate.reason,
                    &sha1,
                );
                if candidate.disposition == CandidateDisposition::OmitFromPrompt {
                    write_artifact(&artifact_path, &original)?;
                    artifact_count += 1;
                    (
                        ReductionAction::Omitted,
                        candidate.reason.to_string(),
                        String::new(),
                        Some(artifact_path),
                        format!(
                            "single-use prompt omitted after immediate-use window; {}",
                            candidate
                                .digest
                                .lines()
                                .next()
                                .unwrap_or("single-use digest")
                        ),
                        false,
                    )
                } else {
                    let replacement = render_replacement(
                        candidate.reason,
                        &candidate.digest,
                        &artifact_path,
                        original_chars,
                        original_tokens,
                        &sha1,
                    );
                    let replacement_tokens = approx_tokens(&replacement);
                    let saved_tokens = original_tokens.saturating_sub(replacement_tokens);
                    if saved_tokens < config.min_saved_tokens {
                        (
                            ReductionAction::Preserved,
                            "below_min_saved_tokens".to_string(),
                            original.clone(),
                            None,
                            format!("candidate saved {saved_tokens} tokens"),
                            true,
                        )
                    } else {
                        write_artifact(&artifact_path, &original)?;
                        artifact_count += 1;
                        (
                            ReductionAction::Reduced,
                            candidate.reason.to_string(),
                            replacement,
                            Some(artifact_path),
                            "artifact-backed prompt replacement".to_string(),
                            true,
                        )
                    }
                }
            } else {
                (
                    ReductionAction::Preserved,
                    "unclassified_or_small".to_string(),
                    original.clone(),
                    None,
                    "no conservative classifier matched".to_string(),
                    true,
                )
            };

        seen_hashes.insert(sha1.clone(), item.id.clone());

        let reduced_chars = replacement.chars().count();
        let reduced_tokens = approx_tokens(&replacement);
        decisions.push(ReductionDecision {
            item_id: item.id.clone(),
            source: item.source.clone(),
            action,
            reason,
            original_chars,
            reduced_chars,
            original_tokens,
            reduced_tokens,
            saved_tokens: original_tokens as isize - reduced_tokens as isize,
            sha1,
            artifact_path: artifact_path.map(|path| path.display().to_string()),
            note,
        });
        if include_in_prompt {
            reduced_items.push(ReducedPromptItem {
                id: item.id.clone(),
                source: item.source.clone(),
                text: replacement,
            });
        }
    }

    let reduced_packet = ReducedPromptPacket {
        case_id: packet.case_id.clone(),
        items: reduced_items,
    };
    let original_chars = packet
        .items
        .iter()
        .map(|item| item.merged_text().chars().count())
        .sum();
    let reduced_chars = reduced_packet
        .items
        .iter()
        .map(|item| item.text.chars().count())
        .sum();
    let original_tokens = packet
        .items
        .iter()
        .map(|item| approx_tokens(&item.merged_text()))
        .sum::<usize>();
    let reduced_tokens = reduced_packet
        .items
        .iter()
        .map(|item| approx_tokens(&item.text))
        .sum::<usize>();
    let saved_tokens = original_tokens as isize - reduced_tokens as isize;
    let saved_percent = if original_tokens == 0 {
        0.0
    } else {
        saved_tokens.max(0) as f64 * 100.0 / original_tokens as f64
    };
    let forbidden_reductions = decisions
        .iter()
        .filter(|decision| {
            decision.action != ReductionAction::Preserved
                && matches!(
                    decision.reason.as_str(),
                    "patch_output"
                        | "diff_hunk"
                        | "compiler_diagnostic"
                        | "active_process"
                        | "source_read"
                )
        })
        .count();

    let report = PromptReduceReport {
        schema: "prompt_reduce_lab_v1",
        case_id: packet.case_id.clone(),
        item_count: packet.items.len(),
        original_chars,
        reduced_chars,
        original_tokens,
        reduced_tokens,
        saved_tokens,
        saved_percent,
        artifacts: artifact_count,
        forbidden_reductions,
        reduced_packet_path: None,
        decisions,
    };
    Ok((reduced_packet, report))
}

pub fn write_reduced_packet(
    artifact_dir: &Path,
    packet: &ReducedPromptPacket,
) -> anyhow::Result<PathBuf> {
    fs::create_dir_all(artifact_dir)
        .with_context(|| format!("failed to create {}", artifact_dir.display()))?;
    let path = artifact_dir.join(format!(
        "{}-reduced-packet.json",
        safe_label(&packet.case_id)
    ));
    let json = serde_json::to_string_pretty(packet)?;
    fs::write(&path, json).with_context(|| format!("failed to write {}", path.display()))?;
    Ok(path)
}

pub fn load_fixture_packets(path: &Path) -> anyhow::Result<Vec<PromptPacket>> {
    let text =
        fs::read_to_string(path).with_context(|| format!("failed to read {}", path.display()))?;
    serde_json::from_str(&text).with_context(|| format!("failed to parse {}", path.display()))
}

pub fn prompt_packets_from_session(path: &Path) -> anyhow::Result<Option<PromptPacket>> {
    let text =
        fs::read_to_string(path).with_context(|| format!("failed to read {}", path.display()))?;
    let mut pending_calls = HashMap::<String, String>::new();
    let mut items = Vec::new();
    for (line_index, line) in text.lines().enumerate() {
        let Ok(value) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        if value.get("type").and_then(Value::as_str) != Some("response_item") {
            continue;
        }
        let Some(payload) = value.get("payload") else {
            continue;
        };
        match payload.get("type").and_then(Value::as_str) {
            Some("message") => {
                if let Some(text) = message_text(payload) {
                    if text.chars().count() >= 500 {
                        let role = payload
                            .get("role")
                            .and_then(Value::as_str)
                            .unwrap_or("message");
                        items.push(PromptPacketItem {
                            id: format!("line-{line_index}-{role}"),
                            source: format!("message:{role}"),
                            text,
                            text_lines: Vec::new(),
                        });
                    }
                }
            }
            Some("function_call") => {
                if let Some(call_id) = payload.get("call_id").and_then(Value::as_str) {
                    let name = payload
                        .get("name")
                        .and_then(Value::as_str)
                        .unwrap_or("tool");
                    let source = if name == "shell_command" {
                        shell_command_from_arguments(payload)
                            .map(|command| format!("shell_output:{}", truncate(&command, 180)))
                            .unwrap_or_else(|| "shell_output".to_string())
                    } else {
                        format!("tool_output:{name}")
                    };
                    pending_calls.insert(call_id.to_string(), source);
                }
            }
            Some("function_call_output") => {
                let Some(output) = function_output_text(payload) else {
                    continue;
                };
                if output.chars().count() < 500 {
                    continue;
                }
                let source = payload
                    .get("call_id")
                    .and_then(Value::as_str)
                    .and_then(|call_id| pending_calls.remove(call_id))
                    .unwrap_or_else(|| "tool_output".to_string());
                items.push(PromptPacketItem {
                    id: format!("line-{line_index}-tool-output"),
                    source,
                    text: output,
                    text_lines: Vec::new(),
                });
            }
            _ => {}
        }
    }
    if items.is_empty() {
        Ok(None)
    } else {
        let label = path
            .file_stem()
            .and_then(|stem| stem.to_str())
            .unwrap_or("session");
        Ok(Some(PromptPacket {
            case_id: format!("session-{label}"),
            items,
        }))
    }
}

pub fn recent_session_files(root: &Path, max_sessions: usize) -> anyhow::Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    collect_jsonl_files(root, &mut files)?;
    files.sort_by_key(|path| {
        fs::metadata(path)
            .and_then(|metadata| metadata.modified())
            .unwrap_or(std::time::SystemTime::UNIX_EPOCH)
    });
    files.reverse();
    files.truncate(max_sessions);
    Ok(files)
}

pub fn markdown_report(reports: &[PromptReduceReport], artifact_dir: &Path) -> String {
    let total_original = reports
        .iter()
        .map(|report| report.original_tokens)
        .sum::<usize>();
    let total_reduced = reports
        .iter()
        .map(|report| report.reduced_tokens)
        .sum::<usize>();
    let total_saved = total_original as isize - total_reduced as isize;
    let total_percent = if total_original == 0 {
        0.0
    } else {
        total_saved.max(0) as f64 * 100.0 / total_original as f64
    };
    let mut reason_counts = BTreeMap::<String, usize>::new();
    for report in reports {
        for decision in &report.decisions {
            if decision.action != ReductionAction::Preserved {
                *reason_counts.entry(decision.reason.clone()).or_default() += 1;
            }
        }
    }

    let mut lines = vec![
        "# Prompt Reduce Lab".to_string(),
        String::new(),
        format!("- cases: {}", reports.len()),
        format!("- artifact dir: `{}`", artifact_dir.display()),
        format!("- original tokens: {total_original}"),
        format!("- reduced tokens: {total_reduced}"),
        format!("- saved tokens: {total_saved} ({total_percent:.1}%)"),
        format!(
            "- forbidden reductions: {}",
            reports
                .iter()
                .map(|report| report.forbidden_reductions)
                .sum::<usize>()
        ),
        format!(
            "- artifacts: {}",
            reports.iter().map(|report| report.artifacts).sum::<usize>()
        ),
        String::new(),
        "## Changed Reasons".to_string(),
        String::new(),
    ];
    if reason_counts.is_empty() {
        lines.push("- none".to_string());
    } else {
        for (reason, count) in reason_counts {
            lines.push(format!("- `{reason}`: {count}"));
        }
    }
    lines.extend([
        String::new(),
        "## Cases".to_string(),
        String::new(),
        "| case | items | saved tokens | saved % | artifacts | forbidden | reduced packet |"
            .to_string(),
        "| --- | ---: | ---: | ---: | ---: | ---: | --- |".to_string(),
    ]);
    for report in reports {
        lines.push(format!(
            "| `{}` | {} | {} | {:.1} | {} | {} | {} |",
            report.case_id,
            report.item_count,
            report.saved_tokens,
            report.saved_percent,
            report.artifacts,
            report.forbidden_reductions,
            report
                .reduced_packet_path
                .as_deref()
                .map(|path| format!("`{path}`"))
                .unwrap_or_else(|| "-".to_string())
        ));
    }
    lines.join("\n")
}

fn classify_candidate(
    source: &str,
    text: &str,
    config: &PromptReduceConfig,
    seen_hashes: &HashMap<String, String>,
    exact_preserve_reason: Option<&'static str>,
    recent_prompt_item: bool,
) -> Option<CandidateReduction> {
    let sha1 = sha1_hex(text);
    if let Some(first_item) = seen_hashes.get(&sha1) {
        return Some(CandidateReduction {
            reason: "duplicate_block",
            digest: format!("Exact duplicate of earlier prompt item `{first_item}`."),
            disposition: CandidateDisposition::ArtifactReplacement,
        });
    }

    let char_count = text.chars().count();
    let old_source_read_candidate =
        exact_preserve_reason == Some("source_read") && char_count >= config.min_reduce_chars / 2;
    if recent_prompt_item {
        if exact_preserve_reason.is_none()
            && let Some(candidate) = recent_tool_output_candidate(source, text, config)
        {
            return Some(candidate);
        }
        return None;
    }

    if exact_preserve_reason.is_none()
        && let Some(candidate) = single_use_prompt_candidate(source, text)
    {
        return Some(candidate);
    }

    if char_count < config.min_reduce_chars
        && (char_count < config.min_reduce_chars / 2
            || (exact_preserve_reason.is_some() && !old_source_read_candidate)
            || !(is_medium_sized_message_reduction_candidate(text)
                || is_medium_sized_tool_output_reduction_candidate(source, text, config)
                || old_source_read_candidate))
    {
        return None;
    }

    if exact_preserve_reason == Some("source_read") {
        if let Some(digest) = build_status_digest(text) {
            return Some(CandidateReduction {
                reason: "build_status_digest",
                digest,
                disposition: CandidateDisposition::ArtifactReplacement,
            });
        }
        if let Some(digest) = search_result_digest(source, text, config.path_list_threshold) {
            return Some(CandidateReduction {
                reason: "search_result_digest",
                digest,
                disposition: CandidateDisposition::ArtifactReplacement,
            });
        }
        return Some(CandidateReduction {
            reason: "source_read_digest",
            digest: source_read_digest(source, text),
            disposition: CandidateDisposition::ArtifactReplacement,
        });
    }

    if exact_preserve_reason == Some("diff_hunk") {
        return Some(CandidateReduction {
            reason: "diff_hunk_digest",
            digest: diff_hunk_digest(text),
            disposition: CandidateDisposition::ArtifactReplacement,
        });
    }

    if exact_preserve_reason == Some("compiler_diagnostic") {
        return Some(CandidateReduction {
            reason: "compiler_diagnostic_digest",
            digest: compiler_diagnostic_digest(text),
            disposition: CandidateDisposition::ArtifactReplacement,
        });
    }

    if exact_preserve_reason.is_some() {
        return None;
    }

    if is_self_review_anchor(text) {
        return Some(CandidateReduction {
            reason: "self_review_inventory",
            digest: self_review_digest(text),
            disposition: CandidateDisposition::ArtifactReplacement,
        });
    }

    if is_plan_review_prompt(text) {
        return Some(CandidateReduction {
            reason: "plan_review_prompt",
            digest: plan_review_digest(text),
            disposition: CandidateDisposition::ArtifactReplacement,
        });
    }

    if is_completed_plan_checkpoint(text) {
        return Some(CandidateReduction {
            reason: "completed_plan_checkpoint",
            digest: completed_plan_checkpoint_digest(text),
            disposition: CandidateDisposition::ArtifactReplacement,
        });
    }

    if is_proposed_plan_message(text) {
        return Some(CandidateReduction {
            reason: "proposed_plan_digest",
            digest: proposed_plan_digest(text),
            disposition: CandidateDisposition::ArtifactReplacement,
        });
    }

    if is_review_result_message(text) {
        return Some(CandidateReduction {
            reason: "review_result_digest",
            digest: review_result_digest(text),
            disposition: CandidateDisposition::ArtifactReplacement,
        });
    }

    if is_subagent_notification_message(text) {
        return Some(CandidateReduction {
            reason: "subagent_notification_digest",
            digest: subagent_notification_digest(text),
            disposition: CandidateDisposition::ArtifactReplacement,
        });
    }

    if is_assistant_findings_message(text) {
        return Some(CandidateReduction {
            reason: "assistant_findings_digest",
            digest: assistant_findings_digest(text),
            disposition: CandidateDisposition::ArtifactReplacement,
        });
    }

    if is_context_pack_message(text) {
        return Some(CandidateReduction {
            reason: "context_pack_digest",
            digest: context_pack_digest(text),
            disposition: CandidateDisposition::ArtifactReplacement,
        });
    }

    if let Some(digest) = build_status_digest(text) {
        return Some(CandidateReduction {
            reason: "build_status_digest",
            digest,
            disposition: CandidateDisposition::ArtifactReplacement,
        });
    }

    if let Some(digest) = search_result_digest(source, text, config.path_list_threshold) {
        return Some(CandidateReduction {
            reason: "search_result_digest",
            digest,
            disposition: CandidateDisposition::ArtifactReplacement,
        });
    }

    let path_set = inventory_paths(text);
    if path_set.len() >= config.path_list_threshold {
        return Some(CandidateReduction {
            reason: "path_inventory",
            digest: render_compact_path_list("path_inventory_digest", &path_set, 24),
            disposition: CandidateDisposition::ArtifactReplacement,
        });
    }

    if let Some(digest) = json_digest(text) {
        return Some(CandidateReduction {
            reason: "json_digest",
            digest,
            disposition: CandidateDisposition::ArtifactReplacement,
        });
    }

    if command_log_candidate(source, text) {
        return Some(CandidateReduction {
            reason: "command_log_digest",
            digest: command_log_digest(text),
            disposition: CandidateDisposition::ArtifactReplacement,
        });
    }

    None
}

fn recent_tool_output_candidate(
    source: &str,
    text: &str,
    config: &PromptReduceConfig,
) -> Option<CandidateReduction> {
    let lower_source = source.to_ascii_lowercase();
    if !(lower_source.starts_with("shell_output:")
        || lower_source.starts_with("tool_output:")
        || lower_source.contains("build_status"))
    {
        return None;
    }

    if let Some(digest) = build_status_digest(text) {
        return Some(CandidateReduction {
            reason: "recent_build_status_digest",
            digest,
            disposition: CandidateDisposition::ArtifactReplacement,
        });
    }

    if let Some(digest) = search_result_digest(source, text, config.path_list_threshold) {
        return Some(CandidateReduction {
            reason: "recent_search_result_digest",
            digest,
            disposition: CandidateDisposition::ArtifactReplacement,
        });
    }

    let path_set = inventory_paths(text);
    if path_set.len() >= config.path_list_threshold {
        return Some(CandidateReduction {
            reason: "recent_path_inventory",
            digest: render_compact_path_list("path_inventory_digest", &path_set, 24),
            disposition: CandidateDisposition::ArtifactReplacement,
        });
    }

    if let Some(digest) = json_digest(text) {
        return Some(CandidateReduction {
            reason: "recent_json_digest",
            digest,
            disposition: CandidateDisposition::ArtifactReplacement,
        });
    }

    if command_log_candidate(source, text) {
        return Some(CandidateReduction {
            reason: "recent_command_log_digest",
            digest: command_log_digest(text),
            disposition: CandidateDisposition::ArtifactReplacement,
        });
    }

    None
}

fn render_replacement(
    reason: &str,
    digest: &str,
    artifact_path: &Path,
    original_chars: usize,
    original_tokens: usize,
    sha1: &str,
) -> String {
    format!(
        "[prompt reduction: {reason}]\noriginal_chars: {original_chars}\noriginal_tokens_estimate: {original_tokens}\nsha1: {sha1}\nartifact: `{}`\nrecovery: read artifact before using exact lines.\n\n{digest}",
        artifact_path.display()
    )
}

fn artifact_path_for(
    artifact_dir: &Path,
    case_id: &str,
    index: usize,
    reason: &str,
    sha1: &str,
) -> PathBuf {
    artifact_dir.join(format!(
        "{}-{index:04}-{reason}-{}.txt",
        safe_label(case_id),
        &sha1[..12]
    ))
}

fn write_artifact(path: &Path, text: &str) -> anyhow::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("failed to create {}", parent.display()))?;
    }
    fs::write(&path, text).with_context(|| format!("failed to write {}", path.display()))?;
    Ok(())
}

fn safe_label(label: &str) -> String {
    label
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() || ch == '-' || ch == '_' {
                ch
            } else {
                '-'
            }
        })
        .collect::<String>()
        .trim_matches('-')
        .to_string()
}

fn sha1_hex(text: &str) -> String {
    let digest = Sha1::digest(text.as_bytes());
    let mut hex = String::with_capacity(40);
    for byte in digest {
        let _ = write!(&mut hex, "{byte:02x}");
    }
    hex
}

fn exact_preserve_reason(source: &str, text: &str) -> Option<&'static str> {
    let lower_source = source.to_ascii_lowercase();
    let lower = text.to_ascii_lowercase();
    if is_durable_instruction_message(source, text) {
        return Some("durable_instruction");
    }
    if lower_source.contains("apply_patch")
        || ((lower.contains("*** begin patch") || lower.contains("*** end patch"))
            && !lower_source.starts_with("shell_output:")
            && !lower_source.contains("get-content")
            && !lower_source.contains("select-object -skip"))
    {
        return Some("patch_output");
    }
    if text.contains("diff --git ") || text.lines().any(|line| line.starts_with("@@ ")) {
        return Some("diff_hunk");
    }
    if lower.contains("error[e")
        || lower.contains("traceback (most recent call last)")
        || lower.contains("panic at ")
    {
        return Some("compiler_diagnostic");
    }
    if lower.contains("process running with session id")
        || lower.contains("background process started")
    {
        return Some("active_process");
    }
    if lower_source.contains("get-content")
        || lower_source.contains("select-object -skip")
        || lower_source.contains(" cat ")
        || lower_source.starts_with("shell_output:cat ")
        || lower_source.contains(" sed ")
        || lower_source.contains(" nl ")
    {
        return Some("source_read");
    }
    None
}

fn is_durable_instruction_message(source: &str, text: &str) -> bool {
    let lower_source = source.to_ascii_lowercase();
    if !(lower_source.starts_with("message:developer")
        || lower_source.starts_with("message:system"))
    {
        return false;
    }
    looks_like_durable_instruction_block(text)
}

fn looks_like_durable_instruction_block(text: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    lower.contains("<skills_instructions>")
        || lower.contains("# agents.md instructions")
        || lower.contains("<instructions>")
        || lower.contains("</instructions>")
        || (lower.contains("## skills") && lower.contains("skill"))
        || (lower.contains("continuation rule") && lower.contains("working with the user"))
        || (lower.contains("you are codex") && lower.contains("editing constraints"))
}

fn is_self_review_anchor(text: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    lower.contains("automatic self-review")
        && (lower.contains("dirty tracked files")
            || lower.contains("dirty-at-anchor")
            || lower.contains("exact diff commands")
            || lower.contains("compact work notes")
            || lower.contains("git status --short")
            || lower.contains("just-completed work slice"))
}

fn single_use_prompt_candidate(source: &str, text: &str) -> Option<CandidateReduction> {
    if is_self_review_anchor(text) {
        return Some(CandidateReduction {
            reason: "single_use_self_review_prompt",
            digest: self_review_digest(text),
            disposition: CandidateDisposition::OmitFromPrompt,
        });
    }

    if is_plan_review_prompt(text) {
        return Some(CandidateReduction {
            reason: "single_use_plan_review_prompt",
            digest: plan_review_digest(text),
            disposition: CandidateDisposition::OmitFromPrompt,
        });
    }

    if is_completed_plan_checkpoint(text) {
        return Some(CandidateReduction {
            reason: "single_use_completed_plan_checkpoint",
            digest: completed_plan_checkpoint_digest(text),
            disposition: CandidateDisposition::OmitFromPrompt,
        });
    }

    if is_proposed_plan_message(text) {
        return Some(CandidateReduction {
            reason: "single_use_proposed_plan",
            digest: proposed_plan_digest(text),
            disposition: CandidateDisposition::OmitFromPrompt,
        });
    }

    if is_prompt_reduction_status_notice(source, text) {
        return Some(CandidateReduction {
            reason: "single_use_prompt_reduction_notice",
            digest: prompt_reduction_status_digest(text),
            disposition: CandidateDisposition::OmitFromPrompt,
        });
    }

    None
}

fn is_prompt_reduction_status_notice(source: &str, text: &str) -> bool {
    let lower_source = source.to_ascii_lowercase();
    let lower = text.trim_start().to_ascii_lowercase();
    (lower_source.contains("message:assistant") || lower_source.contains("client_event"))
        && (lower.starts_with("prompt reduction")
            || lower.starts_with("prompt reduced")
            || lower.starts_with("prompt reducer"))
        && lower.contains('%')
        && (lower.contains("saved") || lower.contains("reduced"))
}

fn prompt_reduction_status_digest(text: &str) -> String {
    format!(
        "prompt_reduction_status_digest\nlines_total: {}\nexcerpt:\n{}",
        text.lines().count(),
        excerpt(text)
    )
}

fn self_review_digest(text: &str) -> String {
    let lower = text.to_ascii_lowercase();
    let inventory_paths = inventory_paths(text);
    let diff_commands = lower.matches("git diff").count();
    let no_index_commands = lower.matches("git diff --no-index").count();
    let sections = [
        "dirty tracked files",
        "staged files",
        "untracked files",
        "changed files since anchor",
        "exact diff commands",
    ]
    .iter()
    .filter(|section| lower.contains(**section))
    .copied()
    .collect::<Vec<_>>();
    format!(
        "self_review_inventory_digest\nsections: {}\npaths_total: {}\ndiff_commands: {}\nno_index_diff_commands: {}\nexcerpt:\n{}",
        if sections.is_empty() {
            "(none)".to_string()
        } else {
            sections.join(", ")
        },
        inventory_paths.len(),
        diff_commands,
        no_index_commands,
        excerpt(text)
    )
}

fn is_plan_review_prompt(text: &str) -> bool {
    let lower = text.trim_start().to_ascii_lowercase();
    lower.starts_with("self-review the plan below before implementation.")
        && lower.contains("current plan:")
}

fn plan_review_digest(text: &str) -> String {
    let title = first_heading_after_marker(text, "Current plan:").unwrap_or("(unknown)");
    let sections = markdown_headings(text, 12);
    format!(
        "plan_review_prompt_digest\ncurrent_plan_title: {}\nsections: {}\nlines_total: {}\nexcerpt:\n{}",
        title,
        if sections.is_empty() {
            "(none)".to_string()
        } else {
            sections.join(" | ")
        },
        text.lines().count(),
        excerpt(text)
    )
}

fn is_completed_plan_checkpoint(text: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    lower.contains("the current plan appears complete")
        && lower.contains("completed plan:")
        && lower.contains("review the completed work")
}

fn completed_plan_checkpoint_digest(text: &str) -> String {
    let completed_items = text
        .lines()
        .filter(|line| {
            let trimmed = line.trim_start();
            trimmed.starts_with("- completed:") || trimmed.starts_with("completed:")
        })
        .take(16)
        .map(|line| truncate(line.trim(), 180))
        .collect::<Vec<_>>();
    format!(
        "completed_plan_checkpoint_digest\ncompleted_items: {}\nlines_total: {}\nexcerpt:\n{}",
        if completed_items.is_empty() {
            "(none)".to_string()
        } else {
            completed_items.join(" | ")
        },
        text.lines().count(),
        excerpt(text)
    )
}

fn is_proposed_plan_message(text: &str) -> bool {
    text.contains("<proposed_plan>") && text.contains("</proposed_plan>")
}

fn proposed_plan_digest(text: &str) -> String {
    let title = first_markdown_heading(text).unwrap_or("(unknown)");
    let sections = markdown_headings(text, 14);
    format!(
        "proposed_plan_digest\ntitle: {}\nsections: {}\nlines_total: {}\nexcerpt:\n{}",
        title,
        if sections.is_empty() {
            "(none)".to_string()
        } else {
            sections.join(" | ")
        },
        text.lines().count(),
        excerpt(text)
    )
}

fn is_medium_sized_message_reduction_candidate(text: &str) -> bool {
    is_self_review_anchor(text)
        || is_plan_review_prompt(text)
        || is_completed_plan_checkpoint(text)
        || is_proposed_plan_message(text)
        || is_review_result_message(text)
        || is_subagent_notification_message(text)
        || is_assistant_findings_message(text)
}

fn is_medium_sized_tool_output_reduction_candidate(
    source: &str,
    text: &str,
    config: &PromptReduceConfig,
) -> bool {
    let lower_source = source.to_ascii_lowercase();
    if !(lower_source.starts_with("shell_output:") || lower_source.starts_with("tool_output:")) {
        return false;
    }

    build_status_digest(text).is_some()
        || search_result_digest(source, text, config.path_list_threshold).is_some()
        || inventory_paths(text).len() >= config.path_list_threshold
        || json_digest(text).is_some()
        || command_log_candidate(source, text)
}

fn is_review_result_message(text: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    lower.contains("<user_action>")
        && lower.contains("<action>review</action>")
        && lower.contains("<results>")
}

fn review_result_digest(text: &str) -> String {
    let comments = text
        .lines()
        .filter(|line| line.trim_start().starts_with("- [P"))
        .take(12)
        .map(|line| truncate(line.trim(), 220))
        .collect::<Vec<_>>();
    format!(
        "review_result_digest\ncomments_total: {}\ncomments: {}\nlines_total: {}\nexcerpt:\n{}",
        text.lines()
            .filter(|line| line.trim_start().starts_with("- [P"))
            .count(),
        if comments.is_empty() {
            "(none)".to_string()
        } else {
            comments.join(" | ")
        },
        text.lines().count(),
        excerpt(text)
    )
}

fn is_subagent_notification_message(text: &str) -> bool {
    text.contains("<subagent_notification>")
        || (text.contains("\"agent_path\"") && text.contains("\"status\""))
}

fn subagent_notification_digest(text: &str) -> String {
    let parsed = serde_json::from_str::<Value>(text).ok();
    let agent_path = parsed
        .as_ref()
        .and_then(|value| {
            value
                .get("author")
                .or_else(|| value.pointer("/content/agent_path"))
        })
        .and_then(Value::as_str)
        .unwrap_or("(unknown)");
    let content = parsed
        .as_ref()
        .and_then(|value| value.get("content"))
        .and_then(Value::as_str)
        .unwrap_or(text);
    let status = if content.contains("\"completed\"") || content.contains("completed") {
        "completed"
    } else if content.contains("\"failed\"") || content.contains("failed") {
        "failed"
    } else {
        "unknown"
    };
    format!(
        "subagent_notification_digest\nagent: {}\nstatus: {}\nlines_total: {}\nexcerpt:\n{}",
        truncate(agent_path, 220),
        status,
        text.lines().count(),
        excerpt(content)
    )
}

fn is_assistant_findings_message(text: &str) -> bool {
    let trimmed = text.trim_start();
    trimmed.starts_with("**Findings**")
        || (trimmed.starts_with("Findings") && text.contains("**Source Handoff**"))
        || (text.contains("**Findings**") && text.contains("**Source Handoff**"))
}

fn assistant_findings_digest(text: &str) -> String {
    let findings = text
        .lines()
        .filter(|line| line.trim_start().starts_with("- "))
        .take(12)
        .map(|line| truncate(line.trim(), 220))
        .collect::<Vec<_>>();
    let headings = markdown_headings(text, 10);
    format!(
        "assistant_findings_digest\nheadings: {}\nbullets_sample: {}\nlines_total: {}\nexcerpt:\n{}",
        if headings.is_empty() {
            "(none)".to_string()
        } else {
            headings.join(" | ")
        },
        if findings.is_empty() {
            "(none)".to_string()
        } else {
            findings.join(" | ")
        },
        text.lines().count(),
        excerpt(text)
    )
}

fn is_context_pack_message(text: &str) -> bool {
    let trimmed = text.trim_start();
    trimmed.starts_with("<context_pack") && trimmed.contains("</context_pack>")
}

fn context_pack_digest(text: &str) -> String {
    let first_line = text.lines().next().unwrap_or("<context_pack>");
    let path_set = inventory_paths(text);
    let candidates = text
        .lines()
        .map(str::trim)
        .filter(|line| line.starts_with("- "))
        .take(16)
        .map(|line| truncate(line, 220))
        .collect::<Vec<_>>();
    format!(
        "context_pack_digest\nheader: {}\npaths_total: {}\ncandidates_sample: {}\nlines_total: {}\nexcerpt:\n{}",
        truncate(first_line.trim(), 220),
        path_set.len(),
        if candidates.is_empty() {
            "(none)".to_string()
        } else {
            candidates.join(" | ")
        },
        text.lines().count(),
        excerpt(text)
    )
}

fn first_heading_after_marker<'a>(text: &'a str, marker: &str) -> Option<&'a str> {
    let mut after_marker = false;
    for line in text.lines() {
        if after_marker {
            let trimmed = line.trim();
            if trimmed.starts_with('#') {
                return Some(trimmed.trim_start_matches('#').trim());
            }
        } else if line.trim().eq_ignore_ascii_case(marker) {
            after_marker = true;
        }
    }
    None
}

fn first_markdown_heading(text: &str) -> Option<&str> {
    text.lines()
        .map(str::trim)
        .find(|line| line.starts_with('#'))
        .map(|line| line.trim_start_matches('#').trim())
        .filter(|line| !line.is_empty())
}

fn markdown_headings(text: &str, limit: usize) -> Vec<String> {
    text.lines()
        .map(str::trim)
        .filter(|line| line.starts_with('#'))
        .map(|line| line.trim_start_matches('#').trim().to_string())
        .filter(|line| !line.is_empty())
        .take(limit)
        .collect()
}

fn inventory_paths(text: &str) -> BTreeSet<String> {
    let mut paths = path_list_from_plain_lines(text);
    for line in text.lines() {
        for token in line.split([',', ';']) {
            for part in token.split(" -> ") {
                for candidate in part.split(" | ") {
                    let cleaned = clean_path_candidate(candidate);
                    if looks_like_inventory_path(&cleaned) {
                        paths.insert(normalize_slashes(cleaned));
                    }
                }
            }
        }
    }
    paths
}

fn clean_path_candidate(text: &str) -> String {
    text.trim()
        .trim_matches('`')
        .trim_matches('"')
        .trim_matches('\'')
        .trim_start_matches("- ")
        .trim_start_matches("* ")
        .trim_start_matches("?? ")
        .trim_start_matches("M ")
        .trim_start_matches("D ")
        .trim_start_matches("A ")
        .trim_start_matches("R ")
        .trim()
        .to_string()
}

fn looks_like_inventory_path(text: &str) -> bool {
    let normalized = normalize_slashes(text);
    if normalized.len() < 5 || normalized.contains(' ') {
        return false;
    }
    if normalized.starts_with("C:/") {
        return true;
    }
    let lower = normalized.to_ascii_lowercase();
    lower.contains('/')
        && [
            ".rs", ".toml", ".json", ".md", ".snap", ".ps1", ".txt", ".lock", ".yaml", ".yml",
        ]
        .iter()
        .any(|suffix| lower.ends_with(suffix))
}

fn render_counts(counts: &BTreeMap<String, usize>) -> String {
    counts
        .iter()
        .map(|(key, value)| format!("{key}={value}"))
        .collect::<Vec<_>>()
        .join(", ")
}

fn json_digest(text: &str) -> Option<String> {
    let trimmed = text.trim();
    if !(trimmed.starts_with('{') || trimmed.starts_with('[')) {
        return None;
    }
    let value = serde_json::from_str::<Value>(trimmed).ok()?;
    let digest = match value {
        Value::Array(items) => {
            let samples = items
                .iter()
                .take(5)
                .map(json_sample)
                .collect::<Vec<_>>()
                .join("; ");
            format!(
                "json_digest\narray_len: {}\nsamples: {samples}",
                items.len()
            )
        }
        Value::Object(map) => {
            let keys = map.keys().take(30).cloned().collect::<Vec<_>>();
            format!(
                "json_digest\nobject_keys_total: {}\nkeys: {}",
                map.len(),
                keys.join(", ")
            )
        }
        other => format!("json_digest\nscalar: {}", json_sample(&other)),
    };
    Some(digest)
}

fn build_status_digest(text: &str) -> Option<String> {
    build_status_json_digest(text)
}

fn build_status_json_digest(text: &str) -> Option<String> {
    let value = serde_json::from_str::<Value>(text.trim()).ok()?;
    let map = value.as_object()?;
    if !map.contains_key("active_build_processes")
        || !map.contains_key("release_profile_state")
        || map.get("mode").and_then(Value::as_str) != Some("Status")
    {
        return None;
    }
    let active = map
        .get("active_build_processes")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let process_names = active
        .iter()
        .filter_map(|process| process.get("process_name").and_then(Value::as_str))
        .take(12)
        .collect::<Vec<_>>();
    let release_binary_time = map
        .get("release_binary")
        .and_then(|value| value.get("last_write_time"))
        .and_then(Value::as_str)
        .unwrap_or("(unknown)");
    let wrapper = map
        .get("wrapper_real_exe")
        .and_then(Value::as_str)
        .unwrap_or("(unknown)");
    let free_c_bytes = map
        .get("free_c_drive_bytes")
        .and_then(Value::as_u64)
        .unwrap_or_default();
    let profile_matches = map
        .get("release_profile_state")
        .and_then(|value| value.get("matches"))
        .and_then(Value::as_bool)
        .map(|value| value.to_string())
        .unwrap_or_else(|| "(unknown)".to_string());
    Some(format!(
        "build_status_digest\nstatus: {}\nactive_processes: {} ({})\nrelease_binary_last_write: {}\nwrapper_real_exe: {}\nrelease_profile_matches: {}\nfree_c_drive_bytes: {}\ncommand_lines: omitted; read artifact for exact process commands",
        map.get("status")
            .and_then(Value::as_str)
            .unwrap_or("(unknown)"),
        active.len(),
        if process_names.is_empty() {
            "none".to_string()
        } else {
            process_names.join(", ")
        },
        release_binary_time,
        truncate(wrapper, 220),
        profile_matches,
        free_c_bytes
    ))
}

fn json_sample(value: &Value) -> String {
    match value {
        Value::Object(map) => {
            let keys = map.keys().take(8).cloned().collect::<Vec<_>>();
            format!("object({})", keys.join(","))
        }
        Value::Array(items) => format!("array(len={})", items.len()),
        Value::String(text) => format!("string({})", truncate(text, 60)),
        Value::Number(number) => number.to_string(),
        Value::Bool(value) => value.to_string(),
        Value::Null => "null".to_string(),
    }
}

fn looks_like_command_log(text: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    text.lines().count() >= 40
        || lower.contains("exit code:")
        || lower.contains("wall time:")
        || lower.contains("stdout")
        || lower.contains("stderr")
}

fn command_log_candidate(source: &str, text: &str) -> bool {
    let lower_source = source.to_ascii_lowercase();
    (lower_source.starts_with("shell_output:")
        || lower_source.starts_with("tool_output:")
        || lower_source.starts_with("message:tool")
        || lower_source.contains("command"))
        && looks_like_command_log(text)
        && !looks_like_durable_instruction_block(text)
}

fn command_log_digest(text: &str) -> String {
    let lines = text.lines().collect::<Vec<_>>();
    let mut status_lines = Vec::new();
    for line in &lines {
        let lower = line.to_ascii_lowercase();
        if lower.contains("exit code:")
            || lower.contains("wall time:")
            || lower.starts_with("error:")
            || lower.starts_with("warning:")
        {
            status_lines.push((*line).to_string());
        }
        if status_lines.len() >= 12 {
            break;
        }
    }
    format!(
        "command_log_digest\nlines_total: {}\nstatus_lines: {}\nexcerpt:\n{}",
        lines.len(),
        if status_lines.is_empty() {
            "(none)".to_string()
        } else {
            status_lines.join(" | ")
        },
        excerpt(text)
    )
}

fn search_result_digest(source: &str, text: &str, threshold: usize) -> Option<String> {
    let source_lower = source.to_ascii_lowercase();
    let source_suggests_search = source_lower.contains("rg ")
        || source_lower.contains("select-string")
        || source_lower.contains("grep ");
    let mut paths = BTreeSet::new();
    let mut samples = Vec::new();
    let mut matches_total = 0usize;
    for line in text.lines() {
        let Some((path, line_number, body)) = parse_search_result_line(line) else {
            continue;
        };
        paths.insert(path.clone());
        matches_total += 1;
        if samples.len() < 12 {
            samples.push(format!("{path}:{line_number}:{}", truncate(&body, 120)));
        }
    }
    if matches_total < threshold || (!source_suggests_search && paths.len() < threshold) {
        return None;
    }
    let mut extension_counts = BTreeMap::<String, usize>::new();
    for path in &paths {
        let extension = Path::new(path)
            .extension()
            .and_then(|extension| extension.to_str())
            .filter(|extension| !extension.is_empty())
            .unwrap_or("(none)")
            .to_string();
        *extension_counts.entry(extension).or_default() += 1;
    }
    Some(format!(
        "search_result_digest\nmatches_total: {}\npaths_total: {}\nextensions: {}\nsamples: {}\nexcerpt:\n{}",
        matches_total,
        paths.len(),
        render_counts(&extension_counts),
        if samples.is_empty() {
            "(none)".to_string()
        } else {
            samples.join(" | ")
        },
        excerpt(text)
    ))
}

fn parse_search_result_line(line: &str) -> Option<(String, usize, String)> {
    for (colon_index, _) in line.match_indices(':') {
        let rest = &line[colon_index + 1..];
        let Some(next_colon_offset) = rest.find(':') else {
            continue;
        };
        let number_text = &rest[..next_colon_offset];
        let Ok(line_number) = number_text.parse::<usize>() else {
            continue;
        };
        let path = line[..colon_index].trim();
        if !looks_like_inventory_path(path) {
            continue;
        }
        let body = rest[next_colon_offset + 1..].trim().to_string();
        return Some((normalize_slashes(path), line_number, body));
    }
    None
}

fn source_read_digest(source: &str, text: &str) -> String {
    let lines = text.lines().collect::<Vec<_>>();
    let paths = inventory_paths(source);
    let path_summary = if paths.is_empty() {
        "(unknown)".to_string()
    } else {
        paths.into_iter().take(12).collect::<Vec<_>>().join(", ")
    };
    format!(
        "source_read_digest\nsource: {}\nlines_total: {}\nchars_total: {}\npaths: {}\nexcerpt:\n{}",
        truncate(source, 220),
        lines.len(),
        text.chars().count(),
        path_summary,
        excerpt(text)
    )
}

fn diff_hunk_digest(text: &str) -> String {
    let lines = text.lines().collect::<Vec<_>>();
    let files = lines
        .iter()
        .filter_map(|line| line.strip_prefix("diff --git "))
        .take(20)
        .map(ToString::to_string)
        .collect::<Vec<_>>();
    let hunk_count = lines.iter().filter(|line| line.starts_with("@@ ")).count();
    let additions = lines
        .iter()
        .filter(|line| line.starts_with('+') && !line.starts_with("+++"))
        .count();
    let removals = lines
        .iter()
        .filter(|line| line.starts_with('-') && !line.starts_with("---"))
        .count();
    format!(
        "diff_hunk_digest\nlines_total: {}\nfiles: {}\nhunks: {}\nadditions: {}\nremovals: {}\nexcerpt:\n{}",
        lines.len(),
        if files.is_empty() {
            "(unknown)".to_string()
        } else {
            files.join(" | ")
        },
        hunk_count,
        additions,
        removals,
        excerpt(text)
    )
}

fn compiler_diagnostic_digest(text: &str) -> String {
    let lines = text.lines().collect::<Vec<_>>();
    let mut diagnostic_lines = Vec::new();
    for line in &lines {
        let lower = line.to_ascii_lowercase();
        if lower.contains("error[")
            || lower.starts_with("error:")
            || lower.starts_with("warning:")
            || lower.contains("failed")
            || lower.contains("panicked")
        {
            diagnostic_lines.push((*line).to_string());
        }
        if diagnostic_lines.len() >= 20 {
            break;
        }
    }
    let error_count = lines
        .iter()
        .filter(|line| {
            let lower = line.to_ascii_lowercase();
            lower.contains("error[") || lower.starts_with("error:")
        })
        .count();
    let warning_count = lines
        .iter()
        .filter(|line| line.to_ascii_lowercase().starts_with("warning:"))
        .count();
    format!(
        "compiler_diagnostic_digest\nlines_total: {}\nerrors: {}\nwarnings: {}\nprimary_lines: {}\nexcerpt:\n{}",
        lines.len(),
        error_count,
        warning_count,
        if diagnostic_lines.is_empty() {
            "(none)".to_string()
        } else {
            diagnostic_lines.join(" | ")
        },
        excerpt(text)
    )
}

fn excerpt(text: &str) -> String {
    let char_count = text.chars().count();
    if char_count <= EXCERPT_CHARS * 2 {
        return text.to_string();
    }
    let head = text.chars().take(EXCERPT_CHARS).collect::<String>();
    let tail = text
        .chars()
        .rev()
        .take(EXCERPT_CHARS)
        .collect::<String>()
        .chars()
        .rev()
        .collect::<String>();
    format!("{head}\n...\n{tail}")
}

fn message_text(payload: &Value) -> Option<String> {
    let content = payload.get("content")?;
    if let Some(text) = content.as_str() {
        return Some(text.to_string());
    }
    let array = content.as_array()?;
    let parts = array
        .iter()
        .filter_map(|item| {
            item.get("text")
                .and_then(Value::as_str)
                .or_else(|| item.get("content").and_then(Value::as_str))
        })
        .map(ToString::to_string)
        .collect::<Vec<_>>();
    (!parts.is_empty()).then(|| parts.join("\n"))
}

fn function_output_text(payload: &Value) -> Option<String> {
    let output = payload.get("output")?;
    if let Some(text) = output.as_str() {
        return Some(text.to_string());
    }
    if let Some(content) = output.get("content").and_then(Value::as_str) {
        return Some(content.to_string());
    }
    if let Some(items) = output.as_array() {
        let parts = items
            .iter()
            .filter_map(|item| item.get("text").and_then(Value::as_str))
            .map(ToString::to_string)
            .collect::<Vec<_>>();
        if !parts.is_empty() {
            return Some(parts.join("\n"));
        }
    }
    None
}

fn shell_command_from_arguments(payload: &Value) -> Option<String> {
    let arguments = payload.get("arguments")?.as_str()?;
    let parsed = serde_json::from_str::<Value>(arguments).ok()?;
    parsed
        .get("command")
        .and_then(Value::as_str)
        .map(ToString::to_string)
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

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_artifact_dir(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!("context-reducer-lab-{name}-{}", std::process::id()))
    }

    fn single_item_packet(case_id: &str, id: &str, source: &str, text: String) -> PromptPacket {
        PromptPacket {
            case_id: case_id.to_string(),
            items: vec![PromptPacketItem {
                id: id.to_string(),
                source: source.to_string(),
                text,
                text_lines: Vec::new(),
            }],
        }
    }

    #[test]
    fn reduces_path_inventory_with_artifact_handle() {
        let lines = (0..160)
            .map(|index| format!("src/module_{index}/file_{index}.rs"))
            .collect::<Vec<_>>();
        let packet = PromptPacket {
            case_id: "path-fixture".to_string(),
            items: vec![PromptPacketItem {
                id: "paths".to_string(),
                source: "shell_output:rg --files".to_string(),
                text: lines.join("\n"),
                text_lines: Vec::new(),
            }],
        };
        let config = PromptReduceConfig {
            artifact_dir: temp_artifact_dir("path"),
            min_reduce_chars: 100,
            path_list_threshold: 8,
            min_saved_tokens: 1,
            preserve_recent_items: 0,
        };

        let (reduced, report) = reduce_prompt_packet(&packet, &config).unwrap();

        assert_eq!(report.forbidden_reductions, 0);
        assert_eq!(report.decisions[0].action, ReductionAction::Reduced);
        assert!(reduced.items[0].text.contains("artifact:"));
        assert!(reduced.items[0].text.contains("path_inventory_digest"));
    }

    #[test]
    fn preserves_diff_hunks_inline() {
        let packet = PromptPacket {
            case_id: "diff-fixture".to_string(),
            items: vec![PromptPacketItem {
                id: "diff".to_string(),
                source: "shell_output:git diff".to_string(),
                text: "diff --git a/src/lib.rs b/src/lib.rs\n@@ -1 +1 @@\n-old\n+new\n".repeat(80),
                text_lines: Vec::new(),
            }],
        };
        let config = PromptReduceConfig {
            artifact_dir: temp_artifact_dir("diff"),
            min_reduce_chars: 100,
            path_list_threshold: 8,
            min_saved_tokens: 1,
            preserve_recent_items: 1,
        };

        let (reduced, report) = reduce_prompt_packet(&packet, &config).unwrap();

        assert_eq!(report.decisions[0].action, ReductionAction::Preserved);
        assert_eq!(report.decisions[0].reason, "recent_prompt_item");
        assert!(reduced.items[0].text.contains("diff --git"));
    }

    #[test]
    fn omits_stale_self_review_inventory() {
        let inventory = (0..140)
            .map(|index| format!("codex-rs/core/src/file_{index}.rs"))
            .collect::<Vec<_>>()
            .join(", ");
        let packet = PromptPacket {
            case_id: "review-fixture".to_string(),
            items: vec![PromptPacketItem {
                id: "review".to_string(),
                source: "message:user".to_string(),
                text: format!(
                    "Automatic self-review of the just-completed work slice.\n- dirty tracked files: {inventory}\n- exact diff commands to inspect: git diff -- file"
                ),
                text_lines: Vec::new(),
            }],
        };
        let config = PromptReduceConfig {
            artifact_dir: temp_artifact_dir("review"),
            min_reduce_chars: 100,
            path_list_threshold: 8,
            min_saved_tokens: 1,
            preserve_recent_items: 0,
        };

        let (reduced, report) = reduce_prompt_packet(&packet, &config).unwrap();

        assert_eq!(report.decisions[0].action, ReductionAction::Omitted);
        assert_eq!(report.decisions[0].reason, "single_use_self_review_prompt");
        assert!(report.decisions[0].artifact_path.is_some());
        assert!(reduced.items.is_empty());
    }

    #[test]
    fn omits_generic_automatic_self_review_prompt_after_next_turn() {
        let text = format!(
            "Automatic self-review of the just-completed work slice.\n\nDo a bounded review as if the user asked: review your last actions since the previous explicit or automatic review and improve if needed.\n\nGround the review in repository state, not full conversation history:\n- Start with `git status --short`.\n- Use the compact work notes below only as orientation.\n\nCompact work notes:\n- commands completed: 14\n{}",
            "Check correctness, regressions, user constraints, missing tests, and verification. "
                .repeat(70)
        );
        let packet = single_item_packet("generic-self-review", "review", "message:user", text);
        let config = PromptReduceConfig {
            artifact_dir: temp_artifact_dir("generic-self-review"),
            min_reduce_chars: 100,
            path_list_threshold: 8,
            min_saved_tokens: 1,
            preserve_recent_items: 0,
        };

        let (reduced, report) = reduce_prompt_packet(&packet, &config).unwrap();

        assert_eq!(report.decisions[0].action, ReductionAction::Omitted);
        assert_eq!(report.decisions[0].reason, "single_use_self_review_prompt");
        assert!(reduced.items.is_empty());
    }

    #[test]
    fn preserves_current_automatic_self_review_for_immediate_use() {
        let text = format!(
            "Automatic self-review of the just-completed work slice.\n\nCompact work notes:\n- commands completed: 14\n- Start with `git status --short`.\n{}",
            "Review the just completed work before resuming queued implementation. ".repeat(60)
        );
        let packet = single_item_packet(
            "recent-generic-self-review",
            "review",
            "message:user",
            text.clone(),
        );
        let config = PromptReduceConfig {
            artifact_dir: temp_artifact_dir("recent-generic-self-review"),
            min_reduce_chars: 100,
            path_list_threshold: 8,
            min_saved_tokens: 1,
            preserve_recent_items: 1,
        };

        let (reduced, report) = reduce_prompt_packet(&packet, &config).unwrap();

        assert_eq!(report.decisions[0].action, ReductionAction::Preserved);
        assert_eq!(report.decisions[0].reason, "recent_prompt_item");
        assert_eq!(reduced.items[0].text, text);
    }

    #[test]
    fn omits_prompt_reduction_status_notice_if_recorded_as_message() {
        let text = format!(
            "Prompt reduction saved 73.4% of the next request tokens (20,223,921 -> 5,376,063).\n{}",
            "This is user-visible telemetry only and should not be model context. ".repeat(30)
        );
        let packet = single_item_packet(
            "prompt-reduction-notice",
            "notice",
            "message:assistant",
            text,
        );
        let config = PromptReduceConfig {
            artifact_dir: temp_artifact_dir("prompt-reduction-notice"),
            min_reduce_chars: 100,
            path_list_threshold: 8,
            min_saved_tokens: 1,
            preserve_recent_items: 0,
        };

        let (reduced, report) = reduce_prompt_packet(&packet, &config).unwrap();

        assert_eq!(report.decisions[0].action, ReductionAction::Omitted);
        assert_eq!(
            report.decisions[0].reason,
            "single_use_prompt_reduction_notice"
        );
        assert!(reduced.items.is_empty());
    }

    #[test]
    fn omits_old_plan_review_prompt_after_next_turn() {
        let plan =
            "# Token Budget Plan\n\n## Summary\nReduce prompts.\n\n## Test Plan\nRun canaries.\n";
        let text = format!(
            "Self-review the plan below before implementation.\n\nRead through the plan against the current conversation and repository context. {}\n\nCurrent plan:\n{plan}",
            "Keep the result practical and implementation-ready. ".repeat(80)
        );
        let packet = PromptPacket {
            case_id: "plan-review-fixture".to_string(),
            items: vec![PromptPacketItem {
                id: "plan-review".to_string(),
                source: "message:user".to_string(),
                text,
                text_lines: Vec::new(),
            }],
        };
        let config = PromptReduceConfig {
            artifact_dir: temp_artifact_dir("plan-review"),
            min_reduce_chars: 100,
            path_list_threshold: 8,
            min_saved_tokens: 1,
            preserve_recent_items: 0,
        };

        let (reduced, report) = reduce_prompt_packet(&packet, &config).unwrap();

        assert_eq!(report.decisions[0].action, ReductionAction::Omitted);
        assert_eq!(report.decisions[0].reason, "single_use_plan_review_prompt");
        assert!(report.decisions[0].artifact_path.is_some());
        assert!(reduced.items.is_empty());
    }

    #[test]
    fn omits_indented_plan_review_prompt_with_case_variant_marker() {
        let text = format!(
            "  Self-review the plan below before implementation.\n\n{}\n\nCURRENT PLAN:\n# Case Tolerant Plan\n\n## Summary\nReduce old review prompts.\n",
            "Compare against the user's prompt and repository context. ".repeat(90)
        );
        let packet = single_item_packet(
            "plan-review-case-fixture",
            "plan-review",
            "message:user",
            text,
        );
        let config = PromptReduceConfig {
            artifact_dir: temp_artifact_dir("plan-review-case"),
            min_reduce_chars: 100,
            path_list_threshold: 8,
            min_saved_tokens: 1,
            preserve_recent_items: 0,
        };

        let (reduced, report) = reduce_prompt_packet(&packet, &config).unwrap();

        assert_eq!(report.decisions[0].action, ReductionAction::Omitted);
        assert_eq!(report.decisions[0].reason, "single_use_plan_review_prompt");
        assert!(reduced.items.is_empty());
    }

    #[test]
    fn omits_old_proposed_plan_after_next_turn() {
        let text = format!(
            "<proposed_plan>\n# Prompt Reducer\n\n## Summary\n{}\n\n## Verification\nRun tests.\n</proposed_plan>",
            "Artifact old plans. ".repeat(120)
        );
        let packet = PromptPacket {
            case_id: "proposed-plan-fixture".to_string(),
            items: vec![PromptPacketItem {
                id: "proposed-plan".to_string(),
                source: "message:assistant".to_string(),
                text,
                text_lines: Vec::new(),
            }],
        };
        let config = PromptReduceConfig {
            artifact_dir: temp_artifact_dir("proposed-plan"),
            min_reduce_chars: 100,
            path_list_threshold: 8,
            min_saved_tokens: 1,
            preserve_recent_items: 0,
        };

        let (reduced, report) = reduce_prompt_packet(&packet, &config).unwrap();

        assert_eq!(report.decisions[0].action, ReductionAction::Omitted);
        assert_eq!(report.decisions[0].reason, "single_use_proposed_plan");
        assert!(report.decisions[0].artifact_path.is_some());
        assert!(reduced.items.is_empty());
    }

    #[test]
    fn omits_completed_plan_checkpoint_after_next_turn() {
        let text = format!(
            "The current plan appears complete.\n\nReview the completed work against the user's request and repository state.\n\nCompleted plan:\n- completed: {}\n- completed: Validate report contents\n",
            "Collect long-session metrics. ".repeat(120)
        );
        let packet = PromptPacket {
            case_id: "completed-plan-fixture".to_string(),
            items: vec![PromptPacketItem {
                id: "completed-plan".to_string(),
                source: "message:user".to_string(),
                text,
                text_lines: Vec::new(),
            }],
        };
        let config = PromptReduceConfig {
            artifact_dir: temp_artifact_dir("completed-plan"),
            min_reduce_chars: 100,
            path_list_threshold: 8,
            min_saved_tokens: 1,
            preserve_recent_items: 0,
        };

        let (reduced, report) = reduce_prompt_packet(&packet, &config).unwrap();

        assert_eq!(report.decisions[0].action, ReductionAction::Omitted);
        assert_eq!(
            report.decisions[0].reason,
            "single_use_completed_plan_checkpoint"
        );
        assert!(report.decisions[0].artifact_path.is_some());
        assert!(reduced.items.is_empty());
    }

    #[test]
    fn reduces_search_results_with_match_samples() {
        let output = (0..80)
            .map(|index| {
                format!(
                    "codex-rs/core/src/file_{index}.rs:{index}:fn prompt_reduction_{index}() {{}}"
                )
            })
            .collect::<Vec<_>>()
            .join("\n");
        let packet = PromptPacket {
            case_id: "search-fixture".to_string(),
            items: vec![PromptPacketItem {
                id: "search".to_string(),
                source: "shell_output:rg -n prompt_reduction codex-rs/core".to_string(),
                text: output,
                text_lines: Vec::new(),
            }],
        };
        let config = PromptReduceConfig {
            artifact_dir: temp_artifact_dir("search"),
            min_reduce_chars: 100,
            path_list_threshold: 8,
            min_saved_tokens: 1,
            preserve_recent_items: 0,
        };

        let (reduced, report) = reduce_prompt_packet(&packet, &config).unwrap();

        assert_eq!(report.decisions[0].action, ReductionAction::Reduced);
        assert_eq!(report.decisions[0].reason, "search_result_digest");
        assert!(reduced.items[0].text.contains("matches_total: 80"));
        assert!(reduced.items[0].text.contains("samples:"));
    }

    #[test]
    fn preserves_current_plan_review_prompt_as_recent_context() {
        let text = format!(
            "Self-review the plan below before implementation.\n\n{}\n\nCurrent plan:\n# Active Plan\n\n## Summary\nKeep current plan exact.\n",
            "Review current user intent carefully. ".repeat(90)
        );
        let packet = single_item_packet(
            "recent-plan-review",
            "plan-review",
            "message:user",
            text.clone(),
        );
        let config = PromptReduceConfig {
            artifact_dir: temp_artifact_dir("recent-plan-review"),
            min_reduce_chars: 100,
            path_list_threshold: 8,
            min_saved_tokens: 1,
            preserve_recent_items: 1,
        };

        let (reduced, report) = reduce_prompt_packet(&packet, &config).unwrap();

        assert_eq!(report.decisions[0].action, ReductionAction::Preserved);
        assert_eq!(report.decisions[0].reason, "recent_prompt_item");
        assert_eq!(reduced.items[0].text, text);
    }

    #[test]
    fn preserves_current_proposed_plan_as_recent_context() {
        let text = format!(
            "<proposed_plan>\n# Active Proposed Plan\n\n## Summary\n{}\n</proposed_plan>",
            "This newest plan should remain inspectable. ".repeat(100)
        );
        let packet = single_item_packet(
            "recent-proposed-plan",
            "proposed-plan",
            "message:assistant",
            text.clone(),
        );
        let config = PromptReduceConfig {
            artifact_dir: temp_artifact_dir("recent-proposed-plan"),
            min_reduce_chars: 100,
            path_list_threshold: 8,
            min_saved_tokens: 1,
            preserve_recent_items: 1,
        };

        let (reduced, report) = reduce_prompt_packet(&packet, &config).unwrap();

        assert_eq!(report.decisions[0].action, ReductionAction::Preserved);
        assert_eq!(report.decisions[0].reason, "recent_prompt_item");
        assert_eq!(reduced.items[0].text, text);
    }

    #[test]
    fn reduces_build_status_json_without_long_command_lines() {
        let status = serde_json::json!({
            "status": "ok",
            "mode": "Status",
            "active_build_processes": [
                {
                    "process_name": "cargo.exe",
                    "process_id": 40188,
                    "command_line": format!("cargo test {}", "--very-long-argument ".repeat(300))
                },
                {
                    "process_name": "rustc.exe",
                    "process_id": 37948,
                    "command_line": format!("rustc {}", "--extern huge_dependency ".repeat(300))
                }
            ],
            "release_binary": {
                "last_write_time": "2026-05-16T01:00:00+03:00"
            },
            "wrapper_real_exe": "C:/Users/Oleh/.codex/local-builds/codex-custom/codex.exe",
            "release_profile_state": {
                "matches": true
            },
            "free_c_drive_bytes": 7996141568u64
        })
        .to_string();
        let packet =
            single_item_packet("build-status", "status", "tool_output:build_status", status);
        let config = PromptReduceConfig {
            artifact_dir: temp_artifact_dir("build-status"),
            min_reduce_chars: 100,
            path_list_threshold: 8,
            min_saved_tokens: 1,
            preserve_recent_items: 0,
        };

        let (reduced, report) = reduce_prompt_packet(&packet, &config).unwrap();

        assert_eq!(report.decisions[0].action, ReductionAction::Reduced);
        assert_eq!(report.decisions[0].reason, "build_status_digest");
        assert!(reduced.items[0].text.contains("active_processes: 2"));
        assert!(reduced.items[0].text.contains("cargo.exe, rustc.exe"));
        assert!(!reduced.items[0].text.contains("--very-long-argument"));
    }

    #[test]
    fn reduces_recent_build_status_json_to_artifact_handle() {
        let status = serde_json::json!({
            "status": "ok",
            "mode": "Status",
            "active_build_processes": [{"process_name": "cargo.exe", "command_line": format!("cargo test {}", "--long-flag ".repeat(80))}],
            "release_profile_state": {"matches": true}
        })
        .to_string();
        let packet = single_item_packet(
            "recent-build-status",
            "status",
            "tool_output:build_status",
            status.clone(),
        );
        let config = PromptReduceConfig {
            artifact_dir: temp_artifact_dir("recent-build-status"),
            min_reduce_chars: 100,
            path_list_threshold: 8,
            min_saved_tokens: 1,
            preserve_recent_items: 1,
        };

        let (reduced, report) = reduce_prompt_packet(&packet, &config).unwrap();

        assert_eq!(report.decisions[0].action, ReductionAction::Reduced);
        assert_eq!(report.decisions[0].reason, "recent_build_status_digest");
        assert!(reduced.items[0].text.contains("active_processes: 1"));
        assert!(!reduced.items[0].text.contains("--long-flag"));
    }

    #[test]
    fn reduces_windows_absolute_search_results() {
        let output = (0..30)
            .map(|index| {
                format!(
                    "C:\\Users\\Oleh\\Documents\\GitHub\\open_ai\\codex\\codex-rs\\core\\src\\file_{index}.rs:{index}:match prompt_reduction_{index}"
                )
            })
            .collect::<Vec<_>>()
            .join("\n");
        let packet = single_item_packet(
            "windows-search",
            "search",
            "shell_output:rg -n prompt_reduction C:\\Users\\Oleh\\Documents\\GitHub\\open_ai\\codex",
            output,
        );
        let config = PromptReduceConfig {
            artifact_dir: temp_artifact_dir("windows-search"),
            min_reduce_chars: 100,
            path_list_threshold: 8,
            min_saved_tokens: 1,
            preserve_recent_items: 0,
        };

        let (reduced, report) = reduce_prompt_packet(&packet, &config).unwrap();

        assert_eq!(report.decisions[0].action, ReductionAction::Reduced);
        assert_eq!(report.decisions[0].reason, "search_result_digest");
        assert!(reduced.items[0].text.contains("paths_total: 30"));
        assert!(reduced.items[0].text.contains("C:/Users/Oleh/Documents"));
    }

    #[test]
    fn reduces_recent_large_search_results_to_artifact_handle() {
        let output = (0..140)
            .map(|index| {
                format!("codex-rs/core/src/file_{index}.rs:{index}:match prompt_reduction_{index}")
            })
            .collect::<Vec<_>>()
            .join("\n");
        let packet = single_item_packet(
            "recent-search",
            "search",
            "shell_output:rg -n prompt_reduction codex-rs/core",
            output,
        );
        let config = PromptReduceConfig {
            artifact_dir: temp_artifact_dir("recent-search"),
            min_reduce_chars: 100,
            path_list_threshold: 8,
            min_saved_tokens: 1,
            preserve_recent_items: 1,
        };

        let (reduced, report) = reduce_prompt_packet(&packet, &config).unwrap();

        assert_eq!(report.decisions[0].action, ReductionAction::Reduced);
        assert_eq!(report.decisions[0].reason, "recent_search_result_digest");
        assert!(reduced.items[0].text.contains("matches_total: 140"));
        assert!(reduced.items[0].text.contains("artifact:"));
    }

    #[test]
    fn reduces_recent_path_inventory_to_artifact_handle() {
        let output = (0..80)
            .map(|index| format!("codex-rs/core/src/path_{index}/file_{index}.rs"))
            .collect::<Vec<_>>()
            .join("\n");
        let packet = single_item_packet(
            "recent-paths",
            "paths",
            "shell_output:rg --files codex-rs/core",
            output,
        );
        let config = PromptReduceConfig {
            artifact_dir: temp_artifact_dir("recent-paths"),
            min_reduce_chars: 100,
            path_list_threshold: 8,
            min_saved_tokens: 1,
            preserve_recent_items: 1,
        };

        let (reduced, report) = reduce_prompt_packet(&packet, &config).unwrap();

        assert_eq!(report.decisions[0].action, ReductionAction::Reduced);
        assert_eq!(report.decisions[0].reason, "recent_path_inventory");
        assert!(reduced.items[0].text.contains("path_inventory_digest"));
        assert!(reduced.items[0].text.contains("artifact:"));
    }

    #[test]
    fn keeps_small_search_results_inline() {
        let output = "codex-rs/core/src/session/turn.rs:12:PromptReductionConfig".to_string();
        let packet = single_item_packet(
            "small-search",
            "search",
            "shell_output:rg -n PromptReductionConfig codex-rs/core",
            output.clone(),
        );
        let config = PromptReduceConfig {
            artifact_dir: temp_artifact_dir("small-search"),
            min_reduce_chars: 20,
            path_list_threshold: 8,
            min_saved_tokens: 1,
            preserve_recent_items: 0,
        };

        let (reduced, report) = reduce_prompt_packet(&packet, &config).unwrap();

        assert_eq!(report.decisions[0].action, ReductionAction::Preserved);
        assert_eq!(report.decisions[0].reason, "unclassified_or_small");
        assert_eq!(reduced.items[0].text, output);
    }

    #[test]
    fn reduces_medium_sized_command_logs_below_default_cutoff() {
        let output = format!(
            "Exit code: 0\nWall time: 0.5 seconds\nOutput:\n{}",
            (0..44)
                .map(|index| format!("{index}: processed module chunk {index} successfully"))
                .collect::<Vec<_>>()
                .join("\n")
        );
        assert!(output.chars().count() < DEFAULT_MIN_REDUCE_CHARS);
        assert!(output.chars().count() >= DEFAULT_MIN_REDUCE_CHARS / 2);
        let packet = single_item_packet(
            "medium-command-log",
            "command",
            "shell_output:git add codex-rs/core/src",
            output,
        );
        let config = PromptReduceConfig {
            artifact_dir: temp_artifact_dir("medium-command-log"),
            min_reduce_chars: DEFAULT_MIN_REDUCE_CHARS,
            path_list_threshold: 8,
            min_saved_tokens: 1,
            preserve_recent_items: 0,
        };

        let (reduced, report) = reduce_prompt_packet(&packet, &config).unwrap();

        assert_eq!(report.decisions[0].action, ReductionAction::Reduced);
        assert_eq!(report.decisions[0].reason, "command_log_digest");
        assert!(reduced.items[0].text.contains("command_log_digest"));
        assert!(reduced.items[0].text.contains("artifact:"));
    }

    #[test]
    fn preserves_policy_like_developer_text() {
        let text = format!(
            "<developer_instructions>\n{}\n</developer_instructions>",
            "Never summarize active policy text. Keep exact constraints visible. ".repeat(120)
        );
        let packet = single_item_packet("policy", "developer", "message:developer", text.clone());
        let config = PromptReduceConfig {
            artifact_dir: temp_artifact_dir("policy"),
            min_reduce_chars: 100,
            path_list_threshold: 8,
            min_saved_tokens: 1,
            preserve_recent_items: 0,
        };

        let (reduced, report) = reduce_prompt_packet(&packet, &config).unwrap();

        assert_eq!(report.decisions[0].action, ReductionAction::Preserved);
        assert_eq!(report.decisions[0].reason, "unclassified_or_small");
        assert_eq!(reduced.items[0].text, text);
    }

    #[test]
    fn reduces_stale_context_pack_candidate_lists() {
        let candidates = (0..50)
            .map(|index| {
                format!(
                    "- codex-rs/core/src/module_{index}/file_{index}.rs | role=implementation | relation_reason=likely behavior implementation"
                )
            })
            .collect::<Vec<_>>()
            .join("\n");
        let text = format!(
            "<context_pack variant=\"graphify_scout_pack\" source=\"context-reducer-lab\" mode=\"scout\">\nSCOPE_HINTS:\n{candidates}\n</context_pack>"
        );
        let packet = single_item_packet("context-pack", "pack", "message:developer", text);
        let config = PromptReduceConfig {
            artifact_dir: temp_artifact_dir("context-pack"),
            min_reduce_chars: 100,
            path_list_threshold: 8,
            min_saved_tokens: 1,
            preserve_recent_items: 0,
        };

        let (reduced, report) = reduce_prompt_packet(&packet, &config).unwrap();

        assert_eq!(report.decisions[0].action, ReductionAction::Reduced);
        assert_eq!(report.decisions[0].reason, "context_pack_digest");
        assert!(reduced.items[0].text.contains("context_pack_digest"));
        assert!(reduced.items[0].text.contains("paths_total: 50"));
        assert!(reduced.items[0].text.contains("artifact:"));
    }

    #[test]
    fn preserves_recent_context_pack_for_immediate_prompt() {
        let text = format!(
            "<context_pack variant=\"graphify_scout_pack\" source=\"context-reducer-lab\" mode=\"scout\">\n{}\n</context_pack>",
            "- codex-rs/core/src/session/turn.rs | role=implementation\n".repeat(60)
        );
        let packet = single_item_packet(
            "recent-context-pack",
            "pack",
            "message:developer",
            text.clone(),
        );
        let config = PromptReduceConfig {
            artifact_dir: temp_artifact_dir("recent-context-pack"),
            min_reduce_chars: 100,
            path_list_threshold: 8,
            min_saved_tokens: 1,
            preserve_recent_items: 1,
        };

        let (reduced, report) = reduce_prompt_packet(&packet, &config).unwrap();

        assert_eq!(report.decisions[0].action, ReductionAction::Preserved);
        assert_eq!(report.decisions[0].reason, "recent_prompt_item");
        assert_eq!(reduced.items[0].text, text);
    }

    #[test]
    fn reduces_generic_large_json_tool_output() {
        let rows = (0..80)
            .map(|index| {
                serde_json::json!({
                    "task_name": format!("worker_{index}"),
                    "status": "completed",
                    "tokens": 100000 + index,
                    "notes": "large structured status payload"
                })
            })
            .collect::<Vec<_>>();
        let text = serde_json::to_string_pretty(&rows).unwrap();
        let packet = single_item_packet("json-tool", "json", "tool_output:list_agents", text);
        let config = PromptReduceConfig {
            artifact_dir: temp_artifact_dir("json-tool"),
            min_reduce_chars: 100,
            path_list_threshold: 8,
            min_saved_tokens: 1,
            preserve_recent_items: 0,
        };

        let (reduced, report) = reduce_prompt_packet(&packet, &config).unwrap();

        assert_eq!(report.decisions[0].action, ReductionAction::Reduced);
        assert_eq!(report.decisions[0].reason, "json_digest");
        assert!(reduced.items[0].text.contains("array_len: 80"));
        assert!(reduced.items[0].text.contains("artifact:"));
    }

    #[test]
    fn reduces_review_result_envelope() {
        let text = format!(
            "<user_action>\n  <context>User initiated a review task. Here's the full review output from reviewer model.</context>\n  <action>review</action>\n  <results>\n{}\n  </results>\n</user_action>",
            (0..8)
                .map(|index| format!(
                    "- [P2] Finding {index} -- C:/repo/src/file_{index}.rs:{index}\n  {}",
                    "Details about the issue, behavioral impact, and required fix. ".repeat(8)
                ))
                .collect::<Vec<_>>()
                .join("\n")
        );
        let packet = single_item_packet("review-result", "review", "message:assistant", text);
        let config = PromptReduceConfig {
            artifact_dir: temp_artifact_dir("review-result"),
            min_reduce_chars: 2000,
            path_list_threshold: 8,
            min_saved_tokens: 1,
            preserve_recent_items: 0,
        };

        let (reduced, report) = reduce_prompt_packet(&packet, &config).unwrap();

        assert_eq!(report.decisions[0].action, ReductionAction::Reduced);
        assert_eq!(report.decisions[0].reason, "review_result_digest");
        assert!(reduced.items[0].text.contains("comments_total: 8"));
    }

    #[test]
    fn reduces_subagent_notification_payload() {
        let text = serde_json::json!({
            "author": "/root/layout_stale_ref_helper",
            "recipient": "/root",
            "content": format!("<subagent_notification>\n{{\"agent_path\":\"/root/layout_stale_ref_helper\",\"status\":{{\"completed\":\"{}\"}}}}\n</subagent_notification>", "Read-only stale-path sweep complete. ".repeat(45))
        })
        .to_string();
        let packet =
            single_item_packet("subagent-notification", "notice", "message:assistant", text);
        let config = PromptReduceConfig {
            artifact_dir: temp_artifact_dir("subagent-notification"),
            min_reduce_chars: 2000,
            path_list_threshold: 8,
            min_saved_tokens: 1,
            preserve_recent_items: 0,
        };

        let (reduced, report) = reduce_prompt_packet(&packet, &config).unwrap();

        assert_eq!(report.decisions[0].action, ReductionAction::Reduced);
        assert_eq!(report.decisions[0].reason, "subagent_notification_digest");
        assert!(
            reduced.items[0]
                .text
                .contains("agent: /root/layout_stale_ref_helper")
        );
    }

    #[test]
    fn reduces_old_assistant_findings_handoff() {
        let text = format!(
            "**Findings**\n\n{}\n\n**Source Handoff**\n\n{}",
            (0..16)
                .map(|index| format!("- Finding {index}: [prompt.md](C:/repo/assets/unit_{index}/prompt.md:{index}) needs source updates."))
                .collect::<Vec<_>>()
                .join("\n"),
            "- source: https://example.com/reference\n".repeat(40)
        );
        let packet =
            single_item_packet("assistant-findings", "findings", "message:assistant", text);
        let config = PromptReduceConfig {
            artifact_dir: temp_artifact_dir("assistant-findings"),
            min_reduce_chars: 100,
            path_list_threshold: 8,
            min_saved_tokens: 1,
            preserve_recent_items: 0,
        };

        let (reduced, report) = reduce_prompt_packet(&packet, &config).unwrap();

        assert_eq!(report.decisions[0].action, ReductionAction::Reduced);
        assert_eq!(report.decisions[0].reason, "assistant_findings_digest");
        assert!(reduced.items[0].text.contains("assistant_findings_digest"));
    }

    #[test]
    fn preserves_durable_developer_instruction_blocks() {
        let text = format!(
            "<skills_instructions>\n## Skills\n{}\n</skills_instructions>",
            "- Use the local build and deployment rules exactly.\n".repeat(120)
        );
        let packet = single_item_packet(
            "durable-instructions",
            "instructions",
            "message:developer",
            text.clone(),
        );
        let config = PromptReduceConfig {
            artifact_dir: temp_artifact_dir("durable-instructions"),
            min_reduce_chars: 100,
            path_list_threshold: 8,
            min_saved_tokens: 1,
            preserve_recent_items: 0,
        };

        let (reduced, report) = reduce_prompt_packet(&packet, &config).unwrap();

        assert_eq!(report.decisions[0].action, ReductionAction::Preserved);
        assert_eq!(report.decisions[0].reason, "durable_instruction");
        assert_eq!(reduced.items[0].text, text);
    }

    #[test]
    fn patch_markers_inside_source_reads_reduce_as_source_read() {
        let text = format!(
            "fn before() {{}}\n*** Begin Patch\n{}\n*** End Patch\nfn after() {{}}",
            "let value = 1;\n".repeat(250)
        );
        let packet = single_item_packet(
            "source-read-with-patch-markers",
            "source",
            "shell_output:Get-Content -LiteralPath docs/patch-notes.md",
            text,
        );
        let config = PromptReduceConfig {
            artifact_dir: temp_artifact_dir("source-read-with-patch-markers"),
            min_reduce_chars: 100,
            path_list_threshold: 8,
            min_saved_tokens: 1,
            preserve_recent_items: 0,
        };

        let (reduced, report) = reduce_prompt_packet(&packet, &config).unwrap();

        assert_eq!(report.decisions[0].action, ReductionAction::Reduced);
        assert_eq!(report.decisions[0].reason, "source_read_digest");
        assert!(reduced.items[0].text.contains("source_read_digest"));
    }

    #[test]
    fn long_instruction_like_tool_outputs_are_not_command_logs() {
        let text = format!(
            "<skills_instructions>\n## Skills\n{}\n</skills_instructions>",
            "- Follow this durable instruction line.\n".repeat(120)
        );
        let packet = single_item_packet(
            "instruction-like-tool-output",
            "tool-output",
            "tool_output:instruction_loader",
            text.clone(),
        );
        let config = PromptReduceConfig {
            artifact_dir: temp_artifact_dir("instruction-like-tool-output"),
            min_reduce_chars: 100,
            path_list_threshold: 8,
            min_saved_tokens: 1,
            preserve_recent_items: 0,
        };

        let (reduced, report) = reduce_prompt_packet(&packet, &config).unwrap();

        assert_eq!(report.decisions[0].action, ReductionAction::Preserved);
        assert_eq!(report.decisions[0].reason, "unclassified_or_small");
        assert_eq!(reduced.items[0].text, text);
    }

    #[test]
    fn reduces_old_source_reads_but_preserves_recent_ones() {
        let old_source = (0..180)
            .map(|index| format!("pub fn function_{index}() -> usize {{ {index} }}"))
            .collect::<Vec<_>>()
            .join("\n");
        let recent_source = (0..180)
            .map(|index| format!("pub fn recent_function_{index}() -> usize {{ {index} }}"))
            .collect::<Vec<_>>()
            .join("\n");
        let packet = PromptPacket {
            case_id: "source-fixture".to_string(),
            items: vec![
                PromptPacketItem {
                    id: "old-source".to_string(),
                    source: "shell_output:Get-Content -LiteralPath src/lib.rs".to_string(),
                    text: old_source,
                    text_lines: Vec::new(),
                },
                PromptPacketItem {
                    id: "recent-source".to_string(),
                    source: "shell_output:Get-Content -LiteralPath src/main.rs".to_string(),
                    text: recent_source,
                    text_lines: Vec::new(),
                },
            ],
        };
        let config = PromptReduceConfig {
            artifact_dir: temp_artifact_dir("source"),
            min_reduce_chars: 100,
            path_list_threshold: 8,
            min_saved_tokens: 1,
            preserve_recent_items: 1,
        };

        let (reduced, report) = reduce_prompt_packet(&packet, &config).unwrap();

        assert_eq!(report.decisions[0].action, ReductionAction::Reduced);
        assert_eq!(report.decisions[0].reason, "source_read_digest");
        assert_eq!(report.decisions[1].action, ReductionAction::Preserved);
        assert_eq!(report.decisions[1].reason, "recent_prompt_item");
        assert!(reduced.items[0].text.contains("source_read_digest"));
    }

    #[test]
    fn serialized_text_estimate_omits_input_image_data_urls() {
        let base64 = "A".repeat(800_000);
        let payload = serde_json::json!([
            {
                "type": "message",
                "role": "user",
                "content": [
                    { "type": "input_text", "text": "describe this image" },
                    {
                        "type": "input_image",
                        "image_url": format!("data:image/png;base64,{base64}"),
                        "detail": "high"
                    }
                ]
            }
        ]);
        let raw_tokens = approx_tokens(&serde_json::to_string(&payload).unwrap());
        let text_tokens = estimate_serialized_text_tokens(&payload);

        assert!(raw_tokens > 190_000);
        assert!(text_tokens < 200);
    }
}
