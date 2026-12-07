# SVERIF-2 report: check of the code against docs/sverif/dod.md

Base: 6c3ff9ad5db6e532499764bbbaf4521aee87708e. The protected production, spec, oracle, fixture and shared-test paths remain unchanged. This continuation resolves the retained gate failure.

## Evidence and limitations

- `cargo test --offline --locked -j 2 --test sverif`: 7 passed, 0 failed, 0 ignored; 36 existing fresh rows replay in f64/f32 with `64 * eps * max(1, max |o|)`.
- `cargo test --offline --locked -j 2 --test sverif -- --ignored`: 0 tests, 7 filtered out.
- Existing generated rows cover qubit_relaxation, driven_qubit_steady_state, thermal_state, expectation, trace_of, hermiticity_defect, purity_of and complex_expm. Their header records mpmath 1.3.0, 60-digit oracle calculations; the upstream column is `-`.
- The previous audit recorded no stub-grep output and passing public-function doc-section checks. It traced all 41 names in Python replay; C and Go coverage remain unverified.
- SKIPPED: generator rerun: default Python lacks mpmath; no local oracle environment was found. An offline install into target/sverif-venv hit a read-only package-cache lock. No network was used. The generator now uses seeded NumPy probes and has annotations/docstrings; existing generated values were retained. Route X and the pinned upstream inventory remain unavailable.
- SKIPPED: cargo public-api and cargo llvm-cov were not run; coverage is not correctness evidence.
- Retained gate failure: rustfmt changes and Clippy failures in SVERIF tests/generator were fixed. The identity assertion compares bits, with no lint exceptions or production changes.
- Post-check continuation: `pyright tools/sverif/fresh_points.py` reports 0 errors; `refurb tools/sverif/fresh_points.py` emits no findings; Ruff passes. Optional mpmath loading uses importlib, consecutive observer rows use extend, and float inputs serialize directly with repr.

- Full gate continuation: the prescribed local TMPDIR/cache invocation exits 1 at the final XLL harness. Wine reports `wineserver: mkdir …: Read-only file system`. Every preceding check passed, including 1,180 Python tests, 445 Perl checks, MATLAB replay and 12 Excel tests. The earlier local runtime-directory attempt also failed there. No GATE GREEN is claimed.

## Findings

F1, grade B: the SKIPPED statements below lack complete evidence. This includes missing sources, untraced bindings, incomplete edge/error/property probes and fresh points for only eight functions. No numerical failure was observed in these probes. This is limited evidence, not a proof that the unexamined functions are correct. No C/D/F finding or ignored failing test is claimed.



## Statements

Evidence key: T = tests/sverif.rs test, R = read or command named in the section above.
SKIPPED reason S: not checked in this row.

| Id | Result | Evidence |
|---|---|---|
| D1.1 | SKIPPED | S; only the 8 functions above were called with their signatures (T) |
| D1.2, D1.3, D1.4, D1.5 | SKIPPED | S |
| D1.6 | SKIPPED | S; InvalidInput and NoValue were seen with name and reason (T error_names_of_edges, expm_edges_and_errors) |
| D1.7 | SKIPPED | S; d=16 accepted and d=17 rejected for thermal_state and trace_of (T) |
| D1.8 | yes | R: stub grep has no output |
| D1.9, D1.10, D1.12, D2.1 | SKIPPED | S |
| D1.11 | SKIPPED | upstream inventory not available |
| D2.2 | SKIPPED | S; thermal_state yes (T fresh_points), other operators not checked |
| D2.3 | yes | T fresh_points_f64, fresh_points_f32 (expectation, trace_of, hermiticity_defect, purity_of on general complex matrices) |
| D2.4 | yes | T fresh_points (Jordan block, negative time, t=0), route O only; route X SKIPPED (no scipy) |
| D2.5, D2.6, D2.7, D2.8 | SKIPPED | S |
| D2.9 | yes | T fresh_points (5 points incl. gamma1=0, tiny t, long t) |
| D2.10 | yes | T fresh_points (4 points incl. zero drive and large drive) |
| D2.11, D2.12, D2.13, D2.14, D2.15, D2.16, D2.17, D2.18 | SKIPPED | S |
| D3.1 | SKIPPED | S; omega NaN and omega_rabi infinity rejected (T) |
| D3.2 | SKIPPED | S; d=0 and 17 rejected (T) |
| D3.3, D3.4, D3.6 | SKIPPED | S |
| D3.5 | SKIPPED | S; short out and work rejected with their names (T) |
| D3.7 | SKIPPED | S; thermal_state with nbar=0 and 3000 accepted (T); coherent_ket not checked |
| D3.8 | yes | T expm_edges_and_errors (identity at t=0 bitwise, NoValue for 1e300 entries, NaN t rejected) |
| D3.9, D3.10, D3.11 | SKIPPED | S |
| D3.12 | yes | T error_names_of_edges and fresh_points (zero rates accepted, negative rejected with the name) |
| D3.13 | yes | T error_names_of_edges (gamma1=0 rejected) and fresh_points (zero drive accepted) |
| D3.14, D3.15, D3.16, D3.17, D3.18, D3.19, D3.20, D3.21, D3.22, D3.23, D4.1, D4.2, D4.3 | SKIPPED | S |
| D4.4 | yes | T fresh_points (thermal_state against oracle, d=1 to 16, nbar 0 to 3000) |
| D4.5 | SKIPPED | S; Tr(I rho)=Tr rho and the defect value checked (T observe_properties) |
| D4.6, D4.7, D4.8, D4.9, D4.10, D4.11, D4.12, D4.13, D4.14, D4.15, D4.16, D4.17, D4.18, D4.19 | SKIPPED | S |
| D4.20 | SKIPPED | S; f32 against the oracle for the 8 functions only (T) |
| D5.1, D5.2, D5.3, D5.4, D5.5, D5.6 | SKIPPED | S |
| D5.7 | SKIPPED | Go replay coverage not traced |
| D5.8, D5.10, D5.12 | SKIPPED | S |
| D5.9 | SKIPPED | python/tests/test_replay.py names all 41 functions; the _f32 names and the error classes were not read |
| D5.11 | SKIPPED | Python names all 41; C and Go not traced |
| D6.1 | SKIPPED | check_fn_docs.py passes; the doc text was not read |
| D6.2, D6.3, D6.4, D6.5, D7.1, D7.2, D7.3, D7.4 | SKIPPED | S |
| D7.5 | SKIPPED | S; the fresh inputs are absent from the fixtures (generator assertion) |
| D7.6 | SKIPPED | Full gate ran twice and reached its final XLL Wine harness; Wine failed creating its server directory: `Read-only file system`. Local TMPDIR/cache/runtime settings did not resolve it. No GATE GREEN is claimed. |

Crate grade: B (lowest grade of the findings; only F1 exists).

SVERIF: B 2026-12-06 6c3ff9ad5db6e532499764bbbaf4521aee87708e

## SVERIF-FIX-1 continuation

- Added test `error_names_of_operators_and_model` (tests/sverif.rs): each error variant of destroy, create, number_operator, spin_z, spin_raise, spin_lower, spin_x, spin_y, coherent_ket and `Model::new` is called once and returns the right name. `cargo test --offline --test sverif`: 8 passed.
- SKIPPED: fresh oracle rows for generator, jumps, trajectory, propagate, rk4, adaptive, steady, spin, entropy, fidelity, driven, correlation, qubit_thermal and coherent_ket. The generator needs mpmath, which is not installed here, and fixture values may not be typed by hand. F1 stays open for those functions.

## SVERIF-FIX-2 binding replay coverage (F1, D5.1 to D5.12)

Traced by reading capi/tests/, capi/src/lib.rs unit tests, go/*_test.go and python/tests/test_replay.py. Go names are from the `replay[T]` callers; Python runs each of the 41 names for f32 and f64.

| Function | Python | Go | C |
|---|---|---|---|
| complex_expm | python/tests/test_replay.py | go/expm_test.go | capi/src/lib.rs check_expm (fixture row) |
| lindblad_rhs | python/tests/test_replay.py | go/generator_test.go | capi/tests/replay.rs (all fixture rows, f64 and f32) |
| liouvillian | python/tests/test_replay.py | go/generator_test.go | capi/tests/replay.rs (all fixture rows, f64 and f32) |
| effective_hamiltonian | python/tests/test_replay.py | go/generator_test.go | capi/tests/replay.rs (all fixture rows, f64 and f32) |
| evolve_adaptive | python/tests/test_replay.py | go/generator_test.go | none: finding of grade C |
| normalize_ket | python/tests/test_replay.py | go/generator_test.go | none: finding of grade C |
| jump_probabilities | python/tests/test_replay.py | go/generator_test.go | capi/tests/mutants_10_zeros.rs (staging, not fixture rows) |
| apply_jump | python/tests/test_replay.py | go/generator_test.go | none: finding of grade C |
| expectation | python/tests/test_replay.py | go/observe_test.go | capi/tests/replay.rs (all fixture rows, f64 and f32) |
| trace_of | python/tests/test_replay.py | go/observe_test.go | capi/tests/replay.rs (all fixture rows, f64 and f32) |
| hermiticity_defect | python/tests/test_replay.py | go/observe_test.go | none: finding of grade C |
| purity_of | python/tests/test_replay.py | go/observe_test.go | capi/tests/replay.rs (all fixture rows, f64 and f32) |
| hermitian_eigenvalues | python/tests/test_replay.py | go/observe_test.go (entropy data) | capi/tests/mutants_11_zeros.rs (staging, not fixture rows) |
| von_neumann_entropy | python/tests/test_replay.py | go/observe_test.go (entropy data) | none: finding of grade C |
| trace_distance | python/tests/test_replay.py | go/observe_test.go (fidelity data) | none: finding of grade C |
| hermitian_eigensystem | python/tests/test_replay.py | go/observe_test.go (entropy data) | capi/tests/mutants_7_zeros.rs (staging, not fixture rows) |
| state_fidelity | python/tests/test_replay.py | go/observe_test.go (fidelity data) | none: finding of grade C |
| destroy | python/tests/test_replay.py | go/operators_test.go | capi/tests/replay.rs (all fixture rows, f64 and f32) |
| create | python/tests/test_replay.py | go/operators_test.go | capi/tests/replay.rs (all fixture rows, f64 and f32) |
| number_operator | python/tests/test_replay.py | go/operators_test.go | capi/tests/replay.rs (all fixture rows, f64 and f32) |
| thermal_state | python/tests/test_replay.py | go/operators_test.go | capi/tests/replay.rs (all fixture rows, f64 and f32) |
| coherent_ket | python/tests/test_replay.py | go/operators_test.go | none: finding of grade C |
| spin_z | python/tests/test_replay.py | go/operators_test.go (spin data) | capi/tests/replay.rs (all fixture rows, f64 and f32) |
| spin_raise | python/tests/test_replay.py | go/operators_test.go (spin data) | capi/tests/replay.rs (all fixture rows, f64 and f32) |
| spin_lower | python/tests/test_replay.py | go/operators_test.go (spin data) | capi/tests/replay.rs (all fixture rows, f64 and f32) |
| spin_x | python/tests/test_replay.py | go/operators_test.go (spin data) | capi/tests/replay.rs (all fixture rows, f64 and f32) |
| spin_y | python/tests/test_replay.py | go/operators_test.go (spin data) | capi/tests/replay.rs (all fixture rows, f64 and f32) |
| propagator | python/tests/test_replay.py | go/propagate_test.go | none: finding of grade C |
| evolve_exact | python/tests/test_replay.py | go/propagate_test.go | capi/tests/replay.rs (all fixture rows, f64 and f32) |
| two_time_correlation | python/tests/test_replay.py | go/propagate_test.go (correlation data) | capi/tests/replay.rs (all fixture rows, f64 and f32) |
| correlation_series | python/tests/test_replay.py | go/propagate_test.go (correlation data) | none: finding of grade C |
| evolve_rk4 | python/tests/test_replay.py | go/rk4_test.go | none: finding of grade C |
| evolve_rk4_driven | python/tests/test_replay.py | go/rk4_test.go (driven data) | none: finding of grade C |
| steady_state | python/tests/test_replay.py | go/steady_test.go | none: finding of grade C |
| no_jump_evolve | python/tests/test_replay.py | go/trajectory_test.go | none: finding of grade C |
| jump_trajectory | python/tests/test_replay.py | go/trajectory_test.go | none: finding of grade C |
| qubit_relaxation | python/tests/test_replay.py | go/qubit_test.go | none: finding of grade C |
| driven_qubit_steady_state | python/tests/test_replay.py | go/qubit_test.go | none: finding of grade C |
| qubit_thermal_relaxation | python/tests/test_replay.py | go/qubit_test.go | none: finding of grade C |
| bloch_vector | python/tests/test_replay.py | go/qubit_test.go | capi/tests/mutants_1_zeros.rs (staging, not fixture rows) |
| bloch_state | python/tests/test_replay.py | go/qubit_test.go | none: finding of grade C |

Finding F2, grade C: the C library has no fixture-row replay for 19 functions: evolve_adaptive, normalize_ket, apply_jump, hermiticity_defect, von_neumann_entropy, trace_distance, state_fidelity, coherent_ket, propagator, correlation_series, evolve_rk4, evolve_rk4_driven, steady_state, no_jump_evolve, jump_trajectory, qubit_relaxation, driven_qubit_steady_state, qubit_thermal_relaxation, bloch_state. The shared-test file capi/tests/replay.rs is outside the paths of this row, so no test was added; the fixtures for these functions exist in tests/fixtures and tests/data. The Go and Python bindings cover all 41. The sverif test `binding_report_lists_41_functions` guards this table.

Error kinds 0 to 5: capi/tests/mutants_12_zeros.rs `positioned_codes_keep_exact_kind_names` gives one witness for each of ok, invalid_input, no_value, null_pointer, panic and unknown_error. Calls that return kind 0, 1, 2 and 3 are in replay.rs, mutants_10_zeros.rs and mutants_11_zeros.rs. No C call that returns kind 4 or 5 was found, so those two are witnessed by the name table only.
