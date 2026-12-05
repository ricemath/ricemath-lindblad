Review the reported Python marshalling complexity and preserve the existing binding behavior.
Refactor only the authorized Python files, with existing tests as regression coverage.
Run focused Python lint and tests, then the declared project gate; record any tooling limits.
- 2026-12-05T00:02:03Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-ecba9d83ea7e4844837fbae3559bfeff.md, python/ricemath_lindblad/__init__.py, python/ricemath_lindblad/__init__.pyi, python/ricemath_lindblad/_functions.py, python/tests/test_part2.py.
Baseline refurb runs successfully in text mode; its four findings are outside the authorized files.
Split native argument conversion from copy-back selection to reduce marshal complexity without changing declared ABI behavior.
Baseline Python suite passed: 1171 tests in 16.31 seconds. Refactored Python Ruff checks and scoped refurb checks pass.
The post-change Python suite and the full declared gate are running; no gate or lint configuration changed.
Post-change Python suite passed: 1171 tests in 17.16 seconds. Ruff check, format check, scoped refurb, and diff whitespace checks pass.
Complexipy is not installed in this environment; the refactor removes nested conversion branches from marshal. Full gate remains in progress.
Full gate reached Go staticcheck, then failed because its default cache is read-only. Retrying with cache directories under /tmp; source and gate stay unchanged.
Gate retry passed Rust tests, lint checks, validation report, and no_std builds; continuing through language binding checks with writable caches.
Finished: full tools/gate.sh exited 0 and ended GATE GREEN with writable temporary caches; final Python step passed 1171 tests in 16.02 seconds.
Only marshalling refactoring and this required work record changed. Scoped refurb is clean; exact Complexipy scoring remains unavailable because the tool is not installed.
