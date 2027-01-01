# Copyright 2026 Kevin J. Rice
"""Bindings for all 41 ricemath-lindblad functions: pyo3 when present, else ctypes."""

import importlib as _importlib

from . import _errors, _functions, _native
from ._dispatch import _factory as _dispatch_factory

try:
    _pyo3 = _importlib.import_module("._native_pyo3", __name__)
except ImportError:
    _pyo3 = None

BACKEND = "ctypes" if _pyo3 is None else "pyo3"
__version__ = _native.LIB.rm_lindblad_version().decode()
_types = "InvalidInputError LindbladError NoValueError NullPointerError PanicError UnknownError"
_classes = _errors if _pyo3 is None else _pyo3
globals().update((name, getattr(_classes, name)) for name in _types.split())
Kind = _errors.Kind
Model, LibraryNotFoundError = _functions.Model, _native.LibraryNotFoundError
for _row in _native.PROTOTYPES:
    for _suffix in ("", "_f32"):
        _name = _row.split(maxsplit=1)[0] + _suffix
        _function = _functions.factory(_row, _suffix) if _pyo3 is None else getattr(_pyo3, _name)
        _single = (
            _functions.factory(_row, "_f32")
            if _pyo3 is None
            else getattr(_pyo3, _row.split()[0] + "_f32")
        )
        globals()[_name] = _dispatch_factory(_row, _suffix, _function, _single)
__all__: list[str] = []
__all__ += [name for name in globals() if not name.startswith("_")]
