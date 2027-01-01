# Copyright 2026 Kevin J. Rice
"""Checked scalar dispatch, keeping plain work in the selected backend."""

import ctypes as ct
import inspect
import math
import sys
from collections.abc import Callable
from fractions import Fraction
from functools import wraps
from typing import SupportsFloat, TypeGuard

from . import _errors, _functions, _native
from ._number_forms import FORMS


def _is_float32(value: object) -> TypeGuard[SupportsFloat]:
    """Recognize the optional scalar only when NumPy is already imported."""
    numpy = sys.modules.get("numpy")
    return numpy is not None and isinstance(value, numpy.float32)


def _checked_float(value: object) -> float:
    """Refuse booleans and integers that double precision would round."""
    if isinstance(value, bool):
        message = "bool is not a real-number input"
        raise TypeError(message)
    if not isinstance(value, (float, int, Fraction)) and not _is_float32(value):
        message = "expected float, int, Fraction or numpy.float32"
        raise TypeError(message)
    result = float(value)
    if isinstance(value, int) and (not math.isfinite(result) or int(result) != value):
        message = "integer is not representable in double precision"
        raise ValueError(message)
    if isinstance(value, Fraction) and value.denominator == 1:
        return _checked_float(value.numerator)
    return result


def _ratio(value: object) -> _native.Ratio:
    """Convert normalized fractions to the signed 64-bit C ratio ABI."""
    checked = _checked_float(value)
    fraction = Fraction(value) if isinstance(value, (float, int, Fraction)) else Fraction(checked)
    if not all(-(2**63) <= part < 2**63 for part in (fraction.numerator, fraction.denominator)):
        message = "ratio numerator and denominator must fit signed 64-bit integers"
        raise OverflowError(message)
    return _native.Ratio(fraction.numerator, fraction.denominator)


def _factory(row: str, suffix: str, plain: Callable, single: Callable) -> Callable:
    """Create one wrapper from generated routes and the existing signature."""
    name = row.split(maxsplit=1)[0]
    scalars, ratio_name, _ = FORMS[name]
    if not scalars:
        return plain
    signature = inspect.signature(_functions.factory(row, suffix))
    ratio_call = _functions.factory(row, "_ratio") if ratio_name else None

    @wraps(plain)
    def dispatch(*args: object, **kwargs: object) -> object:
        bound = signature.bind(*args, **kwargs)
        values = [bound.arguments[key] for key in scalars]
        converted = [_checked_float(value) for value in values]
        use_single = suffix == "_f32" or all(_is_float32(value) for value in values)
        use_ratio = (
            not use_single
            and ratio_call is not None
            and any(isinstance(value, (int, Fraction)) for value in values)
            and not any(isinstance(value, float) or _is_float32(value) for value in values)
        )
        if use_single:
            if any(math.isfinite(v) and not math.isfinite(ct.c_float(v).value) for v in converted):
                message = "real input exceeds the range of f32"
                raise OverflowError(message)
            function = single
        elif use_ratio and ratio_call is not None:
            converted = [_ratio(value) for value in values]
            function = ratio_call
        else:
            function = plain
        for key, value in zip(scalars, converted, strict=True):
            bound.arguments[key] = value
        try:
            return function(*bound.args, **bound.kwargs)
        except _errors.LindbladError as error:
            module = sys.modules.get(f"{__package__}._native_pyo3")
            if module is None:
                raise
            translated = getattr(module, type(error).__name__)(str(error))
            translated.__dict__.update(vars(error))
            raise translated from error

    return dispatch
