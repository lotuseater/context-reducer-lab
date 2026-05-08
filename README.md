# Context Reducer Lab

`context-reducer-lab` is a fast Rust workspace for testing token-saving and
context-narrowing ideas before they are promoted into the local Codex checkout.
The lab exists so candidates can be scored, compared, discarded, or hardened
without waiting on the slower `open_ai/codex` build cycle.

The core rule is simple: reduced output is only useful when it preserves the
operation's intent. A compact packet can be a direct prompt modifier, a shadow
signal, an explicit tool, or an artifact-backed helper, but it should not hide
raw evidence when the original task needs exact command output, exact source, or
full logs.

## Project Layout

- `src/lib.rs` contains shared reducers, scoring helpers, operation-intent
  policy, path parsing, and compact path/list rendering.
- `src/context_pack.rs` contains the context-pack parser, renderer, replay
  scorer, and tests for prompt-shaping variants such as
  `graphify_scout_pack`, `gsd2_artifact_pack`, and symbol-style packs.
- `src/bin/` contains the executable lab harnesses.
- `cases/default_cases.json` defines the main multi-repo reducer suite cases.
- `reports/` contains committed summary evidence. Public reports must stay
  sanitized; raw local Codex sessions, prompt text, JSONL traces, bulky per-run
  directories, and local canary logs should remain untracked.
- `src/dab_bridge_windows.ps1` is the Windows Desktop Automation Bridge
  prototype used by DAB canaries.

## Main Harnesses

- `run_suite` runs the broad reducer suite across search, read, listing, git,
  process, first-moves, repo-map, artifact, and strategy candidates.
- `op_compare` compares current raw operations, current Codex-like operations,
  and lab alternatives on the same cases.
- `serena_compare` compares real Serena symbol/search probes against
  `graphify_scout`, `first_moves`, raw `rg`, and `search_text`.
- `context_pack_compare` replays sanitized Codex session shapes to evaluate
  context-pack prompt modifiers.
- `context_pack_prompt` generates a live repo-local context pack for canary
  Codex runs.
- `strategy_compare` evaluates higher-level ideas such as artifact handles,
  graph/wiki narrowing, scoped instructions, and distillation by use case.
- `search_text_lab`, `scout_lab`, `file_outline_lab`, and
  `shadow_digest_lab` are focused prototypes for individual reducer families.
- `dab_canary` exercises the local DAB bridge and app/window canary paths.

Common commands:

```powershell
cargo test --release -j 1
cargo run --release --bin run_suite -- --help
cargo run --release --bin op_compare -- --help
cargo run --release --bin serena_compare -- --help
cargo run --release --bin context_pack_compare -- --help
cargo run --release --bin context_pack_prompt -- --help
```

Use `--help` first because report names, repo roots, and case inputs change
between iterations.

## Promotion State

Directly promoted:

- `graphify_scout_pack`: a prompt-visible context pack with exact candidate
  paths, freshness text, and explicit instructions to read exact files before
  editing. It is the only context-shaping prompt modifier currently promoted
  from this lab.

Shadow-only or explicit-tool candidates:

- `rg_file_set_digest`, `rg_count_digest`, `rg_json_digest`,
  `select_string_digest`, and `search_text` help route search-heavy work, but
  they do not replace raw grep output when line evidence or exhaustive matches
  are required.
- `file_outline`, `file_excerpt_digest`, and `read_file_slice` help choose
  where to read next, but editing still requires exact source reads.
- `rg_files_compact` and `directory_listing_compact` are useful for repo
  orientation, not for scripts or exact file inventories.
- `git_changed_files`, `git_name_status_compact`, `git_numstat_compact`,
  `git_history_digest`, and narrow `git_diffstat_compact` variants are useful
  summaries. Exact review still needs the raw diff or log.
- `process_table_compact` is useful for runtime/build-collision orientation,
  but PID automation still needs raw process output.
- `session_find`, `session_discovery_compact`, first-moves, and repo-scout
  variants are routing hints, not answers.

Needs artifact support:

- `gsd2_artifact_pack` / `artifact_handle_digest`, `run_check_digest`,
  `diff_hunk_summary`, `git_filtered_diff_digest`, and
  `conversation_research_distillate` need durable artifact APIs such as
  `artifact_read` and `artifact_search` before they can safely replace pasted
  logs, diffs, or long transcripts.

Lab-only, oracle, or discarded:

- `required_path_overlay` is an oracle upper bound that uses lab answer labels.
  It is useful for judging headroom, not runtime evidence.
- Weak status/worktree reducers such as `git_status_compact` and
  `git_worktree_summary` were removed from active promotion because they do not
  improve enough over the raw commands.

## Reports

The most useful committed evidence files are:

- `reports/context-reducer-suite-2026-05-08.md`: broad reducer decisions and
  operation-intent policy.
- `reports/op-compare-2026-05-08-current-merge2.md`: current-operation
  comparison against lab variants.
- `reports/repo-process-compare-2026-05-08.md`: expanded repo-map and
  process-table evidence.
- `reports/codex-command-usage-2026-05-08.md`: command families found in recent
  Codex usage and how they map to reducer opportunities.
- `reports/codex-context-pack-canary-results-2026-05-08.md`: live canary
  results that justified direct promotion of `graphify_scout_pack`.
- `reports/codex-context-pack-compare-2026-05-08.md`: sanitized aggregate replay
  results for context-pack variants.
- `reports/serena-install-benchmark-decision-2026-05-08.md`: local Serena
  install, symbol/search benchmark, and the decision not to promote Serena into
  Codex by default.
- `reports/serena-compare-2026-05-08.md`: detailed Serena vs graphify,
  first-moves, raw `rg`, and `search_text` benchmark records.

Do not commit raw `~/.codex/sessions` data, local prompt text, private session
paths, `.first_moves.db`, large report subdirectories, JSONL logs, or raw DAB
canary artifacts.

## Codex Integration Map

The lab promoted or informed the following areas in the sibling Codex checkout,
`open_ai/codex`:

- Context packs:
  - `codex-rs/context-pack` contains the Rust implementation of
    `graphify_scout_pack`.
  - `codex-rs/core/src/session/first_moves.rs` combines context packs with
    first-moves context for fresh turns and explicit later repo-routing turns.
  - `codex-rs/core/src/tools/handlers/multi_agents_v2/spawn.rs` prepends a
    context pack to eligible subagent prompts after spawn policy passes.
- Context operations:
  - `codex-rs/context-ops-impl` holds fast-testable `search_text` and
    `file_outline` implementations.
  - `codex-rs/core/src/tools/handlers/context_ops.rs` wires those operations
    into Codex handlers.
  - `codex-rs/tools/src/context_ops.rs` defines the public tool specs.
- Shell replacement shadows:
  - `codex-rs/replacement-shadow` contains shell classifier and digest
    rendering logic for search, git, process, run-check, read/listing, and
    related shadow candidates.
  - `codex-rs/core/src/tools/handlers/replacement_shadow.rs` handles core
    runtime integration and shadow logging.
- Repo scout and first moves:
  - `codex-rs/repo-context-scout` contains the native repo scout packet logic.
  - `codex-rs/first-moves` contains the native first-moves predictor,
    formatting, storage, and shadow comparison work.
  - `codex-rs/tools/src/repo_context_scout.rs` and
    `codex-rs/tools/src/first_moves.rs` expose the tool specs.
- Agent policy:
  - `codex-rs/agent-policy` includes MultiAgentV2 policy checks influenced by
    the lab's scout/first-moves work, especially the requirement that explorer
    agents carry real scout evidence instead of broad ungrounded exploration.
- DAB findings:
  - `src/dab_bridge_windows.ps1` and `dab_canary` remain lab prototypes. Only
    specific hardened behavior should be ported into Codex desktop automation
    code after separate canary verification.

## Working Rules

- Prefer release tests: `cargo test --release -j 1`.
- Keep large or private artifacts local.
- Treat lab reports as evidence only after parser/scoring tests are green.
- Keep oracle variants out of runtime promotion decisions.
- For lossy reducers, require raw fallback or artifact reopen/search before
  any direct replacement.
- When promoting to Codex, keep changes small and fast-testable where possible;
  this is why context-pack, context-ops, replacement-shadow, repo-scout, and
  first-moves logic live in smaller Codex crates.
