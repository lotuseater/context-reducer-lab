import importlib.util
import json
import sys
from pathlib import Path


SCRIPT = Path(__file__).resolve().parents[1] / "scripts" / "repeated_read_replay_canary.py"
SPEC = importlib.util.spec_from_file_location("repeated_read_replay_canary", SCRIPT)
canary = importlib.util.module_from_spec(SPEC)
assert SPEC.loader is not None
sys.modules[SPEC.name] = canary
SPEC.loader.exec_module(canary)


def test_detects_repeated_rg_search_with_relative_path():
    accesses = []
    for line in (1, 2):
        accesses.extend(
            canary.extract_accesses(
                "rg -n token_context src\\lib.rs",
                "fixture.jsonl",
                line,
            )
        )

    report = canary.analyze(accesses)

    assert report["total_accesses"] == 2
    assert report["exact_repeated_accesses"] == 1
    assert report["repeated_searches"] == 1
    assert accesses[0].target == "src\\lib.rs"


def test_detects_relative_select_string_path():
    accesses = list(
        canary.extract_accesses(
            "Select-String -Path 'src\\lib.rs' -Pattern 'token_context'",
            "fixture.jsonl",
            1,
        )
    )

    assert len(accesses) == 1
    assert accesses[0].kind == "search"
    assert accesses[0].target == "src\\lib.rs"
    assert accesses[0].detail == "token_context"


def test_detects_overlapping_powershell_line_ranges():
    accesses = []
    for line, start, end in ((1, 10, 20), (2, 15, 25)):
        accesses.extend(
            canary.extract_accesses(
                f"$p='src\\lib.rs'; $lines=Get-Content $p; for($i={start};$i -le {end};$i++){{ '{{0}}: {{1}}' -f $i,$lines[$i-1] }}",
                "fixture.jsonl",
                line,
            )
        )

    report = canary.analyze(accesses)

    assert report["total_accesses"] == 2
    assert report["overlapping_range_pairs"] == 1


def test_get_content_raw_literal_path_uses_real_path():
    accesses = list(
        canary.extract_accesses(
            "Get-Content -Raw -LiteralPath 'scripts\\repeated_read_replay_canary.py'",
            "fixture.jsonl",
            1,
        )
    )

    assert len(accesses) == 1
    assert accesses[0].target == "scripts\\repeated_read_replay_canary.py"


def test_whole_file_read_overlaps_later_filtered_range():
    accesses = list(
        canary.extract_accesses(
            "Get-Content -Raw -LiteralPath 'scripts\\repeated_read_replay_canary.py'",
            "fixture.jsonl",
            1,
        )
    )
    accesses.extend(
        canary.extract_accesses(
            "$i=0; Get-Content -Path 'scripts\\repeated_read_replay_canary.py' | ForEach-Object { $i++; if ($i -ge 80 -and $i -le 120) { '{0}: {1}' -f $i,$_ } }",
            "fixture.jsonl",
            2,
        )
    )

    report = canary.analyze(accesses)

    assert accesses[1].range_text() == "80-120"
    assert report["overlapping_range_pairs"] == 1


def test_detects_repeated_workflow_batch_read_file():
    text = json.dumps(
        {
            "spec": {
                "steps": [
                    {"read_file": {"path": "src\\lib.rs"}},
                    {"read_file": {"path": "src\\lib.rs"}},
                ]
            }
        }
    )

    accesses = list(canary.extract_accesses(text, "fixture.jsonl", 1))
    report = canary.analyze(accesses)

    assert len(accesses) == 2
    assert report["exact_repeated_accesses"] == 1


def test_detects_repeated_workflow_batch_search_text():
    text = json.dumps(
        {
            "spec": {
                "steps": [
                    {"search_text": {"path": "src", "pattern": "token_context"}},
                    {"search_text": {"path": "src", "pattern": "token_context"}},
                ]
            }
        }
    )

    accesses = list(canary.extract_accesses(text, "fixture.jsonl", 1))
    report = canary.analyze(accesses)

    assert len(accesses) == 2
    assert report["exact_repeated_accesses"] == 1
    assert report["repeated_searches"] == 1
