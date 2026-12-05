Fix the reported Python binding typing and complexity findings.
Preserve the existing public functions, signatures, and numeric behavior.
Run focused Python tests and lint checks, then the declared project gate.
Reproduced both typing errors. Extracted marshalling; retained FUNCTIONS because part 1 tests consume it.
Pyright and Ruff now pass; running all Python tests and Refurb before the project gate.
All 1171 Python tests passed. Fixed the four Refurb suggestions; Pyright and Ruff remain clean.
The full project gate is running with its configured offline, two-job limits.
Gate passed Rust, C, fixture, documentation, and no_std checks; Go staticcheck could not write its default cache outside the workspace.
Retrying the gate with XDG_CACHE_HOME in /tmp; no project or lint configuration changes.
The extracted marshalling helper now uses ctypes element types; targeted test typing and Refurb pass.
Broader Pyright checking reports only the existing partial callable metadata annotations in factory.
The cache redirect resolved Go checks: zero lint issues; race tests, C smoke tests, and WebAssembly replay passed.
Complexipy is not installed here; invoke was split into call orchestration and a separate typed marshalling helper.
Finished: gate exited 0 and ended GATE GREEN; all 1171 Python tests passed, including 666 part 2 tests.
Targeted Pyright, Ruff lint/format, and Refurb passed. FUNCTIONS is used by the part 2 export boundary check; Vulture no longer flags it.
No further code changes remain; Complexipy was unavailable locally, and existing unrelated metadata warnings are unchanged.
