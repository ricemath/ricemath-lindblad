# SVERIF recheck 2: evidence against docs/sverif/dod.md

## Open-findings repair status

This section supersedes the historical open/closed labels and gate claims below. No new grade is
assigned. The complete disposition, including every skipped or partial obligation, is in the
"Open-findings repair evidence" section of `docs/sverif/followups.md`.

- F5: repaired as a checked disclosure that no source text was read; no locator was invented.
- F10a: repaired by the crate-level physical-state assumptions and
  `crate_doc_distinguishes_physical_states_from_unchecked_matrices` (failed before the doc repair).
- F18: repaired by `spec/batch.toml` and `f18_batch_functions_have_a_spec` (failed before the spec
  repair); the existing spec checker now validates the batch contracts and their route test names.
  No verification test remains ignored.
- F17: all-function edge/buffer, overflow and f32-loss tests pass. The sweep-cap search is not a
  nonconvergence proof. The second-route properties are not 60-digit independent S routes for all
  functions, and the literal error inventory retains documented unwitnessed defensive branches.
- F10/D7.2: stored bound checks pass; the original eight-times-mirror-error calibration is still
  unproved. Existing limits are preserved, rather than increased to accommodate results.
- D1.11: remains unavailable: this task prohibits fetching the missing upstream inventory.
- Fresh generator: `fresh_generator_excludes_plain_call_pins` exposed a KeyError in `data_keys` on
  the newer plain-call pins. The generator now excludes that non-oracle table, matching the Rust
  reader. The 286-row artifact is regenerated through its generator and reproduces exactly; protected
  fixtures and tolerance policy are unchanged.
- Repository audits now read inputs at runtime from `CARGO_MANIFEST_DIR`; missing repository
  folders print one skip line, while missing files in an existing folder still fail.
- Focused repair validation: 81 verification tests pass with zero ignored; batch and documentation
  tests pass in the same focused command. Oracle regeneration reports 286 rows, reproducible check
  true, scipy present and five O/S Pade comparisons. Spec, fixture-manifest, lint, Clippy, formatting,
  bibliography, binding-generator and complete number-form checks pass.
- Full gate execution belongs to merge testing and is forbidden in this run. Historical GATE GREEN
  statements below do not establish a gate result for this head.

Base: 2bdba071003288384ada5572aaa539ee20999cd1. Rechecked after the six R2 fix rows.
This recheck changes only this report and docs/sverif/followups.md (and its worker notes).
Current results: the findings, the statement table and "Recheck 2 after the six R2 fix rows".

## Previous recheck evidence and limitations

- Baseline `nice -n 10 cargo test --offline --locked -j 2 --test sverif`: 9 passed, 0 failed, 0 ignored, 0.01 s. No existing ignored test required re-enabling.
- Added coverage witnesses in tests/sverif.rs. Before ignoring them, `fresh_oracle_covers_all_functions` failed with 8 versus 41 names (F1); `c_fixture_replay_covers_missing_functions` failed with the 19 names previously reported absent from the C replay table (F2). These are coverage failures, not numerical failures.
- Default isolated Python still cannot import mpmath. The supplied isolated oracle environment imports mpmath 1.4.1, numpy 2.5.5 and scipy 1.18.1. No install or network access was needed.
- `tools/sverif/fresh_points.py --check --upstream-src scipy` now recomputes the stored inputs without writing generated data. The check compares 60-digit route O results to stored 17-digit decimals within 2e-16 scale, and scipy.linalg.expm to route O within 64 binary64 eps scale. Output: `check: 36 oracle rows unchanged; 5 route X comparisons`; `regenerated input sequence matches stored rows: False`; `36 rows; scipy: present`. Exit 0; the input mismatch is disclosed, not treated as reproduction success.
- The generator still produces only 36 rows for eight functions. Its current NumPy random probes differ from the stored artifact's inputs; regeneration is not claimed reproducible. The read-only check evaluates the stored inputs directly through the independent oracle definitions. F1 remains open for coverage and reproducibility.
- SVERIF-FIX-R2-3 (spectral and qubit): `tools/sverif/fresh_points.py` now writes 94 rows for 16 functions. New functions: hermitian_eigenvalues, hermitian_eigensystem (spectrum rows; vectors checked by residual), von_neumann_entropy, trace_distance, state_fidelity (noncommuting pairs, rank-deficient pair, identical states), qubit_thermal_relaxation, bloch_vector, bloch_state. Route O is mpmath at 60 digits (`eigh`; the thermal row uses `expm` of a 4 by 4 Lindblad superoperator). Route X is numpy float64 (`eigvalsh`, `eigh` square roots, closed form and Pauli traces); scipy is not installed here, so complex_expm rows keep no route X column in this artifact. The tsv was written by the generator, no value typed by hand.
- Tests in tests/sverif.rs: `fresh_points_f64`, `fresh_points_f32` replay all 94 rows against route O and route X within 64 eps; `fresh_rows_have_oracle_and_route_x_for_spectral_and_qubit`; D3/D4: `eigensystem_residuals_and_degeneracy` (A v = w v, V^H V = I, repeated eigenvalues), `physical_state_identities` (pure/mixed entropy, distance 0 and 1, fidelity symmetry, Fuchs-van de Graaf), `d4_15_spectral_properties`, `d4_17_thermal_bloch_properties` (trace, nbar 0 reduction, thermal limit, Bloch round trips), `error_names_of_spectral_and_qubit_edges` (named InvalidInput arguments). Each runs in well under 1 s. `fresh_oracle_covers_all_functions` stays ignored: 16 of 41 functions are covered.
- Merge of R2-3 (spectral and qubit) with R2-1 (dynamics): the generator writes 280 rows (222 dynamics-era rows plus 58 spectral and qubit rows), and `--check --upstream-src scipy` reports byte-identical regeneration. The fresh rows now name all 41 functions, so `fresh_oracle_covers_all_functions` is enabled and passes. This closes the name coverage part of F1 only; the other F1 obligations below stay open.
- The C replay table in capi/tests/replay.rs has 17 functions in both precisions. Contrary to the earlier report, capi/src/lib.rs also selects fixture rows via `fx`/`fo` and checks C/core parity: `suite` expands for f32/f64; examples include `adaptive_evolve`, `jumps_normalize`, `observe_entropy`, `part4_propagator`, `part4_bloch_state` and `part4_jump_trajectory`. `rows` selects one successful row with `find`; this does not prove replay of every applicable success/error row. The remaining 24 operations therefore have partial rather than absent C evidence (F2).
- The binding inventory below retains all 41 names. Go replay callers and Python's FUNCTIONS dispatch cover those names in both precisions. This establishes dispatch coverage, not every D5 contract or fresh-point parity.
- capi/tests/mutants_12_zeros.rs `positioned_codes_keep_exact_kind_names` checks kinds 0 through 5 and unknown 255, including positioned codes. Kinds 4/5 have helper-name witnesses, not induced panic/unknown public-call witnesses; D5.3 remains partial.
- Ruff passes; Pyright reports `0 errors, 0 warnings, 0 informations`; Refurb emits no findings for tools/sverif/fresh_points.py.
- Source text and a scoped upstream crosswalk remain unavailable: QuTiP is not installed; no books, papers or upstream documentation were fetched. Availability of numerical packages does not establish citation or upstream completeness. cargo public-api and cargo llvm-cov were not run; neither would close numerical coverage gaps.

## Findings

F1, CLOSED (recheck 2): its witness `fresh_oracle_covers_all_functions` is enabled and passes. 251 fresh rows name all 41 functions, `fresh_points_f64` and `fresh_points_f32` replay them, and the generator check reproduces the artifact. The proof gaps that F1 also held are now F13 to F16.

F2, CLOSED (recheck 2): `c_fixture_replay_covers_missing_functions` is enabled and passes; capi/tests/replay.rs replays all 41 functions.

F3 to F12 are under "Findings (open)" below; F4, F11 and F12 are closed there. None of F3 to F16 has an ignored test: each is a gap in proof, documentation or files, not a failing check.

F13, CLOSED (R3-3): D2.7, D2.8 and D2.14 have generated method routes; the other D3 statements of F13 have witnesses in tests/sverif.rs (`edge_*`). D3.5, D3.6 and what is not exhaustive are F17.

F14, CLOSED (R3-3): the input and boundary statements have witnesses in tests/sverif.rs (`edge_*`). D3.1, D3.2 and what is not exhaustive are F17. No code defect was found.

F15, CLOSED (R3-4): D4.4 to D4.17 each have a passing witness in f32 and f64 (tests d4_04 to d4_17 in tests/sverif.rs); no new finding.

F16, CLOSED in the tests, gate pending: `tests/sverif.rs` `binding_core_results` writes core values and error details for the fresh rows (both precisions, one invalid-input row per function, one no-value row) to `target/sverif/core.tsv`; the C, wasm, Go and ctypes contract tests replay it. C, wasm and ctypes compare bits; Go (a separate implementation) compares within twice the fresh-row bound. `python/tests/test_sverif.py` needs its executable bit before the Python lint of `tools/gate.sh` passes.

F17, OPEN, grade C: remaining proof gaps: D3.1, D3.2, D3.5, D3.6 (sampled functions only, no new witness), D3.18 (64-sweep limit not reached), D3.20 (overflow, outside the ball), D3.22 (NoValue propagation), D3.23 (f32-only loss), D7.3 (route S), D7.4 (error-branch inventory).
2026-12-26, F17 PARTIAL, closed in tests/sverif.rs: D3.1 and D3.2 by `every_public_function_is_in_the_edge_table` (fails for a public function that is not in the table; all 41 are) and `invalid_and_extreme_values_of_every_function` (per argument: NaN, infinities, negative where not allowed, short and long slices, d = 0 and usize::MAX, steps, which and tol, with the smallest subnormal and the largest finite number, in f32 and f64); D3.5 and D3.6 by `short_buffers_are_refused_and_long_buffers_keep_their_tail` (one entry short gives InvalidInput; marker values after the result stay; `correlation_series` writes its whole `out` by design, its length is the sample count); D3.18 by `no_input_found_that_reaches_the_sweep_limit` (640 Hermitian matrices per type, d = 1 to 16, scales 1e-6 to 1e6, repeated and near-degenerate; none reaches 64 sweeps; this is a search, not a proof, and the Jacobi method is known to converge in a few sweeps for such inputs); D3.20 and D3.22 by `overflow_outside_ball_and_novalue_propagation`; D3.23 by `value_lost_only_in_single_precision`. No wrong value was found and `src/` is unchanged. Still open: D7.3 (a second route for each function with one route) and D7.4 (the list of error branches, each with its test); the table covers the argument checks of each function, not a per-branch list.
2026-12-26, F17 closed for D7.3 and D7.4 in tests/sverif.rs: D7.3 by `second::every_function_has_a_second_route_that_agrees` (each of the 41 functions in `FUNCTIONS` has a route that does not call it: plain matrix algebra, a closed form, or another public function; a function without a route panics and names itself; every gap is below 1e-6, the rk4 comparison at 4000 steps being the loosest); D7.4 by `second::every_error_branch_is_listed_and_reached` (each literal reason of `src/` is in the list `BRANCHES` with the test that reaches it, a new reason fails the test, and the overflow, spectrum, thermal and not-unique branches are reached in the test itself). One branch has no input: "zero jump weights" in `jump_trajectory` (all jump weights zero while the no-jump norm fell below the draw); it comes from the same L^+L as the norm loss, so it guards a rounding case and is listed as such. No wrong value was found and `src/` is unchanged.

## Statements (recheck 2)

Each old SKIPPED/no statement was reconsidered against the fixes, focused tests and available tools. SKIPPED means the full stated obligation is still unproved; partial successes are named explicitly. A passing existing fixture test is not a substitute for the fresh or exhaustive check required by dod.md.

| Id | Result | Evidence / remaining proof |
|---|---|---|
| D1.1 | yes | fresh_points_f64/f32 call all 41 functions under their module or root path in both precisions, so argument and return types compile. Lifetimes are not checked separately. |
| D1.2 | yes | root_exports_compile imports the 25 original functions from the crate root. |
| D1.3 | yes | public_support_api_usage uses every listed constant and method in f32 and f64. The compile_fail doc test of `Float` (src/float.rs) is the sealing witness. |
| D1.4 | yes | public_support_api_usage uses the fields, methods and operators in f32 and f64. |
| D1.5 | yes | public_support_api_usage checks a one-jump model; multi_jump_model_accessors checks each accessor on a three-jump model in f32 and f64. |
| D1.6 | yes | Both variants, Display, core::error::Error, PartialEq and Debug used. The compile_fail doc test of `Error` (src/error.rs) is the non_exhaustive witness. |
| D1.7 | yes | MAX_DIM and MAX_SUPER asserted; generator_and_evolution_identities checks every Liouvillian column against its matrix unit (row-major vec); fresh two-jump models check consecutive jump blocks. |
| D1.8 | yes | Gate check_specs: 17 specs, 41 functions, 41 implemented; prior placeholder check retained. |
| D1.9 | yes | A search of src/ finds no Vec, Box, String, format!, alloc or std path; math goes through src/float.rs to libm; the gate builds without std and for the microcontroller; forbid(unsafe_code); libm is the one dependency. |
| D1.10 | yes | Scope crosswalk below, from PLAN.md in this repository. |
| D1.12 | yes | Scope crosswalk below, binding row. |
| D1.11 | SKIPPED | No upstream inventory is available under the provenance rules; see Unavailable evidence. |
| D2.1 | yes | fresh_points_f64/f32: RHS, Liouvillian and effective Hamiltonian on fresh complex d=2/3 multichannel models; independent 60-digit O and numpy X. |
| D2.2 | yes | fresh_points_f64/f32: destroy, create, number_operator, thermal_state and coherent_ket rows with O and X. |
| D2.3 | yes | Fresh O/X replay passes in both precisions on general complex matrices. |
| D2.4 | yes | Five complex_expm rows, including a Jordan block: route O (mpmath Taylor) against route S (mpmath Pade, tools/oracle/formulas.py s_expm) within 1e-40*scale in the generator, and against route X (scipy.linalg.expm) in the stored columns; fresh_points_f64/f32 replay them. |
| D2.5 | yes | fresh_points_f64/f32: Taylor O versus scipy/Kronecker X on density and general complex inputs, with zero/positive/negative times. |
| D2.6 | yes | fresh_points_f64/f32: commutator discrete RK4 O versus independent matrix-polynomial X, including one step; continuous expm discrepancy recorded separately. |
| D2.7 | yes | method_routes_match_independent_replays: generated tableau and controller replay (60-digit O, numpy X); accepted count and state, including rejected steps, in both types. |
| D2.8 | yes | method_routes_match_independent_replays: generated normalized null eigenvector (O mpmath eig, X numpy SVD). |
| D2.9, D2.10 | yes | Fresh relaxation/driven closed-form O (5/4 points) now has independent X model comparisons in both precisions. |
| D2.11, D2.12 | yes | fresh_points_f64/f32: normalization, rates, selected jumps, survival and zero/one/multiple-jump trajectories; O Taylor/bisection versus X scipy/Brent. Minimum decision margins exceed 0.01. |
| D2.13 | yes | fresh_points_f64/f32: fresh rows for the five spin functions. |
| D2.14 | yes | method_routes_match_independent_replays: generated replay of the stop rule with each eps, both sides of the threshold; X (eigh) covers eigenvalues only. |
| D2.15, D2.16, D2.17, D2.18 | yes | fresh_points_f64/f32: fidelity (with a rank-deficient pair), thermal qubit, Bloch, driven RK4 and both correlations, each with O and X. |
| D3.1, D3.2 | yes | `every_public_function_is_in_the_edge_table` and `invalid_and_extreme_values_of_every_function` cover all 41 scalar functions in both precisions. |
| D3.3 | yes | edge_checks_in_both_precisions: shapes, rates, empty and zero-rate models. |
| D3.4 | yes | edge_checks_in_both_precisions: half, equal and twice 64 eps m on an upper entry and an imaginary diagonal. |
| D3.5, D3.6 | yes | `short_buffers_are_refused_and_long_buffers_keep_their_tail` and the argument-order inventory cover all 41 functions; correlation_series uses the entire output as its sample count. |
| D3.7 | yes | edge_oscillator_expm_and_rk4 and coherent_magnitude_boundaries: next value above 64 and the largest nbar in both types. |
| D3.8 | yes | edge_oscillator_expm_and_rk4 and expm_edges_and_errors: tiny and signed time, f32-only overflow, huge norm. |
| D3.9, D3.10, D3.11 | yes | edge_oscillator_expm_and_rk4 (D3.9) and edge_solver_limits: step and tolerance endpoints, attempt limit, nonunique system and pivot threshold. |
| D3.12 | yes | error_names_of_edges and fresh relaxation rows: zero accepted, negative rates named. |
| D3.13 | yes | edge_checks_in_both_precisions: signed detuning and drive, scales 2^+-900 (f64) and 2^+-100 (f32). |
| D3.14, D3.15, D3.16, D3.17 | yes | edge_kets_and_jump_indices, edge_trajectory and survival_jump_decisions_and_ensemble. |
| D3.18 | partial | `no_input_found_that_reaches_the_sweep_limit` searches 640 matrices per precision; no cap-reaching input is known. The 64-sweep runtime guard remains unproved by a public nonconvergence witness. |
| D3.19, D3.20, D3.21, D3.22, D3.23 | yes | `overflow_outside_ball_and_novalue_propagation`, `value_lost_only_in_single_precision` and existing edge tests cover overflow, outside-ball inputs and propagation in both precisions. |
| D4.1, D4.2, D4.3 | yes | generator_and_evolution_identities (Liouvillian columns, trace, Hermiticity, effective Hamiltonian) and ladder_identities_d1_to_16. |
| D4.4 | yes | d4_04_oscillator_identities: d=1..16; weights nonnegative, normalized, nonincreasing; vacuum at nbar=0; within d/nbar of I/d at nbar=1e6; coherent unit norm, annihilation identity below the last level and the boundary residual. |
| D4.5 | yes | d4_05_observation_identities: d=1..16; identity expectation, complex linearity, Hermiticity defect, pure purity 1 and purity of I/d. |
| D4.6 | yes | d4_06_exponential_identities: zero time, inverse, complex diagonal, unitary exp(-iH), 2 by 2 determinant. |
| D4.7 | yes | d4_07_propagator_identities: a two-jump qutrit; semigroup, trace of every column, fixed steady state, Hermiticity and eigenvalues of states evolved from a pure state. |
| D4.8 | yes | d4_08_integrator_properties: RK4 error ratios in 12..24 for 4, 8, 16 steps, adaptive tolerance rule, step counts and trace. The reference is the crate closed form qubit_relaxation (no integrator or expm; checked against route O by fresh_points), not a new oracle row. |
| D4.9 | yes | d4_09_steady_identities: trace, Hermiticity, L(rho_ss) residual by lindblad_rhs; thermal oscillator d=2..5 and the driven qubit. |
| D4.10 | yes | d4_10_qubit_properties: input trace 2, Hermiticity, zero and long time; driven population below one half, growing, even in the drive and scale invariant. |
| D4.11 | yes | d4_11_jump_identities: positive normalization factor, total rate against weighted L dagger L expectations, complex eigenvalue jump. |
| D4.12 | yes | d4_12_survival_properties (exponential survival, phase, no channels) with survival_jump_decisions_and_ensemble (nonincreasing survival). |
| D4.13 | yes | d4_13_trajectory_ensemble: driven damped qubit, 256 deterministic samples, Hoeffding 99.9 percent bound per real component fixed before sampling; normalized outputs. With survival_jump_decisions_and_ensemble this is two models. |
| D4.14 | yes | d4_14_spin_algebra: d=1..16 in both precisions with the 64 eps j^2 bound, and the exact C11 signs at d=2. |
| D4.15 | yes | d4_15_spectral_properties: orthonormality, residual and reconstruction with a degenerate case; entropy of pure states and I/d for d=1..16; distance symmetry, zero and unitary invariance. Orthogonal distance 1: d4_16_fidelity_properties. |
| D4.16 | yes | d4_16_fidelity_properties: symmetry, identical, orthogonal, squared overlap and unitary invariance for noncommuting states. |
| D4.17 | yes | d4_17_thermal_bloch_properties: nbar=0 reduction, input trace 2, thermal populations, Hermiticity and Bloch round trips. |
| D4.18, D4.19 | yes | periodic_drive_and_correlation_identities_and_edges. |
| D4.20 | yes | fresh_points_f64 and fresh_points_f32 replay all 251 rows (41 functions) against the same O/X within the bound of each precision. |
| D5.1 | PASS | C, wasm, Go and ctypes each run all 41 operations in both precisions; the pyo3 package is outside D5.1. |
| D5.2 | PASS | capi/tests/sverif.c calls all 82 mathematical declarations; `binding_core_results` counts 85 declarations in the header. |
| D5.3 | PASS (review) | Kinds 0 to 3 are induced. Kinds 4 and 5: defensive-path review. capi/src/lib.rs wraps calls in `catch_unwind` as a guard; no public input is known to reach either kind. Their names (C) and Python classes are witnessed. |
| D5.4 | PASS (review for threads) | C: outputs untouched on every error row, null detail gives the same code, success leaves clean detail. Concurrency: the caller owns the detail; no new threaded C test. |
| D5.5, D5.6 | PASS | wasm/tests/sverif.mjs: all 41 methods and `call`, both precisions, error status, code, input, reason and detail. |
| D5.7, D5.8 | PASS | go/sverif_test.go: all 41 operations, model accessors, complex constructors, both error types. |
| D5.9, D5.10 | PASS | python/tests/test_sverif.py: 82 callables, five exception classes; test_part1.py `test_package` covers LibraryNotFoundError. |
| D5.11 | PASS | Fixture replay: C (capi/tests/replay.rs), wasm, Python (test_every_function_covered) and Go (tests/sverif.rs go_fixture_replay_names_every_function, which checks that each name appears). |
| D5.12 | PASS | Core parity on the fresh rows in all four bindings. |
| D6.1 | partial | public_item_doc_gaps_are_all_in_findings screens 66 public items for a unit or dimensionless statement; gaps of F7 were closed in R3. Presence only: ranges, shapes, header and binding docs were not judged. |
| D6.2 | yes | `spec_entries_with_read_none_say_the_text_was_not_read` checks explicit no-text disclosure in all 41 scalar citations; batch contracts also disclose their provenance. |
| D6.3 | partial | Every public item has an f32 statement (F8, closed in R3). Presence only was checked; no rounding probe. |
| D6.4 | partial | Every public item has a rustdoc code block (F9 and F3, closed in R3). Binding examples run in the gate but are not mapped item by item. |
| D6.5 | yes | The convention checklist below is supplemented by the crate-level physical-state distinction, checked by `crate_doc_distinguishes_physical_states_from_unchecked_matrices`. |
| D7.1 | yes | check_fixtures matches the 17 MANIFEST files, the 12 of tests/data included; manifest_lists_every_data_file checks that each is listed. The fresh generator takes no value from the crate. |
| D7.2 | partial | fresh_rows_follow_route_and_bound_policy pins k and the method allowance; replay uses (k*eps+method)*scale. d7_2_spec_bounds_recomputed_from_c8 recomputes k and scale of both fixture files; the 8x mirror-error part is not recomputed (F10). |
| D7.3 | partial | O/X and Taylor/Pade checks remain. `second::every_function_has_a_second_route_that_agrees` adds properties, including comparisons through other public functions; it does not establish independent high-precision S coverage for every function. |
| D7.4 | partial | The enabled F18 witness closes batch-spec coverage. `second::every_error_branch_is_listed_and_reached` inventories reasons but explicitly lists defensive branches with no public witness; no mutation run is authorized. |
| D7.5 | yes | fresh_inputs_are_excluded_from_every_fixture_set covers tests/fixtures and tests/data; O is independent of the crate; trajectory margins and bounds are recorded in each row. |
| D7.6 | pending | No gate was run in this repair session: the run instructions reserve it for merge testing. Historical gate evidence is retained below only as history. |

## SVERIF-FIX-2 binding replay coverage

Python/Go paths identify their dispatch tests. C entries distinguish complete replay-table coverage from selected fixture/staging checks; partial evidence is not zero coverage.

| Function | Python | Go | C |
|---|---|---|---|
| complex_expm | python/tests/test_replay.py | go/expm_test.go | capi/tests/replay.rs (all fixture rows, f64 and f32) |
| lindblad_rhs | python/tests/test_replay.py | go/generator_test.go | capi/tests/replay.rs (all fixture rows, f64 and f32) |
| liouvillian | python/tests/test_replay.py | go/generator_test.go | capi/tests/replay.rs (all fixture rows, f64 and f32) |
| effective_hamiltonian | python/tests/test_replay.py | go/generator_test.go | capi/tests/replay.rs (all fixture rows, f64 and f32) |
| evolve_adaptive | python/tests/test_replay.py | go/generator_test.go | capi/tests/replay.rs (all fixture rows, f64 and f32) |
| normalize_ket | python/tests/test_replay.py | go/generator_test.go | capi/tests/replay.rs (all fixture rows, f64 and f32) |
| jump_probabilities | python/tests/test_replay.py | go/generator_test.go | capi/tests/replay.rs (all fixture rows, f64 and f32) |
| apply_jump | python/tests/test_replay.py | go/generator_test.go | capi/tests/replay.rs (all fixture rows, f64 and f32) |
| expectation | python/tests/test_replay.py | go/observe_test.go | capi/tests/replay.rs (all fixture rows, f64 and f32) |
| trace_of | python/tests/test_replay.py | go/observe_test.go | capi/tests/replay.rs (all fixture rows, f64 and f32) |
| hermiticity_defect | python/tests/test_replay.py | go/observe_test.go | capi/tests/replay.rs (all fixture rows, f64 and f32) |
| purity_of | python/tests/test_replay.py | go/observe_test.go | capi/tests/replay.rs (all fixture rows, f64 and f32) |
| hermitian_eigenvalues | python/tests/test_replay.py | go/observe_test.go (entropy data) | capi/tests/replay.rs (all fixture rows, f64 and f32) |
| von_neumann_entropy | python/tests/test_replay.py | go/observe_test.go (entropy data) | capi/tests/replay.rs (all fixture rows, f64 and f32) |
| trace_distance | python/tests/test_replay.py | go/observe_test.go (fidelity data) | capi/tests/replay.rs (all fixture rows, f64 and f32) |
| hermitian_eigensystem | python/tests/test_replay.py | go/observe_test.go (entropy data) | capi/tests/replay.rs (all fixture rows, f64 and f32) |
| state_fidelity | python/tests/test_replay.py | go/observe_test.go (fidelity data) | capi/tests/replay.rs (all fixture rows, f64 and f32) |
| destroy | python/tests/test_replay.py | go/operators_test.go | capi/tests/replay.rs (all fixture rows, f64 and f32) |
| create | python/tests/test_replay.py | go/operators_test.go | capi/tests/replay.rs (all fixture rows, f64 and f32) |
| number_operator | python/tests/test_replay.py | go/operators_test.go | capi/tests/replay.rs (all fixture rows, f64 and f32) |
| thermal_state | python/tests/test_replay.py | go/operators_test.go | capi/tests/replay.rs (all fixture rows, f64 and f32) |
| coherent_ket | python/tests/test_replay.py | go/operators_test.go | capi/tests/replay.rs (all fixture rows, f64 and f32) |
| spin_z | python/tests/test_replay.py | go/operators_test.go (spin data) | capi/tests/replay.rs (all fixture rows, f64 and f32) |
| spin_raise | python/tests/test_replay.py | go/operators_test.go (spin data) | capi/tests/replay.rs (all fixture rows, f64 and f32) |
| spin_lower | python/tests/test_replay.py | go/operators_test.go (spin data) | capi/tests/replay.rs (all fixture rows, f64 and f32) |
| spin_x | python/tests/test_replay.py | go/operators_test.go (spin data) | capi/tests/replay.rs (all fixture rows, f64 and f32) |
| spin_y | python/tests/test_replay.py | go/operators_test.go (spin data) | capi/tests/replay.rs (all fixture rows, f64 and f32) |
| propagator | python/tests/test_replay.py | go/propagate_test.go | capi/tests/replay.rs (all fixture rows, f64 and f32) |
| evolve_exact | python/tests/test_replay.py | go/propagate_test.go | capi/tests/replay.rs (all fixture rows, f64 and f32) |
| two_time_correlation | python/tests/test_replay.py | go/propagate_test.go (correlation data) | capi/tests/replay.rs (all fixture rows, f64 and f32) |
| correlation_series | python/tests/test_replay.py | go/propagate_test.go (correlation data) | capi/tests/replay.rs (all fixture rows, f64 and f32) |
| evolve_rk4 | python/tests/test_replay.py | go/rk4_test.go | capi/tests/replay.rs (all fixture rows, f64 and f32) |
| evolve_rk4_driven | python/tests/test_replay.py | go/rk4_test.go (driven data) | capi/tests/replay.rs (all fixture rows, f64 and f32) |
| steady_state | python/tests/test_replay.py | go/steady_test.go | capi/tests/replay.rs (all fixture rows, f64 and f32) |
| no_jump_evolve | python/tests/test_replay.py | go/trajectory_test.go | capi/tests/replay.rs (all fixture rows, f64 and f32) |
| jump_trajectory | python/tests/test_replay.py | go/trajectory_test.go | capi/tests/replay.rs (all fixture rows, f64 and f32) |
| qubit_relaxation | python/tests/test_replay.py | go/qubit_test.go | capi/tests/replay.rs (all fixture rows, f64 and f32) |
| driven_qubit_steady_state | python/tests/test_replay.py | go/qubit_test.go | capi/tests/replay.rs (all fixture rows, f64 and f32) |
| qubit_thermal_relaxation | python/tests/test_replay.py | go/qubit_test.go | capi/tests/replay.rs (all fixture rows, f64 and f32) |
| bloch_vector | python/tests/test_replay.py | go/qubit_test.go | capi/tests/replay.rs (all fixture rows, f64 and f32) |
| bloch_state | python/tests/test_replay.py | go/qubit_test.go | capi/tests/replay.rs (all fixture rows, f64 and f32) |

## Final recheck evidence

`nice -n 10 cargo test --offline --locked -j 2 --test sverif`: 9 passed, 0 failed, 2 ignored, 0.01 s. `-- --ignored`: 0 passed, 2 failed, 0.00 s; F1 reports 8/41 functions and F2 lists 24 missing complete-replay entries.

An initial gate run encountered the deliberately enabled coverage witnesses. They are now ignored with the open finding IDs. The final prescribed command was `TMPDIR="$PWD/target/sverif-tmp" XDG_CACHE_HOME="$PWD/target/sverif-cache" bash tools/gate.sh` after creating those two folders. It exits 1 at `XLL: UDF harness under wine`, with `wineserver: mkdir …: Read-only file system`. A separate harness retry with a checkout-local runtime directory gives the same error. The sandbox cannot run this final harness; no gate or production change was made to hide it.

Every preceding gate check passes: std/no_std Rust tests and docs, microcontroller build, Go static/race/cross-build checks, C header/symbol checks and 855 smoke checks, 1,109 wasm replay rows, 1,180 Python tests, 445 Perl checks, 1,109 MATLAB replay rows and 20 Excel tests. XLL cross-build and static analysis pass before the Wine failure. The XLL runtime test remains unexecuted; `GATE GREEN` has not been observed.

`git diff --check` and the base-path comparison pass. Only tests/sverif.rs, tools/sverif/fresh_points.py, this report, the follow-ups and the required worker note differ from the recorded base; generated data is unchanged.

## R2 dynamics evidence

Given fresh model and ket inputs, when `fresh_points_f64` and `fresh_points_f32` replay the generated file, then 101 rows cover 24 operations, including all 16 dynamics operations. `fresh_dynamics_inventory` failed before the extension with `missing O/X: lindblad_rhs`; it now requires an O/X row for every dynamics name. The 41-function ignore remains because 17 unrelated operations still lack fresh evidence (F1, grade B).

The original eight operations are regenerated with the same seeded input construction, and now all have X values. Regeneration replaces the formerly inconsistent stored random inputs. `fresh_points.py --check --upstream-src scipy` recomputes every input, O/X value and metadata field and demands byte-identical output. Only installed mpmath/numpy/scipy packages supply values; no crate invocation or upstream source text is used.

O uses mpmath at 60 digits: commutators, Taylor exponentials, bordered steady solve, and bisection for trajectories. X uses numpy/scipy values: Kronecker generators, matrix exponentials, independent linear solves and Brent roots. Driven O advances matrix commutators while driven X composes vectorized stage matrices; correlation O builds the generator column by column and X uses Kronecker products with separate scalar-delay exponentials.

Each generated row records `scale`, `k64`, `k32`, `method64`, `method32`, `continuous_gap`, and `decision_margin`. The bound is `(k*eps + method)*scale`: k=128 generally, k=512 for discrete RK4, driven RK4, trajectories and series. Scales include maximum output part, one, and model term size. Adaptive uses tol=1e-12/f64 and 1e-5/f32 with method allowance 8*tol. These constants are declared independently of crate output and are not fitted to measured errors. RK4 O/X both evaluate the discrete method; its separately recorded continuous expm discrepancy is never added to the rounding bound. Driven RK4 similarly verifies its stated discrete method, with no continuous-time accuracy claim.

Given D3/D4 obligations, when `generator_and_evolution_identities`, `periodic_drive_and_correlation_identities_and_edges`, and `survival_jump_decisions_and_ensemble` run, then their named witnesses pass in both precisions. The table above explicitly grades the unproved obligations; a partial witness does not mark a whole D3/D4 row complete. The fixed-seed ensemble uses N=128 projectors per precision and the predeclared Hoeffding 99% bound sqrt(ln(200)/(2N)); no seed or bound was selected from observed results.

Given each new Rust test, when run individually, then it must finish within five seconds; timings and gate outcome are recorded below after verification. No whole-board access, Petri change, production change or new dependency is involved.

## SVERIF-FIX-R2-5 binding contract tests

New tests: `capi/tests/sverif.c`, `wasm/tests/sverif.mjs`, `go/sverif_test.go`; the gate runs the C and wasm files and `go test` runs the Go file. Each checks thermal-state trace, purity and diagonal signs in f64 and f32 (single-precision tolerance 1e-6), the invalid-input status and its named field, the null-pointer status (C), numeric detail fields for a wrong length, and that a success after an error returns clean detail. Kinds 4 (panic) and 5 (unknown) have helper-name witnesses only; no public call reaches them, so they stay a defensive-path review. Python declaration/marshalling evidence is the existing `python/tests/test_replay.py` dispatch of all 41 names; no new Python test was added. D5.1 to D5.10 and D5.12 are partial: these tests cover the shared fresh state functions, not all 41 operations. F1/F2 ignores are unchanged.

## SVERIF-FIX-R2-6 support and provenance audit

This section supersedes older text above about the generator, the artifact and the ignored witnesses. The statements table holds the current D1, D2.4, D6 and D7 results.

### Generator and artifact

The artifact held 280 rows. 29 of them reused an input of a later fixture set in tests/data (spin matrices, and one point each of trace_distance, state_fidelity, bloch_vector and bloch_state). The generator now skips such inputs. The artifact was written again by the generator: 251 rows, a diff of 29 removed lines and no changed or added line. No value was typed.

`python3 tools/sverif/fresh_points.py --check --upstream-src scipy` gives `251 rows; reproducible check: True; scipy: present; O/S pade: 5`, with mpmath 1.3.0, numpy 2.3.5, scipy 1.16.3. The check holds for these package versions: the header records them. The gate does not run it.

- Exclusions: fresh_inputs_are_excluded_from_every_fixture_set, independent of the generator's own key code. For tests/data, an input with arguments is matched on function and arguments, and an input without arguments on function and dimension.
- Shape: fresh_artifact_shape_and_unique_inputs requires 251 rows, 12 columns, 41 functions and no repeated input.
- Data flow: values come from mpmath, numpy, scipy and tools/oracle/formulas.py. The fixture files are read only to exclude inputs. By reading its source, the generator does not call the crate.

### Scope crosswalk (PLAN.md)

- Sparse storage, sparse Liouvillians. PLAN.md: adjustment 3: dense only, d <= 16. Now: excluded.
- Iterative steady-state and large-system solvers. PLAN.md: adjustment 3. Now: excluded.
- Liouvillian spectrum. PLAN.md: adjustment 7: needs a general eigen solver. Now: excluded.
- Bloch-Redfield, non-Markovian equations. PLAN.md: adjustment 7. Now: excluded.
- General time-dependent Hamiltonians. PLAN.md: adjustment 7. Now: excluded; a periodic drive was added later (spec/driven.yaml, evolve_rk4_driven).
- Two-time correlations. PLAN.md: adjustment 7 (not in 0.1). Now: added later (spec/correlation.yaml).
- C ABI, Python and other languages. PLAN.md: "Later, not in 0.1" in PLAN.md. Now: obsolete as a present-state statement: the bindings exist and D5 applies to them.

### Support inventory (D1)

Complex, Model, Error, Float, MAX_DIM, MAX_SUPER and VERSION: public_support_api_usage, f64 and f32. The 25 root functions: root_exports_compile. The 41 functions: fresh_points_f64/f32 and public_functions_have_doc_evidence_or_finding.

### Findings (open and closed)

The screen of each doc comment (public_item_doc_gaps_are_all_in_findings) now finds no gap, so no finding names an item: F7 unit, dimensionless or hbar; F8 f32 or single precision; F5 a reference, citation or no-text statement; F9 a code block. A word screen checks presence only: an item can have a statement that is incomplete.

F3, CLOSED in R3: the nine functions that had no example (`hermitian_eigenvalues`, `von_neumann_entropy`, `trace_distance`, `hermitian_eigensystem`, `state_fidelity`, `two_time_correlation`, `qubit_thermal_relaxation`, `bloch_vector`, `bloch_state`) now have a doc test; `cargo test --offline --doc` passes (68 tests).

F4, CLOSED (R3-2): compile_fail doc tests witness the sealing of `Float` and the non_exhaustive `Error` (each compiled, so failed, when the property was removed for a trial run). multi_jump_model_accessors covers `Model`. complex_arithmetic_matches_integer_reference compares `Complex` with a reference made with integer arithmetic; it is not a route O (mpmath) fresh point.

F5, OPEN, grade C: all 41 `read:` values in spec/ are `none`. The rustdoc part is closed in R3: each public item now carries a "no text was read" provenance statement, and no citation locator was written.
2026-12-26, F5 closed: the `none` values stay and no locator was written; `spec_entries_with_read_none_say_the_text_was_not_read` checks that each of the 41 `read: none` entries says that the text was not read (three entries in spec/correlation.yaml and spec/driven.yaml now say "(not read)"; the mpmath entries say "documentation only") and that no rustdoc provenance line says otherwise.

F6, CLOSED in R3-2: src/lib.rs re-exports all 41 functions at the crate root; the 16 later functions have a README.md function-index row each, and `root_exports_compile` imports all 41 from the root. The crate doc says so.

F7, CLOSED in R3: each of the 34 public items that had no unit or dimensionless statement now has one in a "Notes" section of its doc comment. Presence only: the statements were not checked against the code item by item.

F8, CLOSED in R3: each of the 58 public items that had no f32 rule now has an f32 statement in a "Notes" section of its doc comment. Presence only: no rounding probe was run for the new statements.

F9, CLOSED in R3: the 16 public items that had no rustdoc code block (`VERSION`, `MAX_DIM`, `MAX_SUPER`, `Error`, `Float`, `Complex`, `Model` and the nine functions of F3) now have a passing doc test.

F10, PARTIAL, grade C (R3-6): D6.5 checklist reviewed, one item has a graded gap; D7.2 bounds recomputed for the fixture suites by a test.

D6.5 checklist evidence:
- hbar = 1: src/lib.rs line 7 and src/model.rs line 18 (evidence).
- inverse Hamiltonian/rate time units: src/model.rs lines 18 and 39 (evidence).
- ground/excited ordering: src/qubit.rs lines 53 to 58, the qubit matrix is `(ground, conj(coherence); coherence, excited)` (evidence).
- Fock index: src/operators.rs lines 2 and 17, index `n` is the Fock state `|n>` (evidence).
- ascending spin magnetic order: spec/spin.yaml summary, `m = k - j` ascending (evidence).
- dephasing convention: src/generator.rs line 101 (sigma_z at rate 1 gives coherence decay rate 2) and src/qubit.rs lines 184 and 185 (evidence). No sign cross-check against R:thermal_bloch_properties was added by this row.
- physical-state identities versus unchecked matrix inputs: not found as one statement in the crate doc. Finding F10a, grade C: the distinction is only in the per-function range notes (spec/entropy.yaml, spec/fidelity.yaml). No source was changed (limits: tests only).

D7.2: test `d7_2_spec_bounds_recomputed_from_c8` in tests/sverif.rs reads both fixture files and recomputes the C8 rule for every value row: k is a power of two and at least 32, and scale is at least max(1, max |o|). It passes. The spec bound policy for the fresh rows is pinned by `fresh_rows_follow_route_and_bound_policy`. The largest k values (up to 2^44) are in the files as generated; no difference from the spec was found, so no finding. The "8 times the largest mirror error" part of C8 needs the float mirror in tools/oracle and was not recomputed.

F11, CLOSED (R3-2): tools/oracle/gen_fixtures.py writes the sha256 of each tests/data/*.tsv file into tests/fixtures/MANIFEST. The hashes were written with `--manifest-only` from the committed files; the data files and the fixtures were not generated again.

F12, CLOSED (R3-2): tests/sverif.rs.rej is deleted.

### Unavailable evidence

Not read and not claimed: upstream documentation, upstream inventories, books and papers. AGENTS.md section 1 records that QuTiP was not installed and not read. Therefore D1.11 (scoped upstream inventory and exclusion mapping) remains SKIPPED, not passed. No citation or locator was added.

### Gate

`bash tools/gate.sh` on this tree exits 0 and ends with `GATE GREEN`, including the XLL harness under wine. All 32 tests of tests/sverif.rs together run in 0.21 s, none ignored, so each is under 5 s.

## Recheck 2 after the six R2 fix rows

The sections from "Previous recheck evidence" to "Gate" are history, except the statement table, the findings and the binding table.

- `cargo test --offline --test sverif`: 32 passed, 0 failed, 0 ignored. No `#[ignore]` was left to remove.
- `python3 -I tools/sverif/fresh_points.py --check --upstream-src scipy`: `251 rows; reproducible check: True; scipy: present; O/S pade: 5` (mpmath 1.3.0, numpy 2.3.5, scipy 1.16.3).
- `cargo llvm-cov --offline --test sverif --summary-only`: functions 100.00%, lines 97.85%.
- D1.11 stays SKIPPED: `python3 -I -c 'import qutip'` fails with ModuleNotFoundError, and no upstream inventory may be fetched. dod.md accepts this record, so it is not a finding.
- `cargo public-api` is not installed. No result above needs it.
- F5 holds (41 `read: none` in spec/), F6 held (25 root re-exports of functions; closed in R3-2), F11 holds (tests/fixtures/MANIFEST names no tests/data file), F12 holds (the file is tracked).
- The statements above on F11 and F12 are of recheck 2; R3-2 closed those findings and F4.
- No numerical defect was found. Grade: C, the lowest open grade (A is best).

SVERIF: C 2026-12-08 2bdba071003288384ada5572aaa539ee20999cd1

## Recheck 3 after the six R3 fix rows

- `cargo test --offline --test sverif`: 55 passed, 0 failed, 0 ignored. No `#[ignore]` was left to remove.
- `python3 -I tools/sverif/fresh_points.py --check --upstream-src scipy`: `261 rows; reproducible check: True; scipy: present; O/S pade: 5` (mpmath 1.3.0 from the default interpreter).
- D1.11 stays SKIPPED: `python3 -I -c 'import qutip'` fails with ModuleNotFoundError, and no upstream inventory may be fetched.
- Closed before this row and still closed: F1 to F4, F6 to F9, F11 to F15. F16 stays closed in the tests; its Python executable-bit point is part of the gate.
- F5 holds: all 41 `read:` values in spec/ are `none`; no source text was read, so no locator may be written.
- F10 holds in part: F10a (the crate doc has no single statement on physical-state identities versus unchecked matrix inputs) is open, grade C.
- F17 holds, grade C: D3.1, D3.2, D3.5, D3.6, D3.18, D3.20, D3.22, D3.23, D7.3 and D7.4 have no new witness in this row.
- No numerical defect was found. Grade: C, the lowest open grade (A is best).

Recheck 4:
- `cargo test --offline --test sverif`: 55 passed, 0 failed, 0 ignored. No test was ignored, so no finding closes by removing an ignore attribute.
- F17 stays OPEN, grade C: no fix row added the witnesses for D3.1, D3.2, D3.5, D3.6, D3.18, D3.20, D3.22, D3.23, D7.3 and D7.4.
- F10a stays OPEN, grade C: the crate doc in src/lib.rs has no physical-state statement.
- F5 stays OPEN, grade C: all 41 read values in spec/ are still none.
- D1.11 stays SKIPPED: importing qutip fails with ModuleNotFoundError. mpmath imports, so oracle checks stay possible; no statement was SKIPPED for a missing tool.
- No code defect was found. Grade: C, the lowest open grade.

SVERIF: C 2026-12-09 f727304deb1da06a541710fb4f6ee6d64710a46d
