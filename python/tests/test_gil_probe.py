#!/usr/bin/env python3
# Copyright 2026 Kevin J. Rice
"""The compiled module does not turn the GIL on: a fresh process reads it before and after."""

import importlib
import json
import os
import sys
import sysconfig
from pathlib import Path

import pyrmathlindblad
import pytest
from gil_probe import compare

PROBE = Path(__file__).resolve().with_name("gil_probe.py")
RUN = importlib.import_module("subprocess").run
FREE = bool(sysconfig.get_config_var("Py_GIL_DISABLED"))


def require(condition: object, message: object) -> None:
    """Fail with context even when Python assertions are optimized away."""
    if not condition:
        pytest.fail(str(message))


def test_fresh_process_keeps_the_gil_state() -> None:
    """Given a fresh process, the two readings are the same, and False on a free-threaded Python."""
    package = str(Path(pyrmathlindblad.__file__).resolve().parent.parent)
    env = os.environ | {"PYTHONPATH": package}
    done = RUN(
        [sys.executable, str(PROBE)],
        capture_output=True,
        text=True,
        env=env,
        check=False,
        timeout=20,
    )
    require(done.returncode == 0, f"exit {done.returncode}: {done.stderr}")
    seen = json.loads(done.stdout.strip().splitlines()[-1])
    require(
        compare(before=seen["before"], after=seen["after"], free_threaded=FREE) is None,
        seen,
    )
    if FREE:
        require(seen == {"before": False, "after": False}, "the pair is wrong")


def test_compare_finds_a_wrong_pair() -> None:
    """Given a wrong pair, the compare function names the fault."""
    require(
        compare(before=True, after=False, free_threaded=False) is not None,
        "the pair is wrong",
    )
    require(
        compare(before=False, after=True, free_threaded=True) is not None,
        "the pair is wrong",
    )
    require(
        compare(before=True, after=True, free_threaded=True) is not None,
        "the pair is wrong",
    )
    require(
        compare(before=True, after=True, free_threaded=False) is None,
        "the pair is wrong",
    )
    require(
        compare(before=False, after=False, free_threaded=True) is None,
        "the pair is wrong",
    )


def test_free_threaded_wheel_runs_the_probe() -> None:
    """Given a free-threaded wheel, when CI tests it, then the fresh-process probe runs."""
    root = Path(__file__).resolve().parents[2]
    workflow = (root / ".github/workflows/wheels.yml").read_text(encoding="utf-8")
    job = workflow.split("\n  freethreaded:\n", 1)[1].split("\n  publish:\n", 1)[0]
    commands = [line for line in job.splitlines() if "python -m pytest " in line]
    require(len(commands) == 1, "expected one free-threaded wheel test command")
    require(
        '"$GITHUB_WORKSPACE"/python/tests/test_gil_probe.py' in commands[0],
        "the installed free-threaded wheel must run the GIL probe tests",
    )
