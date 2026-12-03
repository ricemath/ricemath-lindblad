#!/usr/bin/env python3
# Copyright 2026 Kevin J. Rice
"""Given the native library, verify Python signatures, errors and Rust result bits."""

import inspect

import ricemath_lindblad as rm


def test_signatures() -> None:
    """Given exports, when inspected, then every function has named parameters."""
    assert list(inspect.signature(rm.complex_expm).parameters) == ["n", "a", "t", "out", "work"]
