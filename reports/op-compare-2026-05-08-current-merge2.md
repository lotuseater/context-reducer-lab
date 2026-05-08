# Current Operation Comparison

Generated: 1778222147
Artifacts: C:\Users\Oleh\Documents\GitHub\context-reducer-lab\reports\op-compare-2026-05-08-current-merge2
Max candidates: 24
Max packet tokens: 1200

## Intent Policy

| operation | intent | replacement policy | useful when | not for |
| --- | --- | --- | --- | --- |
| `context_scout_map` | `path_selection` | `shadow_or_prompt_scoped_advice` | choosing high-value first reads before broad exploration | answering without reading the selected files |
| `current_codex_source` | `unknown` | `shadow_only` | collecting evidence before promotion | direct replacement |
| `directory_listing_compact` | `repo_inventory` | `shadow_only` | orienting to repo layout or selecting likely directories | exhaustive file inventory or scripts that consume the raw list |
| `existing_tool_seeded` | `unknown` | `shadow_only` | collecting evidence before promotion | direct replacement |
| `first_moves_scout_merge` | `unknown` | `shadow_only` | collecting evidence before promotion | direct replacement |
| `git_filtered_diff_digest` | `diff_orientation` | `needs_artifact` | triaging where a large diff changed | code review or patch reconstruction |
| `git_history_digest` | `history_orientation` | `shadow_only` | finding likely recent commits or touched files | audit trails that need exact git log output |
| `lab_alternative` | `unknown` | `shadow_only` | collecting evidence before promotion | direct replacement |
| `raw_rg` | `unknown` | `shadow_only` | collecting evidence before promotion | direct replacement |
| `read_required_files` | `baseline` | `not_a_reducer` | measuring reducer quality | promotion as a reducer |
| `rg_count_digest` | `distribution_counting` | `shadow_only` | estimating where a pattern is concentrated | understanding the matched code or proving exact occurrences |
| `rg_file_set_digest` | `file_discovery` | `shadow_or_direct_file_set_only` | deciding which files mention a pattern before targeted reads | line evidence, surrounding code context, or exhaustive grep output |
| `rg_files_compact` | `repo_inventory` | `shadow_only` | orienting to repo layout or selecting likely directories | exhaustive file inventory or scripts that consume the raw list |
| `search_text` | `snippet_discovery` | `explicit_tool_or_shadow_only` | finding representative matches that guide next file reads | auditing every grep hit or preserving raw rg formatting |

## Decisions

| family | operation | variant | verdict | records | avg saved tokens | avg saved % | avg coverage % | reason |
| --- | --- | --- | --- | ---: | ---: | ---: | ---: | --- |
| `current_op` | `raw_rg` | `rg_n_baseline` | `needs_artifact_or_caps` | 12 | 0.0 | 0.0 | 100.0 | shadow_candidate=0 fallback=3 avg_coverage=100.0 |
| `current_op` | `read_required_files` | `whole_file_baseline` | `shadow_only` | 4 | 0.0 | 0.0 | 100.0 | shadow_candidate=0 fallback=0 avg_coverage=100.0 |
| `current_scout` | `context_scout_map` | `changed_area_scout` | `needs_artifact_or_caps` | 4 | 8864.5 | 86.4 | 15.0 | shadow_candidate=0 fallback=1 avg_coverage=15.0 |
| `current_scout` | `context_scout_map` | `hybrid_ranked_scout` | `needs_artifact_or_caps` | 4 | 8857.0 | 86.3 | 10.0 | shadow_candidate=0 fallback=2 avg_coverage=10.0 |
| `current_scout` | `context_scout_map` | `inventory_anchor_scout` | `needs_artifact_or_caps` | 4 | 8863.5 | 86.4 | 15.0 | shadow_candidate=0 fallback=1 avg_coverage=15.0 |
| `current_scout` | `context_scout_map` | `session_memory_scout` | `discard` | 4 | 9882.2 | 97.9 | 0.0 | shadow_candidate=0 fallback=0 avg_coverage=0.0 |
| `current_scout` | `context_scout_map` | `symbol_graph_lite_scout` | `needs_artifact_or_caps` | 4 | 8864.8 | 86.4 | 10.0 | shadow_candidate=0 fallback=2 avg_coverage=10.0 |
| `current_scout` | `context_scout_map` | `topic_catalog_scout` | `needs_artifact_or_caps` | 4 | 8861.2 | 86.4 | 10.0 | shadow_candidate=0 fallback=1 avg_coverage=10.0 |
| `diff` | `git_filtered_diff_digest` | `baseline_digest` | `needs_artifact_or_caps` | 4 | 35959.5 | -451.0 | 100.0 | shadow_candidate=0 fallback=3 avg_coverage=100.0 |
| `first_moves` | `current_codex_source` | `source_extracted` | `keep_shadow_collect_more` | 4 | 9686.0 | 96.1 | 30.0 | shadow_candidate=1 fallback=0 avg_coverage=30.0 |
| `first_moves` | `existing_tool_seeded` | `search_seeded_component_merge` | `keep_shadow_collect_more` | 4 | 8912.2 | 86.8 | 76.7 | shadow_candidate=1 fallback=1 avg_coverage=76.7 |
| `first_moves` | `first_moves_scout_merge` | `real_signal_merge` | `discard` | 4 | 9284.8 | 91.3 | 25.0 | shadow_candidate=0 fallback=0 avg_coverage=25.0 |
| `first_moves` | `lab_alternative` | `component_sweep` | `keep_shadow_collect_more` | 4 | 9744.8 | 96.4 | 38.3 | shadow_candidate=1 fallback=0 avg_coverage=38.3 |
| `first_moves` | `lab_alternative` | `lab_native_like` | `discard` | 4 | 9556.8 | 94.3 | 37.5 | shadow_candidate=0 fallback=0 avg_coverage=37.5 |
| `first_moves` | `lab_alternative` | `path_lexical` | `keep_shadow_collect_more` | 4 | 9210.8 | 90.3 | 57.5 | shadow_candidate=2 fallback=0 avg_coverage=57.5 |
| `git` | `git_history_digest` | `baseline_digest` | `needs_artifact_or_caps` | 4 | 1159.2 | 59.3 | 90.2 | shadow_candidate=0 fallback=4 avg_coverage=90.2 |
| `listing` | `directory_listing_compact` | `grouped_path_digest` | `needs_artifact_or_caps` | 4 | 30639.2 | 94.5 | 5.9 | shadow_candidate=0 fallback=4 avg_coverage=5.9 |
| `search` | `rg_count_digest` | `path_count_digest` | `needs_artifact_or_caps` | 12 | 33029.0 | 85.3 | 100.0 | shadow_candidate=0 fallback=12 avg_coverage=100.0 |
| `search` | `rg_file_set_digest` | `baseline_digest` | `keep_shadow_collect_more` | 12 | 33073.9 | 86.8 | 100.0 | shadow_candidate=9 fallback=3 avg_coverage=100.0 |
| `search` | `rg_files_compact` | `baseline_digest` | `needs_artifact_or_caps` | 4 | 46952.8 | 95.1 | 6.2 | shadow_candidate=0 fallback=4 avg_coverage=6.2 |
| `search` | `search_text` | `grouped_cap_plus_one` | `needs_artifact_or_caps` | 12 | 31575.1 | 42.9 | 82.6 | shadow_candidate=0 fallback=10 avg_coverage=82.6 |

## Records

| family | operation | variant | repo | case | verdict | saved tokens | saved % | coverage % | fallback | missing |
| --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | --- | ---: |
| `current_op` | `read_required_files` | `whole_file_baseline` | `codex` | `codex_context_reducers` | `baseline` | 0 | 0.0 | 100.0 | false | 0 |
| `current_op` | `raw_rg` | `rg_n_baseline` | `codex` | `codex_context_reducers` | `fail_savings` | 0 | 0.0 | 100.0 | false | 0 |
| `search` | `rg_file_set_digest` | `baseline_digest` | `codex` | `codex_context_reducers` | `shadow_candidate` | 6574 | 93.2 | 100.0 | false | 0 |
| `search` | `rg_count_digest` | `path_count_digest` | `codex` | `codex_context_reducers` | `fallback_required` | 6534 | 92.6 | 100.0 | true | 0 |
| `search` | `search_text` | `grouped_cap_plus_one` | `codex` | `codex_context_reducers` | `fallback_required` | 3677 | 52.1 | 100.0 | true | 0 |
| `current_op` | `raw_rg` | `rg_n_baseline` | `codex` | `codex_context_reducers` | `fail_savings` | 0 | 0.0 | 100.0 | false | 0 |
| `search` | `rg_file_set_digest` | `baseline_digest` | `codex` | `codex_context_reducers` | `shadow_candidate` | 1163 | 89.3 | 100.0 | false | 0 |
| `search` | `rg_count_digest` | `path_count_digest` | `codex` | `codex_context_reducers` | `fallback_required` | 1150 | 88.3 | 100.0 | true | 0 |
| `search` | `search_text` | `grouped_cap_plus_one` | `codex` | `codex_context_reducers` | `fallback_required` | 518 | 39.8 | 100.0 | true | 0 |
| `current_op` | `raw_rg` | `rg_n_baseline` | `codex` | `codex_context_reducers` | `fail_savings` | 0 | 0.0 | 100.0 | false | 0 |
| `search` | `rg_file_set_digest` | `baseline_digest` | `codex` | `codex_context_reducers` | `shadow_candidate` | 2372 | 90.3 | 100.0 | false | 0 |
| `search` | `rg_count_digest` | `path_count_digest` | `codex` | `codex_context_reducers` | `fallback_required` | 2348 | 89.3 | 100.0 | true | 0 |
| `search` | `search_text` | `grouped_cap_plus_one` | `codex` | `codex_context_reducers` | `fallback_required` | 851 | 32.4 | 100.0 | true | 0 |
| `search` | `rg_files_compact` | `baseline_digest` | `codex` | `codex_context_reducers` | `fallback_required` | 61095 | 98.7 | 2.6 | true | 3043 |
| `listing` | `directory_listing_compact` | `grouped_path_digest` | `codex` | `codex_context_reducers` | `fallback_required` | 39370 | 98.1 | 2.5 | true | 3096 |
| `git` | `git_history_digest` | `baseline_digest` | `codex` | `codex_context_reducers` | `fallback_required` | 1268 | 58.3 | 87.0 | true | 12 |
| `diff` | `git_filtered_diff_digest` | `baseline_digest` | `codex` | `codex_context_reducers` | `fallback_required` | 47953 | 98.7 | 100.0 | true | 0 |
| `current_scout` | `context_scout_map` | `inventory_anchor_scout` | `codex` | `codex_context_reducers` | `discard` | 15326 | 92.9 | 40.0 | false | 3 |
| `current_scout` | `context_scout_map` | `changed_area_scout` | `codex` | `codex_context_reducers` | `discard` | 15327 | 92.9 | 40.0 | false | 3 |
| `current_scout` | `context_scout_map` | `topic_catalog_scout` | `codex` | `codex_context_reducers` | `discard` | 15322 | 92.8 | 20.0 | false | 4 |
| `current_scout` | `context_scout_map` | `symbol_graph_lite_scout` | `codex` | `codex_context_reducers` | `discard` | 15315 | 92.8 | 20.0 | false | 4 |
| `current_scout` | `context_scout_map` | `session_memory_scout` | `codex` | `codex_context_reducers` | `discard` | 16294 | 98.7 | 0.0 | false | 5 |
| `current_scout` | `context_scout_map` | `hybrid_ranked_scout` | `codex` | `codex_context_reducers` | `discard` | 15310 | 92.8 | 20.0 | false | 4 |
| `first_moves` | `current_codex_source` | `source_extracted` | `codex` | `codex_context_reducers` | `discard` | 15815 | 95.8 | 20.0 | false | 4 |
| `first_moves` | `lab_alternative` | `lab_native_like` | `codex` | `codex_context_reducers` | `shadow_only` | 16019 | 97.1 | 60.0 | false | 2 |
| `first_moves` | `lab_alternative` | `path_lexical` | `codex` | `codex_context_reducers` | `shadow_candidate` | 15512 | 94.0 | 80.0 | false | 1 |
| `first_moves` | `lab_alternative` | `component_sweep` | `codex` | `codex_context_reducers` | `discard` | 16142 | 97.8 | 40.0 | false | 3 |
| `first_moves` | `existing_tool_seeded` | `search_seeded_component_merge` | `codex` | `codex_context_reducers` | `discard` | 15366 | 93.1 | 40.0 | false | 3 |
| `first_moves` | `first_moves_scout_merge` | `real_signal_merge` | `codex` | `codex_context_reducers` | `shadow_only` | 15607 | 94.6 | 60.0 | false | 2 |
| `current_op` | `read_required_files` | `whole_file_baseline` | `Serial_to_Google_Doc_topdown` | `serial_cpp_facades` | `baseline` | 0 | 0.0 | 100.0 | false | 0 |
| `current_op` | `raw_rg` | `rg_n_baseline` | `Serial_to_Google_Doc_topdown` | `serial_cpp_facades` | `fallback_required` | 0 | 0.0 | 100.0 | true | 0 |
| `search` | `rg_file_set_digest` | `baseline_digest` | `Serial_to_Google_Doc_topdown` | `serial_cpp_facades` | `fallback_required` | 2949 | 74.5 | 100.0 | true | 0 |
| `search` | `rg_count_digest` | `path_count_digest` | `Serial_to_Google_Doc_topdown` | `serial_cpp_facades` | `fallback_required` | 2878 | 72.8 | 100.0 | true | 0 |
| `search` | `search_text` | `grouped_cap_plus_one` | `Serial_to_Google_Doc_topdown` | `serial_cpp_facades` | `fallback_required` | 2150 | 54.3 | 56.8 | true | 38 |
| `current_op` | `raw_rg` | `rg_n_baseline` | `Serial_to_Google_Doc_topdown` | `serial_cpp_facades` | `fallback_required` | 0 | 0.0 | 100.0 | true | 0 |
| `search` | `rg_file_set_digest` | `baseline_digest` | `Serial_to_Google_Doc_topdown` | `serial_cpp_facades` | `fallback_required` | 341617 | 99.4 | 100.0 | true | 0 |
| `search` | `rg_count_digest` | `path_count_digest` | `Serial_to_Google_Doc_topdown` | `serial_cpp_facades` | `fallback_required` | 341442 | 99.4 | 100.0 | true | 0 |
| `search` | `search_text` | `grouped_cap_plus_one` | `Serial_to_Google_Doc_topdown` | `serial_cpp_facades` | `fallback_required` | 338558 | 98.6 | 30.1 | true | 116 |
| `current_op` | `raw_rg` | `rg_n_baseline` | `Serial_to_Google_Doc_topdown` | `serial_cpp_facades` | `fallback_required` | 0 | 0.0 | 100.0 | true | 0 |
| `search` | `rg_file_set_digest` | `baseline_digest` | `Serial_to_Google_Doc_topdown` | `serial_cpp_facades` | `fallback_required` | 10235 | 90.1 | 100.0 | true | 0 |
| `search` | `rg_count_digest` | `path_count_digest` | `Serial_to_Google_Doc_topdown` | `serial_cpp_facades` | `fallback_required` | 10164 | 89.4 | 100.0 | true | 0 |
| `search` | `search_text` | `grouped_cap_plus_one` | `Serial_to_Google_Doc_topdown` | `serial_cpp_facades` | `fallback_required` | 6243 | 54.9 | 57.5 | true | 37 |
| `search` | `rg_files_compact` | `baseline_digest` | `Serial_to_Google_Doc_topdown` | `serial_cpp_facades` | `fallback_required` | 4526 | 84.2 | 17.0 | true | 391 |
| `listing` | `directory_listing_compact` | `grouped_path_digest` | `Serial_to_Google_Doc_topdown` | `serial_cpp_facades` | `fallback_required` | 4447 | 83.9 | 16.0 | true | 419 |
| `git` | `git_history_digest` | `baseline_digest` | `Serial_to_Google_Doc_topdown` | `serial_cpp_facades` | `fallback_required` | 833 | 62.4 | 100.0 | true | 0 |
| `diff` | `git_filtered_diff_digest` | `baseline_digest` | `Serial_to_Google_Doc_topdown` | `serial_cpp_facades` | `fail_savings` | -21 | -2100.0 | 100.0 | false | 0 |
| `current_scout` | `context_scout_map` | `inventory_anchor_scout` | `Serial_to_Google_Doc_topdown` | `serial_cpp_facades` | `needs_improvement` | 8957 | 87.9 | 0.0 | true | 3 |
| `current_scout` | `context_scout_map` | `changed_area_scout` | `Serial_to_Google_Doc_topdown` | `serial_cpp_facades` | `needs_improvement` | 8958 | 87.9 | 0.0 | true | 3 |
| `current_scout` | `context_scout_map` | `topic_catalog_scout` | `Serial_to_Google_Doc_topdown` | `serial_cpp_facades` | `needs_improvement` | 8953 | 87.9 | 0.0 | true | 3 |
| `current_scout` | `context_scout_map` | `symbol_graph_lite_scout` | `Serial_to_Google_Doc_topdown` | `serial_cpp_facades` | `needs_improvement` | 8986 | 88.2 | 0.0 | true | 3 |
| `current_scout` | `context_scout_map` | `session_memory_scout` | `Serial_to_Google_Doc_topdown` | `serial_cpp_facades` | `discard` | 10100 | 99.1 | 0.0 | false | 3 |
| `current_scout` | `context_scout_map` | `hybrid_ranked_scout` | `Serial_to_Google_Doc_topdown` | `serial_cpp_facades` | `needs_improvement` | 8972 | 88.1 | 0.0 | true | 3 |
| `first_moves` | `current_codex_source` | `source_extracted` | `Serial_to_Google_Doc_topdown` | `serial_cpp_facades` | `discard` | 10148 | 99.6 | 0.0 | false | 3 |
| `first_moves` | `lab_alternative` | `lab_native_like` | `Serial_to_Google_Doc_topdown` | `serial_cpp_facades` | `discard` | 9664 | 94.9 | 0.0 | false | 3 |
| `first_moves` | `lab_alternative` | `path_lexical` | `Serial_to_Google_Doc_topdown` | `serial_cpp_facades` | `discard` | 9610 | 94.3 | 0.0 | false | 3 |
| `first_moves` | `lab_alternative` | `component_sweep` | `Serial_to_Google_Doc_topdown` | `serial_cpp_facades` | `discard` | 9964 | 97.8 | 33.3 | false | 2 |
| `first_moves` | `existing_tool_seeded` | `search_seeded_component_merge` | `Serial_to_Google_Doc_topdown` | `serial_cpp_facades` | `shadow_only` | 9128 | 89.6 | 66.7 | false | 1 |
| `first_moves` | `first_moves_scout_merge` | `real_signal_merge` | `Serial_to_Google_Doc_topdown` | `serial_cpp_facades` | `discard` | 9573 | 94.0 | 0.0 | false | 3 |
| `current_op` | `read_required_files` | `whole_file_baseline` | `codex` | `session_discovery` | `baseline` | 0 | 0.0 | 100.0 | false | 0 |
| `current_op` | `raw_rg` | `rg_n_baseline` | `codex` | `session_discovery` | `fail_savings` | 0 | 0.0 | 100.0 | false | 0 |
| `search` | `rg_file_set_digest` | `baseline_digest` | `codex` | `session_discovery` | `shadow_candidate` | 473 | 84.8 | 100.0 | false | 0 |
| `search` | `rg_count_digest` | `path_count_digest` | `codex` | `session_discovery` | `fallback_required` | 464 | 83.2 | 100.0 | true | 0 |
| `search` | `search_text` | `grouped_cap_plus_one` | `codex` | `session_discovery` | `fallback_required` | 93 | 16.7 | 100.0 | true | 0 |
| `current_op` | `raw_rg` | `rg_n_baseline` | `codex` | `session_discovery` | `fail_savings` | 0 | 0.0 | 100.0 | false | 0 |
| `search` | `rg_file_set_digest` | `baseline_digest` | `codex` | `session_discovery` | `shadow_candidate` | 62 | 60.8 | 100.0 | false | 0 |
| `search` | `rg_count_digest` | `path_count_digest` | `codex` | `session_discovery` | `fallback_required` | 55 | 53.9 | 100.0 | true | 0 |
| `search` | `search_text` | `grouped_cap_plus_one` | `codex` | `session_discovery` | `fail_savings` | -8 | -7.8 | 100.0 | false | 0 |
| `current_op` | `raw_rg` | `rg_n_baseline` | `codex` | `session_discovery` | `fail_savings` | 0 | 0.0 | 100.0 | false | 0 |
| `search` | `rg_file_set_digest` | `baseline_digest` | `codex` | `session_discovery` | `shadow_candidate` | 320 | 82.9 | 100.0 | false | 0 |
| `search` | `rg_count_digest` | `path_count_digest` | `codex` | `session_discovery` | `fallback_required` | 312 | 80.8 | 100.0 | true | 0 |
| `search` | `search_text` | `grouped_cap_plus_one` | `codex` | `session_discovery` | `fail_savings` | 65 | 16.8 | 100.0 | false | 0 |
| `search` | `rg_files_compact` | `baseline_digest` | `codex` | `session_discovery` | `fallback_required` | 61095 | 98.7 | 2.6 | true | 3043 |
| `listing` | `directory_listing_compact` | `grouped_path_digest` | `codex` | `session_discovery` | `fallback_required` | 39370 | 98.1 | 2.5 | true | 3096 |
| `git` | `git_history_digest` | `baseline_digest` | `codex` | `session_discovery` | `fallback_required` | 1268 | 58.3 | 87.0 | true | 12 |
| `diff` | `git_filtered_diff_digest` | `baseline_digest` | `codex` | `session_discovery` | `fallback_required` | 47953 | 98.7 | 100.0 | true | 0 |
| `current_scout` | `context_scout_map` | `inventory_anchor_scout` | `codex` | `session_discovery` | `discard` | 5781 | 83.1 | 0.0 | false | 2 |
| `current_scout` | `context_scout_map` | `changed_area_scout` | `codex` | `session_discovery` | `discard` | 5782 | 83.1 | 0.0 | false | 2 |
| `current_scout` | `context_scout_map` | `topic_catalog_scout` | `codex` | `session_discovery` | `discard` | 5769 | 82.9 | 0.0 | false | 2 |
| `current_scout` | `context_scout_map` | `symbol_graph_lite_scout` | `codex` | `session_discovery` | `needs_improvement` | 5754 | 82.7 | 0.0 | true | 2 |
| `current_scout` | `context_scout_map` | `session_memory_scout` | `codex` | `session_discovery` | `discard` | 6752 | 97.1 | 0.0 | false | 2 |
| `current_scout` | `context_scout_map` | `hybrid_ranked_scout` | `codex` | `session_discovery` | `needs_improvement` | 5755 | 82.7 | 0.0 | true | 2 |
| `first_moves` | `current_codex_source` | `source_extracted` | `codex` | `session_discovery` | `discard` | 6386 | 91.8 | 0.0 | false | 2 |
| `first_moves` | `lab_alternative` | `lab_native_like` | `codex` | `session_discovery` | `shadow_only` | 6447 | 92.7 | 50.0 | false | 1 |
| `first_moves` | `lab_alternative` | `path_lexical` | `codex` | `session_discovery` | `shadow_only` | 6228 | 89.5 | 50.0 | false | 1 |
| `first_moves` | `lab_alternative` | `component_sweep` | `codex` | `session_discovery` | `discard` | 6732 | 96.8 | 0.0 | false | 2 |
| `first_moves` | `existing_tool_seeded` | `search_seeded_component_merge` | `codex` | `session_discovery` | `shadow_candidate` | 6061 | 87.1 | 100.0 | false | 0 |
| `first_moves` | `first_moves_scout_merge` | `real_signal_merge` | `codex` | `session_discovery` | `discard` | 6181 | 88.9 | 0.0 | false | 2 |
| `current_op` | `read_required_files` | `whole_file_baseline` | `codex` | `token_saving_research` | `baseline` | 0 | 0.0 | 100.0 | false | 0 |
| `current_op` | `raw_rg` | `rg_n_baseline` | `codex` | `token_saving_research` | `fail_savings` | 0 | 0.0 | 100.0 | false | 0 |
| `search` | `rg_file_set_digest` | `baseline_digest` | `codex` | `token_saving_research` | `shadow_candidate` | 28077 | 96.1 | 100.0 | false | 0 |
| `search` | `rg_count_digest` | `path_count_digest` | `codex` | `token_saving_research` | `fallback_required` | 27989 | 95.8 | 100.0 | true | 0 |
| `search` | `search_text` | `grouped_cap_plus_one` | `codex` | `token_saving_research` | `fallback_required` | 25628 | 87.7 | 47.2 | true | 56 |
| `current_op` | `raw_rg` | `rg_n_baseline` | `codex` | `token_saving_research` | `fail_savings` | 0 | 0.0 | 100.0 | false | 0 |
| `search` | `rg_file_set_digest` | `baseline_digest` | `codex` | `token_saving_research` | `shadow_candidate` | 673 | 89.6 | 100.0 | false | 0 |
| `search` | `rg_count_digest` | `path_count_digest` | `codex` | `token_saving_research` | `fallback_required` | 664 | 88.4 | 100.0 | true | 0 |
| `search` | `search_text` | `grouped_cap_plus_one` | `codex` | `token_saving_research` | `fallback_required` | 275 | 36.6 | 100.0 | true | 0 |
| `current_op` | `raw_rg` | `rg_n_baseline` | `codex` | `token_saving_research` | `fail_savings` | 0 | 0.0 | 100.0 | false | 0 |
| `search` | `rg_file_set_digest` | `baseline_digest` | `codex` | `token_saving_research` | `shadow_candidate` | 2372 | 90.3 | 100.0 | false | 0 |
| `search` | `rg_count_digest` | `path_count_digest` | `codex` | `token_saving_research` | `fallback_required` | 2348 | 89.3 | 100.0 | true | 0 |
| `search` | `search_text` | `grouped_cap_plus_one` | `codex` | `token_saving_research` | `fallback_required` | 851 | 32.4 | 100.0 | true | 0 |
| `search` | `rg_files_compact` | `baseline_digest` | `codex` | `token_saving_research` | `fallback_required` | 61095 | 98.7 | 2.6 | true | 3043 |
| `listing` | `directory_listing_compact` | `grouped_path_digest` | `codex` | `token_saving_research` | `fallback_required` | 39370 | 98.1 | 2.5 | true | 3096 |
| `git` | `git_history_digest` | `baseline_digest` | `codex` | `token_saving_research` | `fallback_required` | 1268 | 58.3 | 87.0 | true | 12 |
| `diff` | `git_filtered_diff_digest` | `baseline_digest` | `codex` | `token_saving_research` | `fallback_required` | 47953 | 98.7 | 100.0 | true | 0 |
| `current_scout` | `context_scout_map` | `inventory_anchor_scout` | `codex` | `token_saving_research` | `discard` | 5390 | 81.8 | 20.0 | false | 4 |
| `current_scout` | `context_scout_map` | `changed_area_scout` | `codex` | `token_saving_research` | `discard` | 5391 | 81.8 | 20.0 | false | 4 |
| `current_scout` | `context_scout_map` | `topic_catalog_scout` | `codex` | `token_saving_research` | `discard` | 5401 | 82.0 | 20.0 | false | 4 |
| `current_scout` | `context_scout_map` | `symbol_graph_lite_scout` | `codex` | `token_saving_research` | `discard` | 5404 | 82.0 | 20.0 | false | 4 |
| `current_scout` | `context_scout_map` | `session_memory_scout` | `codex` | `token_saving_research` | `discard` | 6383 | 96.9 | 0.0 | false | 5 |
| `current_scout` | `context_scout_map` | `hybrid_ranked_scout` | `codex` | `token_saving_research` | `discard` | 5391 | 81.8 | 20.0 | false | 4 |
| `first_moves` | `current_codex_source` | `source_extracted` | `codex` | `token_saving_research` | `shadow_candidate` | 6395 | 97.0 | 100.0 | false | 0 |
| `first_moves` | `lab_alternative` | `lab_native_like` | `codex` | `token_saving_research` | `discard` | 6097 | 92.5 | 40.0 | false | 3 |
| `first_moves` | `lab_alternative` | `path_lexical` | `codex` | `token_saving_research` | `shadow_candidate` | 5493 | 83.4 | 100.0 | false | 0 |
| `first_moves` | `lab_alternative` | `component_sweep` | `codex` | `token_saving_research` | `shadow_candidate` | 6141 | 93.2 | 80.0 | false | 1 |
| `first_moves` | `existing_tool_seeded` | `search_seeded_component_merge` | `codex` | `token_saving_research` | `needs_improvement` | 5094 | 77.3 | 100.0 | true | 0 |
| `first_moves` | `first_moves_scout_merge` | `real_signal_merge` | `codex` | `token_saving_research` | `discard` | 5778 | 87.7 | 40.0 | false | 3 |