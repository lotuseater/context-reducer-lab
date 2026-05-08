# Graphify Scout Hook Use-Case Benchmark

- timestamp: `1778254467`
- cases: `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\cases/graphify_hook_use_cases.json`
- max_candidates: `16`

## Promotion Decision

- promote: `true`
- recommended_strategy: `conservative_graphify_candidate`
- reason: candidate cleared gate: coverage 93.3% vs current 63.3%, improvement 30.0pp, fixed current misses 3, negative injections 0, max latency 23ms

## Strategy Summary

| strategy | positive coverage | saved | negative injections | fixed current misses | max latency | verdict |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| `advisory_widened_graphify` | 83.3% | 97.6% | 0 | 2 | 25ms | `promotion_candidate` |
| `conservative_graphify_candidate` | 93.3% | 97.9% | 0 | 3 | 23ms | `promotion_candidate` |
| `current_codex_graphify` | 63.3% | 98.3% | 4 | 0 | 17ms | `reject_negative_case_regression` |
| `exact_path_short_circuit_only` | 93.3% | 98.0% | 3 | 3 | 18ms | `reject_negative_case_regression` |
| `first_moves` | 53.3% | 98.1% | 4 | 2 | 30ms | `reject_negative_case_regression` |
| `latest_claude_hook_shape` | 85.0% | 97.9% | 3 | 2 | 21ms | `reject_negative_case_regression` |
| `search_text` | 100.0% | 99.7% | 0 | 1 | 49ms | `promotion_candidate` |

## Case Records

| case | family | strategy | expected | emitted | coverage | saved | latency | verdict | missing |
| --- | --- | --- | --- | ---: | ---: | ---: | ---: | --- | --- |
| `codex_context_pack_broad_discovery` | `broad_discovery` | `current_codex_graphify` | `Use` | true | 100.0% | 97.4% | 12ms | `pass` | - |
| `codex_context_pack_broad_discovery` | `broad_discovery` | `latest_claude_hook_shape` | `Use` | true | 66.7% | 97.2% | 18ms | `partial` | codex-rs/core/src/session/first_moves.rs |
| `codex_context_pack_broad_discovery` | `broad_discovery` | `exact_path_short_circuit_only` | `Use` | true | 100.0% | 97.4% | 12ms | `pass` | - |
| `codex_context_pack_broad_discovery` | `broad_discovery` | `advisory_widened_graphify` | `Use` | true | 100.0% | 97.3% | 17ms | `pass` | - |
| `codex_context_pack_broad_discovery` | `broad_discovery` | `conservative_graphify_candidate` | `Use` | true | 100.0% | 97.3% | 17ms | `pass` | - |
| `codex_context_pack_broad_discovery` | `broad_discovery` | `first_moves` | `Use` | true | 33.3% | 97.9% | 23ms | `partial` | codex-rs/core/src/session/first_moves.rs<br>codex-rs/core/src/tools/handlers/multi_agents_v2/spawn.rs |
| `codex_context_pack_broad_discovery` | `broad_discovery` | `search_text` | `Skip` | false | 0.0% | 100.0% | 0ms | `pass_skip` | codex-rs/context-pack/src/lib.rs<br>codex-rs/core/src/session/first_moves.rs<br>codex-rs/core/src/tools/handlers/multi_agents_v2/spawn.rs |
| `codex_how_does_fresh_turn_context_pack` | `how_does` | `current_codex_graphify` | `Use` | true | 100.0% | 99.2% | 11ms | `pass` | - |
| `codex_how_does_fresh_turn_context_pack` | `how_does` | `latest_claude_hook_shape` | `Use` | true | 100.0% | 99.2% | 16ms | `pass` | - |
| `codex_how_does_fresh_turn_context_pack` | `how_does` | `exact_path_short_circuit_only` | `Use` | true | 100.0% | 99.2% | 11ms | `pass` | - |
| `codex_how_does_fresh_turn_context_pack` | `how_does` | `advisory_widened_graphify` | `Use` | true | 100.0% | 99.2% | 19ms | `pass` | - |
| `codex_how_does_fresh_turn_context_pack` | `how_does` | `conservative_graphify_candidate` | `Use` | true | 100.0% | 99.2% | 15ms | `pass` | - |
| `codex_how_does_fresh_turn_context_pack` | `how_does` | `first_moves` | `Use` | true | 66.7% | 99.3% | 24ms | `partial` | codex-rs/core/src/session/first_moves.rs |
| `codex_how_does_fresh_turn_context_pack` | `how_does` | `search_text` | `Skip` | false | 0.0% | 100.0% | 0ms | `pass_skip` | codex-rs/context-pack/src/lib.rs<br>codex-rs/core/src/session/first_moves.rs<br>codex-rs/core/src/session/turn.rs |
| `codex_multi_agent_policy_explanation` | `workflow_module` | `current_codex_graphify` | `Use` | true | 100.0% | 99.4% | 12ms | `pass` | - |
| `codex_multi_agent_policy_explanation` | `workflow_module` | `latest_claude_hook_shape` | `Use` | true | 100.0% | 99.4% | 16ms | `pass` | - |
| `codex_multi_agent_policy_explanation` | `workflow_module` | `exact_path_short_circuit_only` | `Use` | true | 100.0% | 99.4% | 13ms | `pass` | - |
| `codex_multi_agent_policy_explanation` | `workflow_module` | `advisory_widened_graphify` | `Use` | true | 100.0% | 99.4% | 19ms | `pass` | - |
| `codex_multi_agent_policy_explanation` | `workflow_module` | `conservative_graphify_candidate` | `Use` | true | 100.0% | 99.4% | 18ms | `pass` | - |
| `codex_multi_agent_policy_explanation` | `workflow_module` | `first_moves` | `Use` | true | 0.0% | 99.5% | 19ms | `miss` | codex-rs/core/src/tools/handlers/multi_agents_v2/spawn.rs<br>codex-rs/agent-policy/src/lib.rs<br>codex-rs/core/src/tools/handlers/multi_agents_tests.rs |
| `codex_multi_agent_policy_explanation` | `workflow_module` | `search_text` | `Skip` | false | 0.0% | 100.0% | 0ms | `pass_skip` | codex-rs/core/src/tools/handlers/multi_agents_v2/spawn.rs<br>codex-rs/agent-policy/src/lib.rs<br>codex-rs/core/src/tools/handlers/multi_agents_tests.rs |
| `serial_dead_cpp_audit_tools_discovery` | `broad_discovery` | `current_codex_graphify` | `Use` | true | 100.0% | 95.6% | 13ms | `pass` | - |
| `serial_dead_cpp_audit_tools_discovery` | `broad_discovery` | `latest_claude_hook_shape` | `Use` | true | 100.0% | 95.4% | 18ms | `pass` | - |
| `serial_dead_cpp_audit_tools_discovery` | `broad_discovery` | `exact_path_short_circuit_only` | `Use` | true | 100.0% | 95.6% | 16ms | `pass` | - |
| `serial_dead_cpp_audit_tools_discovery` | `broad_discovery` | `advisory_widened_graphify` | `Use` | true | 100.0% | 95.4% | 17ms | `pass` | - |
| `serial_dead_cpp_audit_tools_discovery` | `broad_discovery` | `conservative_graphify_candidate` | `Use` | true | 100.0% | 95.4% | 17ms | `pass` | - |
| `serial_dead_cpp_audit_tools_discovery` | `broad_discovery` | `first_moves` | `Use` | true | 100.0% | 96.2% | 6ms | `pass` | - |
| `serial_dead_cpp_audit_tools_discovery` | `broad_discovery` | `search_text` | `Skip` | false | 0.0% | 100.0% | 0ms | `pass_skip` | tools/dead_cpp_facade_python_audit.py<br>tools/dead_cpp_helper_audit.py<br>tools/remove_dead_cpp_facades.py |
| `codex_symbol_code_search` | `code_search` | `current_codex_graphify` | `Use` | true | 33.3% | 97.3% | 15ms | `partial` | codex-rs/context-pack/src/lib.rs<br>codex-rs/core/src/session/first_moves.rs |
| `codex_symbol_code_search` | `code_search` | `latest_claude_hook_shape` | `Use` | true | 33.3% | 97.2% | 21ms | `partial` | codex-rs/context-pack/src/lib.rs<br>codex-rs/core/src/session/first_moves.rs |
| `codex_symbol_code_search` | `code_search` | `exact_path_short_circuit_only` | `Use` | true | 33.3% | 97.3% | 14ms | `partial` | codex-rs/context-pack/src/lib.rs<br>codex-rs/core/src/session/first_moves.rs |
| `codex_symbol_code_search` | `code_search` | `advisory_widened_graphify` | `Use` | true | 33.3% | 97.2% | 21ms | `partial` | codex-rs/context-pack/src/lib.rs<br>codex-rs/core/src/session/first_moves.rs |
| `codex_symbol_code_search` | `code_search` | `conservative_graphify_candidate` | `Use` | true | 33.3% | 97.2% | 22ms | `partial` | codex-rs/context-pack/src/lib.rs<br>codex-rs/core/src/session/first_moves.rs |
| `codex_symbol_code_search` | `code_search` | `first_moves` | `Use` | true | 0.0% | 97.3% | 28ms | `miss` | codex-rs/context-pack/src/lib.rs<br>codex-rs/core/src/session/first_moves.rs<br>codex-rs/core/src/tools/handlers/multi_agents_v2/spawn.rs |
| `codex_symbol_code_search` | `code_search` | `search_text` | `Use` | true | 100.0% | 99.6% | 25ms | `pass` | - |
| `codex_policy_code_search` | `code_search` | `current_codex_graphify` | `Use` | true | 100.0% | 99.4% | 17ms | `pass` | - |
| `codex_policy_code_search` | `code_search` | `latest_claude_hook_shape` | `Use` | true | 100.0% | 99.4% | 20ms | `pass` | - |
| `codex_policy_code_search` | `code_search` | `exact_path_short_circuit_only` | `Use` | true | 100.0% | 99.4% | 18ms | `pass` | - |
| `codex_policy_code_search` | `code_search` | `advisory_widened_graphify` | `Use` | true | 100.0% | 99.4% | 25ms | `pass` | - |
| `codex_policy_code_search` | `code_search` | `conservative_graphify_candidate` | `Use` | true | 100.0% | 99.4% | 23ms | `pass` | - |
| `codex_policy_code_search` | `code_search` | `first_moves` | `Use` | true | 33.3% | 99.6% | 27ms | `partial` | codex-rs/core/src/tools/handlers/multi_agents_v2/spawn.rs<br>codex-rs/agent-policy/src/lib.rs |
| `codex_policy_code_search` | `code_search` | `search_text` | `Use` | true | 100.0% | 99.8% | 49ms | `pass` | - |
| `claude_hook_exact_basename` | `exact_path` | `current_codex_graphify` | `Use` | false | 0.0% | 100.0% | 0ms | `miss_no_packet` | graphify_scout_hook.py |
| `claude_hook_exact_basename` | `exact_path` | `latest_claude_hook_shape` | `Use` | true | 100.0% | 98.9% | 6ms | `pass` | - |
| `claude_hook_exact_basename` | `exact_path` | `exact_path_short_circuit_only` | `Use` | true | 100.0% | 98.9% | 2ms | `pass` | - |
| `claude_hook_exact_basename` | `exact_path` | `advisory_widened_graphify` | `Use` | true | 100.0% | 98.1% | 3ms | `pass` | - |
| `claude_hook_exact_basename` | `exact_path` | `conservative_graphify_candidate` | `Use` | true | 100.0% | 98.9% | 1ms | `pass` | - |
| `claude_hook_exact_basename` | `exact_path` | `first_moves` | `Use` | false | 0.0% | 100.0% | 0ms | `miss_no_packet` | graphify_scout_hook.py |
| `claude_hook_exact_basename` | `exact_path` | `search_text` | `Skip` | false | 0.0% | 100.0% | 0ms | `pass_skip` | graphify_scout_hook.py |
| `codex_exact_relative_path` | `exact_path` | `current_codex_graphify` | `Use` | false | 0.0% | 100.0% | 0ms | `miss_no_packet` | codex-rs/context-pack/src/lib.rs |
| `codex_exact_relative_path` | `exact_path` | `latest_claude_hook_shape` | `Use` | true | 100.0% | 98.8% | 5ms | `pass` | - |
| `codex_exact_relative_path` | `exact_path` | `exact_path_short_circuit_only` | `Use` | true | 100.0% | 98.8% | 1ms | `pass` | - |
| `codex_exact_relative_path` | `exact_path` | `advisory_widened_graphify` | `Use` | true | 100.0% | 95.3% | 15ms | `pass` | - |
| `codex_exact_relative_path` | `exact_path` | `conservative_graphify_candidate` | `Use` | true | 100.0% | 98.8% | 1ms | `pass` | - |
| `codex_exact_relative_path` | `exact_path` | `first_moves` | `Use` | true | 100.0% | 97.0% | 18ms | `pass` | - |
| `codex_exact_relative_path` | `exact_path` | `search_text` | `Skip` | false | 0.0% | 100.0% | 0ms | `pass_skip` | codex-rs/context-pack/src/lib.rs |
| `serial_duplicate_basename_exact` | `exact_path` | `current_codex_graphify` | `Use` | false | 0.0% | 100.0% | 0ms | `miss_no_packet` | core/pipeline_runner.cpp<br>src/pipeline_runner.cpp |
| `serial_duplicate_basename_exact` | `exact_path` | `latest_claude_hook_shape` | `Use` | true | 50.0% | 99.3% | 5ms | `partial` | src/pipeline_runner.cpp |
| `serial_duplicate_basename_exact` | `exact_path` | `exact_path_short_circuit_only` | `Use` | true | 100.0% | 99.3% | 1ms | `pass` | - |
| `serial_duplicate_basename_exact` | `exact_path` | `advisory_widened_graphify` | `Use` | false | 0.0% | 100.0% | 0ms | `miss_no_packet` | core/pipeline_runner.cpp<br>src/pipeline_runner.cpp |
| `serial_duplicate_basename_exact` | `exact_path` | `conservative_graphify_candidate` | `Use` | true | 100.0% | 99.3% | 1ms | `pass` | - |
| `serial_duplicate_basename_exact` | `exact_path` | `first_moves` | `Use` | true | 100.0% | 97.9% | 1ms | `pass` | - |
| `serial_duplicate_basename_exact` | `exact_path` | `search_text` | `Skip` | false | 0.0% | 100.0% | 0ms | `pass_skip` | core/pipeline_runner.cpp<br>src/pipeline_runner.cpp |
| `codex_missing_named_file_fallback` | `missing_file_fallback` | `current_codex_graphify` | `Use` | true | 100.0% | 94.8% | 10ms | `pass` | - |
| `codex_missing_named_file_fallback` | `missing_file_fallback` | `latest_claude_hook_shape` | `Use` | true | 100.0% | 94.7% | 15ms | `pass` | - |
| `codex_missing_named_file_fallback` | `missing_file_fallback` | `exact_path_short_circuit_only` | `Use` | true | 100.0% | 94.8% | 11ms | `pass` | - |
| `codex_missing_named_file_fallback` | `missing_file_fallback` | `advisory_widened_graphify` | `Use` | true | 100.0% | 94.7% | 13ms | `pass` | - |
| `codex_missing_named_file_fallback` | `missing_file_fallback` | `conservative_graphify_candidate` | `Use` | true | 100.0% | 94.7% | 14ms | `pass` | - |
| `codex_missing_named_file_fallback` | `missing_file_fallback` | `first_moves` | `Use` | true | 100.0% | 96.3% | 16ms | `pass` | - |
| `codex_missing_named_file_fallback` | `missing_file_fallback` | `search_text` | `Skip` | false | 0.0% | 100.0% | 0ms | `pass_skip` | codex-rs/context-pack/src/lib.rs |
| `short_continuation_negative` | `negative` | `current_codex_graphify` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |
| `short_continuation_negative` | `negative` | `latest_claude_hook_shape` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |
| `short_continuation_negative` | `negative` | `exact_path_short_circuit_only` | `Skip` | false | 100.0% | 100.0% | 2ms | `pass_skip` | - |
| `short_continuation_negative` | `negative` | `advisory_widened_graphify` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |
| `short_continuation_negative` | `negative` | `conservative_graphify_candidate` | `Skip` | false | 100.0% | 100.0% | 1ms | `pass_skip` | - |
| `short_continuation_negative` | `negative` | `first_moves` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |
| `short_continuation_negative` | `negative` | `search_text` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |
| `chitchat_negative` | `negative` | `current_codex_graphify` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |
| `chitchat_negative` | `negative` | `latest_claude_hook_shape` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |
| `chitchat_negative` | `negative` | `exact_path_short_circuit_only` | `Skip` | false | 100.0% | 100.0% | 1ms | `pass_skip` | - |
| `chitchat_negative` | `negative` | `advisory_widened_graphify` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |
| `chitchat_negative` | `negative` | `conservative_graphify_candidate` | `Skip` | false | 100.0% | 100.0% | 1ms | `pass_skip` | - |
| `chitchat_negative` | `negative` | `first_moves` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |
| `chitchat_negative` | `negative` | `search_text` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |
| `substring_contest_negative` | `negative` | `current_codex_graphify` | `Skip` | true | 0.0% | -1953.8% | 9ms | `reject_negative_injection` | - |
| `substring_contest_negative` | `negative` | `latest_claude_hook_shape` | `Skip` | false | 100.0% | 100.0% | 5ms | `pass_skip` | - |
| `substring_contest_negative` | `negative` | `exact_path_short_circuit_only` | `Skip` | true | 0.0% | -1953.8% | 8ms | `reject_negative_injection` | - |
| `substring_contest_negative` | `negative` | `advisory_widened_graphify` | `Skip` | false | 100.0% | 100.0% | 4ms | `pass_skip` | - |
| `substring_contest_negative` | `negative` | `conservative_graphify_candidate` | `Skip` | false | 100.0% | 100.0% | 5ms | `pass_skip` | - |
| `substring_contest_negative` | `negative` | `first_moves` | `Skip` | true | 0.0% | -1238.5% | 11ms | `reject_negative_injection` | - |
| `substring_contest_negative` | `negative` | `search_text` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |
| `existing_scout_negative` | `negative` | `current_codex_graphify` | `Skip` | true | 0.0% | -961.9% | 9ms | `reject_negative_injection` | - |
| `existing_scout_negative` | `negative` | `latest_claude_hook_shape` | `Skip` | false | 100.0% | 100.0% | 4ms | `pass_skip` | - |
| `existing_scout_negative` | `negative` | `exact_path_short_circuit_only` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |
| `existing_scout_negative` | `negative` | `advisory_widened_graphify` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |
| `existing_scout_negative` | `negative` | `conservative_graphify_candidate` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |
| `existing_scout_negative` | `negative` | `first_moves` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |
| `existing_scout_negative` | `negative` | `search_text` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |
| `docs_report_negative` | `negative` | `current_codex_graphify` | `Skip` | true | 0.0% | -1284.2% | 11ms | `reject_negative_injection` | - |
| `docs_report_negative` | `negative` | `latest_claude_hook_shape` | `Skip` | true | 0.0% | -1331.6% | 17ms | `reject_negative_injection` | - |
| `docs_report_negative` | `negative` | `exact_path_short_circuit_only` | `Skip` | true | 0.0% | -1284.2% | 12ms | `reject_negative_injection` | - |
| `docs_report_negative` | `negative` | `advisory_widened_graphify` | `Skip` | false | 100.0% | 100.0% | 2ms | `pass_skip` | - |
| `docs_report_negative` | `negative` | `conservative_graphify_candidate` | `Skip` | false | 100.0% | 100.0% | 3ms | `pass_skip` | - |
| `docs_report_negative` | `negative` | `first_moves` | `Skip` | true | 0.0% | -984.2% | 24ms | `reject_negative_injection` | - |
| `docs_report_negative` | `negative` | `search_text` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |
| `broad_common_search_negative` | `negative` | `current_codex_graphify` | `Skip` | true | 0.0% | -1388.9% | 13ms | `reject_negative_injection` | - |
| `broad_common_search_negative` | `negative` | `latest_claude_hook_shape` | `Skip` | true | 0.0% | -1433.3% | 19ms | `reject_negative_injection` | - |
| `broad_common_search_negative` | `negative` | `exact_path_short_circuit_only` | `Skip` | true | 0.0% | -1388.9% | 13ms | `reject_negative_injection` | - |
| `broad_common_search_negative` | `negative` | `advisory_widened_graphify` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |
| `broad_common_search_negative` | `negative` | `conservative_graphify_candidate` | `Skip` | false | 100.0% | 100.0% | 2ms | `pass_skip` | - |
| `broad_common_search_negative` | `negative` | `first_moves` | `Skip` | true | 0.0% | -1366.7% | 30ms | `reject_negative_injection` | - |
| `broad_common_search_negative` | `negative` | `search_text` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |
| `bare_symbol_negative` | `negative` | `current_codex_graphify` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |
| `bare_symbol_negative` | `negative` | `latest_claude_hook_shape` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |
| `bare_symbol_negative` | `negative` | `exact_path_short_circuit_only` | `Skip` | false | 100.0% | 100.0% | 2ms | `pass_skip` | - |
| `bare_symbol_negative` | `negative` | `advisory_widened_graphify` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |
| `bare_symbol_negative` | `negative` | `conservative_graphify_candidate` | `Skip` | false | 100.0% | 100.0% | 2ms | `pass_skip` | - |
| `bare_symbol_negative` | `negative` | `first_moves` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |
| `bare_symbol_negative` | `negative` | `search_text` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |
| `weak_verb_single_symbol_negative` | `negative` | `current_codex_graphify` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |
| `weak_verb_single_symbol_negative` | `negative` | `latest_claude_hook_shape` | `Skip` | true | 0.0% | -2470.0% | 14ms | `reject_negative_injection` | - |
| `weak_verb_single_symbol_negative` | `negative` | `exact_path_short_circuit_only` | `Skip` | false | 100.0% | 100.0% | 3ms | `pass_skip` | - |
| `weak_verb_single_symbol_negative` | `negative` | `advisory_widened_graphify` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |
| `weak_verb_single_symbol_negative` | `negative` | `conservative_graphify_candidate` | `Skip` | false | 100.0% | 100.0% | 2ms | `pass_skip` | - |
| `weak_verb_single_symbol_negative` | `negative` | `first_moves` | `Skip` | true | 0.0% | -120.0% | 1ms | `reject_negative_injection` | - |
| `weak_verb_single_symbol_negative` | `negative` | `search_text` | `Skip` | false | 100.0% | 100.0% | 0ms | `pass_skip` | - |

## Notes

- `latest_claude_hook_shape` mirrors the current Claude hook behavior, including exact mode and advisory wording.
- The latest Claude hook also adds a 5-minute inventory cache; this benchmark uses one shared per-repo inventory per run, so latency numbers represent warm-cache candidate behavior rather than first-turn cold filesystem walks.
- `conservative_graphify_candidate` keeps the useful exact/advisory deltas but skips docs/report, broad common search, and weak verb-plus-single-symbol prompts.
- `search_text` is only considered on code-search cases.