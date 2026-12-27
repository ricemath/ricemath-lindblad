I will inspect Python package exports, generator ownership, and gate sequence.
I will annotate public names without changing behavior or API names.
I will add the mandatory pyright verifytypes gate step and run focused checks.
Attempted focused Python suite; collection lacked target/release/libricemath_lindblad_capi.so.
Built C ABI and fixture replay input; full Python suite is running, with early failures to inspect after completion.
- 2026-12-27T04:15:57Z launcher: no commit for 60 s; 243 s elapsed. Files changed so far: docs/worker-notes/demand-0bec5f39d0e64eb3aa344421ea7e9e34.md, python/pyrmathlindblad/__init__.pyi, python/pyrmathlindblad/_errors.py, python/pyrmathlindblad/_functions.py, python/pyrmathlindblad/_native.py, tools/gate.sh.
Focused Python checks passed: 1,226 tests; Ruff and pyright pass. Full suite has unrelated gate-prebuild fixture/pyo3 prerequisites missing; full gate prohibited by session budget.
Finished type annotations, gate wiring, and focused verification.
