# Graphify Scout Hook Use-Case Benchmark

- timestamp: `1778302563`
- cases: `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\cases/graphify_hook_use_cases.json`
- max_candidates: `16`

## Promotion Decision

- promote: `true`
- recommended_strategy: `conservative_graphify_candidate`
- reason: candidate cleared gate: coverage 82.1% vs current 59.0%, improvement 23.1pp, fixed current misses 5, negative injections 0, max latency 21ms

## Strategy Summary

| strategy | positive coverage | saved | negative injections | fixed current misses | max latency | verdict |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| `advisory_widened_graphify` | 74.4% | 98.2% | 0 | 2 | 14ms | `shadow_or_discard` |
| `conservative_graphify_candidate` | 82.1% | 98.2% | 0 | 5 | 21ms | `promotion_candidate` |
| `current_codex_graphify` | 59.0% | 98.5% | 6 | 0 | 10ms | `reject_negative_case_regression` |
| `exact_path_short_circuit_only` | 82.1% | 98.3% | 5 | 3 | 12ms | `reject_negative_case_regression` |
| `first_moves` | 56.4% | 98.6% | 10 | 2 | 19ms | `reject_negative_case_regression` |
| `fuzzy_path_candidate` | 100.0% | 99.0% | 0 | 0 | 0ms | `promotion_candidate` |
| `latest_claude_hook_shape` | 70.5% | 98.2% | 4 | 4 | 27ms | `reject_negative_case_regression` |
| `search_chain_hint` | 100.0% | 99.8% | 0 | 2 | 0ms | `promotion_candidate` |
| `search_text` | 100.0% | 99.8% | 0 | 1 | 19ms | `promotion_candidate` |

## Case Records

| case | family | strategy | expected | emitted | coverage | saved | latency | verdict | missing |
| --- | --- | --- | --- | ---: | ---: | ---: | ---: | --- | --- |
| `codex_context_pack_broad_discovery` | `broad_discovery` | `current_codex_graphify` | `Use` | true | 100.0% | 98.3% | 5ms | `pass` | - |
| `codex_context_pack_broad_discovery` | `broad_discovery` | `latest_claude_hook_shape` | `Use` | true | 33.3% | 98.3% | 9ms | `partial` | codex-rs/core/src/session/first_moves.rs<br>codex-rs/core/src/tools/handlers/multi_agents_v2/spawn.rs |
| `codex_context_pack_broad_discovery` | `broad_discovery` | `exact_path_short_circuit_only` | `Use` | true | 100.0% | 98.3% | 4ms | `pass` | - |
| `codex_context_pack_broad_discovery` | `broad_discovery` | `advisory_widened_graphify` | `Use` | true | 100.0% | 98.3% | 5ms | `pass` | - |
| `codex_context_pack_broad_discovery` | `broad_discovery` | `conservative_graphify_candidate` | `Use` | true | 100.0% | 98.3% | 8ms | `pass` | - |
| `codex_context_pack_broad_discovery` | `broad_discovery` | `first_moves` | `Use` | true | 33.3% | 98.6% | 7ms | `partial` | codex-rs/core/src/session/first_moves.rs<br>codex-rs/core/src/tools/handlers/multi_agents_v2/spawn.rs |
| `codex_context_pack_broad_discovery` | `broad_discovery` | `search_text` | `Skip` | false | 0.0% | 100.0% | 0ms | `pass_skip` | codex-rs/context-pack/src/lib.rs<br>codex-rs/core/src/session/first_moves.rs<br>codex-rs/core/src/tools/handlers/multi_agents_v2/spawn.rs |
| `codex_context_pack_broad_discovery` | `broad_discovery` | `fuzzy_path_candidate` | `Skip` | false | 0.0% | 100.0% | 0ms | `pass_skip` | codex-rs/context-pack/src/lib.rs<br>codex-rs/core/src/session/first_moves.rs<br>codex-rs/core/src/tools/handlers/multi_agents_v2/spawn.rs |
| `codex_context_pack_broad_discovery` | `broad_discovery` | `search_chain_hint` | `Skip` | false | 0.0% | 100.0% | 0ms | `pass_skip` | codex-rs/context-pack/src/lib.rs<br>codex-rs/core/src/session/first_moves.rs<br>codex-rs/core/src/tools/handlers/multi_agents_v2/spawn.rs |
| `codex_how_does_fresh_turn_context_pack` | `how_does` | `current_codex_graphify` | `Use` | true | 100.0% | 99.3% | 3ms | `pass` | - |
| `codex_how_does_fresh_turn_context_pack` | `how_does` | `latest_claude_hook_shape` | `Use` | true | 66.7% | 99.3% | 8ms | `partial` | codex-rs/core/src/session/turn.rs |
| `codex_how_does_fresh_turn_context_pack` | `how_does` | `exact_path_short_circuit_only` | `Use` | true | 100.0% | 99.3% | 3ms | `pass` | - |
| `codex_how_does_fresh_turn_context_pack` | `how_does` | `advisory_widened_graphify` | `Use` | true | 100.0% | 99.3% | 4ms | `pass` | - |
| `codex_how_does_fresh_turn_context_pack` | `how_does` | `conservative_graphify_candidate` | `Use` | true | 100.0% | 99.3% | 8ms | `pass` | - |
| `codex_how_does_fresh_turn_context_pack` | `how_does` | `first_moves` | `Use` | true | 100.0% | 99.5% | 7ms | `pass` | - |
| `codex_how_does_fresh_turn_context_pack` | `how_does` | `search_text` | `Skip` | false | 0.0% | 100.0% | 0ms | `pass_skip` | codex-rs/context-pack/src/lib.rs<br>codex-rs/core/src/session/first_moves.rs<br>codex-rs/core/src/session/turn.rs |
| `codex_how_does_fresh_turn_context_pack` | `how_does` | `fuzzy_path_candidate` | `Skip` | false | 0.0% | 100.0% | 0ms | `pass_skip` | codex-rs/context-pack/src/lib.rs<br>codex-rs/core/src/session/first_moves.rs<br>codex-rs/core/src/session/turn.rs |
| `codex_how_does_fresh_turn_context_pack` | `how_does` | `search_chain_hint` | `Skip` | false | 0.0% | 100.0% | 0ms | `pass_skip` | codex-rs/context-pack/src/lib.rs<br>codex-rs/core/src/session/first_moves.rs<br>codex-rs/core/src/session/turn.rs |
| `codex_multi_agent_policy_explanation` | `workflow_module` | `current_codex_graphify` | `Use` | true | 100.0% | 99.4% | 3ms | `pass` | - |
| `codex_multi_agent_policy_explanation` | `workflow_module` | `latest_claude_hook_shape` | `Use` | true | 33.3% | 99.4% | 10ms | `partial` | codex-rs/core/src/tools/handlers/multi_agents_v2/spawn.rs<br>codex-rs/core/src/tools/handlers/multi_agents_tests.rs |
| `codex_multi_agent_policy_explanation` | `workflow_module` | `exact_path_short_circuit_only` | `Use` | true | 100.0% | 99.4% | 4ms | `pass` | - |
| `codex_multi_agent_policy_explanation` | `workflow_module` | `advisory_widened_graphify` | `Use` | true | 100.0% | 99.4% | 5ms | `pass` | - |
| `codex_multi_agent_policy_explanation` | `workflow_module` | `conservative_graphify_candidate` | `Use` | true | 33.3% | 99.4% | 13ms | `partial` | codex-rs/core/src/tools/handlers/multi_agents_v2/spawn.rs<br>codex-rs/core/src/tools/handlers/multi_agents_tests.rs |
| `codex_multi_agent_policy_explanation` | `workflow_module` | `first_moves` | `Use` | true | 66.7% | 99.6% | 7ms | `partial` | codex-rs/core/src/tools/handlers/multi_agents_v2/spawn.rs |
| `codex_multi_agent_policy_explanation` | `workflow_module` | `search_text` | `Skip` | false | 0.0% | 100.0% | 0ms | `pass_skip` | codex-rs/core/src/tools/handlers/multi_agents_v2/spawn.rs<br>codex-rs/agent-policy/src/lib.rs<br>codex-rs/core/src/tools/handlers/multi_agents_tests.rs |
| `codex_multi_agent_policy_explanation` | `workflow_module` | `fuzzy_path_candidate` | `Skip` | false | 0.0% | 100.0% | 0ms | `pass_skip` | codex-rs/core/src/tools/handlers/multi_agents_v2/spawn.rs<br>codex-rs/agent-policy/src/lib.rs<br>codex-rs/core/src/tools/handlers/multi_agents_tests.rs |
| `codex_multi_agent_policy_explanation` | `workflow_module` | `search_chain_hint` | `Skip` | false | 0.0% | 100.0% | 0ms | `pass_skip` | codex-rs/core/src/tools/handlers/multi_agents_v2/spawn.rs<br>codex-rs/agent-policy/src/lib.rs<br>codex-rs/core/src/tools/handlers/multi_agents_tests.rs |
| `serial_dead_cpp_audit_tools_discovery` | `broad_discovery` | `current_codex_graphify` | `Use` | true | 100.0% | 95.6% | 2ms | `pass` | - |
| `serial_dead_cpp_audit_tools_discovery` | `broad_discovery` | `latest_claude_hook_shape` | `Use` | true | 100.0% | 95.3% | 3ms | `pass` | - |
| `serial_dead_cpp_audit_tools_discovery` | `broad_discovery` | `exact_path_short_circuit_only` | `Use` | true | 100.0% | 95.6% | 3ms | `pass` | - |
| `serial_dead_cpp_audit_tools_discovery` | `broad_discovery` | `advisory_widened_graphify` | `Use` | true | 100.0% | 95.4% | 3ms | `pass` | - |
| `serial_dead_cpp_audit_tools_discovery` | `broad_discovery` | `conservative_graphify_candidate` | `Use` | true | 100.0% | 95.3% | 3ms | `pass` | - |
| `serial_dead_cpp_audit_tools_discovery` | `broad_discovery` | `first_moves` | `Use` | true | 100.0% | 96.2% | 1ms | `pass` | - |
| `serial_dead_cpp_audit_tools_discovery` | `broad_discovery` | `search_text` | `Skip` | false | 0.0% | 100.0% | 0ms | `pass_skip` | tools/dead_cpp_facade_python_audit.py<br>tools/dead_cpp_helper_audit.py<br>tools/remove_dead_cpp_facades.py |
| `serial_dead_cpp_audit_tools_discovery` | `broad_discovery` | `fuzzy_path_candidate` | `Skip` | false | 0.0% | 100.0% | 0ms | `pass_skip` | tools/dead_cpp_facade_python_audit.py<br>tools/dead_cpp_helper_audit.py<br>tools/remove_dead_cpp_facades.py |
| `serial_dead_cpp_audit_tools_discovery` | `broad_discovery` | `search_chain_hint` | `Skip` | false | 0.0% | 100.0% | 0ms | `pass_skip` | tools/dead_cpp_facade_python_audit.py<br>tools/dead_cpp_helper_audit.py<br>tools/remove_dead_cpp_facades.py |
| `codex_symbol_code_search` | `code_search` | `current_codex_graphify` | `Use` | true | 33.3% | 98.3% | 3ms | `partial` | codex-rs/context-pack/src/lib.rs<br>codex-rs/core/src/session/first_moves.rs |
| `codex_symbol_code_search` | `code_search` | `latest_claude_hook_shape` | `Use` | true | 0.0% | 97.7% | 8ms | `miss` | codex-rs/context-pack/src/lib.rs<br>codex-rs/core/src/session/first_moves.rs<br>codex-rs/core/src/tools/handlers/multi_agents_v2/spawn.rs |
| `codex_symbol_code_search` | `code_search` | `exact_path_short_circuit_only` | `Use` | true | 33.3% | 98.3% | 4ms | `partial` | codex-rs/context-pack/src/lib.rs<br>codex-rs/core/src/session/first_moves.rs |
| `codex_symbol_code_search` | `code_search` | `advisory_widened_graphify` | `Use` | true | 33.3% | 98.2% | 4ms | `partial` | codex-rs/context-pack/src/lib.rs<br>codex-rs/core/src/session/first_moves.rs |
| `codex_symbol_code_search` | `code_search` | `conservative_graphify_candidate` | `Use` | true | 0.0% | 97.7% | 8ms | `miss` | codex-rs/context-pack/src/lib.rs<br>codex-rs/core/src/session/first_moves.rs<br>codex-rs/core/src/tools/handlers/multi_agents_v2/spawn.rs |
| `codex_symbol_code_search` | `code_search` | `first_moves` | `Use` | true | 0.0% | 98.4% | 7ms | `miss` | codex-rs/context-pack/src/lib.rs<br>codex-rs/core/src/session/first_moves.rs<br>codex-rs/core/src/tools/handlers/multi_agents_v2/spawn.rs |
| `codex_symbol_code_search` | `code_search` | `search_text` | `Use` | true | 100.0% | 99.8% | 10ms | `pass` | - |
| `codex_symbol_code_search` | `code_search` | `fuzzy_path_candidate` | `Skip` | false | 0.0% | 100.0% | 0ms | `pass_skip` | codex-rs/context-pack/src/lib.rs<br>codex-rs/core/src/session/first_moves.rs<br>codex-rs/core/src/tools/handlers/multi_agents_v2/spawn.rs |
| `codex_symbol_code_search` | `code_search` | `search_chain_hint` | `Skip` | false | 0.0% | 100.0% | 0ms | `pass_skip` | codex-rs/context-pack/src/lib.rs<br>codex-rs/core/src/session/first_moves.rs<br>codex-rs/core/src/tools/handlers/multi_agents_v2/spawn.rs |
| `codex_policy_code_search` | `code_search` | `current_codex_graphify` | `Use` | true | 100.0% | 99.5% | 4ms | `pass` | - |
| `codex_policy_code_search` | `code_search` | `latest_claude_hook_shape` | `Use` | true | 66.7% | 99.4% | 9ms | `partial` | codex-rs/core/src/tools/handlers/multi_agents_v2/spawn.rs |
| `codex_policy_code_search` | `code_search` | `exact_path_short_circuit_only` | `Use` | true | 100.0% | 99.5% | 5ms | `pass` | - |
| `codex_policy_code_search` | `code_search` | `advisory_widened_graphify` | `Use` | true | 100.0% | 99.5% | 6ms | `pass` | - |
| `codex_policy_code_search` | `code_search` | `conservative_graphify_candidate` | `Use` | true | 66.7% | 99.4% | 11ms | `partial` | codex-rs/core/src/tools/handlers/multi_agents_v2/spawn.rs |
| `codex_policy_code_search` | `code_search` | `first_moves` | `Use` | true | 66.7% | 99.6% | 7ms | `partial` | codex-rs/core/src/tools/handlers/multi_agents_v2/spawn.rs |
| `codex_policy_code_search` | `code_search` | `search_text` | `Use` | true | 100.0% | 99.8% | 19ms | `pass` | - |
| `codex_policy_code_search` | `code_search` | `fuzzy_path_candidate` | `Skip` | false | 0.0% | 100.0% | 0ms | `pass_skip` | codex-rs/core/src/tools/handlers/multi_agents_v2/spawn.rs<br>codex-rs/agent-policy/src/lib.rs<br>codex-rs/core/src/tools/handlers/multi_agents_tests.rs |
| `codex_policy_code_search` | `code_search` | `search_chain_hint` | `Skip` | false | 0.0% | 100.0% | 0ms | `pass_skip` | codex-rs/core/src/tools/handlers/multi_agents_v2/spawn.rs<br>codex-rs/agent-policy/src/lib.rs<br>codex-rs/core/src/tools/handlers/multi_agents_tests.rs |
| `claude_hook_exact_basename` | `exact_path` | `current_codex_graphify` | `Use` | false | 0.0% | 100.0% | 0ms | `miss_no_packet` | graphify_scout_hook.py |
| `claude_hook_exact_basename` | `exact_path` | `latest_claude_hook_shape` | `Use` | true | 100.0% | 99.5% | 2ms | `pass` | - |
| `claude_hook_exact_basename` | `exact_path` | `exact_path_short_circuit_only` | `Use` | true | 100.0% | 99.5% | 0ms | `pass` | - |
| `claude_hook_exact_basename` | `exact_path` | `advisory_widened_graphify` | `Use` | true | 100.0% | 99.1% | 1ms | `pass` | - |
| `claude_hook_exact_basename` | `exact_path` | `conservative_graphify_candidate` | `Use` | true | 100.0% | 99.5% | 0ms | `pass` | - |
| `claude_hook_exact_basename` | `exact_path` | `first_moves` | `Use` | false | 0.0% | 100.0% | 0ms | `miss_no_packet` | graphify_scout_hook.py |
| `claude_hook_exact_basename` | `exact_path` | `search_text` | `Skip` | false | 0.0% | 100.0% | 0ms | `pass_skip` | graphify_scout_hook.py |
| `claude_hook_exact_basename` | `exact_path` | `fuzzy_path_candidate` | `Skip` | false | 0.0% | 100.0% | 0ms | `pass_skip` | graphify_scout_hook.py |
| `claude_hook_exact_basename` | `exact_path` | `search_chain_hint` | `Skip` | false | 0.0% | 100.0% | 0ms | `pass_skip` | graphify_scout_hook.py |
| `codex_exact_relative_path` | `exact_path` | `current_codex_graphify` | `Use` | false | 0.0% | 100.0% | 0ms | `miss_no_packet` | codex-rs/context-pack/src/lib.rs |
| `codex_exact_relative_path` | `exact_path` | `latest_claude_hook_shape` | `Use` | true | 100.0% | 99.4% | 2ms | `pass` | - |
| `codex_exact_relative_path` | `exact_path` | `exact_path_short_circuit_only` | `Use` | true | 100.0% | 99.4% | 0ms | `pass` | - |
| `codex_exact_relative_path` | `exact_path` | `advisory_widened_graphify` | `Use` | true | 100.0% | 97.8% | 4ms | `pass` | - |
| `codex_exact_relative_path` | `exact_path` | `conservative_graphify_candidate` | `Use` | true | 100.0% | 99.4% | 0ms | `pass` | - |
| `codex_exact_relative_path` | `exact_path` | `first_moves` | `Use` | true | 100.0% | 98.5% | 5ms | `pass` | - |
| `codex_exact_relative_path` | `exact_path` | `search_text` | `Skip` | false | 0.0% | 100.0% | 0ms | `pass_skip` | codex-rs/context-pack/src/lib.rs |
| `codex_exact_relative_path` | `exact_path` | `fuzzy_path_candidate` | `Skip` | false | 0.0% | 100.0% | 0ms | `pass_skip` | codex-rs/context-pack/src/lib.rs |
| `codex_exact_relative_path` | `exact_path` | `search_chain_hint` | `Skip` | false | 0.0% | 100.0% | 0ms | `pass_skip` | codex-rs/context-pack/src/lib.rs |
| `serial_duplicate_basename_exact` | `exact_path` | `current_codex_graphify` | `Use` | false | 0.0% | 100.0% | 0ms | `miss_no_packet` | core/pipeline_runner.cpp<br>src/pipeline_runner.cpp |
| `serial_duplicate_basename_exact` | `exact_path` | `latest_claude_hook_shape` | `Use` | true | 50.0% | 99.3% | 1ms | `partial` | src/pipeline_runner.cpp |
| `serial_duplicate_basename_exact` | `exact_path` | `exact_path_short_circuit_only` | `Use` | true | 100.0% | 99.3% | 0ms | `pass` | - |
| `serial_duplicate_basename_exact` | `exact_path` | `advisory_widened_graphify` | `Use` | false | 0.0% | 100.0% | 0ms | `miss_no_packet` | core/pipeline_runner.cpp<br>src/pipeline_runner.cpp |
| `serial_duplicate_basename_exact` | `exact_path` | `conservative_graphify_candidate` | `Use` | true | 100.0% | 99.3% | 0ms | `pass` | - |
| `serial_duplicate_basename_exact` | `exact_path` | `first_moves` | `Use` | true | 100.0% | 97.9% | 0ms | `pass` | - |
| `serial_duplicate_basename_exact` | `exact_path` | `search_text` | `Skip` | false | 0.0% | 100.0% | 0ms | `pass_skip` | core/pipeline_runner.cpp<br>src/pipeline_runner.cpp |
| `serial_duplicate_basename_exact` | `exact_path` | `fuzzy_path_candidate` | `Skip` | false | 0.0% | 100.0% | 0ms | `pass_skip` | core/pipeline_runner.cpp<br>src/pipeline_runner.cpp |
| `serial_duplicate_basename_exact` | `exact_path` | `search_chain_hint` | `Skip` | false | 0.0% | 100.0% | 0ms | `pass_skip` | core/pipeline_runner.cpp<br>src/pipeline_runner.cpp |
| `codex_missing_named_file_fallback` | `missing_file_fallback` | `current_codex_graphify` | `Use` | true | 100.0% | 97.5% | 3ms | `pass` | - |
| `codex_missing_named_file_fallback` | `missing_file_fallback` | `latest_claude_hook_shape` | `Use` | true | 100.0% | 97.4% | 7ms | `pass` | - |
| `codex_missing_named_file_fallback` | `missing_file_fallback` | `exact_path_short_circuit_only` | `Use` | true | 100.0% | 97.5% | 3ms | `pass` | - |
| `codex_missing_named_file_fallback` | `missing_file_fallback` | `advisory_widened_graphify` | `Use` | true | 100.0% | 97.4% | 3ms | `pass` | - |
| `codex_missing_named_file_fallback` | `missing_file_fallback` | `conservative_graphify_candidate` | `Use` | true | 100.0% | 97.4% | 8ms | `pass` | - |
| `codex_missing_named_file_fallback` | `missing_file_fallback` | `first_moves` | `Use` | true | 100.0% | 98.3% | 5ms | `pass` | - |
| `codex_missing_named_file_fallback` | `missing_file_fallback` | `search_text` | `Skip` | false | 0.0% | 100.0% | 0ms | `pass_skip` | codex-rs/context-pack/src/lib.rs |
| `codex_missing_named_file_fallback` | `missing_file_fallback` | `fuzzy_path_candidate` | `Skip` | false | 0.0% | 100.0% | 0ms | `pass_skip` | codex-rs/context-pack/src/lib.rs |
| `codex_missing_named_file_fallback` | `missing_file_fallback` | `search_chain_hint` | `Skip` | false | 0.0% | 100.0% | 0ms | `pass_skip` | codex-rs/context-pack/src/lib.rs |
| `short_continuation_negative` | `negative` | `current_codex_graphify` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |
| `short_continuation_negative` | `negative` | `latest_claude_hook_shape` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |
| `short_continuation_negative` | `negative` | `exact_path_short_circuit_only` | `Skip` | false | 100.0% | 100.0% | 1ms | `pass_skip` | - |
| `short_continuation_negative` | `negative` | `advisory_widened_graphify` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |
| `short_continuation_negative` | `negative` | `conservative_graphify_candidate` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |
| `short_continuation_negative` | `negative` | `first_moves` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |
| `short_continuation_negative` | `negative` | `search_text` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |
| `short_continuation_negative` | `negative` | `fuzzy_path_candidate` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |
| `short_continuation_negative` | `negative` | `search_chain_hint` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |
| `chitchat_negative` | `negative` | `current_codex_graphify` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |
| `chitchat_negative` | `negative` | `latest_claude_hook_shape` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |
| `chitchat_negative` | `negative` | `exact_path_short_circuit_only` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |
| `chitchat_negative` | `negative` | `advisory_widened_graphify` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |
| `chitchat_negative` | `negative` | `conservative_graphify_candidate` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |
| `chitchat_negative` | `negative` | `first_moves` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |
| `chitchat_negative` | `negative` | `search_text` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |
| `chitchat_negative` | `negative` | `fuzzy_path_candidate` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |
| `chitchat_negative` | `negative` | `search_chain_hint` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |
| `substring_contest_negative` | `negative` | `current_codex_graphify` | `Skip` | true | 0.0% | -1976.9% | 9ms | `reject_negative_injection` | - |
| `substring_contest_negative` | `negative` | `latest_claude_hook_shape` | `Skip` | false | 100.0% | 100.0% | 4ms | `pass_skip` | - |
| `substring_contest_negative` | `negative` | `exact_path_short_circuit_only` | `Skip` | true | 0.0% | -1976.9% | 8ms | `reject_negative_injection` | - |
| `substring_contest_negative` | `negative` | `advisory_widened_graphify` | `Skip` | false | 100.0% | 100.0% | 4ms | `pass_skip` | - |
| `substring_contest_negative` | `negative` | `conservative_graphify_candidate` | `Skip` | false | 100.0% | 100.0% | 3ms | `pass_skip` | - |
| `substring_contest_negative` | `negative` | `first_moves` | `Skip` | true | 0.0% | -1261.5% | 13ms | `reject_negative_injection` | - |
| `substring_contest_negative` | `negative` | `search_text` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |
| `substring_contest_negative` | `negative` | `fuzzy_path_candidate` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |
| `substring_contest_negative` | `negative` | `search_chain_hint` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |
| `existing_scout_negative` | `negative` | `current_codex_graphify` | `Skip` | true | 0.0% | -961.9% | 9ms | `reject_negative_injection` | - |
| `existing_scout_negative` | `negative` | `latest_claude_hook_shape` | `Skip` | false | 100.0% | 100.0% | 2ms | `pass_skip` | - |
| `existing_scout_negative` | `negative` | `exact_path_short_circuit_only` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |
| `existing_scout_negative` | `negative` | `advisory_widened_graphify` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |
| `existing_scout_negative` | `negative` | `conservative_graphify_candidate` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |
| `existing_scout_negative` | `negative` | `first_moves` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |
| `existing_scout_negative` | `negative` | `search_text` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |
| `existing_scout_negative` | `negative` | `fuzzy_path_candidate` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |
| `existing_scout_negative` | `negative` | `search_chain_hint` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |
| `docs_report_negative` | `negative` | `current_codex_graphify` | `Skip` | true | 0.0% | -1284.2% | 9ms | `reject_negative_injection` | - |
| `docs_report_negative` | `negative` | `latest_claude_hook_shape` | `Skip` | true | 0.0% | -1352.6% | 27ms | `reject_negative_injection` | - |
| `docs_report_negative` | `negative` | `exact_path_short_circuit_only` | `Skip` | true | 0.0% | -1284.2% | 12ms | `reject_negative_injection` | - |
| `docs_report_negative` | `negative` | `advisory_widened_graphify` | `Skip` | false | 100.0% | 100.0% | 1ms | `pass_skip` | - |
| `docs_report_negative` | `negative` | `conservative_graphify_candidate` | `Skip` | false | 100.0% | 100.0% | 2ms | `pass_skip` | - |
| `docs_report_negative` | `negative` | `first_moves` | `Skip` | true | 0.0% | -968.4% | 19ms | `reject_negative_injection` | - |
| `docs_report_negative` | `negative` | `search_text` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |
| `docs_report_negative` | `negative` | `fuzzy_path_candidate` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |
| `docs_report_negative` | `negative` | `search_chain_hint` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |
| `broad_common_search_negative` | `negative` | `current_codex_graphify` | `Skip` | true | 0.0% | -1388.9% | 10ms | `reject_negative_injection` | - |
| `broad_common_search_negative` | `negative` | `latest_claude_hook_shape` | `Skip` | true | 0.0% | -1488.9% | 22ms | `reject_negative_injection` | - |
| `broad_common_search_negative` | `negative` | `exact_path_short_circuit_only` | `Skip` | true | 0.0% | -1388.9% | 9ms | `reject_negative_injection` | - |
| `broad_common_search_negative` | `negative` | `advisory_widened_graphify` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |
| `broad_common_search_negative` | `negative` | `conservative_graphify_candidate` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |
| `broad_common_search_negative` | `negative` | `first_moves` | `Skip` | true | 0.0% | -872.2% | 11ms | `reject_negative_injection` | - |
| `broad_common_search_negative` | `negative` | `search_text` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |
| `broad_common_search_negative` | `negative` | `fuzzy_path_candidate` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |
| `broad_common_search_negative` | `negative` | `search_chain_hint` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |
| `bare_symbol_negative` | `negative` | `current_codex_graphify` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |
| `bare_symbol_negative` | `negative` | `latest_claude_hook_shape` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |
| `bare_symbol_negative` | `negative` | `exact_path_short_circuit_only` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |
| `bare_symbol_negative` | `negative` | `advisory_widened_graphify` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |
| `bare_symbol_negative` | `negative` | `conservative_graphify_candidate` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |
| `bare_symbol_negative` | `negative` | `first_moves` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |
| `bare_symbol_negative` | `negative` | `search_text` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |
| `bare_symbol_negative` | `negative` | `fuzzy_path_candidate` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |
| `bare_symbol_negative` | `negative` | `search_chain_hint` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |
| `weak_verb_single_symbol_negative` | `negative` | `current_codex_graphify` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |
| `weak_verb_single_symbol_negative` | `negative` | `latest_claude_hook_shape` | `Skip` | false | 100.0% | 100.0% | 3ms | `pass_skip` | - |
| `weak_verb_single_symbol_negative` | `negative` | `exact_path_short_circuit_only` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |
| `weak_verb_single_symbol_negative` | `negative` | `advisory_widened_graphify` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |
| `weak_verb_single_symbol_negative` | `negative` | `conservative_graphify_candidate` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |
| `weak_verb_single_symbol_negative` | `negative` | `first_moves` | `Skip` | true | 0.0% | -120.0% | 0ms | `reject_negative_injection` | - |
| `weak_verb_single_symbol_negative` | `negative` | `search_text` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |
| `weak_verb_single_symbol_negative` | `negative` | `fuzzy_path_candidate` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |
| `weak_verb_single_symbol_negative` | `negative` | `search_chain_hint` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |
| `context_lab_generic_tour_entrypoints` | `generic_exploration` | `current_codex_graphify` | `Use` | true | 66.7% | 97.8% | 0ms | `partial` | Cargo.toml |
| `context_lab_generic_tour_entrypoints` | `generic_exploration` | `latest_claude_hook_shape` | `Use` | true | 100.0% | 97.7% | 2ms | `pass` | - |
| `context_lab_generic_tour_entrypoints` | `generic_exploration` | `exact_path_short_circuit_only` | `Use` | true | 66.7% | 97.8% | 0ms | `partial` | Cargo.toml |
| `context_lab_generic_tour_entrypoints` | `generic_exploration` | `advisory_widened_graphify` | `Use` | true | 66.7% | 97.6% | 1ms | `partial` | Cargo.toml |
| `context_lab_generic_tour_entrypoints` | `generic_exploration` | `conservative_graphify_candidate` | `Use` | true | 100.0% | 97.7% | 2ms | `pass` | - |
| `context_lab_generic_tour_entrypoints` | `generic_exploration` | `first_moves` | `Use` | true | 66.7% | 99.6% | 0ms | `partial` | src/lib.rs |
| `context_lab_generic_tour_entrypoints` | `generic_exploration` | `search_text` | `Skip` | false | 0.0% | 100.0% | 0ms | `pass_skip` | README.md<br>Cargo.toml<br>src/lib.rs |
| `context_lab_generic_tour_entrypoints` | `generic_exploration` | `fuzzy_path_candidate` | `Skip` | false | 0.0% | 100.0% | 0ms | `pass_skip` | README.md<br>Cargo.toml<br>src/lib.rs |
| `context_lab_generic_tour_entrypoints` | `generic_exploration` | `search_chain_hint` | `Skip` | false | 0.0% | 100.0% | 0ms | `pass_skip` | README.md<br>Cargo.toml<br>src/lib.rs |
| `codex_generic_main_components_entrypoints` | `generic_exploration` | `current_codex_graphify` | `Use` | true | 0.0% | 95.9% | 8ms | `miss` | AGENTS.md<br>README.md<br>package.json |
| `codex_generic_main_components_entrypoints` | `generic_exploration` | `latest_claude_hook_shape` | `Use` | true | 100.0% | 96.1% | 23ms | `pass` | - |
| `codex_generic_main_components_entrypoints` | `generic_exploration` | `exact_path_short_circuit_only` | `Use` | true | 0.0% | 95.9% | 12ms | `miss` | AGENTS.md<br>README.md<br>package.json |
| `codex_generic_main_components_entrypoints` | `generic_exploration` | `advisory_widened_graphify` | `Use` | true | 0.0% | 95.7% | 14ms | `miss` | AGENTS.md<br>README.md<br>package.json |
| `codex_generic_main_components_entrypoints` | `generic_exploration` | `conservative_graphify_candidate` | `Use` | true | 100.0% | 96.1% | 21ms | `pass` | - |
| `codex_generic_main_components_entrypoints` | `generic_exploration` | `first_moves` | `Use` | true | 0.0% | 96.8% | 9ms | `miss` | AGENTS.md<br>README.md<br>package.json |
| `codex_generic_main_components_entrypoints` | `generic_exploration` | `search_text` | `Skip` | false | 0.0% | 100.0% | 0ms | `pass_skip` | AGENTS.md<br>README.md<br>package.json |
| `codex_generic_main_components_entrypoints` | `generic_exploration` | `fuzzy_path_candidate` | `Skip` | false | 0.0% | 100.0% | 0ms | `pass_skip` | AGENTS.md<br>README.md<br>package.json |
| `codex_generic_main_components_entrypoints` | `generic_exploration` | `search_chain_hint` | `Skip` | false | 0.0% | 100.0% | 0ms | `pass_skip` | AGENTS.md<br>README.md<br>package.json |
| `serial_generic_tour_entrypoints` | `generic_exploration` | `current_codex_graphify` | `Use` | true | 66.7% | 98.5% | 2ms | `partial` | CMakeLists.txt |
| `serial_generic_tour_entrypoints` | `generic_exploration` | `latest_claude_hook_shape` | `Use` | true | 66.7% | 98.4% | 4ms | `partial` | CMakeLists.txt |
| `serial_generic_tour_entrypoints` | `generic_exploration` | `exact_path_short_circuit_only` | `Use` | true | 66.7% | 98.5% | 2ms | `partial` | CMakeLists.txt |
| `serial_generic_tour_entrypoints` | `generic_exploration` | `advisory_widened_graphify` | `Use` | true | 66.7% | 98.5% | 5ms | `partial` | CMakeLists.txt |
| `serial_generic_tour_entrypoints` | `generic_exploration` | `conservative_graphify_candidate` | `Use` | true | 66.7% | 98.4% | 4ms | `partial` | CMakeLists.txt |
| `serial_generic_tour_entrypoints` | `generic_exploration` | `first_moves` | `Use` | true | 0.0% | 98.7% | 1ms | `miss` | AGENTS.md<br>README.md<br>CMakeLists.txt |
| `serial_generic_tour_entrypoints` | `generic_exploration` | `search_text` | `Skip` | false | 0.0% | 100.0% | 0ms | `pass_skip` | AGENTS.md<br>README.md<br>CMakeLists.txt |
| `serial_generic_tour_entrypoints` | `generic_exploration` | `fuzzy_path_candidate` | `Skip` | false | 0.0% | 100.0% | 0ms | `pass_skip` | AGENTS.md<br>README.md<br>CMakeLists.txt |
| `serial_generic_tour_entrypoints` | `generic_exploration` | `search_chain_hint` | `Skip` | false | 0.0% | 100.0% | 0ms | `pass_skip` | AGENTS.md<br>README.md<br>CMakeLists.txt |
| `claude_hook_typo_fuzzy_path` | `fuzzy_path` | `current_codex_graphify` | `Skip` | true | 100.0% | 99.0% | 0ms | `reject_negative_injection` | - |
| `claude_hook_typo_fuzzy_path` | `fuzzy_path` | `latest_claude_hook_shape` | `Skip` | true | 100.0% | 99.2% | 1ms | `reject_negative_injection` | - |
| `claude_hook_typo_fuzzy_path` | `fuzzy_path` | `exact_path_short_circuit_only` | `Skip` | true | 100.0% | 99.0% | 0ms | `reject_negative_injection` | - |
| `claude_hook_typo_fuzzy_path` | `fuzzy_path` | `advisory_widened_graphify` | `Skip` | false | 0.0% | 100.0% | 0ms | `pass_skip` | graphify_scout_hook.py |
| `claude_hook_typo_fuzzy_path` | `fuzzy_path` | `conservative_graphify_candidate` | `Skip` | false | 0.0% | 100.0% | 0ms | `pass_skip` | graphify_scout_hook.py |
| `claude_hook_typo_fuzzy_path` | `fuzzy_path` | `first_moves` | `Skip` | true | 0.0% | 99.9% | 0ms | `reject_negative_injection` | graphify_scout_hook.py |
| `claude_hook_typo_fuzzy_path` | `fuzzy_path` | `search_text` | `Skip` | false | 0.0% | 100.0% | 0ms | `pass_skip` | graphify_scout_hook.py |
| `claude_hook_typo_fuzzy_path` | `fuzzy_path` | `fuzzy_path_candidate` | `Use` | true | 100.0% | 99.0% | 0ms | `pass` | - |
| `claude_hook_typo_fuzzy_path` | `fuzzy_path` | `search_chain_hint` | `Skip` | false | 0.0% | 100.0% | 0ms | `pass_skip` | graphify_scout_hook.py |
| `fuzzy_false_positive_typo_trap` | `fuzzy_negative` | `current_codex_graphify` | `Skip` | true | 0.0% | -717.4% | 0ms | `reject_negative_injection` | - |
| `fuzzy_false_positive_typo_trap` | `fuzzy_negative` | `latest_claude_hook_shape` | `Skip` | true | 0.0% | -747.8% | 2ms | `reject_negative_injection` | - |
| `fuzzy_false_positive_typo_trap` | `fuzzy_negative` | `exact_path_short_circuit_only` | `Skip` | true | 0.0% | -717.4% | 0ms | `reject_negative_injection` | - |
| `fuzzy_false_positive_typo_trap` | `fuzzy_negative` | `advisory_widened_graphify` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |
| `fuzzy_false_positive_typo_trap` | `fuzzy_negative` | `conservative_graphify_candidate` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |
| `fuzzy_false_positive_typo_trap` | `fuzzy_negative` | `first_moves` | `Skip` | true | 0.0% | -30.4% | 0ms | `reject_negative_injection` | - |
| `fuzzy_false_positive_typo_trap` | `fuzzy_negative` | `search_text` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |
| `fuzzy_false_positive_typo_trap` | `fuzzy_negative` | `fuzzy_path_candidate` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |
| `fuzzy_false_positive_typo_trap` | `fuzzy_negative` | `search_chain_hint` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |
| `search_chain_grep_opening_entrypoints` | `search_chain` | `current_codex_graphify` | `Skip` | false | 0.0% | 100.0% | 0ms | `pass_skip` | README.md<br>Cargo.toml<br>src/lib.rs |
| `search_chain_grep_opening_entrypoints` | `search_chain` | `latest_claude_hook_shape` | `Skip` | false | 0.0% | 100.0% | 0ms | `pass_skip` | README.md<br>Cargo.toml<br>src/lib.rs |
| `search_chain_grep_opening_entrypoints` | `search_chain` | `exact_path_short_circuit_only` | `Skip` | false | 0.0% | 100.0% | 0ms | `pass_skip` | README.md<br>Cargo.toml<br>src/lib.rs |
| `search_chain_grep_opening_entrypoints` | `search_chain` | `advisory_widened_graphify` | `Skip` | false | 0.0% | 100.0% | 0ms | `pass_skip` | README.md<br>Cargo.toml<br>src/lib.rs |
| `search_chain_grep_opening_entrypoints` | `search_chain` | `conservative_graphify_candidate` | `Skip` | false | 0.0% | 100.0% | 0ms | `pass_skip` | README.md<br>Cargo.toml<br>src/lib.rs |
| `search_chain_grep_opening_entrypoints` | `search_chain` | `first_moves` | `Skip` | true | 66.7% | 99.6% | 0ms | `reject_negative_injection` | src/lib.rs |
| `search_chain_grep_opening_entrypoints` | `search_chain` | `search_text` | `Skip` | false | 0.0% | 100.0% | 0ms | `pass_skip` | README.md<br>Cargo.toml<br>src/lib.rs |
| `search_chain_grep_opening_entrypoints` | `search_chain` | `fuzzy_path_candidate` | `Skip` | false | 0.0% | 100.0% | 0ms | `pass_skip` | README.md<br>Cargo.toml<br>src/lib.rs |
| `search_chain_grep_opening_entrypoints` | `search_chain` | `search_chain_hint` | `Use` | true | 100.0% | 99.8% | 0ms | `pass` | - |
| `search_chain_agent_explorer_entrypoints` | `search_chain` | `current_codex_graphify` | `Skip` | false | 0.0% | 100.0% | 0ms | `pass_skip` | AGENTS.md<br>README.md<br>package.json |
| `search_chain_agent_explorer_entrypoints` | `search_chain` | `latest_claude_hook_shape` | `Skip` | false | 0.0% | 100.0% | 0ms | `pass_skip` | AGENTS.md<br>README.md<br>package.json |
| `search_chain_agent_explorer_entrypoints` | `search_chain` | `exact_path_short_circuit_only` | `Skip` | false | 0.0% | 100.0% | 0ms | `pass_skip` | AGENTS.md<br>README.md<br>package.json |
| `search_chain_agent_explorer_entrypoints` | `search_chain` | `advisory_widened_graphify` | `Skip` | false | 0.0% | 100.0% | 0ms | `pass_skip` | AGENTS.md<br>README.md<br>package.json |
| `search_chain_agent_explorer_entrypoints` | `search_chain` | `conservative_graphify_candidate` | `Skip` | false | 0.0% | 100.0% | 0ms | `pass_skip` | AGENTS.md<br>README.md<br>package.json |
| `search_chain_agent_explorer_entrypoints` | `search_chain` | `first_moves` | `Skip` | true | 0.0% | 96.7% | 7ms | `reject_negative_injection` | AGENTS.md<br>README.md<br>package.json |
| `search_chain_agent_explorer_entrypoints` | `search_chain` | `search_text` | `Skip` | false | 0.0% | 100.0% | 0ms | `pass_skip` | AGENTS.md<br>README.md<br>package.json |
| `search_chain_agent_explorer_entrypoints` | `search_chain` | `fuzzy_path_candidate` | `Skip` | false | 0.0% | 100.0% | 0ms | `pass_skip` | AGENTS.md<br>README.md<br>package.json |
| `search_chain_agent_explorer_entrypoints` | `search_chain` | `search_chain_hint` | `Use` | true | 100.0% | 99.7% | 0ms | `pass` | - |
| `search_chain_read_negative` | `search_chain_negative` | `current_codex_graphify` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |
| `search_chain_read_negative` | `search_chain_negative` | `latest_claude_hook_shape` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |
| `search_chain_read_negative` | `search_chain_negative` | `exact_path_short_circuit_only` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |
| `search_chain_read_negative` | `search_chain_negative` | `advisory_widened_graphify` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |
| `search_chain_read_negative` | `search_chain_negative` | `conservative_graphify_candidate` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |
| `search_chain_read_negative` | `search_chain_negative` | `first_moves` | `Skip` | true | 0.0% | -700.0% | 0ms | `reject_negative_injection` | - |
| `search_chain_read_negative` | `search_chain_negative` | `search_text` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |
| `search_chain_read_negative` | `search_chain_negative` | `fuzzy_path_candidate` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |
| `search_chain_read_negative` | `search_chain_negative` | `search_chain_hint` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |
| `search_chain_followup_grep_negative` | `search_chain_negative` | `current_codex_graphify` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |
| `search_chain_followup_grep_negative` | `search_chain_negative` | `latest_claude_hook_shape` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |
| `search_chain_followup_grep_negative` | `search_chain_negative` | `exact_path_short_circuit_only` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |
| `search_chain_followup_grep_negative` | `search_chain_negative` | `advisory_widened_graphify` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |
| `search_chain_followup_grep_negative` | `search_chain_negative` | `conservative_graphify_candidate` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |
| `search_chain_followup_grep_negative` | `search_chain_negative` | `first_moves` | `Skip` | true | 0.0% | -42.9% | 0ms | `reject_negative_injection` | - |
| `search_chain_followup_grep_negative` | `search_chain_negative` | `search_text` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |
| `search_chain_followup_grep_negative` | `search_chain_negative` | `fuzzy_path_candidate` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |
| `search_chain_followup_grep_negative` | `search_chain_negative` | `search_chain_hint` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |

## Notes

- `latest_claude_hook_shape` mirrors the current Claude hook behavior, including exact mode and advisory wording.
- The latest Claude hook also adds a 5-minute inventory cache; this benchmark uses one shared per-repo inventory per run, so latency numbers represent warm-cache candidate behavior rather than first-turn cold filesystem walks.
- `conservative_graphify_candidate` keeps the useful exact/advisory deltas but skips docs/report, broad common search, and weak verb-plus-single-symbol prompts.
- `search_text` is only considered on code-search cases.