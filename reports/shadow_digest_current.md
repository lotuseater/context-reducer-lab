# Shadow Digest Lab

- log dir: `\\?\C:\Users\Oleh\.codex\log\replacement-shadow`
- records: 684
- parse errors: 0

| operation | strategy | command | records | errors | fallbacks | saved tokens | saved % | recommendation |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | --- |
| `file_outline` | `legacy_unknown` | `unknown` | 137 | 12 | 0 | 1812.1 | 69.0 | `keep_shadow_only` |
| `select_string_digest` | `baseline_digest` | `unknown` | 14 | 0 | 9 | 1625.2 | 26.8 | `keep_shadow_only` |
| `diff_hunk_summary` | `baseline_digest` | `git_diff` | 12 | 0 | 9 | 1430.4 | 57.7 | `keep_shadow_only` |
| `file_outline` | `context_op_rerun` | `unknown` | 3 | 0 | 3 | 989.0 | 83.7 | `keep_shadow_only` |
| `file_excerpt_digest` | `baseline_digest` | `unknown` | 48 | 0 | 27 | 672.7 | 32.6 | `keep_shadow_only` |
| `search_text` | `legacy_unknown` | `rg` | 25 | 12 | 2 | 607.8 | 28.9 | `keep_shadow_only` |
| `git_worktree_summary` | `legacy_unknown` | `git_diff_stat` | 96 | 0 | 0 | 338.5 | -32.3 | `removed_rejected` |
| `git_worktree_summary` | `legacy_unknown` | `git_diff_name_only` | 8 | 0 | 0 | 252.6 | -159.4 | `removed_rejected` |
| `run_check_digest` | `baseline_digest` | `unknown` | 12 | 0 | 12 | 197.4 | 76.9 | `keep_shadow_only` |
| `git_diffstat_compact` | `baseline_digest` | `git_diff_stat` | 15 | 0 | 0 | 157.1 | 23.7 | `needs_more_data` |
| `rg_files_compact` | `baseline_digest` | `rg` | 4 | 0 | 1 | 73.5 | 6.8 | `keep_shadow_only` |
| `git_name_status_compact` | `baseline_digest` | `git_diff` | 3 | 0 | 0 | 60.3 | -17.3 | `needs_more_data` |
| `run_check_digest` | `baseline_digest` | `run_check` | 11 | 0 | 11 | 54.3 | -20.5 | `keep_shadow_only` |
| `search_text` | `context_op_rerun` | `rg` | 5 | 1 | 2 | 46.2 | 1.3 | `keep_shadow_only` |
| `git_history_digest` | `baseline_digest` | `unknown` | 6 | 0 | 6 | 32.3 | 21.4 | `keep_shadow_only` |
| `git_status_compact` | `baseline_digest` | `git_status` | 29 | 0 | 0 | -10.8 | -10.4 | `removed_rejected` |
| `git_numstat_compact` | `baseline_digest` | `git_diff` | 1 | 0 | 0 | -16.0 | -43.2 | `needs_more_data` |
| `git_filtered_diff_digest` | `baseline_digest` | `unknown` | 1 | 0 | 1 | -33.0 | -8.7 | `keep_shadow_only` |
| `git_worktree_summary` | `legacy_unknown` | `git_status` | 252 | 0 | 0 | -45.9 | -83.1 | `removed_rejected` |
| `directory_listing_compact` | `baseline_digest` | `unknown` | 2 | 0 | 2 | -69.0 | -16.1 | `keep_shadow_only` |