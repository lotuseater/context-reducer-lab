# Serena Install And Benchmark Decision

- date: 2026-05-08
- Serena repo: `C:\Users\Oleh\Documents\GitHub\agent-context-tools-lab\serena`
- benchmark report: `reports/serena-compare-2026-05-08.md`
- recent-talk scan: `reports/use-case-family-scan-2026-05-08.md`

## Install Result

The old system install was `serena-agent v0.1.4` and was shadowed by copied
shims under `C:\Users\Oleh\bin`.

Actions completed:

- Backed up old `serena.exe` and `serena-mcp-server.exe` to
  `C:\Users\Oleh\bin\codex-backups\serena-20260508-140806`.
- Ran `uv tool uninstall serena-agent`.
- Installed the local checkout with `uv tool install --force --editable -p 3.13 .`.
- Refreshed the shadowing `C:\Users\Oleh\bin\serena.exe` and added
  `serena-hooks.exe`.
- Backed up and removed stale old-package shims for `serena-mcp-server.exe`
  and `index-project.exe` under
  `C:\Users\Oleh\bin\codex-backups\serena-shadow-cleanup-20260508-141006`.

Verification:

- `uv tool list --show-paths` reports `serena-agent v1.2.0`.
- `where serena` resolves `C:\Users\Oleh\bin\serena.exe` first and
  `C:\Users\Oleh\.local\bin\serena.exe` second.
- `serena --version` reports `Serena 1.2.0-ab98ea67-dirty`.
- `serena start-mcp-server --help` is available through the new CLI.

## Evidence Read

Existing lab evidence already favored `graphify_scout_pack` for prompt-visible
context routing and explicitly said not to promote standalone
`serena_symbol_pack` yet. The Codex Serena doc said Serena had not been run
against the Codex checkout and should be benchmarked against `rg`,
`first_moves`, and the existing scout paths before adoption.

Recent local Codex talks show repeated context-routing and token-saving work:
the use-case scan found strong family counts for `first_moves`, `graphify`,
`token saving`, `context-pack`, and `serena`. The scan supports benchmarking
Serena for code-search and symbol-navigation use cases, but it is not proof that
Serena should become a default Codex dependency.

## Benchmark Added

New artifacts:

- `cases/serena_benchmark_cases.json`
- `scripts/serena_symbol_probe.py`
- `src/bin/serena_compare.rs`
- `reports/serena-compare-2026-05-08.{json,md}`

The benchmark compares:

- broad context routing: `first_moves`, `graphify_scout`, `serena`,
  `hybrid_graphify_serena`
- code search: `rg_raw_search`, `search_text`, `serena_search_tool`,
  `serena_search_symbol_chain`

Positive cases cover Codex context-pack/session/spawn symbols, Codex
MultiAgentV2 scout-policy symbols, Serena's Python symbol tools, and the lab's
context-pack renderers. Negative cases cover docs/report work, exact-file work,
bootstrap/config work, broad common search terms, and short continuation
prompts.

## Result

Do not promote Serena into `open_ai/codex` as a default context-routing tool.

The best broad context result remains `graphify_scout`:

- `graphify_scout`: 81.2% positive coverage
- `hybrid_graphify_serena`: 81.2% positive coverage, no improvement over
  graphify, one negative-case injection, max latency around 20s
- standalone `serena`: 12.5% positive coverage

Do not add a Codex `serena_search_tool` yet.

The search benchmark shows that current `search_text` is stronger for the
Codex use cases:

- `search_text`: 91.7% positive code-search coverage
- `serena_search_tool`: 25.0% positive code-search coverage
- `serena_search_symbol_chain`: 25.0% positive code-search coverage

Serena search did succeed on Serena's own Python code case, but timed out or
missed the Codex Rust cases. The symbol chain also failed when language-server
startup was incomplete or slow. That makes Serena useful as an optional
specialized/manual tool after a project is known to be warm and healthy, but not
as a default Codex operation replacement.

## Decision

No changes were promoted into `C:\Users\Oleh\Documents\GitHub\open_ai\codex`.

Recommended follow-up direction, if this is revisited, is not to depend on
Serena directly. A future Codex-native Rust tool should borrow only the proven
idea: a gated symbol/search route after `graphify_scout` or `search_text`
already found candidate files, with exact source reads still required before
edits.
