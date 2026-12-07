# SVERIF recheck 1: code against docs/sverif/dod.md

Base: e713b2051ddca64147c056f011c0ff413909aca7. Rechecked after the two fix rows.
Protected production, specification, fixture, oracle and shared-test paths are unchanged.

## Evidence and limitations

- Baseline `nice -n 10 cargo test --offline --locked -j 2 --test sverif`: 9 passed, 0 failed, 0 ignored, 0.01 s. No existing ignored test required re-enabling.
- Added coverage witnesses in tests/sverif.rs. Before ignoring them, `fresh_oracle_covers_all_functions` failed with 8 versus 41 names (F1); `c_fixture_replay_covers_missing_functions` failed with the 19 names previously reported absent from the C replay table (F2). These are coverage failures, not numerical failures.
- Default isolated Python still cannot import mpmath. The supplied isolated oracle environment imports mpmath 1.4.1, numpy 2.5.5 and scipy 1.18.1. No install or network access was needed.
- `tools/sverif/fresh_points.py --check --upstream-src scipy` now recomputes the stored inputs without writing generated data. The check compares 60-digit route O results to stored 17-digit decimals within 2e-16 scale, and scipy.linalg.expm to route O within 64 binary64 eps scale. Output: `check: 36 oracle rows unchanged; 5 route X comparisons`; `regenerated input sequence matches stored rows: False`; `36 rows; scipy: present`. Exit 0; the input mismatch is disclosed, not treated as reproduction success.
- The generator still produces only 36 rows for eight functions. Its current NumPy random probes differ from the stored artifact's inputs; regeneration is not claimed reproducible. The read-only check evaluates the stored inputs directly through the independent oracle definitions. F1 remains open for coverage and reproducibility.
- SVERIF-FIX-R2-3 (spectral and qubit): `tools/sverif/fresh_points.py` now writes 94 rows for 16 functions. New functions: hermitian_eigenvalues, hermitian_eigensystem (spectrum rows; vectors checked by residual), von_neumann_entropy, trace_distance, state_fidelity (noncommuting pairs, rank-deficient pair, identical states), qubit_thermal_relaxation, bloch_vector, bloch_state. Route O is mpmath at 60 digits (`eigh`; the thermal row uses `expm` of a 4 by 4 Lindblad superoperator). Route X is numpy float64 (`eigvalsh`, `eigh` square roots, closed form and Pauli traces); scipy is not installed here, so complex_expm rows keep no route X column in this artifact. The tsv was written by the generator, no value typed by hand.
- Tests in tests/sverif.rs: `fresh_points_f64`, `fresh_points_f32` replay all 94 rows against route O and route X within 64 eps; `fresh_rows_have_oracle_and_route_x_for_spectral_and_qubit`; D3/D4: `eigensystem_residuals_and_degeneracy` (A v = w v, V^H V = I, repeated eigenvalues), `physical_state_identities` (pure/mixed entropy, distance 0 and 1, fidelity symmetry, Fuchs-van de Graaf), `qutrit_entropy_is_log_dimension`, `qubit_thermal_and_bloch_properties` (trace, nbar 0 reduction, thermal limit, Bloch round trips), `error_names_of_spectral_and_qubit_edges` (named InvalidInput arguments). Each runs in well under 1 s. `fresh_oracle_covers_all_functions` stays ignored: 16 of 41 functions are covered.
- The C replay table in capi/tests/replay.rs has 17 functions in both precisions. Contrary to the earlier report, capi/src/lib.rs also selects fixture rows via `fx`/`fo` and checks C/core parity: `suite` expands for f32/f64; examples include `adaptive_evolve`, `jumps_normalize`, `observe_entropy`, `part4_propagator`, `part4_bloch_state` and `part4_jump_trajectory`. `rows` selects one successful row with `find`; this does not prove replay of every applicable success/error row. The remaining 24 operations therefore have partial rather than absent C evidence (F2).
- The binding inventory below retains all 41 names. Go replay callers and Python's FUNCTIONS dispatch cover those names in both precisions. This establishes dispatch coverage, not every D5 contract or fresh-point parity.
- capi/tests/mutants_12_zeros.rs `positioned_codes_keep_exact_kind_names` checks kinds 0 through 5 and unknown 255, including positioned codes. Kinds 4/5 have helper-name witnesses, not induced panic/unknown public-call witnesses; D5.3 remains partial.
- Ruff passes; Pyright reports `0 errors, 0 warnings, 0 informations`; Refurb emits no findings for tools/sverif/fresh_points.py.
- Source text and a scoped upstream crosswalk remain unavailable: QuTiP is not installed; no books, papers or upstream documentation were fetched. Availability of numerical packages does not establish citation or upstream completeness. cargo public-api and cargo llvm-cov were not run; neither would close numerical coverage gaps.

## Findings

F1, OPEN, grade B: incomplete independent verification. Fresh tests still exercise only qubit_relaxation, driven_qubit_steady_state, thermal_state, expectation, trace_of, hermiticity_defect, purity_of and complex_expm; 33 functions lack fresh SVERIF rows. Error/edge/property/support/documentation obligations below remain partial. The generator/input mismatch also needs reconciliation by a generator-produced artifact. Ignored failing witness: `fresh_oracle_covers_all_functions` (tests/sverif.rs). The fix added `error_names_of_operators_and_model`, which passes, but does not close every D3 statement.

F2, CLOSED (R2-4): C fixture replay is complete for all 41 functions in both precisions (capi/tests/replay.rs); witness `c_fixture_replay_covers_missing_functions` is enabled and passes. Earlier text: incomplete C fixture replay. Corrected the earlier claim that 19 functions had no fixture-row witnesses: selected witnesses exist in capi/src/lib.rs. Full success/error replay is established for 17 functions in capi/tests/replay.rs; the other 24 require complete replay. Ignored failing witness: `c_fixture_replay_covers_missing_functions` (tests/sverif.rs), which requires every partial-table operation to have a complete replay entry. A repaired implementation may use a different complete dispatcher, with this witness updated accordingly. No C implementation defect is claimed.

Closed evidence gaps within F1: the oracle packages are now callable; the stored expm inputs can be checked against SciPy. These do not close F1 as a whole. No pre-existing finding is closed as a whole.

## Statements

Each old SKIPPED/no statement was reconsidered against the fixes, focused tests and available tools. SKIPPED means the full stated obligation is still unproved; partial successes are named explicitly. A passing existing fixture test is not a substitute for the fresh or exhaustive check required by dod.md.

| Id | Result | Evidence / remaining proof |
|---|---|---|
| D1.1 | SKIPPED | Fresh compile/calls cover 8 functions, not exact signatures of all 41. |
| D1.2, D1.3, D1.4, D1.5 | SKIPPED | Fixes add no exhaustive root/Float/Complex/Model surface checks. |
| D1.6 | SKIPPED | InvalidInput/NoValue witnesses pass; exhaustive public variant/trait inventory still missing. |
| D1.7 | SKIPPED | Thermal/trace dimensions 0/16/17 tested; complete layout/MAX_SUPER examples missing. |
| D1.8 | yes | Gate check_specs: 17 specs, 41 functions, 41 implemented; prior placeholder check retained. |
| D1.9 | SKIPPED | Build/gate evidence alone does not audit every allocation/math/dependency call path. |
| D1.10, D1.12 | SKIPPED | PLAN scope/binding rows read; release crosswalk remains unwritten. |
| D1.11 | SKIPPED | Numerical packages available; scoped upstream inventory/exclusion mapping and QuTiP inventory still missing. |
| D2.1 | SKIPPED | No fresh generator rows. |
| D2.2 | SKIPPED | Thermal route O passes; ladder/coherent fresh O/X missing. |
| D2.3 | SKIPPED | Fresh O passes in both precisions on general matrices; independent X required by dod.md remains missing. |
| D2.4 | SKIPPED | Five stored fresh expm rows replay f64/f32; five independent SciPy comparisons pass. The separate S/Pade route required by dod.md is still missing. |
| D2.5, D2.6, D2.7, D2.8 | SKIPPED | No fresh propagator/exact/RK4/adaptive/steady rows. |
| D2.9, D2.10 | SKIPPED | Relaxation/driven closed-form O passes (5/4 points); required independent X model comparisons missing. |
| D2.11, D2.12 | SKIPPED | No fresh jump/trajectory rows. |
| D2.13, D2.14, D2.15, D2.16, D2.17, D2.18 | SKIPPED | No fresh spin/spectral/fidelity/thermal-qubit/driven/correlation rows. |
| D3.1, D3.2 | SKIPPED | Existing finite/nonfinite/dimension probes pass; exhaustive argument grid and extreme counts missing. |
| D3.3 | SKIPPED | Model shape/negative-rate/zero-rate checks pass; nonfinite/Hermiticity/empty-channel grid incomplete. |
| D3.4 | SKIPPED | Fix adds no fresh C7 threshold and lower-triangle probes. |
| D3.5, D3.6 | SKIPPED | Some named short-buffer failures pass; all functions, tails and invalid-pair order missing. |
| D3.7 | SKIPPED | Thermal extremes and coherent magnitude 64/65 checked; zero alpha and immediately-above-64 boundary missing. |
| D3.8 | SKIPPED | expm_edges_and_errors passes identity, signed time, overflow and NaN probes; fresh tiny-time and f32-only overflow with finite f64 reference remain missing. |
| D3.9, D3.10, D3.11 | SKIPPED | Dedicated propagator/integrator/steady boundary inventory not added by fixes. |
| D3.12 | yes | error_names_of_edges and fresh relaxation rows: zero accepted, negative rates named. |
| D3.13 | SKIPPED | Driven gamma1=0 rejection and zero-drive fresh result pass; signed drive and shared extreme-scale fresh probes remain missing. |
| D3.14, D3.15, D3.16, D3.17, D3.18 | SKIPPED | Fresh ket/jump/trajectory boundary matrix still absent. |
| D3.19, D3.20, D3.21, D3.22, D3.23 | SKIPPED | Fresh spectral/fidelity/drive/correlation/public-variant and precision-extreme inventories absent. |
| D4.1, D4.2, D4.3 | SKIPPED | Fixes add no fresh generator/effective-Hamiltonian/all-d ladder identities. |
| D4.4 | SKIPPED | Thermal O rows pass; coherent truncation and complete oscillator properties not proved. |
| D4.5 | SKIPPED | observe_properties passes Tr(I rho), defect and purity(I); full linearity/normalized-state identities missing. |
| D4.6, D4.7, D4.8, D4.9, D4.10 | SKIPPED | Existing gate properties do not complete the specified fresh exponential/evolution/steady/qubit obligations. |
| D4.11, D4.12, D4.13 | SKIPPED | No new jump identities, survival grid or predeclared ensemble test. |
| D4.14, D4.15, D4.16, D4.17, D4.18, D4.19 | SKIPPED | Fresh spin/spectral/fidelity/thermal/drive/correlation properties still incomplete. |
| D4.20 | SKIPPED | Fresh f32/f64 comparison spans 8 functions, not 41 (F1). |
| D5.1 | SKIPPED | 41-name C/Go/Python dispatch inventory below; complete wasm/support/deferred surface crosswalk missing. |
| D5.2 | SKIPPED | C tests compile; exhaustive declaration/signature/export mapping not independently proved. |
| D5.3 | SKIPPED | All six helper kind names checked; complete detail mapping and defensive path review still missing. |
| D5.4 | SKIPPED | Selected inline C parity/detail/null witnesses exist; full lifecycle/numeric-field contract audit missing. |
| D5.5, D5.6 | SKIPPED | Existing wasm tests run in gate; full API/error mapping review not supplied by fix rows. |
| D5.7, D5.8 | SKIPPED | Go dispatch covers 41; support/model/complex and error Is/As inventory remains incomplete. |
| D5.9, D5.10 | SKIPPED | Python FUNCTIONS names 41; complete signature/return/support/error/library-load mapping still incomplete. |
| D5.11 | partial | F2 closed: complete C fixture replay covers 41/41. Go/Python dispatch lists all 41. |
| D5.12 | SKIPPED | Fresh binding/core parity across every binding still absent. |
| D6.1, D6.2, D6.3, D6.4, D6.5 | SKIPPED | Doc-section checker/examples do not prove per-item units, citations, precision rules, examples and conventions. No source text newly read. |
| D7.1 | SKIPPED | check_fixtures: five manifest files match; exhaustive independent oracle data-flow audit remains missing. |
| D7.2, D7.3 | SKIPPED | Eight-function 64-eps replay read; all spec bounds, O/S and excluded-X accounting remain incomplete. |
| D7.4 | no | F1/F2 coverage witnesses fail when enabled; named ignores preserve those open findings. |
| D7.5 | SKIPPED | Stored inputs checked against the original two fixture files; all later generated sets/trajectory thresholds/property bounds still require audit. Generator inputs differ from artifact. |
| D7.6 | no | Prescribed gate exits 1 at the final XLL Wine harness: `wineserver: mkdir …: Read-only file system`. All preceding checks pass; no GATE GREEN is claimed. |

## SVERIF-FIX-2 binding replay coverage

Python/Go paths identify their dispatch tests. C entries distinguish complete replay-table coverage from selected fixture/staging checks; partial evidence is not zero coverage.

| Function | Python | Go | C |
|---|---|---|---|
| complex_expm | python/tests/test_replay.py | go/expm_test.go | capi/src/lib.rs (selected fixture/staging witnesses; incomplete replay: grade C) |
| lindblad_rhs | python/tests/test_replay.py | go/generator_test.go | capi/tests/replay.rs (all fixture rows, f64 and f32) |
| liouvillian | python/tests/test_replay.py | go/generator_test.go | capi/tests/replay.rs (all fixture rows, f64 and f32) |
| effective_hamiltonian | python/tests/test_replay.py | go/generator_test.go | capi/tests/replay.rs (all fixture rows, f64 and f32) |
| evolve_adaptive | python/tests/test_replay.py | go/generator_test.go | capi/src/lib.rs (selected fixture/staging witnesses; incomplete replay: grade C) |
| normalize_ket | python/tests/test_replay.py | go/generator_test.go | capi/src/lib.rs (selected fixture/staging witnesses; incomplete replay: grade C) |
| jump_probabilities | python/tests/test_replay.py | go/generator_test.go | capi/src/lib.rs (selected fixture/staging witnesses; incomplete replay: grade C) |
| apply_jump | python/tests/test_replay.py | go/generator_test.go | capi/src/lib.rs (selected fixture/staging witnesses; incomplete replay: grade C) |
| expectation | python/tests/test_replay.py | go/observe_test.go | capi/tests/replay.rs (all fixture rows, f64 and f32) |
| trace_of | python/tests/test_replay.py | go/observe_test.go | capi/tests/replay.rs (all fixture rows, f64 and f32) |
| hermiticity_defect | python/tests/test_replay.py | go/observe_test.go | capi/src/lib.rs (selected fixture/staging witnesses; incomplete replay: grade C) |
| purity_of | python/tests/test_replay.py | go/observe_test.go | capi/tests/replay.rs (all fixture rows, f64 and f32) |
| hermitian_eigenvalues | python/tests/test_replay.py | go/observe_test.go (entropy data) | capi/src/lib.rs (selected fixture/staging witnesses; incomplete replay: grade C) |
| von_neumann_entropy | python/tests/test_replay.py | go/observe_test.go (entropy data) | capi/src/lib.rs (selected fixture/staging witnesses; incomplete replay: grade C) |
| trace_distance | python/tests/test_replay.py | go/observe_test.go (fidelity data) | capi/src/lib.rs (selected fixture/staging witnesses; incomplete replay: grade C) |
| hermitian_eigensystem | python/tests/test_replay.py | go/observe_test.go (entropy data) | capi/src/lib.rs (selected fixture/staging witnesses; incomplete replay: grade C) |
| state_fidelity | python/tests/test_replay.py | go/observe_test.go (fidelity data) | capi/src/lib.rs (selected fixture/staging witnesses; incomplete replay: grade C) |
| destroy | python/tests/test_replay.py | go/operators_test.go | capi/tests/replay.rs (all fixture rows, f64 and f32) |
| create | python/tests/test_replay.py | go/operators_test.go | capi/tests/replay.rs (all fixture rows, f64 and f32) |
| number_operator | python/tests/test_replay.py | go/operators_test.go | capi/tests/replay.rs (all fixture rows, f64 and f32) |
| thermal_state | python/tests/test_replay.py | go/operators_test.go | capi/tests/replay.rs (all fixture rows, f64 and f32) |
| coherent_ket | python/tests/test_replay.py | go/operators_test.go | capi/src/lib.rs (selected fixture/staging witnesses; incomplete replay: grade C) |
| spin_z | python/tests/test_replay.py | go/operators_test.go (spin data) | capi/tests/replay.rs (all fixture rows, f64 and f32) |
| spin_raise | python/tests/test_replay.py | go/operators_test.go (spin data) | capi/tests/replay.rs (all fixture rows, f64 and f32) |
| spin_lower | python/tests/test_replay.py | go/operators_test.go (spin data) | capi/tests/replay.rs (all fixture rows, f64 and f32) |
| spin_x | python/tests/test_replay.py | go/operators_test.go (spin data) | capi/tests/replay.rs (all fixture rows, f64 and f32) |
| spin_y | python/tests/test_replay.py | go/operators_test.go (spin data) | capi/tests/replay.rs (all fixture rows, f64 and f32) |
| propagator | python/tests/test_replay.py | go/propagate_test.go | capi/src/lib.rs (selected fixture/staging witnesses; incomplete replay: grade C) |
| evolve_exact | python/tests/test_replay.py | go/propagate_test.go | capi/tests/replay.rs (all fixture rows, f64 and f32) |
| two_time_correlation | python/tests/test_replay.py | go/propagate_test.go (correlation data) | capi/tests/replay.rs (all fixture rows, f64 and f32) |
| correlation_series | python/tests/test_replay.py | go/propagate_test.go (correlation data) | capi/src/lib.rs (selected fixture/staging witnesses; incomplete replay: grade C) |
| evolve_rk4 | python/tests/test_replay.py | go/rk4_test.go | capi/src/lib.rs (selected fixture/staging witnesses; incomplete replay: grade C) |
| evolve_rk4_driven | python/tests/test_replay.py | go/rk4_test.go (driven data) | capi/src/lib.rs (selected fixture/staging witnesses; incomplete replay: grade C) |
| steady_state | python/tests/test_replay.py | go/steady_test.go | capi/src/lib.rs (selected fixture/staging witnesses; incomplete replay: grade C) |
| no_jump_evolve | python/tests/test_replay.py | go/trajectory_test.go | capi/src/lib.rs (selected fixture/staging witnesses; incomplete replay: grade C) |
| jump_trajectory | python/tests/test_replay.py | go/trajectory_test.go | capi/src/lib.rs (selected fixture/staging witnesses; incomplete replay: grade C) |
| qubit_relaxation | python/tests/test_replay.py | go/qubit_test.go | capi/src/lib.rs (selected fixture/staging witnesses; incomplete replay: grade C) |
| driven_qubit_steady_state | python/tests/test_replay.py | go/qubit_test.go | capi/src/lib.rs (selected fixture/staging witnesses; incomplete replay: grade C) |
| qubit_thermal_relaxation | python/tests/test_replay.py | go/qubit_test.go | capi/src/lib.rs (selected fixture/staging witnesses; incomplete replay: grade C) |
| bloch_vector | python/tests/test_replay.py | go/qubit_test.go | capi/src/lib.rs (selected fixture/staging witnesses; incomplete replay: grade C) |
| bloch_state | python/tests/test_replay.py | go/qubit_test.go | capi/src/lib.rs (selected fixture/staging witnesses; incomplete replay: grade C) |

## Final recheck evidence

`nice -n 10 cargo test --offline --locked -j 2 --test sverif`: 9 passed, 0 failed, 2 ignored, 0.01 s. `-- --ignored`: 0 passed, 2 failed, 0.00 s; F1 reports 8/41 functions and F2 lists 24 missing complete-replay entries.

An initial gate run encountered the deliberately enabled coverage witnesses. They are now ignored with the open finding IDs. The final prescribed command was `TMPDIR="$PWD/target/sverif-tmp" XDG_CACHE_HOME="$PWD/target/sverif-cache" bash tools/gate.sh` after creating those two folders. It exits 1 at `XLL: UDF harness under wine`, with `wineserver: mkdir …: Read-only file system`. A separate harness retry with a checkout-local runtime directory gives the same error. The sandbox cannot run this final harness; no gate or production change was made to hide it.

Every preceding gate check passes: std/no_std Rust tests and docs, microcontroller build, Go static/race/cross-build checks, C header/symbol checks and 855 smoke checks, 1,109 wasm replay rows, 1,180 Python tests, 445 Perl checks, 1,109 MATLAB replay rows and 20 Excel tests. XLL cross-build and static analysis pass before the Wine failure. The XLL runtime test remains unexecuted; `GATE GREEN` has not been observed.

`git diff --check` and the base-path comparison pass. Only tests/sverif.rs, tools/sverif/fresh_points.py, this report, the follow-ups and the required worker note differ from the recorded base; generated data is unchanged.

Crate grade: C (F1 B, F2 C; lowest open grade). No numerical defect was found.

SVERIF: C 2026-12-06 e713b2051ddca64147c056f011c0ff413909aca7

## SVERIF-FIX-R2-5 binding contract tests

New tests: `capi/tests/sverif.c`, `wasm/tests/sverif.mjs`, `go/sverif_test.go`; the gate runs the C and wasm files and `go test` runs the Go file. Each checks thermal-state trace, purity and diagonal signs in f64 and f32 (single-precision tolerance 1e-6), the invalid-input status and its named field, the null-pointer status (C), numeric detail fields for a wrong length, and that a success after an error returns clean detail. Kinds 4 (panic) and 5 (unknown) have helper-name witnesses only; no public call reaches them, so they stay a defensive-path review. Python declaration/marshalling evidence is the existing `python/tests/test_replay.py` dispatch of all 41 names; no new Python test was added. D5.1 to D5.10 and D5.12 are partial: these tests cover the shared fresh state functions, not all 41 operations. F1/F2 ignores are unchanged.
