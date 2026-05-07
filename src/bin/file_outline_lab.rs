use anyhow::Context;
use clap::Parser;
use context_reducer_lab::{
    append_jsonl, approx_tokens, current_lab_root, normalize_slashes, repo_label, timestamp_label,
    write_json_report, write_markdown_report,
};
use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Parser, Debug)]
struct Args {
    #[arg(long)]
    repo: PathBuf,
    #[arg(long = "file")]
    files: Vec<String>,
    #[arg(long, default_value_t = 200)]
    max_items: usize,
    #[arg(long, default_value = "file_outline_lab")]
    report_name: String,
    #[arg(long)]
    json: bool,
}

#[derive(Debug, Clone, Serialize)]
struct FileReport {
    path: String,
    language: String,
    raw_tokens: usize,
    outline_tokens: usize,
    compression_percent: f64,
    item_count: usize,
    omitted_items_lower_bound: usize,
    fallback_required: bool,
    verdict: String,
    outline: String,
}

#[derive(Debug, Clone, Serialize)]
struct OutlineReport {
    schema: &'static str,
    timestamp: String,
    repo: String,
    max_items: usize,
    files: Vec<FileReport>,
    verdict: String,
}

fn main() -> anyhow::Result<()> {
    let args = Args::parse();
    let repo = args
        .repo
        .canonicalize()
        .with_context(|| format!("repo does not exist: {}", args.repo.display()))?;
    let mut files = Vec::new();
    for file in &args.files {
        files.push(outline_file(&repo, file, args.max_items)?);
    }
    let verdict = if files
        .iter()
        .all(|file| file.verdict == "pass" || file.verdict == "lossy_needs_fallback")
    {
        "pass_shadow_only"
    } else {
        "needs_improvement"
    }
    .to_string();
    let report = OutlineReport {
        schema: "context_reducer_lab.file_outline.v1",
        timestamp: timestamp_label(),
        repo: repo_label(&repo),
        max_items: args.max_items,
        files,
        verdict,
    };
    let lab_root = current_lab_root()?;
    write_json_report(&lab_root, &args.report_name, &report)?;
    write_markdown_report(&lab_root, &args.report_name, &markdown_report(&report))?;
    append_jsonl(&lab_root, "file_outline_lab", &report)?;
    if args.json {
        println!("{}", serde_json::to_string_pretty(&report)?);
    } else {
        println!("{}", markdown_report(&report));
    }
    Ok(())
}

fn outline_file(repo: &Path, relative_path: &str, max_items: usize) -> anyhow::Result<FileReport> {
    let path = repo.join(relative_path);
    let content =
        fs::read_to_string(&path).with_context(|| format!("failed to read {}", path.display()))?;
    let language = language_for_path(relative_path);
    let all_items = outline_items(&content, &language);
    let has_any_imports = all_items.iter().any(|item| is_import_line(&item.text));
    let omitted_items_lower_bound = all_items.len().saturating_sub(max_items);
    let shown_items = all_items.into_iter().take(max_items).collect::<Vec<_>>();
    let outline = render_outline(
        relative_path,
        &language,
        content.lines().count(),
        shown_items.len(),
        omitted_items_lower_bound,
        &shown_items,
    );
    let raw_tokens = approx_tokens(&content);
    let outline_tokens = approx_tokens(&outline);
    let compression_percent = if raw_tokens == 0 {
        0.0
    } else {
        outline_tokens as f64 * 100.0 / raw_tokens as f64
    };
    let has_main_declarations = shown_items
        .iter()
        .any(|item| is_declaration_line(&item.text, &language));
    let has_imports_or_not_needed =
        !has_any_imports || shown_items.iter().any(|item| is_import_line(&item.text));
    let compression_ok = raw_tokens < 1000 || compression_percent <= 25.0;
    let verdict = if compression_ok && has_main_declarations && has_imports_or_not_needed {
        "lossy_needs_fallback"
    } else {
        "needs_improvement"
    }
    .to_string();
    Ok(FileReport {
        path: normalize_slashes(relative_path),
        language,
        raw_tokens,
        outline_tokens,
        compression_percent,
        item_count: shown_items.len(),
        omitted_items_lower_bound,
        fallback_required: true,
        verdict,
        outline,
    })
}

fn is_import_line(line: &str) -> bool {
    line.starts_with("use ")
        || line.starts_with("import ")
        || line.starts_with("from ")
        || line.starts_with("#include")
        || line.starts_with("using ")
        || line.starts_with("Import-Module")
}

fn is_declaration_line(line: &str, language: &str) -> bool {
    match language {
        "cpp" => {
            line.starts_with("class ")
                || line.starts_with("struct ")
                || line.starts_with("enum ")
                || looks_like_cpp_function(line)
        }
        _ => {
            line.contains("fn ")
                || line.contains("def ")
                || line.contains("class ")
                || line.contains("function ")
                || line.contains("struct ")
                || line.contains("enum ")
                || line.contains("interface ")
        }
    }
}

#[derive(Debug, Clone)]
struct OutlineItem {
    line: usize,
    text: String,
}

fn outline_items(content: &str, language: &str) -> Vec<OutlineItem> {
    if language == "cpp" {
        return outline_cpp_items(content);
    }
    content
        .lines()
        .enumerate()
        .filter_map(|(index, line)| {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                return None;
            }
            is_outline_line(trimmed, language).then(|| OutlineItem {
                line: index + 1,
                text: trimmed.to_string(),
            })
        })
        .collect()
}

fn outline_cpp_items(content: &str) -> Vec<OutlineItem> {
    let mut items = Vec::new();
    let mut brace_depth = 0usize;
    for (index, line) in content.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let include_line = trimmed.starts_with("#include")
            || trimmed.starts_with("namespace ")
            || trimmed.starts_with("class ")
            || trimmed.starts_with("struct ")
            || trimmed.starts_with("enum ");
        let function_line = brace_depth <= 1 && looks_like_cpp_function(trimmed);
        if include_line || function_line {
            items.push(OutlineItem {
                line: index + 1,
                text: trimmed.to_string(),
            });
        }
        brace_depth = update_brace_depth(brace_depth, trimmed);
    }
    items
}

fn update_brace_depth(depth: usize, line: &str) -> usize {
    let opens = line.chars().filter(|ch| *ch == '{').count();
    let closes = line.chars().filter(|ch| *ch == '}').count();
    depth.saturating_add(opens).saturating_sub(closes)
}

fn is_outline_line(line: &str, language: &str) -> bool {
    match language {
        "rust" => {
            line.starts_with("use ")
                || line.starts_with("mod ")
                || line.starts_with("pub mod ")
                || line.contains(" fn ")
                || line.starts_with("fn ")
                || line.starts_with("pub fn ")
                || line.starts_with("pub async fn ")
                || line.starts_with("async fn ")
                || line.starts_with("struct ")
                || line.starts_with("pub struct ")
                || line.starts_with("enum ")
                || line.starts_with("pub enum ")
                || line.starts_with("trait ")
                || line.starts_with("pub trait ")
                || line.starts_with("impl ")
                || line.starts_with("macro_rules!")
        }
        "powershell" => {
            line.starts_with("using ")
                || line.starts_with("Import-Module")
                || line.starts_with("param(")
                || line.starts_with("function ")
                || line.starts_with("class ")
        }
        "cpp" => {
            line.starts_with("#include")
                || line.starts_with("namespace ")
                || line.starts_with("class ")
                || line.starts_with("struct ")
                || line.starts_with("enum ")
                || looks_like_cpp_function(line)
        }
        "python" => {
            line.starts_with("import ")
                || line.starts_with("from ")
                || line.starts_with("class ")
                || line.starts_with("def ")
                || line.starts_with("async def ")
        }
        "typescript" => {
            line.starts_with("import ")
                || line.starts_with("export ")
                || line.starts_with("class ")
                || line.starts_with("interface ")
                || line.starts_with("type ")
                || line.starts_with("function ")
                || line.contains("=>")
        }
        _ => false,
    }
}

fn looks_like_cpp_function(line: &str) -> bool {
    if !line.contains('(') || !line.contains(')') {
        return false;
    }
    if line.starts_with("if ")
        || line.starts_with("for ")
        || line.starts_with("while ")
        || line.starts_with("switch ")
        || line.starts_with("return ")
    {
        return false;
    }
    line.ends_with('{') || line.ends_with(';')
}

fn render_outline(
    path: &str,
    language: &str,
    line_count: usize,
    item_count: usize,
    omitted_items_lower_bound: usize,
    items: &[OutlineItem],
) -> String {
    let mut lines = vec![
        "file_outline_lab".to_string(),
        format!("path: {}", normalize_slashes(path)),
        format!("language: {language}"),
        format!("lines: {line_count}"),
        format!("items: {item_count}"),
        "fallback_required: true".to_string(),
        "fallback_reason: outline_is_lossy".to_string(),
    ];
    if omitted_items_lower_bound > 0 {
        lines.push(format!(
            "items_omitted_lower_bound: {omitted_items_lower_bound}"
        ));
    }
    for item in items {
        lines.push(format!("L{} {}", item.line, item.text));
    }
    lines.join("\n")
}

fn language_for_path(path: &str) -> String {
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
    } else if lower.ends_with(".ts") || lower.ends_with(".tsx") {
        "typescript"
    } else {
        "unknown"
    }
    .to_string()
}

fn markdown_report(report: &OutlineReport) -> String {
    let mut lines = vec![
        "# File Outline Lab".to_string(),
        String::new(),
        format!("- repo: `{}`", report.repo),
        format!("- verdict: `{}`", report.verdict),
        String::new(),
        "| file | language | raw tokens | outline tokens | compression | verdict |".to_string(),
        "| --- | --- | ---: | ---: | ---: | --- |".to_string(),
    ];
    for file in &report.files {
        lines.push(format!(
            "| `{}` | {} | {} | {} | {:.1}% | `{}` |",
            file.path,
            file.language,
            file.raw_tokens,
            file.outline_tokens,
            file.compression_percent,
            file.verdict
        ));
    }
    lines.join("\n")
}
