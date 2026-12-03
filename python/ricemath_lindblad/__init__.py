"""Standard-library ctypes bindings for ricemath-lindblad."""

from . import _errors, _functions, _native

__version__ = _native.LIB.rm_lindblad_version().decode()
__all__ = ["Model", "LibraryNotFoundError", "Kind", "LindbladError", "InvalidInputError",
           "NoValueError", "NullPointerError", "PanicError", "UnknownError"]
Model = _functions.Model
LibraryNotFoundError = _native.LibraryNotFoundError
for _name in __all__[2:]:
    globals()[_name] = getattr(_errors, _name)
for _row in _functions.FUNCTIONS.values():
    for _suffix in ("", "_f32"):
        _function = _functions.factory(_row, _suffix)
        globals()[_function.__name__] = _function
        __all__.append(_function.__name__)
