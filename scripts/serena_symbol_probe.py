#!/usr/bin/env python
"""Run a bounded Serena semantic lookup and emit JSON for lab benchmarks."""

from __future__ import annotations

import argparse
import json
import logging
import os
import re
import sys
import tempfile
import time
from pathlib import Path
from typing import Any


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser()
    parser.add_argument("--repo", required=True)
    parser.add_argument("--project-cache-root", required=True)
    parser.add_argument("--symbol", action="append", default=[])
    parser.add_argument("--search-pattern", action="append", default=[])
    parser.add_argument("--chain-symbols", action="store_true")
    parser.add_argument("--candidate-path", action="append", default=[])
    parser.add_argument("--max-symbols", type=int, default=8)
    parser.add_argument("--max-candidate-paths", type=int, default=12)
    parser.add_argument("--max-answer-chars", type=int, default=20000)
    return parser.parse_args()


def load_jsonish(text: str) -> Any:
    try:
        return json.loads(text)
    except Exception:
        return text


def collect_paths(value: Any, out: set[str]) -> None:
    if isinstance(value, dict):
        for key, nested in value.items():
            if key == "relative_path" and isinstance(nested, str):
                out.add(nested.replace("\\", "/"))
            elif isinstance(key, str) and looks_like_path(key):
                out.add(key.replace("\\", "/"))
            collect_paths(nested, out)
    elif isinstance(value, list):
        for item in value:
            collect_paths(item, out)
    elif isinstance(value, str):
        for match in re.finditer(r"[\w./\\-]+\.(?:rs|py|ts|tsx|js|cpp|c|h|hpp|md|toml|ps1)", value):
            path = match.group(0).replace("\\", "/")
            if looks_like_path(path):
                out.add(path)


def looks_like_path(text: str) -> bool:
    lowered = text.lower().replace("\\", "/")
    return "/" in lowered and any(
        lowered.endswith(ext)
        for ext in (".rs", ".py", ".ts", ".tsx", ".js", ".cpp", ".c", ".h", ".hpp", ".md", ".toml", ".ps1")
    )


def extract_symbol_refs(value: Any) -> list[tuple[str, str]]:
    refs: list[tuple[str, str]] = []
    if isinstance(value, dict):
        name = value.get("name_path")
        rel = value.get("relative_path")
        if isinstance(name, str) and isinstance(rel, str):
            refs.append((name, rel.replace("\\", "/")))
        for nested in value.values():
            refs.extend(extract_symbol_refs(nested))
    elif isinstance(value, list):
        for item in value:
            refs.extend(extract_symbol_refs(item))
    return refs


def main() -> int:
    args = parse_args()
    os.environ.setdefault("SERENA_USAGE_REPORTING", "false")
    repo = Path(args.repo).resolve()
    cache_root = Path(args.project_cache_root).resolve()
    cache_root.mkdir(parents=True, exist_ok=True)

    started = time.perf_counter()
    notes: list[str] = []
    selected_paths: set[str] = set()
    tool_calls: list[dict[str, Any]] = []
    errors: list[str] = []

    try:
        from serena.agent import SerenaAgent
        from serena.config.serena_config import SerenaConfig
        from serena.tools import FindReferencingSymbolsTool, FindSymbolTool, GetSymbolsOverviewTool, SearchForPatternTool
    except Exception as exc:
        print(json.dumps({"ok": False, "errors": [f"import_failed: {exc}"], "selected_paths": []}))
        return 0

    try:
        config = SerenaConfig(
            gui_log_window=False,
            web_dashboard=False,
            log_level=logging.ERROR,
            project_serena_folder_location=str(cache_root / "$projectFolderName" / ".serena"),
            tool_timeout=20.0,
        )
        agent = SerenaAgent(project=str(repo), serena_config=config)
        overview_tool = agent.get_tool(GetSymbolsOverviewTool)
        find_symbol_tool = agent.get_tool(FindSymbolTool)
        find_refs_tool = agent.get_tool(FindReferencingSymbolsTool)
        search_tool = agent.get_tool(SearchForPatternTool)
    except Exception as exc:
        print(
            json.dumps(
                {
                    "ok": False,
                    "errors": [f"agent_init_failed: {exc}"],
                    "selected_paths": [],
                    "latency_ms": round((time.perf_counter() - started) * 1000),
                }
            )
        )
        return 0

    candidate_paths = [path.replace("\\", "/") for path in args.candidate_path[: args.max_candidate_paths]]
    symbols = [symbol for symbol in args.symbol if len(symbol) >= 3][: args.max_symbols]
    output_chars = 0

    for pattern in args.search_pattern:
        try:
            result = agent.execute_task(
                lambda pattern=pattern: search_tool.apply(
                    substring_pattern=pattern,
                    restrict_search_to_code_files=False,
                    max_answer_chars=args.max_answer_chars,
                ),
                name=f"search_for_pattern:{pattern}",
                timeout=20.0,
            )
            output_chars += len(str(result))
            parsed = load_jsonish(result)
            collect_paths(parsed, selected_paths)
            tool_calls.append({"tool": "search_for_pattern", "pattern": pattern, "chars": len(str(result))})
        except Exception as exc:
            errors.append(f"search_for_pattern_failed:{pattern}:{exc}")

    for rel in candidate_paths:
        try:
            result = agent.execute_task(
                lambda rel=rel: overview_tool.apply(rel, depth=1, max_answer_chars=args.max_answer_chars),
                name=f"overview:{rel}",
                timeout=12.0,
            )
            parsed = load_jsonish(result)
            output_chars += len(str(result))
            collect_paths(parsed, selected_paths)
            selected_paths.add(rel)
            tool_calls.append({"tool": "get_symbols_overview", "relative_path": rel, "chars": len(str(result))})
        except Exception as exc:
            errors.append(f"overview_failed:{rel}:{exc}")

    symbol_refs: list[tuple[str, str]] = []
    for symbol in symbols:
        try:
            result = agent.execute_task(
                lambda symbol=symbol: find_symbol_tool.apply(
                    symbol,
                    substring_matching=True,
                    max_matches=20,
                    max_answer_chars=args.max_answer_chars,
                ),
                name=f"find_symbol:{symbol}",
                timeout=12.0,
            )
            parsed = load_jsonish(result)
            output_chars += len(str(result))
            collect_paths(parsed, selected_paths)
            symbol_refs.extend(extract_symbol_refs(parsed))
            tool_calls.append({"tool": "find_symbol", "symbol": symbol, "chars": len(str(result))})
        except Exception as exc:
            errors.append(f"find_symbol_failed:{symbol}:{exc}")

    seen_refs: set[tuple[str, str]] = set()
    for name_path, rel in symbol_refs:
        if (name_path, rel) in seen_refs or len(seen_refs) >= 4:
            continue
        seen_refs.add((name_path, rel))
        try:
            result = agent.execute_task(
                lambda name_path=name_path, rel=rel: find_refs_tool.apply(
                    name_path,
                    relative_path=rel,
                    max_answer_chars=args.max_answer_chars,
                ),
                name=f"find_refs:{name_path}",
                timeout=12.0,
            )
            parsed = load_jsonish(result)
            output_chars += len(str(result))
            collect_paths(parsed, selected_paths)
            tool_calls.append({"tool": "find_referencing_symbols", "name_path": name_path, "relative_path": rel, "chars": len(str(result))})
        except Exception as exc:
            errors.append(f"find_refs_failed:{name_path}@{rel}:{exc}")

    latency_ms = round((time.perf_counter() - started) * 1000)
    print(
        json.dumps(
            {
                "ok": not errors or bool(selected_paths),
                "repo": str(repo),
                "selected_paths": sorted(selected_paths),
                "tool_calls": tool_calls,
                "output_chars": output_chars,
                "notes": notes,
                "errors": errors[:12],
                "latency_ms": latency_ms,
            }
        )
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
