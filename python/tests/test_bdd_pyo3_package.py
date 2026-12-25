#!/usr/bin/env python3
# Copyright 2026 Kevin J. Rice
"""Feature pyo3_package.feature: the Cargo package python/pyo3 and the root manifest."""

import json
import re
import tomllib
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[2]
PACKAGE = ROOT / "python" / "pyo3"
# tools/gate.sh writes the build status, root metadata and root diff here.
OUT = ROOT / "target" / "pyo3"
EXCLUDE_LINE = 'exclude = ["python/pyo3"]'


def require(condition: object) -> None:
    """Report an observable contract violation without optimized-away assertions."""
    if not condition:
        pytest.fail("pyo3 package contract mismatch")


def test_package_builds_outside_the_workspace() -> None:
    """Given the head, when the package builds, then it exits 0 and is not a root member.

    tools/gate.sh runs the build and the root `cargo metadata` into OUT before pytest.
    """
    status = OUT / "build-status.txt"
    require(status.is_file())
    require(status.read_text().strip() == "0")
    require((OUT / "release" / "lib_native_pyo3.so").is_file())
    members = json.loads((OUT / "root-metadata.json").read_text())["packages"]
    names = {package["name"] for package in members}
    require("ricemath-lindblad" in names)
    require("pyrmathlindblad-native-pyo3" not in names)
    require(all("python/pyo3" not in package["manifest_path"] for package in members))


def test_root_manifest_changes_only_the_exclude() -> None:
    """Given root Cargo.toml, when compared with the base, then only the exclude line differs.

    The package version line may differ too: each release changes it.
    """
    text = (ROOT / "Cargo.toml").read_text()
    workspace = tomllib.loads(text)["workspace"]
    require(workspace["exclude"] == ["python/pyo3"])
    require(text.count(EXCLUDE_LINE) == 1)
    base = OUT / "root-base.txt"
    require(base.is_file())
    if not base.read_text().strip():
        pytest.skip("no main branch in this clone to compare with")
    diff = (OUT / "root-cargo.diff").read_text()
    changed = [
        line
        for line in diff.splitlines()
        if line[:1] in "+-" and not line.startswith(("+++", "---"))
    ]
    version = tomllib.loads(text)["package"]["version"]
    # The repository line may change when the GitHub repository is renamed (decision D60).
    repository = 'repository = "https://github.com/ricemath/ricemath-lindblad"'
    old_repository = 'repository = "https://github.com/ricemath/ricemath-lindblad-rust"'
    allowed = {
        f"+{EXCLUDE_LINE}",
        f"-{EXCLUDE_LINE}",
        f'+version = "{version}"',
        f"+{repository}",
        f"-{old_repository}",
    }
    old_version = re.compile(r'-version = "\d+\.\d+\.\d+"')
    require(all(line in allowed or old_version.fullmatch(line) for line in changed))


def test_manifest_pins_pyo3_abi3() -> None:
    """Given python/pyo3/Cargo.toml, then cdylib, pinned abi3 pyo3 and the root lint tables."""
    manifest = tomllib.loads((PACKAGE / "Cargo.toml").read_text())
    root = tomllib.loads((ROOT / "Cargo.toml").read_text())
    require(manifest["lib"]["crate-type"] == ["cdylib"])
    pyo3 = manifest["dependencies"]["pyo3"]
    require(re.fullmatch(r"=\d+\.\d+\.\d+", pyo3["version"]))
    require({"extension-module"} <= set(pyo3["features"]))
    require(manifest["features"]["abi3"] == ["pyo3/abi3-py311"])
    require(manifest["features"]["default"] == ["abi3"])
    require(manifest["features"]["free-threaded"] == [])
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
