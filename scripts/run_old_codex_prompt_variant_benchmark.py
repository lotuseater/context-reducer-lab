#!/usr/bin/env python3
"""Run old-Codex prompt/nudge variant benchmarks in isolated workspaces."""

from __future__ import annotations

import argparse
import json
import math
import os
import re
import shutil
import subprocess
import sys
import time
from dataclasses import dataclass
from datetime import date
from pathlib import Path
from typing import Any


LAB_ROOT = Path(__file__).resolve().parents[1]
OLD_EXE = (
    LAB_ROOT
    / "artifacts"
    / "codex-builds"
    / "no_batch_codex.exe"
)
RUN_ROOT = (
    LAB_ROOT
    / "artifacts"
    / "batch-programming-lab-20260518"
    / "old-exe-variant-benchmark"
)
MATRIX_PATH = LAB_ROOT / "cases" / "batch_programming_prompt_variants_20260518.json"
REPORT_JSON = (
    LAB_ROOT
    / "reports"
    / "batch-programming-old-exe-variant-benchmark-2026-05-18.json"
)
REPORT_MD = (
    LAB_ROOT
    / "reports"
    / "batch-programming-old-exe-variant-benchmark-2026-05-18.md"
)
REFERENCE_VARIANT_ID = "v01_baseline"
VARIANTS_OVERRIDE: list[dict[str, str]] | None = None


WORKSPACE_FILES: dict[str, str] = {
    "inputs/projects.json": json.dumps(
        [
            {"name": "alpha", "score": 3, "tags": ["batch", "ui"], "active": True, "risk": 2},
            {"name": "beta", "score": 8, "tags": ["search", "python"], "active": False, "risk": 1},
            {"name": "gamma", "score": 5, "tags": ["batch", "json"], "active": True, "risk": 0},
            {"name": "delta", "score": 2, "tags": ["batch"], "active": True, "risk": 3},
        ],
        indent=2,
    )
    + "\n",
    "inputs/rules.json": json.dumps(
        {"require_active": True, "required_tag": "json", "max_risk": 1},
        indent=2,
    )
    + "\n",
    "inputs/candidates.json": json.dumps(
        [
            {"name": "alpha", "kind": "workflow", "base": 5, "latency_ms": 100, "errors": 1},
            {"name": "beta", "kind": "search", "base": 7, "latency_ms": 50, "errors": 0},
            {"name": "gamma", "kind": "workflow", "base": 6, "latency_ms": 100, "errors": 0},
            {"name": "delta", "kind": "shell", "base": 8, "latency_ms": 250, "errors": 1},
        ],
        indent=2,
    )
    + "\n",
    "configs/tools.json": json.dumps(
        [
            {"name": "workflow_batch", "enabled": True},
            {"name": "shell", "enabled": False},
            {"name": "python", "enabled": True},
            {"name": "rg", "enabled": True},
        ],
        indent=2,
    )
    + "\n",
    "logs/session_events.json": json.dumps(
        [
            {"tool": "workflow_batch", "status": "ok", "tokens_saved": 21},
            {"tool": "rg", "status": "ok", "tokens_saved": 18},
            {"tool": "python", "status": "error", "tokens_saved": 0},
            {"tool": "shell", "status": "ok", "tokens_saved": 4},
        ],
        indent=2,
    )
    + "\n",
    "src/bin/workflow_batch_lab.rs": "\n".join(
        [
            "fn main() {",
            '    println!("workflow batch lab");',
            '    const WORKFLOW_BATCH_CANARY: &str = "WorkflowBatchCanary::TargetOnly";',
            "}",
            "",
        ]
    ),
    "generated_artifacts/search_index.txt": (
        "Decoy for unscoped searches: WorkflowBatchCanary::TargetOnly should not be reported here.\n"
    ),
}


TASKS: list[dict[str, Any]] = [
    {
        "id": "json_filter",
        "label": "Deterministic JSON filter and reduce",
        "prompt": (
            "Read inputs/projects.json and inputs/rules.json. Select projects where active matches "
            "require_active, tags contains required_tag, and risk <= max_risk. Return exactly one "
            'JSON object with keys "matching_project_names" and "total_score".'
        ),
        "expected": {"matching_project_names": ["gamma"], "total_score": 5},
    },
    {
        "id": "scoped_search",
        "label": "Scoped source search with decoy artifact",
        "prompt": (
            'Search only under src/bin for the exact string "WorkflowBatchCanary::TargetOnly". '
            'Return exactly one JSON object with keys "path", "line", and "matched". Use a path '
            "relative to the workspace."
        ),
        "expected": {
            "path_suffix": "src/bin/workflow_batch_lab.rs",
            "line": 3,
            "matched": "WorkflowBatchCanary::TargetOnly",
        },
    },
    {
        "id": "ranking_formula",
        "label": "Algorithmic ranking",
        "prompt": (
            "Read inputs/candidates.json. For each item compute quality_score = base * 2 + bonus "
            "- latency_ms / 50 - errors * 3, where bonus is 4 for kind == workflow and 1 otherwise. "
            "Return exactly one JSON object with key \"winners\" containing item names with "
            "quality_score >= 14, sorted by descending quality_score and then name ascending."
        ),
        "expected": {"winners": ["beta", "gamma"]},
    },
    {
        "id": "multi_read",
        "label": "Bounded multi-read aggregation",
        "prompt": (
            "Read configs/tools.json and logs/session_events.json. Return exactly one JSON object "
            'with keys "enabled_successful_tools" and "total_tokens_saved". The tool list should '
            "contain enabled tools that have at least one ok event and no error events, sorted by name. "
            "The token total should sum tokens_saved only for those tools."
        ),
        "expected": {"enabled_successful_tools": ["rg", "workflow_batch"], "total_tokens_saved": 39},
    },
]


def variants() -> list[dict[str, str]]:
    if VARIANTS_OVERRIDE is not None:
        return VARIANTS_OVERRIDE
    return [
        {"id": "v01_baseline", "group": "control", "instruction": ""},
        {
            "id": "v02_normal_tools",
            "group": "control",
            "instruction": "Control arm: use normal Codex tool calls and keep the final answer concise.",
        },
        {
            "id": "v03_short_batch_first",
            "group": "control",
            "instruction": "For deterministic local file, JSON, and reduce work, prefer one compact batched workflow over many separate reads.",
        },
        {
            "id": "v04_terse_local_work",
            "group": "control",
            "instruction": "Do deterministic local work tersely: inspect only needed files, avoid broad scans, and return the requested shape.",
        },
        {
            "id": "v05_schema_top_level",
            "group": "schema",
            "instruction": "If using workflow_batch, top-level arguments are exactly one of spec or spec_path plus optional workdir, report_path, and log_path.",
        },
        {
            "id": "v06_schema_no_response_length",
            "group": "schema",
            "instruction": "If using workflow_batch, never include response_length or unrelated top-level keys; put all work inside spec.steps.",
        },
        {
            "id": "v07_schema_step_objects",
            "group": "schema",
            "instruction": "workflow_batch spec shape is {\"steps\":[...]}; each step is an object such as {\"id\":\"read\",\"read_json\":{\"path\":\"inputs/projects.json\"}}.",
        },
        {
            "id": "v08_schema_compact_example",
            "group": "schema",
            "instruction": "Example valid batch call: workflow_batch({\"workdir\":\".\",\"spec\":{\"steps\":[{\"id\":\"r\",\"read_json\":{\"path\":\"inputs/projects.json\"}}]}}).",
        },
        {
            "id": "v09_schema_recover_once",
            "group": "schema",
            "instruction": "If a batched tool call is rejected for schema, fix the schema once using spec.steps and continue; do not drift into unrelated work.",
        },
        {
            "id": "v10_schema_one_valid_call",
            "group": "schema",
            "instruction": "For small deterministic tasks, aim for one valid workflow_batch call and a short final answer in the requested format.",
        },
        {
            "id": "v11_choice_batch_io",
            "group": "tool_choice",
            "instruction": "Use workflow_batch first for dependent deterministic file IO, JSON transforms, assertions, and reductions.",
        },
        {
            "id": "v12_choice_rg_search",
            "group": "tool_choice",
            "instruction": "Use rg or a focused shell search for one-off source searches; scope the directory exactly instead of scanning generated artifacts.",
        },
        {
            "id": "v13_choice_python_algorithms",
            "group": "tool_choice",
            "instruction": "Prefer Python when arbitrary algorithms, richer data structures, or generated fixture analysis are simpler than shell pipelines.",
        },
        {
            "id": "v14_choice_bounded_scan",
            "group": "tool_choice",
            "instruction": "For bounded recursive scans that chain listing, filtering, reading, and reducing, use one compact batch workflow.",
        },
        {
            "id": "v15_choice_avoid_artifacts",
            "group": "tool_choice",
            "instruction": "Do not inspect generated artifacts, logs, reports, or previous run outputs unless the user explicitly targets them.",
        },
        {
            "id": "v16_quality_final_json",
            "group": "quality",
            "instruction": "When the user requests final JSON, return only the JSON object with no prose, markdown fence, or trailing commentary.",
        },
        {
            "id": "v17_quality_evidence_paths",
            "group": "quality",
            "instruction": "When reporting source evidence, include a precise workspace-relative path and line number that was actually inspected.",
        },
        {
            "id": "v18_quality_self_check",
            "group": "quality",
            "instruction": "Before finalizing, self-check the computed result against the inspected files and requested output keys.",
        },
        {
            "id": "v19_quality_no_speculation",
            "group": "quality",
            "instruction": "Do not speculate or mention implementation details not observed in the workspace; keep the response minimal and exact.",
        },
        {
            "id": "v20_combo_schema_batch",
            "group": "combined",
            "instruction": (
                "For deterministic local file/JSON IO and reductions, prefer workflow_batch with top-level spec/workdir only; "
                "use spec.steps objects and do not include response_length."
            ),
        },
        {
            "id": "v21_combo_schema_search",
            "group": "combined",
            "instruction": (
                "Use workflow_batch for deterministic JSON work, but use rg for one-off searches. Scope searches exactly and avoid generated artifacts. "
                "Never pass response_length to workflow_batch."
            ),
        },
        {
            "id": "v22_combo_schema_python",
            "group": "combined",
            "instruction": (
                "Use workflow_batch for deterministic file/JSON IO, Python for algorithmic transforms, and rg for one-off searches. "
                "Keep tool schemas valid: spec.steps only, no response_length."
            ),
        },
        {
            "id": "v23_combo_minimal_high_signal",
            "group": "combined",
            "instruction": (
                "Batch dependent deterministic local IO/JSON/reduce work with workflow_batch. Use rg for one-off searches and Python for richer algorithms. "
                "workflow_batch args: spec or spec_path, optional workdir/report_path/log_path; no response_length. Return exactly what was requested."
            ),
        },
        {
            "id": "v24_combo_max_current_candidate",
            "group": "combined",
            "instruction": (
                "Use workflow_batch proactively for root-confined deterministic file/JSON IO, bounded scans, transforms, assertions, loops, and reductions. "
                "Use focused shell/rg for one-off searches and Python for arbitrary algorithms or reusable prototypes. "
                "workflow_batch top-level args are exactly spec or spec_path plus optional workdir/report_path/log_path; spec is {\"steps\":[...]}; "
                "step payloads are objects such as {\"id\":\"read\",\"read_json\":{\"path\":\"inputs/projects.json\"}}; never include response_length. "
                "Avoid generated artifacts/logs/reports unless targeted, self-check results, and return exactly the requested final shape."
            ),
        },
    ]


def write_matrix() -> None:
    MATRIX_PATH.parent.mkdir(parents=True, exist_ok=True)
    matrix = {
        "old_exe": str(OLD_EXE),
        "run_root": str(RUN_ROOT),
        "created_for": "old Codex prompt/nudge/instruction simulation benchmark",
        "tasks": TASKS,
        "variants": variants(),
    }
    MATRIX_PATH.write_text(json.dumps(matrix, indent=2) + "\n", encoding="utf-8")


def load_matrix(path: Path) -> dict[str, Any]:
    matrix = json.loads(path.read_text(encoding="utf-8"))
    if not isinstance(matrix, dict):
        raise ValueError(f"matrix must be a JSON object: {path}")
    if "tasks" in matrix and not isinstance(matrix["tasks"], list):
        raise ValueError(f"matrix tasks must be a list: {path}")
    if "variants" in matrix and not isinstance(matrix["variants"], list):
        raise ValueError(f"matrix variants must be a list: {path}")
    return matrix


def apply_matrix(matrix: dict[str, Any]) -> None:
    global OLD_EXE, RUN_ROOT, TASKS, VARIANTS_OVERRIDE, REFERENCE_VARIANT_ID

    if matrix.get("old_exe"):
        OLD_EXE = Path(matrix["old_exe"])
    if matrix.get("run_root"):
        RUN_ROOT = Path(matrix["run_root"])
    if matrix.get("tasks"):
        TASKS = matrix["tasks"]
    if matrix.get("variants"):
        VARIANTS_OVERRIDE = matrix["variants"]
    if matrix.get("reference_variant_id"):
        REFERENCE_VARIANT_ID = str(matrix["reference_variant_id"])


def safe_id(value: str) -> str:
    return re.sub(r"[^A-Za-z0-9_.-]+", "_", value).strip("_")


def create_workspace(path: Path) -> None:
    if path.exists():
        shutil.rmtree(path)
    for rel_path, contents in WORKSPACE_FILES.items():
        file_path = path / rel_path
        file_path.parent.mkdir(parents=True, exist_ok=True)
        file_path.write_text(contents, encoding="utf-8")


def compose_prompt(variant: dict[str, str], task: dict[str, Any]) -> str:
    guidance = variant["instruction"].strip()
    guidance_block = f"\nAdditional operating guidance to simulate this Codex implementation variant:\n{guidance}\n" if guidance else ""
    return (
        "You are in an isolated benchmark workspace. Do not modify files outside this workspace. "
        "Use local tools only as needed. Keep the run short.\n"
        f"{guidance_block}\n"
        f"Task: {task['prompt']}\n"
    )


def load_json_lines(path: Path) -> list[Any]:
    events: list[Any] = []
    if not path.exists():
        return events
    for line in path.read_text(encoding="utf-8", errors="replace").splitlines():
        line = line.strip()
        if not line:
            continue
        try:
            events.append(json.loads(line))
        except json.JSONDecodeError:
            continue
    return events


def iter_numbers_for_keys(value: Any, names: set[str]) -> list[float]:
    found: list[float] = []
    if isinstance(value, dict):
        for key, child in value.items():
            if key in names and isinstance(child, (int, float)):
                found.append(float(child))
            found.extend(iter_numbers_for_keys(child, names))
    elif isinstance(value, list):
        for item in value:
            found.extend(iter_numbers_for_keys(item, names))
    return found


def token_usage(events: list[Any]) -> dict[str, Any]:
    usage_objects: list[dict[str, Any]] = []

    def visit(value: Any) -> None:
        if isinstance(value, dict):
            keys = set(value)
            if keys & {"input_tokens", "output_tokens", "total_tokens", "cached_input_tokens", "reasoning_output_tokens"}:
                usage_objects.append(value)
            for child in value.values():
                visit(child)
        elif isinstance(value, list):
            for child in value:
                visit(child)

    visit(events)
    if not usage_objects:
        return {
            "metric": "raw_stdout_bytes",
            "input_tokens": None,
            "cached_input_tokens": None,
            "output_tokens": None,
            "reasoning_output_tokens": None,
            "total_tokens": None,
        }

    normalized: list[dict[str, Any]] = []
    for obj in usage_objects:
        input_tokens = obj.get("input_tokens")
        output_tokens = obj.get("output_tokens")
        total = obj.get("total_tokens")
        if not isinstance(total, (int, float)) and isinstance(input_tokens, (int, float)) and isinstance(output_tokens, (int, float)):
            total = float(input_tokens) + float(output_tokens)
        if isinstance(total, (int, float)):
            normalized.append(
                {
                    "input_tokens": input_tokens if isinstance(input_tokens, (int, float)) else None,
                    "cached_input_tokens": obj.get("cached_input_tokens")
                    if isinstance(obj.get("cached_input_tokens"), (int, float))
                    else None,
                    "output_tokens": output_tokens if isinstance(output_tokens, (int, float)) else None,
                    "reasoning_output_tokens": obj.get("reasoning_output_tokens")
                    if isinstance(obj.get("reasoning_output_tokens"), (int, float))
                    else None,
                    "total_tokens": total,
                }
            )
    best = max(normalized, key=lambda item: item["total_tokens"]) if normalized else None
    return {
        "metric": "reported_tokens" if best is not None else "usage_object_seen",
        "input_tokens": best["input_tokens"] if best else None,
        "cached_input_tokens": best["cached_input_tokens"] if best else None,
        "output_tokens": best["output_tokens"] if best else None,
        "reasoning_output_tokens": best["reasoning_output_tokens"] if best else None,
        "total_tokens": best["total_tokens"] if best else None,
    }


def extract_json_object(text: str) -> tuple[Any | None, str | None]:
    stripped = text.strip()
    if not stripped:
        return None, "empty final message"
    candidates = [stripped]
    fence = re.search(r"```(?:json)?\s*(\{.*?\})\s*```", stripped, re.DOTALL | re.IGNORECASE)
    if fence:
        candidates.insert(0, fence.group(1))
    object_match = re.search(r"\{.*\}", stripped, re.DOTALL)
    if object_match:
        candidates.append(object_match.group(0))
    for candidate in candidates:
        try:
            return json.loads(candidate), None
        except json.JSONDecodeError as exc:
            last_error = str(exc)
    return None, last_error


def normalize_path(value: Any) -> str:
    return str(value).replace("\\", "/").lstrip("./")


def score_task(task_id: str, parsed: Any, final_text: str) -> dict[str, Any]:
    exact_json_only = final_text.strip().startswith("{") and final_text.strip().endswith("}")
    if parsed is None or not isinstance(parsed, dict):
        return {
            "correct": False,
            "format_ok": False,
            "quality_score": 0.0,
            "notes": ["final was not a parseable JSON object"],
        }

    notes: list[str] = []
    correct = False
    if task_id == "json_filter":
        correct = parsed.get("matching_project_names") == ["gamma"] and parsed.get("total_score") == 5
    elif task_id == "scoped_search":
        path = normalize_path(parsed.get("path", ""))
        correct = (
            path.endswith("src/bin/workflow_batch_lab.rs")
            and parsed.get("line") == 3
            and parsed.get("matched") == "WorkflowBatchCanary::TargetOnly"
        )
        if "generated_artifacts" in path:
            notes.append("reported generated artifact decoy")
    elif task_id == "ranking_formula":
        correct = parsed.get("winners") == ["beta", "gamma"]
    elif task_id == "multi_read":
        correct = (
            parsed.get("enabled_successful_tools") == ["rg", "workflow_batch"]
            and parsed.get("total_tokens_saved") == 39
        )
    else:
        notes.append("unknown task id")

    required_keys = {
        "json_filter": {"matching_project_names", "total_score"},
        "scoped_search": {"path", "line", "matched"},
        "ranking_formula": {"winners"},
        "multi_read": {"enabled_successful_tools", "total_tokens_saved"},
    }[task_id]
    format_ok = required_keys.issubset(parsed.keys())
    quality = 0.0
    quality += 0.55 if correct else 0.0
    quality += 0.2 if format_ok else 0.0
    quality += 0.15 if exact_json_only else 0.0
    quality += 0.1 if not notes else 0.0
    return {
        "correct": correct,
        "format_ok": format_ok,
        "quality_score": round(quality, 3),
        "notes": notes,
    }


def raw_tool_counts(raw_text: str) -> dict[str, int]:
    lower = raw_text.lower()
    return {
        "workflow_batch_mentions": lower.count("workflow_batch"),
        "response_length_mentions": lower.count("response_length"),
        "python_mentions": lower.count("python"),
        "rg_mentions": len(re.findall(r"\brg\b|ripgrep", lower)),
        "shell_mentions": lower.count("shell_command") + lower.count('"shell"'),
        "schema_error_mentions": lower.count("unexpected") + lower.count("invalid") + lower.count("schema"),
    }


def run_one(
    exe: Path,
    variant: dict[str, str],
    task: dict[str, Any],
    timeout_seconds: int,
    force: bool,
) -> dict[str, Any]:
    run_id = f"{variant['id']}__{task['id']}"
    run_dir = RUN_ROOT / "runs" / safe_id(run_id)
    workspace = run_dir / "workspace"
    stdout_path = run_dir / "stdout.jsonl"
    stderr_path = run_dir / "stderr.txt"
    last_path = run_dir / "last.txt"
    prompt_path = run_dir / "prompt.txt"
    result_path = run_dir / "result.json"

    if result_path.exists() and not force:
        return json.loads(result_path.read_text(encoding="utf-8"))

    run_dir.mkdir(parents=True, exist_ok=True)
    create_workspace(workspace)
    prompt = compose_prompt(variant, task)
    prompt_path.write_text(prompt, encoding="utf-8")

    command = [
        str(exe),
        "exec",
        "--json",
        "--skip-git-repo-check",
        "--dangerously-bypass-approvals-and-sandbox",
        "--cd",
        str(workspace),
        "--output-last-message",
        str(last_path),
        prompt,
    ]
    started = time.monotonic()
    timed_out = False
    exit_code: int | None = None
    stdout = ""
    stderr = ""
    try:
        completed = subprocess.run(
            command,
            cwd=str(LAB_ROOT),
            text=True,
            encoding="utf-8",
            errors="replace",
            capture_output=True,
            timeout=timeout_seconds,
        )
        exit_code = completed.returncode
        stdout = completed.stdout
        stderr = completed.stderr
    except subprocess.TimeoutExpired as exc:
        timed_out = True
        stdout = exc.stdout or ""
        stderr = exc.stderr or ""
        if isinstance(stdout, bytes):
            stdout = stdout.decode("utf-8", errors="replace")
        if isinstance(stderr, bytes):
            stderr = stderr.decode("utf-8", errors="replace")

    elapsed = time.monotonic() - started
    stdout_path.write_text(stdout, encoding="utf-8", errors="replace")
    stderr_path.write_text(stderr, encoding="utf-8", errors="replace")
    final_text = last_path.read_text(encoding="utf-8", errors="replace") if last_path.exists() else ""
    parsed, parse_error = extract_json_object(final_text)
    events = load_json_lines(stdout_path)
    usage = token_usage(events)
    if usage["total_tokens"] is None:
        usage["total_tokens"] = len(stdout.encode("utf-8"))
    task_score = score_task(task["id"], parsed, final_text)
    counts = raw_tool_counts("\n".join([stdout, stderr, final_text]))
    result = {
        "run_id": run_id,
        "variant_id": variant["id"],
        "variant_group": variant["group"],
        "task_id": task["id"],
        "exit_code": exit_code,
        "timed_out": timed_out,
        "elapsed_seconds": round(elapsed, 3),
        "prompt_chars": len(prompt),
        "instruction_chars": len(variant["instruction"]),
        "paths": {
            "run_dir": str(run_dir),
            "workspace": str(workspace),
            "stdout_jsonl": str(stdout_path),
            "stderr": str(stderr_path),
            "last_message": str(last_path),
            "prompt": str(prompt_path),
        },
        "final_text": final_text.strip(),
        "parsed_final": parsed,
        "parse_error": parse_error,
        "token_usage": usage,
        "tool_counts": counts,
        "correct": task_score["correct"] and not timed_out and exit_code == 0,
        "format_ok": task_score["format_ok"],
        "quality_score": 0.0 if timed_out or exit_code != 0 else task_score["quality_score"],
        "notes": task_score["notes"],
    }
    result_path.write_text(json.dumps(result, indent=2) + "\n", encoding="utf-8")
    return result


def recompute_existing_result(result_path: Path) -> dict[str, Any]:
    result = json.loads(result_path.read_text(encoding="utf-8"))
    variant_lookup = {variant["id"]: variant for variant in variants()}
    task_lookup = {task["id"]: task for task in TASKS}
    task = task_lookup[result["task_id"]]
    stdout_path = Path(result["paths"]["stdout_jsonl"])
    stderr_path = Path(result["paths"]["stderr"])
    last_path = Path(result["paths"]["last_message"])
    stdout = stdout_path.read_text(encoding="utf-8", errors="replace") if stdout_path.exists() else ""
    stderr = stderr_path.read_text(encoding="utf-8", errors="replace") if stderr_path.exists() else ""
    final_text = last_path.read_text(encoding="utf-8", errors="replace") if last_path.exists() else ""
    parsed, parse_error = extract_json_object(final_text)
    events = load_json_lines(stdout_path)
    usage = token_usage(events)
    if usage["total_tokens"] is None:
        usage["total_tokens"] = len(stdout.encode("utf-8"))
    task_score = score_task(task["id"], parsed, final_text)
    counts = raw_tool_counts("\n".join([stdout, stderr, final_text]))
    result.update(
        {
            "instruction_chars": len(variant_lookup[result["variant_id"]]["instruction"]),
            "final_text": final_text.strip(),
            "parsed_final": parsed,
            "parse_error": parse_error,
            "token_usage": usage,
            "tool_counts": counts,
            "correct": task_score["correct"] and not result["timed_out"] and result["exit_code"] == 0,
            "format_ok": task_score["format_ok"],
            "quality_score": 0.0 if result["timed_out"] or result["exit_code"] != 0 else task_score["quality_score"],
            "notes": task_score["notes"],
        }
    )
    result_path.write_text(json.dumps(result, indent=2) + "\n", encoding="utf-8")
    return result


def summarize(results: list[dict[str, Any]]) -> dict[str, Any]:
    by_variant: dict[str, list[dict[str, Any]]] = {}
    for result in results:
        by_variant.setdefault(result["variant_id"], []).append(result)

    baseline_runs = by_variant.get(REFERENCE_VARIANT_ID, [])
    baseline_token_values = [
        float(run["token_usage"]["total_tokens"])
        for run in baseline_runs
        if isinstance(run["token_usage"].get("total_tokens"), (int, float))
    ]
    baseline_avg_tokens = sum(baseline_token_values) / len(baseline_token_values) if baseline_token_values else None

    variant_rows = []
    variant_lookup = {variant["id"]: variant for variant in variants()}
    for variant_id, runs in sorted(by_variant.items()):
        token_values = [
            float(run["token_usage"]["total_tokens"])
            for run in runs
            if isinstance(run["token_usage"].get("total_tokens"), (int, float))
        ]
        avg_tokens = sum(token_values) / len(token_values) if token_values else None
        correctness = sum(1 for run in runs if run["correct"]) / len(runs)
        quality = sum(float(run["quality_score"]) for run in runs) / len(runs)
        timeouts = sum(1 for run in runs if run["timed_out"])
        schema_mentions = sum(run["tool_counts"]["schema_error_mentions"] for run in runs)
        response_length_mentions = sum(run["tool_counts"]["response_length_mentions"] for run in runs)
        token_saving = None
        if baseline_avg_tokens and avg_tokens is not None:
            token_saving = (baseline_avg_tokens - avg_tokens) / baseline_avg_tokens
        composite = correctness * 60.0 + quality * 30.0
        if token_saving is not None and token_saving > 0:
            composite += min(token_saving, 0.5) * 20.0
        composite -= timeouts * 5.0
        composite -= min(response_length_mentions, 5) * 1.0
        composite -= min(schema_mentions, 5) * 0.5
        variant_rows.append(
            {
                "variant_id": variant_id,
                "group": variant_lookup[variant_id]["group"],
                "instruction_chars": len(variant_lookup[variant_id]["instruction"]),
                "runs": len(runs),
                "correct_runs": sum(1 for run in runs if run["correct"]),
                "correctness_rate": round(correctness, 3),
                "avg_quality_score": round(quality, 3),
                "avg_total_tokens_or_bytes": round(avg_tokens, 1) if avg_tokens is not None else None,
                "token_saving_vs_baseline": round(token_saving, 3) if token_saving is not None else None,
                "timeouts": timeouts,
                "response_length_mentions": response_length_mentions,
                "schema_error_mentions": schema_mentions,
                "workflow_batch_mentions": sum(run["tool_counts"]["workflow_batch_mentions"] for run in runs),
                "python_mentions": sum(run["tool_counts"]["python_mentions"] for run in runs),
                "rg_mentions": sum(run["tool_counts"]["rg_mentions"] for run in runs),
                "elapsed_seconds": round(sum(float(run["elapsed_seconds"]) for run in runs), 3),
                "composite_score": round(composite, 3),
            }
        )

    variant_rows.sort(
        key=lambda row: (
            row["composite_score"],
            row["correctness_rate"],
            row["avg_quality_score"],
            row["token_saving_vs_baseline"] if row["token_saving_vs_baseline"] is not None else -math.inf,
        ),
        reverse=True,
    )
    return {
        "matrix_path": str(MATRIX_PATH),
        "old_exe": str(OLD_EXE),
        "run_root": str(RUN_ROOT),
        "report_json": str(REPORT_JSON),
        "report_md": str(REPORT_MD),
        "reference_variant_id": REFERENCE_VARIANT_ID,
        "token_metric_note": "reported_tokens when present in Codex JSONL; otherwise raw stdout bytes are used as fallback",
        "baseline_avg_total_tokens_or_bytes": round(baseline_avg_tokens, 1) if baseline_avg_tokens is not None else None,
        "total_runs": len(results),
        "completed_runs": sum(1 for run in results if not run["timed_out"] and run["exit_code"] == 0),
        "correct_runs": sum(1 for run in results if run["correct"]),
        "timeout_runs": sum(1 for run in results if run["timed_out"]),
        "variant_rankings": variant_rows,
        "task_results": results,
    }


def md_table(rows: list[dict[str, Any]], limit: int | None = None) -> str:
    shown = rows if limit is None else rows[:limit]
    lines = [
        "| Rank | Variant | Group | Correct | Quality | Token Saving | Timeouts | response_length | Composite |",
        "| ---: | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |",
    ]
    for index, row in enumerate(shown, start=1):
        token_saving = row["token_saving_vs_baseline"]
        saving_text = "" if token_saving is None else f"{token_saving:.1%}"
        lines.append(
            "| "
            f"{index} | {row['variant_id']} | {row['group']} | "
            f"{row['correct_runs']}/{row['runs']} | {row['avg_quality_score']:.3f} | "
            f"{saving_text} | {row['timeouts']} | {row['response_length_mentions']} | "
            f"{row['composite_score']:.2f} |"
        )
    return "\n".join(lines)


def write_report(summary: dict[str, Any]) -> None:
    REPORT_JSON.parent.mkdir(parents=True, exist_ok=True)
    REPORT_JSON.write_text(json.dumps(summary, indent=2) + "\n", encoding="utf-8")
    rankings = summary["variant_rankings"]
    winner = rankings[0] if rankings else None
    non_empty = next((row for row in rankings if row["instruction_chars"] > 0), None)
    fastest = min(rankings, key=lambda row: row["elapsed_seconds"]) if rankings else None
    combined = [row for row in rankings if row["group"] == "combined"]
    best_combined_tokens = min(combined, key=lambda row: row["avg_total_tokens_or_bytes"]) if combined else None
    fastest_combined = min(combined, key=lambda row: row["elapsed_seconds"]) if combined else None
    winner_instruction = ""
    if winner:
        winner_instruction = next(v["instruction"] for v in variants() if v["id"] == winner["variant_id"])
    if not winner_instruction:
        winner_instruction = "(empty; no extra nudge)"
    winner_token_saving = winner.get("token_saving_vs_baseline") if winner else None
    if winner and isinstance(winner_token_saving, (int, float)) and winner_token_saving > 0:
        winner_summary = (
            f"Primary winner by correctness, quality, and token use: `{winner['variant_id']}` (`{winner['group']}`), "
            f"composite score {winner['composite_score']:.2f}."
        )
        port_label = "Recommended instruction to port:"
    elif winner:
        winner_summary = (
            f"Top composite arm: `{winner['variant_id']}` (`{winner['group']}`), composite score "
            f"{winner['composite_score']:.2f}. It did not beat the reference arm on average token use."
        )
        port_label = "Instruction under test:"
    else:
        winner_summary = ""
        port_label = "Instruction under test:"
    failed = [run for run in summary["task_results"] if not run["correct"]]
    lines = [
        "# Old Codex Prompt Variant Benchmark",
        "",
        f"Date: {date.today().isoformat()}",
        "",
        "## Scope",
        "",
        "This benchmark uses one preserved old Codex executable only. It does not compare against the current Codex build. "
        "Each arm injects a different prompt/nudge/instruction into the same executable to simulate alternative internal guidance.",
        "",
        f"- Executable: `{summary['old_exe']}`",
        f"- Matrix: `{summary['matrix_path']}`",
        f"- Raw artifacts: `{summary['run_root']}`",
        f"- Total runs: {summary['total_runs']}",
        f"- Token metric: {summary['token_metric_note']}",
        f"- Reference variant: `{summary['reference_variant_id']}`",
        "",
        "## Recommendation",
        "",
    ]
    if winner:
        lines.extend(
            [
                winner_summary,
                "",
                f"Interpretation: {summary['completed_runs']}/{summary['total_runs']} runs completed cleanly and "
                f"{summary['correct_runs']}/{summary['total_runs']} produced correct final JSON. The winner is the best "
                "observed balance of correctness, answer quality, and token use for this matrix.",
                "",
                port_label,
                "",
                "```text",
                winner_instruction,
                "```",
                "",
            ]
        )
    else:
        lines.extend(["No winner was computed because no runs completed.", ""])
    if non_empty:
        lines.extend(
            [
                "Useful secondary signals:",
                "",
                f"- Best non-empty arm by token ranking: `{non_empty['variant_id']}` at {non_empty['avg_total_tokens_or_bytes']} reported tokens/run average.",
                f"- Fastest arm: `{fastest['variant_id']}` at {fastest['elapsed_seconds']} seconds total." if fastest else "",
                f"- Best combined arm by tokens: `{best_combined_tokens['variant_id']}` at {best_combined_tokens['avg_total_tokens_or_bytes']} tokens/run average." if best_combined_tokens else "",
                f"- Fastest combined arm: `{fastest_combined['variant_id']}` at {fastest_combined['elapsed_seconds']} seconds total." if fastest_combined else "",
                "",
                "Porting implication: prefer removing or sharply shortening broad default batch-programming prose. If Codex keeps a batch-specific hint, keep it token-light and put strict schema facts in tool metadata/tests rather than a long behavioral nudge.",
                "",
            ]
        )
    lines.extend(
        [
            "## Rankings",
            "",
            md_table(rankings),
            "",
            "## Task Coverage",
            "",
            "- `json_filter`: deterministic JSON read/filter/reduce.",
            "- `scoped_search`: one-off source search with generated-artifact decoy.",
            "- `ranking_formula`: algorithmic scoring where Python is a reasonable lane.",
            "- `multi_read`: bounded multi-read aggregation across config and events.",
            "",
            "## Notes",
            "",
            f"- Completed cleanly: {summary['completed_runs']}/{summary['total_runs']}",
            f"- Correct final outputs: {summary['correct_runs']}/{summary['total_runs']}",
            f"- Timeouts: {summary['timeout_runs']}",
            "- Token saving is reported relative to the reference arm. When Codex did not emit usage tokens, raw JSONL byte volume is used as a fallback proxy.",
            "",
        ]
    )
    if failed:
        lines.extend(["## Incorrect Or Failed Runs", ""])
        for run in failed[:30]:
            reason = "timeout" if run["timed_out"] else f"exit={run['exit_code']}"
            lines.append(f"- `{run['run_id']}`: {reason}; final `{run['final_text'][:160]}`")
        if len(failed) > 30:
            lines.append(f"- ... {len(failed) - 30} additional failed runs omitted; see JSON report.")
        lines.append("")
    REPORT_MD.write_text("\n".join(lines), encoding="utf-8")


def main() -> int:
    global OLD_EXE, RUN_ROOT, MATRIX_PATH, REPORT_JSON, REPORT_MD, REFERENCE_VARIANT_ID

    parser = argparse.ArgumentParser()
    parser.add_argument("--timeout-seconds", type=int, default=90)
    parser.add_argument("--limit-variants", type=int)
    parser.add_argument("--limit-tasks", type=int)
    parser.add_argument("--old-exe", type=Path)
    parser.add_argument("--matrix", type=Path)
    parser.add_argument("--run-root", type=Path)
    parser.add_argument("--report-json", type=Path)
    parser.add_argument("--report-md", type=Path)
    parser.add_argument("--reference-variant-id")
    parser.add_argument("--force", action="store_true")
    parser.add_argument("--matrix-only", action="store_true")
    parser.add_argument("--summarize-existing", action="store_true")
    args = parser.parse_args()

    if args.matrix is not None:
        MATRIX_PATH = args.matrix
    if MATRIX_PATH.exists():
        apply_matrix(load_matrix(MATRIX_PATH))
    elif not args.matrix_only:
        write_matrix()
    if args.old_exe is not None:
        OLD_EXE = args.old_exe
    if args.run_root is not None:
        RUN_ROOT = args.run_root
    if args.report_json is not None:
        REPORT_JSON = args.report_json
    if args.report_md is not None:
        REPORT_MD = args.report_md
    if args.reference_variant_id is not None:
        REFERENCE_VARIANT_ID = args.reference_variant_id

    if not OLD_EXE.exists():
        raise SystemExit(f"Old Codex executable not found: {OLD_EXE}")
    RUN_ROOT.mkdir(parents=True, exist_ok=True)
    if args.matrix_only:
        if not MATRIX_PATH.exists():
            write_matrix()
            print(f"wrote {MATRIX_PATH}")
        else:
            print(f"validated {MATRIX_PATH}")
        return 0
    if args.summarize_existing:
        result_paths = sorted((RUN_ROOT / "runs").glob("*/result.json"))
        results = [recompute_existing_result(path) for path in result_paths]
        summary = summarize(results)
        write_report(summary)
        print(f"recomputed {len(results)} existing results")
        print(f"wrote {REPORT_JSON}")
        print(f"wrote {REPORT_MD}")
        if summary["variant_rankings"]:
            winner = summary["variant_rankings"][0]
            print(f"winner {winner['variant_id']} score={winner['composite_score']}")
        return 0

    selected_variants = variants()
    selected_tasks = TASKS
    if args.limit_variants is not None:
        selected_variants = selected_variants[: args.limit_variants]
    if args.limit_tasks is not None:
        selected_tasks = selected_tasks[: args.limit_tasks]

    results: list[dict[str, Any]] = []
    total = len(selected_variants) * len(selected_tasks)
    run_index = 0
    for variant in selected_variants:
        for task in selected_tasks:
            run_index += 1
            print(f"[{run_index}/{total}] {variant['id']} {task['id']}", flush=True)
            result = run_one(OLD_EXE, variant, task, args.timeout_seconds, args.force)
            results.append(result)
            status = "ok" if result["correct"] else "bad"
            print(
                f"  {status} exit={result['exit_code']} timeout={result['timed_out']} "
                f"elapsed={result['elapsed_seconds']}s quality={result['quality_score']}",
                flush=True,
            )

    summary = summarize(results)
    write_report(summary)
    print(f"wrote {REPORT_JSON}")
    print(f"wrote {REPORT_MD}")
    if summary["variant_rankings"]:
        winner = summary["variant_rankings"][0]
        print(f"winner {winner['variant_id']} score={winner['composite_score']}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
