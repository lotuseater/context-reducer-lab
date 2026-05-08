# Codex Context Pack Comparison

- schema: `codex_context_pack_compare_v1`
- timestamp: `1778236661`
- sessions scanned: 80
- cases scored: 148
- root turn cases: 130
- subagent prompt cases: 18
- path budgets: 8, 16, 24, 32, 48

## Decisions

| variant | records | prompt candidates | shadow candidates | needs artifact | discard | avg saved % | avg path hit % | recommendation |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| `graphify_scout_pack` | 740 | 72 | 438 | 0 | 230 | -47.3 | 31.2 | `promote_to_prompt_modifier_if_canaries_pass` |
| `gsd2_artifact_pack` | 148 | 0 | 0 | 0 | 148 | -313.3 | 0.0 | `discard_active_variant` |
| `hybrid_turn_pack` | 740 | 0 | 305 | 0 | 435 | -355.8 | 31.2 | `keep_lab_candidate_improve_before_prompt_modifier` |
| `serena_symbol_pack` | 740 | 61 | 413 | 0 | 266 | -53.5 | 31.2 | `promote_to_prompt_modifier_if_canaries_pass` |

## Notes

- This is a trace-replay score, not a direct command-output replacement benchmark.
- Observed paths come from later tool calls and are used only for scoring, never for rendering candidate packs.
- Prompt-visible use requires real Codex canaries; passing variants are intended for direct operational Codex prompt-modifier promotion.
- Path budgets sweep 8/16/24/32/48 so the report can find the useful knee instead of assuming 12 candidates.
- Public reports are sanitized aggregates. Raw replay records must be written only with --write-raw-local under ignored reports/local/.