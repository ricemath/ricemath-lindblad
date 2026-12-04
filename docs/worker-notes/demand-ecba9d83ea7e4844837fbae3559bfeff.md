Fix the reported Python binding typing and complexity findings.
Preserve the existing public functions, signatures, and numeric behavior.
Run focused Python tests and lint checks, then the declared project gate.
Reproduced both typing errors. Extracted marshalling; retained FUNCTIONS because part 1 tests consume it.
Pyright and Ruff now pass; running all Python tests and Refurb before the project gate.
