# Prompt Reduce Lab

- cases: 16
- artifact dir: `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\reports\prompt-reduce-artifacts-1778881624`
- original tokens: 10455330
- reduced tokens: 6954463
- saved tokens: 3500867 (33.5%)
- forbidden reductions: 0
- artifacts: 2804

## Reduced Reasons

- `command_log_digest`: 2214
- `duplicate_block`: 279
- `json_digest`: 62
- `path_inventory`: 220
- `self_review_inventory`: 29

## Cases

| case | items | saved tokens | saved % | artifacts | forbidden | reduced packet |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| `path_inventory_fixture` | 2 | 0 | 0.0 | 0 | 0 | `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\reports\prompt-reduce-artifacts-1778881624\path_inventory_fixture-reduced-packet.json` |
| `self_review_fixture` | 1 | 0 | 0.0 | 0 | 0 | `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\reports\prompt-reduce-artifacts-1778881624\self_review_fixture-reduced-packet.json` |
| `json_tool_fixture` | 1 | 0 | 0.0 | 0 | 0 | `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\reports\prompt-reduce-artifacts-1778881624\json_tool_fixture-reduced-packet.json` |
| `diff_preserve_fixture` | 1 | 0 | 0.0 | 0 | 0 | `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\reports\prompt-reduce-artifacts-1778881624\diff_preserve_fixture-reduced-packet.json` |
| `session-rollout-2026-05-14T00-10-12-019e232d-007e-7530-bf2b-d545a37d83d5` | 2961 | 1378579 | 39.6 | 948 | 0 | `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\reports\prompt-reduce-artifacts-1778881624\session-rollout-2026-05-14T00-10-12-019e232d-007e-7530-bf2b-d545a37d83d5-reduced-packet.json` |
| `session-rollout-2026-05-15T22-24-05-019e2d18-91aa-7fe2-b5d8-307e3d17545e` | 270 | 135319 | 41.9 | 102 | 0 | `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\reports\prompt-reduce-artifacts-1778881624\session-rollout-2026-05-15T22-24-05-019e2d18-91aa-7fe2-b5d8-307e3d17545e-reduced-packet.json` |
| `session-rollout-2026-05-12T22-59-43-019e1dc6-1ed3-7463-b56e-59986d56b7fd` | 2592 | 681802 | 26.8 | 624 | 0 | `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\reports\prompt-reduce-artifacts-1778881624\session-rollout-2026-05-12T22-59-43-019e1dc6-1ed3-7463-b56e-59986d56b7fd-reduced-packet.json` |
| `session-rollout-2026-05-15T22-21-42-019e2d16-5eeb-73b2-8da8-0933b123c841` | 203 | 110623 | 43.3 | 66 | 0 | `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\reports\prompt-reduce-artifacts-1778881624\session-rollout-2026-05-15T22-21-42-019e2d16-5eeb-73b2-8da8-0933b123c841-reduced-packet.json` |
| `session-rollout-2026-05-15T23-26-26-019e2d51-a639-7ef2-a808-686cb5b26b04` | 22 | 7976 | 41.6 | 7 | 0 | `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\reports\prompt-reduce-artifacts-1778881624\session-rollout-2026-05-15T23-26-26-019e2d51-a639-7ef2-a808-686cb5b26b04-reduced-packet.json` |
| `session-rollout-2026-05-15T23-08-55-019e2d41-9c33-7501-9d55-f8455e9e2a2b` | 23 | 17754 | 58.0 | 11 | 0 | `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\reports\prompt-reduce-artifacts-1778881624\session-rollout-2026-05-15T23-08-55-019e2d41-9c33-7501-9d55-f8455e9e2a2b-reduced-packet.json` |
| `session-rollout-2026-05-15T23-08-56-019e2d41-9dec-7db0-b318-ce8fc34563a4` | 30 | 17263 | 44.2 | 9 | 0 | `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\reports\prompt-reduce-artifacts-1778881624\session-rollout-2026-05-15T23-08-56-019e2d41-9dec-7db0-b318-ce8fc34563a4-reduced-packet.json` |
| `session-rollout-2026-05-13T22-20-17-019e22c8-60de-7843-ad6e-813ef4f6521e` | 3471 | 998739 | 29.5 | 899 | 0 | `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\reports\prompt-reduce-artifacts-1778881624\session-rollout-2026-05-13T22-20-17-019e22c8-60de-7843-ad6e-813ef4f6521e-reduced-packet.json` |
| `session-rollout-2026-05-15T22-40-41-019e2d27-c333-7780-8321-8533a29e85f0` | 83 | 66476 | 62.1 | 67 | 0 | `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\reports\prompt-reduce-artifacts-1778881624\session-rollout-2026-05-15T22-40-41-019e2d27-c333-7780-8321-8533a29e85f0-reduced-packet.json` |
| `session-rollout-2026-05-15T22-40-57-019e2d28-00e7-7623-94f1-bc05336b03b3` | 89 | 34767 | 32.6 | 29 | 0 | `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\reports\prompt-reduce-artifacts-1778881624\session-rollout-2026-05-15T22-40-57-019e2d28-00e7-7623-94f1-bc05336b03b3-reduced-packet.json` |
| `session-rollout-2026-05-15T22-41-19-019e2d28-50ea-7e01-8d57-20079d9036dc` | 107 | 45968 | 30.4 | 38 | 0 | `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\reports\prompt-reduce-artifacts-1778881624\session-rollout-2026-05-15T22-41-19-019e2d28-50ea-7e01-8d57-20079d9036dc-reduced-packet.json` |
| `session-rollout-2026-05-15T22-16-30-019e2d11-a071-7311-9577-43c81f09b9ff` | 20 | 5601 | 30.1 | 4 | 0 | `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\reports\prompt-reduce-artifacts-1778881624\session-rollout-2026-05-15T22-16-30-019e2d11-a071-7311-9577-43c81f09b9ff-reduced-packet.json` |