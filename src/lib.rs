use anyhow::Context;
use serde::Serialize;
use std::collections::BTreeSet;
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
