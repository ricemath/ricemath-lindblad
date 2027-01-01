Repair the bibliography regression reported for base b7661328cc976d865e4be15c3e28524758da2bdb.
Reproduce the named Rust test, inspect generated-form citation handling, and make a narrow repair.
Run focused tests through mw-test; leave whole-gate and remote-host verification to merge testing.
Keep fixture data and task planning unchanged.
Confirmed both tests use fresh("generated"), sharing a mutable sample directory during parallel execution. mw-test cannot collect Rust tests here (passes unsupported --collect-only to Cargo); use focused Cargo commands. Add an isolation regression before fixing the helper.
Isolation regression failed before the fix: repeated names returned the same bib_isolation path (0 passed, 1 failed). The helper now includes process id and an atomic per-process sequence; bibliography production code is unchanged. Running all bibliography tests in parallel next.
