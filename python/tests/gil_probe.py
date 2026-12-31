#!/usr/bin/env python3
# Copyright 2026 Kevin J. Rice
"""Print the GIL state before and after the import of the package, as JSON, in a fresh process."""

import importlib
import json
import sys


def gil() -> bool:
    """Return True when the GIL is on (a Python with a lock has no switch to turn it off)."""
    probe = getattr(sys, "_is_gil_enabled", None)
    return True if probe is None else bool(probe())


def compare(*, before: bool, after: bool, free_threaded: bool) -> str | None:
    """Return the fault text of a pair of values, or None when the pair is right."""
    if free_threaded:
        if before or after:
            return f"free-threaded Python: the GIL is {before} before and {after} after the import"
        return None
    if before != after:
        return f"Python with a lock: the value changed from {before} to {after}"
    return None


def main() -> None:
    """Read the value, import the package, read the value again."""
    before = gil()
    importlib.import_module("pyrmathlindblad")

    sys.stdout.write(json.dumps({"before": before, "after": gil()}) + "\n")


if __name__ == "__main__":
    main()
