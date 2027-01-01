# Copyright 2026 Kevin J. Rice
"""Feature pyo3_wheel.feature: the maturin wheel, its workflow and its documentation."""

import importlib
import os
import re
import struct
import sysconfig
import tomllib
import zipfile
from pathlib import Path

import pyrmathlindblad as rm
import pytest

ROOT = Path(__file__).resolve().parents[3]
# tools/gate.sh sets this to the built wheel when pytest runs in the venv of the installed wheel.
WHEEL = os.environ.get("RICEMATH_LINDBLAD_WHEEL", "")
NAME = "pyrmathlindblad._native_pyo3"
installed = pytest.mark.skipif(not WHEEL, reason="runs in the wheel step of tools/gate.sh")


def require(condition: object, message: str = "pyo3 wheel contract mismatch") -> None:
    """Report an observable contract violation without optimized-away assertions."""
    if not condition:
        pytest.fail(message)


@installed
def test_installed_wheel_uses_pyo3() -> None:
    """Given the installed wheel, when pyrmathlindblad imports, then _native_pyo3 is in use."""
    native = importlib.import_module(NAME)
    require(rm.BACKEND == "pyo3", rm.BACKEND)
    require(native is not None and native.__name__ == NAME)
    location = native.__file__
    if location is None:
        pytest.fail(f"{NAME} has no __file__")
    path = Path(location).resolve()
    require(".abi3." in path.name and "site-packages" in path.parts, str(path))
    require(ROOT / "python" not in path.parents, str(path))
    require(path.is_relative_to(Path(sysconfig.get_path("platlib")).resolve()), str(path))
    require(rm.destroy is native.destroy and rm.destroy_f32 is native.destroy_f32)
    actual, expected = [0j] * 4, [0j] * 4
    rm.thermal_state(2, 0.5, actual)
    native.thermal_state(2, 0.5, expected)
    require(
        b"".join(struct.pack(">dd", value.real, value.imag) for value in actual)
        == b"".join(struct.pack(">dd", value.real, value.imag) for value in expected),
        "plain scalar dispatch differs from the installed compiled backend",
    )


@installed
def test_replay_goes_through_pyo3() -> None:
    """Given the installed wheel, when the replay table is built, then each entry is pyo3."""
    test_replay = importlib.import_module("test_replay")

    native = importlib.import_module(NAME)
    for name, (function, _, _) in test_replay.FUNCTIONS.items():
        require(
            function is getattr(native, name)
            or getattr(function, "__wrapped__", None) is getattr(native, name),
            name,
        )
        require(
            (
                getattr(rm, name + "_f32") is getattr(native, name + "_f32")
                or getattr(getattr(rm, name + "_f32"), "__wrapped__", None)
                is getattr(native, name + "_f32")
            ),
            name,
        )


def test_pyproject_builds_with_maturin_pyo3_abi3() -> None:
    """Given python/pyproject.toml, then maturin, bindings pyo3, the module name and abi3."""
    project = tomllib.loads((ROOT / "python/pyproject.toml").read_text(encoding="utf-8"))
    require(project["build-system"]["build-backend"] == "maturin")
    require(any(r.startswith("maturin") for r in project["build-system"]["requires"]))
    maturin = project["tool"]["maturin"]
    require(maturin["bindings"] == "pyo3" and maturin["module-name"] == NAME)
    require(project["project"]["requires-python"] == ">=3.11")
    cargo = tomllib.loads((ROOT / "python/pyo3/Cargo.toml").read_text(encoding="utf-8"))
    require(cargo["features"]["abi3"] == ["pyo3/abi3-py311"])
    require(cargo["features"]["default"] == ["abi3"])
    require(not (ROOT / "python/setup.py").exists())


@installed
def test_wheel_holds_both_layers() -> None:
    """Given the built wheel, then it is abi3 and holds the pyo3 module and the ctypes layer."""
    require(re.fullmatch(r"pyrmathlindblad-0\.1\.2-cp311-abi3-.+\.whl", Path(WHEEL).name), WHEEL)
    with zipfile.ZipFile(WHEEL) as archive:
        names = set(archive.namelist())
    require(any(re.fullmatch(r"pyrmathlindblad/_native_pyo3\.(abi3\.so|pyd)", n) for n in names))
    ctypes_layer = {"__init__.py", "_native.py", "_functions.py", "_errors.py", "__init__.pyi"}
    require({"pyrmathlindblad/" + name for name in ctypes_layer} <= names)
    require(
        any(n.startswith("pyrmathlindblad/_lib/") and "ricemath_lindblad_capi" in n for n in names),
    )


def test_workflow_builds_without_publish() -> None:
    """Given wheels.yml, then maturin-action on the base runners; publish only on a py-v tag.

    Trusted publishing, no secret.
    """
    text = (ROOT / ".github/workflows/wheels.yml").read_text(encoding="utf-8")
    # The build jobs are in this file: no workflow of another repository is called.
    require(not re.search(r"uses: \S+/\.github/workflows/", text))
    require("maturin" in text and "RUSTUP_TOOLCHAIN" in text)
    require("cibuildwheel" not in text)
    require(not set(re.findall(r"macos-1[34]\b", text)))
    require("secrets." not in text)
    for word in ("maturin publish", "maturin upload", "twine", "command: publish"):
        require(word not in text, word)
    # The only upload is the PyPI trusted publisher, in the publish job gated to py-v tags.
    require("pypa/gh-action-pypi-publish@" in text)
    require("refs/tags/py-v" in text)
    require(re.search(r"tags: \[[\"']py-v\*[\"']\]", text))


def test_docs_name_the_compiled_module() -> None:
    """Given docs/python.md, then it names the compiled module and the call-overhead note."""
    text = (ROOT / "docs/python.md").read_text(encoding="utf-8")
    require(NAME in text and "maturin" in text)
    require(re.search(r"## Call overhead: ctypes vs pyo3", text))
