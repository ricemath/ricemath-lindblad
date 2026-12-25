#!/usr/bin/env python3
# Copyright 2026 Kevin J. Rice
"""Four threads replay the rows with the bits of one thread; the import keeps the GIL off."""

import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor

import pytest
from test_replay import read_rows, require
from test_threads import snapshot


def test_four_threads_equal_one_thread_bits() -> None:
    """Given the replay rows, when 4 threads run them, then each result has the serial bits."""
    rows, count = read_rows()
    require(len(rows) == count and count > 0, "END count")
    serial = [snapshot(row) for row in rows]
    with ThreadPoolExecutor(max_workers=4) as pool:
        runs = [list(pool.map(snapshot, rows)) for _ in range(4)]
    for number, run in enumerate(runs):
        require(
            run == serial,
            f"run {number} with 4 threads differs from the serial bits",
        )


def test_import_keeps_the_gil_off() -> None:
    """Given the GIL is off before the import, when the module loads, then it is still off."""
    done = subprocess.run(
        [
            sys.executable,
            "-c",
            (
                "import sys\n"
                "check = getattr(sys, '_is_gil_enabled', None)\n"
                "if check is None or check():\n"
                "    print('skip')\n"
                "else:\n"
                "    import pyrmathlindblad\n"
                "    assert not sys._is_gil_enabled(), 'the import turned the GIL on'\n"
                "    print('off')\n"
            ),
        ],
        capture_output=True,
        text=True,
        timeout=60,
        check=False,
    )
    require(done.returncode == 0, done.stdout + done.stderr)
    if done.stdout.strip() == "skip":
        pytest.skip(
            "the GIL is on before the import, or this Python has no _is_gil_enabled",
        )
