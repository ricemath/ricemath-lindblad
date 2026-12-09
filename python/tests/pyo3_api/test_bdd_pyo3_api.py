# Copyright 2026 Kevin J. Rice
"""The pyo3 functions equal the ctypes layer: names, signatures, errors, buffers, GIL, stubs."""

import ast
import importlib.machinery
import importlib.util
import inspect
import os
import shutil
import subprocess
import sys
import threading
import time
from array import array
from collections.abc import Callable
from pathlib import Path
from types import ModuleType
from typing import Any

import pytest
from pyrmathlindblad import _functions, _native

ROOT = Path(__file__).resolve().parents[3]
NAME = "pyrmathlindblad._native_pyo3"
SO = Path(os.environ.get("RICEMATH_LINDBLAD_PYO3", ROOT / "target/pyo3/release/lib_native_pyo3.so"))
NAMES = [row.split()[0] + suffix for row in _native.PROTOTYPES for suffix in ("", "_f32")]
FIELDS = ["status", "kind", "kind_name", "name", "reason", "position"]
# The error kinds that a call with bad input can raise; the class is the result under test.
EXPECTED = (ArithmeticError, BufferError, LookupError, TypeError, ValueError)
# A call that lasts this long (seconds) is long enough to observe a second thread.
LONG_CALL = 0.2


def require(condition: object, message: str = "pyo3 API contract mismatch") -> None:
    """Report an observable contract violation without optimized-away assertions."""
    if not condition:
        pytest.fail(message)


@pytest.fixture(scope="module")
def native() -> ModuleType:
    """Load the tools/gate.sh build of python/pyo3 as pyrmathlindblad._native_pyo3."""
    if not SO.exists():
        pytest.fail("pyo3 library missing; tools/gate.sh builds it into target/pyo3")
    loader = importlib.machinery.ExtensionFileLoader(NAME, str(SO))
    spec = importlib.util.spec_from_file_location(NAME, SO, loader=loader)
    if spec is None:
        pytest.fail("no module spec for the pyo3 library")
    module = importlib.util.module_from_spec(spec)
    loader.exec_module(module)
    return module


def ctypes_function(name: str) -> Callable[..., Any]:
    """Return the ctypes-layer function of a public name."""
    base = name.removesuffix("_f32")
    row = next(row for row in _native.PROTOTYPES if row.split()[0] == base)
    return _functions.factory(row, name[len(base) :])


def shape(function: Callable[..., Any]) -> list[tuple[str, object, object]]:
    """Return (name, kind, default) of each parameter."""
    params = inspect.signature(function).parameters.values()
    return [(p.name, p.kind, p.default) for p in params]


def bad_arguments(name: str) -> list[object]:
    """Arguments that make the C layer return an error status."""
    model = _functions.Model(0, [], [], [])
    values = {"s": 0, "r": float("nan"), "z": 0j, "M": model, "I": [], "O": [0j], "V": [0.0]}
    words = _native.PROTOTYPES[[r.split()[0] for r in _native.PROTOTYPES].index(name)].split()[1:]
    if name == "hermitian_eigensystem":
        words = ["d:s", "a:I", "values:V", "vectors:O", "work:O"]
    return [values[w.split(":")[1]] for w in words if w.split(":")[1] not in "ovu"]


def caught(function: Callable[..., Any], args: list[object]) -> BaseException:
    """Return the exception that a call raises."""
    try:
        function(*args)
    except EXPECTED as error:
        return error
    pytest.fail(f"{function} raised nothing")
    return AssertionError()


def test_public_names_and_signatures_match(native: ModuleType) -> None:
    """Given both layers, when names are compared, then each has the same signature."""
    for name in NAMES:
        require(callable(getattr(native, name, None)), f"{name} missing in pyo3")
        require(shape(getattr(native, name)) == shape(ctypes_function(name)), name)


def test_same_error_classes_for_bad_input(native: ModuleType) -> None:
    """Given bad input, when both layers are called, then class and fields are the same."""
    for name in NAMES:
        args = bad_arguments(name.removesuffix("_f32"))
        copies = [list(a) if isinstance(a, list) else a for a in args]
        theirs = caught(ctypes_function(name), copies)
        copies = [list(a) if isinstance(a, list) else a for a in args]
        ours = caught(getattr(native, name), copies)
        require(type(ours).__name__ == type(theirs).__name__, f"{name}: {ours!r} {theirs!r}")
        for field in FIELDS:
            mine, other = getattr(ours, field, 0), getattr(theirs, field, 0)
            require(mine == other or int(mine) == int(other), f"{name}.{field}: {mine} {other}")


def test_buffer_protocol_inputs_f64_and_f32(native: ModuleType) -> None:
    """Given buffers, when f32 forms run in both layers, then the results are equal."""
    for name in NAMES:
        if not name.endswith("_f32"):
            require(hasattr(native, name + "_f32"), name)
    data = [1.0, 0.25, 0.25, 2.0]
    for make in (lambda: bytearray([1, 2, 2, 4]), lambda: array("f", data)):
        for buffer in (make(), memoryview(make())):
            for name in ("hermiticity_defect_f32", "purity_of_f32", "trace_of_f32"):
                ours = getattr(native, name)(2, buffer)
                require(ours == ctypes_function(name)(2, make()), name)
            require(
                native.expectation_f32(2, buffer, make())
                == ctypes_function("expectation_f32")(2, make(), make()),
            )
            out_a, out_b = array("f", [9.0] * 4), array("f", [9.0] * 4)
            native.bloch_vector_f32(buffer, out_a)
            ctypes_function("bloch_vector_f32")(make(), out_b)
            require(out_a == out_b, f"{out_a} {out_b}")
    rho = [0.5, 0.5j, -0.5j, 0.5]
    for suffix in ("", "_f32"):
        out_a, out_b = [0j] * 5, [0j] * 5
        getattr(native, "qubit_relaxation" + suffix)(0.3, 0.1, 1.0, rho, 0.7, out_a)
        ctypes_function("qubit_relaxation" + suffix)(0.3, 0.1, 1.0, rho, 0.7, out_b)
        require(out_a == out_b, f"{out_a} {out_b}")


def test_bad_buffer_is_rejected(native: ModuleType) -> None:
    """Given a read-only or wrong-format buffer, when used as a slice, then both raise alike."""
    rho = [0.5, 0, 0, 0.5]
    for out in (bytes(4), memoryview(bytes(4)), array("i", [0] * 4), memoryview(bytearray(4))):
        theirs = caught(ctypes_function("bloch_state"), [0.0, 0.0, 1.0, out])
        ours = caught(native.bloch_state, [0.0, 0.0, 1.0, out])
        require(type(ours) is type(theirs), f"{ours!r} {theirs!r}")
        theirs = caught(ctypes_function("qubit_relaxation_f32"), [0.1, 0.1, 1.0, rho, 0.5, out])
        ours = caught(native.qubit_relaxation_f32, [0.1, 0.1, 1.0, rho, 0.5, out])
        require(type(ours) is type(theirs), f"{ours!r} {theirs!r}")


def test_gil_released_for_pure_math(native: ModuleType) -> None:
    """Given a long call in one thread, when a second thread runs, then it makes progress."""
    model = _functions.Model(4, [0j] * 16, [], [])
    rho0 = [0.25 if i % 5 == 0 else 0j for i in range(16)]
    steps, ticks, stop = 20000, [], threading.Event()
    start = end = 0.0

    def counter() -> None:
        while not stop.is_set():
            ticks.append(time.perf_counter())
            time.sleep(0.001)

    worker = threading.Thread(target=counter)
    worker.start()
    try:
        for _ in range(8):
            start = time.perf_counter()
            native.evolve_rk4(model, rho0, 1.0, steps, [0j] * 16, [0j] * 4096)
            end = time.perf_counter()
            if end - start > LONG_CALL:
                break
            steps *= 2
    finally:
        stop.set()
        worker.join()
    margin = (end - start) / 4
    require(any(start + margin < t < end - margin for t in ticks), "no progress during call")


def test_init_selects_pyo3_else_ctypes(tmp_path: Path) -> None:
    """Given the module present or not, when imported, then the backend follows and names agree."""
    if not SO.exists():
        pytest.fail("pyo3 library missing")
    package = tmp_path / "pyrmathlindblad"
    shutil.copytree(ROOT / "python/pyrmathlindblad", package)
    (tmp_path / "probe.py").write_text(
        "import pyrmathlindblad as p\n"
        "print(p.BACKEND, sorted(p.__all__), p.complex_expm.__module__)\n",
        encoding="utf-8",
    )
    env = dict(os.environ, PYTHONPATH=str(tmp_path), PYTHONDONTWRITEBYTECODE="1")
    before = subprocess.run(
        args=[sys.executable, "probe.py"],
        cwd=tmp_path,
        env=env,
        capture_output=True,
        text=True,
        timeout=30,
        check=True,
    ).stdout
    shutil.copy(SO, package / "_native_pyo3.abi3.so")
    after = subprocess.run(
        args=[sys.executable, "probe.py"],
        cwd=tmp_path,
        env=env,
        capture_output=True,
        text=True,
        timeout=30,
        check=True,
    ).stdout
    require(before.startswith("ctypes ") and after.startswith("pyo3 "), before + after)
    require(after.split()[-1] == NAME, after)
    require(before.split(" ", 1)[1].rsplit(" ", 1)[0] == after.split(" ", 1)[1].rsplit(" ", 1)[0])


def test_stubs_match_the_module(native: ModuleType) -> None:
    """Given the stubs, when compared with the module, then every name and signature is there."""
    tree = ast.parse((ROOT / "python/pyrmathlindblad/__init__.pyi").read_text(encoding="utf-8"))
    stubs = {
        node.name: [a.arg for a in node.args.args]
        for node in tree.body
        if isinstance(node, ast.FunctionDef)
    }
    for name in dir(native):
        value = getattr(native, name)
        if name.startswith("_") or not callable(value) or isinstance(value, type):
            continue
        require(stubs.get(name) == list(inspect.signature(value).parameters), name)
