#!/usr/bin/env python3
# Copyright 2026 Kevin J. Rice
"""Replay every native fixture row through the public Python bindings with equal bits."""

import importlib
import inspect
import os
import re
import struct
import sysconfig
from collections.abc import Callable
from dataclasses import dataclass, replace
from pathlib import Path
from typing import cast

import pyrmathlindblad as rm
import pytest
from test_part1 import convert

# Layout: i integer, r real, z complex, c counted complex slice, v remaining
# complex slice, u remaining real slice, m counted model. Integer positions refer
# to public positional arguments, after each model has been decoded as one value.
CASE_PARTS = 4
MAX_COUNT = 16_777_216

FUNCTIONS = {
    "complex_expm": (rm.complex_expm, "icr", (0,)),
    "lindblad_rhs": (rm.lindblad_rhs, "mv", ()),
    "liouvillian": (rm.liouvillian, "m", ()),
    "effective_hamiltonian": (rm.effective_hamiltonian, "m", ()),
    "evolve_adaptive": (rm.evolve_adaptive, "mcrr", ()),
    "normalize_ket": (rm.normalize_ket, "iv", (0,)),
    "jump_probabilities": (rm.jump_probabilities, "mv", ()),
    "apply_jump": (rm.apply_jump, "miv", (1,)),
    "expectation": (rm.expectation, "icv", (0,)),
    "trace_of": (rm.trace_of, "iv", (0,)),
    "hermiticity_defect": (rm.hermiticity_defect, "iv", (0,)),
    "purity_of": (rm.purity_of, "iv", (0,)),
    "hermitian_eigenvalues": (rm.hermitian_eigenvalues, "iv", (0,)),
    "von_neumann_entropy": (rm.von_neumann_entropy, "iv", (0,)),
    "trace_distance": (rm.trace_distance, "icv", (0,)),
    "hermitian_eigensystem": (rm.hermitian_eigensystem, "iv", (0,)),
    "state_fidelity": (rm.state_fidelity, "icv", (0,)),
    "destroy": (rm.destroy, "i", (0,)),
    "create": (rm.create, "i", (0,)),
    "number_operator": (rm.number_operator, "i", (0,)),
    "thermal_state": (rm.thermal_state, "ir", (0,)),
    "coherent_ket": (rm.coherent_ket, "iz", (0,)),
    "spin_z": (rm.spin_z, "i", (0,)),
    "spin_raise": (rm.spin_raise, "i", (0,)),
    "spin_lower": (rm.spin_lower, "i", (0,)),
    "spin_x": (rm.spin_x, "i", (0,)),
    "spin_y": (rm.spin_y, "i", (0,)),
    "propagator": (rm.propagator, "mr", ()),
    "evolve_exact": (rm.evolve_exact, "mcr", ()),
    "two_time_correlation": (rm.two_time_correlation, "mcccr", ()),
    "correlation_series": (rm.correlation_series, "mcccri", ()),
    "evolve_rk4": (rm.evolve_rk4, "mcri", (3,)),
    "evolve_rk4_driven": (rm.evolve_rk4_driven, "mcrcri", (5,)),
    "steady_state": (rm.steady_state, "m", ()),
    "no_jump_evolve": (rm.no_jump_evolve, "mcr", ()),
    "jump_trajectory": (rm.jump_trajectory, "mcru", ()),
    "qubit_relaxation": (rm.qubit_relaxation, "rrrcr", ()),
    "driven_qubit_steady_state": (rm.driven_qubit_steady_state, "rrrr", ()),
    "qubit_thermal_relaxation": (rm.qubit_thermal_relaxation, "rrrrcr", ()),
    "bloch_vector": (rm.bloch_vector, "v", ()),
    "bloch_state": (rm.bloch_state, "rrr", ()),
}


def require(condition: object, message: object) -> None:
    """Fail with context even when Python assertions are optimized away."""
    if not condition:
        pytest.fail(str(message))


@dataclass(frozen=True)
class Row:
    """One immutable native transport record, safe to share between replay workers."""

    precision: str
    number: int
    case: str
    arguments: str
    expected: str
    status: int
    field: str

    name: str


def decode_bits(encoded: str) -> list[float]:
    """Decode f64 transport words, including signed zero and nonfinite values."""
    if encoded == "-":
        return []
    words = encoded.split(";")
    require(all(re.fullmatch("[0-9a-f]{16}", word) for word in words), encoded)
    return [struct.unpack(">d", bytes.fromhex(word))[0] for word in words]


def decode_line(line: str) -> Row:
    """Validate and decode an R line without loading a file or calling the package."""
    tag, precision, number, case, arguments, expected, status, field = line.split("\t")
    require(tag == "R" and precision in {"f32", "f64"}, line)
    require(number.isdecimal() and status.isdecimal(), line)
    require(len(case.split(":")) == CASE_PARTS, case)
    decode_bits(arguments)
    decode_bits(expected)
    return Row(
        precision,
        int(number),
        case,
        arguments,
        expected,
        int(status),
        field,
        case.split(":")[2],
    )


def read_rows() -> tuple[list[Row], int]:
    """Require the gate-generated stream and return its rows and declared count."""
    selected = os.environ.get("RICEMATH_LINDBLAD_RESULTS")
    if not selected:
        pytest.fail("RICEMATH_LINDBLAD_RESULTS must name the native fixture_results.tsv")
    lines = Path(selected).read_text(encoding="utf-8").splitlines()
    require(lines and re.fullmatch(r"END \d+", lines[-1]), "missing END count")
    return [decode_line(line) for line in lines[:-1]], int(lines[-1].split()[1])


@dataclass
class Reader:
    """Consume the numbered ABI layout while keeping counters as Python integers."""

    data: list[float]
    position: int = 0

    def take(self, count: int) -> list[float]:
        """Consume exactly count transport values."""
        end = self.position + count
        require(count >= 0 and end <= len(self.data), "truncated arguments")
        values = self.data[self.position : end]
        self.position = end
        return values

    def value(self, kind: str) -> int | float | complex | list[float] | list[complex] | rm.Model:
        """Decode one layout token, including recursively counted model blocks."""
        if kind == "i":
            value = self.take(1)[0]
            require(value.is_integer() and 0 <= value <= MAX_COUNT, value)
            return int(value)
        if kind == "r":
            return self.take(1)[0]
        if kind == "m":
            d = cast("int", self.value("i"))
            h = cast("list[complex]", self.value("c"))
            jumps = cast("list[complex]", self.value("c"))
            count = cast("int", self.value("i"))
            return rm.Model(d, h, jumps, self.take(count))
        if kind == "u":
            return self.take(len(self.data) - self.position)
        if kind == "c":
            count = cast("int", self.value("i"))
        else:
            count = 1 if kind == "z" else (len(self.data) - self.position) // 2
        values = convert(self.take(2 * count))
        return values[0] if kind == "z" else values


def arguments(row: Row) -> tuple[Callable, list, dict]:
    """Build a fresh call and caller-owned buffers for one row on each invocation."""
    function, layout, integers = FUNCTIONS[row.name]
    reader = Reader(decode_bits(row.arguments))
    args = [reader.value(kind) for kind in layout]
    require(reader.position == len(reader.data), row.case)
    # correlation_series carries its output length after the public inputs.
    count = cast("int", args.pop()) if row.name == "correlation_series" else None
    require(all(isinstance(args[position], int) for position in integers), row.case)
    if row.precision == "f32":
        function = getattr(rm, row.name + "_f32")
    d = int(reader.data[0]) if layout.startswith(("m", "i")) else 2
    limit = 256 if row.name == "complex_expm" else 16
    n = d * d if 1 <= d <= limit else 0
    sizes = {"liouvillian": n * n, "propagator": n * n, "bloch_vector": 3}
    size = sizes.get(row.name, n)
    if row.name in {
        "normalize_ket",
        "apply_jump",
        "coherent_ket",
        "no_jump_evolve",
        "jump_trajectory",
        "hermitian_eigenvalues",
    }:
        size = min(n, d)
    if row.name == "jump_probabilities":
        size = len(vars(args[0])["rates"])
    buffers = {
        "out": [0] * (size if count is None else count),
        "work": [0] * (4 * n * n + 12 * n + 4 * min(d, limit)),
        "values": [0] * min(n, d),
        "vectors": [0] * n,
    }
    # The public signature supplies buffer order; input layout remains independent.
    kwargs = {key: buffers[key] for key in inspect.signature(function).parameters if key in buffers}
    return function, args, kwargs


def compare_call(row: Row) -> str | None:
    """Replay one row; return its difference, or None when status, field and bits agree."""
    function, args, kwargs = arguments(row)
    status, field, actual = 0, "-", "-"
    try:
        result = function(*args, **kwargs)
    except rm.LindbladError as error:
        status, field = error.status, error.name or "-"
    else:
        output = [] if result is None else [result]
        output += (
            kwargs["values"] + kwargs["vectors"]
            if row.name == "hermitian_eigensystem"
            else kwargs.get("out", [])
        )
        parts = [
            part
            for value in output
            for part in ((value.real, value.imag) if isinstance(value, complex) else (value,))
        ]
        actual = ";".join(struct.pack(">d", part).hex() for part in parts) or "-"
    if (status, field, actual) != (row.status, row.field, row.expected):
        return (
            f"{row.case}: status {status}/{row.status}, field {field}/{row.field}, "
            f"bits {actual}/{row.expected}"
        )
    return None


def test_fixture_rows_replay() -> None:
    """Given native rows, when replayed, then every status, detail field and bit agrees."""
    rows, count = read_rows()
    require(len(rows) == count and count > 0, "END count")
    differences = [difference for row in rows if (difference := compare_call(row)) is not None]
    require(
        not differences,
        f"{len(differences)} fixture differences:\n" + "\n".join(differences[:10]),
    )


def test_installed_wheel_replays_through_pyo3() -> None:
    """Given the installed wheel (tools/gate.sh wheel step), then the replay calls pyo3."""
    if not os.environ.get("RICEMATH_LINDBLAD_WHEEL"):
        pytest.skip("runs in the wheel step of tools/gate.sh")
    require(rm.BACKEND == "pyo3", rm.BACKEND)
    native = importlib.import_module("pyrmathlindblad._native_pyo3")
    native_file = native.__file__
    if native_file is None:
        pytest.fail("installed compiled module has no file")
    require(
        Path(native_file).resolve().is_relative_to(Path(sysconfig.get_paths()["platlib"])),
        "installed compiled module is outside this environment",
    )
    actual, expected = [0j] * 4, [0j] * 4
    rm.thermal_state(2, 0.5, actual)
    native.thermal_state(2, 0.5, expected)
    require(
        [struct.pack(">dd", z.real, z.imag) for z in actual]
        == [struct.pack(">dd", z.real, z.imag) for z in expected],
        "plain package call differs from compiled module",
    )
    for name in FUNCTIONS:
        require(
            (
                getattr(rm, name) is getattr(native, name)
                or getattr(getattr(rm, name), "__wrapped__", None) is getattr(native, name)
            ),
            name,
        )


def test_every_function_covered() -> None:
    """Given the stream, when counted, then every function has a table entry in both precisions."""
    rows, count = read_rows()
    require(len(rows) == count and count > 0, "END count")
    require(len({row.case for row in rows}) == count, "duplicate case")
    names = tuple(FUNCTIONS)
    for row in rows:
        require(row.name in FUNCTIONS, row.case)
        require(0 <= row.number < len(names) and names[row.number] == row.name, row.case)
    for precision in ("f32", "f64"):
        require(
            {row.name for row in rows if row.precision == precision} == set(FUNCTIONS),
            "replay contract mismatch",
        )


def test_results_variable_required(monkeypatch: pytest.MonkeyPatch) -> None:
    """Given no results variable, when rows load, then failure names the variable."""
    monkeypatch.delenv("RICEMATH_LINDBLAD_RESULTS", raising=False)
    with pytest.raises(pytest.fail.Exception, match="RICEMATH_LINDBLAD_RESULTS"):
        read_rows()


@pytest.mark.parametrize("field", ["expected", "status", "field"])
def test_comparison_detects_difference(field: str) -> None:
    """Given a changed expectation, when compared, then the helper reports the row."""
    rows, _ = read_rows()
    row = next(row for row in rows if row.name == "destroy" and row.status == 0)
    changed = {
        "expected": f"{int(row.expected[:16], 16) ^ 1:016x}" + row.expected[16:],
        "status": row.status + 1,
        "field": "unexpected_field",
    }
    difference = compare_call(replace(row, **{field: changed[field]}))
    require(difference is not None and row.case in difference, field)
