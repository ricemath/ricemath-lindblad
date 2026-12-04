#!/usr/bin/env python3
# Copyright 2026 Kevin J. Rice
"""Given part 2 calls, verify public exports, Rust bits and per-call C errors."""

import ast
import ctypes as ct
import inspect
import os
import struct
from collections import Counter
from itertools import starmap
from operator import itemgetter
from pathlib import Path
from typing import cast

import pytest
import ricemath_lindblad as rm
from ricemath_lindblad import _functions, _native

MIN_VALID = 2
NAMES = [row.split()[0] for row in _native.PROTOTYPES[17:]]


def require(condition: object) -> None:
    """Fail when a binding contract is not met, even under optimized Python."""
    if not condition:
        pytest.fail("binding contract mismatch")


@pytest.mark.parametrize("name", NAMES)
@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_exports(name: str, suffix: str) -> None:
    """Given each part 2 name, when imported, then both precisions are public."""
    require(callable(getattr(rm, name + suffix)))
    require(name + suffix in vars(rm)["__all__"])
    require(name not in _functions.FUNCTIONS)


# Hex bit patterns come from one run of the Rust core through fixture_results.
# The gate generates this transport; no oracle values are copied or typed here.
ROOT = Path(__file__).resolve().parents[2]
RESULTS = Path(
    os.environ.get("RICEMATH_LINDBLAD_RESULTS", ROOT / "target/python/fixture_results.tsv"),
)
ROWS = [
    line.split("\t")
    for line in RESULTS.read_text().splitlines()
    if line.startswith("R\t") and int(line.split("\t")[2]) in range(17, 41)
]


def test_coverage_and_stubs() -> None:
    """Given replay rows, when counted, then every precision has two valid inputs and a stub."""
    coverage = Counter((r[1], r[3].split(":")[2]) for r in ROWS if r[6] == "0")
    tree = ast.parse((ROOT / "python/ricemath_lindblad/__init__.pyi").read_text())
    stubs = {
        n.name: [a.arg for a in n.args.args] for n in tree.body if isinstance(n, ast.FunctionDef)
    }
    for name in NAMES:
        for precision, suffix in (("f64", ""), ("f32", "_f32")):
            require(coverage[precision, name] >= MIN_VALID)
            actual = list(inspect.signature(getattr(rm, name + suffix)).parameters)
            require(stubs[name + suffix] == actual)


def arguments(row: list[str]) -> tuple:
    """Decode Rust replay inputs independently of the Python marshalling factory."""
    _, precision, number, _, encoded, expected, _, _ = row
    index = int(number)
    data = [struct.unpack("<d", bytes.fromhex(h)[::-1])[0] for h in encoded.split(";")]

    def scalar() -> float:
        return data.pop(0)

    def vector(count: int) -> list[complex]:
        values, data[:] = data[: 2 * count], data[2 * count :]
        return list(starmap(complex, zip(values[::2], values[1::2], strict=True)))

    bound = {}
    d = int(scalar()) if index in range(36) else 2
    bound["d"] = d
    if index in range(27, 36):
        h, jumps = vector(int(scalar())), vector(int(scalar()))
        count = int(scalar())
        rates, data[:] = data[:count], data[count:]
        bound["model"] = rm.Model(d, h, jumps, rates)
    function = getattr(
        rm,
        _native.PROTOTYPES[index].split()[0] + ("_f32" if precision == "f32" else ""),
    )
    for key in inspect.signature(function).parameters:
        if key in bound or key in {"out", "work"}:
            continue
        if key == "alpha":
            bound[key] = complex(scalar(), scalar())
        elif key in {"rho0", "psi", "psi0", "h1", "a", "b", "rho"}:
            bound[key] = vector(len(data) // 2 if number == "39" else int(scalar()))
        elif key == "uniforms":
            bound[key], data[:] = data.copy(), []
        else:
            bound[key] = int(scalar()) if key == "steps" else scalar()
    small = max(1, min(d, 16))
    count = {21: small, 34: small, 35: small, 27: small**4, 39: 3}.get(index, small**2)
    if number == "30":
        count = int(scalar())
    bound.update(out=[0] * count, work=[0] * (4 * small**4 + 2 * small**2))
    require(not data)
    return function, bound, expected


@pytest.mark.parametrize("row", ROWS, ids=itemgetter(3))
def test_rust_bits(row: list[str]) -> None:
    """Given native replay inputs, when called, then result bits and error fields match Rust."""
    function, bound, expected = arguments(row)
    kwargs = {
        k: tuple(bound[k]) if isinstance(bound[k], list) and k not in {"out", "work"} else bound[k]
        for k in inspect.signature(function).parameters
    }
    if row[6] != "0":
        with pytest.raises(rm.LindbladError) as caught:
            function(**kwargs)
        error = caught.value
        require((error.status, error.name or "-") == (int(row[6]), row[7]))
        require(isinstance(error, rm.InvalidInputError if error.kind == 1 else rm.NoValueError))
        require(error.position == ((error.status >> 8) - 1 if error.status >> 8 else None))
        require(error.reason)
        return
    result = function(**kwargs)
    output = ([result] if result is not None else []) + (bound["out"] if "out" in kwargs else [])
    flattened = [
        part for v in output for part in ((v.real, v.imag) if isinstance(v, complex) else (v,))
    ]
    # f32 values round trip with struct.pack("<f", v) before the f64 hex transport comparison.
    if row[1] == "f32":
        flattened = [struct.unpack("<f", struct.pack("<f", v))[0] for v in flattened]
    require(";".join(struct.pack("<d", v)[::-1].hex() for v in flattened) == expected)


@pytest.mark.parametrize("suffix", ["", "_f32"])
@pytest.mark.parametrize(
    ("name", "invalid"),
    [
        ("destroy", {"d": 0}),
        ("propagator", {"t": float("nan")}),
        ("qubit_relaxation", {"gamma1": -1}),
        ("evolve_rk4", {"steps": 0}),
        ("steady_state", {"out": []}),
        ("no_jump_evolve", {"t": -1}),
    ],
)
def test_c_error_detail(name: str, invalid: dict, suffix: str) -> None:
    """Given an invalid call per module, when raised, then every field equals direct C detail."""
    bound = {
        "d": 2,
        "h": [0, 0, 0, 1],
        "jumps": [0, 1, 0, 0],
        "rates": [1],
        "t": 1,
        "steps": 4,
        "gamma1": 1,
        "gamma_phi": 0,
        "omega": 1,
        "rho0": [0.5, 0.25j, -0.25j, 0.5],
        "psi": [0, 1],
        "out": [7j] * 16,
        "work": [9j] * 72,
    }
    bound.update(invalid)
    model = rm.Model(*(bound[k] for k in ("d", "h", "jumps", "rates")))
    function = getattr(rm, name + suffix)
    kwargs = {
        k: model if k == "model" else bound[k] for k in inspect.signature(function).parameters
    }
    comp = cast("type[ct.Structure]", _native.C32 if suffix else _native.Complex)
    real = ct.c_float if suffix else ct.c_double
    row = next(r for r in _native.PROTOTYPES if r.split()[0] == name)
    native = []
    for key, kind in _native.fields(row):
        if key.endswith("_len"):
            native.append(len(bound[key[:-4]]))
        elif kind in {"s", "r"}:
            native.append(bound[key])
        elif key not in bound:
            native.append(real())
        else:
            values = bound[key]
            element = real if kind == "v" else comp
            entries = [v if kind == "v" else comp(complex(v).real, complex(v).imag) for v in values]
            native.append((element * max(1, len(entries)))(*entries))
    detail = _native.Detail()
    status = getattr(_native.LIB, "rm_lindblad_" + name + suffix)(*native, ct.byref(detail))
    require(status != 0)
    before = {k: list(v) for k, v in kwargs.items() if isinstance(v, list)}
    with pytest.raises(rm.InvalidInputError) as caught:
        function(**kwargs)
    error = caught.value
    actual = (error.status, error.name, error.reason, error.position)
    expected = (status, detail.field.decode(), detail.reason.decode(), (status >> 8) - 1)
    require(actual == expected)
    for bit, field in enumerate(["expected", "found", "index", "expected_value", "found_value"]):
        require(hasattr(error, field) == bool(detail.set & (1 << bit)))
        if detail.set & (1 << bit):
            require(getattr(error, field) == getattr(detail, field))
    require(all(kwargs[k] == v for k, v in before.items()))
