# Prompt Reduce Lab

- cases: 16
- artifact dir: `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\reports\prompt-reduce-artifacts-1778888525`
- original tokens: 10702312
- reduced tokens: 3009052
- saved tokens: 7693260 (71.9%)
- forbidden reductions: 0
- artifacts: 6719

## Reduced Reasons

- `command_log_digest`: 1767
- `compiler_diagnostic_digest`: 65
- `diff_hunk_digest`: 246
- `duplicate_block`: 358
- `json_digest`: 58
- `path_inventory`: 221
- `plan_review_prompt`: 75
- `proposed_plan_digest`: 171
- `search_result_digest`: 483
- `self_review_inventory`: 30
- `source_read_digest`: 3245

## Cases

| case | items | saved tokens | saved % | artifacts | forbidden | reduced packet |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| `path_inventory_fixture` | 2 | 0 | 0.0 | 0 | 0 | `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\reports\prompt-reduce-artifacts-1778888525\path_inventory_fixture-reduced-packet.json` |
| `self_review_fixture` | 1 | 0 | 0.0 | 0 | 0 | `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\reports\prompt-reduce-artifacts-1778888525\self_review_fixture-reduced-packet.json` |
| `json_tool_fixture` | 1 | 0 | 0.0 | 0 | 0 | `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\reports\prompt-reduce-artifacts-1778888525\json_tool_fixture-reduced-packet.json` |
| `diff_preserve_fixture` | 1 | 0 | 0.0 | 0 | 0 | `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\reports\prompt-reduce-artifacts-1778888525\diff_preserve_fixture-reduced-packet.json` |
| `session-rollout-2026-05-15T22-24-05-019e2d18-91aa-7fe2-b5d8-307e3d17545e` | 497 | 388558 | 70.5 | 364 | 0 | `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\reports\prompt-reduce-artifacts-1778888525\session-rollout-2026-05-15T22-24-05-019e2d18-91aa-7fe2-b5d8-307e3d17545e-reduced-packet.json` |
| `session-rollout-2026-05-14T00-10-12-019e232d-007e-7530-bf2b-d545a37d83d5` | 3102 | 2663838 | 73.4 | 2072 | 0 | `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\reports\prompt-reduce-artifacts-1778888525\session-rollout-2026-05-14T00-10-12-019e232d-007e-7530-bf2b-d545a37d83d5-reduced-packet.json` |
| `session-rollout-2026-05-16T01-16-24-019e2db6-51ea-7a11-aa71-39c1fc7272d2` | 4 | 0 | 0.0 | 0 | 0 | `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\reports\prompt-reduce-artifacts-1778888525\session-rollout-2026-05-16T01-16-24-019e2db6-51ea-7a11-aa71-39c1fc7272d2-reduced-packet.json` |
| `session-rollout-2026-05-12T22-59-43-019e1dc6-1ed3-7463-b56e-59986d56b7fd` | 2620 | 1830748 | 71.4 | 1782 | 0 | `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\reports\prompt-reduce-artifacts-1778888525\session-rollout-2026-05-12T22-59-43-019e1dc6-1ed3-7463-b56e-59986d56b7fd-reduced-packet.json` |
| `session-rollout-2026-05-16T00-48-31-019e2d9c-cbbd-79b0-8a12-9c37ddab80bd` | 4 | 0 | 0.0 | 0 | 0 | `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\reports\prompt-reduce-artifacts-1778888525\session-rollout-2026-05-16T00-48-31-019e2d9c-cbbd-79b0-8a12-9c37ddab80bd-reduced-packet.json` |
| `session-rollout-2026-05-15T22-21-42-019e2d16-5eeb-73b2-8da8-0933b123c841` | 203 | 174627 | 68.3 | 142 | 0 | `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\reports\prompt-reduce-artifacts-1778888525\session-rollout-2026-05-15T22-21-42-019e2d16-5eeb-73b2-8da8-0933b123c841-reduced-packet.json` |
| `session-rollout-2026-05-15T23-26-26-019e2d51-a639-7ef2-a808-686cb5b26b04` | 22 | 12916 | 67.4 | 13 | 0 | `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\reports\prompt-reduce-artifacts-1778888525\session-rollout-2026-05-15T23-26-26-019e2d51-a639-7ef2-a808-686cb5b26b04-reduced-packet.json` |
| `session-rollout-2026-05-15T23-08-55-019e2d41-9c33-7501-9d55-f8455e9e2a2b` | 23 | 21786 | 71.2 | 13 | 0 | `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\reports\prompt-reduce-artifacts-1778888525\session-rollout-2026-05-15T23-08-55-019e2d41-9c33-7501-9d55-f8455e9e2a2b-reduced-packet.json` |
| `session-rollout-2026-05-15T23-08-56-019e2d41-9dec-7db0-b318-ce8fc34563a4` | 30 | 25873 | 66.3 | 18 | 0 | `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\reports\prompt-reduce-artifacts-1778888525\session-rollout-2026-05-15T23-08-56-019e2d41-9dec-7db0-b318-ce8fc34563a4-reduced-packet.json` |
| `session-rollout-2026-05-13T22-20-17-019e22c8-60de-7843-ad6e-813ef4f6521e` | 3471 | 2425602 | 71.7 | 2179 | 0 | `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\reports\prompt-reduce-artifacts-1778888525\session-rollout-2026-05-13T22-20-17-019e22c8-60de-7843-ad6e-813ef4f6521e-reduced-packet.json` |
| `session-rollout-2026-05-15T22-40-41-019e2d27-c333-7780-8321-8533a29e85f0` | 83 | 75098 | 70.2 | 69 | 0 | `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\reports\prompt-reduce-artifacts-1778888525\session-rollout-2026-05-15T22-40-41-019e2d27-c333-7780-8321-8533a29e85f0-reduced-packet.json` |
| `session-rollout-2026-05-15T22-40-57-019e2d28-00e7-7623-94f1-bc05336b03b3` | 89 | 74214 | 69.5 | 67 | 0 | `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\reports\prompt-reduce-artifacts-1778888525\session-rollout-2026-05-15T22-40-57-019e2d28-00e7-7623-94f1-bc05336b03b3-reduced-packet.json` |