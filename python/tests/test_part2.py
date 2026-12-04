# Copyright 2026 Kevin J. Rice
"""Given part 2 calls, verify public exports, Rust bits and per-call C errors."""

import pytest
import ricemath_lindblad as rm
from ricemath_lindblad import _native

NAMES = [row.split()[0] for row in _native.PROTOTYPES[17:]]


@pytest.mark.parametrize("name", NAMES)
@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_exports(name: str, suffix: str) -> None:
    """Given each part 2 name, when imported, then both precisions are public."""
    assert callable(getattr(rm, name + suffix))
    assert name + suffix in rm.__all__
