Inspect the merged Python number forms and reproduce the refurb post-check failure.
Keep the existing task scope and generated-wrapper design; fix only concrete findings.
Run focused tests and required lint checks without running the whole gate.
Existing scalar dispatch and generated metadata are present. Focused refurb reports no finding; checking coverage, Python lint and fixture replay next.
mw-test routes Python file arguments to cargo in this project and fails before collection. Run the same focused pytest command directly; strengthen the wheel check to require this environment site-packages and bit-equal scalar dispatch.
Number-form generation, assistant coverage, language coverage, ruff, formatting, cargo fmt/clippy and lint baseline checks pass. Rebuilt the wheel offline; validate installed pyo3 dispatch next.
Installed wheel smoke check passes: pyo3 comes from the new environment and plain thermal_state matches compiled bits. Focused wheel/API and scalar suites are still running.
