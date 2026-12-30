# Copyright 2026 Kevin J. Rice
"""The compiled module does not turn the GIL on: a fresh process reads it before and after."""

import json
import os
import subprocess
import sys
import sysconfig
from pathlib import Path

import pyrmathlindblad
from gil_probe import compare

PROBE = Path(__file__).resolve().with_name("gil_probe.py")
FREE = bool(sysconfig.get_config_var("Py_GIL_DISABLED"))


def test_fresh_process_keeps_the_gil_state() -> None:
    """Given a fresh process, the two readings are the same, and False on a free-threaded Python."""
    package = str(Path(pyrmathlindblad.__file__).resolve().parent.parent)
    env = {**os.environ, "PYTHONPATH": package}
    done = subprocess.run(  # noqa: S603
        [sys.executable, str(PROBE)], capture_output=True, text=True, env=env, check=False
    )
    assert done.returncode == 0, f"exit {done.returncode}: {done.stderr}"
    seen = json.loads(done.stdout.strip().splitlines()[-1])
    assert compare(seen["before"], seen["after"], free_threaded=FREE) is None, seen
    if FREE:
        assert seen == {"before": False, "after": False}


def test_compare_finds_a_wrong_pair() -> None:
    """Given a wrong pair, the compare function names the fault."""
    assert compare(True, False, free_threaded=False) is not None
    assert compare(False, True, free_threaded=True) is not None
    assert compare(True, True, free_threaded=True) is not None
    assert compare(True, True, free_threaded=False) is None
    assert compare(False, False, free_threaded=True) is None
