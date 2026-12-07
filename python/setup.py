#!/usr/bin/env python3
# Copyright 2026 Kevin J. Rice
"""Build the C library of capi/ and put it into the platform wheel of pyrmlindblad."""

import importlib
import os
import shutil
import sys
from pathlib import Path

from setuptools import setup
from setuptools.command.build_py import build_py
from setuptools.dist import Distribution

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
NAMES = {"darwin": "libricemath_lindblad_capi.dylib", "win32": "ricemath_lindblad_capi.dll"}


def library_name() -> str:
    """Return the shared-library file name of the C library on this platform."""
    return NAMES.get(sys.platform, "libricemath_lindblad_capi.so")


class BuildWithLibrary(build_py):
    """Run the release cargo build of the C library and copy it to pyrmlindblad/_lib/."""

    def run(self) -> None:
        """Build the Python files, then add the native library to the build copy."""
        super().run()
        cargo = shutil.which("cargo")
        if cargo is None:
            message = "cargo is required to build the pyrmlindblad wheel"
            raise RuntimeError(message)
        package = ["-p", "ricemath-lindblad-capi", "--manifest-path", str(ROOT / "Cargo.toml")]
        self.spawn([cargo, "build", "--release", "--locked", *package])
        triple = os.environ.get("CARGO_BUILD_TARGET", "")
        folder = ROOT / "target" / triple / "release" if triple else ROOT / "target" / "release"
        destination = Path(self.build_lib) / "pyrmlindblad" / "_lib"
        destination.mkdir(parents=True, exist_ok=True)
        shutil.copy2(folder / library_name(), destination / library_name())


class BinaryDistribution(Distribution):
    """Mark the wheel as platform specific: py3-none-<platform>, never -any."""

    def has_ext_modules(self) -> bool:
        """Return True: the wheel carries the C library, so its root is platlib."""
        return True


def wheel_command() -> dict[str, type]:
    """Return a bdist_wheel subclass with the py3 and none tags (ctypes, no CPython ABI)."""
    base = None
    for module in ("setuptools.command.bdist_wheel", "wheel.bdist_wheel"):
        try:
            base = importlib.import_module(module).bdist_wheel
            break
        except ImportError:
            continue
    if base is None:
        return {}

    class PlatformBdistWheel(base):
        """Keep the platform tag of the build and drop the interpreter and ABI tags."""

        def get_tag(self) -> tuple[str, str, str]:
            """Return py3, none and the platform tag of a build that carries the C library."""
            python, abi, platform = super().get_tag()
            native = self.distribution.has_ext_modules()
            return ("py3", "none", platform) if native else (python, abi, platform)

    return {"bdist_wheel": PlatformBdistWheel}


setup(
    cmdclass={"build_py": BuildWithLibrary, **wheel_command()},
    distclass=BinaryDistribution,
    options={"build": {"build_base": str(ROOT / "target" / "python-build")}},
)
