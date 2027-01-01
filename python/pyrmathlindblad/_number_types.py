# Copyright 2026 Kevin J. Rice
"""Numeric input types without importing an optional array package."""

from fractions import Fraction
from typing import Protocol, TypeAlias


class _Float32(Protocol):
    """Structural typing for a NumPy scalar without a NumPy dependency."""

    def __float__(self) -> float:
        """Return the scalar as a Python float."""
        ...

    @property
    def dtype(self) -> object:
        """Return the NumPy scalar dtype."""
        ...


RealInput: TypeAlias = float | int | Fraction | _Float32
