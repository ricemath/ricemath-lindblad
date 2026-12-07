#!/usr/bin/env python3
# Copyright 2026 Kevin J. Rice
"""Feature pyo3_package.feature: the Cargo package python/pyo3 and the root manifest."""

import json
import re
import shutil
import subprocess
import tomllib
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[2]
PACKAGE = ROOT / "python" / "pyo3"
EXCLUDE_LINE = 'exclude = ["python/pyo3"]'


def require(condition: object) -> None:
    """Report an observable contract violation without optimized-away assertions."""
    if not condition:
        pytest.fail("pyo3 package contract mismatch")


def cargo() -> str:
    """Return the cargo program, or fail when it is not installed."""
    program = shutil.which("cargo") or str(Path.home() / ".cargo" / "bin" / "cargo")
    require(Path(program).exists())
    return program


def test_package_builds_outside_the_workspace() -> None:
    """Given the head, when the package builds, then it exits 0 and is not a root member."""
    program, manifest, target = cargo(), str(PACKAGE / "Cargo.toml"), str(ROOT / "target/pyo3")
    build = subprocess.run(
        [
            program,
            "build",
            "--offline",
            "--locked",
            "-j",
            "2",
            "--release",
            "--quiet",
            "--manifest-path",
            manifest,
            "--target-dir",
            target,
        ],
        cwd=ROOT,
        check=False,
        timeout=55,
    )
    require(build.returncode == 0)
    result = subprocess.run(
        [program, "metadata", "--offline", "--no-deps", "--format-version", "1"],
        cwd=ROOT,
        capture_output=True,
        check=True,
        timeout=30,
    )
    members = json.loads(result.stdout)["packages"]
    names = {package["name"] for package in members}
    require("ricemath-lindblad" in names)
    require("pyrmlindblad-native-pyo3" not in names)
    require(all("python/pyo3" not in package["manifest_path"] for package in members))


def base_revision() -> str | None:
    """Return the merge base of the head with the main branch, if git knows the branch."""
    for ref in ("dev-001", "origin/dev-001"):
        result = subprocess.run(
            ["git", "merge-base", "HEAD", ref],
            cwd=ROOT,
            capture_output=True,
            check=False,
            timeout=30,
        )
        if result.returncode == 0:
            return result.stdout.decode().strip()
    return None


def test_root_manifest_changes_only_the_exclude() -> None:
    """Given root Cargo.toml, when compared with the base, then only the exclude line differs."""
    text = (ROOT / "Cargo.toml").read_text()
    workspace = tomllib.loads(text)["workspace"]
    require(workspace["exclude"] == ["python/pyo3"])
    require(text.count(EXCLUDE_LINE) == 1)
    base = base_revision()
    if base is None:
        pytest.skip("no main branch in this clone to compare with")
    diff = subprocess.run(
        ["git", "diff", "-U0", base, "--", "Cargo.toml"],
        cwd=ROOT,
        capture_output=True,
        check=True,
        timeout=30,
    )
    changed = [
        line[1:]
        for line in diff.stdout.decode().splitlines()
        if line[:1] in "+-" and not line.startswith(("+++", "---"))
    ]
    require(set(changed) <= {EXCLUDE_LINE})


def test_manifest_pins_pyo3_abi3() -> None:
    """Given python/pyo3/Cargo.toml, then cdylib, pinned abi3 pyo3 and the root lint tables."""
    manifest = tomllib.loads((PACKAGE / "Cargo.toml").read_text())
    root = tomllib.loads((ROOT / "Cargo.toml").read_text())
    require(manifest["lib"]["crate-type"] == ["cdylib"])
    pyo3 = manifest["dependencies"]["pyo3"]
    require(re.fullmatch(r"=\d+\.\d+\.\d+", pyo3["version"]))
    require({"abi3-py311", "extension-module"} <= set(pyo3["features"]))
    require(manifest["dependencies"]["ricemath-lindblad"]["path"] == "../..")
    require(manifest["lints"] == {"workspace": True})
    require(manifest["workspace"]["lints"] == root["workspace"]["lints"])
    require((PACKAGE / "Cargo.lock").is_file())


def test_no_unsafe_and_no_numpy() -> None:
    """Given python/pyo3/src, when scanned, then no unsafe, forbid(unsafe_code), no numpy."""
    sources = sorted((PACKAGE / "src").rglob("*.rs"))
    require(sources)
    texts = {path.name: path.read_text() for path in sources}
    require("#![forbid(unsafe_code)]" in texts.get("lib.rs", ""))
    for text in texts.values():
        code = "\n".join(line.split("//", 1)[0] for line in text.splitlines())
        require(not re.search(r"\bunsafe\b", code))
    manifest = tomllib.loads((PACKAGE / "Cargo.toml").read_text())
    tables = [manifest.get(key, {}) for key in ("dependencies", "dev-dependencies")]
    require(all("numpy" not in table for table in tables))
