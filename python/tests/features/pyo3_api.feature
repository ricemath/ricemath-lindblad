Feature: pyo3 API equals the ctypes layer
  Proved by python/tests/pyo3_api/test_bdd_pyo3_api.py (plain pytest; pytest-bdd is not used in
  this project). tools/gate.sh runs it twice: against the cargo build of python/pyo3, and in the
  wheel step against the module of the installed wheel (RICEMATH_LINDBLAD_PYO3).

  Scenario: public names and signatures match
    Given the ctypes layer and the pyo3 module in the installed wheel
    When their public names are compared
    Then each name exists in both with the same signature and the same error classes
