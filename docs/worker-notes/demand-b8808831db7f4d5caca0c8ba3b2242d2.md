This attempt fixes the reported Python number-form typing and unused-attribute findings.
I will preserve dispatch behavior, generated wrappers, and public exports.
I will run focused Python tests and lint checks; the full gate is reserved for merge tests.
Reproduced 17 pyright errors. Added explicit type narrowing and removed redundant signature assignment; mw-test misroutes Python paths to Cargo, so focused Python execution needs the Python runner.
Pyright now reports zero errors. Refurb reports no findings. Strict Ruff uncovered existing assertions and a missing generated copyright; corrected without adding lint exceptions.
Strict Python Ruff and formatting pass; targeted pyright has zero errors and public verifytypes is 100%. Language coverage, cargo fmt, and lint baseline checks pass. Focused tests are running with mw-test.run because its CLI chooses Cargo for this project.
Cargo clippy with -D warnings passes. Assistant self-test and descriptions pass. Combined focused test run reached 167 passing cases before the 60-second fixture replay limit; split the existing replay from new number-form tests.
Focused number-form tests pass: 167 in 7.19 seconds. Rebuilt the wheel offline and installed it in the gate environment; checking compiled-backend signatures and package imports next.
Existing fixture replay passes: 6 passed, 1 wheel-only skip in 48.94 seconds. Importer tests pass: 1233 in 15.19 seconds. Wheel probe initially needed its missing working directory; created the gate directory and reran.
Wheel probe confirms installed pyo3 module and identical plain-call bits. Wheel tests had 185 passes and one fallback-copy failure because its C-library environment was missing; reran with the wheel-bundled C library explicitly selected.
Final: installed-wheel focused tests pass (186 passed, 1 fixture replay deselected; source replay already passed). Pyright, strict Python Ruff, formatting, Refurb, focused Vulture, generator freshness, language coverage, assistant checks, Rust fmt/Clippy and lint checks pass. Full gate remains reserved for merge tests as instructed.
