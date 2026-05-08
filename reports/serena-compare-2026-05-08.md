# Serena Compare Benchmark

- timestamp: `1778267339`
- cases: `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\cases/serena_benchmark_cases.json`
- serena_python: `C:\Users\Oleh\AppData\Roaming\uv\tools\serena-agent\Scripts\python.exe`
- probe: `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\scripts/serena_symbol_probe.py`

## Promotion Decision

- promote: `false`
- recommended_strategy: `graphify_scout`
- reason: do not promote Serena by default: hybrid coverage 81.2%, graphify coverage 81.2%, improvement 0.0pp, saved 94.7%, serena_successes 1, negative injections 1, max latency 20201ms

## Search Tool Decision

- promote: `false`
- recommended_strategy: `search_text`
- reason: do not add a Serena search tool yet: best Serena search `serena_search_symbol_chain` coverage 25.0%, search_text coverage 91.7%, improvement -66.7pp, saved 96.7%, successes 1, negative injections 0, max latency 20246ms

## Strategy Summary

| strategy | positive coverage | saved | negative injections | serena successes | max latency | verdict |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| `first_moves` | 22.9% | 97.5% | 0 | 0 | 0ms | `shadow_or_discard` |
| `graphify_scout` | 81.2% | 97.6% | 0 | 0 | 0ms | `promotion_candidate` |
| `hybrid_graphify_serena` | 81.2% | 94.7% | 1 | 1 | 20201ms | `reject_negative_case_regression` |
| `rg_raw_search` | 91.7% | 72.8% | 0 | 0 | 1623ms | `promotion_candidate` |
| `search_text` | 91.7% | 94.3% | 0 | 0 | 1890ms | `promotion_candidate` |
| `serena` | 0.0% | 100.0% | 0 | 0 | 20139ms | `shadow_or_discard` |
| `serena_search_symbol_chain` | 25.0% | 96.7% | 0 | 1 | 20246ms | `shadow_or_discard` |
| `serena_search_tool` | 16.7% | 97.4% | 0 | 2 | 20105ms | `shadow_or_discard` |

## Case Records

| case | strategy | expected | gate | coverage | saved | latency | verdict | missing |
| --- | --- | --- | --- | ---: | ---: | ---: | --- | --- |
| `codex_context_pack_symbol_refs` | `first_moves` | `Use` | skip | 0.0% | 96.9% | 0ms | `miss` | codex-rs/context-pack/src/lib.rs<br>codex-rs/core/src/session/first_moves.rs<br>codex-rs/core/src/tools/handlers/multi_agents_v2/spawn.rs |
| `codex_context_pack_symbol_refs` | `graphify_scout` | `Use` | skip | 100.0% | 96.6% | 0ms | `pass` | - |
| `codex_context_pack_symbol_refs` | `serena` | `Use` | use | 0.0% | 100.0% | 20139ms | `error` | codex-rs/context-pack/src/lib.rs<br>codex-rs/core/src/session/first_moves.rs<br>codex-rs/core/src/tools/handlers/multi_agents_v2/spawn.rs |
| `codex_context_pack_symbol_refs` | `hybrid_graphify_serena` | `Use` | use | 100.0% | 100.0% | 20065ms | `error` | - |
| `codex_context_pack_symbol_refs` | `rg_raw_search` | `Use` | skip | 100.0% | 91.4% | 996ms | `pass` | - |
| `codex_context_pack_symbol_refs` | `search_text` | `Use` | skip | 100.0% | 95.8% | 847ms | `pass` | - |
| `codex_context_pack_symbol_refs` | `serena_search_tool` | `Use` | use | 0.0% | 100.0% | 20077ms | `error` | codex-rs/context-pack/src/lib.rs<br>codex-rs/core/src/session/first_moves.rs<br>codex-rs/core/src/tools/handlers/multi_agents_v2/spawn.rs |
| `codex_context_pack_symbol_refs` | `serena_search_symbol_chain` | `Use` | use | 0.0% | 100.0% | 20111ms | `error` | codex-rs/context-pack/src/lib.rs<br>codex-rs/core/src/session/first_moves.rs<br>codex-rs/core/src/tools/handlers/multi_agents_v2/spawn.rs |
| `codex_multi_agent_policy_refs` | `first_moves` | `Use` | skip | 66.7% | 99.2% | 0ms | `partial` | codex-rs/agent-policy/src/lib.rs |
| `codex_multi_agent_policy_refs` | `graphify_scout` | `Use` | skip | 100.0% | 98.9% | 0ms | `pass` | - |
| `codex_multi_agent_policy_refs` | `serena` | `Use` | use | 0.0% | 100.0% | 20079ms | `error` | codex-rs/core/src/tools/handlers/multi_agents_v2/spawn.rs<br>codex-rs/agent-policy/src/lib.rs<br>codex-rs/core/src/tools/handlers/multi_agents_tests.rs |
| `codex_multi_agent_policy_refs` | `hybrid_graphify_serena` | `Use` | use | 100.0% | 100.0% | 20201ms | `error` | - |
| `codex_multi_agent_policy_refs` | `rg_raw_search` | `Use` | skip | 100.0% | 87.4% | 1138ms | `pass` | - |
| `codex_multi_agent_policy_refs` | `search_text` | `Use` | skip | 100.0% | 93.2% | 860ms | `pass` | - |
| `codex_multi_agent_policy_refs` | `serena_search_tool` | `Use` | use | 0.0% | 100.0% | 20105ms | `error` | codex-rs/core/src/tools/handlers/multi_agents_v2/spawn.rs<br>codex-rs/agent-policy/src/lib.rs<br>codex-rs/core/src/tools/handlers/multi_agents_tests.rs |
| `codex_multi_agent_policy_refs` | `serena_search_symbol_chain` | `Use` | use | 0.0% | 100.0% | 20079ms | `error` | codex-rs/core/src/tools/handlers/multi_agents_v2/spawn.rs<br>codex-rs/agent-policy/src/lib.rs<br>codex-rs/core/src/tools/handlers/multi_agents_tests.rs |
| `serena_python_symbol_tools` | `first_moves` | `Use` | skip | 25.0% | 99.1% | 0ms | `miss` | src/serena/agent.py<br>test/serena/test_serena_agent.py<br>src/serena/mcp.py |
| `serena_python_symbol_tools` | `graphify_scout` | `Use` | skip | 75.0% | 98.5% | 0ms | `partial` | src/serena/mcp.py |
| `serena_python_symbol_tools` | `serena` | `Use` | use | 0.0% | 100.0% | 5031ms | `error` | src/serena/tools/symbol_tools.py<br>src/serena/agent.py<br>test/serena/test_serena_agent.py<br>src/serena/mcp.py |
| `serena_python_symbol_tools` | `hybrid_graphify_serena` | `Use` | use | 75.0% | 100.0% | 5940ms | `error` | src/serena/mcp.py |
| `serena_python_symbol_tools` | `rg_raw_search` | `Use` | skip | 100.0% | 86.5% | 428ms | `pass` | - |
| `serena_python_symbol_tools` | `search_text` | `Use` | skip | 100.0% | 93.5% | 415ms | `pass` | - |
| `serena_python_symbol_tools` | `serena_search_tool` | `Use` | use | 100.0% | 88.1% | 11663ms | `pass` | - |
| `serena_python_symbol_tools` | `serena_search_symbol_chain` | `Use` | use | 100.0% | 88.1% | 8955ms | `error` | - |
| `context_lab_renderer_symbol_refs` | `first_moves` | `Use` | skip | 0.0% | 94.7% | 0ms | `miss` | src/context_pack.rs<br>src/bin/context_pack_compare.rs |
| `context_lab_renderer_symbol_refs` | `graphify_scout` | `Use` | skip | 50.0% | 96.4% | 0ms | `partial` | src/bin/context_pack_compare.rs |
| `context_lab_renderer_symbol_refs` | `serena` | `Use` | use | 0.0% | 100.0% | 20056ms | `error` | src/context_pack.rs<br>src/bin/context_pack_compare.rs |
| `context_lab_renderer_symbol_refs` | `hybrid_graphify_serena` | `Use` | use | 50.0% | 78.6% | 17203ms | `partial` | src/bin/context_pack_compare.rs |
| `context_lab_renderer_symbol_refs` | `rg_raw_search` | `Use` | skip | 50.0% | -17.7% | 331ms | `partial` | src/bin/context_pack_compare.rs |
| `context_lab_renderer_symbol_refs` | `search_text` | `Use` | skip | 50.0% | 89.2% | 314ms | `partial` | src/bin/context_pack_compare.rs |
| `context_lab_renderer_symbol_refs` | `serena_search_tool` | `Use` | use | 0.0% | 96.2% | 10981ms | `miss` | src/context_pack.rs<br>src/bin/context_pack_compare.rs |
| `context_lab_renderer_symbol_refs` | `serena_search_symbol_chain` | `Use` | use | 50.0% | 91.9% | 14098ms | `partial` | src/bin/context_pack_compare.rs |
| `codex_docs_report_negative` | `first_moves` | `Skip` | skip | 100.0% | 93.3% | 0ms | `pass` | - |
| `codex_docs_report_negative` | `graphify_scout` | `Skip` | skip | 100.0% | 90.1% | 0ms | `pass` | - |
| `codex_docs_report_negative` | `serena` | `Skip` | skip | 0.0% | 99.9% | 0ms | `miss` | docs/token-saving-tools/serena.md<br>docs/token-saving-tools/graphify.md<br>docs/token-saving-tools/repo-context-scout-shadow-2026-05-07.md |
| `codex_docs_report_negative` | `hybrid_graphify_serena` | `Skip` | skip | 0.0% | 99.8% | 0ms | `miss` | docs/token-saving-tools/serena.md<br>docs/token-saving-tools/graphify.md<br>docs/token-saving-tools/repo-context-scout-shadow-2026-05-07.md |
| `codex_docs_report_negative` | `rg_raw_search` | `Skip` | skip | 100.0% | 38.4% | 433ms | `partial` | - |
| `codex_docs_report_negative` | `search_text` | `Skip` | skip | 100.0% | 56.4% | 310ms | `pass` | - |
| `codex_docs_report_negative` | `serena_search_tool` | `Skip` | skip | 0.0% | 99.7% | 0ms | `miss` | docs/token-saving-tools/serena.md<br>docs/token-saving-tools/graphify.md<br>docs/token-saving-tools/repo-context-scout-shadow-2026-05-07.md |
| `codex_docs_report_negative` | `serena_search_symbol_chain` | `Skip` | skip | 0.0% | 99.6% | 0ms | `miss` | docs/token-saving-tools/serena.md<br>docs/token-saving-tools/graphify.md<br>docs/token-saving-tools/repo-context-scout-shadow-2026-05-07.md |
| `codex_exact_file_negative` | `first_moves` | `Skip` | skip | 100.0% | 95.5% | 0ms | `pass` | - |
| `codex_exact_file_negative` | `graphify_scout` | `Skip` | skip | 100.0% | 95.1% | 0ms | `pass` | - |
| `codex_exact_file_negative` | `serena` | `Skip` | skip | 0.0% | 99.9% | 0ms | `miss` | codex-rs/context-pack/src/lib.rs |
| `codex_exact_file_negative` | `hybrid_graphify_serena` | `Skip` | skip | 0.0% | 99.8% | 0ms | `miss` | codex-rs/context-pack/src/lib.rs |
| `codex_exact_file_negative` | `rg_raw_search` | `Skip` | skip | 100.0% | 78.7% | 422ms | `pass` | - |
| `codex_exact_file_negative` | `search_text` | `Skip` | skip | 100.0% | 87.0% | 419ms | `pass` | - |
| `codex_exact_file_negative` | `serena_search_tool` | `Skip` | skip | 0.0% | 99.8% | 0ms | `miss` | codex-rs/context-pack/src/lib.rs |
| `codex_exact_file_negative` | `serena_search_symbol_chain` | `Skip` | skip | 0.0% | 99.8% | 0ms | `miss` | codex-rs/context-pack/src/lib.rs |
| `codex_bootstrap_script_negative` | `first_moves` | `Skip` | skip | 50.0% | 97.4% | 0ms | `partial` | docs/local-change-verification-policy.md |
| `codex_bootstrap_script_negative` | `graphify_scout` | `Skip` | skip | 100.0% | 96.4% | 0ms | `pass` | - |
| `codex_bootstrap_script_negative` | `serena` | `Skip` | skip | 0.0% | 99.9% | 0ms | `miss` | scripts/build-local-codex.ps1<br>docs/local-change-verification-policy.md |
| `codex_bootstrap_script_negative` | `hybrid_graphify_serena` | `Skip` | skip | 0.0% | 99.9% | 0ms | `miss` | scripts/build-local-codex.ps1<br>docs/local-change-verification-policy.md |
| `codex_bootstrap_script_negative` | `rg_raw_search` | `Skip` | skip | 100.0% | 84.2% | 624ms | `pass` | - |
| `codex_bootstrap_script_negative` | `search_text` | `Skip` | skip | 100.0% | 87.6% | 627ms | `pass` | - |
| `codex_bootstrap_script_negative` | `serena_search_tool` | `Skip` | skip | 0.0% | 99.9% | 0ms | `miss` | scripts/build-local-codex.ps1<br>docs/local-change-verification-policy.md |
| `codex_bootstrap_script_negative` | `serena_search_symbol_chain` | `Skip` | skip | 0.0% | 99.9% | 0ms | `miss` | scripts/build-local-codex.ps1<br>docs/local-change-verification-policy.md |
| `short_continuation_negative` | `first_moves` | `Skip` | skip | 100.0% | -8900.0% | 0ms | `partial` | - |
| `short_continuation_negative` | `graphify_scout` | `Skip` | skip | 100.0% | -8100.0% | 0ms | `partial` | - |
| `short_continuation_negative` | `serena` | `Skip` | skip | 100.0% | -1000.0% | 0ms | `partial` | - |
| `short_continuation_negative` | `hybrid_graphify_serena` | `Skip` | skip | 100.0% | -1400.0% | 0ms | `partial` | - |
| `short_continuation_negative` | `rg_raw_search` | `Skip` | skip | 100.0% | 0.0% | 0ms | `partial` | - |
| `short_continuation_negative` | `search_text` | `Skip` | skip | 100.0% | 0.0% | 0ms | `partial` | - |
| `short_continuation_negative` | `serena_search_tool` | `Skip` | skip | 100.0% | -1700.0% | 0ms | `partial` | - |
| `short_continuation_negative` | `serena_search_symbol_chain` | `Skip` | skip | 100.0% | -1900.0% | 0ms | `partial` | - |
| `codex_symbol_code_search` | `first_moves` | `Skip` | skip | 0.0% | 96.7% | 0ms | `miss` | codex-rs/context-pack/src/lib.rs<br>codex-rs/core/src/session/first_moves.rs<br>codex-rs/core/src/tools/handlers/multi_agents_v2/spawn.rs |
| `codex_symbol_code_search` | `graphify_scout` | `Skip` | skip | 100.0% | 96.8% | 0ms | `pass` | - |
| `codex_symbol_code_search` | `serena` | `Skip` | use | 0.0% | 100.0% | 20096ms | `error` | codex-rs/context-pack/src/lib.rs<br>codex-rs/core/src/session/first_moves.rs<br>codex-rs/core/src/tools/handlers/multi_agents_v2/spawn.rs |
| `codex_symbol_code_search` | `hybrid_graphify_serena` | `Skip` | use | 100.0% | 100.0% | 20183ms | `error` | - |
| `codex_symbol_code_search` | `rg_raw_search` | `Use` | skip | 100.0% | 92.1% | 1477ms | `pass` | - |
| `codex_symbol_code_search` | `search_text` | `Use` | skip | 100.0% | 96.6% | 1819ms | `pass` | - |
| `codex_symbol_code_search` | `serena_search_tool` | `Use` | use | 0.0% | 100.0% | 20099ms | `error` | codex-rs/context-pack/src/lib.rs<br>codex-rs/core/src/session/first_moves.rs<br>codex-rs/core/src/tools/handlers/multi_agents_v2/spawn.rs |
| `codex_symbol_code_search` | `serena_search_symbol_chain` | `Use` | use | 0.0% | 100.0% | 20246ms | `error` | codex-rs/context-pack/src/lib.rs<br>codex-rs/core/src/session/first_moves.rs<br>codex-rs/core/src/tools/handlers/multi_agents_v2/spawn.rs |
| `codex_policy_code_search` | `first_moves` | `Skip` | skip | 33.3% | 99.2% | 0ms | `miss` | codex-rs/core/src/tools/handlers/multi_agents_v2/spawn.rs<br>codex-rs/agent-policy/src/lib.rs |
| `codex_policy_code_search` | `graphify_scout` | `Skip` | skip | 100.0% | 99.0% | 0ms | `pass` | - |
| `codex_policy_code_search` | `serena` | `Skip` | skip | 0.0% | 100.0% | 0ms | `miss` | codex-rs/core/src/tools/handlers/multi_agents_v2/spawn.rs<br>codex-rs/agent-policy/src/lib.rs<br>codex-rs/core/src/tools/handlers/multi_agents_tests.rs |
| `codex_policy_code_search` | `hybrid_graphify_serena` | `Skip` | skip | 0.0% | 100.0% | 0ms | `miss` | codex-rs/core/src/tools/handlers/multi_agents_v2/spawn.rs<br>codex-rs/agent-policy/src/lib.rs<br>codex-rs/core/src/tools/handlers/multi_agents_tests.rs |
| `codex_policy_code_search` | `rg_raw_search` | `Use` | skip | 100.0% | 96.9% | 1623ms | `pass` | - |
| `codex_policy_code_search` | `search_text` | `Use` | skip | 100.0% | 97.8% | 1890ms | `pass` | - |
| `codex_policy_code_search` | `serena_search_tool` | `Use` | use | 0.0% | 100.0% | 20068ms | `error` | codex-rs/core/src/tools/handlers/multi_agents_v2/spawn.rs<br>codex-rs/agent-policy/src/lib.rs<br>codex-rs/core/src/tools/handlers/multi_agents_tests.rs |
| `codex_policy_code_search` | `serena_search_symbol_chain` | `Use` | use | 0.0% | 100.0% | 20097ms | `error` | codex-rs/core/src/tools/handlers/multi_agents_v2/spawn.rs<br>codex-rs/agent-policy/src/lib.rs<br>codex-rs/core/src/tools/handlers/multi_agents_tests.rs |
| `codex_broad_common_search_negative` | `first_moves` | `Skip` | skip | 100.0% | -39700.0% | 0ms | `partial` | - |
| `codex_broad_common_search_negative` | `graphify_scout` | `Skip` | skip | 100.0% | -44400.0% | 0ms | `partial` | - |
| `codex_broad_common_search_negative` | `serena` | `Skip` | skip | 100.0% | -700.0% | 0ms | `partial` | - |
| `codex_broad_common_search_negative` | `hybrid_graphify_serena` | `Skip` | skip | 100.0% | -1100.0% | 0ms | `partial` | - |
| `codex_broad_common_search_negative` | `rg_raw_search` | `Skip` | skip | 100.0% | -57562400.0% | 265ms | `partial` | - |
| `codex_broad_common_search_negative` | `search_text` | `Skip` | skip | 100.0% | -357300.0% | 238ms | `partial` | - |
| `codex_broad_common_search_negative` | `serena_search_tool` | `Skip` | skip | 100.0% | -1700.0% | 0ms | `partial` | - |
| `codex_broad_common_search_negative` | `serena_search_symbol_chain` | `Skip` | skip | 100.0% | -1900.0% | 0ms | `partial` | - |
| `docs_text_search_negative` | `first_moves` | `Skip` | skip | 100.0% | 54.4% | 0ms | `pass` | - |
| `docs_text_search_negative` | `graphify_scout` | `Skip` | skip | 100.0% | 46.7% | 0ms | `partial` | - |
| `docs_text_search_negative` | `serena` | `Skip` | skip | 0.0% | 99.0% | 0ms | `miss` | docs/token-saving-tools/serena.md |
| `docs_text_search_negative` | `hybrid_graphify_serena` | `Skip` | skip | 0.0% | 98.5% | 0ms | `miss` | docs/token-saving-tools/serena.md |
| `docs_text_search_negative` | `rg_raw_search` | `Skip` | skip | 100.0% | -3.9% | 225ms | `partial` | - |
| `docs_text_search_negative` | `search_text` | `Skip` | skip | 100.0% | 29.3% | 222ms | `partial` | - |
| `docs_text_search_negative` | `serena_search_tool` | `Skip` | skip | 0.0% | 97.7% | 0ms | `miss` | docs/token-saving-tools/serena.md |
| `docs_text_search_negative` | `serena_search_symbol_chain` | `Skip` | skip | 0.0% | 97.5% | 0ms | `miss` | docs/token-saving-tools/serena.md |

## Notes

- `graphify_scout` is the lab's Graphify/Aider-style repo-map scout baseline, matching the previously promoted context-pack behavior rather than requiring Graphify's Python runtime.
- `serena` and `hybrid_graphify_serena` call the freshly installed local Serena through the bounded `serena_symbol_probe.py` process.
- A promoted packet must still require exact source reads before edits.