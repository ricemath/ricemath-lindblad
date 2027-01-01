# SVERIF recheck 5 after the last fixes

Date: 2027-01-01. Audited base: b7661328cc976d865e4be15c3e28524758da2bdb.
This report replaces the contradictory historical dispositions. The definition of done is unchanged.
Grade C is the lowest grade of the open findings below; no numerical defect was observed in the
executed checks. Closed means the named, limited finding has evidence; it does not close a broader
statement whose remaining obligation is explicitly retained as a limit.

This recheck changes no library code, fixtures, generated values, dependencies, plan or project
controls. It edits only the report, follow-ups, verification report-contract tests, changelog part
and required worker notes. Repairs already present on entry are preserved; consequently the
comparison with the supplied base also includes those inherited source/spec/generator repairs. No outside text or prohibited source was read. Missing upstream material is a source
limit, not an inferred validation result. No machine path is required to reproduce the commands.

## Commands and observed results

- `python3 -I -c 'import mpmath; print(mpmath.__version__)'`: 1.3.0; fallback not needed.
- `mw-test --full tests/sverif.rs tests/batch.rs tests/doc_examples.rs`: before report edits,
  81 verification tests passed, zero failed/ignored, 12.69 seconds; batch and doc-example targets passed.
- `python3 -I tools/sverif/fresh_points.py --check --upstream-src scipy`:
  `286 rows; reproducible check: True; scipy: present; O/S pade: 5`.
- `python3 -I tools/check_specs.py`: 17 specs, 41 functions, 41 implemented, all consistent;
  batch contracts checked.
- `python3 -I tools/check_fixtures.py`: 17 files match tests/fixtures/MANIFEST.
- In `capi/`, `mw-test --full tests/replay.rs tests/mutants_12_zeros.rs`: 4 replay tests and
  3 staging/kind-name tests pass, no ignored tests. The replay includes concurrent success/error calls.
- `mw-test --full wasm/tests/sverif.mjs`: passes after the offline wasm release build (41 methods, both precisions, fresh parity and error mapping).
- The new `recheck_grade_is_lowest_open_finding` failed against the old report (missing current
  findings), before report replacement. Final focused results are recorded below after rerunning.
- Initial binding invocation from the root failed because the runner selected the wrong Cargo
  package/arguments; corrected C invocation above selects `capi/`. An initial wasm invocation failed
  because its binary was absent; the local wasm release artifact was then built offline. These
  invocation failures are not passing evidence. No full gate, coverage or mutation command was run.

## Final focused validation

After the report and test updates, `mw-test --full tests/sverif.rs tests/batch.rs tests/doc_examples.rs`
exits 0: 82 verification tests pass, zero failed or ignored, 12.04 seconds; batch and documentation
targets pass. `recheck_grade_is_lowest_open_finding` checks the final grade against every open
finding; `verification_followups_record_every_finding` checks that every open finding has exactly
the same follow-up and every closed finding has named evidence. `cargo clippy --offline --locked
-j 2 --test sverif -- -D warnings` passes. Statement inventory comparison finds all 114 required
D1–D7 statements, including batch additions, with none missing.

Runner limitations: Go and Python path invocations selected Rust test filters and collected zero
tests. The bare `mw-test --full --doc` invocation was rejected because it requires named test files.
These outcomes supply no Go/Python/rustdoc pass. Native and wasm artifacts can be built offline;
there is no inferred lack of a compiler. The remaining unexecuted checks are identified in F16/L5/L8.

## Current findings

| Id | Status | Grade | Evidence / remaining obligation |
|---|---|---|---|
| F1 | closed | - | `fresh_oracle_covers_all_functions`, `fresh_points_f64`, `fresh_points_f32` pass: 41 scalar operations, O/X; 286 total artifact rows including batch/method routes. |
| F2 | closed | - | `c_fixture_replay_covers_missing_functions` passes; C `replay::replay_f32` and `replay::replay_f64` pass. |
| F3 | closed | - | `public_functions_have_doc_evidence_or_finding` and the focused doc-example target pass. Complete usage coverage is a separate limit L5. |
| F4 | closed | - | `public_support_api_usage`, `multi_jump_model_accessors`, `complex_arithmetic_matches_integer_reference` pass. Source review confirms `src/float.rs:10` seals the trait with the private supertrait and `src/error.rs:39` marks Error non_exhaustive. Compile-fail declarations remain; fresh rustdoc execution is reserved for merge testing. |
| F5 | closed | - | `spec_entries_with_read_none_say_the_text_was_not_read` passes: 17 YAML files, 41 explicit no-text disclosures. `read: none` stays none; disclosure is not literature validation. |
| F6 | closed | - | `root_exports_compile` passes for all 41 scalar root imports. |
| F7 | closed | - | `public_item_doc_gaps_are_all_in_findings` passes the units-presence screen; semantic completeness remains L3. |
| F8 | closed | - | `public_item_doc_gaps_are_all_in_findings` passes the f32-presence screen; precision-rule correctness remains L4. |
| F9 | closed | - | `public_item_doc_gaps_are_all_in_findings` passes example-block presence; complete execution/mapping remains L5. |
| F10 | open | C | `d7_2_spec_bounds_recomputed_from_c8` and `fresh_rows_follow_route_and_bound_policy` pass stored bound policy. The original eight-times-independent-mirror-error calibration and all scale/call-site semantics remain unproved (D7.2). |
| F10a | closed | - | `crate_doc_distinguishes_physical_states_from_unchecked_matrices` passes; src/lib.rs states positivity and trace-one assumptions. D4 spin/qubit/thermal property tests also pass. |
| F11 | closed | - | `manifest_lists_every_data_file` passes; `python3 -I tools/check_fixtures.py`: 17 files match MANIFEST. |
| F12 | closed | - | `tests/sverif.rs.rej` is absent (read-only path check). |
| F13 | closed | - | `method_routes_match_independent_replays` and `edge_*` pass for the specified method/stop and solver witnesses; sweep exhaustion is retained in F17. |
| F14 | closed | - | `every_public_function_is_in_the_edge_table`, `invalid_and_extreme_values_of_every_function`, `short_buffers_are_refused_and_long_buffers_keep_their_tail` pass in both precisions. |
| F15 | closed | - | All `d4_04_oscillator_identities` through `d4_17_thermal_bloch_properties` pass in both precisions. |
| F16 | open | C | `binding_core_results` passes and supplies fresh core transport rows. Wasm fresh parity passes. The focused runner could not execute C sverif.c, Go or Python parity by their supplied paths; C fixture replay passes, but is not fresh-point parity. These remaining binding executions belong to merge testing; a dispatch-name inventory alone is not parity. |
| F17 | open | C | D3.1/.2/.5/.6 and D3.20/.22/.23 witnesses pass. D3.18 sweep exhaustion, D7.3 complete independent high-precision S coverage and D7.4 unwitnessed defensive branches remain unproved. `second::every_error_branch_is_listed_and_reached` explicitly permits a none entry for zero jump weights. |
| F18 | closed | - | `f18_batch_functions_have_a_spec` and `python3 -I tools/check_specs.py` pass; spec/batch.toml covers all five functions, contracts and route names. |
| L1 | open | C | D1.11 source limit: `docs/sverif/dod.md` supplies no permitted upstream inventory; offline and provenance rules prohibit supplying an invented crosswalk. Needs a licensed, permitted inventory, not a forbidden source. |
| L2 | open | C | D5.4: `replay::threads_repeat_the_serial_run` is useful concurrency evidence, but does not compare the entire numeric detail structure. Add a concurrent caller-owned full-detail witness. |
| L3 | open | C | D6.1: `public_item_doc_gaps_are_all_in_findings` screens presence only. Item-by-item unit/range/shape/failure/work checks across Rust/header/bindings remain unproved. |
| L4 | open | C | D6.3: `value_lost_only_in_single_precision` and batch bit parity are not a per-function classification and representative rounding check for every f32 prose rule. |
| L5 | open | C | D6.4: `public_functions_have_doc_evidence_or_finding` establishes code-block presence; complete rustdoc execution and per-item binding example coverage remain pending. |
| L6 | open | C | D7.3: `second::every_function_has_a_second_route_that_agrees` uses f64 algebra and sometimes other crate functions, not independent 60-digit S for every function. Generator checks only five Taylor/Pade comparisons. |
| L7 | open | C | D7.4: `second::every_error_branch_is_listed_and_reached` is a literal-reason inventory with explicit none entries; it cannot prove every branch ran or distinguish sweep exhaustion from overflow sharing an error reason. |
| L8 | open | C | D7.6: `tools/gate.sh` execution is forbidden in this session. Required merge check must exit zero and end with GATE GREEN; no such result is claimed here. |

## Statements

Yes means the named witness passed, partial names the remaining obligation, and pending/SKIPPED
means execution or permitted source evidence is unavailable. No such state counts as a pass.

| Id | Result | Evidence / remaining proof |
|---|---|---|
| D1.1 | yes | fresh_points_f64/f32 call all 41 functions under their module or root path in both precisions, so argument and return types compile. Lifetimes are not checked separately. |
| D1.2 | yes | `root_exports_compile` imports all 41 scalar names, including the original 25. |
| D1.3 | yes | public_support_api_usage uses every listed constant and method in f32 and f64. The compile_fail doc test of `Float` (src/float.rs) is the sealing witness. |
| D1.4 | yes | public_support_api_usage uses the fields, methods and operators in f32 and f64. |
| D1.5 | yes | public_support_api_usage checks a one-jump model; multi_jump_model_accessors checks each accessor on a three-jump model in f32 and f64. |
| D1.6 | yes | Both variants, Display, core::error::Error, PartialEq and Debug used. The compile_fail doc test of `Error` (src/error.rs) is the non_exhaustive witness. |
| D1.7 | yes | MAX_DIM and MAX_SUPER asserted; generator_and_evolution_identities checks every Liouvillian column against its matrix unit (row-major vec); fresh two-jump models check consecutive jump blocks. |
| D1.8 | yes | `python3 -I tools/check_specs.py`: 17 specs, 41 functions, 41 implemented, all consistent; batch contracts checked. |
| D1.9 | partial | The original libm-only dependency statement is outdated: Cargo.toml also uses the checked num_core crate, permitted by current AGENTS.md. No claim of a fresh microcontroller/no_std gate build; merge testing remains pending (D7.6). |
| D1.10 | yes | Scope crosswalk below, from PLAN.md in this repository. |
| D1.12 | yes | Scope crosswalk below, binding row. |
| D1.11 | SKIPPED | Limit L1, grade C: no licensed upstream inventory in the permitted inputs. `docs/sverif/dod.md` explicitly records its absence. Offline/provenance rules prevent fetching it; no completeness claim. |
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
| D3.18 | partial | `no_input_found_that_reaches_the_sweep_limit` passed: 640 matrices in each precision, none reaches the cap. `src/observe.rs` checks convergence and returns NoValue after 64 sweeps. Overflow exercises the same error reason, not sweep exhaustion; F17 remains C. |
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
| D4.20 | yes | `fresh_points_f64` and `fresh_points_f32` replay all scalar rows in the 286-row artifact against O/X with precision-specific bounds; batch and method-route rows are checked separately. |
| D5.1 | inventory | C, wasm, Go and ctypes declare all 41 operations in both precisions; pyo3 is outside D5.1. C replay and wasm contract checks execute here; Go/ctypes execution remains pending (F16). |
| D5.2 | partial | `cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include -fsyntax-only capi/tests/sverif.c` passes: all 82 mathematical calls compile against the header. `binding_core_results` counts 85 declarations. Fresh C runtime/export verification remains pending (F16). |
| D5.3 | yes (review) | `positioned_codes_keep_exact_kind_names` passes for low-byte kinds 0..5 and positioned codes; `capi/src/lib.rs:104` run catches panic as kind 4 and `capi/src/lib.rs:179` maps names for kind 5/unknown. D5.3 expressly permits defensive-path review; these are not induced public panic/unknown witnesses. |
| D5.4 | partial | `replay::threads_repeat_the_serial_run` passes for four concurrent callers, success and error rows. It compares Out (code, field and output bits), but not all numeric presence/detail fields; complete concurrent detail isolation remains L2. |
| D5.5, D5.6 | yes | `mw-test --full wasm/tests/sverif.mjs` passes: all 41 methods and `call`, both precisions, error status, code, input, reason and detail. |
| D5.7, D5.8 | pending | `go/sverif_test.go` contains witnesses, but mw-test interpreted the Go path as a Rust filter and collected zero tests, both at root and in go/. No Go execution result is claimed; F16 remains open. |
| D5.9, D5.10 | pending | `mw-test --full python/tests/test_sverif.py` selected a Rust filter and collected zero tests. Python declared-surface/parity/status and LibraryNotFoundError runtime results are not claimed; F16 remains open. |
| D5.11 | partial | C `replay::replay_f64` and `replay::replay_f32` pass; `go_fixture_replay_names_every_function` checks names, not execution. Complete Go/Python/wasm fixture replay remains for merge testing. |
| D5.12 | partial | `binding_core_results` and wasm fresh parity pass; C/Go/Python fresh parity is not yet established in this recheck (F16). |
| D6.1 | partial | public_item_doc_gaps_are_all_in_findings screens 66 public items for a unit or dimensionless statement; gaps of F7 were closed in R3. Presence only: ranges, shapes, header and binding docs were not judged. |
| D6.2 | yes | `spec_entries_with_read_none_say_the_text_was_not_read` checks explicit no-text disclosure in all 41 scalar citations; batch contracts also disclose their provenance. |
| D6.3 | partial | `value_lost_only_in_single_precision` and `batch_lane_bits_equal_scalar` pass. They do not classify and check every documented coefficient-rounding rule; L4 remains. |
| D6.4 | partial | Rust usage/example presence tests and `tests/doc_examples.rs` pass. A fresh complete rustdoc and binding-example run and per-item coverage map are not established here; L5 remains. |
| D6.5 | yes | The convention checklist below is supplemented by the crate-level physical-state distinction, checked by `crate_doc_distinguishes_physical_states_from_unchecked_matrices`. |
| D7.1 | yes | check_fixtures matches the 17 MANIFEST files, the 12 of tests/data included; manifest_lists_every_data_file checks that each is listed. The fresh generator takes no value from the crate. |
| D7.2 | partial | fresh_rows_follow_route_and_bound_policy pins k and the method allowance; replay uses (k*eps+method)*scale. d7_2_spec_bounds_recomputed_from_c8 recomputes k and scale of both fixture files; the 8x mirror-error part is not recomputed (F10). |
| D7.3 | partial | O/X and Taylor/Pade checks remain. `second::every_function_has_a_second_route_that_agrees` adds properties, including comparisons through other public functions; it does not establish independent high-precision S coverage for every function. |
| D7.4 | partial | The enabled F18 witness closes batch-spec coverage. `second::every_error_branch_is_listed_and_reached` inventories reasons but explicitly lists defensive branches with no public witness; no mutation run is authorized. |
| D7.5 | yes | fresh_inputs_are_excluded_from_every_fixture_set covers tests/fixtures and tests/data; O is independent of the crate; trajectory margins and bounds are recorded in each row. |
| D7.6 | pending | Full gate execution is prohibited in this session and reserved for merge testing. No historical GATE GREEN is evidence for this base; L8 is pending, grade C. |
| D1.13, D1.14 | yes | `spec/batch.toml` names the five functions; `batch_signatures` and `f18_batch_functions_have_a_spec` pass. |
| D2.19, D2.20, D2.21 | yes | `batch_fresh_points_f64` and `batch_fresh_points_f32` pass fresh O/X lane values. |
| D3.24, D3.25 | yes | `batch_length_errors` and `batch_lane_errors` pass length/empty/first-bad-lane witnesses. |
| D3.26, D3.27, D3.28 | yes | `batch_chunk_boundaries`, `batch_edge_lanes`, `batch_kernel_names` pass. |
| D4.21, D4.22, D4.23, D4.24 | yes | `batch_lane_bits_equal_scalar`, `batch_lane_order`, `batch_roundtrip`, length/lane sentinel tests pass. |
| D5.13 | recorded | Batch is Rust-only in this scope; no corresponding C mathematical declarations or wasm functionNames entries. The 41-scalar binding inventory below does not count batch as bound. |
| D6.6 | partial | Batch documentation/examples, bibliography and method entries are present; `tests/doc_examples.rs` and batch tests pass. Complete rustdoc execution remains in L5. |
| D6.7 | yes | `f18_batch_functions_have_a_spec` and `tools/check_specs.py` pass: all five batch functions specified. |
| D7.7 | yes | Batch signature, length, lane-error, boundary, fresh O/X, parity and order tests in `tests/sverif.rs` pass; fresh-input exclusion checks pass. |

## Scope and convention checks

PLAN.md excludes sparse/large-system and iterative solvers, general Liouvillian spectra,
Bloch-Redfield/non-Markovian equations and general time dependence. Periodic driving and two-time
correlations are specified later in spec/driven.yaml and spec/correlation.yaml. Present bindings
supersede PLAN.md's historical later-work binding note. Batch scope is recorded in spec/batch.toml.

The crate doc states hbar=1 and physical-state assumptions (src/lib.rs); inverse time units are in
src/model.rs; qubit ground/excited order and dephasing signs are witnessed by `d4_10_qubit_properties`
and `d4_17_thermal_bloch_properties`; Fock order by `ladder_identities_d1_to_16`; ascending magnetic
order/signs by `d4_14_spin_algebra`. These focused tests pass. Explicit no-text disclosures remain
no-text disclosures and supply no unread equation locator.

## SVERIF-FIX-2 binding replay coverage

This is the scalar dispatch inventory. Named-file presence is separate from runtime parity;
F16 and the D5 statements identify the execution evidence. Wasm also enumerates these 41 names.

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

SVERIF: C 2027-01-01 b7661328cc976d865e4be15c3e28524758da2bdb
