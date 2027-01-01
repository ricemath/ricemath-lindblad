#!/usr/bin/env python3
# Copyright 2026 Kevin J. Rice
"""Check numeric dispatch without adding public function names."""

import ast
import csv
import importlib
import inspect
import re
import struct
import sys
from fractions import Fraction
from pathlib import Path
from typing import cast

import pyrmathlindblad as rm
import pytest
from pyrmathlindblad import _functions, _native
from pyrmathlindblad._dispatch import _factory as _dispatch_factory
from pyrmathlindblad._dispatch import _is_float32
from pyrmathlindblad._number_forms import FORMS
from test_replay import arguments, read_rows, require

ROOT = Path(__file__).resolve().parents[2]
with (ROOT / "docs/number-forms.tsv").open() as _stream:
    INDEX = {row["function"]: row for row in csv.DictReader(_stream, delimiter="\t")}
SCALARS = [name for name, (scalars, ratio, _) in FORMS.items() if scalars and ratio]


def _example(name: str) -> dict:
    """Translate the small Rust example grammar without executing source text."""
    text = INDEX[name]["example"].replace("&mut ", "").replace("&", "")
    text = re.sub(r"Complex(?:::<f64>)?::zero\(\)", "0j", text)
    text = re.sub(r"Complex(?:::<f64>)?::one\(\)", "(1+0j)", text)
    text = text.replace("Model::new", "Model").replace(".unwrap()", "")
    text = re.sub(r"\[([^;\[\]]+); (\d+)\]", r"repeat(\1, \2)", text)

    def build(node: ast.AST) -> object:
        if isinstance(node, ast.Call) and isinstance(node.func, ast.Name):
            values = [build(arg) for arg in node.args]
            if node.func.id == "Model":
                return rm.Model(
                    cast("int", values[0]),
                    cast("list[complex]", values[1]),
                    cast("list[complex]", values[2]),
                    cast("list[float]", values[3]),
                )
            require(node.func.id == "repeat", "number-form contract")
            return [values[0]] * cast("int", values[1])
        if isinstance(node, (ast.List, ast.Tuple)):
            return [build(arg) for arg in node.elts]
        return ast.literal_eval(node)

    values = cast("list[object]", build(ast.parse("(" + text + ",)", mode="eval").body))
    return inspect.signature(getattr(rm, name)).bind(*values).arguments


def _bits(value: object) -> object:
    """Compare floating results by transport bits, including complex components."""
    if isinstance(value, complex):
        return struct.pack(">dd", value.real, value.imag)
    if isinstance(value, float):
        return struct.pack(">d", value)
    if isinstance(value, list):
        return [_bits(part) for part in value]
    return value


@pytest.mark.parametrize("name", SCALARS)
@pytest.mark.parametrize("form", ["fraction", "integer", "f32", "mixed"])
def test_index_examples(name: str, form: str) -> None:
    """Given an indexed example, when dispatched, then its native form agrees by bits."""
    actual, expected = _example(name), _example(name)
    for key in FORMS[name][0]:
        value = actual[key]
        if form == "integer":
            actual[key] = expected[key] = int(value)
        elif form == "f32":
            numpy = pytest.importorskip("numpy")
            actual[key] = numpy.float32(value)
            expected[key] = float(actual[key])
        else:
            actual[key] = Fraction(str(value))
    if form == "mixed":
        key = FORMS[name][0][-1]
        actual[key] = float(actual[key])
    row = next(row for row in _native.PROTOTYPES if row.startswith(name + " "))
    suffix = "_f32" if form == "f32" else ""
    native = (
        getattr(importlib.import_module("pyrmathlindblad._native_pyo3"), name + suffix)
        if rm.BACKEND == "pyo3"
        else _functions.factory(row, suffix)
    )
    try:
        result = native(**expected)
    except rm.LindbladError as error:
        with pytest.raises(type(error)):
            getattr(rm, name)(**actual)
    else:
        require(_bits(getattr(rm, name)(**actual)) == _bits(result), "number-form contract")
        for key in ("out", "values", "vectors"):
            if key in expected:
                require(_bits(actual[key]) == _bits(expected[key]), "number-form contract")


@pytest.mark.parametrize("name", SCALARS)
@pytest.mark.parametrize("value", [2**53 + 1, Fraction(2**53 + 1), True])
def test_invalid_real_inputs(name: str, value: object) -> None:
    """Given a lossy integer or bool, when dispatched, then outputs stay untouched."""
    params = _example(name)
    params[FORMS[name][0][0]] = value
    before = list(params.get("out", []))
    with pytest.raises((TypeError, ValueError, OverflowError)):
        getattr(rm, name)(**params)
    require(params.get("out", []) == before, "number-form contract")


def test_coverage_and_declared_exceptions() -> None:
    """Given every indexed form, when checked, then routes or page reasons account for it."""
    page = (ROOT / "python/README.md").read_text().split("## Number types\n", 1)[1]
    require(set(FORMS) == {row.split()[0] for row in _native.PROTOTYPES}, "number-form contract")
    for name, row in INDEX.items():
        if name not in FORMS:
            require(f"`{name}`" in page, "number-form contract")
            continue
        scalars, ratio, integer = FORMS[name]
        require(hasattr(rm, name), "number-form contract")
        require(hasattr(rm, name + "_f32"), "number-form contract")
        require(bool(ratio) == (bool(scalars) and row["ratio"] != "-"), "number-form contract")
        require(bool(integer) == (bool(scalars) and row["integer"] != "-"), "number-form contract")
        require(
            all(name + ending not in rm.__all__ for ending in ("_ratio", "_i64")),
            "number-form contract",
        )
    require("No exact scalar result" in page, "number-form contract")


def test_zero_denominator() -> None:
    """Given a zero denominator, when constructing the input, then Fraction rejects it."""
    with pytest.raises(ZeroDivisionError):
        Fraction(1, 0)


@pytest.mark.parametrize("name", SCALARS)
def test_f32_overflow(name: str) -> None:
    """Given an input above the single range, when called, then conversion fails."""
    params = _example(name)
    params[FORMS[name][0][0]] = 2.0**128
    with pytest.raises(OverflowError, match="range of f32"):
        getattr(rm, name + "_f32")(**params)


def test_optional_numpy_is_not_imported(monkeypatch: pytest.MonkeyPatch) -> None:
    """Given no NumPy module, when dispatch checks a value, then it stays unloaded."""
    monkeypatch.delitem(sys.modules, "numpy", raising=False)
    require(not _is_float32(0.5), "number-form contract")
    require("numpy" not in sys.modules, "number-form contract")
    for path in (ROOT / "python/pyrmathlindblad").glob("*.py"):
        tree = ast.parse(path.read_text())
        for node in ast.walk(tree):
            if isinstance(node, ast.Import):
                require(
                    all(alias.name.split(".")[0] != "numpy" for alias in node.names),
                    "number-form contract",
                )
            if isinstance(node, ast.ImportFrom):
                require(node.module != "numpy", "number-form contract")


def test_dispatch_routes(monkeypatch: pytest.MonkeyPatch) -> None:
    """Given distinguishable backends, when types differ, then the promised route is called."""
    numpy = pytest.importorskip("numpy")
    row = "thermal_state d:s nbar:r out:O"
    calls = []

    def record(*args: object, **kwargs: object) -> str:
        calls.append((args, kwargs))
        return "ratio"

    monkeypatch.setattr(_functions, "invoke", record)
    function = _dispatch_factory(row, "", lambda *_, **__: "plain", lambda *_, **__: "single")
    require(function(2, 0.5, []) == "plain", "number-form contract")
    require(function(2, numpy.float32(0.5), []) == "single", "number-form contract")
    require(function(2, Fraction(1, 2), []) == "ratio", "number-form contract")
    require(function(2, 1, []) == "ratio", "number-form contract")
    mixed = _dispatch_factory(
        "bloch_state x:r y:r z:r out:O",
        "",
        lambda *_, **__: "plain",
        lambda *_, **__: "single",
    )
    require(mixed(1, Fraction(0), 0.0, []) == "plain", "number-form contract")
    require(
        mixed(numpy.float32(0), numpy.float32(0), numpy.float32(0), []) == "single",
        "number-form contract",
    )
    require(calls, "number-form contract")


@pytest.mark.parametrize("name", list(FORMS))
def test_existing_f32_form(name: str) -> None:
    """Given each existing function, when replayed in single precision, then bits agree."""
    rows, _ = read_rows()
    row = next(
        row for row in rows if row.name == name and row.precision == "f32" and not row.status
    )
    function, args, kwargs = arguments(row)
    result = function(*args, **kwargs)
    native = _functions.factory(
        next(r for r in _native.PROTOTYPES if r.startswith(name + " ")),
        "_f32",
    )
    _, args2, kwargs2 = arguments(row)
    require(_bits(native(*args2, **kwargs2)) == _bits(result), "number-form contract")
    require(_bits(kwargs2.get("out")) == _bits(kwargs.get("out")), "number-form contract")


def test_fraction_dispatch() -> None:
    """Given rational real inputs, when called, then the rounded native form agrees."""
    actual, expected = [0j] * 4, [0j] * 4
    rm.thermal_state(2, Fraction(1, 2), actual)
    rm.thermal_state(2, 0.5, expected)
    require(actual == expected, "number-form contract")


def test_large_integer_is_rejected() -> None:
    """Given an inexact double integer, when dispatched, then conversion fails."""
    with pytest.raises((ValueError, OverflowError)):
        rm.thermal_state(2, 2**53 + 1, [0j] * 4)
