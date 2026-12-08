Feature: pyo3 exception classes
  The module pyrmathlindblad._native_pyo3 has the exception classes of python/pyrmathlindblad/_errors.py.
  Proved by python/tests/test_bdd_pyo3_errors.py (plain pytest; pytest-bdd is not used in this
  project).

  Scenario: error classes match the ctypes layer
    Given the built module pyrmathlindblad._native_pyo3
    When each exception class of _errors.py is looked up in it
    Then a class with the same name, base class names, fields and status number exists

  Scenario: status maps to the same class
    Given each C status number that _errors.py maps
    When the pyo3 module maps the matching Rust error
    Then it raises the class that the ctypes layer raises for that status, with the same message
