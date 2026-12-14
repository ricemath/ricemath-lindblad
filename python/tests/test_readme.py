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

import pyrmathlindblad as rm
import pytest


def require(condition: object, message: object) -> None:
    """Fail with useful context when the page contract is not met."""
    if not condition:
        pytest.fail(str(message))


PYTHON_DIR = Path(__file__).resolve().parent.parent
MAX_DESCRIPTION = 120
README = (PYTHON_DIR / "README.md").read_text(encoding="utf-8")
FENCE = re.compile(r"```(\w+)\n(.*?)```", re.DOTALL)


def test_example_runs_and_prints_the_documented_output(tmp_path: Path) -> None:
    """Given each page example, when run alone, then its printed output matches."""
    blocks = FENCE.findall(README)
    for index, (kind, code) in enumerate(blocks):
        if kind != "python":
            continue
        require(index + 1 < len(blocks), code)
        require(blocks[index + 1][0] == "text", code)
        script = tmp_path / "readme_example.py"
        script.write_text(code, encoding="utf-8")
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            runpy.run_path(str(script), run_name="__main__")
        require(out.getvalue() == blocks[index + 1][1], code)


def test_every_function_has_a_complete_section() -> None:
    """Given public stubs, when the page is read, then every function is explained."""
    tree = ast.parse((PYTHON_DIR / "pyrmathlindblad/__init__.pyi").read_text())
    sections = dict(
        re.findall(r"^### (\w+)\n(.*?)(?=^#{1,3} |\Z)", README, re.MULTILINE | re.DOTALL),
    )
    reference = (PYTHON_DIR.parent / "docs/pages/functions.md").read_text()
    for node in tree.body:
        if not isinstance(node, ast.FunctionDef) or node.name.endswith("_f32"):
            continue
        require(callable(getattr(rm, node.name)), node.name)
        require(node.name in sections, node.name)
        section = sections[node.name]
        for label in ("In plain words", "Call", "Inputs", "Result", "Errors", "Example", "Method"):
            require(f"**{label}:**" in section, (node.name, label))
        signature = ast.unparse(node).split(":\n", 1)[0].removeprefix("def ")
        require(signature in section, node.name)
        require(f"`{node.name}_f32`" in section, node.name)
        for arg in node.args.args:
            require(f"| `{arg.arg}` |" in section, (node.name, arg.arg))
        plain = re.search(r"^\*\*In plain words:\*\* .+$", section, re.MULTILINE)
        require(plain is not None and plain[0] in reference, node.name)
        require("```python\n" in section and "```text\n" in section, node.name)
        require(f"](#{node.name})" in README, node.name)


def test_pyproject_uses_the_readme_file_and_has_the_urls() -> None:
    """Check the readme key, the description length and the project URLs."""
    text = (PYTHON_DIR / "pyproject.toml").read_text(encoding="utf-8")
    require('readme = "README.md"' in text, "readme check")
    project = tomllib.loads(text)["project"]
    require(isinstance(project["readme"], str), "readme check")
    require(len(project["description"]) <= MAX_DESCRIPTION, "readme check")
    for key in ("Homepage", "Documentation", "Repository", "Issues", "Changelog"):
        require(project["urls"][key].startswith("https://"), "readme check")


def test_every_link_is_absolute() -> None:
    """Check that every link target is absolute or points within the page."""
    targets = re.findall(r"\]\(([^)]*)\)", README)
    require(targets, "readme check")
    require(all(target.startswith(("https://", "#")) for target in targets), "readme check")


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


def test_standard_languages_footer_and_accuracy() -> None:
    """Given a user page, when checked, then shared text and measured accuracy remain."""
    namespace = runpy.run_path(str(PYTHON_DIR.parent / "tools/check_pages.py"))
    require(README.splitlines()[2] == namespace["LANGUAGES"], "Languages line")
    require(README.rstrip().endswith(namespace["FOOTER"]), "footer")
    require(not namespace["check_page"]("python/README.md", README, {}), "page rules")
    require("1651601581018.551" in README and "3076.383" in README, "largest errors")
