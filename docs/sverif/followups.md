KEY_TAIL: SVERIF-FIX-R3-1-RUSTDOC
TITLE: Lindblad SVERIF R3: complete the public rustdoc
SIZE: m
DEPENDS_ON: none
TEXT: F3, F5, F7, F8, F9. Add examples, unit and f32 statements and a provenance statement to the listed items. Write no citation locator that was not read. Keep the finding lines in step with the two doc screening tests. Ignored tests it turns on: none.
Files it may change: src/*.rs (doc comments only), tests/sverif.rs, docs/sverif/report.md
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the items of F3 and F9, when `cargo test --offline --doc` runs, then each has a passing example (src/).
2. Given the items of F5, F7 and F8, when public_item_doc_gaps_are_all_in_findings runs, then no finding needs to name an item (tests/sverif.rs).

KEY_TAIL: SVERIF-FIX-R3-2-CRATE-SURFACE
TITLE: Lindblad SVERIF R3: crate surface and fixture hashes
SIZE: m
DEPENDS_ON: none
TEXT: F4, F6, F11, F12. Add compile-fail witnesses, a multi-jump model check and the Complex comparison; re-export the 16 later functions at the root and correct the crate doc; add tests/data hashes to the manifest by its generator; delete the rejected patch file. Ignored tests it turns on: none.
Files it may change: src/lib.rs, src/float.rs and src/error.rs (doc tests only), tests/sverif.rs, tools/oracle/gen_fixtures.py, tests/fixtures/MANIFEST, tests/sverif.rs.rej, docs/sverif/report.md
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given Float and Error, when `cargo test --offline --doc` runs, then compile_fail witnesses pass (src/).
2. Given all 41 functions, when root_exports_compile runs, then each is imported from the crate root (tests/sverif.rs).
3. Given the 12 files of tests/data, when the gate checks fixtures, then each hash matches the generated manifest (tools/gate.sh).

KEY_TAIL: SVERIF-FIX-R3-3-METHODS-EDGES
TITLE: Lindblad SVERIF R3: independent methods and boundary witnesses
SIZE: m
DEPENDS_ON: none
TEXT: F13, F14. Add generated independent routes for adaptive, steady and Jacobi results and the missing boundary and error witnesses. If the code is wrong, record a finding. Ignored tests it turns on: none.
Files it may change: tools/sverif/fresh_points.py, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given D2.7, D2.8 and D2.14, when the replay tests run, then each has a generated independent route (tests/sverif.rs).
2. Given the D3 statements of F13 and F14, when the edge tests run, then each has a passing witness or a new graded finding (tests/sverif.rs).
3. Given each new test, when it runs alone, then it finishes in under 5 seconds (tests/sverif.rs).

KEY_TAIL: SVERIF-FIX-R3-4-PROPERTIES
TITLE: Lindblad SVERIF R3: remaining property identities
SIZE: m
DEPENDS_ON: none
TEXT: F15. Add the missing D4.4 to D4.17 identities in both precisions. Ignored tests it turns on: none.
Files it may change: tests/sverif.rs, docs/sverif/report.md
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given D4.4 to D4.17, when the property tests run in f32 and f64, then each identity has a passing witness or a new graded finding (tests/sverif.rs).
2. Given each new test, when it runs alone, then it finishes in under 5 seconds (tests/sverif.rs).

KEY_TAIL: SVERIF-FIX-R3-5-BINDINGS
TITLE: Lindblad SVERIF R3: complete binding contracts
SIZE: m
DEPENDS_ON: none
TEXT: F16. Prove D5.1 to D5.12 for C, wasm, Go and Python ctypes over all 41 operations. Ignored tests it turns on: none.
Files it may change: capi/tests/sverif.c, wasm/tests/sverif.mjs, go/sverif_test.go, python/tests/test_sverif.py, tests/sverif.rs, docs/sverif/report.md
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each binding, when its contract test runs, then all 41 operations and the error mapping have witnesses or a written defensive-path review (the contract test files above).
2. Given shared fresh inputs, when binding calls run, then values, shapes and error details agree with the core (the contract test files above).

KEY_TAIL: SVERIF-FIX-R3-6-AUDIT
TITLE: Lindblad SVERIF R3: convention and bound audit
SIZE: m
DEPENDS_ON: none
TEXT: F10. Review the convention checklist (D6.5) and recompute the fixture-suite bounds (D7.2). Ignored tests it turns on: none.
Files it may change: tests/sverif.rs, docs/sverif/report.md
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the checklist of D6.5, when the report is read, then each item has evidence or a graded finding (docs/sverif/report.md).
2. Given the spec bounds, when a test recomputes them, then they agree or a graded finding names the difference (tests/sverif.rs).
