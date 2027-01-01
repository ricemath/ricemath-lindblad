KEY_TAIL: SVERIF-FIX-R4-1-PROOF-GAPS
TITLE: Lindblad SVERIF R4: close the remaining proof gaps
SIZE: m
DEPENDS_ON: none
TEXT: F17. Add witnesses for D3.1, D3.2, D3.5, D3.6 (all functions, not only sampled ones), D3.18 (64-sweep limit), D3.20 (overflow outside the ball), D3.22 (NoValue propagation), D3.23 (f32-only loss), D7.3 (route S) and D7.4 (error-branch inventory). Ignored tests it turns on: none. If the code is wrong, record a finding and do not fix it.
Files it may change: tools/sverif/fresh_points.py, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each of D3.1, D3.2, D3.5 and D3.6, when its test runs over all 41 functions, then it passes (tests/sverif.rs).
2. Given D3.18, D3.20, D3.22 and D3.23, when their tests run, then each witness passes or a graded finding names the difference (tests/sverif.rs).
3. Given D7.3 and D7.4, when the report is read, then each has evidence or a graded finding (docs/sverif/report.md).

KEY_TAIL: SVERIF-FIX-R4-2-CONVENTION-NOTE
TITLE: Lindblad SVERIF R4: state physical-state identities in the crate doc
SIZE: m
DEPENDS_ON: none
TEXT: F10a. The crate doc has no single statement that identities for physical states do not hold for unchecked matrix inputs. Add the statement and a test that finds it. Ignored tests it turns on: none.
Files it may change: src/lib.rs (doc comments only), tests/sverif.rs, docs/sverif/report.md
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the crate doc, when the screen test runs, then it finds the physical-state statement (tests/sverif.rs).
2. Given the report, when it is read, then F10a is marked closed with the test name (docs/sverif/report.md).

KEY_TAIL: SVERIF-FIX-R4-3-SPEC-PROVENANCE
TITLE: Lindblad SVERIF R4: provenance for spec read values
SIZE: m
DEPENDS_ON: none
TEXT: F5. All 41 `read:` values in spec/ are `none`. Record, for each function, either a source that was read with a locator that was read, or a checked statement that no text was read. Write no locator that was not read. Ignored tests it turns on: none.
Files it may change: spec/*.yaml, tests/sverif.rs, docs/sverif/report.md
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the 41 spec entries, when a test reads them, then each has a `read:` value that is a read source or the explicit no-text statement (tests/sverif.rs).
2. Given the report, when it is read, then F5 is closed with evidence or keeps its grade (docs/sverif/report.md).

## Open-findings repair evidence

This section records the present repair disposition; the task definitions above are retained.
No new grade is assigned. `open` identifies an obligation that cannot be closed with the evidence
available in this offline repair. Repository audit tests skip with one printed line when their
input folder is absent from a distribution, and still fail for a missing file in a present folder.

| Id | Disposition | Proof or remaining requirement |
|---|---|---|
| F1 | repaired | `fresh_oracle_covers_all_functions`, `fresh_points_f64`, `fresh_points_f32`: all 41 scalar functions, independent O/X. |
| F2 | repaired | `c_fixture_replay_covers_missing_functions`: all 41 C replay entries. |
| F3 | repaired | `public_functions_have_doc_evidence_or_finding`: examples and Errors sections for all 41 scalar functions. |
| F4 | repaired | `public_support_api_usage`, `multi_jump_model_accessors`, `complex_arithmetic_matches_integer_reference`; sealing and non-exhaustiveness compile-fail examples remain in `src/float.rs` and `src/error.rs`. |
| F5 | repaired | `spec_entries_with_read_none_say_the_text_was_not_read`: 41 YAML citation entries explicitly disclose no text read; no source or locator is invented. The batch TOML also discloses no text read. |
| F6 | repaired | `root_exports_compile`: all 41 scalar names import from the crate root. |
| F7 | repaired | `public_item_doc_gaps_are_all_in_findings`: unit statements present; semantic audit limits are D6.1. |
| F8 | repaired | `public_item_doc_gaps_are_all_in_findings`: f32 statements present; rounding audit limits are D6.3. |
| F9 | repaired | `public_item_doc_gaps_are_all_in_findings`: public items have example blocks; individual binding examples are D6.4. |
| F10 | open | F10a is repaired below; `d7_2_spec_bounds_recomputed_from_c8` checks scale and power-of-two k, but the original eight-times-mirror-error derivation is not reconstructed (D7.2). |
| F10a | repaired | `crate_doc_distinguishes_physical_states_from_unchecked_matrices` failed before the crate-doc correction and passes after it. |
| F11 | repaired | `manifest_lists_every_data_file` and `python3 -I tools/check_fixtures.py`: generated manifest covers oracle data. |
| F12 | repaired | `tests/sverif.rs.rej` is absent; no rejected patch is shipped. |
| F13 | repaired | `method_routes_match_independent_replays` and the `edge_*` tests: adaptive control, spectral stop and steady-state method witnesses. Exhaustive limits are retained under F17. |
| F14 | repaired | `edge_checks_in_both_precisions`, `invalid_and_extreme_values_of_every_function`: boundary and argument checks. |
| F15 | repaired | `d4_04_oscillator_identities` through `d4_17_thermal_bloch_properties`: property witnesses in both precisions. |
| F16 | repaired | `binding_core_results` produces the fresh core parity inputs for `capi/tests/sverif.c`, `wasm/tests/sverif.mjs`, `python/tests/test_sverif.py` and `go/sverif_test.go`; binding execution remains in merge testing. |
| F17 | open | Existing all-function argument/buffer, overflow and f32-loss witnesses pass. `second::every_function_has_a_second_route_that_agrees` and `second::every_error_branch_is_listed_and_reached` give additional evidence, with D3.18, D7.3 and D7.4 limitations below. |
| F18 | repaired | `f18_batch_functions_have_a_spec` failed when enabled before repair. `spec/batch.toml` now specifies all five batch functions; `python3 -I tools/check_specs.py` validates contracts, routes and test names. The ignore attribute is removed. |
| D1.11 | open | No permitted upstream inventory is present in `PROVENANCE.md`; a scoped licensed inventory and exclusion crosswalk require an outside source. This task forbids fetching pages, so no inventory is guessed. |
| D3.18 | open | `no_input_found_that_reaches_the_sweep_limit`: 640 matrices per precision did not reach the cap. `src/observe.rs` permits 64 rotation sweeps and then returns NoValue: a bounded runtime safeguard, not a convergence theorem. A valid nonconvergent witness or a mathematical proof remains necessary; no cap or tolerance was weakened. |
| D5.3 | open | Public inputs exercise error kinds 0 through 3. Kinds 4 and 5 have name witnesses in `capi/tests/mutants_12_zeros.rs` and defensive-path review only; no public panic or unknown-kind inducing input is known. Mutation is prohibited for this task. |
| D5.4 | open | `capi/tests/sverif.c` checks detail clearing, null detail and unchanged outputs on error. Caller-owned details imply no shared error state, but a new threaded C witness was not supplied by the prior repair. Existing concurrency tests remain; this row makes no fresh threaded-coverage claim. |
| D6.1 | open | `public_item_doc_gaps_are_all_in_findings` screens statement presence. Full per-item ranges, shapes and binding documentation correctness need a semantic crosswalk beyond that screen; no presence result is represented as such a proof. |
| D6.2 | repaired | `spec_entries_with_read_none_say_the_text_was_not_read`: checked no-text declarations close the provenance-disclosure gap, without claiming literature validation. |
| D6.3 | open | `value_lost_only_in_single_precision` and `batch_lane_bits_equal_scalar` supply rounding witnesses; no exhaustive probe substantiates every newly added f32 prose statement. |
| D6.4 | open | `public_functions_have_doc_evidence_or_finding` checks Rust example presence; the project gate runs examples, but no per-item map of all binding examples is available. Gate execution is reserved to merge tests. |
| D7.2 | open | `d7_2_spec_bounds_recomputed_from_c8` and `fresh_rows_follow_route_and_bound_policy` check stored bound policy. Reconstructing the original calibration would require an independent complete mirror run and review; existing generated bounds remain unchanged. |
| D7.3 | open | `second::every_function_has_a_second_route_that_agrees` supplies f64 algebra/scalar comparisons, sometimes through other public functions. These are properties, not independent 60-digit S routes for every function. `fresh_points.py --check --upstream-src scipy` retains Taylor/Pade and O/X checks; missing high-precision S routes are not claimed repaired. |
| D7.4 | open | `second::every_error_branch_is_listed_and_reached` inventories literal reasons. Its `none:` entries document defensive branches without public witnesses (including zero jump weights and sweep exhaustion); lexical inventory is not executed branch coverage. No mutation run is authorized. |
| D7.6 | open | `tools/gate.sh` must exit zero and end with GATE GREEN in merge testing. This run is explicitly prohibited from invoking it; historical gate results are not a result for this head. |

Additional repaired regression: `fresh_generator_excludes_plain_call_pins` failed on the new
`tests/data/plain_api.tsv` schema before the generator fix. That table pins calls rather than oracle
values and is now excluded by name, matching the independent Rust fixture-key reader. Unknown or
malformed oracle tables still fail. The fresh artifact was regenerated through `tools/sverif/fresh_points.py` and its 286 rows reproduce exactly; protected fixtures, tolerances and generated pages were not hand edited.

Focused validation: `mw-test --full tests/sverif.rs tests/batch.rs tests/doc_examples.rs`;
81 verification tests pass, zero ignored. `python3 -I tools/check_specs.py`,
`python3 -I tools/check_fixtures.py`, `python3 -I tools/lint/check_lints.py`, focused Clippy,
formatting, bibliography, all binding generators named by the gate and complete number-form
checks pass. `python3 -I tools/sverif/fresh_points.py --check --upstream-src scipy` reports
`286 rows; reproducible check: True; scipy: present; O/S pade: 5`.
