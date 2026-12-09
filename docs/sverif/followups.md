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
