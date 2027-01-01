Check merged Python number forms against the work packet.
Keep existing public names and plain-result bits; inspect dispatch, generation and coverage.
Fix gaps in Python bindings and focused tests, then run permitted focused checks.
Prerequisites present; current Python binding lacks automatic forms. CodeGraph index is empty, so direct reads are needed.
Added initial dispatch regression tests before implementation; building the C prerequisite for focused Python tests.
- 2027-01-01T19:50:22Z launcher: no commit for 60 s; 151 s elapsed. Files changed so far: CHANGELOG.d/sverif-open-findings.md, docs/number-forms.tsv, docs/number-forms/propagate.tsv, docs/number-forms/trajectory.tsv, docs/sverif/followups.md, docs/sverif/report.md, docs/worker-notes/demand-b8808831db7f4d5caca0c8ba3b2242d2.md, python/tests/test_number_forms.py, spec/batch.toml, src/lib.rs, tests/bibliography.rs, tests/sverif.rs.
Regression confirmed: 2^53 + 1 was silently accepted. Generated routes and checked dispatch now written; next validate all routes and documented signatures.
Initial dispatch regressions pass. Added indexed example coverage, loss/overflow checks, unchanged-backend replay checks and Number types documentation.
Broader baseline checks: 1174 passed; replay failures were missing environment only. Addressed lint findings and added per-form indexed examples.
Cargo fmt and workspace clippy passed. Language coverage and assistant self-test passed. Finishing generated formatting and Python replay checks.
Focused tests: 1383 passed, one example failed because Fraction(float) used an oversized binary denominator; changed the example conversion to Fraction(decimal text). New non-example checks pass in 5 seconds.
207 number-form and README tests passed in 7 seconds; Ruff, generated-source checks, lint baseline and 100% public type completeness pass. Building the offline wheel for compiled-backend validation.
Offline wheel built and installed; 173 compiled-backend tests passed in 15 seconds, including fixture replay and plain result bits. Wheel backend check run by hand and passed. Remaining affected Python files running through mw-test.
Affected Python run: 1434 passed, 5 skipped; three failures lacked gate-produced build/SVERIF artifacts. Preparing those existing artifacts and rerunning the three affected checks. All code lints and coverage checks remain green.
Final: focused affected Python run passed 1434 tests; its three artifact-dependent failures now pass (11-test rerun). SVERIF prerequisite passed 81 Rust tests. Installed-wheel checks passed 173 tests. Whole gate intentionally deferred to merge tests as required by the packet.
Final number-form suite: 167 passed in 8.47 seconds, including mixed-type backend routing. Generated files, lint baseline, Ruff formatting and diff whitespace checks pass. Work complete; no publication or git writes performed.
