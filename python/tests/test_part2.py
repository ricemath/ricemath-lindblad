# Copyright 2026 Kevin J. Rice
"""Given part 2 calls, verify public exports, Rust bits and per-call C errors."""

import ast
import ctypes as ct
import inspect
import os
import struct
from collections import Counter
from pathlib import Path

import pytest
import ricemath_lindblad as rm
from ricemath_lindblad import _native

NAMES = [row.split()[0] for row in _native.PROTOTYPES[17:]]


@pytest.mark.parametrize("name", NAMES)
@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_exports(name: str, suffix: str) -> None:
    """Given each part 2 name, when imported, then both precisions are public."""
    assert callable(getattr(rm, name + suffix))
    assert name + suffix in rm.__all__


# Hex bit patterns come from one run of the Rust core through fixture_results.
# The gate generates this transport; no oracle values are copied or typed here.
ROOT = Path(__file__).resolve().parents[2]
RESULTS = Path(os.environ.get("RICEMATH_LINDBLAD_RESULTS", ROOT / "target/python/fixture_results.tsv"))
ROWS = [
    line.split("\t")
    for line in RESULTS.read_text().splitlines()
    if line.startswith("R\t") and int(line.split("\t")[2]) >= 17
]


def test_coverage_and_stubs() -> None:
    """Given replay rows, when counted, then every precision has two valid inputs and a stub."""
    coverage = Counter((r[1], r[3].split(":")[2]) for r in ROWS if r[6] == "0")
    tree = ast.parse((ROOT / "python/ricemath_lindblad/__init__.pyi").read_text())
    stubs = {
        n.name: [a.arg for a in n.args.args] for n in tree.body if isinstance(n, ast.FunctionDef)
    }
    for name in NAMES:
        for precision, suffix in [("f64", ""), ("f32", "_f32")]:
            assert coverage[precision, name] >= 2
            assert stubs[name + suffix] == list(inspect.signature(getattr(rm, name + suffix)).parameters)


def arguments(row: list[str]) -> tuple:
    """Decode Rust replay inputs independently of the Python marshalling factory."""
    _, precision, number, _, encoded, expected, _, _ = row
    index = int(number)
    data = [struct.unpack("<d", bytes.fromhex(h)[::-1])[0] for h in encoded.split(";")]

    def scalar() -> float:
        return data.pop(0)

    def vector(count: int) -> list[complex]:
        values, data[:] = data[: 2 * count], data[2 * count :]
        return [complex(r, i) for r, i in zip(values[::2], values[1::2], strict=True)]

    bound = {}
    d = int(scalar()) if index < 36 else 2
    if index < 27:
        bound["d"] = d
    if 27 <= index <= 35:
        h, jumps = vector(int(scalar())), vector(int(scalar()))
        count = int(scalar())
        rates, data[:] = data[:count], data[count:]
        bound["model"] = rm.Model(d, h, jumps, rates)
    function = getattr(rm, _native.PROTOTYPES[index].split()[0] + ("_f32" if precision == "f32" else ""))
    for key in inspect.signature(function).parameters:
        if key in bound or key in {"out", "work"}:
            continue
        if key == "alpha":
            bound[key] = complex(scalar(), scalar())
        elif key in {"rho0", "psi", "psi0", "h1", "a", "b", "rho"}:
            bound[key] = vector(len(data) // 2 if index == 39 else int(scalar()))
        elif key == "uniforms":
            bound[key], data[:] = data[:], []
        else:
            bound[key] = int(scalar()) if key == "steps" else scalar()
    small = max(1, min(d, 16))
    count = small if index in {21, 34, 35} else small**4 if index == 27 else 3 if index == 39 else small**2
    if index == 30:
        count = int(scalar())
    bound.update(out=[0] * count, work=[0] * (4 * small**4 + 2 * small**2))
    assert not data
    return function, bound, expected


@pytest.mark.parametrize("row", ROWS, ids=lambda row: row[3])
def test_rust_bits(row: list[str]) -> None:
    """Given native replay inputs, when called, then result bits and error fields match Rust."""
    function, bound, expected = arguments(row)
    kwargs = {k: bound[k] for k in inspect.signature(function).parameters}
    if row[6] != "0":
        with pytest.raises(rm.LindbladError) as caught:
            function(**kwargs)
        error = caught.value
        assert (error.status, error.name or "-") == (int(row[6]), row[7])
        assert isinstance(error, rm.InvalidInputError if error.kind == 1 else rm.NoValueError)
        assert error.position == ((error.status >> 8) - 1 if error.status >> 8 else None)
        assert error.reason
        return
    result = function(**kwargs)
    output = ([result] if result is not None else []) + (bound["out"] if "out" in kwargs else [])
    flattened = [
        part for v in output for part in ((v.real, v.imag) if isinstance(v, complex) else (v,))
    ]
    # f32 values round trip with struct.pack("<f", v) before the f64 hex transport comparison.
    if row[1] == "f32":
        flattened = [struct.unpack("<f", struct.pack("<f", v))[0] for v in flattened]
    assert ";".join(struct.pack("<d", v)[::-1].hex() for v in flattened) == expected
