# Copyright 2026 Kevin J. Rice
"""The wheel carries assistant.json, equal to docs/assistant/functions.json."""

import json
from importlib import resources
from pathlib import Path

import pyrmathlindblad as rm
import pytest


def require(condition: object, message: str) -> None:
    """Fail with context even when Python assertions are optimized away."""
    if not condition:
        pytest.fail(message)


ROOT = Path(__file__).resolve().parents[3]


def test_package_has_assistant_json() -> None:
    """The package file is the same text as the documentation file."""
    packaged = resources.files("pyrmathlindblad").joinpath("assistant.json").read_bytes()
    require(packaged == (ROOT / "docs/assistant/functions.json").read_bytes(), "files differ")


def test_assistant_json_lists_each_function() -> None:
    """Each entry names a function that the package has."""
    text = resources.files("pyrmathlindblad").joinpath("assistant.json").read_text("utf-8")
    names = [entry["function"] for entry in json.loads(text)["functions"]]
    require(names == sorted(names) and len(names) > 0, "entries not sorted")
    require(all(hasattr(rm, n) for n in names), "an entry has no function")
