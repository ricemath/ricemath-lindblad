#!/usr/bin/env python3
# Copyright 2026 Kevin J. Rice
"""Feature pyo3_errors.feature: the pyo3 classes equal the ctypes classes of _errors.py."""

import importlib.machinery
import importlib.util
import os
import shutil
import subprocess
from pathlib import Path
from types import ModuleType

import pytest
from pyrmlindblad import _errors, _native

ROOT = Path(__file__).resolve().parents[2]
NAME = "pyrmlindblad._native_pyo3"
# The private test hooks of the module; they are not public functions.
HOOKS = {"status": "_raise_status", "core": "_raise_core", "class": "_class_for_status"}
CLASSES = [
    "LindbladError",
    "InvalidInputError",
    "NoValueError",
    "NullPointerError",
    "PanicError",
    "UnknownError",
]
STATUSES = [1, 2, 3, 4, 5, 1 | 256, 1 | 3 * 256, 3 | 2 * 256]


def require(condition: object) -> None:
    """Report an observable contract violation without optimized-away assertions."""
    if not condition:
        pytest.fail("pyo3 error contract mismatch")


@pytest.fixture(scope="module")
def native() -> ModuleType:
    """Build python/pyo3 when needed and load it as pyrmlindblad._native_pyo3."""
    target = ROOT / "target" / "pyo3"
    path = Path(os.environ.get("RICEMATH_LINDBLAD_PYO3", target / "release" / "lib_native_pyo3.so"))
    if not path.exists():
        program = shutil.which("cargo") or str(Path.home() / ".cargo" / "bin" / "cargo")
        manifest = str(ROOT / "python" / "pyo3" / "Cargo.toml")
        subprocess.run(
            [
                program,
                "build",
                "--offline",
                "--locked",
                "-j",
                "2",
                "--release",
                "--manifest-path",
                manifest,
                "--target-dir",
                str(target),
            ],
            check=True,
            timeout=55,
        )
    loader = importlib.machinery.ExtensionFileLoader(NAME, str(path))
    spec = importlib.util.spec_from_file_location(NAME, path, loader=loader)
    if spec is None:
        pytest.fail("no module spec for the pyo3 library")
    module = importlib.util.module_from_spec(spec)
    loader.exec_module(module)
    return module


def ctypes_error(status: int, field: str, reason: str) -> _errors.LindbladError:
    """Return the exception that the ctypes layer raises for a status and detail."""
    detail = _native.Detail(code=status, field=field.encode(), reason=reason.encode())
    with pytest.raises(_errors.LindbladError) as caught:
        _errors.check(status, detail)
    return caught.value


def pyo3_error(native: ModuleType, status: int, field: str, reason: str) -> BaseException:
    """Return the exception that the pyo3 module raises for a status and detail."""
    with pytest.raises(native.LindbladError) as caught:
        raise getattr(native, HOOKS["status"])(status, field, reason)
    return caught.value


def fields(error: BaseException) -> dict[str, object]:
    """Return the instance fields, with the kind as a plain number."""
    found = dict(vars(error))
    found["kind"] = int(found["kind"])
    return found


def test_error_classes_match_the_ctypes_layer(native: ModuleType) -> None:
    """Given the module, when each class is looked up, then name, bases and status agree."""
    for name in CLASSES:
        ours, theirs = getattr(native, name), getattr(_errors, name)
        require(ours.__name__ == theirs.__name__ == name)
        require(ours.__module__ == NAME)
        require([b.__name__ for b in ours.__bases__] == [b.__name__ for b in theirs.__bases__])
        require([b.__name__ for b in ours.__mro__] == [b.__name__ for b in theirs.__mro__])
    for status in STATUSES:
        theirs = ctypes_error(status, "rho", "is not finite")
        ours = pyo3_error(native, status, "rho", "is not finite")
        require(getattr(native, HOOKS["class"])(status).__name__ == type(theirs).__name__)
        require(fields(ours) == fields(theirs))
        require(ours.status == status)


def test_status_maps_to_the_same_class(native: ModuleType) -> None:
    """Given each C status, when the Rust error is mapped, then class and message agree."""
    for status in STATUSES:
        theirs = ctypes_error(status, "out", "is too short")
        ours = pyo3_error(native, status, "out", "is too short")
        require(type(ours).__name__ == type(theirs).__name__)
        require(str(ours) == str(theirs))
        require(isinstance(ours, native.LindbladError))
    for variant, position in [(0, None), (0, 0), (0, 2), (1, None)]:
        with pytest.raises(native.LindbladError) as caught:
            raise getattr(native, HOOKS["core"])(variant, position)
        ours = caught.value
        theirs = ctypes_error(ours.status, ours.name, ours.reason)
        require(ours.status & 255 == (1 if variant == 0 else 2))
        require(ours.position == position)
        require(type(ours).__name__ == type(theirs).__name__)
        require(str(ours) == str(theirs))
        require(fields(ours) == fields(theirs))
