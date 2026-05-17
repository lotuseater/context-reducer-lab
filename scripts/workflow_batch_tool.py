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
import shutil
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
    if "split" in expr:
        haystack, sep = [eval_expr(ctx, item) for item in expr["split"]]
        return str(haystack).split(str(sep)) if str(sep) else list(str(haystack))
    if "sort" in expr:
        return sorted(eval_expr(ctx, expr["sort"]), key=str)
    if "unique" in expr:
        seen: set[str] = set()
        out: list[Any] = []
        for item in eval_expr(ctx, expr["unique"]):
            key = str(item)
            if key not in seen:
                seen.add(key)
                out.append(item)
        return out
    if "take" in expr:
        items, count = [eval_expr(ctx, item) for item in expr["take"]]
        return list(items)[: max(0, int(count))]
    if "get" in expr:
        spec = expr["get"]
        container = eval_expr(ctx, spec["from"])
        key = eval_expr(ctx, spec["key"])
        default = eval_expr(ctx, spec["default"]) if "default" in spec else None
        try:
            return container[int(key)] if isinstance(container, list) else container[str(key)]
        except (IndexError, KeyError, TypeError, ValueError):
            return default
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
    if "all_of" in expr:
        return eval_quantifier(ctx, expr["all_of"], "all")
    if "any_of" in expr:
        return eval_quantifier(ctx, expr["any_of"], "any")
    if "none_of" in expr:
        return eval_quantifier(ctx, expr["none_of"], "none")
    if "count_if" in expr:
        spec = expr["count_if"]
        var = str(spec.get("as", "item"))
        return sum(1 for item in eval_items(ctx, spec, "count_if") if eval_predicate(ctx, var, item, spec["if"]))
    if "find_if" in expr:
        spec = expr["find_if"]
        var = str(spec.get("as", "item"))
        for item in eval_items(ctx, spec, "find_if"):
            if eval_predicate(ctx, var, item, spec["if"]):
                return item
        return None
    if "partition" in expr:
        spec = expr["partition"]
        var = str(spec.get("as", "item"))
        matched: list[Any] = []
        rest: list[Any] = []
        for item in eval_items(ctx, spec, "partition"):
            (matched if eval_predicate(ctx, var, item, spec["if"]) else rest).append(item)
        return {"matched": matched, "rest": rest}
    if "group_by" in expr:
        spec = expr["group_by"]
        var = str(spec.get("as", "item"))
        groups: dict[str, list[Any]] = {}
        for item in eval_items(ctx, spec, "group_by"):
            key = str(render_scalar(with_temp_vars(ctx, {var: item}, lambda: eval_expr(ctx, spec["key"]))))
            groups.setdefault(key, []).append(item)
        return dict(sorted(groups.items()))
    if "scan" in expr:
        spec = expr["scan"]
        item_var = str(spec.get("as", "item"))
        acc_var = str(spec.get("acc", "acc"))
        acc = eval_expr(ctx, spec["initial"])
        out = [acc] if bool(spec.get("include_initial", False)) else []
        for item in eval_items(ctx, spec, "scan"):
            acc = with_temp_vars(ctx, {acc_var: acc, item_var: item}, lambda: eval_expr(ctx, spec["expr"]))
            out.append(acc)
        return out
    if "set_union" in expr:
        return set_union([eval_array_arg(ctx, item, "set_union") for item in expr["set_union"]])
    if "set_intersection" in expr:
        return set_intersection([eval_array_arg(ctx, item, "set_intersection") for item in expr["set_intersection"]])
    if "set_difference" in expr:
        return set_difference([eval_array_arg(ctx, item, "set_difference") for item in expr["set_difference"]])
    if "set_includes" in expr:
        arrays = [eval_array_arg(ctx, item, "set_includes") for item in expr["set_includes"]]
        if len(arrays) != 2:
            raise WorkflowError("set_includes expects exactly two arrays")
        haystack = {value_key(item) for item in arrays[0]}
        return all(value_key(item) in haystack for item in arrays[1])
    if "min" in expr:
        items = eval_array_arg(ctx, expr["min"], "min")
        return min(items) if items else None
    if "max" in expr:
        items = eval_array_arg(ctx, expr["max"], "max")
        return max(items) if items else None
    if "enumerate" in expr:
        return [{"index": index, "value": value} for index, value in enumerate(eval_array_arg(ctx, expr["enumerate"], "enumerate"))]
    if "zip" in expr:
        arrays = [eval_array_arg(ctx, item, "zip") for item in expr["zip"]]
        return [list(items) for items in zip(*arrays)]
    if "parse_json" in expr:
        return json.loads(str(render_scalar(eval_expr(ctx, expr["parse_json"]))))
    if "to_json" in expr:
        return json.dumps(eval_expr(ctx, expr["to_json"]), separators=(",", ":"), sort_keys=True)
    if "keys" in expr:
        return list(eval_object_arg(ctx, expr["keys"], "keys").keys())
    if "values" in expr:
        return list(eval_object_arg(ctx, expr["values"], "values").values())
    if "entries" in expr:
        return [{"key": key, "value": value} for key, value in eval_object_arg(ctx, expr["entries"], "entries").items()]
    if "from_entries" in expr:
        return from_entries(eval_array_arg(ctx, expr["from_entries"], "from_entries"))
    if "merge" in expr:
        merged: dict[str, Any] = {}
        for item in expr["merge"]:
            merged.update(eval_object_arg(ctx, item, "merge"))
        return merged
    if "pick" in expr:
        return pick_omit(ctx, expr["pick"], keep=True)
    if "omit" in expr:
        return pick_omit(ctx, expr["omit"], keep=False)
    if "not" in expr:
        return not bool(eval_expr(ctx, expr["not"]))
    if "and" in expr:
        return all(bool(eval_expr(ctx, item)) for item in expr["and"])
    if "or" in expr:
        return any(bool(eval_expr(ctx, item)) for item in expr["or"])
    if "contains" in expr:
        haystack, needle = [eval_expr(ctx, item) for item in expr["contains"]]
        return str(needle) in str(haystack)
    if "starts_with" in expr:
        haystack, needle = [eval_expr(ctx, item) for item in expr["starts_with"]]
        return str(haystack).startswith(str(needle))
    if "ends_with" in expr:
        haystack, needle = [eval_expr(ctx, item) for item in expr["ends_with"]]
        return str(haystack).endswith(str(needle))
    if "matches" in expr:
        haystack, pattern = [eval_expr(ctx, item) for item in expr["matches"]]
        return re.search(str(pattern), str(haystack)) is not None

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


def render_scalar(value: Any) -> str:
    if value is None:
        return "None"
    if isinstance(value, bool):
        return "true" if value else "false"
    if isinstance(value, (dict, list)):
        return json.dumps(value, separators=(",", ":"), sort_keys=True)
    return str(value)


def eval_items(ctx: Context, spec: dict[str, Any], op: str) -> list[Any]:
    items = eval_expr(ctx, spec["items"])
    if not isinstance(items, list):
        raise WorkflowError(f"{op} items must be an array")
    return items


def eval_predicate(ctx: Context, var: str, item: Any, predicate: Any) -> bool:
    return bool(with_temp_vars(ctx, {var: item}, lambda: eval_expr(ctx, predicate)))


def eval_quantifier(ctx: Context, spec: dict[str, Any], mode: str) -> bool:
    var = str(spec.get("as", "item"))
    items = eval_items(ctx, spec, mode)
    if mode == "all":
        return all(eval_predicate(ctx, var, item, spec["if"]) for item in items)
    if mode == "any":
        return any(eval_predicate(ctx, var, item, spec["if"]) for item in items)
    if mode == "none":
        return not any(eval_predicate(ctx, var, item, spec["if"]) for item in items)
    raise WorkflowError(f"unknown quantifier {mode}")


def eval_array_arg(ctx: Context, expr: Any, op: str) -> list[Any]:
    value = eval_expr(ctx, expr)
    if not isinstance(value, list):
        raise WorkflowError(f"{op} argument must evaluate to an array")
    return value


def eval_object_arg(ctx: Context, expr: Any, op: str) -> dict[str, Any]:
    value = eval_expr(ctx, expr)
    if not isinstance(value, dict):
        raise WorkflowError(f"{op} argument must evaluate to an object")
    return value


def value_key(value: Any) -> str:
    return json.dumps(value, separators=(",", ":"), sort_keys=True)


def set_union(arrays: list[list[Any]]) -> list[Any]:
    seen: set[str] = set()
    out: list[Any] = []
    for array in arrays:
        for item in array:
            key = value_key(item)
            if key not in seen:
                seen.add(key)
                out.append(item)
    return out


def set_intersection(arrays: list[list[Any]]) -> list[Any]:
    if not arrays:
        raise WorkflowError("set_intersection expects at least one array")
    rest = [{value_key(item) for item in array} for array in arrays[1:]]
    seen: set[str] = set()
    out: list[Any] = []
    for item in arrays[0]:
        key = value_key(item)
        if key not in seen and all(key in array for array in rest):
            seen.add(key)
            out.append(item)
    return out


def set_difference(arrays: list[list[Any]]) -> list[Any]:
    if not arrays:
        raise WorkflowError("set_difference expects at least one array")
    excluded = {value_key(item) for array in arrays[1:] for item in array}
    seen: set[str] = set()
    out: list[Any] = []
    for item in arrays[0]:
        key = value_key(item)
        if key not in seen and key not in excluded:
            seen.add(key)
            out.append(item)
    return out


def from_entries(entries: list[Any]) -> dict[str, Any]:
    out: dict[str, Any] = {}
    for entry in entries:
        if isinstance(entry, dict):
            out[str(render_scalar(entry["key"]))] = entry["value"]
        elif isinstance(entry, list) and len(entry) == 2:
            out[str(render_scalar(entry[0]))] = entry[1]
        else:
            raise WorkflowError("from_entries expects entry objects or two-item arrays")
    return out


def pick_omit(ctx: Context, spec: dict[str, Any], keep: bool) -> dict[str, Any]:
    obj = eval_object_arg(ctx, spec["object"], "pick/omit")
    keys = {str(render_scalar(key)) for key in eval_array_arg(ctx, spec["keys"], "pick/omit")}
    return {key: value for key, value in obj.items() if (key in keys) == keep}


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
    status = "ok" if completed.returncode == 0 or not fail_on_nonzero else "failed"
    note = "nonzero tolerated" if completed.returncode != 0 and not fail_on_nonzero else None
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
            note=note,
            iteration=iteration,
        )
    )
    if completed.returncode != 0 and fail_on_nonzero:
        ctx.failed = True
        raise WorkflowError(f"`{step_id}` exited with {completed.returncode}")


def resolve_input_path(ctx: Context, value: Any) -> Path:
    rendered = Path(str(render_value(ctx, value)))
    return rendered if rendered.is_absolute() else ctx.root / rendered


def resolve_output_path(ctx: Context, value: Any) -> Path:
    rendered = Path(str(render_value(ctx, value)))
    path = rendered if rendered.is_absolute() else ctx.root / rendered
    path = path.resolve(strict=False)
    try:
        path.relative_to(ctx.root)
    except ValueError as exc:
        raise WorkflowError(f"write destination {path} is outside workflow root {ctx.root}") from exc
    return path


def copy_file(ctx: Context, step_id: str, step: dict[str, Any], iteration: int | None) -> None:
    spec = step["copy_file"]
    src = resolve_input_path(ctx, spec["from"])
    dest = resolve_output_path(ctx, spec["to"])
    dest.parent.mkdir(parents=True, exist_ok=True)
    shutil.copy2(src, dest)
    bytes_written = dest.stat().st_size
    ctx.steps[step_id] = {
        "status": "ok",
        "from": str(src),
        "path": str(dest),
        "bytes": bytes_written,
    }
    ctx.log(
        {
            "event": "copy_file",
            "id": step_id,
            "from": str(src),
            "path": str(dest),
            "bytes": bytes_written,
            "iteration": iteration,
        }
    )
    ctx.records.append(StepRecord(id=step_id, status="ok", note=f"bytes={bytes_written}", iteration=iteration))


def write_file(ctx: Context, step_id: str, step: dict[str, Any], iteration: int | None, append: bool) -> None:
    key = "append_file" if append else "write_file"
    spec = step[key]
    path = resolve_output_path(ctx, spec["path"])
    content = str(eval_expr(ctx, spec.get("content", "")))
    path.parent.mkdir(parents=True, exist_ok=True)
    if append:
        with path.open("a", encoding="utf-8") as handle:
            handle.write(content)
    else:
        path.write_text(content, encoding="utf-8")
    bytes_written = len(content.encode("utf-8"))
    ctx.steps[step_id] = {"status": "ok", "path": str(path), "bytes": bytes_written}
    ctx.log(
        {
            "event": key,
            "id": step_id,
            "path": str(path),
            "bytes": bytes_written,
            "iteration": iteration,
        }
    )
    ctx.records.append(StepRecord(id=step_id, status="ok", note=f"bytes={bytes_written}", iteration=iteration))


def edit_file(ctx: Context, step_id: str, step: dict[str, Any], iteration: int | None) -> None:
    spec = step["edit_file"]
    path = resolve_output_path(ctx, spec["path"])
    text = path.read_text(encoding="utf-8")
    before_len = len(text.encode("utf-8"))
    changes = 0
    for index, operation in enumerate(spec["operations"], 1):
        try:
            text, count = apply_edit_operation(ctx, text, operation)
        except Exception as exc:
            raise WorkflowError(f"failed edit operation {index} in `{step_id}`: {exc}") from exc
        changes += count
    path.write_text(text, encoding="utf-8")
    bytes_after = len(text.encode("utf-8"))
    ctx.steps[step_id] = {
        "status": "ok",
        "path": str(path),
        "changes": changes,
        "bytes_before": before_len,
        "bytes_after": bytes_after,
    }
    ctx.log(
        {
            "event": "edit_file",
            "id": step_id,
            "path": str(path),
            "changes": changes,
            "iteration": iteration,
        }
    )
    ctx.records.append(StepRecord(id=step_id, status="ok", note=f"changes={changes}", iteration=iteration))


def apply_edit_operation(ctx: Context, text: str, operation: dict[str, Any]) -> tuple[str, int]:
    op = str(operation["op"])
    required = bool(operation.get("required", True))
    if op == "insert_at_line":
        line = int(eval_expr(ctx, operation.get("line", 1)))
        content = edit_content(ctx, operation)
        offset = line_start_offset(text, line)
        return text[:offset] + content + text[offset:], 1
    if op == "insert_at_position":
        line = int(eval_expr(ctx, operation["line"]))
        column = int(eval_expr(ctx, operation["column"]))
        content = edit_content(ctx, operation)
        offset = line_column_offset(text, line, column)
        return text[:offset] + content + text[offset:], 1
    if op == "replace_span":
        start = line_column_offset(
            text,
            int(eval_expr(ctx, operation["start_line"])),
            int(eval_expr(ctx, operation["start_column"])),
        )
        end = line_column_offset(
            text,
            int(eval_expr(ctx, operation["end_line"])),
            int(eval_expr(ctx, operation["end_column"])),
        )
        if start > end:
            raise WorkflowError("replace_span start must be before end")
        content = edit_content(ctx, operation)
        return text[:start] + content + text[end:], 1
    if op in {"insert_before", "insert_after"}:
        pattern = edit_pattern(ctx, operation)
        regex = bool(operation.get("regex", False))
        count = edit_count(ctx, operation)
        content = edit_content(ctx, operation)
        ranges = match_ranges(text, pattern, regex)
        if count > 0:
            ranges = ranges[:count]
        if not ranges and required:
            raise WorkflowError(f"pattern `{pattern}` did not match")
        for start, end in reversed(ranges):
            offset = start if op == "insert_before" else end
            text = text[:offset] + content + text[offset:]
        return text, len(ranges)
    if op == "replace":
        pattern = edit_pattern(ctx, operation)
        regex = bool(operation.get("regex", False))
        count = edit_count(ctx, operation)
        content = edit_content(ctx, operation)
        matches = len(match_ranges(text, pattern, regex))
        if matches == 0 and required:
            raise WorkflowError(f"pattern `{pattern}` did not match")
        effective_count = matches if count == 0 else min(matches, count)
        if regex:
            text = re.sub(pattern, content, text, count=0 if count == 0 else count)
        else:
            text = text.replace(pattern, content, -1 if count == 0 else count)
        return text, effective_count
    raise WorkflowError(f"unsupported edit op `{op}`")


def edit_pattern(ctx: Context, operation: dict[str, Any]) -> str:
    if "pattern" not in operation:
        raise WorkflowError("edit operation missing pattern")
    return str(eval_expr(ctx, operation["pattern"]))


def edit_content(ctx: Context, operation: dict[str, Any]) -> str:
    return str(eval_expr(ctx, operation.get("content", "")))


def edit_count(ctx: Context, operation: dict[str, Any]) -> int:
    return max(0, int(eval_expr(ctx, operation.get("count", 1))))


def line_start_offset(text: str, line: int) -> int:
    if line <= 1:
        return 0
    current_line = 1
    for index, ch in enumerate(text):
        if ch == "\n":
            current_line += 1
            if current_line == line:
                return index + 1
    return len(text)


def line_column_offset(text: str, line: int, column: int) -> int:
    if line < 1 or column < 1:
        raise WorkflowError("line and column are 1-based")
    start = line_start_offset(text, line)
    current = 1
    for offset, ch in enumerate(text[start:]):
        if current == column:
            return start + offset
        if ch == "\n":
            break
        current += 1
    if current == column:
        return len(text)
    raise WorkflowError(f"column {column} is past line {line}")


def match_ranges(text: str, pattern: str, regex: bool) -> list[tuple[int, int]]:
    if regex:
        return [(match.start(), match.end()) for match in re.finditer(pattern, text)]
    return [(match.start(), match.end()) for match in re.finditer(re.escape(pattern), text)]


def read_file(ctx: Context, step_id: str, step: dict[str, Any], iteration: int | None) -> None:
    spec = step["read_file"]
    path = resolve_input_path(ctx, spec["path"])
    content = path.read_text(encoding="utf-8")
    if var := spec.get("var"):
        ctx.vars[str(var)] = content
    digest, preview = compact_text(content)
    ctx.steps[step_id] = {"status": "ok", "path": str(path), "stdout": content}
    ctx.log({"event": "read_file", "id": step_id, "path": str(path), "iteration": iteration})
    ctx.records.append(
        StepRecord(
            id=step_id,
            status="ok",
            stdout_digest=digest or None,
            stdout_preview=preview,
            iteration=iteration,
        )
    )


def read_json(ctx: Context, step_id: str, step: dict[str, Any], iteration: int | None) -> None:
    spec = step["read_json"]
    path = resolve_input_path(ctx, spec["path"])
    value = json.loads(path.read_text(encoding="utf-8"))
    if var := spec.get("var"):
        ctx.vars[str(var)] = value
    ctx.steps[step_id] = {"status": "ok", "path": str(path), "value": value}
    ctx.log({"event": "read_json", "id": step_id, "path": str(path), "iteration": iteration})
    ctx.records.append(StepRecord(id=step_id, status="ok", iteration=iteration))


def write_json(ctx: Context, step_id: str, step: dict[str, Any], iteration: int | None) -> None:
    spec = step["write_json"]
    path = resolve_output_path(ctx, spec["path"])
    value = eval_expr(ctx, spec["value"])
    path.parent.mkdir(parents=True, exist_ok=True)
    if bool(spec.get("pretty", True)):
        content = json.dumps(value, indent=2, sort_keys=True)
    else:
        content = json.dumps(value, separators=(",", ":"), sort_keys=True)
    path.write_text(content + "\n", encoding="utf-8")
    ctx.steps[step_id] = {"status": "ok", "path": str(path), "value": value}
    ctx.log({"event": "write_json", "id": step_id, "path": str(path), "iteration": iteration})
    ctx.records.append(StepRecord(id=step_id, status="ok", iteration=iteration))


def assert_step(ctx: Context, step_id: str, step: dict[str, Any], iteration: int | None) -> None:
    value = eval_expr(ctx, step["assert"])
    if not bool(value):
        message = str(render_value(ctx, step.get("message", f"assertion `{step_id}` failed")))
        raise WorkflowError(message)
    ctx.steps[step_id] = {"status": "ok", "value": value}
    ctx.log({"event": "assert", "id": step_id, "iteration": iteration})
    ctx.records.append(
        StepRecord(id=step_id, status="ok", stdout_preview=str(render_scalar(value)), iteration=iteration)
    )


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
        elif "copy_file" in step:
            copy_file(ctx, step_id, step, iteration)
        elif "write_file" in step:
            write_file(ctx, step_id, step, iteration, append=False)
        elif "append_file" in step:
            write_file(ctx, step_id, step, iteration, append=True)
        elif "edit_file" in step:
            edit_file(ctx, step_id, step, iteration)
        elif "read_file" in step:
            read_file(ctx, step_id, step, iteration)
        elif "read_json" in step:
            read_json(ctx, step_id, step, iteration)
        elif "write_json" in step:
            write_json(ctx, step_id, step, iteration)
        elif "assert" in step:
            assert_step(ctx, step_id, step, iteration)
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
