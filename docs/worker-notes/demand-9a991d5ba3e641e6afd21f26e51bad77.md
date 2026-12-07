# demand-9a991d5ba3e641e6afd21f26e51bad77
Plan: add python/pyo3 cdylib package (pyo3 abi3-py311), exception classes mirroring python/pyrmlindblad/_errors.py,
workspace exclude in root Cargo.toml, tests for the DoD, keep tools/gate.sh green.
- read errors.py, capi fault_of; pyo3 0.30.1 is in the offline registry; pytest_bdd absent -> plain pytest in named test files
- wrote python/pyo3 Cargo.toml + src/lib.rs, root exclude; building next
- 2026-12-07T19:51:47Z launcher: no commit for 60 s; 248 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-9a991d5ba3e641e6afd21f26e51bad77.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/src/lib.rs.
