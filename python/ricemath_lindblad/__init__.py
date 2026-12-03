# Copyright 2026 Kevin J. Rice
"""Standard-library ctypes bindings for ricemath-lindblad."""

from . import _errors, _functions, _native

__version__ = _native.LIB.rm_lindblad_version().decode()
_types = (
    "InvalidInputError Kind LindbladError NoValueError NullPointerError PanicError UnknownError"
)
globals().update((name, getattr(_errors, name)) for name in _types.split())
Model, LibraryNotFoundError = _functions.Model, _native.LibraryNotFoundError
__all__ = ["Model", "LibraryNotFoundError", *_types.split()]
for _row in _functions.FUNCTIONS.values():
    for _suffix in ("", "_f32"):
        _function = _functions.factory(_row, _suffix)
        globals()[_function.__name__] = _function
        __all__ += [str(_function.__name__)]
