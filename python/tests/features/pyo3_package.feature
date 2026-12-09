Feature: pyo3 package python/pyo3
  The Cargo package of the extension module pyrmathlindblad._native_pyo3 is outside the root
  workspace. Proved by python/tests/test_bdd_pyo3_package.py (plain pytest; pytest-bdd is not
  used in this project).

  Scenario: package builds outside the workspace
    Given the head
    When cargo build --manifest-path python/pyo3/Cargo.toml runs
    Then it exits 0, and the root workspace does not contain python/pyo3

  Scenario: root manifest changes only the exclude
    Given root Cargo.toml at the head
    When it is compared with the base
    Then the only changes are exclude = ["python/pyo3"] in [workspace] and the package version

  Scenario: manifest pins pyo3 abi3
    Given python/pyo3/Cargo.toml
    When it is read
    Then crate-type is ["cdylib"], pyo3 has an exact version with abi3-py311 and extension-module,
      and the lint tables are equal to the root lint tables

  Scenario: no unsafe and no numpy
    Given the sources under python/pyo3/src
    When they are scanned
    Then they contain no unsafe block, declare #![forbid(unsafe_code)], and Cargo.toml has no numpy
