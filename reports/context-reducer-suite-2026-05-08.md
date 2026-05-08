# Context Reducer Suite

- schema: `context_reducer_lab.suite.v1`
- timestamp: `1778222124`
- cases: `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\cases/default_cases.json`
- max_candidates: 12
- max_packet_tokens: 1200
- records: 193

## Intent Policy

| operation | intent | replacement policy | useful when | not for |
| --- | --- | --- | --- | --- |
| `artifact_handle_digest` | `artifact_handle` | `needs_artifact` | keeping large logs available without inlining them | standalone direct output replacement |
| `conversation_research_distillate` | `research_distillate` | `needs_artifact` | turning long prior work into a navigable brief | quote-level transcript recovery |
| `diff_hunk_summary` | `diff_orientation` | `needs_artifact` | triaging where a large diff changed | code review or patch reconstruction |
| `directory_listing_compact` | `repo_inventory` | `shadow_only` | orienting to repo layout or selecting likely directories | exhaustive file inventory or scripts that consume the raw list |
| `file_excerpt_digest` | `read_orientation` | `explicit_tool_or_shadow_only` | choosing where in a file to read next | editing without reading exact source |
| `file_outline` | `read_orientation` | `explicit_tool_or_shadow_only` | choosing where in a file to read next | editing without reading exact source |
| `git_changed_files` | `git_changed_path_summary` | `shadow_only` | finding which files changed and rough change shape | reviewing exact diff content |
| `git_diffstat_compact` | `git_summary` | `direct_only_when_original_is_summary` | checking change size and touched files | reviewing changed code hunks |
| `git_filtered_diff_digest` | `diff_orientation` | `needs_artifact` | triaging where a large diff changed | code review or patch reconstruction |
| `git_history_digest` | `history_orientation` | `shadow_only` | finding likely recent commits or touched files | audit trails that need exact git log output |
| `git_name_status_compact` | `git_changed_path_summary` | `shadow_only` | finding which files changed and rough change shape | reviewing exact diff content |
| `git_numstat_compact` | `git_changed_path_summary` | `shadow_only` | finding which files changed and rough change shape | reviewing exact diff content |
| `process_table_compact` | `runtime_orientation` | `shadow_only` | checking whether relevant processes exist | exact PID/table automation without raw output |
| `project_file_index` | `path_selection` | `shadow_or_prompt_scoped_advice` | choosing high-value first reads before broad exploration | answering without reading the selected files |
| `read_file_slice` | `read_orientation` | `explicit_tool_or_shadow_only` | choosing where in a file to read next | editing without reading exact source |
| `repo_context_prior` | `path_selection` | `shadow_only` | comparing first-read ranking strategies | direct prompt injection without real-session shadow wins |
| `rg_count_digest` | `distribution_counting` | `shadow_only` | estimating where a pattern is concentrated | understanding the matched code or proving exact occurrences |
| `rg_file_set_digest` | `file_discovery` | `shadow_or_direct_file_set_only` | deciding which files mention a pattern before targeted reads | line evidence, surrounding code context, or exhaustive grep output |
| `rg_files_compact` | `repo_inventory` | `shadow_only` | orienting to repo layout or selecting likely directories | exhaustive file inventory or scripts that consume the raw list |
| `rg_json_digest` | `search_output_digest` | `shadow_only` | summarizing large search outputs for routing | exact command output, JSON consumers, or copyable diagnostics |
| `run_check_digest` | `check_diagnostics` | `needs_artifact` | surfacing likely build/test failures quickly | full build logs, flaky timing analysis, or copied compiler output |
| `scoped_instruction_shards` | `instruction_scope` | `prompt_scope_candidate` | selecting task-relevant instruction subsets | removing mandatory global policy text without a hard safety gate |
| `search_text` | `snippet_discovery` | `explicit_tool_or_shadow_only` | finding representative matches that guide next file reads | auditing every grep hit or preserving raw rg formatting |
| `select_string_digest` | `search_output_digest` | `shadow_only` | summarizing large search outputs for routing | exact command output, JSON consumers, or copyable diagnostics |
| `session_find` | `session_discovery` | `shadow_only` | finding likely recent sessions to inspect | recovering exact transcript content without opening the artifact |

## Decisions

| family | operation | variant | verdict | records | avg saved tokens | avg saved % | avg coverage % | reason |
| --- | --- | --- | --- | ---: | ---: | ---: | ---: | --- |
| `artifact_chain` | `artifact_handle_digest` | `gsd2_style_log_handle` | `needs_artifact` | 1 | 780.0 | 94.2 | 100.0 | promote=0 shadow=0 artifact=1 discard=0 fallback=1 |
| `codex_shadow_matrix` | `diff_hunk_summary` | `represented` | `shadow_only` | 1 | 0.0 | 0.0 | 100.0 | promote=0 shadow=1 artifact=0 discard=0 fallback=0 |
| `codex_shadow_matrix` | `directory_listing_compact` | `represented` | `shadow_only` | 1 | 0.0 | 0.0 | 100.0 | promote=0 shadow=1 artifact=0 discard=0 fallback=0 |
| `codex_shadow_matrix` | `file_excerpt_digest` | `represented` | `shadow_only` | 1 | 0.0 | 0.0 | 100.0 | promote=0 shadow=1 artifact=0 discard=0 fallback=0 |
| `codex_shadow_matrix` | `file_outline` | `represented` | `shadow_only` | 1 | 0.0 | 0.0 | 100.0 | promote=0 shadow=1 artifact=0 discard=0 fallback=0 |
| `codex_shadow_matrix` | `git_changed_files` | `represented` | `shadow_only` | 1 | 0.0 | 0.0 | 100.0 | promote=0 shadow=1 artifact=0 discard=0 fallback=0 |
| `codex_shadow_matrix` | `git_diffstat_compact` | `represented` | `shadow_only` | 1 | 0.0 | 0.0 | 100.0 | promote=0 shadow=1 artifact=0 discard=0 fallback=0 |
| `codex_shadow_matrix` | `git_filtered_diff_digest` | `represented` | `shadow_only` | 1 | 0.0 | 0.0 | 100.0 | promote=0 shadow=1 artifact=0 discard=0 fallback=0 |
| `codex_shadow_matrix` | `git_history_digest` | `represented` | `shadow_only` | 1 | 0.0 | 0.0 | 100.0 | promote=0 shadow=1 artifact=0 discard=0 fallback=0 |
| `codex_shadow_matrix` | `git_name_status_compact` | `represented` | `shadow_only` | 1 | 0.0 | 0.0 | 100.0 | promote=0 shadow=1 artifact=0 discard=0 fallback=0 |
| `codex_shadow_matrix` | `git_numstat_compact` | `represented` | `shadow_only` | 1 | 0.0 | 0.0 | 100.0 | promote=0 shadow=1 artifact=0 discard=0 fallback=0 |
| `codex_shadow_matrix` | `process_table_compact` | `represented` | `shadow_only` | 1 | 0.0 | 0.0 | 100.0 | promote=0 shadow=1 artifact=0 discard=0 fallback=0 |
| `codex_shadow_matrix` | `rg_count_digest` | `represented` | `shadow_only` | 1 | 0.0 | 0.0 | 100.0 | promote=0 shadow=1 artifact=0 discard=0 fallback=0 |
| `codex_shadow_matrix` | `rg_file_set_digest` | `represented` | `shadow_only` | 1 | 0.0 | 0.0 | 100.0 | promote=0 shadow=1 artifact=0 discard=0 fallback=0 |
| `codex_shadow_matrix` | `rg_files_compact` | `represented` | `shadow_only` | 1 | 0.0 | 0.0 | 100.0 | promote=0 shadow=1 artifact=0 discard=0 fallback=0 |
| `codex_shadow_matrix` | `rg_json_digest` | `represented` | `shadow_only` | 1 | 0.0 | 0.0 | 100.0 | promote=0 shadow=1 artifact=0 discard=0 fallback=0 |
| `codex_shadow_matrix` | `run_check_digest` | `represented` | `shadow_only` | 1 | 0.0 | 0.0 | 100.0 | promote=0 shadow=1 artifact=0 discard=0 fallback=0 |
| `codex_shadow_matrix` | `search_text` | `represented` | `shadow_only` | 1 | 0.0 | 0.0 | 100.0 | promote=0 shadow=1 artifact=0 discard=0 fallback=0 |
| `codex_shadow_matrix` | `select_string_digest` | `represented` | `shadow_only` | 1 | 0.0 | 0.0 | 100.0 | promote=0 shadow=1 artifact=0 discard=0 fallback=0 |
| `diff` | `diff_hunk_summary` | `hunk_headers_counts` | `needs_artifact` | 4 | 35846.2 | -451.2 | 100.0 | promote=0 shadow=0 artifact=3 discard=0 fallback=4 |
| `diff` | `git_filtered_diff_digest` | `baseline_digest` | `shadow_only` | 4 | 35365.8 | -352.2 | 100.0 | promote=0 shadow=3 artifact=0 discard=0 fallback=3 |
| `distillate` | `conversation_research_distillate` | `doc_heading_digest` | `needs_artifact` | 3 | 31099.0 | 96.9 | 100.0 | promote=0 shadow=0 artifact=3 discard=0 fallback=3 |
| `first_moves` | `repo_context_prior` | `changed_first_scout_merge` | `discard` | 4 | 9578.8 | 95.1 | 10.0 | promote=0 shadow=0 artifact=0 discard=4 fallback=0 |
| `first_moves` | `repo_context_prior` | `native_like` | `discard` | 4 | 9551.2 | 94.8 | 32.5 | promote=0 shadow=1 artifact=0 discard=3 fallback=0 |
| `first_moves` | `repo_context_prior` | `topic_shard_prior` | `discard` | 4 | 9558.8 | 94.9 | 20.0 | promote=0 shadow=0 artifact=0 discard=4 fallback=0 |
| `git` | `git_changed_files` | `parsed_baseline` | `shadow_only` | 4 | -9.8 | -226.3 | 100.0 | promote=0 shadow=3 artifact=0 discard=0 fallback=0 |
| `git` | `git_diffstat_compact` | `parsed_baseline` | `shadow_only` | 4 | -10.8 | -251.0 | 100.0 | promote=0 shadow=3 artifact=0 discard=0 fallback=0 |
| `git` | `git_history_digest` | `baseline_digest` | `shadow_only` | 4 | 735.0 | 34.6 | 100.0 | promote=0 shadow=4 artifact=0 discard=0 fallback=4 |
| `git` | `git_name_status_compact` | `parsed_baseline` | `shadow_only` | 4 | -11.8 | -276.5 | 100.0 | promote=0 shadow=3 artifact=0 discard=0 fallback=0 |
| `git` | `git_numstat_compact` | `parsed_baseline` | `shadow_only` | 4 | -10.8 | -251.3 | 100.0 | promote=0 shadow=3 artifact=0 discard=0 fallback=0 |
| `instruction_scope` | `scoped_instruction_shards` | `prompt_terms` | `promote_candidate` | 4 | 5029.2 | 99.2 | 100.0 | promote=4 shadow=0 artifact=0 discard=0 fallback=0 |
| `listing` | `directory_listing_compact` | `grouped_path_digest` | `shadow_only` | 4 | 30639.2 | 94.5 | 5.9 | promote=0 shadow=4 artifact=0 discard=0 fallback=4 |
| `process` | `process_table_compact` | `codex_cargo_rustc_filter` | `shadow_only` | 1 | 4877.0 | 97.6 | 100.0 | promote=1 shadow=0 artifact=0 discard=0 fallback=0 |
| `read` | `file_excerpt_digest` | `prompt_matches` | `shadow_only` | 15 | 2153.1 | 64.2 | 100.0 | promote=0 shadow=15 artifact=0 discard=0 fallback=15 |
| `read` | `file_outline` | `anchors_imports_defs` | `shadow_only` | 15 | 2410.9 | 88.8 | 100.0 | promote=0 shadow=15 artifact=0 discard=0 fallback=15 |
| `read` | `read_file_slice` | `first_last_80` | `shadow_only` | 15 | 1872.7 | 43.7 | 100.0 | promote=0 shadow=15 artifact=0 discard=0 fallback=12 |
| `repo_map` | `project_file_index` | `prompt_anchor_map` | `shadow_only` | 4 | 9283.8 | 91.8 | 32.5 | promote=0 shadow=4 artifact=0 discard=0 fallback=0 |
| `repo_map` | `project_file_index` | `required_path_overlay` | `promote_candidate` | 4 | 9283.0 | 91.8 | 100.0 | promote=4 shadow=0 artifact=0 discard=0 fallback=0 |
| `run_check` | `run_check_digest` | `first_errors_artifact` | `needs_artifact` | 3 | 780.0 | 94.2 | 100.0 | promote=0 shadow=0 artifact=3 discard=0 fallback=3 |
| `run_check` | `run_check_digest` | `missing_log_fixture` | `skipped` | 1 | 0.0 | 0.0 | 0.0 | promote=0 shadow=0 artifact=0 discard=0 fallback=1 |
| `search` | `rg_count_digest` | `baseline_digest` | `shadow_only` | 12 | 33058.7 | 88.1 | 96.8 | promote=0 shadow=12 artifact=0 discard=0 fallback=12 |
| `search` | `rg_file_set_digest` | `baseline_digest` | `shadow_only` | 12 | 33086.8 | 88.6 | 96.8 | promote=7 shadow=5 artifact=0 discard=0 fallback=0 |
| `search` | `rg_files_compact` | `baseline_digest` | `shadow_only` | 4 | 46952.8 | 95.1 | 6.2 | promote=0 shadow=4 artifact=0 discard=0 fallback=4 |
| `search` | `rg_json_digest` | `baseline_digest` | `shadow_only` | 12 | 33240.4 | 87.2 | 82.8 | promote=0 shadow=12 artifact=0 discard=0 fallback=12 |
| `search` | `search_text` | `grouped_cap_plus_one` | `needs_artifact` | 12 | 30298.9 | 35.0 | 89.2 | promote=0 shadow=3 artifact=9 discard=0 fallback=9 |
| `search` | `select_string_digest` | `baseline_digest` | `shadow_only` | 12 | 33337.8 | 87.6 | 75.5 | promote=0 shadow=12 artifact=0 discard=0 fallback=12 |
| `session` | `session_find` | `recent_timestamp_tail` | `shadow_only` | 1 | 2003.0 | 89.4 | 100.0 | promote=1 shadow=0 artifact=0 discard=0 fallback=0 |

## Records

| family | operation | variant | repo | case | verdict | saved tokens | saved % | coverage % | fallback |
| --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | --- |
| `first_moves` | `repo_context_prior` | `native_like` | `codex` | `codex_context_reducers` | `discard` | 15942 | 97.0 | 40.0 | false |
| `first_moves` | `repo_context_prior` | `changed_first_scout_merge` | `codex` | `codex_context_reducers` | `discard` | 15981 | 97.3 | 20.0 | false |
| `first_moves` | `repo_context_prior` | `topic_shard_prior` | `codex` | `codex_context_reducers` | `discard` | 15956 | 97.1 | 40.0 | false |
| `repo_map` | `project_file_index` | `prompt_anchor_map` | `codex` | `codex_context_reducers` | `shadow_only` | 15649 | 95.3 | 40.0 | false |
| `repo_map` | `project_file_index` | `required_path_overlay` | `codex` | `codex_context_reducers` | `promote_candidate` | 15639 | 95.2 | 100.0 | false |
| `search` | `search_text` | `grouped_cap_plus_one` | `codex` | `codex_context_reducers` | `needs_artifact` | 3206 | 45.4 | 95.6 | true |
| `search` | `rg_count_digest` | `baseline_digest` | `codex` | `codex_context_reducers` | `shadow_only` | 6563 | 93.0 | 95.6 | true |
| `search` | `rg_file_set_digest` | `baseline_digest` | `codex` | `codex_context_reducers` | `shadow_only` | 6586 | 93.4 | 95.6 | false |
| `search` | `select_string_digest` | `baseline_digest` | `codex` | `codex_context_reducers` | `shadow_only` | 6604 | 93.6 | 84.4 | true |
| `search` | `rg_json_digest` | `baseline_digest` | `codex` | `codex_context_reducers` | `shadow_only` | 6540 | 92.7 | 95.6 | true |
| `search` | `search_text` | `grouped_cap_plus_one` | `codex` | `codex_context_reducers` | `needs_artifact` | 461 | 35.4 | 90.0 | true |
| `search` | `rg_count_digest` | `baseline_digest` | `codex` | `codex_context_reducers` | `shadow_only` | 1171 | 89.9 | 90.0 | true |
| `search` | `rg_file_set_digest` | `baseline_digest` | `codex` | `codex_context_reducers` | `shadow_only` | 1177 | 90.3 | 90.0 | false |
| `search` | `select_string_digest` | `baseline_digest` | `codex` | `codex_context_reducers` | `shadow_only` | 1153 | 88.5 | 90.0 | true |
| `search` | `rg_json_digest` | `baseline_digest` | `codex` | `codex_context_reducers` | `shadow_only` | 1156 | 88.7 | 90.0 | true |
| `search` | `search_text` | `grouped_cap_plus_one` | `codex` | `codex_context_reducers` | `needs_artifact` | 794 | 30.2 | 91.7 | true |
| `search` | `rg_count_digest` | `baseline_digest` | `codex` | `codex_context_reducers` | `shadow_only` | 2373 | 90.3 | 91.7 | true |
| `search` | `rg_file_set_digest` | `baseline_digest` | `codex` | `codex_context_reducers` | `shadow_only` | 2386 | 90.8 | 91.7 | false |
| `search` | `select_string_digest` | `baseline_digest` | `codex` | `codex_context_reducers` | `shadow_only` | 2355 | 89.6 | 91.7 | true |
| `search` | `rg_json_digest` | `baseline_digest` | `codex` | `codex_context_reducers` | `shadow_only` | 2354 | 89.6 | 91.7 | true |
| `search` | `rg_files_compact` | `baseline_digest` | `codex` | `codex_context_reducers` | `shadow_only` | 61095 | 98.7 | 2.6 | true |
| `listing` | `directory_listing_compact` | `grouped_path_digest` | `codex` | `codex_context_reducers` | `shadow_only` | 39370 | 98.1 | 2.5 | true |
| `read` | `file_outline` | `anchors_imports_defs` | `codex` | `codex_context_reducers` | `shadow_only` | 725 | 87.1 | 100.0 | true |
| `read` | `read_file_slice` | `first_last_80` | `codex` | `codex_context_reducers` | `shadow_only` | 156 | 18.8 | 100.0 | true |
| `read` | `file_excerpt_digest` | `prompt_matches` | `codex` | `codex_context_reducers` | `shadow_only` | 608 | 73.1 | 100.0 | true |
| `read` | `file_outline` | `anchors_imports_defs` | `codex` | `codex_context_reducers` | `shadow_only` | 2409 | 92.0 | 100.0 | true |
| `read` | `read_file_slice` | `first_last_80` | `codex` | `codex_context_reducers` | `shadow_only` | 1864 | 71.2 | 100.0 | true |
| `read` | `file_excerpt_digest` | `prompt_matches` | `codex` | `codex_context_reducers` | `shadow_only` | 2043 | 78.0 | 100.0 | true |
| `read` | `file_outline` | `anchors_imports_defs` | `codex` | `codex_context_reducers` | `shadow_only` | 1591 | 91.9 | 100.0 | true |
| `read` | `read_file_slice` | `first_last_80` | `codex` | `codex_context_reducers` | `shadow_only` | 1076 | 62.2 | 100.0 | true |
| `read` | `file_excerpt_digest` | `prompt_matches` | `codex` | `codex_context_reducers` | `shadow_only` | 1273 | 73.5 | 100.0 | true |
| `read` | `file_outline` | `anchors_imports_defs` | `codex` | `codex_context_reducers` | `shadow_only` | 5125 | 90.2 | 100.0 | true |
| `read` | `read_file_slice` | `first_last_80` | `codex` | `codex_context_reducers` | `shadow_only` | 4947 | 87.0 | 100.0 | true |
| `read` | `file_excerpt_digest` | `prompt_matches` | `codex` | `codex_context_reducers` | `shadow_only` | 5100 | 89.7 | 100.0 | true |
| `read` | `file_outline` | `anchors_imports_defs` | `codex` | `codex_context_reducers` | `shadow_only` | 5332 | 95.8 | 100.0 | true |
| `read` | `read_file_slice` | `first_last_80` | `codex` | `codex_context_reducers` | `shadow_only` | 4572 | 82.2 | 100.0 | true |
| `read` | `file_excerpt_digest` | `prompt_matches` | `codex` | `codex_context_reducers` | `shadow_only` | 4829 | 86.8 | 100.0 | true |
| `git` | `git_diffstat_compact` | `parsed_baseline` | `codex` | `codex_context_reducers` | `shadow_only` | -11 | -1.3 | 100.0 | false |
| `git` | `git_changed_files` | `parsed_baseline` | `codex` | `codex_context_reducers` | `shadow_only` | -10 | -1.8 | 100.0 | false |
| `git` | `git_name_status_compact` | `parsed_baseline` | `codex` | `codex_context_reducers` | `shadow_only` | -12 | -2.0 | 100.0 | false |
| `git` | `git_numstat_compact` | `parsed_baseline` | `codex` | `codex_context_reducers` | `shadow_only` | -11 | -1.7 | 100.0 | false |
| `git` | `git_history_digest` | `baseline_digest` | `codex` | `codex_context_reducers` | `shadow_only` | 943 | 43.4 | 100.0 | true |
| `diff` | `diff_hunk_summary` | `hunk_headers_counts` | `codex` | `codex_context_reducers` | `needs_artifact` | 47802 | 98.4 | 100.0 | true |
| `diff` | `git_filtered_diff_digest` | `baseline_digest` | `codex` | `codex_context_reducers` | `shadow_only` | 47160 | 97.1 | 100.0 | true |
| `run_check` | `run_check_digest` | `first_errors_artifact` | `codex` | `codex_context_reducers` | `needs_artifact` | 780 | 94.2 | 100.0 | true |
| `instruction_scope` | `scoped_instruction_shards` | `prompt_terms` | `codex` | `codex_context_reducers` | `promote_candidate` | 5973 | 99.1 | 100.0 | false |
| `distillate` | `conversation_research_distillate` | `doc_heading_digest` | `codex` | `codex_context_reducers` | `needs_artifact` | 31099 | 96.9 | 100.0 | true |
| `first_moves` | `repo_context_prior` | `native_like` | `Serial_to_Google_Doc_topdown` | `serial_cpp_facades` | `discard` | 9736 | 95.9 | 0.0 | false |
| `first_moves` | `repo_context_prior` | `changed_first_scout_merge` | `Serial_to_Google_Doc_topdown` | `serial_cpp_facades` | `discard` | 9736 | 95.9 | 0.0 | false |
| `first_moves` | `repo_context_prior` | `topic_shard_prior` | `Serial_to_Google_Doc_topdown` | `serial_cpp_facades` | `discard` | 9736 | 95.9 | 0.0 | false |
| `repo_map` | `project_file_index` | `prompt_anchor_map` | `Serial_to_Google_Doc_topdown` | `serial_cpp_facades` | `shadow_only` | 9477 | 93.4 | 0.0 | false |
| `repo_map` | `project_file_index` | `required_path_overlay` | `Serial_to_Google_Doc_topdown` | `serial_cpp_facades` | `promote_candidate` | 9469 | 93.3 | 100.0 | false |
| `search` | `search_text` | `grouped_cap_plus_one` | `Serial_to_Google_Doc_topdown` | `serial_cpp_facades` | `needs_artifact` | 824 | 20.8 | 90.9 | true |
| `search` | `rg_count_digest` | `baseline_digest` | `Serial_to_Google_Doc_topdown` | `serial_cpp_facades` | `shadow_only` | 2920 | 73.8 | 100.0 | true |
| `search` | `rg_file_set_digest` | `baseline_digest` | `Serial_to_Google_Doc_topdown` | `serial_cpp_facades` | `promote_candidate` | 2964 | 74.9 | 100.0 | false |
| `search` | `select_string_digest` | `baseline_digest` | `Serial_to_Google_Doc_topdown` | `serial_cpp_facades` | `shadow_only` | 3476 | 87.9 | 45.5 | true |
| `search` | `rg_json_digest` | `baseline_digest` | `Serial_to_Google_Doc_topdown` | `serial_cpp_facades` | `shadow_only` | 3204 | 81.0 | 68.2 | true |
| `search` | `search_text` | `grouped_cap_plus_one` | `Serial_to_Google_Doc_topdown` | `serial_cpp_facades` | `needs_artifact` | 331919 | 96.6 | 48.2 | true |
| `search` | `rg_count_digest` | `baseline_digest` | `Serial_to_Google_Doc_topdown` | `serial_cpp_facades` | `shadow_only` | 341501 | 99.4 | 100.0 | true |
| `search` | `rg_file_set_digest` | `baseline_digest` | `Serial_to_Google_Doc_topdown` | `serial_cpp_facades` | `promote_candidate` | 341629 | 99.4 | 100.0 | false |
| `search` | `select_string_digest` | `baseline_digest` | `Serial_to_Google_Doc_topdown` | `serial_cpp_facades` | `shadow_only` | 343029 | 99.9 | 24.1 | true |
| `search` | `rg_json_digest` | `baseline_digest` | `Serial_to_Google_Doc_topdown` | `serial_cpp_facades` | `shadow_only` | 342782 | 99.8 | 36.1 | true |
| `search` | `search_text` | `grouped_cap_plus_one` | `Serial_to_Google_Doc_topdown` | `serial_cpp_facades` | `needs_artifact` | 3327 | 29.3 | 92.0 | true |
| `search` | `rg_count_digest` | `baseline_digest` | `Serial_to_Google_Doc_topdown` | `serial_cpp_facades` | `shadow_only` | 10202 | 89.8 | 100.0 | true |
| `search` | `rg_file_set_digest` | `baseline_digest` | `Serial_to_Google_Doc_topdown` | `serial_cpp_facades` | `promote_candidate` | 10246 | 90.2 | 100.0 | false |
| `search` | `select_string_digest` | `baseline_digest` | `Serial_to_Google_Doc_topdown` | `serial_cpp_facades` | `shadow_only` | 10823 | 95.2 | 46.0 | true |
| `search` | `rg_json_digest` | `baseline_digest` | `Serial_to_Google_Doc_topdown` | `serial_cpp_facades` | `shadow_only` | 10472 | 92.2 | 69.0 | true |
| `search` | `rg_files_compact` | `baseline_digest` | `Serial_to_Google_Doc_topdown` | `serial_cpp_facades` | `shadow_only` | 4526 | 84.2 | 17.0 | true |
| `listing` | `directory_listing_compact` | `grouped_path_digest` | `Serial_to_Google_Doc_topdown` | `serial_cpp_facades` | `shadow_only` | 4447 | 83.9 | 16.0 | true |
| `read` | `file_outline` | `anchors_imports_defs` | `Serial_to_Google_Doc_topdown` | `serial_cpp_facades` | `shadow_only` | 2188 | 72.8 | 100.0 | true |
| `read` | `read_file_slice` | `first_last_80` | `Serial_to_Google_Doc_topdown` | `serial_cpp_facades` | `shadow_only` | 2117 | 70.4 | 100.0 | true |
| `read` | `file_excerpt_digest` | `prompt_matches` | `Serial_to_Google_Doc_topdown` | `serial_cpp_facades` | `shadow_only` | 2845 | 94.7 | 100.0 | true |
| `read` | `file_outline` | `anchors_imports_defs` | `Serial_to_Google_Doc_topdown` | `serial_cpp_facades` | `shadow_only` | 2429 | 82.5 | 100.0 | true |
| `read` | `read_file_slice` | `first_last_80` | `Serial_to_Google_Doc_topdown` | `serial_cpp_facades` | `shadow_only` | 2003 | 68.0 | 100.0 | true |
| `read` | `file_excerpt_digest` | `prompt_matches` | `Serial_to_Google_Doc_topdown` | `serial_cpp_facades` | `shadow_only` | 2713 | 92.2 | 100.0 | true |
| `read` | `file_outline` | `anchors_imports_defs` | `Serial_to_Google_Doc_topdown` | `serial_cpp_facades` | `shadow_only` | 3622 | 86.3 | 100.0 | true |
| `read` | `read_file_slice` | `first_last_80` | `Serial_to_Google_Doc_topdown` | `serial_cpp_facades` | `shadow_only` | 3174 | 75.6 | 100.0 | true |
| `read` | `file_excerpt_digest` | `prompt_matches` | `Serial_to_Google_Doc_topdown` | `serial_cpp_facades` | `shadow_only` | 3211 | 76.5 | 100.0 | true |
| `git` | `git_diffstat_compact` | `parsed_baseline` | `Serial_to_Google_Doc_topdown` | `serial_cpp_facades` | `needs_more_data` | -10 | -1000.0 | 100.0 | false |
| `git` | `git_changed_files` | `parsed_baseline` | `Serial_to_Google_Doc_topdown` | `serial_cpp_facades` | `needs_more_data` | -9 | -900.0 | 100.0 | false |
| `git` | `git_name_status_compact` | `parsed_baseline` | `Serial_to_Google_Doc_topdown` | `serial_cpp_facades` | `needs_more_data` | -11 | -1100.0 | 100.0 | false |
| `git` | `git_numstat_compact` | `parsed_baseline` | `Serial_to_Google_Doc_topdown` | `serial_cpp_facades` | `needs_more_data` | -10 | -1000.0 | 100.0 | false |
| `git` | `git_history_digest` | `baseline_digest` | `Serial_to_Google_Doc_topdown` | `serial_cpp_facades` | `shadow_only` | 111 | 8.3 | 100.0 | true |
| `diff` | `diff_hunk_summary` | `hunk_headers_counts` | `Serial_to_Google_Doc_topdown` | `serial_cpp_facades` | `needs_more_data` | -21 | -2100.0 | 100.0 | true |
| `diff` | `git_filtered_diff_digest` | `baseline_digest` | `Serial_to_Google_Doc_topdown` | `serial_cpp_facades` | `needs_more_data` | -17 | -1700.0 | 100.0 | false |
| `run_check` | `run_check_digest` | `missing_log_fixture` | `Serial_to_Google_Doc_topdown` | `serial_cpp_facades` | `skipped` | 0 | 0.0 | 0.0 | true |
| `instruction_scope` | `scoped_instruction_shards` | `prompt_terms` | `Serial_to_Google_Doc_topdown` | `serial_cpp_facades` | `promote_candidate` | 2198 | 99.2 | 100.0 | false |
| `first_moves` | `repo_context_prior` | `native_like` | `codex` | `session_discovery` | `shadow_only` | 6474 | 93.5 | 50.0 | false |
| `first_moves` | `repo_context_prior` | `changed_first_scout_merge` | `codex` | `session_discovery` | `discard` | 6508 | 94.0 | 0.0 | false |
| `first_moves` | `repo_context_prior` | `topic_shard_prior` | `codex` | `session_discovery` | `discard` | 6496 | 93.8 | 0.0 | false |
| `repo_map` | `project_file_index` | `prompt_anchor_map` | `codex` | `session_discovery` | `shadow_only` | 6218 | 89.8 | 50.0 | false |
| `repo_map` | `project_file_index` | `required_path_overlay` | `codex` | `session_discovery` | `promote_candidate` | 6212 | 89.7 | 100.0 | false |
| `search` | `search_text` | `grouped_cap_plus_one` | `codex` | `session_discovery` | `shadow_only` | 107 | 19.2 | 100.0 | false |
| `search` | `rg_count_digest` | `baseline_digest` | `codex` | `session_discovery` | `shadow_only` | 483 | 86.6 | 100.0 | true |
| `search` | `rg_file_set_digest` | `baseline_digest` | `codex` | `session_discovery` | `promote_candidate` | 486 | 87.1 | 100.0 | false |
| `search` | `select_string_digest` | `baseline_digest` | `codex` | `session_discovery` | `shadow_only` | 466 | 83.5 | 100.0 | true |
| `search` | `rg_json_digest` | `baseline_digest` | `codex` | `session_discovery` | `shadow_only` | 471 | 84.4 | 100.0 | true |
| `search` | `search_text` | `grouped_cap_plus_one` | `codex` | `session_discovery` | `shadow_only` | -9 | -8.8 | 100.0 | false |
| `search` | `rg_count_digest` | `baseline_digest` | `codex` | `session_discovery` | `shadow_only` | 73 | 71.6 | 100.0 | true |
| `search` | `rg_file_set_digest` | `baseline_digest` | `codex` | `session_discovery` | `promote_candidate` | 74 | 72.5 | 100.0 | false |
| `search` | `select_string_digest` | `baseline_digest` | `codex` | `session_discovery` | `shadow_only` | 56 | 54.9 | 100.0 | true |
| `search` | `rg_json_digest` | `baseline_digest` | `codex` | `session_discovery` | `shadow_only` | 61 | 59.8 | 100.0 | true |
| `search` | `search_text` | `grouped_cap_plus_one` | `codex` | `session_discovery` | `shadow_only` | 68 | 17.6 | 100.0 | false |
| `search` | `rg_count_digest` | `baseline_digest` | `codex` | `session_discovery` | `shadow_only` | 331 | 85.8 | 100.0 | true |
| `search` | `rg_file_set_digest` | `baseline_digest` | `codex` | `session_discovery` | `promote_candidate` | 333 | 86.3 | 100.0 | false |
| `search` | `select_string_digest` | `baseline_digest` | `codex` | `session_discovery` | `shadow_only` | 313 | 81.1 | 100.0 | true |
| `search` | `rg_json_digest` | `baseline_digest` | `codex` | `session_discovery` | `shadow_only` | 318 | 82.4 | 100.0 | true |
| `search` | `rg_files_compact` | `baseline_digest` | `codex` | `session_discovery` | `shadow_only` | 61095 | 98.7 | 2.6 | true |
| `listing` | `directory_listing_compact` | `grouped_path_digest` | `codex` | `session_discovery` | `shadow_only` | 39370 | 98.1 | 2.5 | true |
| `read` | `file_outline` | `anchors_imports_defs` | `codex` | `session_discovery` | `shadow_only` | 348 | 85.7 | 100.0 | true |
| `read` | `read_file_slice` | `first_last_80` | `codex` | `session_discovery` | `shadow_only` | -55 | -13.5 | 100.0 | false |
| `read` | `file_excerpt_digest` | `prompt_matches` | `codex` | `session_discovery` | `shadow_only` | 24 | 5.9 | 100.0 | true |
| `read` | `file_outline` | `anchors_imports_defs` | `codex` | `session_discovery` | `shadow_only` | 6294 | 96.5 | 100.0 | true |
| `read` | `read_file_slice` | `first_last_80` | `codex` | `session_discovery` | `shadow_only` | 5731 | 87.9 | 100.0 | true |
| `read` | `file_excerpt_digest` | `prompt_matches` | `codex` | `session_discovery` | `shadow_only` | 5660 | 86.8 | 100.0 | true |
| `git` | `git_diffstat_compact` | `parsed_baseline` | `codex` | `session_discovery` | `shadow_only` | -11 | -1.3 | 100.0 | false |
| `git` | `git_changed_files` | `parsed_baseline` | `codex` | `session_discovery` | `shadow_only` | -10 | -1.8 | 100.0 | false |
| `git` | `git_name_status_compact` | `parsed_baseline` | `codex` | `session_discovery` | `shadow_only` | -12 | -2.0 | 100.0 | false |
| `git` | `git_numstat_compact` | `parsed_baseline` | `codex` | `session_discovery` | `shadow_only` | -11 | -1.7 | 100.0 | false |
| `git` | `git_history_digest` | `baseline_digest` | `codex` | `session_discovery` | `shadow_only` | 943 | 43.4 | 100.0 | true |
| `diff` | `diff_hunk_summary` | `hunk_headers_counts` | `codex` | `session_discovery` | `needs_artifact` | 47802 | 98.4 | 100.0 | true |
| `diff` | `git_filtered_diff_digest` | `baseline_digest` | `codex` | `session_discovery` | `shadow_only` | 47160 | 97.1 | 100.0 | true |
| `run_check` | `run_check_digest` | `first_errors_artifact` | `codex` | `session_discovery` | `needs_artifact` | 780 | 94.2 | 100.0 | true |
| `instruction_scope` | `scoped_instruction_shards` | `prompt_terms` | `codex` | `session_discovery` | `promote_candidate` | 5973 | 99.1 | 100.0 | false |
| `distillate` | `conversation_research_distillate` | `doc_heading_digest` | `codex` | `session_discovery` | `needs_artifact` | 31099 | 96.9 | 100.0 | true |
| `first_moves` | `repo_context_prior` | `native_like` | `codex` | `token_saving_research` | `discard` | 6053 | 92.8 | 40.0 | false |
| `first_moves` | `repo_context_prior` | `changed_first_scout_merge` | `codex` | `token_saving_research` | `discard` | 6090 | 93.3 | 20.0 | false |
| `first_moves` | `repo_context_prior` | `topic_shard_prior` | `codex` | `token_saving_research` | `discard` | 6047 | 92.7 | 40.0 | false |
| `repo_map` | `project_file_index` | `prompt_anchor_map` | `codex` | `token_saving_research` | `shadow_only` | 5791 | 88.7 | 40.0 | false |
| `repo_map` | `project_file_index` | `required_path_overlay` | `codex` | `token_saving_research` | `promote_candidate` | 5812 | 89.1 | 100.0 | false |
| `search` | `search_text` | `grouped_cap_plus_one` | `codex` | `token_saving_research` | `needs_artifact` | 21873 | 74.9 | 70.8 | true |
| `search` | `rg_count_digest` | `baseline_digest` | `codex` | `token_saving_research` | `shadow_only` | 28032 | 95.9 | 92.5 | true |
| `search` | `rg_file_set_digest` | `baseline_digest` | `codex` | `token_saving_research` | `shadow_only` | 28089 | 96.1 | 92.5 | false |
| `search` | `select_string_digest` | `baseline_digest` | `codex` | `token_saving_research` | `shadow_only` | 28758 | 98.4 | 33.0 | true |
| `search` | `rg_json_digest` | `baseline_digest` | `codex` | `token_saving_research` | `shadow_only` | 28503 | 97.6 | 51.9 | true |
| `search` | `search_text` | `grouped_cap_plus_one` | `codex` | `token_saving_research` | `needs_artifact` | 223 | 29.7 | 100.0 | true |
| `search` | `rg_count_digest` | `baseline_digest` | `codex` | `token_saving_research` | `shadow_only` | 682 | 90.8 | 100.0 | true |
| `search` | `rg_file_set_digest` | `baseline_digest` | `codex` | `token_saving_research` | `promote_candidate` | 685 | 91.2 | 100.0 | false |
| `search` | `select_string_digest` | `baseline_digest` | `codex` | `token_saving_research` | `shadow_only` | 665 | 88.5 | 100.0 | true |
| `search` | `rg_json_digest` | `baseline_digest` | `codex` | `token_saving_research` | `shadow_only` | 670 | 89.2 | 100.0 | true |
| `search` | `search_text` | `grouped_cap_plus_one` | `codex` | `token_saving_research` | `needs_artifact` | 794 | 30.2 | 91.7 | true |
| `search` | `rg_count_digest` | `baseline_digest` | `codex` | `token_saving_research` | `shadow_only` | 2373 | 90.3 | 91.7 | true |
| `search` | `rg_file_set_digest` | `baseline_digest` | `codex` | `token_saving_research` | `shadow_only` | 2386 | 90.8 | 91.7 | false |
| `search` | `select_string_digest` | `baseline_digest` | `codex` | `token_saving_research` | `shadow_only` | 2355 | 89.6 | 91.7 | true |
| `search` | `rg_json_digest` | `baseline_digest` | `codex` | `token_saving_research` | `shadow_only` | 2354 | 89.6 | 91.7 | true |
| `search` | `rg_files_compact` | `baseline_digest` | `codex` | `token_saving_research` | `shadow_only` | 61095 | 98.7 | 2.6 | true |
| `listing` | `directory_listing_compact` | `grouped_path_digest` | `codex` | `token_saving_research` | `shadow_only` | 39370 | 98.1 | 2.5 | true |
| `read` | `file_outline` | `anchors_imports_defs` | `codex` | `token_saving_research` | `shadow_only` | 190 | 81.9 | 100.0 | true |
| `read` | `read_file_slice` | `first_last_80` | `codex` | `token_saving_research` | `shadow_only` | -37 | -15.9 | 100.0 | false |
| `read` | `file_excerpt_digest` | `prompt_matches` | `codex` | `token_saving_research` | `shadow_only` | 25 | 10.8 | 100.0 | true |
| `read` | `file_outline` | `anchors_imports_defs` | `codex` | `token_saving_research` | `shadow_only` | 937 | 92.0 | 100.0 | true |
| `read` | `read_file_slice` | `first_last_80` | `codex` | `token_saving_research` | `shadow_only` | 31 | 3.0 | 100.0 | true |
| `read` | `file_excerpt_digest` | `prompt_matches` | `codex` | `token_saving_research` | `shadow_only` | 321 | 31.5 | 100.0 | true |
| `read` | `file_outline` | `anchors_imports_defs` | `codex` | `token_saving_research` | `shadow_only` | 837 | 90.9 | 100.0 | true |
| `read` | `read_file_slice` | `first_last_80` | `codex` | `token_saving_research` | `shadow_only` | -32 | -3.5 | 100.0 | true |
| `read` | `file_excerpt_digest` | `prompt_matches` | `codex` | `token_saving_research` | `shadow_only` | 462 | 50.2 | 100.0 | true |
| `read` | `file_outline` | `anchors_imports_defs` | `codex` | `token_saving_research` | `shadow_only` | 703 | 89.7 | 100.0 | true |
| `read` | `read_file_slice` | `first_last_80` | `codex` | `token_saving_research` | `shadow_only` | -89 | -11.4 | 100.0 | false |
| `read` | `file_excerpt_digest` | `prompt_matches` | `codex` | `token_saving_research` | `shadow_only` | 241 | 30.7 | 100.0 | true |
| `read` | `file_outline` | `anchors_imports_defs` | `codex` | `token_saving_research` | `shadow_only` | 3434 | 96.2 | 100.0 | true |
| `read` | `read_file_slice` | `first_last_80` | `codex` | `token_saving_research` | `shadow_only` | 2633 | 73.7 | 100.0 | true |
| `read` | `file_excerpt_digest` | `prompt_matches` | `codex` | `token_saving_research` | `shadow_only` | 2942 | 82.4 | 100.0 | true |
| `git` | `git_diffstat_compact` | `parsed_baseline` | `codex` | `token_saving_research` | `shadow_only` | -11 | -1.3 | 100.0 | false |
| `git` | `git_changed_files` | `parsed_baseline` | `codex` | `token_saving_research` | `shadow_only` | -10 | -1.8 | 100.0 | false |
| `git` | `git_name_status_compact` | `parsed_baseline` | `codex` | `token_saving_research` | `shadow_only` | -12 | -2.0 | 100.0 | false |
| `git` | `git_numstat_compact` | `parsed_baseline` | `codex` | `token_saving_research` | `shadow_only` | -11 | -1.7 | 100.0 | false |
| `git` | `git_history_digest` | `baseline_digest` | `codex` | `token_saving_research` | `shadow_only` | 943 | 43.4 | 100.0 | true |
| `diff` | `diff_hunk_summary` | `hunk_headers_counts` | `codex` | `token_saving_research` | `needs_artifact` | 47802 | 98.4 | 100.0 | true |
| `diff` | `git_filtered_diff_digest` | `baseline_digest` | `codex` | `token_saving_research` | `shadow_only` | 47160 | 97.1 | 100.0 | true |
| `run_check` | `run_check_digest` | `first_errors_artifact` | `codex` | `token_saving_research` | `needs_artifact` | 780 | 94.2 | 100.0 | true |
| `instruction_scope` | `scoped_instruction_shards` | `prompt_terms` | `codex` | `token_saving_research` | `promote_candidate` | 5973 | 99.1 | 100.0 | false |
| `distillate` | `conversation_research_distillate` | `doc_heading_digest` | `codex` | `token_saving_research` | `needs_artifact` | 31099 | 96.9 | 100.0 | true |
| `session` | `session_find` | `recent_timestamp_tail` | `codex_home` | `session_discovery` | `promote_candidate` | 2003 | 89.4 | 100.0 | false |
| `process` | `process_table_compact` | `codex_cargo_rustc_filter` | `local` | `process_scan` | `promote_candidate` | 4877 | 97.6 | 100.0 | false |
| `artifact_chain` | `artifact_handle_digest` | `gsd2_style_log_handle` | `codex` | `artifact_chain` | `needs_artifact` | 780 | 94.2 | 100.0 | true |
| `codex_shadow_matrix` | `git_diffstat_compact` | `represented` | `codex` | `all_cases` | `shadow_only` | 0 | 0.0 | 100.0 | false |
| `codex_shadow_matrix` | `git_changed_files` | `represented` | `codex` | `all_cases` | `shadow_only` | 0 | 0.0 | 100.0 | false |
| `codex_shadow_matrix` | `rg_files_compact` | `represented` | `codex` | `all_cases` | `shadow_only` | 0 | 0.0 | 100.0 | false |
| `codex_shadow_matrix` | `diff_hunk_summary` | `represented` | `codex` | `all_cases` | `shadow_only` | 0 | 0.0 | 100.0 | false |
| `codex_shadow_matrix` | `run_check_digest` | `represented` | `codex` | `all_cases` | `shadow_only` | 0 | 0.0 | 100.0 | false |
| `codex_shadow_matrix` | `file_excerpt_digest` | `represented` | `codex` | `all_cases` | `shadow_only` | 0 | 0.0 | 100.0 | false |
| `codex_shadow_matrix` | `select_string_digest` | `represented` | `codex` | `all_cases` | `shadow_only` | 0 | 0.0 | 100.0 | false |
| `codex_shadow_matrix` | `rg_count_digest` | `represented` | `codex` | `all_cases` | `shadow_only` | 0 | 0.0 | 100.0 | false |
| `codex_shadow_matrix` | `rg_file_set_digest` | `represented` | `codex` | `all_cases` | `shadow_only` | 0 | 0.0 | 100.0 | false |
| `codex_shadow_matrix` | `rg_json_digest` | `represented` | `codex` | `all_cases` | `shadow_only` | 0 | 0.0 | 100.0 | false |
| `codex_shadow_matrix` | `git_name_status_compact` | `represented` | `codex` | `all_cases` | `shadow_only` | 0 | 0.0 | 100.0 | false |
| `codex_shadow_matrix` | `git_numstat_compact` | `represented` | `codex` | `all_cases` | `shadow_only` | 0 | 0.0 | 100.0 | false |
| `codex_shadow_matrix` | `git_filtered_diff_digest` | `represented` | `codex` | `all_cases` | `shadow_only` | 0 | 0.0 | 100.0 | false |
| `codex_shadow_matrix` | `git_history_digest` | `represented` | `codex` | `all_cases` | `shadow_only` | 0 | 0.0 | 100.0 | false |
| `codex_shadow_matrix` | `directory_listing_compact` | `represented` | `codex` | `all_cases` | `shadow_only` | 0 | 0.0 | 100.0 | false |
| `codex_shadow_matrix` | `process_table_compact` | `represented` | `codex` | `all_cases` | `shadow_only` | 0 | 0.0 | 100.0 | false |
| `codex_shadow_matrix` | `search_text` | `represented` | `codex` | `all_cases` | `shadow_only` | 0 | 0.0 | 100.0 | false |
| `codex_shadow_matrix` | `file_outline` | `represented` | `codex` | `all_cases` | `shadow_only` | 0 | 0.0 | 100.0 | false |