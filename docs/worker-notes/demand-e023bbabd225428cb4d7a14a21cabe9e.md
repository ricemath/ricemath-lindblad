# Worker notes: LINDBLAD-REFACTORY-12-TEMPLATES

Plan:
1. Run `ruff check --config tools/lint/ruff.toml swift/tools/templates.py` to confirm the E501 finding in `swift/tools/templates.py` and inspect `tools/parts.py`, `swift/` scripts/generated files, and `tools/lint/`.
2. Fix the E501 line-length violation in `swift/tools/templates.py` while keeping Swift generator output valid (and regenerating Swift sources if `gen_swift.py --check` compares generated files against `templates.py`).
3. Verify `ruff check`, `python3 -I tools/lint/check_lints.py`, Swift generator checks, and `cargo clippy` pass cleanly, then commit.
