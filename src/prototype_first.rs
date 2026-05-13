use serde::Deserialize;
use serde::Serialize;
use std::collections::BTreeSet;

#[derive(Debug, Clone, Deserialize)]
pub struct PrototypeFirstCases {
    pub cases: Vec<PrototypeFirstCase>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PrototypeFirstCase {
    pub name: String,
    pub prompt: String,
    #[serde(default)]
    pub signals: Vec<String>,
    pub expected: ExpectedPrototypeFirstDecision,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ExpectedPrototypeFirstDecision {
    pub prototype_first_policy: bool,
    pub scope: String,
    #[serde(default)]
    pub actions: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PrototypeFirstDecision {
    pub prototype_first_policy: bool,
    pub scope: String,
    pub actions: Vec<String>,
    pub reasons: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct PrototypeFirstCaseRecord {
    pub name: String,
    pub prompt_excerpt: String,
    pub decision: PrototypeFirstDecision,
    pub expected: ExpectedPrototypeFirstDecisionView,
    pub passed: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct ExpectedPrototypeFirstDecisionView {
    pub prototype_first_policy: bool,
    pub scope: String,
    pub actions: Vec<String>,
}

impl From<&ExpectedPrototypeFirstDecision> for ExpectedPrototypeFirstDecisionView {
    fn from(expected: &ExpectedPrototypeFirstDecision) -> Self {
        Self {
            prototype_first_policy: expected.prototype_first_policy,
            scope: expected.scope.clone(),
            actions: sorted_unique(expected.actions.iter().map(String::as_str)),
        }
    }
}

pub fn parse_cases_json(json: &str) -> anyhow::Result<PrototypeFirstCases> {
    Ok(serde_json::from_str(json)?)
}

pub fn evaluate_case(case: &PrototypeFirstCase) -> PrototypeFirstCaseRecord {
    let decision = decide_prototype_first(&case.prompt, &case.signals);
    let expected = ExpectedPrototypeFirstDecisionView::from(&case.expected);
    let passed = decision.prototype_first_policy == expected.prototype_first_policy
        && decision.scope == expected.scope
        && contains_all(&decision.actions, &expected.actions);

    PrototypeFirstCaseRecord {
        name: case.name.clone(),
        prompt_excerpt: excerpt(&case.prompt, 160),
        decision,
        expected,
        passed,
    }
}

pub fn decide_prototype_first(prompt: &str, signals: &[String]) -> PrototypeFirstDecision {
    let lower = normalize_prompt(prompt);
    let joined_signals = normalize_prompt(&signals.join(" "));
    let short_continuation = is_short_continuation(&lower);
    let exact_fix = is_exact_fix(&lower);
    let concrete_failure =
        contains_any(
            &lower,
            &[
                "failing test",
                "test failure",
                "cargo test",
                "build failed",
                "compile error",
                "error output",
            ],
        ) && !contains_any(&lower, &["improve build", "build system", "build pipeline"]);

    let feature_or_runtime = contains_any(
        &lower,
        &[
            "feature",
            "implement",
            "add ",
            "improve",
            "tool",
            "runtime",
            "prompt",
            "context",
            "memory",
            "agent",
            "cache",
            "dab",
            "desktop automation",
            "gui",
            "live app",
            "operation",
            "mcp",
            "hook",
        ],
    );
    let expensive_or_risky = contains_any(
        &lower,
        &[
            "codex",
            "release build",
            "broad",
            "cross-repo",
            "multi-agent",
            "windows",
            "gui",
            "live",
            "context reducer",
            "prompt injection",
        ],
    ) || contains_any(
        &joined_signals,
        &[
            "expensive_verification",
            "tool_runtime",
            "gui_live",
            "context_reducer",
        ],
    );

    let prototype_first_policy = !short_continuation
        && !exact_fix
        && !concrete_failure
        && feature_or_runtime
        && expensive_or_risky;

    let mut actions = BTreeSet::new();
    let mut reasons = Vec::new();
    let scope = if short_continuation {
        actions.insert("no_extra_context".to_string());
        reasons.push("short continuation prompt should continue the active path".to_string());
        "narrow_continuation"
    } else if exact_fix {
        actions.insert("exact_path_focus".to_string());
        actions.insert("no_extra_context".to_string());
        reasons.push("exact/narrow fix should avoid broad memory injection".to_string());
        "narrow_exact_fix"
    } else if concrete_failure {
        actions.insert("focused_failure_context".to_string());
        reasons.push(
            "concrete failure should focus on command, log, crate, and changed files".to_string(),
        );
        "narrow_failure"
    } else if contains_any(&lower, &["session", "resume", ".codex/sessions"]) {
        actions.insert("session_index_lookup".to_string());
        reasons.push(
            "session discovery should start from indexed state before JSONL scans".to_string(),
        );
        "indexed_session_discovery"
    } else if contains_any(&lower, &["agent", "multi-agent", "subagent", "worker"]) {
        actions.insert("agent_graph_scout".to_string());
        actions.insert("project_problem_memory".to_string());
        reasons
            .push("agent orchestration should inspect reuse evidence before spawning".to_string());
        "orchestration"
    } else if contains_any(
        &lower,
        &["gui", "dab", "desktop automation", "live app", "window"],
    ) {
        actions.insert("live_gui_inspection".to_string());
        actions.insert("project_problem_memory".to_string());
        reasons
            .push("live GUI work should inspect app state and use prior project hints".to_string());
        "live_runtime"
    } else if contains_any(&lower, &["cross-repo", "transfer", "study", "research"]) {
        actions.insert("project_problem_memory".to_string());
        reasons.push(
            "research transfer benefits from scoped prior project/problem memory".to_string(),
        );
        "broad_research"
    } else if prototype_first_policy {
        actions.insert("project_problem_memory".to_string());
        reasons.push(
            "feature/runtime/context work is risky enough to consider a demo first".to_string(),
        );
        "feature_or_runtime"
    } else {
        actions.insert("no_extra_context".to_string());
        reasons.push("no broad context trigger matched".to_string());
        "narrow"
    }
    .to_string();

    if prototype_first_policy {
        actions.insert("prototype_first_policy".to_string());
    }

    PrototypeFirstDecision {
        prototype_first_policy,
        scope,
        actions: actions.into_iter().collect(),
        reasons,
    }
}

fn contains_all(actual: &[String], expected: &[String]) -> bool {
    let actual = actual.iter().collect::<BTreeSet<_>>();
    expected.iter().all(|item| actual.contains(item))
}

fn contains_any(haystack: &str, needles: &[&str]) -> bool {
    needles.iter().any(|needle| haystack.contains(needle))
}

fn is_short_continuation(lower: &str) -> bool {
    let compact = lower.trim();
    let words = compact.split_whitespace().count();
    words <= 4
        && matches!(
            compact,
            "go on"
                | "continue"
                | "please continue"
                | "carry on"
                | "resume"
                | "keep going"
                | "do it"
                | "fix it"
                | "finish it"
                | "go ahead"
        )
}

fn is_exact_fix(lower: &str) -> bool {
    (lower.contains("exact") || lower.contains("one-file") || lower.contains("only"))
        && (lower.contains(".rs")
            || lower.contains(".py")
            || lower.contains(".ts")
            || lower.contains(".tsx")
            || lower.contains(".cpp")
            || lower.contains(".h")
            || lower.contains(".md"))
}

fn normalize_prompt(value: &str) -> String {
    value.replace('\\', "/").to_ascii_lowercase()
}

fn sorted_unique<'a>(items: impl Iterator<Item = &'a str>) -> Vec<String> {
    items
        .map(ToString::to_string)
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}

fn excerpt(value: &str, max_chars: usize) -> String {
    let flat = value.split_whitespace().collect::<Vec<_>>().join(" ");
    if flat.chars().count() <= max_chars {
        return flat;
    }
    let mut excerpt = flat
        .chars()
        .take(max_chars.saturating_sub(3))
        .collect::<String>();
    excerpt.push_str("...");
    excerpt
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixture_expectations_match_classifier() {
        let cases = parse_cases_json(include_str!("../cases/prototype_first_cases.json"))
            .expect("fixture parses");
        let records = cases.cases.iter().map(evaluate_case).collect::<Vec<_>>();
        let failures = records
            .iter()
            .filter(|record| !record.passed)
            .map(|record| {
                format!(
                    "{} expected {:?} got {:?}",
                    record.name, record.expected, record.decision
                )
            })
            .collect::<Vec<_>>();
        assert!(failures.is_empty(), "{}", failures.join("\n"));
    }

    #[test]
    fn short_continuation_stays_narrow() {
        let decision = decide_prototype_first("go on", &[]);
        assert!(!decision.prototype_first_policy);
        assert_eq!(decision.scope, "narrow_continuation");
        assert!(decision.actions.contains(&"no_extra_context".to_string()));
    }
}
