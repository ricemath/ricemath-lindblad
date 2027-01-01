I will inspect the plan, number-form generator, and current module lists first.
Then I will complete missing list metadata and join the generated index if the tool supports it.
I will add the requested regression test and concise user documentation within the allowed paths.
I will run focused number-form and Rust checks; the full gate is explicitly unavailable in this run.
The number form lists and joined index now pass `--check --complete`; a generator sort mismatch was fixed.
The focused Rust number_forms test passes, including the large-integer and missing-function regressions.
Next I am checking formatting, clippy, lint policy, ruff, and the packaged-crate test behavior.
