# Context Reducer Suite

- schema: `context_reducer_lab.suite.v1`
- timestamp: `1778225047`
- cases: `C:\Users\Oleh\Documents\GitHub\context-reducer-lab\cases/default_cases.json`
- max_candidates: 24
- max_packet_tokens: 1200
- records: 240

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
| `artifact_chain` | `artifact_handle_digest` | `gsd2_style_log_handle` | `needs_artifact` | 1 | 780.0 | 94.2 | 100.0 | promote=0 shadow=0 artifact=1 discard=0 oracle=0 fallback=1 |
| `codex_shadow_matrix` | `diff_hunk_summary` | `represented` | `shadow_only` | 1 | 0.0 | 0.0 | 100.0 | promote=0 shadow=1 artifact=0 discard=0 oracle=0 fallback=0 |
| `codex_shadow_matrix` | `directory_listing_compact` | `represented` | `shadow_only` | 1 | 0.0 | 0.0 | 100.0 | promote=0 shadow=1 artifact=0 discard=0 oracle=0 fallback=0 |
| `codex_shadow_matrix` | `file_excerpt_digest` | `represented` | `shadow_only` | 1 | 0.0 | 0.0 | 100.0 | promote=0 shadow=1 artifact=0 discard=0 oracle=0 fallback=0 |
| `codex_shadow_matrix` | `file_outline` | `represented` | `shadow_only` | 1 | 0.0 | 0.0 | 100.0 | promote=0 shadow=1 artifact=0 discard=0 oracle=0 fallback=0 |
| `codex_shadow_matrix` | `git_changed_files` | `represented` | `shadow_only` | 1 | 0.0 | 0.0 | 100.0 | promote=0 shadow=1 artifact=0 discard=0 oracle=0 fallback=0 |
| `codex_shadow_matrix` | `git_diffstat_compact` | `represented` | `shadow_only` | 1 | 0.0 | 0.0 | 100.0 | promote=0 shadow=1 artifact=0 discard=0 oracle=0 fallback=0 |
| `codex_shadow_matrix` | `git_filtered_diff_digest` | `represented` | `shadow_only` | 1 | 0.0 | 0.0 | 100.0 | promote=0 shadow=1 artifact=0 discard=0 oracle=0 fallback=0 |
| `codex_shadow_matrix` | `git_history_digest` | `represented` | `shadow_only` | 1 | 0.0 | 0.0 | 100.0 | promote=0 shadow=1 artifact=0 discard=0 oracle=0 fallback=0 |
| `codex_shadow_matrix` | `git_name_status_compact` | `represented` | `shadow_only` | 1 | 0.0 | 0.0 | 100.0 | promote=0 shadow=1 artifact=0 discard=0 oracle=0 fallback=0 |
| `codex_shadow_matrix` | `git_numstat_compact` | `represented` | `shadow_only` | 1 | 0.0 | 0.0 | 100.0 | promote=0 shadow=1 artifact=0 discard=0 oracle=0 fallback=0 |
| `codex_shadow_matrix` | `process_table_compact` | `represented` | `shadow_only` | 1 | 0.0 | 0.0 | 100.0 | promote=0 shadow=1 artifact=0 discard=0 oracle=0 fallback=0 |
| `codex_shadow_matrix` | `rg_count_digest` | `represented` | `shadow_only` | 1 | 0.0 | 0.0 | 100.0 | promote=0 shadow=1 artifact=0 discard=0 oracle=0 fallback=0 |
| `codex_shadow_matrix` | `rg_file_set_digest` | `represented` | `shadow_only` | 1 | 0.0 | 0.0 | 100.0 | promote=0 shadow=1 artifact=0 discard=0 oracle=0 fallback=0 |
| `codex_shadow_matrix` | `rg_files_compact` | `represented` | `shadow_only` | 1 | 0.0 | 0.0 | 100.0 | promote=0 shadow=1 artifact=0 discard=0 oracle=0 fallback=0 |
| `codex_shadow_matrix` | `rg_json_digest` | `represented` | `shadow_only` | 1 | 0.0 | 0.0 | 100.0 | promote=0 shadow=1 artifact=0 discard=0 oracle=0 fallback=0 |
| `codex_shadow_matrix` | `run_check_digest` | `represented` | `shadow_only` | 1 | 0.0 | 0.0 | 100.0 | promote=0 shadow=1 artifact=0 discard=0 oracle=0 fallback=0 |
| `codex_shadow_matrix` | `search_text` | `represented` | `shadow_only` | 1 | 0.0 | 0.0 | 100.0 | promote=0 shadow=1 artifact=0 discard=0 oracle=0 fallback=0 |
| `codex_shadow_matrix` | `select_string_digest` | `represented` | `shadow_only` | 1 | 0.0 | 0.0 | 100.0 | promote=0 shadow=1 artifact=0 discard=0 oracle=0 fallback=0 |
| `diff` | `diff_hunk_summary` | `hunk_headers_counts` | `needs_artifact` | 4 | 40963.5 | -451.0 | 100.0 | promote=0 shadow=0 artifact=3 discard=0 oracle=0 fallback=4 |
| `diff` | `git_filtered_diff_digest` | `baseline_digest` | `shadow_only` | 4 | 40456.0 | -352.0 | 100.0 | promote=0 shadow=3 artifact=0 discard=0 oracle=0 fallback=3 |
| `distillate` | `conversation_research_distillate` | `doc_heading_digest` | `needs_artifact` | 3 | 31773.0 | 96.9 | 100.0 | promote=0 shadow=0 artifact=3 discard=0 oracle=0 fallback=3 |
| `first_moves` | `repo_context_prior` | `changed_first_scout_merge` | `discard` | 4 | 9180.8 | 90.6 | 15.0 | promote=0 shadow=0 artifact=0 discard=4 oracle=0 fallback=0 |
| `first_moves` | `repo_context_prior` | `native_like` | `shadow_only` | 4 | 9130.2 | 90.0 | 37.5 | promote=0 shadow=2 artifact=0 discard=2 oracle=0 fallback=0 |
| `first_moves` | `repo_context_prior` | `topic_shard_prior` | `shadow_only` | 4 | 9157.5 | 90.4 | 42.5 | promote=1 shadow=1 artifact=0 discard=2 oracle=0 fallback=0 |
| `git` | `git_changed_files` | `parsed_baseline` | `shadow_only` | 4 | -9.8 | -226.2 | 100.0 | promote=0 shadow=3 artifact=0 discard=0 oracle=0 fallback=0 |
| `git` | `git_diffstat_compact` | `parsed_baseline` | `shadow_only` | 4 | -10.8 | -250.9 | 100.0 | promote=0 shadow=3 artifact=0 discard=0 oracle=0 fallback=0 |
| `git` | `git_history_digest` | `baseline_digest` | `shadow_only` | 4 | 336.0 | 21.2 | 100.0 | promote=0 shadow=4 artifact=0 discard=0 oracle=0 fallback=4 |
| `git` | `git_name_status_compact` | `parsed_baseline` | `shadow_only` | 4 | -11.8 | -276.4 | 100.0 | promote=0 shadow=3 artifact=0 discard=0 oracle=0 fallback=0 |
| `git` | `git_numstat_compact` | `parsed_baseline` | `shadow_only` | 4 | -10.8 | -251.2 | 100.0 | promote=0 shadow=3 artifact=0 discard=0 oracle=0 fallback=0 |
| `instruction_scope` | `scoped_instruction_shards` | `prompt_terms` | `promote_candidate` | 4 | 5029.2 | 99.2 | 100.0 | promote=4 shadow=0 artifact=0 discard=0 oracle=0 fallback=0 |
| `listing` | `directory_listing_compact` | `grouped_path_digest` | `shadow_only` | 4 | 30649.0 | 94.5 | 5.9 | promote=0 shadow=4 artifact=0 discard=0 oracle=0 fallback=4 |
| `process` | `process_table_compact` | `codex_cargo_rustc_filter` | `shadow_only` | 8 | 623.5 | -0.4 | 87.5 | promote=0 shadow=1 artifact=0 discard=7 oracle=0 fallback=8 |
| `process` | `process_table_compact` | `codex_digest_like` | `discard` | 8 | 388.9 | -74.9 | 94.3 | promote=0 shadow=0 artifact=0 discard=8 oracle=0 fallback=8 |
| `process` | `process_table_compact` | `pipeline_preserving_digest` | `discard` | 8 | 503.6 | -48.2 | 93.2 | promote=0 shadow=0 artifact=0 discard=8 oracle=0 fallback=8 |
| `process` | `process_table_compact` | `top_resource_plus_named` | `shadow_only` | 8 | 583.9 | -46.7 | 100.0 | promote=0 shadow=1 artifact=0 discard=7 oracle=0 fallback=8 |
| `read` | `file_excerpt_digest` | `prompt_matches` | `shadow_only` | 15 | 2153.1 | 64.2 | 100.0 | promote=0 shadow=15 artifact=0 discard=0 oracle=0 fallback=15 |
| `read` | `file_outline` | `anchors_imports_defs` | `shadow_only` | 15 | 2410.9 | 88.8 | 100.0 | promote=0 shadow=15 artifact=0 discard=0 oracle=0 fallback=15 |
| `read` | `read_file_slice` | `first_last_80` | `shadow_only` | 15 | 1872.7 | 43.7 | 100.0 | promote=0 shadow=15 artifact=0 discard=0 oracle=0 fallback=12 |
| `repo_map` | `project_file_index` | `changed_anchor_repo_map` | `shadow_only` | 4 | 9041.2 | 89.0 | 20.0 | promote=0 shadow=2 artifact=0 discard=2 oracle=0 fallback=0 |
| `repo_map` | `project_file_index` | `expanded_prompt_component_map` | `shadow_only` | 4 | 8538.5 | 83.4 | 75.0 | promote=0 shadow=3 artifact=0 discard=1 oracle=0 fallback=0 |
| `repo_map` | `project_file_index` | `hybrid_repo_map` | `shadow_only` | 4 | 8480.0 | 82.9 | 47.5 | promote=0 shadow=3 artifact=0 discard=1 oracle=0 fallback=0 |
| `repo_map` | `project_file_index` | `prompt_anchor_map` | `shadow_only` | 4 | 9269.0 | 91.7 | 47.5 | promote=0 shadow=3 artifact=0 discard=1 oracle=0 fallback=0 |
| `repo_map` | `project_file_index` | `required_path_overlay` | `oracle_upper_bound` | 4 | 9282.8 | 91.8 | 100.0 | promote=0 shadow=0 artifact=0 discard=0 oracle=4 fallback=0 |
| `repo_map` | `project_file_index` | `search_seeded_repo_map` | `shadow_only` | 4 | 8724.5 | 85.6 | 42.5 | promote=0 shadow=3 artifact=0 discard=1 oracle=0 fallback=0 |
| `run_check` | `run_check_digest` | `first_errors_artifact` | `needs_artifact` | 3 | 780.0 | 94.2 | 100.0 | promote=0 shadow=0 artifact=3 discard=0 oracle=0 fallback=3 |
| `run_check` | `run_check_digest` | `missing_log_fixture` | `skipped` | 1 | 0.0 | 0.0 | 0.0 | promote=0 shadow=0 artifact=0 discard=0 oracle=0 fallback=1 |
| `search` | `rg_count_digest` | `baseline_digest` | `shadow_only` | 12 | 33081.2 | 88.2 | 96.8 | promote=0 shadow=12 artifact=0 discard=0 oracle=0 fallback=12 |
| `search` | `rg_file_set_digest` | `baseline_digest` | `shadow_only` | 12 | 33109.2 | 88.6 | 96.8 | promote=7 shadow=5 artifact=0 discard=0 oracle=0 fallback=0 |
| `search` | `rg_files_compact` | `baseline_digest` | `shadow_only` | 4 | 46963.2 | 95.1 | 6.2 | promote=0 shadow=4 artifact=0 discard=0 oracle=0 fallback=4 |
| `search` | `rg_json_digest` | `baseline_digest` | `shadow_only` | 12 | 33262.9 | 87.3 | 82.8 | promote=0 shadow=12 artifact=0 discard=0 oracle=0 fallback=12 |
| `search` | `search_text` | `grouped_cap_plus_one` | `needs_artifact` | 12 | 30318.0 | 35.1 | 89.2 | promote=0 shadow=3 artifact=9 discard=0 oracle=0 fallback=9 |
| `search` | `select_string_digest` | `baseline_digest` | `shadow_only` | 12 | 33360.2 | 87.6 | 75.5 | promote=0 shadow=12 artifact=0 discard=0 oracle=0 fallback=12 |
| `session` | `session_find` | `recent_timestamp_tail` | `shadow_only` | 1 | 2003.0 | 89.4 | 100.0 | promote=1 shadow=0 artifact=0 discard=0 oracle=0 fallback=0 |

## Records

| family | operation | variant | repo | case | verdict | saved tokens | saved % | coverage % | fallback |
| --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | --- |
| `first_moves` | `repo_context_prior` | `native_like` | `codex` | `codex_context_reducers` | `shadow_only` | 15536 | 94.6 | 60.0 | false |
| `first_moves` | `repo_context_prior` | `changed_first_scout_merge` | `codex` | `codex_context_reducers` | `discard` | 15626 | 95.1 | 40.0 | false |
| `first_moves` | `repo_context_prior` | `topic_shard_prior` | `codex` | `codex_context_reducers` | `promote_candidate` | 15575 | 94.8 | 80.0 | false |
| `repo_map` | `project_file_index` | `prompt_anchor_map` | `codex` | `codex_context_reducers` | `shadow_only` | 15659 | 95.3 | 40.0 | false |
| `repo_map` | `project_file_index` | `expanded_prompt_component_map` | `codex` | `codex_context_reducers` | `shadow_only` | 15039 | 91.5 | 100.0 | false |
| `repo_map` | `project_file_index` | `search_seeded_repo_map` | `codex` | `codex_context_reducers` | `shadow_only` | 15148 | 92.2 | 40.0 | false |
| `repo_map` | `project_file_index` | `changed_anchor_repo_map` | `codex` | `codex_context_reducers` | `shadow_only` | 15510 | 94.4 | 60.0 | false |
| `repo_map` | `project_file_index` | `hybrid_repo_map` | `codex` | `codex_context_reducers` | `shadow_only` | 14888 | 90.6 | 60.0 | false |
| `repo_map` | `project_file_index` | `required_path_overlay` | `codex` | `codex_context_reducers` | `oracle_upper_bound` | 15639 | 95.2 | 100.0 | false |
| `search` | `search_text` | `grouped_cap_plus_one` | `codex` | `codex_context_reducers` | `needs_artifact` | 3228 | 45.6 | 95.6 | true |
| `search` | `rg_count_digest` | `baseline_digest` | `codex` | `codex_context_reducers` | `shadow_only` | 6585 | 93.1 | 95.6 | true |
| `search` | `rg_file_set_digest` | `baseline_digest` | `codex` | `codex_context_reducers` | `shadow_only` | 6608 | 93.4 | 95.6 | false |
| `search` | `select_string_digest` | `baseline_digest` | `codex` | `codex_context_reducers` | `shadow_only` | 6626 | 93.6 | 84.4 | true |
| `search` | `rg_json_digest` | `baseline_digest` | `codex` | `codex_context_reducers` | `shadow_only` | 6562 | 92.7 | 95.6 | true |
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
| `search` | `rg_files_compact` | `baseline_digest` | `codex` | `codex_context_reducers` | `shadow_only` | 61109 | 98.7 | 2.6 | true |
| `listing` | `directory_listing_compact` | `grouped_path_digest` | `codex` | `codex_context_reducers` | `shadow_only` | 39383 | 98.1 | 2.5 | true |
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
| `git` | `git_diffstat_compact` | `parsed_baseline` | `codex` | `codex_context_reducers` | `shadow_only` | -11 | -1.2 | 100.0 | false |
| `git` | `git_changed_files` | `parsed_baseline` | `codex` | `codex_context_reducers` | `shadow_only` | -10 | -1.7 | 100.0 | false |
| `git` | `git_name_status_compact` | `parsed_baseline` | `codex` | `codex_context_reducers` | `shadow_only` | -12 | -1.9 | 100.0 | false |
| `git` | `git_numstat_compact` | `parsed_baseline` | `codex` | `codex_context_reducers` | `shadow_only` | -11 | -1.6 | 100.0 | false |
| `git` | `git_history_digest` | `baseline_digest` | `codex` | `codex_context_reducers` | `shadow_only` | 411 | 25.5 | 100.0 | true |
| `diff` | `diff_hunk_summary` | `hunk_headers_counts` | `codex` | `codex_context_reducers` | `needs_artifact` | 54625 | 98.6 | 100.0 | true |
| `diff` | `git_filtered_diff_digest` | `baseline_digest` | `codex` | `codex_context_reducers` | `shadow_only` | 53947 | 97.4 | 100.0 | true |
| `run_check` | `run_check_digest` | `first_errors_artifact` | `codex` | `codex_context_reducers` | `needs_artifact` | 780 | 94.2 | 100.0 | true |
| `instruction_scope` | `scoped_instruction_shards` | `prompt_terms` | `codex` | `codex_context_reducers` | `promote_candidate` | 5973 | 99.1 | 100.0 | false |
| `distillate` | `conversation_research_distillate` | `doc_heading_digest` | `codex` | `codex_context_reducers` | `needs_artifact` | 31773 | 96.9 | 100.0 | true |
| `first_moves` | `repo_context_prior` | `native_like` | `Serial_to_Google_Doc_topdown` | `serial_cpp_facades` | `discard` | 9258 | 91.2 | 0.0 | false |
| `first_moves` | `repo_context_prior` | `changed_first_scout_merge` | `Serial_to_Google_Doc_topdown` | `serial_cpp_facades` | `discard` | 9258 | 91.2 | 0.0 | false |
| `first_moves` | `repo_context_prior` | `topic_shard_prior` | `Serial_to_Google_Doc_topdown` | `serial_cpp_facades` | `discard` | 9258 | 91.2 | 0.0 | false |
| `repo_map` | `project_file_index` | `prompt_anchor_map` | `Serial_to_Google_Doc_topdown` | `serial_cpp_facades` | `discard` | 9357 | 92.2 | 0.0 | false |
| `repo_map` | `project_file_index` | `expanded_prompt_component_map` | `Serial_to_Google_Doc_topdown` | `serial_cpp_facades` | `discard` | 8446 | 83.2 | 0.0 | false |
| `repo_map` | `project_file_index` | `search_seeded_repo_map` | `Serial_to_Google_Doc_topdown` | `serial_cpp_facades` | `discard` | 8659 | 85.3 | 0.0 | false |
| `repo_map` | `project_file_index` | `changed_anchor_repo_map` | `Serial_to_Google_Doc_topdown` | `serial_cpp_facades` | `discard` | 9067 | 89.4 | 0.0 | false |
| `repo_map` | `project_file_index` | `hybrid_repo_map` | `Serial_to_Google_Doc_topdown` | `serial_cpp_facades` | `discard` | 8389 | 82.7 | 0.0 | false |
| `repo_map` | `project_file_index` | `required_path_overlay` | `Serial_to_Google_Doc_topdown` | `serial_cpp_facades` | `oracle_upper_bound` | 9469 | 93.3 | 100.0 | false |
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
| `first_moves` | `repo_context_prior` | `native_like` | `codex` | `session_discovery` | `shadow_only` | 6068 | 87.6 | 50.0 | false |
| `first_moves` | `repo_context_prior` | `changed_first_scout_merge` | `codex` | `session_discovery` | `discard` | 6109 | 88.2 | 0.0 | false |
| `first_moves` | `repo_context_prior` | `topic_shard_prior` | `codex` | `session_discovery` | `shadow_only` | 6121 | 88.4 | 50.0 | false |
| `repo_map` | `project_file_index` | `prompt_anchor_map` | `codex` | `session_discovery` | `shadow_only` | 6218 | 89.8 | 50.0 | false |
| `repo_map` | `project_file_index` | `expanded_prompt_component_map` | `codex` | `session_discovery` | `shadow_only` | 5493 | 79.3 | 100.0 | false |
| `repo_map` | `project_file_index` | `search_seeded_repo_map` | `codex` | `session_discovery` | `shadow_only` | 5738 | 82.9 | 50.0 | false |
| `repo_map` | `project_file_index` | `changed_anchor_repo_map` | `codex` | `session_discovery` | `discard` | 5948 | 85.9 | 0.0 | false |
| `repo_map` | `project_file_index` | `hybrid_repo_map` | `codex` | `session_discovery` | `shadow_only` | 5515 | 79.6 | 50.0 | false |
| `repo_map` | `project_file_index` | `required_path_overlay` | `codex` | `session_discovery` | `oracle_upper_bound` | 6212 | 89.7 | 100.0 | false |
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
| `search` | `rg_files_compact` | `baseline_digest` | `codex` | `session_discovery` | `shadow_only` | 61109 | 98.7 | 2.6 | true |
| `listing` | `directory_listing_compact` | `grouped_path_digest` | `codex` | `session_discovery` | `shadow_only` | 39383 | 98.1 | 2.5 | true |
| `read` | `file_outline` | `anchors_imports_defs` | `codex` | `session_discovery` | `shadow_only` | 348 | 85.7 | 100.0 | true |
| `read` | `read_file_slice` | `first_last_80` | `codex` | `session_discovery` | `shadow_only` | -55 | -13.5 | 100.0 | false |
| `read` | `file_excerpt_digest` | `prompt_matches` | `codex` | `session_discovery` | `shadow_only` | 24 | 5.9 | 100.0 | true |
| `read` | `file_outline` | `anchors_imports_defs` | `codex` | `session_discovery` | `shadow_only` | 6294 | 96.5 | 100.0 | true |
| `read` | `read_file_slice` | `first_last_80` | `codex` | `session_discovery` | `shadow_only` | 5731 | 87.9 | 100.0 | true |
| `read` | `file_excerpt_digest` | `prompt_matches` | `codex` | `session_discovery` | `shadow_only` | 5660 | 86.8 | 100.0 | true |
| `git` | `git_diffstat_compact` | `parsed_baseline` | `codex` | `session_discovery` | `shadow_only` | -11 | -1.2 | 100.0 | false |
| `git` | `git_changed_files` | `parsed_baseline` | `codex` | `session_discovery` | `shadow_only` | -10 | -1.7 | 100.0 | false |
| `git` | `git_name_status_compact` | `parsed_baseline` | `codex` | `session_discovery` | `shadow_only` | -12 | -1.9 | 100.0 | false |
| `git` | `git_numstat_compact` | `parsed_baseline` | `codex` | `session_discovery` | `shadow_only` | -11 | -1.6 | 100.0 | false |
| `git` | `git_history_digest` | `baseline_digest` | `codex` | `session_discovery` | `shadow_only` | 411 | 25.5 | 100.0 | true |
| `diff` | `diff_hunk_summary` | `hunk_headers_counts` | `codex` | `session_discovery` | `needs_artifact` | 54625 | 98.6 | 100.0 | true |
| `diff` | `git_filtered_diff_digest` | `baseline_digest` | `codex` | `session_discovery` | `shadow_only` | 53947 | 97.4 | 100.0 | true |
| `run_check` | `run_check_digest` | `first_errors_artifact` | `codex` | `session_discovery` | `needs_artifact` | 780 | 94.2 | 100.0 | true |
| `instruction_scope` | `scoped_instruction_shards` | `prompt_terms` | `codex` | `session_discovery` | `promote_candidate` | 5973 | 99.1 | 100.0 | false |
| `distillate` | `conversation_research_distillate` | `doc_heading_digest` | `codex` | `session_discovery` | `needs_artifact` | 31773 | 96.9 | 100.0 | true |
| `first_moves` | `repo_context_prior` | `native_like` | `codex` | `token_saving_research` | `discard` | 5659 | 86.7 | 40.0 | false |
| `first_moves` | `repo_context_prior` | `changed_first_scout_merge` | `codex` | `token_saving_research` | `discard` | 5730 | 87.8 | 20.0 | false |
| `first_moves` | `repo_context_prior` | `topic_shard_prior` | `codex` | `token_saving_research` | `discard` | 5676 | 87.0 | 40.0 | false |
| `repo_map` | `project_file_index` | `prompt_anchor_map` | `codex` | `token_saving_research` | `shadow_only` | 5842 | 89.5 | 100.0 | false |
| `repo_map` | `project_file_index` | `expanded_prompt_component_map` | `codex` | `token_saving_research` | `shadow_only` | 5176 | 79.3 | 100.0 | false |
| `repo_map` | `project_file_index` | `search_seeded_repo_map` | `codex` | `token_saving_research` | `shadow_only` | 5353 | 82.0 | 80.0 | false |
| `repo_map` | `project_file_index` | `changed_anchor_repo_map` | `codex` | `token_saving_research` | `shadow_only` | 5640 | 86.4 | 20.0 | false |
| `repo_map` | `project_file_index` | `hybrid_repo_map` | `codex` | `token_saving_research` | `shadow_only` | 5128 | 78.6 | 80.0 | false |
| `repo_map` | `project_file_index` | `required_path_overlay` | `codex` | `token_saving_research` | `oracle_upper_bound` | 5811 | 89.0 | 100.0 | false |
| `search` | `search_text` | `grouped_cap_plus_one` | `codex` | `token_saving_research` | `needs_artifact` | 22064 | 75.0 | 70.8 | true |
| `search` | `rg_count_digest` | `baseline_digest` | `codex` | `token_saving_research` | `shadow_only` | 28223 | 96.0 | 92.5 | true |
| `search` | `rg_file_set_digest` | `baseline_digest` | `codex` | `token_saving_research` | `shadow_only` | 28280 | 96.2 | 92.5 | false |
| `search` | `select_string_digest` | `baseline_digest` | `codex` | `token_saving_research` | `shadow_only` | 28949 | 98.4 | 33.0 | true |
| `search` | `rg_json_digest` | `baseline_digest` | `codex` | `token_saving_research` | `shadow_only` | 28694 | 97.6 | 51.9 | true |
| `search` | `search_text` | `grouped_cap_plus_one` | `codex` | `token_saving_research` | `needs_artifact` | 239 | 29.6 | 100.0 | true |
| `search` | `rg_count_digest` | `baseline_digest` | `codex` | `token_saving_research` | `shadow_only` | 739 | 91.5 | 100.0 | true |
| `search` | `rg_file_set_digest` | `baseline_digest` | `codex` | `token_saving_research` | `promote_candidate` | 742 | 91.8 | 100.0 | false |
| `search` | `select_string_digest` | `baseline_digest` | `codex` | `token_saving_research` | `shadow_only` | 722 | 89.4 | 100.0 | true |
| `search` | `rg_json_digest` | `baseline_digest` | `codex` | `token_saving_research` | `shadow_only` | 727 | 90.0 | 100.0 | true |
| `search` | `search_text` | `grouped_cap_plus_one` | `codex` | `token_saving_research` | `needs_artifact` | 794 | 30.2 | 91.7 | true |
| `search` | `rg_count_digest` | `baseline_digest` | `codex` | `token_saving_research` | `shadow_only` | 2373 | 90.3 | 91.7 | true |
| `search` | `rg_file_set_digest` | `baseline_digest` | `codex` | `token_saving_research` | `shadow_only` | 2386 | 90.8 | 91.7 | false |
| `search` | `select_string_digest` | `baseline_digest` | `codex` | `token_saving_research` | `shadow_only` | 2355 | 89.6 | 91.7 | true |
| `search` | `rg_json_digest` | `baseline_digest` | `codex` | `token_saving_research` | `shadow_only` | 2354 | 89.6 | 91.7 | true |
| `search` | `rg_files_compact` | `baseline_digest` | `codex` | `token_saving_research` | `shadow_only` | 61109 | 98.7 | 2.6 | true |
| `listing` | `directory_listing_compact` | `grouped_path_digest` | `codex` | `token_saving_research` | `shadow_only` | 39383 | 98.1 | 2.5 | true |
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
| `git` | `git_diffstat_compact` | `parsed_baseline` | `codex` | `token_saving_research` | `shadow_only` | -11 | -1.2 | 100.0 | false |
| `git` | `git_changed_files` | `parsed_baseline` | `codex` | `token_saving_research` | `shadow_only` | -10 | -1.7 | 100.0 | false |
| `git` | `git_name_status_compact` | `parsed_baseline` | `codex` | `token_saving_research` | `shadow_only` | -12 | -1.9 | 100.0 | false |
| `git` | `git_numstat_compact` | `parsed_baseline` | `codex` | `token_saving_research` | `shadow_only` | -11 | -1.6 | 100.0 | false |
| `git` | `git_history_digest` | `baseline_digest` | `codex` | `token_saving_research` | `shadow_only` | 411 | 25.5 | 100.0 | true |
| `diff` | `diff_hunk_summary` | `hunk_headers_counts` | `codex` | `token_saving_research` | `needs_artifact` | 54625 | 98.6 | 100.0 | true |
| `diff` | `git_filtered_diff_digest` | `baseline_digest` | `codex` | `token_saving_research` | `shadow_only` | 53947 | 97.4 | 100.0 | true |
| `run_check` | `run_check_digest` | `first_errors_artifact` | `codex` | `token_saving_research` | `needs_artifact` | 780 | 94.2 | 100.0 | true |
| `instruction_scope` | `scoped_instruction_shards` | `prompt_terms` | `codex` | `token_saving_research` | `promote_candidate` | 5973 | 99.1 | 100.0 | false |
| `distillate` | `conversation_research_distillate` | `doc_heading_digest` | `codex` | `token_saving_research` | `needs_artifact` | 31773 | 96.9 | 100.0 | true |
| `session` | `session_find` | `recent_timestamp_tail` | `codex_home` | `session_discovery` | `promote_candidate` | 2003 | 89.4 | 100.0 | false |
| `process` | `process_table_compact` | `codex_cargo_rustc_filter` | `local` | `process_scan` | `shadow_only` | 4981 | 95.2 | 100.0 | true |
| `process` | `process_table_compact` | `codex_digest_like` | `local` | `process_scan` | `discard` | 3358 | 64.2 | 54.5 | true |
| `process` | `process_table_compact` | `top_resource_plus_named` | `local` | `process_scan` | `shadow_only` | 4833 | 92.4 | 100.0 | true |
| `process` | `process_table_compact` | `pipeline_preserving_digest` | `local` | `process_scan` | `discard` | 4191 | 80.1 | 45.5 | true |
| `process` | `process_table_compact` | `codex_cargo_rustc_filter` | `fixture` | `get_process_full` | `discard` | 1 | 2.0 | 100.0 | true |
| `process` | `process_table_compact` | `codex_digest_like` | `fixture` | `get_process_full` | `discard` | -39 | -78.0 | 100.0 | true |
| `process` | `process_table_compact` | `top_resource_plus_named` | `fixture` | `get_process_full` | `discard` | -23 | -46.0 | 100.0 | true |
| `process` | `process_table_compact` | `pipeline_preserving_digest` | `fixture` | `get_process_full` | `discard` | -23 | -46.0 | 100.0 | true |
| `process` | `process_table_compact` | `codex_cargo_rustc_filter` | `fixture` | `get_process_targeted` | `discard` | -5 | -16.7 | 100.0 | true |
| `process` | `process_table_compact` | `codex_digest_like` | `fixture` | `get_process_targeted` | `discard` | -32 | -106.7 | 100.0 | true |
| `process` | `process_table_compact` | `top_resource_plus_named` | `fixture` | `get_process_targeted` | `discard` | -22 | -73.3 | 100.0 | true |
| `process` | `process_table_compact` | `pipeline_preserving_digest` | `fixture` | `get_process_targeted` | `discard` | -22 | -73.3 | 100.0 | true |
| `process` | `process_table_compact` | `codex_cargo_rustc_filter` | `fixture` | `get_process_targeted_generic` | `discard` | 3 | 10.3 | 0.0 | true |
| `process` | `process_table_compact` | `codex_digest_like` | `fixture` | `get_process_targeted_generic` | `discard` | -31 | -106.9 | 100.0 | true |
| `process` | `process_table_compact` | `top_resource_plus_named` | `fixture` | `get_process_targeted_generic` | `discard` | -23 | -79.3 | 100.0 | true |
| `process` | `process_table_compact` | `pipeline_preserving_digest` | `fixture` | `get_process_targeted_generic` | `discard` | -23 | -79.3 | 100.0 | true |
| `process` | `process_table_compact` | `codex_cargo_rustc_filter` | `fixture` | `tasklist_full` | `discard` | 37 | 27.4 | 100.0 | true |
| `process` | `process_table_compact` | `codex_digest_like` | `fixture` | `tasklist_full` | `discard` | -31 | -23.0 | 100.0 | true |
| `process` | `process_table_compact` | `top_resource_plus_named` | `fixture` | `tasklist_full` | `discard` | -11 | -8.1 | 100.0 | true |
| `process` | `process_table_compact` | `pipeline_preserving_digest` | `fixture` | `tasklist_full` | `discard` | -11 | -8.1 | 100.0 | true |
| `process` | `process_table_compact` | `codex_cargo_rustc_filter` | `fixture` | `ps_unix_full` | `discard` | -5 | -11.1 | 100.0 | true |
| `process` | `process_table_compact` | `codex_digest_like` | `fixture` | `ps_unix_full` | `discard` | -38 | -84.4 | 100.0 | true |
| `process` | `process_table_compact` | `top_resource_plus_named` | `fixture` | `ps_unix_full` | `discard` | -30 | -66.7 | 100.0 | true |
| `process` | `process_table_compact` | `pipeline_preserving_digest` | `fixture` | `ps_unix_full` | `discard` | -30 | -66.7 | 100.0 | true |
| `process` | `process_table_compact` | `codex_cargo_rustc_filter` | `fixture` | `cim_win32_process` | `discard` | -3 | -5.1 | 100.0 | true |
| `process` | `process_table_compact` | `codex_digest_like` | `fixture` | `cim_win32_process` | `discard` | -35 | -59.3 | 100.0 | true |
| `process` | `process_table_compact` | `top_resource_plus_named` | `fixture` | `cim_win32_process` | `discard` | -22 | -37.3 | 100.0 | true |
| `process` | `process_table_compact` | `pipeline_preserving_digest` | `fixture` | `cim_win32_process` | `discard` | -22 | -37.3 | 100.0 | true |
| `process` | `process_table_compact` | `codex_cargo_rustc_filter` | `fixture` | `filtered_process_pipeline` | `discard` | -21 | -105.0 | 100.0 | true |
| `process` | `process_table_compact` | `codex_digest_like` | `fixture` | `filtered_process_pipeline` | `discard` | -41 | -205.0 | 100.0 | true |
| `process` | `process_table_compact` | `top_resource_plus_named` | `fixture` | `filtered_process_pipeline` | `discard` | -31 | -155.0 | 100.0 | true |
| `process` | `process_table_compact` | `pipeline_preserving_digest` | `fixture` | `filtered_process_pipeline` | `discard` | -31 | -155.0 | 100.0 | true |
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