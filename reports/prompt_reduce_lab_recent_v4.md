# Prompt Reduce Lab

- cases: 16
- artifact dir: `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\reports\prompt-reduce-artifacts-1778883049`
- original tokens: 10516312
- reduced tokens: 3314455
- saved tokens: 7201857 (68.5%)
- forbidden reductions: 0
- artifacts: 6509

## Reduced Reasons

- `command_log_digest`: 2376
- `compiler_diagnostic_digest`: 65
- `diff_hunk_digest`: 228
- `duplicate_block`: 349
- `json_digest`: 60
- `path_inventory`: 221
- `self_review_inventory`: 29
- `source_read_digest`: 3181

## Cases

| case | items | saved tokens | saved % | artifacts | forbidden | reduced packet |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| `path_inventory_fixture` | 2 | 0 | 0.0 | 0 | 0 | `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\reports\prompt-reduce-artifacts-1778883049\path_inventory_fixture-reduced-packet.json` |
| `self_review_fixture` | 1 | 0 | 0.0 | 0 | 0 | `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\reports\prompt-reduce-artifacts-1778883049\self_review_fixture-reduced-packet.json` |
| `json_tool_fixture` | 1 | 0 | 0.0 | 0 | 0 | `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\reports\prompt-reduce-artifacts-1778883049\json_tool_fixture-reduced-packet.json` |
| `diff_preserve_fixture` | 1 | 0 | 0.0 | 0 | 0 | `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\reports\prompt-reduce-artifacts-1778883049\diff_preserve_fixture-reduced-packet.json` |
| `session-rollout-2026-05-15T22-24-05-019e2d18-91aa-7fe2-b5d8-307e3d17545e` | 294 | 241980 | 69.4 | 215 | 0 | `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\reports\prompt-reduce-artifacts-1778883049\session-rollout-2026-05-15T22-24-05-019e2d18-91aa-7fe2-b5d8-307e3d17545e-reduced-packet.json` |
| `session-rollout-2026-05-14T00-10-12-019e232d-007e-7530-bf2b-d545a37d83d5` | 2991 | 2508688 | 71.6 | 2005 | 0 | `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\reports\prompt-reduce-artifacts-1778883049\session-rollout-2026-05-14T00-10-12-019e232d-007e-7530-bf2b-d545a37d83d5-reduced-packet.json` |
| `session-rollout-2026-05-12T22-59-43-019e1dc6-1ed3-7463-b56e-59986d56b7fd` | 2620 | 1716018 | 66.9 | 1770 | 0 | `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\reports\prompt-reduce-artifacts-1778883049\session-rollout-2026-05-12T22-59-43-019e1dc6-1ed3-7463-b56e-59986d56b7fd-reduced-packet.json` |
| `session-rollout-2026-05-16T00-48-31-019e2d9c-cbbd-79b0-8a12-9c37ddab80bd` | 4 | 0 | 0.0 | 0 | 0 | `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\reports\prompt-reduce-artifacts-1778883049\session-rollout-2026-05-16T00-48-31-019e2d9c-cbbd-79b0-8a12-9c37ddab80bd-reduced-packet.json` |
| `session-rollout-2026-05-15T22-21-42-019e2d16-5eeb-73b2-8da8-0933b123c841` | 203 | 182101 | 71.2 | 140 | 0 | `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\reports\prompt-reduce-artifacts-1778883049\session-rollout-2026-05-15T22-21-42-019e2d16-5eeb-73b2-8da8-0933b123c841-reduced-packet.json` |
| `session-rollout-2026-05-15T23-26-26-019e2d51-a639-7ef2-a808-686cb5b26b04` | 22 | 9649 | 50.4 | 10 | 0 | `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\reports\prompt-reduce-artifacts-1778883049\session-rollout-2026-05-15T23-26-26-019e2d51-a639-7ef2-a808-686cb5b26b04-reduced-packet.json` |
| `session-rollout-2026-05-15T23-08-55-019e2d41-9c33-7501-9d55-f8455e9e2a2b` | 23 | 16894 | 55.2 | 9 | 0 | `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\reports\prompt-reduce-artifacts-1778883049\session-rollout-2026-05-15T23-08-55-019e2d41-9c33-7501-9d55-f8455e9e2a2b-reduced-packet.json` |
| `session-rollout-2026-05-15T23-08-56-019e2d41-9dec-7db0-b318-ce8fc34563a4` | 30 | 21675 | 55.5 | 14 | 0 | `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\reports\prompt-reduce-artifacts-1778883049\session-rollout-2026-05-15T23-08-56-019e2d41-9dec-7db0-b318-ce8fc34563a4-reduced-packet.json` |
| `session-rollout-2026-05-13T22-20-17-019e22c8-60de-7843-ad6e-813ef4f6521e` | 3471 | 2253382 | 66.6 | 2123 | 0 | `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\reports\prompt-reduce-artifacts-1778883049\session-rollout-2026-05-13T22-20-17-019e22c8-60de-7843-ad6e-813ef4f6521e-reduced-packet.json` |
| `session-rollout-2026-05-15T22-40-41-019e2d27-c333-7780-8321-8533a29e85f0` | 83 | 73001 | 68.2 | 66 | 0 | `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\reports\prompt-reduce-artifacts-1778883049\session-rollout-2026-05-15T22-40-41-019e2d27-c333-7780-8321-8533a29e85f0-reduced-packet.json` |
| `session-rollout-2026-05-15T22-40-57-019e2d28-00e7-7623-94f1-bc05336b03b3` | 89 | 70967 | 66.5 | 64 | 0 | `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\reports\prompt-reduce-artifacts-1778883049\session-rollout-2026-05-15T22-40-57-019e2d28-00e7-7623-94f1-bc05336b03b3-reduced-packet.json` |
| `session-rollout-2026-05-15T22-41-19-019e2d28-50ea-7e01-8d57-20079d9036dc` | 107 | 107502 | 71.1 | 93 | 0 | `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\reports\prompt-reduce-artifacts-1778883049\session-rollout-2026-05-15T22-41-19-019e2d28-50ea-7e01-8d57-20079d9036dc-reduced-packet.json` |