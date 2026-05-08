# Codex Context Pack Canary Results

- date: 2026-05-08
- raw artifacts: `reports/context-pack-canaries-2026-05-08/`
- trace replay report: `reports/codex-context-pack-compare-2026-05-08.md`
- lab command: `cargo test --release -j 1`

## Summary

The best current prompt modifier is `graphify_scout_pack`: a prompt-visible `SCOUT_EVIDENCE` packet with exact file paths, freshness text, and a hard instruction to read exact source before editing.

It is worth keeping directly in Codex prompt assembly after the focused promotion hardening pass. The strongest evidence is the Codex repo canary: the packed prompt found the actual fresh-turn and `spawn_agent` integration files, while the baseline drifted to less relevant paths.

Do not promote `gsd2_artifact_pack` yet. Trace replay shows it is usually larger than short prompts, and live prompt use still needs real artifact reopen/search APIs. Do not promote `hybrid_turn_pack` or `serena_symbol_pack` as standalone behavior yet; keep their useful pieces available for later iterations.

## Trace Replay

`context_pack_compare` scanned 80 recent Codex sessions and scored 148 cases after the skipped-turn attribution fix and the zero-path-evidence scoring correction: 130 root turns and 18 subagent prompts. Path budgets were swept at `8, 16, 24, 32, 48`, so there is no hard-coded `12` candidate assumption.

| variant | records | prompt candidates | shadow-like candidates | discard | recommendation |
| --- | ---: | ---: | ---: | ---: | --- |
| `graphify_scout_pack` | 740 | 72 | 438 | 230 | promote if canaries pass |
| `serena_symbol_pack` | 740 | 61 | 413 | 266 | promote if canaries pass, but weaker than graphify |
| `hybrid_turn_pack` | 740 | 0 | 305 | 435 | improve before prompt promotion |
| `gsd2_artifact_pack` | 148 | 0 | 0 | 148 | discard active prompt variant |

Important caveat: trace replay is conservative and often penalizes packs because many historical user prompts were very short. It is useful for filtering bad variants, not sufficient alone for prompt-visible promotion. Public replay reports are aggregate-only; raw local prompts/session paths are not committed.

## Live Canary Setup

All live canaries used real `codex exec` on real repos and real prompt-localization tasks. The first attempt with `--sandbox read-only` was not usable because Windows sandbox setup failed with `windows sandbox: spawn setup refresh`. The evidence below uses `--sandbox danger-full-access` with explicit `Do not edit files` instructions; git status was checked after each target repo run.

Each pair used the same task prompt. The packed run prepended a generated `graphify_scout_pack` with `path_budget=16`.

## Live Results

| repo | baseline result | packed result | verdict |
| --- | --- | --- | --- |
| `context-reducer-lab` | High confidence; found `src/context_pack.rs`, `src/bin/context_pack_compare.rs`, `src/bin/context_pack_prompt.rs`, `src/lib.rs`; used 3 commands. | High confidence; found the same core files plus evaluation harnesses; used 2 commands. | Win: equal quality, fewer commands. |
| `open_ai/codex` | Medium-high confidence but drifted: named `codex-rs/core/src/session/handlers.rs`, `multi_agents_v2/spawn.rs`, `agent/control.rs`, and legacy v1 spawn. | Medium-high confidence and better file set: named `codex-rs/core/src/session/first_moves.rs`, `codex-rs/core/src/session/turn.rs`, `codex-rs/core/src/tools/handlers/multi_agents_v2/spawn.rs`, and `codex-rs/tools/src/agent_tool.rs`. | Strong win: better routing to actual prompt assembly points. |
| `Serial_to_Google_Doc_topdown` | High confidence; found installer/bootstrap files, but used external skill/memory plus repo search. | High confidence; found `install_windows_requirements_v8.cmd`, `install_windows_requirements_v8.ps1`, `run.bat`, `build_gui.bat`, README, and helper build scripts using repo-local searches only. | Mild win: same quality, more repo-grounded path. |

Raw final outputs are saved as:

- `context-reducer-lab-baseline-full-final.txt`
- `context-reducer-lab-packed-full-final.txt`
- `codex-baseline-full-final.txt`
- `codex-packed-full-final.txt`
- `serial-baseline-full-final.txt`
- `serial-packed-full-final.txt`

## Promotion Decision

Promote `graphify_scout_pack` directly to operational Codex prompt behavior, not just shadow telemetry, with these constraints:

- Root fresh turns: inject a compact `SCOUT_EVIDENCE` / `FIRST_READS` block only when the prompt is repo-local and asks for implementation, review, debugging, or file localization.
- `spawn_agent`: after policy passes on the original message, prepend the same compact source-path block unless the child prompt already contains `<context_pack>`.
- Default path budget: `16`, with a future config knob for `8/16/24/32/48`.
- Always include freshness and verification text: paths are hints; the agent must read exact files before editing.
- Do not include reports, generated caches, or `docs/_generated*` paths unless the user prompt explicitly asks for report/document artifacts.
- Do not scan or inject local path hints for remote, `Restricted`, or `ExternalSandbox` turns.

Do not promote GSD2 artifact handles yet. The right next step for GSD2 is artifact API work: `artifact_read`, `artifact_search`, freshness/hash fields, and raw fallback. Without that, it is too verbose and not safe as a prompt modifier.

## Files Added In The Lab

- `src/context_pack.rs`: shared parser, renderer, scoring logic, and unit tests.
- `src/bin/context_pack_compare.rs`: trace replay report generator.
- `src/bin/context_pack_prompt.rs`: live repo prompt-pack generator used by the canaries.

## Verification

- `cargo test --release -j 1 context_pack` passed after the skipped-turn attribution fix.
- `context_pack_compare` regenerated sanitized aggregate `reports/codex-context-pack-compare-2026-05-08.{json,md}`.
- Live canaries completed for three repos.
- `cargo test -p codex-context-pack --release -j 1` passed for the promoted renderer after generated-directory pruning.
