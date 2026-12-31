#!/usr/bin/env python3
# Copyright 2026 Kevin J. Rice
"""The runnable Python example and its documented public API stay current."""

import re
import subprocess
import sys
from pathlib import Path

import pyrmathlindblad as rm
from test_replay import require

ROOT = Path(__file__).resolve().parents[2]


def expected_output(page: str, example: str) -> str:
    """Extract exactly one nonempty output block after the named example marker."""
    marker = f"<!-- expected output of {example} -->"
    require(page.count(marker) == 1, marker)
    match = re.match(r"\s*```text\n(.*?)```", page.split(marker)[1], re.DOTALL)
    require(match is not None, "missing text block")
    text = match[1] if match else ""
    require(text.strip(), "empty expected output")
    return text


def test_example_matches_python_and_c_documents() -> None:
    """Given the example, when run, then its output equals both documented blocks."""
    page = (ROOT / "docs/python.md").read_text(encoding="utf-8")
    expected = expected_output(page, "python/examples/example.py")
    c_page = (ROOT / "docs/c-api.md").read_text(encoding="utf-8")
    require(expected == expected_output(c_page, "capi/examples/example.c"), "C example differs")
    completed = subprocess.run(
        args=[sys.executable, "python/examples/example.py"],
        cwd=ROOT,
        capture_output=True,
        text=True,
        timeout=10,
        check=True,
    )
    require(completed.stdout == expected, completed.stdout)
    require(not completed.stderr, completed.stderr)


def test_document_sections_and_api_cover_all_exports() -> None:
    """Given the document, when inspected, then required sections and every export appear."""
    page = (ROOT / "docs/python.md").read_text(encoding="utf-8")
    headings = re.findall(r"^## (.+)$", page, re.MULTILINE)
    require(
        headings
        == [
            "Status",
            "Install",
            "Call overhead: ctypes vs pyo3",
            "Why ctypes",
            "Setup",
            "API",
            "Threads",
            "Equal bits",
            "Example",
        ],
        headings,
    )
    api = page.split("## API\n", 1)[1].split("\n## Threads", 1)[0]
    names = set(
        re.findall(
            r"`(\w+)`",
            "\n".join(line.split("|")[1] for line in api.splitlines() if line.startswith("| `")),
        ),
    )
    require(names == set(rm.__all__), f"API exports differ: {names ^ set(rm.__all__)}")


def test_worked_examples_match_python_blocks_and_printed_results() -> None:
    """Given worked examples, when each Python block runs, then output matches the page."""
    page_path = ROOT / "docs/pages/examples.md"
    if not page_path.is_file():
        return
    page = page_path.read_text(encoding="utf-8")
    blocks = re.findall(r"```python\n(.*?)```", page, re.DOTALL)
    results = re.findall(r"Printed result:\n\n```text\n(.*?)```", page, re.DOTALL)
    require(len(blocks) == 3, f"expected 3 Python blocks, got {len(blocks)}")
    require(len(results) == 3, f"expected 3 result blocks, got {len(results)}")
    for block, expected in zip(blocks, results, strict=True):
        completed = subprocess.run(
            args=[sys.executable, "-c", block],
            cwd=ROOT,
            capture_output=True,
            text=True,
            timeout=10,
            check=True,
        )
        require(completed.stdout == expected, completed.stdout)
        require(not completed.stderr, completed.stderr)
