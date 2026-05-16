# Prompt Reduce Lab

- cases: 44
- artifact dir: `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\reports\prompt-reduce-artifacts-1778889685`
- original tokens: 12473447
- reduced tokens: 3361244
- saved tokens: 9112203 (73.1%)
- forbidden reductions: 0
- artifacts: 7885

## Changed Reasons

- `assistant_findings_digest`: 3
- `command_log_digest`: 1951
- `compiler_diagnostic_digest`: 66
- `diff_hunk_digest`: 318
- `duplicate_block`: 562
- `json_digest`: 58
- `path_inventory`: 257
- `review_result_digest`: 4
- `search_result_digest`: 567
- `single_use_completed_plan_checkpoint`: 25
- `single_use_plan_review_prompt`: 75
- `single_use_proposed_plan`: 179
- `single_use_self_review_prompt`: 58
- `source_read_digest`: 3750
- `subagent_notification_digest`: 12

## Cases

| case | items | saved tokens | saved % | artifacts | forbidden | reduced packet |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| `path_inventory_fixture` | 2 | 0 | 0.0 | 0 | 0 | `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\reports\prompt-reduce-artifacts-1778889685\path_inventory_fixture-reduced-packet.json` |
| `self_review_fixture` | 1 | 0 | 0.0 | 0 | 0 | `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\reports\prompt-reduce-artifacts-1778889685\self_review_fixture-reduced-packet.json` |
| `json_tool_fixture` | 1 | 0 | 0.0 | 0 | 0 | `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\reports\prompt-reduce-artifacts-1778889685\json_tool_fixture-reduced-packet.json` |
| `diff_preserve_fixture` | 1 | 0 | 0.0 | 0 | 0 | `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\reports\prompt-reduce-artifacts-1778889685\diff_preserve_fixture-reduced-packet.json` |
| `session-rollout-2026-05-15T22-24-05-019e2d18-91aa-7fe2-b5d8-307e3d17545e` | 556 | 445440 | 72.2 | 409 | 0 | `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\reports\prompt-reduce-artifacts-1778889685\session-rollout-2026-05-15T22-24-05-019e2d18-91aa-7fe2-b5d8-307e3d17545e-reduced-packet.json` |
| `session-rollout-2026-05-14T00-10-12-019e232d-007e-7530-bf2b-d545a37d83d5` | 3102 | 2688773 | 74.1 | 2113 | 0 | `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\reports\prompt-reduce-artifacts-1778889685\session-rollout-2026-05-14T00-10-12-019e232d-007e-7530-bf2b-d545a37d83d5-reduced-packet.json` |
| `session-rollout-2026-05-16T01-16-24-019e2db6-51ea-7a11-aa71-39c1fc7272d2` | 4 | 0 | 0.0 | 0 | 0 | `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\reports\prompt-reduce-artifacts-1778889685\session-rollout-2026-05-16T01-16-24-019e2db6-51ea-7a11-aa71-39c1fc7272d2-reduced-packet.json` |
| `session-rollout-2026-05-12T22-59-43-019e1dc6-1ed3-7463-b56e-59986d56b7fd` | 2620 | 1870369 | 72.9 | 1853 | 0 | `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\reports\prompt-reduce-artifacts-1778889685\session-rollout-2026-05-12T22-59-43-019e1dc6-1ed3-7463-b56e-59986d56b7fd-reduced-packet.json` |
| `session-rollout-2026-05-16T00-48-31-019e2d9c-cbbd-79b0-8a12-9c37ddab80bd` | 4 | 0 | 0.0 | 0 | 0 | `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\reports\prompt-reduce-artifacts-1778889685\session-rollout-2026-05-16T00-48-31-019e2d9c-cbbd-79b0-8a12-9c37ddab80bd-reduced-packet.json` |
| `session-rollout-2026-05-15T22-21-42-019e2d16-5eeb-73b2-8da8-0933b123c841` | 203 | 176826 | 69.2 | 144 | 0 | `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\reports\prompt-reduce-artifacts-1778889685\session-rollout-2026-05-15T22-21-42-019e2d16-5eeb-73b2-8da8-0933b123c841-reduced-packet.json` |
| `session-rollout-2026-05-15T23-26-26-019e2d51-a639-7ef2-a808-686cb5b26b04` | 22 | 12916 | 67.4 | 13 | 0 | `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\reports\prompt-reduce-artifacts-1778889685\session-rollout-2026-05-15T23-26-26-019e2d51-a639-7ef2-a808-686cb5b26b04-reduced-packet.json` |
| `session-rollout-2026-05-15T23-08-55-019e2d41-9c33-7501-9d55-f8455e9e2a2b` | 23 | 22500 | 73.5 | 13 | 0 | `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\reports\prompt-reduce-artifacts-1778889685\session-rollout-2026-05-15T23-08-55-019e2d41-9c33-7501-9d55-f8455e9e2a2b-reduced-packet.json` |
| `session-rollout-2026-05-15T23-08-56-019e2d41-9dec-7db0-b318-ce8fc34563a4` | 30 | 26111 | 66.9 | 18 | 0 | `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\reports\prompt-reduce-artifacts-1778889685\session-rollout-2026-05-15T23-08-56-019e2d41-9dec-7db0-b318-ce8fc34563a4-reduced-packet.json` |
| `session-rollout-2026-05-13T22-20-17-019e22c8-60de-7843-ad6e-813ef4f6521e` | 3471 | 2479161 | 73.3 | 2282 | 0 | `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\reports\prompt-reduce-artifacts-1778889685\session-rollout-2026-05-13T22-20-17-019e22c8-60de-7843-ad6e-813ef4f6521e-reduced-packet.json` |
| `session-rollout-2026-05-15T22-40-41-019e2d27-c333-7780-8321-8533a29e85f0` | 83 | 75098 | 70.2 | 69 | 0 | `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\reports\prompt-reduce-artifacts-1778889685\session-rollout-2026-05-15T22-40-41-019e2d27-c333-7780-8321-8533a29e85f0-reduced-packet.json` |
| `session-rollout-2026-05-15T22-40-57-019e2d28-00e7-7623-94f1-bc05336b03b3` | 89 | 74214 | 69.5 | 67 | 0 | `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\reports\prompt-reduce-artifacts-1778889685\session-rollout-2026-05-15T22-40-57-019e2d28-00e7-7623-94f1-bc05336b03b3-reduced-packet.json` |
| `session-rollout-2026-05-15T22-41-19-019e2d28-50ea-7e01-8d57-20079d9036dc` | 107 | 109904 | 72.7 | 96 | 0 | `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\reports\prompt-reduce-artifacts-1778889685\session-rollout-2026-05-15T22-41-19-019e2d28-50ea-7e01-8d57-20079d9036dc-reduced-packet.json` |
| `session-rollout-2026-05-15T22-16-30-019e2d11-a071-7311-9577-43c81f09b9ff` | 20 | 12204 | 65.6 | 11 | 0 | `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\reports\prompt-reduce-artifacts-1778889685\session-rollout-2026-05-15T22-16-30-019e2d11-a071-7311-9577-43c81f09b9ff-reduced-packet.json` |
| `session-rollout-2026-05-15T18-52-23-019e2c56-bf71-78a2-927c-3e0edabd4738` | 60 | 43075 | 67.8 | 38 | 0 | `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\reports\prompt-reduce-artifacts-1778889685\session-rollout-2026-05-15T18-52-23-019e2c56-bf71-78a2-927c-3e0edabd4738-reduced-packet.json` |
| `session-rollout-2026-05-15T20-05-55-019e2c9a-10ed-7882-a049-ebd3dd7910fd` | 21 | 11826 | 58.2 | 9 | 0 | `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\reports\prompt-reduce-artifacts-1778889685\session-rollout-2026-05-15T20-05-55-019e2c9a-10ed-7882-a049-ebd3dd7910fd-reduced-packet.json` |
| `session-rollout-2026-05-15T17-57-40-019e2c24-aa37-73e1-a936-8fa1459fc255` | 32 | 25737 | 75.4 | 16 | 0 | `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\reports\prompt-reduce-artifacts-1778889685\session-rollout-2026-05-15T17-57-40-019e2c24-aa37-73e1-a936-8fa1459fc255-reduced-packet.json` |
| `session-rollout-2026-05-15T15-32-20-019e2b9f-9878-7721-a509-40df0f5d2d13` | 25 | 25059 | 67.1 | 15 | 0 | `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\reports\prompt-reduce-artifacts-1778889685\session-rollout-2026-05-15T15-32-20-019e2b9f-9878-7721-a509-40df0f5d2d13-reduced-packet.json` |
| `session-rollout-2026-05-15T15-22-17-019e2b96-663b-7470-ad12-6042f21ab8c9` | 26 | 26789 | 75.3 | 18 | 0 | `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\reports\prompt-reduce-artifacts-1778889685\session-rollout-2026-05-15T15-22-17-019e2b96-663b-7470-ad12-6042f21ab8c9-reduced-packet.json` |
| `session-rollout-2026-05-15T07-49-53-019e29f8-3568-7cd3-9377-88e79d791c1f` | 85 | 46468 | 66.0 | 53 | 0 | `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\reports\prompt-reduce-artifacts-1778889685\session-rollout-2026-05-15T07-49-53-019e29f8-3568-7cd3-9377-88e79d791c1f-reduced-packet.json` |
| `session-rollout-2026-05-15T07-42-20-019e29f1-4c72-7011-85bb-3ad9703014d2` | 22 | 14956 | 69.6 | 10 | 0 | `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\reports\prompt-reduce-artifacts-1778889685\session-rollout-2026-05-15T07-42-20-019e29f1-4c72-7011-85bb-3ad9703014d2-reduced-packet.json` |
| `session-rollout-2026-05-15T05-40-07-019e2981-6665-71f0-85bf-c15455a7ad96` | 85 | 42161 | 61.7 | 52 | 0 | `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\reports\prompt-reduce-artifacts-1778889685\session-rollout-2026-05-15T05-40-07-019e2981-6665-71f0-85bf-c15455a7ad96-reduced-packet.json` |
| `session-rollout-2026-05-15T04-53-18-019e2956-8a9d-7ca1-afb2-4953d1296db2` | 109 | 74333 | 66.8 | 72 | 0 | `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\reports\prompt-reduce-artifacts-1778889685\session-rollout-2026-05-15T04-53-18-019e2956-8a9d-7ca1-afb2-4953d1296db2-reduced-packet.json` |
| `session-rollout-2026-05-15T04-18-44-019e2936-e55f-7b51-be25-f3d0e75f0f39` | 28 | 16287 | 62.8 | 16 | 0 | `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\reports\prompt-reduce-artifacts-1778889685\session-rollout-2026-05-15T04-18-44-019e2936-e55f-7b51-be25-f3d0e75f0f39-reduced-packet.json` |
| `session-rollout-2026-05-15T04-11-20-019e2930-1eae-7e20-acdc-8b08852b699e` | 26 | 25002 | 72.5 | 16 | 0 | `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\reports\prompt-reduce-artifacts-1778889685\session-rollout-2026-05-15T04-11-20-019e2930-1eae-7e20-acdc-8b08852b699e-reduced-packet.json` |
| `session-rollout-2026-05-15T03-42-16-019e2915-84fc-7002-b4f6-21d0a35efb0d` | 23 | 63598 | 89.9 | 16 | 0 | `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\reports\prompt-reduce-artifacts-1778889685\session-rollout-2026-05-15T03-42-16-019e2915-84fc-7002-b4f6-21d0a35efb0d-reduced-packet.json` |
| `session-rollout-2026-05-15T03-21-35-019e2902-9349-7461-b97f-10e0b3eb5c14` | 22 | 12600 | 54.3 | 11 | 0 | `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\reports\prompt-reduce-artifacts-1778889685\session-rollout-2026-05-15T03-21-35-019e2902-9349-7461-b97f-10e0b3eb5c14-reduced-packet.json` |
| `session-rollout-2026-05-15T02-31-21-019e28d4-9647-73d1-b1fb-b4def96471bc` | 25 | 30232 | 74.4 | 13 | 0 | `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\reports\prompt-reduce-artifacts-1778889685\session-rollout-2026-05-15T02-31-21-019e28d4-9647-73d1-b1fb-b4def96471bc-reduced-packet.json` |
| `session-rollout-2026-05-15T01-49-20-019e28ae-1fc4-75a3-9284-5a9d6a2846cb` | 71 | 94735 | 81.4 | 43 | 0 | `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\reports\prompt-reduce-artifacts-1778889685\session-rollout-2026-05-15T01-49-20-019e28ae-1fc4-75a3-9284-5a9d6a2846cb-reduced-packet.json` |
| `session-rollout-2026-05-15T01-17-55-019e2891-5bc9-79d2-89eb-7bcef96c51da` | 75 | 67342 | 76.5 | 36 | 0 | `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\reports\prompt-reduce-artifacts-1778889685\session-rollout-2026-05-15T01-17-55-019e2891-5bc9-79d2-89eb-7bcef96c51da-reduced-packet.json` |
| `session-rollout-2026-05-15T01-13-13-019e288d-1042-78c2-aea3-a692a79d6f47` | 23 | 13168 | 60.5 | 14 | 0 | `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\reports\prompt-reduce-artifacts-1778889685\session-rollout-2026-05-15T01-13-13-019e288d-1042-78c2-aea3-a692a79d6f47-reduced-packet.json` |
| `session-rollout-2026-05-15T00-30-59-019e2866-6303-7b51-9177-62be4a690a41` | 59 | 85126 | 81.9 | 38 | 0 | `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\reports\prompt-reduce-artifacts-1778889685\session-rollout-2026-05-15T00-30-59-019e2866-6303-7b51-9177-62be4a690a41-reduced-packet.json` |
| `session-rollout-2026-05-15T00-31-15-019e2866-a348-7603-a143-53edd10f4c1b` | 94 | 75785 | 70.4 | 72 | 0 | `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\reports\prompt-reduce-artifacts-1778889685\session-rollout-2026-05-15T00-31-15-019e2866-a348-7603-a143-53edd10f4c1b-reduced-packet.json` |
| `session-rollout-2026-05-15T00-29-50-019e2865-5889-7a90-aa45-03bab47ef81d` | 17 | 20303 | 69.7 | 12 | 0 | `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\reports\prompt-reduce-artifacts-1778889685\session-rollout-2026-05-15T00-29-50-019e2865-5889-7a90-aa45-03bab47ef81d-reduced-packet.json` |
| `session-rollout-2026-05-14T23-48-54-019e283f-dca3-7480-a267-9a6c8cb9bff9` | 88 | 67927 | 72.6 | 61 | 0 | `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\reports\prompt-reduce-artifacts-1778889685\session-rollout-2026-05-14T23-48-54-019e283f-dca3-7480-a267-9a6c8cb9bff9-reduced-packet.json` |
| `session-rollout-2026-05-14T23-47-17-019e283e-6215-77b3-8c41-1509318c3c05` | 67 | 69950 | 76.9 | 38 | 0 | `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\reports\prompt-reduce-artifacts-1778889685\session-rollout-2026-05-14T23-47-17-019e283e-6215-77b3-8c41-1509318c3c05-reduced-packet.json` |
| `session-rollout-2026-05-14T23-12-29-019e281e-8583-7202-9fe6-24bd3b7eea96` | 15 | 34004 | 79.7 | 9 | 0 | `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\reports\prompt-reduce-artifacts-1778889685\session-rollout-2026-05-14T23-12-29-019e281e-8583-7202-9fe6-24bd3b7eea96-reduced-packet.json` |
| `session-rollout-2026-05-14T22-41-38-019e2802-4602-73a2-ab06-d9aa64a1c76d` | 103 | 84365 | 73.1 | 78 | 0 | `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\reports\prompt-reduce-artifacts-1778889685\session-rollout-2026-05-14T22-41-38-019e2802-4602-73a2-ab06-d9aa64a1c76d-reduced-packet.json` |
| `session-rollout-2026-05-14T22-57-16-019e2810-98de-7c61-a52d-9d375976b1c9` | 15 | 7333 | 60.2 | 5 | 0 | `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\reports\prompt-reduce-artifacts-1778889685\session-rollout-2026-05-14T22-57-16-019e2810-98de-7c61-a52d-9d375976b1c9-reduced-packet.json` |
| `session-rollout-2026-05-14T22-17-33-019e27ec-393b-72d0-ade9-af10ef07f476` | 55 | 40526 | 72.3 | 36 | 0 | `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\reports\prompt-reduce-artifacts-1778889685\session-rollout-2026-05-14T22-17-33-019e27ec-393b-72d0-ade9-af10ef07f476-reduced-packet.json` |