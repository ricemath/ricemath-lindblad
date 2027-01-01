Repair the bibliography regression reported for base b7661328cc976d865e4be15c3e28524758da2bdb.
Reproduce the named Rust test, inspect generated-form citation handling, and make a narrow repair.
Run focused tests through mw-test; leave whole-gate and remote-host verification to merge testing.
Keep fixture data and task planning unchanged.
Confirmed both tests use fresh("generated"), sharing a mutable sample directory during parallel execution. mw-test cannot collect Rust tests here (passes unsupported --collect-only to Cargo); use focused Cargo commands. Add an isolation regression before fixing the helper.
Isolation regression failed before the fix: repeated names returned the same bib_isolation path (0 passed, 1 failed). The helper now includes process id and an atomic per-process sequence; bibliography production code is unchanged. Running all bibliography tests in parallel next.
All 15 bibliography tests passed after the repair (1.01 seconds total); rustfmt and the production bibliography --check passed. Checking parallel scheduling and no-default-features mode; both-host merge gates and red-base database verification are outside this checkout and remain with the factory.
Eight-thread execution passed all 15 tests in 0.86 seconds. Clippy caught std_instead_of_core on the new atomic import; corrected it to core and rerunning the focused lint check.
Final: repaired shared-directory race in tests/bibliography.rs and added a regression that failed before the fix. Default, eight-thread, and no-default-features bibliography runs each passed all 15 tests; focused Clippy, rustfmt, bibliography --check, and git diff --check passed. Full gates on both hosts and red-base record clearance require factory verification; no service or API was accessed.
