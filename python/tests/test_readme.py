#!/usr/bin/env python3
# Copyright 2026 Kevin J. Rice
"""Check python/README.md, the PyPI page of the package: example, links and banned text."""

import contextlib
import io
import re
import runpy
import tomllib
from pathlib import Path

from test_replay import require

PYTHON_DIR = Path(__file__).resolve().parent.parent
MAX_DESCRIPTION = 120
README = (PYTHON_DIR / "README.md").read_text(encoding="utf-8")
FENCE = re.compile(r"```(\w+)\n(.*?)```", re.DOTALL)


def test_example_runs_and_prints_the_documented_output(tmp_path: Path) -> None:
    """Run the README example and compare its output with the output block."""
    blocks = FENCE.findall(README)
    kinds = [kind for kind, _ in blocks]
    first = kinds.index("python")
    require(kinds[first + 1] == "text", "readme check")
    code, expected = blocks[first][1], blocks[first + 1][1]
    script = tmp_path / "readme_example.py"
    script.write_text(code, encoding="utf-8")
    out = io.StringIO()
    with contextlib.redirect_stdout(out):
        runpy.run_path(str(script))
    require(out.getvalue() == expected, "readme check")


def test_pyproject_uses_the_readme_file_and_has_the_urls() -> None:
    """Check the readme key, the description length and the project URLs."""
    text = (PYTHON_DIR / "pyproject.toml").read_text(encoding="utf-8")
    require('readme = "README.md"' in text, "readme check")
    project = tomllib.loads(text)["project"]
    require(isinstance(project["readme"], str), "readme check")
    require(len(project["description"]) <= MAX_DESCRIPTION, "readme check")
    for key in ("Homepage", "Documentation", "Repository", "Issues"):
        require(project["urls"][key].startswith("https://"), "readme check")


def test_every_link_is_absolute() -> None:
    """Check that every link target starts with https."""
    targets = re.findall(r"\]\(([^)]*)\)", README)
    require(targets, "readme check")
    require(all(target.startswith("https://") for target in targets), "readme check")


def test_first_line_and_sections() -> None:
    """Check the first line, the section order and the install command."""
    require(README.splitlines()[0] == "# pyrmathlindblad", "readme check")
    headings = re.findall(r"^## (.*)$", README, re.MULTILINE)
    require(
        headings
        == [
            "Install",
            "Example",
            "What you can calculate",
            "Errors and number types",
            "Accuracy",
            "Rust core",
            "Licence",
        ],
        headings,
    )
    require("pip install pyrmathlindblad" in README, "readme check")


def test_no_repository_work_text() -> None:
    """Check that no text about work on the repository is present."""
    for banned in ("factory-progress", "dev-0", "owner", "path/to/"):
        require(banned not in README, "readme check")
