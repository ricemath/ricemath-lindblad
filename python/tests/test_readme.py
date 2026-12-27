#!/usr/bin/env python3
# Copyright 2026 Kevin J. Rice
"""Check python/README.md, the PyPI page of the package: example, links and banned text."""

import ast
import contextlib
import io
import re
import runpy
import tomllib
from pathlib import Path

import pytest
from test_replay import require

PYTHON_DIR = Path(__file__).resolve().parent.parent
MAX_DESCRIPTION = 120
README = (PYTHON_DIR / "README.md").read_text(encoding="utf-8")
FENCE = re.compile(r"```(\w+)\n(.*?)```", re.DOTALL)


def example_pairs(page: str) -> list[tuple[str, str]]:
    """Require an output block after every runnable Python block."""
    blocks = FENCE.findall(page)
    pairs = []
    for index, (kind, code) in enumerate(blocks):
        if kind != "python":
            continue
        require(index + 1 < len(blocks), "missing output block")
        next_kind, output = blocks[index + 1]
        require(next_kind == "text", "missing output block")
        pairs.append((code, output))
    require(pairs, "no Python examples")
    return pairs


@pytest.mark.parametrize(("code", "expected"), example_pairs(README))
def test_example_runs_and_prints_the_documented_output(
    tmp_path: Path,
    code: str,
    expected: str,
) -> None:
    """Given each page example, when run alone, then its output matches the page."""
    script = tmp_path / "readme_example.py"
    script.write_text(code, encoding="utf-8")
    out = io.StringIO()
    with contextlib.redirect_stdout(out):
        runpy.run_path(str(script))
    require(out.getvalue() == expected, out.getvalue())


@pytest.mark.parametrize("page", ["```python\npass\n```", "```python\npass\n```\n```sh\nx\n```"])
def test_examples_require_output(page: str) -> None:
    """Given an example without output, when parsed, then the check rejects it."""
    with pytest.raises(pytest.fail.Exception, match="missing output block"):
        example_pairs(page)


def test_pyproject_uses_the_readme_file_and_has_the_urls() -> None:
    """Check the readme key, the description length and the project URLs."""
    text = (PYTHON_DIR / "pyproject.toml").read_text(encoding="utf-8")
    require('readme = "README.md"' in text, "readme check")
    project = tomllib.loads(text)["project"]
    require(isinstance(project["readme"], str), "readme check")
    require(len(project["description"]) <= MAX_DESCRIPTION, "readme check")
    base = "https://github.com/ricemath/ricemath-lindblad"
    urls = {
        "Homepage": base,
        "Documentation": base + "/blob/main/docs/python.md",
        "Repository": base,
        "Issues": base + "/issues",
        "Changelog": base + "/blob/main/CHANGELOG.md",
    }
    for key, target in urls.items():
        require(project["urls"][key] == target, key)


def test_every_link_is_absolute() -> None:
    """Given each link, when read, then it is absolute or points within the page."""
    targets = re.findall(r"\]\(([^)]*)\)", README)
    require(targets, "readme check")
    require(all(target.startswith(("https://", "#")) for target in targets), "readme check")
    anchors = {
        heading.lower().replace(" ", "-")
        for heading in re.findall(r"^#{1,3} (.*)$", README, re.MULTILINE)
    }
    for target in targets:
        if target.startswith("#"):
            require(target[1:] in anchors, target)


def test_first_line_and_sections() -> None:
    """Check the first line, the section order and the install command."""
    require(README.splitlines()[0] == "# pyrmathlindblad", "readme check")
    headings = re.findall(r"^## (.*)$", README, re.MULTILINE)
    require(
        headings
        == [
            "Install",
            "Quick start",
            "Functions",
            "Errors",
            "Number types",
            "Accuracy",
            "Release notes",
            "Help",
        ],
        headings,
    )
    require("pip install pyrmathlindblad" in README, "readme check")


def test_no_repository_work_text() -> None:
    """Check that no text about work on the repository is present."""
    for banned in ("factory-progress", "dev-0", "owner", "path/to/"):
        require(banned not in README, "readme check")


def test_function_sections_match_stubs_and_plain_words() -> None:
    """Given the public API, when read, then every function has a complete section."""
    stub = ast.parse((PYTHON_DIR / "pyrmathlindblad/__init__.pyi").read_text())
    guide = (PYTHON_DIR.parent / "docs/pages/functions.md").read_text()
    sections = dict(
        re.findall(r"^### (\w+)\n(.*?)(?=^### |^## |\Z)", README, re.MULTILINE | re.DOTALL),
    )
    for node in stub.body:
        if not isinstance(node, ast.FunctionDef) or node.name.endswith("_f32"):
            continue
        require(node.name in sections, node.name)
        body = sections[node.name]
        require(f"[{node.name}](#{node.name})" in README, node.name)
        require(f"`{node.name}_f32`" in body, node.name)
        for label in ("In plain words", "Call", "Inputs", "Result", "Errors", "Example", "Method"):
            require(f"**{label}:**" in body, f"{node.name}: {label}")
        plain = re.search(r"\*\*In plain words:\*\* (.*)", body)
        require(plain is not None and plain[0] in guide, node.name)
        signature = f"def {node.name}({ast.unparse(node.args)}) -> {ast.unparse(node.returns)}:"
        require(signature in body, node.name)
        for arg in node.args.args:
            require(f"| `{arg.arg}` |" in body, f"{node.name}: {arg.arg}")
        require("| Name | Type | Unit | Meaning | Limits |" in body, node.name)
        require("InvalidInputError" in body and "ValueError" in body, node.name)
        require("```python\n" in body and "```text\n" in body, node.name)


def test_footer_and_metadata() -> None:
    """Given the page and metadata, when checked, then user links and release facts exist."""
    require(README.rstrip().endswith("<!-- user-page -->"), "footer marker")
    for text in (
        "justanyone.com",
        "Copyright (c) 2026 Kevin J. Rice",
        "MIT licence",
        "Apache Licence 2.0",
    ):
        require(text in README, text)
    require("2026-12-11" not in README, "old PyPI release date")
    project = tomllib.loads((PYTHON_DIR / "pyproject.toml").read_text())["project"]
    require(bool(project["keywords"]), "keywords")
    require("License ::" not in " ".join(project["classifiers"]), "license expression")
