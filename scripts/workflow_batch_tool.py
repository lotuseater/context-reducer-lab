#!/usr/bin/env python3
"""Prototype workflow/batch tool for deterministic dependent tool chains.

The prototype intentionally keeps the DSL small and JSON-only:
- `run` executes an argv command with templated args.
- `set` updates workflow variables from safe expression objects.
- `if` gates a step or a nested block.
- `while` repeats a nested block with `max_iterations`.

It writes verbose JSONL evidence to a log file and returns a compact summary
that is small enough to feed back to a model in one response.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import os
import re
import subprocess
import sys
import time
from dataclasses import dataclass, field
from pathlib import Path
from typing import Any


TEMPLATE_RE = re.compile(r"\$\{([^}]+)\}")


class WorkflowError(Exception):
    pass


@dataclass
class StepRecord:
    id: str
    status: str
    elapsed_ms: int = 0
    rc: int | None = None
    stdout_digest: str | None = None
    stdout_preview: str | None = None
    stderr_preview: str | None = None
    note: str | None = None
    iteration: int | None = None


@dataclass
class Context:
    spec_path: Path
    log_path: Path
    root: Path
    vars: dict[str, Any] = field(default_factory=dict)
    steps: dict[str, dict[str, Any]] = field(default_factory=dict)
    records: list[StepRecord] = field(default_factory=list)
    failed: bool = False

    def log(self, event: dict[str, Any]) -> None:
        event = {"ts": time.time(), **event}
        with self.log_path.open("a", encoding="utf-8") as f:
            f.write(json.dumps(event, sort_keys=True) + "\n")


def compact_text(text: str, limit: int = 180) -> tuple[str, str | None]:
    normalized = "\n".join(line.rstrip() for line in text.splitlines()).strip()
    digest = hashlib.sha1(normalized.encode("utf-8")).hexdigest() if normalized else ""
    if len(normalized) <= limit:
        return digest, normalized or None
    return digest, normalized[:limit] + "...[truncated]"


def resolve_ref(ctx: Context, ref: str) -> Any:
    parts = ref.split(".")
    if not parts:
        raise WorkflowError("empty ref")
    if parts[0] == "vars":
        current: Any = ctx.vars
        parts = parts[1:]
    elif parts[0] == "steps":
        current = ctx.steps
        parts = parts[1:]
    else:
        raise WorkflowError(f"unknown ref root `{parts[0]}`")
    for part in parts:
        if isinstance(current, dict) and part in current:
            current = current[part]
        else:
            raise WorkflowError(f"missing ref `{ref}` at `{part}`")
    return current


def with_temp_vars(ctx: Context, updates: dict[str, Any], thunk: Any) -> Any:
    previous = {key: (key in ctx.vars, ctx.vars.get(key)) for key in updates}
    ctx.vars.update(updates)
    try:
        return thunk()
    finally:
        for key, (had_value, value) in previous.items():
            if had_value:
                ctx.vars[key] = value
            else:
                ctx.vars.pop(key, None)


def eval_expr(ctx: Context, expr: Any) -> Any:
    if isinstance(expr, (int, float, bool)) or expr is None:
        return expr
    if isinstance(expr, str):
        return render_template(ctx, expr)
    if isinstance(expr, list):
        return [eval_expr(ctx, item) for item in expr]
    if not isinstance(expr, dict):
        raise WorkflowError(f"unsupported expression: {expr!r}")

    if "literal" in expr:
        return expr["literal"]
    if "ref" in expr:
        return resolve_ref(ctx, str(expr["ref"]))
    if "lines" in expr:
        return str(eval_expr(ctx, expr["lines"])).splitlines()
    if "strip" in expr:
        return str(eval_expr(ctx, expr["strip"])).strip()
    if "len" in expr:
        return len(eval_expr(ctx, expr["len"]))
    if "range" in expr:
        values = [int(eval_expr(ctx, item)) for item in expr["range"]]
        return list(range(*values))
    if "join" in expr:
        spec = expr["join"]
        items = eval_expr(ctx, spec["items"])
        sep = str(eval_expr(ctx, spec.get("sep", "")))
        return sep.join(str(item) for item in items)
    if "map" in expr:
        spec = expr["map"]
        var = str(spec.get("as", "item"))
        return [
            with_temp_vars(ctx, {var: item}, lambda: eval_expr(ctx, spec["expr"]))
            for item in eval_expr(ctx, spec["items"])
        ]
    if "filter" in expr:
        spec = expr["filter"]
        var = str(spec.get("as", "item"))
        return [
            item
            for item in eval_expr(ctx, spec["items"])
            if with_temp_vars(ctx, {var: item}, lambda: bool(eval_expr(ctx, spec["if"])))
        ]
    if "reduce" in expr:
        spec = expr["reduce"]
        acc_var = str(spec.get("acc", "acc"))
        item_var = str(spec.get("as", "item"))
        acc = eval_expr(ctx, spec["initial"])
        for item in eval_expr(ctx, spec["items"]):
            acc = with_temp_vars(
                ctx,
                {acc_var: acc, item_var: item},
                lambda: eval_expr(ctx, spec["expr"]),
            )
        return acc
    if "not" in expr:
        return not bool(eval_expr(ctx, expr["not"]))
    if "and" in expr:
        return all(bool(eval_expr(ctx, item)) for item in expr["and"])
    if "or" in expr:
        return any(bool(eval_expr(ctx, item)) for item in expr["or"])
    if "contains" in expr:
        haystack, needle = [eval_expr(ctx, item) for item in expr["contains"]]
        return str(needle) in str(haystack)

    for op, fn in {
        "eq": lambda a, b: a == b,
        "ne": lambda a, b: a != b,
        "lt": lambda a, b: a < b,
        "lte": lambda a, b: a <= b,
        "gt": lambda a, b: a > b,
        "gte": lambda a, b: a >= b,
        "add": lambda a, b: a + b,
        "sub": lambda a, b: a - b,
    }.items():
        if op in expr:
            a, b = [eval_expr(ctx, item) for item in expr[op]]
            return fn(a, b)

    raise WorkflowError(f"unknown expression operator: {expr!r}")


def render_template(ctx: Context, value: str) -> str:
    def replace(match: re.Match[str]) -> str:
        return str(resolve_ref(ctx, match.group(1)))

    return TEMPLATE_RE.sub(replace, value)


def render_value(ctx: Context, value: Any) -> Any:
    if isinstance(value, str):
        return render_template(ctx, value)
    if isinstance(value, list):
        return [render_value(ctx, item) for item in value]
    if isinstance(value, dict):
        return {key: render_value(ctx, item) for key, item in value.items()}
    return value


def should_run(ctx: Context, step: dict[str, Any]) -> bool:
    condition = step.get("if")
    return True if condition is None else bool(eval_expr(ctx, condition))


def run_command(ctx: Context, step_id: str, step: dict[str, Any], iteration: int | None) -> None:
    argv = step.get("run")
    if not isinstance(argv, list) or not argv:
        raise WorkflowError(f"`{step_id}` run step requires a non-empty argv list")
    argv = [str(item) for item in render_value(ctx, argv)]
    cwd = Path(render_template(ctx, step.get("cwd", str(ctx.root))))
    timeout = float(step.get("timeout_sec", 30))
    fail_on_nonzero = bool(step.get("fail_on_nonzero", True))
    started = time.perf_counter()
    ctx.log({"event": "run_start", "id": step_id, "argv": argv, "cwd": str(cwd), "iteration": iteration})
    completed = subprocess.run(
        argv,
        cwd=str(cwd),
        text=True,
        capture_output=True,
        timeout=timeout,
        check=False,
    )
    elapsed_ms = int((time.perf_counter() - started) * 1000)
    stdout_digest, stdout_preview = compact_text(completed.stdout)
    _stderr_digest, stderr_preview = compact_text(completed.stderr)
    status = "ok" if completed.returncode == 0 else "failed"
    ctx.steps[step_id] = {
        "status": status,
        "rc": completed.returncode,
        "stdout": completed.stdout.strip(),
        "stderr": completed.stderr.strip(),
        "elapsed_ms": elapsed_ms,
    }
    ctx.log(
        {
            "event": "run_done",
            "id": step_id,
            "rc": completed.returncode,
            "elapsed_ms": elapsed_ms,
            "stdout": completed.stdout,
            "stderr": completed.stderr,
            "iteration": iteration,
        }
    )
    ctx.records.append(
        StepRecord(
            id=step_id,
            status=status,
            elapsed_ms=elapsed_ms,
            rc=completed.returncode,
            stdout_digest=stdout_digest or None,
            stdout_preview=stdout_preview,
            stderr_preview=stderr_preview,
            iteration=iteration,
        )
    )
    if completed.returncode != 0 and fail_on_nonzero:
        ctx.failed = True
        raise WorkflowError(f"`{step_id}` exited with {completed.returncode}")


def set_vars(ctx: Context, step_id: str, values: dict[str, Any], iteration: int | None) -> None:
    changed: dict[str, Any] = {}
    for key, value in values.items():
        changed[key] = eval_expr(ctx, value)
        ctx.vars[key] = changed[key]
    ctx.steps[step_id] = {"status": "ok", "changed": changed}
    ctx.log({"event": "set", "id": step_id, "changed": changed, "iteration": iteration})
    ctx.records.append(StepRecord(id=step_id, status="ok", note=f"set {sorted(changed)}", iteration=iteration))


def for_each(ctx: Context, step_id: str, step: dict[str, Any], iteration: int | None) -> None:
    items = list(eval_expr(ctx, step["for_each"]))
    item_var = str(step.get("as", "item"))
    index_var = str(step.get("index_as", "index"))
    body = step.get("steps", [])
    ctx.log({"event": "for_each_start", "id": step_id, "items": items, "iteration": iteration})
    for index, item in enumerate(items):
        with_temp_vars(
            ctx,
            {item_var: item, index_var: index},
            lambda index=index: execute_steps(ctx, body, prefix=f"{step_id}[{index}].", iteration=index),
        )
    ctx.steps[step_id] = {"status": "ok", "items": len(items)}
    ctx.records.append(StepRecord(id=step_id, status="ok", note=f"items={len(items)}", iteration=iteration))
    ctx.log({"event": "for_each_done", "id": step_id, "items": len(items), "iteration": iteration})


def execute_steps(ctx: Context, steps: list[dict[str, Any]], prefix: str = "", iteration: int | None = None) -> None:
    for index, step in enumerate(steps, 1):
        raw_id = str(step.get("id", f"step_{index}"))
        step_id = f"{prefix}{raw_id}"
        if "then" in step or "else" in step:
            branch_is_then = should_run(ctx, step)
            branch_steps = step.get("then", []) if branch_is_then else step.get("else", [])
            execute_steps(ctx, branch_steps, prefix=f"{step_id}.", iteration=iteration)
            ctx.steps[step_id] = {
                "status": "ok",
                "branch": "then" if branch_is_then else "else",
            }
            ctx.records.append(StepRecord(id=step_id, status="ok", note=ctx.steps[step_id]["branch"]))
            continue
        if not should_run(ctx, step):
            ctx.steps[step_id] = {"status": "skipped"}
            ctx.records.append(StepRecord(id=step_id, status="skipped", iteration=iteration))
            ctx.log({"event": "skipped", "id": step_id, "iteration": iteration})
            continue
        if "set" in step:
            set_vars(ctx, step_id, step["set"], iteration)
        elif "run" in step:
            run_command(ctx, step_id, step, iteration)
        elif "for_each" in step:
            for_each(ctx, step_id, step, iteration)
        elif "while" in step:
            max_iterations = int(step.get("max_iterations", 10))
            body = step.get("steps", [])
            count = 0
            while bool(eval_expr(ctx, step["while"])):
                if count >= max_iterations:
                    ctx.failed = True
                    raise WorkflowError(f"`{step_id}` exceeded max_iterations={max_iterations}")
                count += 1
                ctx.log({"event": "loop_iteration", "id": step_id, "iteration": count})
                execute_steps(ctx, body, prefix=f"{step_id}[{count}].", iteration=count)
            ctx.steps[step_id] = {"status": "ok", "iterations": count}
            ctx.records.append(StepRecord(id=step_id, status="ok", note=f"iterations={count}"))
        else:
            raise WorkflowError(f"`{step_id}` has no supported action")


def run_workflow(spec_path: Path, report_path: Path, log_path: Path) -> dict[str, Any]:
    spec = json.loads(spec_path.read_text(encoding="utf-8"))
    log_path.parent.mkdir(parents=True, exist_ok=True)
    report_path.parent.mkdir(parents=True, exist_ok=True)
    if log_path.exists():
        log_path.unlink()
    ctx = Context(
        spec_path=spec_path,
        log_path=log_path,
        root=spec_path.parent.parent.resolve(),
        vars=dict(spec.get("vars", {})),
    )
    ctx.log({"event": "workflow_start", "name": spec.get("name"), "spec": str(spec_path)})
    try:
        execute_steps(ctx, spec.get("steps", []))
    except Exception as exc:
        ctx.failed = True
        ctx.log({"event": "workflow_error", "error": str(exc)})
    summary = {
        "name": spec.get("name"),
        "status": "failed" if ctx.failed else "ok",
        "spec": str(spec_path),
        "log": str(log_path),
        "vars": ctx.vars,
        "steps_total": len(ctx.records),
        "steps_failed": sum(1 for item in ctx.records if item.status == "failed"),
        "steps_skipped": sum(1 for item in ctx.records if item.status == "skipped"),
        "steps": [item.__dict__ for item in ctx.records],
    }
    report_path.write_text(json.dumps(summary, indent=2) + "\n", encoding="utf-8")
    print(json.dumps(summary, indent=2))
    return summary


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(description="Run a tiny declarative workflow batch canary.")
    parser.add_argument("--spec", type=Path, required=True)
    parser.add_argument("--report", type=Path, required=True)
    parser.add_argument("--log", type=Path, required=True)
    args = parser.parse_args(argv)
    summary = run_workflow(args.spec, args.report, args.log)
    return 1 if summary["status"] != "ok" else 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
