# Copyright 2026 Kevin J. Rice
"""Standard-library ctypes bindings for all 41 ricemath-lindblad functions."""

from . import _errors, _functions, _native

__version__ = _native.LIB.rm_lindblad_version().decode()
_types = (
    "InvalidInputError Kind LindbladError NoValueError NullPointerError PanicError UnknownError"
)
globals().update((name, getattr(_errors, name)) for name in _types.split())
Model, LibraryNotFoundError = _functions.Model, _native.LibraryNotFoundError
for _row in _native.PROTOTYPES:
    for _suffix in ("", "_f32"):
        _function = _functions.factory(_row, _suffix)
        globals()[_function.__name__] = _function
__all__: list[str] = []
__all__ += [name for name in globals() if not name.startswith("_")]
