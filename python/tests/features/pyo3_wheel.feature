Feature: pyo3 wheel of pyrmathlindblad
  The maturin wheel holds the compiled module pyrmathlindblad._native_pyo3 (abi3) and the ctypes
  layer. Proved by python/tests/pyo3_wheel/test_bdd_pyo3_wheel.py and python/tests/test_replay.py (plain
  pytest; pytest-bdd is not used in this project). tools/gate.sh runs the installed-wheel
  scenarios in a fresh virtual environment with RICEMATH_LINDBLAD_WHEEL set.

  Scenario: installed wheel uses pyo3
    Given the wheel built from the head and installed in a fresh virtual environment
    When import pyrmathlindblad runs
    Then pyrmathlindblad._native_pyo3 is the compiled module in use

  Scenario: replay equal bits through pyo3
    Given the installed wheel
    When the fixture replay runs through the pyo3 module
    Then every line passes with equal bits (f64 and f32)

  Scenario: wheel holds both layers
    Given python/pyproject.toml
    When it is read
    Then the build backend is maturin with bindings "pyo3", module-name
      "pyrmathlindblad._native_pyo3" and abi3, and the built wheel contains both layers

  Scenario: workflow builds without publish
    Given .github/workflows/wheels.yml
    When it is read
    Then it uses maturin-action for the same platform list as the base, with no publish step
      and no secrets. reference

  Scenario: docs name the compiled module
    Given docs/python.md
    When it is read
    Then it states that the wheel uses the compiled module and has a call-overhead note
