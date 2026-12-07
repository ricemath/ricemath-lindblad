KEY_TAIL: SVERIF-FIX-R2-1-DYNAMICS
TITLE: Lindblad SVERIF R2: verify fresh generator and evolution results
SIZE: m
DEPENDS_ON: none
TEXT: F1; complete D2/D3/D4 evidence for generator, propagator, exact/RK4/adaptive/steady evolution, jumps, trajectories, periodic drive and correlations. Extend the fresh dispatch and use independent oracle methods and predeclared precision-specific bounds. Contributes to turning on fresh_oracle_covers_all_functions in tests/sverif.rs; leave its ignore until all 41 functions are covered. Files it may change: tools/sverif/fresh_points.py, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md. Limits: tests only.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given the listed modules, when tests/sverif.rs replays generated fresh inputs in both precisions, then each operation has independent O/X evidence with recorded scales and method-error distinctions (tests/sverif.rs: fresh_points_f64, fresh_points_f32).
2. Given their D3 and D4 obligations, when module-specific edge/property tests in tests/sverif.rs run, then named errors, buffers, identities and trajectory decisions have passing witnesses or explicit graded findings.
3. Given each new test, when it runs individually, then it finishes in under 5 seconds without whole-board reads or Petri changes (tests/sverif.rs).

KEY_TAIL: SVERIF-FIX-R2-2-OPERATORS
TITLE: Lindblad SVERIF R2: verify oscillator spin and observer coverage
SIZE: m
DEPENDS_ON: none
TEXT: F1; complete fresh ladder, coherent, spin and observer O/X probes, D3 boundaries and D4 identities. Contributes to turning on fresh_oracle_covers_all_functions in tests/sverif.rs. Files it may change: tools/sverif/fresh_points.py, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md. Limits: tests only.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given operators/spin/observe, when the fresh replay tests run in both precisions, then every function has independent O/X rows absent from every applicable fixture set (tests/sverif.rs: fresh_points_f64, fresh_points_f32).
2. Given d=1 through 16 and coherent magnitude boundaries, when property/edge tests run, then ladder identities, truncation, spin algebra and observer identities satisfy the specified bounds and named failures (tests/sverif.rs).
3. Given these new tests, when each runs alone, then it finishes in under 5 seconds without whole-board reads or Petri changes (tests/sverif.rs).

KEY_TAIL: SVERIF-FIX-R2-3-SPECTRAL-QUBIT
TITLE: Lindblad SVERIF R2: verify spectral and qubit fresh points
SIZE: m
DEPENDS_ON: none
TEXT: F1; complete entropy/eigensystem/fidelity/qubit/qubit_thermal fresh O/X, precision, D3 edges and D4 properties. Contributes to turning on fresh_oracle_covers_all_functions in tests/sverif.rs. Files it may change: tools/sverif/fresh_points.py, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md. Limits: tests only.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given the spectral and qubit operations, when fresh replay runs, then each has independent oracle and X evidence, including noncommuting fidelity and driven/thermal model comparisons (tests/sverif.rs: fresh_points_f64, fresh_points_f32).
2. Given their D3/D4 cases, when edge/property tests run, then eigenvector residuals, degeneracy, physical-state identities, Bloch round trips and named failures pass the specified precision rules (tests/sverif.rs).
3. Given the new tests, when run individually, then each finishes in under 5 seconds without whole-board reads or Petri changes (tests/sverif.rs).

KEY_TAIL: SVERIF-FIX-R2-4-C-REPLAY
TITLE: Lindblad SVERIF R2: complete C fixture replay
SIZE: m
DEPENDS_ON: none
TEXT: F2, D5.11 and D7.4; replace partial selected/staging coverage of the 24 operations listed in the report with complete applicable success/error row replay in both precisions. Turn on c_fixture_replay_covers_missing_functions in tests/sverif.rs, adapting it to any equivalent complete dispatcher. Files it may change: capi/tests/replay.rs, tests/sverif.rs, docs/sverif/report.md. Limits: tests only.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given all 41 operations and their generated fixture sets, when C replay runs, then every applicable f64/f32 success/error row is dispatched and checked for values and named error details (capi/tests/replay.rs).
2. Given complete dispatch, when the enabled coverage witness runs, then no operation remains partial and F2 closes with evidence (tests/sverif.rs: c_fixture_replay_covers_missing_functions).
3. Given the replay tests, when each runs alone, then it finishes in under 5 seconds without whole-board reads or Petri changes (capi/tests/replay.rs).

KEY_TAIL: SVERIF-FIX-R2-5-BINDING-CONTRACTS
TITLE: Lindblad SVERIF R2: verify present binding contracts
SIZE: m
DEPENDS_ON: none
TEXT: F1; remaining D5.1 to D5.10 and D5.12: verify C/wasm/Go/Python signatures, support APIs, error/detail lifecycle and fresh parity; distinguish helper names for defensive kinds from reachable public failures. No additional ignored test to turn on; retain existing F1/F2 ignores until their own obligations pass. Files it may change: capi/tests/sverif.c, wasm/tests/sverif.mjs, go/sverif_test.go, tests/sverif.rs, docs/sverif/report.md. Limits: tests only.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given each present binding, when its contract tests run, then all operation signatures, support surfaces and status/detail mappings have witnesses or an explicit defensive-path review (capi/tests/sverif.c, wasm/tests/sverif.mjs, go/sverif_test.go).
2. Given shared fresh inputs, when binding/core calls run, then output shapes, precision, signs and error details agree, including Python declaration/marshalling evidence in the report (capi/tests/sverif.c, wasm/tests/sverif.mjs, go/sverif_test.go).
3. Given each new contract test, when it runs, then it finishes in under 5 seconds without whole-board reads or Petri changes (the three contract test files above).

KEY_TAIL: SVERIF-FIX-R2-6-SUPPORT-PROVENANCE
TITLE: Lindblad SVERIF R2: finish support and validation audit
SIZE: m
DEPENDS_ON: none
TEXT: F1; finish remaining D1, D6, D7 obligations and retained D2.4 gaps. Audit support APIs, public docs, citations, scope/upstream crosswalk, bounds and oracle data flow. Reconcile current seeded generator with its stored artifact using generation only; never type oracle values. No additional ignored test to turn on; fresh_oracle_covers_all_functions remains tied to the numerical coverage rows. Files it may change: tools/sverif/fresh_points.py, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md. Limits: tests and audit evidence only; source/spec/doc defects become separate findings.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given the public support API and D1/D6 inventory, when compile/usage checks and per-item documentation review run, then every item has passing evidence or an explicit graded finding (tests/sverif.rs; docs/sverif/report.md).
2. Given stored fresh inputs, when the generator reruns, then it reproduces the artifact and all applicable fixture-set exclusions, O/S/X policies and comparison bounds have independent evidence (tests/sverif.rs; tools/sverif/fresh_points.py).
3. Given missing upstream text or inventories, when availability is checked under provenance rules, then the report records the exact limitation and never invents citations or marks unavailable evidence passed (docs/sverif/report.md).
4. Given each new Rust test, when it runs alone, then it finishes in under 5 seconds without whole-board reads or Petri changes (tests/sverif.rs).
