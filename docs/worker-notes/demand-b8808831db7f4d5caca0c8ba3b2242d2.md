Inspect the merged Python number forms and reproduce the refurb post-check failure.
Keep the existing task scope and generated-wrapper design; fix only concrete findings.
Run focused tests and required lint checks without running the whole gate.
Existing scalar dispatch and generated metadata are present. Focused refurb reports no finding; checking coverage, Python lint and fixture replay next.
mw-test routes Python file arguments to cargo in this project and fails before collection. Run the same focused pytest command directly; strengthen the wheel check to require this environment site-packages and bit-equal scalar dispatch.
Number-form generation, assistant coverage, language coverage, ruff, formatting, cargo fmt/clippy and lint baseline checks pass. Rebuilt the wheel offline; validate installed pyo3 dispatch next.
Installed wheel smoke check passes: pyo3 comes from the new environment and plain thermal_state matches compiled bits. Focused wheel/API and scalar suites are still running.
Validation: scalar suite 167 passed (5.70s); fixture replay plus scalar suite 173 passed, 1 skipped (55.14s); installed wheel/API suite 179 passed, 1 deselected (6.99s). Replace one existing mutable literal in native prototype iteration with a tuple for refurb FURB109.
mw-test --full tests/api_names.rs tests/sverif.rs passes; SVERIF reports 81 passed. Direct refurb on the package, changed tests and Python generator is clean. Whole gate remains reserved for merge tests, as instructed.
Final validation: 1340 focused Python tests passed in 18.32s after the tuple change; generator, language coverage and diff checks pass. Installed wheel/API validation passed 179 tests, and the manually run wheel smoke command passed. Direct refurb is clean; its reported structured-output ValueError was not reproduced by the direct CLI. Work is complete; the full gate is intentionally left to merge tests.
