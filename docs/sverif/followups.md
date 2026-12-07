KEY_TAIL: SVERIF-FIX-1-FRESH-POINTS-REST
TITLE: Lindblad SVERIF fix 1: fresh oracle tests for the 33 functions that SVERIF-2 did not cover
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 (SKIPPED statements D1.1 to D4.20). Extend tools/sverif/fresh_points.py with oracle rows (route O from tools/oracle/formulas.py) for the functions not yet in tests/sverif/generated/fresh_points.tsv, and add tests to tests/sverif.rs for them: generator, jumps, trajectory, propagate, rk4, adaptive, steady, spin, entropy, fidelity, driven, correlation, qubit_thermal, coherent_ket. Add tests for the SKIPPED edge and error statements of D3. Files it may change: tools/sverif/fresh_points.py, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the generator is run, when tests/sverif/generated/fresh_points.tsv is read, then it has rows for every public function of the crate and no input equals a fixture input after rounding.
2. Given the new rows, when `cargo test --offline --test sverif` runs, then each test passes in f64 and f32 or is ignored with a finding in docs/sverif/report.md.
3. Given the D3 statements, when the tests run, then each error variant of each function has one call that returns the right name.

KEY_TAIL: SVERIF-FIX-2-BINDING-REPLAY-COVERAGE
TITLE: Lindblad SVERIF fix 2: trace the replay coverage of the C, Go and Python bindings
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 (SKIPPED statements D5.1 to D5.12). Read capi/tests/, go/*_test.go and python/tests/ and name each function and error variant that a replay test does not cover; go/replay_test.go names only complex_expm. Add the missing replay cases, or record the gap in docs/sverif/report.md. Files it may change: tests/sverif.rs, docs/sverif/report.md, capi/tests/mutants_10_zeros.rs, capi/tests/mutants_11_zeros.rs. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each binding present on the base, when its tests are read, then a table in docs/sverif/report.md lists each of the 41 functions with its replay test.
2. Given a function with no replay test, when the row ends, then a test covers it or the report names it as a finding of grade C.
3. Given the error kinds 0 to 5 of the C library, when the tests run, then each kind has one witness.
