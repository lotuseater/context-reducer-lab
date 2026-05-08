# Codex Command Usage Scan

- source: 80 most recent May 2026 Codex session JSONL files under `C:\Users\Oleh\.codex\sessions`
- shell commands inspected: 7,737
- purpose: compare real Codex shell-operation usage against current reducer shadow coverage

## Command Families

| family | count | shadow decision |
| --- | ---: | --- |
| read / excerpt commands | 2,536 | keep `file_outline` / `file_excerpt_digest` shadow-only; expanded shell-control recognition for `Get-Content ... \| Select-Object` |
| rg search | 952 | keep `search_text` explicit/shadow-only; no direct `rg -n` replacement |
| check / build / diagnostic commands | 732 | expanded `run_check_digest` shadow recognition for `git diff --check`, CMake, CTest, `py_compile`, and Windows event-log diagnostics |
| listing / inventory commands | 507 | keep `rg_files_compact` and `directory_listing_compact` shadow-only; expanded shell-control recognition for PowerShell listings |
| git diff | 400 | keep diff reducers artifact-required or shadow-only unless command is already stat-shaped |
| git status | 380 | discarded and removed from active suite candidates: raw status is usually already compact and summaries lose path/staging detail |
| process/runtime commands | 341 | keep `process_table_compact` shadow-only |
| Select-String | 258 | keep `select_string_digest` shadow-only |
| GUI/DAB-related shell probes | 237 | track separately through DAB canaries/tool telemetry, not shell replacement |
| git history | 234 | keep `git_history_digest` shadow-only |
| git diff --check | 107 | classify as `run_check_digest` shadow |
| rg --files | 34 | keep `rg_files_compact` shadow-only |
| rg file-set searches | 2 | `rg_file_set_digest` remains the strongest search shadow, direct-safe only for file-list intent |

## Promotion Notes

- The benchmark and usage scan agree that search/listing/read reducers are useful for routing, not direct replacement.
- `rg_file_set_digest` is the best search shadow when the task is file discovery, but it still must not replace full match output.
- `git status` remains a poor reducer target despite high frequency: it is already concise, and replacing it hides the exact files and index/worktree split that Codex usually needs.
- The highest-value new shadow coverage is for check/log diagnostics and PowerShell shell-control excerpts, because those are common and can produce large outputs while still having a clear lossy-shadow intent.
- `--max-candidates 12` is useful when simulating a compact production-style first-moves packet. Research comparison runs should use a wider cap, now defaulting to `24` in `op_compare`, so weak alternatives are not discarded just because the comparison window was too narrow.
- Additional observe-only shadows promoted from logical command use:
  - `grep`, `findstr`, and `git grep` map to `select_string_digest`; useful for routing search results, not exact match audits.
  - `git ls-files`, `find ... -type/-name/-maxdepth`, `fd`, and `tree` map to `directory_listing_compact`; useful for repo inventory orientation, not script-consumed file lists.
  - broader build/check commands such as `npm run build`, `go test`, `dotnet test`, `make check`, `mvn verify`, `gradle test`, `ninja`, `msbuild`, and `xcodebuild` map to `run_check_digest`.
  - search commands whose pattern text merely mentions checks, such as `Select-String -Pattern 'cargo test'`, stay search shadows rather than being misclassified as run-check shadows.
