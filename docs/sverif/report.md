# SVERIF recheck 2: dynamics evidence against docs/sverif/dod.md

Base: e713b2051ddca64147c056f011c0ff413909aca7. Rechecked after the two fix rows.
Production, specification, original fixtures, tools/oracle and shared-test paths are unchanged.
The R2 dynamics row extends only the SVERIF generator, generated fresh data, tests and this report.

## Previous recheck evidence and limitations

- Baseline `nice -n 10 cargo test --offline --locked -j 2 --test sverif`: 9 passed, 0 failed, 0 ignored, 0.01 s. No existing ignored test required re-enabling.
- Added coverage witnesses in tests/sverif.rs. Before ignoring them, `fresh_oracle_covers_all_functions` failed with 8 versus 41 names (F1); `c_fixture_replay_covers_missing_functions` failed with the 19 names previously reported absent from the C replay table (F2). These are coverage failures, not numerical failures.
- Default isolated Python still cannot import mpmath. The supplied isolated oracle environment imports mpmath 1.4.1, numpy 2.5.5 and scipy 1.18.1. No install or network access was needed.
- `tools/sverif/fresh_points.py --check --upstream-src scipy` now recomputes the stored inputs without writing generated data. The check compares 60-digit route O results to stored 17-digit decimals within 2e-16 scale, and scipy.linalg.expm to route O within 64 binary64 eps scale. Output: `check: 36 oracle rows unchanged; 5 route X comparisons`; `regenerated input sequence matches stored rows: False`; `36 rows; scipy: present`. Exit 0; the input mismatch is disclosed, not treated as reproduction success.
- The generator still produces only 36 rows for eight functions. Its current NumPy random probes differ from the stored artifact's inputs; regeneration is not claimed reproducible. The read-only check evaluates the stored inputs directly through the independent oracle definitions. F1 remains open for coverage and reproducibility.
- SVERIF-FIX-R2-3 (spectral and qubit): `tools/sverif/fresh_points.py` now writes 94 rows for 16 functions. New functions: hermitian_eigenvalues, hermitian_eigensystem (spectrum rows; vectors checked by residual), von_neumann_entropy, trace_distance, state_fidelity (noncommuting pairs, rank-deficient pair, identical states), qubit_thermal_relaxation, bloch_vector, bloch_state. Route O is mpmath at 60 digits (`eigh`; the thermal row uses `expm` of a 4 by 4 Lindblad superoperator). Route X is numpy float64 (`eigvalsh`, `eigh` square roots, closed form and Pauli traces); scipy is not installed here, so complex_expm rows keep no route X column in this artifact. The tsv was written by the generator, no value typed by hand.
- Tests in tests/sverif.rs: `fresh_points_f64`, `fresh_points_f32` replay all 94 rows against route O and route X within 64 eps; `fresh_rows_have_oracle_and_route_x_for_spectral_and_qubit`; D3/D4: `eigensystem_residuals_and_degeneracy` (A v = w v, V^H V = I, repeated eigenvalues), `physical_state_identities` (pure/mixed entropy, distance 0 and 1, fidelity symmetry, Fuchs-van de Graaf), `qutrit_entropy_is_log_dimension`, `qubit_thermal_and_bloch_properties` (trace, nbar 0 reduction, thermal limit, Bloch round trips), `error_names_of_spectral_and_qubit_edges` (named InvalidInput arguments). Each runs in well under 1 s. `fresh_oracle_covers_all_functions` stays ignored: 16 of 41 functions are covered.
- Merge of R2-3 (spectral and qubit) with R2-1 (dynamics): the generator writes 280 rows (222 dynamics-era rows plus 58 spectral and qubit rows), and `--check --upstream-src scipy` reports byte-identical regeneration. The fresh rows now name all 41 functions, so `fresh_oracle_covers_all_functions` is enabled and passes. This closes the name coverage part of F1 only; the other F1 obligations below stay open.
- The C replay table in capi/tests/replay.rs has 17 functions in both precisions. Contrary to the earlier report, capi/src/lib.rs also selects fixture rows via `fx`/`fo` and checks C/core parity: `suite` expands for f32/f64; examples include `adaptive_evolve`, `jumps_normalize`, `observe_entropy`, `part4_propagator`, `part4_bloch_state` and `part4_jump_trajectory`. `rows` selects one successful row with `find`; this does not prove replay of every applicable success/error row. The remaining 24 operations therefore have partial rather than absent C evidence (F2).
- The binding inventory below retains all 41 names. Go replay callers and Python's FUNCTIONS dispatch cover those names in both precisions. This establishes dispatch coverage, not every D5 contract or fresh-point parity.
- capi/tests/mutants_12_zeros.rs `positioned_codes_keep_exact_kind_names` checks kinds 0 through 5 and unknown 255, including positioned codes. Kinds 4/5 have helper-name witnesses, not induced panic/unknown public-call witnesses; D5.3 remains partial.
- Ruff passes; Pyright reports `0 errors, 0 warnings, 0 informations`; Refurb emits no findings for tools/sverif/fresh_points.py.
- Source text and a scoped upstream crosswalk remain unavailable: QuTiP is not installed; no books, papers or upstream documentation were fetched. Availability of numerical packages does not establish citation or upstream completeness. cargo public-api and cargo llvm-cov were not run; neither would close numerical coverage gaps.

## Findings

F1, OPEN, grade B: incomplete independent verification. Fresh tests now exercise 24 functions, including all 16 dynamics operations; 17 functions lack fresh SVERIF rows. Error/edge/property/support/documentation obligations below remain partial. The generator/input mismatch also needs reconciliation by a generator-produced artifact. Ignored failing witness: `fresh_oracle_covers_all_functions` (tests/sverif.rs). The fix added `error_names_of_operators_and_model`, which passes, but does not close every D3 statement.

F2, CLOSED (R2-4): C fixture replay is complete for all 41 functions in both precisions (capi/tests/replay.rs); witness `c_fixture_replay_covers_missing_functions` is enabled and passes. Earlier text: incomplete C fixture replay. Corrected the earlier claim that 19 functions had no fixture-row witnesses: selected witnesses exist in capi/src/lib.rs. Full success/error replay is established for 17 functions in capi/tests/replay.rs; the other 24 require complete replay. Ignored failing witness: `c_fixture_replay_covers_missing_functions` (tests/sverif.rs), which requires every partial-table operation to have a complete replay entry. A repaired implementation may use a different complete dispatcher, with this witness updated accordingly. No C implementation defect is claimed.

Closed evidence gaps within F1: the oracle packages are now callable; the stored expm inputs can be checked against SciPy. These do not close F1 as a whole. No pre-existing finding is closed as a whole.

## Statements (updated by R2 dynamics and R2-6)

Each old SKIPPED/no statement was reconsidered against the fixes, focused tests and available tools. SKIPPED means the full stated obligation is still unproved; partial successes are named explicitly. A passing existing fixture test is not a substitute for the fresh or exhaustive check required by dod.md.

| Id | Result | Evidence / remaining proof |
|---|---|---|
| D1.1 | yes | fresh_points_f64/f32 call all 41 functions under their module or root path in both precisions, so argument and return types compile. Lifetimes are not checked separately. |
| D1.2, D1.3, D1.4, D1.5 | SKIPPED | Fixes add no exhaustive root/Float/Complex/Model surface checks. |
| D1.6 | partial | Both variants, Display, core::error::Error, PartialEq and Debug used. non_exhaustive has no compile-fail witness (F4, grade C). |
| D1.7 | yes | MAX_DIM and MAX_SUPER asserted; generator_and_evolution_identities checks every Liouvillian column against its matrix unit (row-major vec); fresh two-jump models check consecutive jump blocks. |
| D1.8 | yes | Gate check_specs: 17 specs, 41 functions, 41 implemented; prior placeholder check retained. |
| D1.9 | partial | Gate builds with and without std; src/lib.rs has forbid(unsafe_code); Cargo.toml [dependencies] holds libm only. Allocation and math call paths were not audited line by line (F10, grade C). |
| D1.10 | yes | Scope crosswalk below, from PLAN.md in this repository. |
| D1.12 | yes | Scope crosswalk below, binding row. |
| D1.11 | SKIPPED | No upstream inventory is available under the provenance rules; see Unavailable evidence. |
| D2.1 | yes | fresh_points_f64/f32: RHS, Liouvillian and effective Hamiltonian on fresh complex d=2/3 multichannel models; independent 60-digit O and numpy X. |
| D2.2 | SKIPPED | Thermal route O passes; ladder/coherent fresh O/X missing. |
| D2.3 | yes | Fresh O/X replay passes in both precisions on general complex matrices. |
| D2.4 | yes | Five complex_expm rows, including a Jordan block: route O (mpmath Taylor) against route S (mpmath Pade, tools/oracle/formulas.py s_expm) within 1e-40*scale in the generator, and against route X (scipy.linalg.expm) in the stored columns; fresh_points_f64/f32 replay them. |
| D2.5 | yes | fresh_points_f64/f32: Taylor O versus scipy/Kronecker X on density and general complex inputs, with zero/positive/negative times. |
| D2.6 | yes | fresh_points_f64/f32: commutator discrete RK4 O versus independent matrix-polynomial X, including one step; continuous expm discrepancy recorded separately. |
| D2.7 | SKIPPED | fresh_points_f64/f32 verifies adaptive accuracy against continuous O/X with 8*tol allowance; generator_and_evolution_identities verifies tighter-tolerance step counts/accuracy. Grade C: independent tableau/controller path replay remains unproved. |
| D2.8 | SKIPPED | fresh_points_f64/f32: bordered mpmath solve O versus numpy solve X for unique steady states. Grade C: independent normalized null-eigenvector S calculation remains unproved. |
| D2.9, D2.10 | yes | Fresh relaxation/driven closed-form O (5/4 points) now has independent X model comparisons in both precisions. |
| D2.11, D2.12 | yes | fresh_points_f64/f32: normalization, rates, selected jumps, survival and zero/one/multiple-jump trajectories; O Taylor/bisection versus X scipy/Brent. Minimum decision margins exceed 0.01. |
| D2.13, D2.14, D2.15, D2.16, D2.17, D2.18 | SKIPPED | Driven RK4 and both correlations have fresh independent O/X replay; spin/spectral/fidelity/thermal-qubit remain outside this dynamics row (F1, grade B). |
| D3.1, D3.2 | SKIPPED | Existing finite/nonfinite/dimension probes pass; exhaustive argument grid and extreme counts missing. |
| D3.3 | SKIPPED | Model shape/negative-rate/zero-rate checks pass; nonfinite/Hermiticity/empty-channel grid incomplete. |
| D3.4 | SKIPPED | Fix adds no fresh C7 threshold and lower-triangle probes. |
| D3.5, D3.6 | SKIPPED | Named generator, drive, correlation and trajectory short-buffer failures pass; drive/probability tails have witnesses. Grade C: complete all-function tails and invalid-pair inventory remains. |
| D3.7 | SKIPPED | Thermal extremes and coherent magnitude 64/65 checked; zero alpha and immediately-above-64 boundary missing. |
| D3.8 | SKIPPED | expm_edges_and_errors passes identity, signed time, overflow and NaN probes; fresh tiny-time and f32-only overflow with finite f64 reference remain missing. |
| D3.9, D3.10, D3.11 | SKIPPED | Fresh O/X covers signed and zero time; generator_and_evolution_identities checks adaptive accuracy/step counts. Grade C: dedicated tolerance endpoints, maximum-step/attempt exhaustion, nonunique steady and pivot-threshold boundary witnesses remain outside this fresh suite. |
| D3.12 | yes | error_names_of_edges and fresh relaxation rows: zero accepted, negative rates named. |
| D3.13 | SKIPPED | Driven gamma1=0 rejection and zero-drive fresh result pass; signed drive and shared extreme-scale fresh probes remain missing. |
| D3.14, D3.15, D3.16, D3.17, D3.18 | SKIPPED | survival_jump_decisions_and_ensemble proves strict equal cumulative threshold; fresh O/X covers normalization, selected jumps and zero/one/multiple-jump paths with recorded margins. Grade C: zero/tiny/huge ket, zero rates, invalid indices/uniforms, exhausted uniforms, exact final-time equality and 4096-jump boundary inventory still lacks fresh dedicated witnesses. Spectral D3.18 outside scope. |
| D3.19, D3.20, D3.21, D3.22, D3.23 | SKIPPED | periodic_drive_and_correlation_identities_and_edges proves signed/zero-frequency drive, short h1/omega/work precedence, malformed correlation a/b/rho ordering, delay errors, empty series and short work. Grade C: drive C7 threshold, expm failure propagation, exhaustive nonfinite/short-buffer pairs and precision-specific overflow witnesses remain. D3.19/20 outside scope. |
| D4.1, D4.2, D4.3 | SKIPPED | generator_and_evolution_identities proves every Liouvillian column, trace/Hermiticity of RHS and both effective-Hamiltonian identities in both precisions. General S*vec(rho) contraction also checked; ladder D4.3 outside scope. |
| D4.4 | SKIPPED | Thermal O rows pass; coherent truncation and complete oscillator properties not proved. |
| D4.5 | SKIPPED | observe_properties passes Tr(I rho), defect and purity(I); full linearity/normalized-state identities missing. |
| D4.6, D4.7, D4.8, D4.9, D4.10 | SKIPPED | generator_and_evolution_identities proves semigroup composition, fixed steady state, trace/positivity of forward output, fourth-order RK4 ratios, adaptive accuracy/step-count ordering, and steady residual/trace/Hermiticity. Grade C: independent thermal/driven steady special cases and exhaustive time/dimension grids absent; D4.6/10 outside this row. |
| D4.11, D4.12, D4.13 | SKIPPED | survival_jump_decisions_and_ensemble proves jump rate/image, exponential monotone survival, normalized trajectory projectors and N=128 ensemble agreement under a predeclared 99% Hoeffding bound; no-channel boundary remains unproved in the fresh suite. Grade C: general eigenket-phase/direction identities and broader ensemble models still unproved. |
| D4.14, D4.15, D4.16, D4.17, D4.18, D4.19 | SKIPPED | periodic_drive_and_correlation_identities_and_edges proves D4.18 reductions/trace and D4.19 zero-delay product, linearity, scalar/series equality, zero spacing and mixing limit. D4.14–17 outside this dynamics row (F1, grade B). |
| D4.20 | SKIPPED | fresh_points_f64/f32 independently meet predeclared bounds against the same O/X on 101 common-input rows (hence cross-precision differences satisfy their summed bounds); 24/41 functions covered. Direct precision comparison and broader coverage remain F1, grade B. |
| D5.1 | SKIPPED | 41-name C/Go/Python dispatch inventory below; complete wasm/support/deferred surface crosswalk missing. |
| D5.2 | SKIPPED | C tests compile; exhaustive declaration/signature/export mapping not independently proved. |
| D5.3 | SKIPPED | All six helper kind names checked; complete detail mapping and defensive path review still missing. |
| D5.4 | SKIPPED | Selected inline C parity/detail/null witnesses exist; full lifecycle/numeric-field contract audit missing. |
| D5.5, D5.6 | SKIPPED | Existing wasm tests run in gate; full API/error mapping review not supplied by fix rows. |
| D5.7, D5.8 | SKIPPED | Go dispatch covers 41; support/model/complex and error Is/As inventory remains incomplete. |
| D5.9, D5.10 | SKIPPED | Python FUNCTIONS names 41; complete signature/return/support/error/library-load mapping still incomplete. |
| D5.11 | partial | F2 closed: complete C fixture replay covers 41/41. Go/Python dispatch lists all 41. |
| D5.12 | SKIPPED | Fresh binding/core parity across every binding still absent. |
| D6.1 | partial | public_item_doc_gaps_are_all_in_findings screens 66 public items for a unit or dimensionless statement; gaps are F7. Presence only: ranges, shapes, header and binding docs were not judged. |
| D6.2 | no | No public item carries a citation or no-text-read statement in rustdoc; all spec read values are none (F5, grade C). |
| D6.3 | no | Items with no f32 or single-precision statement are F8. For the others, presence only was checked; no rounding probe. |
| D6.4 | no | Items without a rustdoc code block are F9 (functions also F3). Binding examples run in the gate but are not mapped item by item. |
| D6.5 | SKIPPED | The crate doc states hbar = 1. The full convention checklist was not reviewed (F10, grade C). |
| D7.1 | partial | check_fixtures matches the five MANIFEST files. tests/data (12 files) has no MANIFEST hash (F11, grade C). The fresh generator takes no value from the crate. |
| D7.2 | partial | fresh_rows_follow_route_and_bound_policy pins k and the method allowance; replay uses (k*eps+method)*scale. Spec bounds of the fixture suites were not recomputed (F10, grade C). |
| D7.3 | partial | fresh_rows_follow_route_and_bound_policy: every row has O and X, within 512 binary64 eps*scale (no X dropped). Route S is present for complex_expm only (D2.7, D2.8 stay open). |
| D7.4 | partial | All 41 functions have executed witnesses and no test in tests/sverif.rs is ignored. Error-branch inventory is incomplete (D3 rows). |
| D7.5 | yes | fresh_inputs_are_excluded_from_every_fixture_set covers tests/fixtures and tests/data; O is independent of the crate; trajectory margins and bounds are recorded in each row. |
| D7.6 | yes | See the Gate section. |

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

### Findings (for separate rows; no source, spec or doc file was changed)

The lists in F5 and F7 to F9 come from a word screen of each doc comment (public_item_doc_gaps_are_all_in_findings): F7 unit, dimensionless or hbar; F8 f32 or single precision; F9 a code block. A listed item can have a statement in other words, and an unlisted item can have an incomplete one.

F3, OPEN, grade C: no example in the doc comment of `hermitian_eigenvalues`, `von_neumann_entropy`, `trace_distance`, `hermitian_eigensystem`, `state_fidelity`, `two_time_correlation`, `qubit_thermal_relaxation`, `bloch_vector`, `bloch_state`.

F4, OPEN, grade C: no compile-fail witness for the sealing of `Float` or the non_exhaustive `Error`; `Complex` arithmetic not compared with fresh O; `Model` accessors not compared on a multi-jump model.

F5, OPEN, grade C: every public item lacks a citation or no-text-read statement in rustdoc, and all 41 `read:` values in spec/ are `none`.

F6, OPEN, grade C: src/lib.rs re-exports 25 functions at the crate root. The 16 later functions are reachable by module path only, and the crate doc speaks of release 0.1 only.

F7, OPEN, grade C: no unit or dimensionless statement found for `VERSION`, `MAX_DIM`, `MAX_SUPER`, `Error`, `Float`, `Complex`, `new`, `real`, `zero`, `one`, `conj`, `norm_sqr`, `abs`, `scale`, `div_real`, `mul_neg_i`, `max_part`, `is_finite`, `jump`, `hermitian_eigenvalues`, `trace_distance`, `hermitian_eigensystem`, `spin_z`, `spin_raise`, `spin_lower`, `spin_x`, `spin_y`, `propagator`, `evolve_exact`, `two_time_correlation`, `correlation_series`, `qubit_thermal_relaxation`, `bloch_vector`, `bloch_state`.

F8, OPEN, grade C: no f32 rule found for `VERSION`, `MAX_DIM`, `MAX_SUPER`, `Error`, `Complex`, `new`, `real`, `zero`, `one`, `conj`, `norm_sqr`, `abs`, `scale`, `div_real`, `mul_neg_i`, `max_part`, `is_finite`, `Model`, `new`, `dim`, `jump_count`, `hamiltonian`, `jump`, `rate`, `lindblad_rhs`, `liouvillian`, `effective_hamiltonian`, `jump_probabilities`, `apply_jump`, `expectation`, `trace_of`, `hermiticity_defect`, `purity_of`, `hermitian_eigenvalues`, `von_neumann_entropy`, `trace_distance`, `hermitian_eigensystem`, `state_fidelity`, `destroy`, `create`, `number_operator`, `thermal_state`, `spin_z`, `spin_raise`, `spin_lower`, `spin_x`, `spin_y`, `propagator`, `evolve_exact`, `two_time_correlation`, `correlation_series`, `qubit_relaxation`, `qubit_thermal_relaxation`, `bloch_vector`, `bloch_state`, `evolve_rk4`, `evolve_rk4_driven`, `no_jump_evolve`, `jump_trajectory`.

F9, OPEN, grade C: no rustdoc code block for `VERSION`, `MAX_DIM`, `MAX_SUPER`, `Error`, `Float`, `Complex`, `Model`, `hermitian_eigenvalues`, `von_neumann_entropy`, `trace_distance`, `hermitian_eigensystem`, `state_fidelity`, `two_time_correlation`, `qubit_thermal_relaxation`, `bloch_vector`, `bloch_state`.

F10, OPEN, grade C: audit not done: allocation and math call paths (D1.9), convention checklist (D6.5), recomputation of fixture-suite bounds (D7.2).

F11, OPEN, grade C: the 12 files of tests/data are not in tests/fixtures/MANIFEST, so no hash check protects them.

F12, OPEN, grade C: tests/sverif.rs.rej, a rejected patch from an earlier merge, is committed. It is outside the paths of this row and was left in place.

F1 name coverage is closed (41 of 41). The other F1 obligations in the statements table stay open.

### Unavailable evidence

Not read and not claimed: upstream documentation, upstream inventories, books and papers. AGENTS.md section 1 records that QuTiP was not installed and not read. Therefore D1.11 (scoped upstream inventory and exclusion mapping) remains SKIPPED, not passed. No citation or locator was added.

### Gate

`bash tools/gate.sh` on this tree exits 0 and ends with `GATE GREEN`, including the XLL harness under wine. All 32 tests of tests/sverif.rs together run in 0.21 s, none ignored, so each is under 5 s.
