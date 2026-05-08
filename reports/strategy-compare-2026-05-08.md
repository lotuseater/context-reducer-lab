# Strategy Comparison

- schema: `context_reducer_strategy_compare_v1`
- timestamp: `1778222090`
- sessions root: `C:\Users\Oleh\.codex\sessions`
- sessions scanned: 80
- shell commands paired with outputs: 37251
- base instruction tokens observed: 236208

## Command Evidence

| family | commands | command tokens | output tokens |
| --- | ---: | ---: | ---: |
| `check_build` | 1259 | 22924 | 1194226 |
| `git_diff` | 2578 | 80611 | 2735906 |
| `git_history` | 633 | 12146 | 452291 |
| `git_status` | 2207 | 23644 | 583489 |
| `gui_dab` | 176 | 12029 | 321780 |
| `listing_inventory` | 1543 | 64453 | 834022 |
| `other` | 11126 | 725383 | 12428681 |
| `process_runtime` | 723 | 29721 | 262741 |
| `read_excerpt` | 9090 | 203056 | 12439163 |
| `read_full` | 1769 | 34150 | 2319149 |
| `search` | 5983 | 244463 | 10625861 |
| `session_discovery` | 164 | 20260 | 753421 |

## Strategy Decisions

| strategy | borrowed from | use cases | evidence commands | output tokens | state | blocker |
| --- | --- | --- | ---: | ---: | --- | --- |
| `artifact_chain` | GSD2 | build/test diagnostics; long search/log output; long-session resume | 10617 | 15761705 | `shadow_artifact_required` | native artifact_read and artifact_search APIs |
| `context_index` | Graphify / CodeSight / Aider repo map | cold-start discovery; architecture orientation; review blast-radius | 19018 | 26670486 | `shadow_only` | fast invalidation, source-path evidence, and raw-read fallback |
| `semantic_symbol` | Serena | code-edit localization; references; API surface review | 19420 | 28120079 | `shadow_only` | language-server freshness and precise source locations |
| `context_compiler` | SR2 | stable prompt prefix; budget trace; fallback-aware context packing | 0 | 236208 | `prompt_scope_candidate` | hard safety gate for mandatory instructions and layer freshness |
| `instruction_shards` | Aspens | repo/path scoped instructions; skill activation; tool-specific rules | 0 | 236208 | `prompt_scope_candidate` | authoritative shard source and always-on policy separation |
| `distillate` | BMAD | research synthesis; long-session resume; handoff | 17006 | 26137594 | `needs_artifact` | source artifact handles and required-fact checks |
| `snapshot_preview` | Repomix | handoff; review context bundle; selected-context preview | 18385 | 26218195 | `shadow_tool_candidate` | incremental freshness checks and raw file fallback |

## Use-Case Notes

- `artifact_chain` is useful when raw command output is large but must remain recoverable by handle; not for small exact outputs or direct replacement without artifact_read/search. Test via: replay recent sessions and compare raw output tokens with digest+artifact handles.
- `context_index` is useful when choosing first reads or narrowing broad repo exploration from prompt terms; not for freshness-sensitive edits unless dirty/index invalidation is proven. Test via: shadow first_moves/scout records against later file-hit telemetry.
- `semantic_symbol` is useful when a symbol/reference answer can route the next exact read; not for editing without opening exact source or when language services are stale. Test via: compare symbol packets against grep+read sequences in Rust cases.
- `context_compiler` is useful when the same instruction/history layers are repeated across turns; not for removing mandatory policy text or hiding tool outputs. Test via: record prompt-layer token deltas and fallback reasons in real sessions.
- `instruction_shards` is useful when large global instructions can be replaced by exact scoped shards; not for policy or safety rules that must always load. Test via: shadow selected shard set per turn and compare with files/tools touched.
- `distillate` is useful when a consumer-specific brief avoids replaying long prior work; not for quote-level transcript recovery or source-free decisions. Test via: replay recent session summaries against actual follow-up file/tool hits.
- `snapshot_preview` is useful when a bounded snapshot is cheaper than repeated broad file reads; not for live editing unless the snapshot exposes exact freshness/source metadata. Test via: compare selected snapshot token tree with raw file-read chains.