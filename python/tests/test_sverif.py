#!/usr/bin/env python3
# Copyright 2026 Kevin J. Rice
"""SVERIF D5.9 to D5.12: ctypes contract checks against the core results of tests/sverif.rs."""

from pathlib import Path

import pyrmathlindblad as rm
import pytest
from pyrmathlindblad import _errors, _functions, _native
from test_replay import FUNCTIONS, Row, arguments, decode_bits, require

ROOT = Path(__file__).resolve().parents[2]
KINDS = {1: "InvalidInputError", 2: "NoValueError", 3: "NullPointerError", 4: "PanicError"}
KINDS[5] = "UnknownError"
OPERATIONS = 41
# A value row and an error row for each operation in two precisions.
WITNESSES = 4 * OPERATIONS


def run(precision: str, name: str, encoded: str) -> tuple[int, str, str, list[float]]:
    """Call the ctypes binding once; return kind, field, reason and the flattened outputs."""
    row = Row(precision, 0, name, encoded, "-", 0, "-", name)
    _, args, kwargs = arguments(row)
    # The factory is the ctypes route even when a pyo3 module is installed.
    suffix = "_f32" if precision == "f32" else ""
    declaration = next(d for d in _native.PROTOTYPES if d.split()[0] == name)
    function = _functions.factory(declaration, suffix)
    try:
        result = function(*args, **kwargs)
    except _errors.LindbladError as error:
        require(type(error).__name__ == KINDS[error.status & 255], name)
        require(error.kind == _errors.Kind(error.status & 255), name)
        return int(error.kind), error.name or "-", error.reason, []
    output = [] if result is None else [result]
    if name == "hermitian_eigensystem":
        output += kwargs["values"] + kwargs["vectors"]
    else:
        output += kwargs.get("out", [])
    parts = [
        part
        for value in output
        for part in ((value.real, value.imag) if isinstance(value, complex) else (value,))
    ]
    return 0, "-", "-", parts


def test_core_parity() -> None:
    """Given the core results, when ctypes runs them, then bits, shapes and errors agree."""
    path = ROOT / "target/sverif/core.tsv"
    require(path.is_file(), "run cargo test --test sverif first")
    witnessed = set()
    for line in path.read_text(encoding="utf-8").splitlines():
        precision, name, encoded, kind, field, reason, values, _ = line.split("\t")
        got = run(precision, name, encoded)
        require(got[:3] == (int(kind), field, reason), (precision, name, got[:3]))
        # Bit comparison keeps signed zeros and component signs.
        expected = [value.hex() for value in decode_bits(values)]
        require([float(value).hex() for value in got[3]] == expected, (precision, name))
        witnessed.add((precision, name, kind == "0"))
    require(len(witnessed) == WITNESSES, len(witnessed))


def test_declared_surface() -> None:
    """Given the declarations, when listed, then 41 operations exist in both precisions."""
    names = [declaration.split()[0] for declaration in _native.PROTOTYPES]
    require(sorted(names) == sorted(FUNCTIONS), names)
    require(len(set(names)) == OPERATIONS, names)
    for name in names:
        require(callable(getattr(rm, name)) and callable(getattr(rm, name + "_f32")), name)
    require([kind.value for kind in rm.Kind] == list(range(6)), list(rm.Kind))
    require(bool(rm.__version__) and issubclass(rm.LibraryNotFoundError, OSError), rm.__version__)


@pytest.mark.parametrize("status", list(KINDS))
def test_status_to_exception(status: int) -> None:
    """Given each C status, also panic and unknown, when checked, then its class is raised."""
    detail = _native.Detail()
    detail.field, detail.reason, detail.set, detail.expected = b"d", b"why", 1, 9
    with pytest.raises(_errors.LindbladError) as raised:
        _errors.check(status + 256, detail)
    error = raised.value
    require(type(error).__name__ == KINDS[status], status)
    found = (error.name, error.reason, error.position, vars(error)["expected"])
    require(found == ("d", "why", 0, 9), found)
    require(not hasattr(error, "found"), status)
