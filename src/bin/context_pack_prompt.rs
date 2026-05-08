use anyhow::Context;
use clap::Parser;
use context_reducer_lab::context_pack::{
    ContextCaseKind, ContextPackCase, extract_hard_constraints, render_candidates,
};
use context_reducer_lab::{
    approx_tokens, is_candidate_file, is_generated_path, normalize_slashes, write_markdown_report,
};
use std::path::{Path, PathBuf};
use walkdir::{DirEntry, WalkDir};

#[derive(Debug, Parser)]
struct Args {
    #[arg(long)]
    repo: PathBuf,

    #[arg(long)]
    prompt: String,

    #[arg(long, default_value = "hybrid_turn_pack")]
    variant: String,

    #[arg(long, default_value_t = 16)]
    path_budget: usize,

    #[arg(long)]
    report_name: Option<String>,
}

fn main() -> anyhow::Result<()> {
    let args = Args::parse();
    let repo = args
        .repo
        .canonicalize()
        .with_context(|| format!("failed to resolve {}", args.repo.display()))?;
    let case = prompt_case(&repo, &args.prompt)?;
    let candidate = render_candidates(&case)
        .into_iter()
        .find(|candidate| {
            candidate.variant == args.variant && candidate.path_budget == args.path_budget
        })
        .with_context(|| {
            format!(
                "variant {} with budget {} was not rendered",
                args.variant, args.path_budget
            )
        })?;
    if let Some(report_name) = args.report_name {
        write_markdown_report(&repo, &report_name, &candidate.text)?;
    }
    println!("{}", candidate.text);
    Ok(())
}

fn prompt_case(repo: &Path, prompt: &str) -> anyhow::Result<ContextPackCase> {
    let available_paths = repo_inventory(repo, prompt)?;
    Ok(ContextPackCase {
        case_id: "prompt_case".to_string(),
        kind: ContextCaseKind::RootTurn,
        session_path: "live_prompt".to_string(),
        session_id: "live_prompt".to_string(),
        cwd: repo.display().to_string(),
        prompt: prompt.to_string(),
        baseline_context: prompt.to_string(),
        baseline_tokens: approx_tokens(prompt),
        observed_tool_names: Vec::new(),
        observed_paths: Vec::new(),
        broad_searches: 0,
        shell_output_tokens: 0,
        hard_constraints: extract_hard_constraints(prompt),
        available_paths,
        artifact_sources: Vec::new(),
    })
}

fn repo_inventory(repo: &Path, prompt: &str) -> anyhow::Result<Vec<String>> {
    let mut paths = Vec::new();
    for entry in WalkDir::new(repo)
        .follow_links(false)
        .into_iter()
        .filter_entry(|entry| should_visit_entry(repo, entry, prompt))
        .filter_map(Result::ok)
    {
        if !entry.file_type().is_file() {
            continue;
        }
        let Ok(relative) = entry.path().strip_prefix(repo) else {
            continue;
        };
        let path = normalize_slashes(relative.display().to_string());
        if !is_generated_path(&path)
            && !is_low_value_pack_path(&path, prompt)
            && is_candidate_file(&path)
        {
            paths.push(path);
        }
    }
    paths.sort();
    Ok(paths)
}

fn should_visit_entry(repo: &Path, entry: &DirEntry, prompt: &str) -> bool {
    if entry.depth() == 0 || !entry.file_type().is_dir() {
        return true;
    }
    let Ok(relative) = entry.path().strip_prefix(repo) else {
        return false;
    };
    let path = normalize_slashes(relative.display().to_string());
    !is_generated_path(&path) && !is_low_value_pack_path(&path, prompt)
}

fn is_low_value_pack_path(path: &str, prompt: &str) -> bool {
    let lower = path.to_ascii_lowercase();
    if lower == "reports" || lower.starts_with("reports/") {
        return !prompt_explicitly_mentions_path(prompt, path);
    }
    lower.starts_with("target/")
        || lower.contains("/current_scout_cache/")
        || lower.contains("/op-compare-")
        || lower.starts_with("docs/_generated")
}

fn prompt_explicitly_mentions_path(prompt: &str, path: &str) -> bool {
    let prompt = normalize_slashes(prompt).to_ascii_lowercase();
    let path = normalize_slashes(path).to_ascii_lowercase();
    prompt.contains(&path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn repo_inventory_keeps_explicitly_requested_report_file() {
        let repo = temp_repo("explicit_report");
        fs::create_dir_all(repo.join("reports")).expect("reports dir");
        fs::create_dir_all(repo.join("src")).expect("src dir");
        fs::write(
            repo.join("reports/codex-context-pack-canary-results-2026-05-08.md"),
            "context pack canary results",
        )
        .expect("report");
        fs::write(repo.join("src/context_pack.rs"), "context pack").expect("src");

        let paths = repo_inventory(
            &repo,
            "please inspect reports/codex-context-pack-canary-results-2026-05-08.md",
        )
        .expect("inventory");

        assert!(
            paths.contains(&"reports/codex-context-pack-canary-results-2026-05-08.md".to_string())
        );
        let _ = fs::remove_dir_all(repo);
    }

    #[test]
    fn repo_inventory_prunes_unmentioned_report_files() {
        let repo = temp_repo("prune_report");
        fs::create_dir_all(repo.join("reports")).expect("reports dir");
        fs::create_dir_all(repo.join("src")).expect("src dir");
        fs::write(
            repo.join("reports/codex-context-pack-canary-results-2026-05-08.md"),
            "context pack canary results",
        )
        .expect("report");
        fs::write(repo.join("src/context_pack.rs"), "context pack").expect("src");

        let paths =
            repo_inventory(&repo, "please inspect context pack routing").expect("inventory");

        assert!(paths.contains(&"src/context_pack.rs".to_string()));
        assert!(paths.iter().all(|path| !path.starts_with("reports/")));
        let _ = fs::remove_dir_all(repo);
    }

    fn temp_repo(name: &str) -> PathBuf {
        let suffix = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("time")
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "context-reducer-lab-{name}-{}-{suffix}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).expect("temp repo");
        path
    }
}
