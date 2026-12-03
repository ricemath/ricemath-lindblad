#!/usr/bin/env python3
# Copyright 2026 Kevin J. Rice
"""Given C bindings, compare signatures, per-call errors and native Rust bits."""

import ast
import inspect
import os
import struct
import subprocess
import sys
from pathlib import Path

import pytest
import ricemath_lindblad as rm
from ricemath_lindblad import _functions, _native

ROOT = Path(__file__).resolve().parents[2]


def require(condition: object) -> None:
    """Report an observable contract violation without optimized-away assertions."""
    if not condition:
        pytest.fail("binding contract mismatch")


def test_package() -> None:
    """Given exports, when inspected, then stubs, version and loader agree."""
    tree = ast.parse((ROOT / "python/ricemath_lindblad/__init__.pyi").read_text())
    names = {
        node.name: [a.arg for a in node.args.args]
        for node in tree.body
        if isinstance(node, ast.FunctionDef)
    }
    for name in rm.__all__:
        value = getattr(rm, name)
        if inspect.isfunction(value):
            require(names[name] == list(inspect.signature(value).parameters))
        else:
            require(name in ast.unparse(tree))
    require(f'version = "{rm.__version__}"' in (ROOT / "Cargo.toml").read_text())
    env = {**os.environ, "RICEMATH_LINDBLAD_LIB": str(ROOT / "target/absent-library")}
    result = subprocess.run(
        [sys.executable, "-c", "import ricemath_lindblad"],
        env=env,
        capture_output=True,
        check=False,
        timeout=5,
    )
    require(result.returncode and b"LibraryNotFoundError" in result.stderr)
    require(b"target/release" in result.stderr and b"absent-library" in result.stderr)


# Hex results come from one native Rust run; no oracle or fixture values are typed here.
_path = os.environ.get("RICEMATH_LINDBLAD_RESULTS", ROOT / "target/python/fixture_results.tsv")
ROWS = [
    line.split("\t")
    for line in Path(_path).read_text().splitlines()
    if line.startswith("R\t") and line.split("\t")[3].split(":")[2] in _functions.FUNCTIONS
]


@pytest.mark.parametrize("row", ROWS, ids=lambda row: row[3])
def test_rust_bits(row: list[str]) -> None:
    """Given replay inputs, when called, then bits or error code and field match Rust."""
    _, precision, number, _, encoded, expected, status, field = row
    function, bound = arguments(row)
    try:
        result = function(**{k: bound[k] for k in inspect.signature(function).parameters})
    except rm.LindbladError as exc:
        require((exc.status, exc.name or "-") == (int(status), field))
        require(isinstance(exc, rm.InvalidInputError if exc.kind == 1 else rm.NoValueError))
        require(exc.position == ((exc.status >> 8) - 1 if exc.status >> 8 else None))
        require(bool(exc.reason))
        return
    require(int(status) == 0)
    output = bound["values"] + bound["vectors"] if number == "15" else bound["out"]
    if "out" not in inspect.signature(function).parameters and number != "15":
        output = []
    output = ([result] if result is not None else []) + output
    flattened = [
        part
        for value in output
        for part in ((value.real, value.imag) if isinstance(value, complex) else (value,))
    ]
    # f32 round trips through struct.pack before comparing the Rust f64 transport bits.
    if precision == "f32":
        flattened = [struct.unpack("<f", struct.pack("<f", v))[0] for v in flattened]
    actual = [struct.pack("<d", v)[::-1].hex() for v in flattened]
    require(";".join(actual) == expected)


def arguments(row: list[str]) -> tuple:
    """Translate native replay inputs into caller buffers and model arguments."""
    _, precision, number, _, encoded, _, _, _ = row
    index = int(number)
    data = [struct.unpack("<d", bytes.fromhex(h)[::-1])[0] for h in encoded.split(";")]
    d = int(data.pop(0))
    bound = {"d": d, "n": d}
    for key in ("h", "jumps", "rates") if index in {1, 2, 3, 4, 6, 7} else ():
        n = int(data.pop(0)) * (1 if key == "rates" else 2)
        bound[key], data = data[:n], data[n:]
    if "h" in bound:
        bound["model"] = rm.Model(d, *(convert(bound[k]) for k in ("h", "jumps")), bound["rates"])
    if row[3].split(":")[2] == "apply_jump":
        bound["which"] = int(data.pop(0))
    row_spec = _native.PROTOTYPES[index]
    function = getattr(rm, row_spec.split()[0] + ("_f32" if precision == "f32" else ""))
    for key in inspect.signature(function).parameters:
        if key in bound or key in {"out", "work", "values", "vectors"}:
            continue
        if key in {"t", "tol"}:
            bound[key] = data.pop(0)
        else:
            n = d if key == "psi" else d * d
            if (key, number) in {
                ("a", "0"),
                ("rho0", "4"),
                ("op", "8"),
                ("rho", "14"),
                ("rho", "16"),
            }:
                n = int(data.pop(0))
            bound[key], data = convert(data[: 2 * n]), data[2 * n :]
    count = {
        "liouvillian": d**4,
        "normalize_ket": d,
        "apply_jump": d,
        "hermitian_eigenvalues": d,
        "jump_probabilities": len(bound.get("rates", [])),
    }.get(row_spec.split()[0], d * d)
    bound.update(
        out=[0j] * count,
        work=[0j] * (12 * d * d),
        values=[0.0] * d,
        vectors=[0j] * (d * d),
    )
    if index in {6, 12}:
        bound["out"] = [0.0] * count
    return function, bound


def convert(values: list[float]) -> list[complex]:
    """Convert interleaved components to Python complex values."""
    return [complex(r, i) for r, i in zip(values[::2], values[1::2], strict=True)]
