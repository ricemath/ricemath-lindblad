# Copyright 2026 Kevin J. Rice
"""Check numeric dispatch without adding public function names."""

from fractions import Fraction

import pyrmathlindblad as rm
import pytest


def test_fraction_dispatch() -> None:
    """Given rational real inputs, when called, then the rounded native form agrees."""
    actual, expected = [0j] * 4, [0j] * 4
    rm.thermal_state(2, Fraction(1, 2), actual)
    rm.thermal_state(2, 0.5, expected)
    assert actual == expected


def test_large_integer_is_rejected() -> None:
    """Given an inexact double integer, when dispatched, then conversion fails."""
    with pytest.raises((ValueError, OverflowError)):
        rm.thermal_state(2, 2**53 + 1, [0j] * 4)
