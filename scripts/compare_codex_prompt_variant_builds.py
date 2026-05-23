#!/usr/bin/env python3
"""Compare two Codex executables on the batch-programming prompt matrix."""

from __future__ import annotations

import argparse
import hashlib
import importlib.util
import json
from datetime import UTC, datetime
from pathlib import Path
from typing import Any


LAB_ROOT = Path(__file__).resolve().parents[1]
DEFAULT_MATRIX = LAB_ROOT / "cases" / "batch_programming_prompt_variants_20260518.json"
DEFAULT_PREVIOUS_EXE = (
    LAB_ROOT
    / "artifacts"
    / "codex-builds"
    / "codex-current-20260518-144338-post-batch-nudge-benchmark.exe"
)
DEFAULT_RUN_ROOT = (
    LAB_ROOT
    / "artifacts"
    / "batch-programming-lab-20260519"
    / "build-comparison-full-matrix"
)
DEFAULT_REPORT_STEM = LAB_ROOT / "reports" / "batch-programming-build-comparison-2026-05-19"
OLD_RUNNER = LAB_ROOT / "scripts" / "run_old_codex_prompt_variant_benchmark.py"


def load_old_runner() -> Any:
    spec = importlib.util.spec_from_file_location("old_codex_prompt_bench", OLD_RUNNER)
    if spec is None or spec.loader is None:
        raise RuntimeError(f"unable to import old runner from {OLD_RUNNER}")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def sha256(path: Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as f:
        for chunk in iter(lambda: f.read(1024 * 1024), b""):
            h.update(chunk)
    return h.hexdigest().upper()


def load_matrix(path: Path) -> tuple[list[dict[str, Any]], list[dict[str, str]]]:
    data = json.loads(path.read_text(encoding="utf-8"))
    return data["tasks"], data["variants"]


def limited(items: list[Any], limit: int | None) -> list[Any]:
    if limit is None:
        return items
    return items[:limit]


def enrich_result(
    result: dict[str, Any],
    build: dict[str, str],
    result_path: Path,
    *,
    first_timeout_seconds: int | None = None,
) -> dict[str, Any]:
    enriched = dict(result)
    enriched["build_id"] = build["id"]
    enriched["build_label"] = build["label"]
    enriched["exe"] = build["exe"]
    enriched["exe_sha256"] = build["sha256"]
    if first_timeout_seconds is not None:
        enriched["rerun_after_timeout"] = True
        enriched["first_timeout_seconds"] = first_timeout_seconds
    result_path.write_text(json.dumps(enriched, indent=2) + "\n", encoding="utf-8")
    return enriched


def run_build(
    old_runner: Any,
    build: dict[str, str],
    variants: list[dict[str, str]],
    tasks: list[dict[str, Any]],
    run_root: Path,
    timeout_seconds: int,
    rerun_timeout_seconds: int,
    force: bool,
    summarize_existing: bool,
) -> list[dict[str, Any]]:
    old_runner.RUN_ROOT = run_root / build["id"]
    results: list[dict[str, Any]] = []
    total = len(variants) * len(tasks)
    index = 0
    for variant in variants:
        for task in tasks:
            index += 1
            run_id = f"{variant['id']}__{task['id']}"
            result_path = old_runner.RUN_ROOT / "runs" / run_id / "result.json"
            print(f"[{build['id']}] {index:03d}/{total:03d} {run_id}", flush=True)
            if summarize_existing and result_path.exists():
                result = old_runner.recompute_existing_result(result_path)
            else:
                result = old_runner.run_one(
                    Path(build["exe"]),
                    variant,
                    task,
                    timeout_seconds,
                    force,
                )
                if result.get("timed_out"):
                    print(
                        f"[{build['id']}] rerun timeout {run_id} at {rerun_timeout_seconds}s",
                        flush=True,
                    )
                    result = old_runner.run_one(
                        Path(build["exe"]),
                        variant,
                        task,
                        rerun_timeout_seconds,
                        True,
                    )
                    result = enrich_result(
                        result,
                        build,
                        result_path,
                        first_timeout_seconds=timeout_seconds,
                    )
                    results.append(result)
                    continue
            results.append(enrich_result(result, build, result_path))
    return results


def build_summary(
    old_runner: Any,
    build: dict[str, str],
    runs: list[dict[str, Any]],
    matrix_path: Path,
    run_root: Path,
) -> dict[str, Any]:
    summary = old_runner.summarize(runs)
    summary["build_id"] = build["id"]
    summary["build_label"] = build["label"]
    summary["exe"] = build["exe"]
    summary["exe_sha256"] = build["sha256"]
    summary["matrix_path"] = str(matrix_path)
    summary["run_root"] = str(run_root / build["id"])
    return summary


def by_variant(summary: dict[str, Any]) -> dict[str, dict[str, Any]]:
    return {
        row["variant_id"]: {**row, "rank": index}
        for index, row in enumerate(summary["variant_rankings"], start=1)
    }


def variant_comparison(previous: dict[str, Any], new: dict[str, Any]) -> list[dict[str, Any]]:
    prev_rows = by_variant(previous)
    new_rows = by_variant(new)
    rows: list[dict[str, Any]] = []
    for variant_id in sorted(prev_rows):
        if variant_id not in new_rows:
            continue
        prev = prev_rows[variant_id]
        cur = new_rows[variant_id]
        prev_tokens = float(prev["avg_total_tokens_or_bytes"])
        cur_tokens = float(cur["avg_total_tokens_or_bytes"])
        token_delta_pct = 0.0 if prev_tokens == 0 else ((cur_tokens - prev_tokens) / prev_tokens) * 100.0
        rows.append(
            {
                "variant_id": variant_id,
                "group": cur.get("group") or prev.get("group"),
                "previous_rank": prev["rank"],
                "new_rank": cur["rank"],
                "previous_correct": prev["correct_runs"],
                "new_correct": cur["correct_runs"],
                "previous_quality": prev["avg_quality_score"],
                "new_quality": cur["avg_quality_score"],
                "previous_avg_tokens_or_bytes": prev["avg_total_tokens_or_bytes"],
                "new_avg_tokens_or_bytes": cur["avg_total_tokens_or_bytes"],
                "token_delta_pct": round(token_delta_pct, 2),
                "previous_composite": prev["composite_score"],
                "new_composite": cur["composite_score"],
            }
        )
    return sorted(rows, key=lambda row: (row["new_rank"], row["variant_id"]))


def totals_row(summary: dict[str, Any]) -> dict[str, Any]:
    rankings = summary["variant_rankings"]
    total_tokens = sum(float(row["avg_total_tokens_or_bytes"]) * int(row["runs"]) for row in rankings)
    total_runs = sum(int(row["runs"]) for row in rankings)
    avg_tokens = 0.0 if total_runs == 0 else total_tokens / total_runs
    return {
        "total_runs": summary["total_runs"],
        "completed_runs": summary["completed_runs"],
        "correct_runs": summary["correct_runs"],
        "timeout_runs": summary["timeout_runs"],
        "avg_total_tokens_or_bytes": round(avg_tokens, 1),
        "elapsed_seconds": round(sum(float(row["elapsed_seconds"]) for row in rankings), 3),
        "workflow_batch_mentions": sum(int(row["workflow_batch_mentions"]) for row in rankings),
        "python_mentions": sum(int(row["python_mentions"]) for row in rankings),
        "shell_mentions": sum(int(row.get("shell_mentions", 0)) for row in rankings),
        "schema_error_mentions": sum(int(row["schema_error_mentions"]) for row in rankings),
    }


def write_reports(report_stem: Path, report: dict[str, Any]) -> None:
    report_json = report_stem.with_suffix(".json")
    report_md = report_stem.with_suffix(".md")
    report_json.parent.mkdir(parents=True, exist_ok=True)
    report_json.write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")

    previous = report["build_summaries"]["previous"]
    new = report["build_summaries"]["new"]
    comparison = report["variant_comparison"]
    prev_best = previous["variant_rankings"][0]
    new_best = new["variant_rankings"][0]
    prev_totals = report["build_totals"]["previous"]
    new_totals = report["build_totals"]["new"]
    token_delta_pct = (
        0.0
        if prev_totals["avg_total_tokens_or_bytes"] == 0
        else (
            (new_totals["avg_total_tokens_or_bytes"] - prev_totals["avg_total_tokens_or_bytes"])
            / prev_totals["avg_total_tokens_or_bytes"]
        )
        * 100.0
    )

    lines = [
        "# Codex Build Comparison Benchmark",
        "",
        f"- Generated: `{report['generated_at']}`",
        f"- Matrix: `{report['matrix_path']}`",
        f"- Run root: `{report['run_root']}`",
        f"- Previous exe: `{previous['exe']}`",
        f"- Previous SHA256: `{previous['exe_sha256']}`",
        f"- New exe: `{new['exe']}`",
        f"- New SHA256: `{new['exe_sha256']}`",
        "",
        "## Result",
        "",
        f"- Previous best variant: `{prev_best['variant_id']}` "
        f"(score `{prev_best['composite_score']}`, avg tokens/bytes `{prev_best['avg_total_tokens_or_bytes']}`).",
        f"- New best variant: `{new_best['variant_id']}` "
        f"(score `{new_best['composite_score']}`, avg tokens/bytes `{new_best['avg_total_tokens_or_bytes']}`).",
        f"- Overall avg token/byte proxy changed by `{token_delta_pct:.2f}%` "
        f"({prev_totals['avg_total_tokens_or_bytes']} -> {new_totals['avg_total_tokens_or_bytes']}).",
        f"- Correct runs: previous `{prev_totals['correct_runs']}/{prev_totals['total_runs']}`, "
        f"new `{new_totals['correct_runs']}/{new_totals['total_runs']}`.",
        f"- Timeouts: previous `{prev_totals['timeout_runs']}`, new `{new_totals['timeout_runs']}`.",
        "",
        "## Build Totals",
        "",
        "| build | completed | correct | avg token/byte proxy | elapsed s | workflow_batch mentions | python mentions | shell mentions | schema errors |",
        "| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |",
        (
            f"| previous | {prev_totals['completed_runs']}/{prev_totals['total_runs']} | "
            f"{prev_totals['correct_runs']} | {prev_totals['avg_total_tokens_or_bytes']} | "
            f"{prev_totals['elapsed_seconds']} | {prev_totals['workflow_batch_mentions']} | "
            f"{prev_totals['python_mentions']} | {prev_totals['shell_mentions']} | "
            f"{prev_totals['schema_error_mentions']} |"
        ),
        (
            f"| new | {new_totals['completed_runs']}/{new_totals['total_runs']} | "
            f"{new_totals['correct_runs']} | {new_totals['avg_total_tokens_or_bytes']} | "
            f"{new_totals['elapsed_seconds']} | {new_totals['workflow_batch_mentions']} | "
            f"{new_totals['python_mentions']} | {new_totals['shell_mentions']} | "
            f"{new_totals['schema_error_mentions']} |"
        ),
        "",
        "## Variant Comparison",
        "",
        "| variant | group | previous rank | new rank | previous correct | new correct | previous quality | new quality | previous avg tokens | new avg tokens | delta |",
        "| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |",
    ]
    for row in comparison:
        lines.append(
            f"| {row['variant_id']} | {row['group']} | {row['previous_rank']} | {row['new_rank']} | "
            f"{row['previous_correct']} | {row['new_correct']} | "
            f"{row['previous_quality']} | {row['new_quality']} | "
            f"{row['previous_avg_tokens_or_bytes']} | {row['new_avg_tokens_or_bytes']} | "
            f"{row['token_delta_pct']}% |"
        )
    report_md.write_text("\n".join(lines) + "\n", encoding="utf-8")


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser()
    parser.add_argument("--previous-exe", type=Path, default=DEFAULT_PREVIOUS_EXE)
    parser.add_argument("--new-exe", type=Path, required=True)
    parser.add_argument("--matrix", type=Path, default=DEFAULT_MATRIX)
    parser.add_argument("--run-root", type=Path, default=DEFAULT_RUN_ROOT)
    parser.add_argument("--report-stem", type=Path, default=DEFAULT_REPORT_STEM)
    parser.add_argument("--timeout-seconds", type=int, default=90)
    parser.add_argument("--rerun-timeout-seconds", type=int, default=180)
    parser.add_argument("--limit-variants", type=int)
    parser.add_argument("--limit-tasks", type=int)
    parser.add_argument("--force", action="store_true")
    parser.add_argument("--summarize-existing", action="store_true")
    return parser.parse_args()


def main() -> int:
    args = parse_args()
    for exe in (args.previous_exe, args.new_exe):
        if not exe.exists():
            raise FileNotFoundError(exe)

    old_runner = load_old_runner()
    tasks, variants = load_matrix(args.matrix)
    tasks = limited(tasks, args.limit_tasks)
    variants = limited(variants, args.limit_variants)
    builds = [
        {
            "id": "previous",
            "label": "previous copied lab exe",
            "exe": str(args.previous_exe.resolve()),
            "sha256": sha256(args.previous_exe),
        },
        {
            "id": "new",
            "label": "new deployed Codex exe",
            "exe": str(args.new_exe.resolve()),
            "sha256": sha256(args.new_exe),
        },
    ]

    all_runs: dict[str, list[dict[str, Any]]] = {}
    summaries: dict[str, dict[str, Any]] = {}
    for build in builds:
        runs = run_build(
            old_runner,
            build,
            variants,
            tasks,
            args.run_root,
            args.timeout_seconds,
            args.rerun_timeout_seconds,
            args.force,
            args.summarize_existing,
        )
        all_runs[build["id"]] = runs
        summaries[build["id"]] = build_summary(old_runner, build, runs, args.matrix, args.run_root)

    report = {
        "generated_at": datetime.now(UTC).isoformat(timespec="seconds"),
        "matrix_path": str(args.matrix),
        "run_root": str(args.run_root),
        "timeout_seconds": args.timeout_seconds,
        "rerun_timeout_seconds": args.rerun_timeout_seconds,
        "build_summaries": summaries,
        "build_totals": {build_id: totals_row(summary) for build_id, summary in summaries.items()},
        "variant_comparison": variant_comparison(summaries["previous"], summaries["new"]),
    }
    write_reports(args.report_stem, report)
    new_best = summaries["new"]["variant_rankings"][0]
    print(
        f"new winner {new_best['variant_id']} score={new_best['composite_score']} "
        f"report={args.report_stem.with_suffix('.md')}",
        flush=True,
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
