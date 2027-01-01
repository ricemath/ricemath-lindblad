# Worker notes: LINDBLAD-REFACTORY-12-TEMPLATES

Plan:
1. Run `ruff check --config tools/lint/ruff.toml swift/tools/templates.py` to confirm the E501 finding in `swift/tools/templates.py` and inspect `tools/parts.py`, `swift/` scripts/generated files, and `tools/lint/`.
2. Fix the E501 line-length violation in `swift/tools/templates.py` while keeping Swift generator output valid (and regenerating Swift sources if `gen_swift.py --check` compares generated files against `templates.py`).
3. Verify `ruff check`, `python3 -I tools/lint/check_lints.py`, Swift generator checks, and `cargo clippy` pass cleanly, then commit.
- Fixed `E501` in `swift/tools/templates.py` line 126 using a backslash line continuation inside `SUPPORT`, preserving `SUPPORT` byte-for-byte.
- Verified `ruff check --config tools/lint/ruff.toml swift/tools/templates.py`, `ruff format --config tools/lint/ruff.toml --diff swift/tools/templates.py`, `python3 -I tools/gen_swift.py --check`, `python3 -I tools/lint/check_lints.py`, `python3 -I tools/lint/check_lints.py --self-test`, `python3 -I tools/check_fixtures.py`, and `sh tools/lint.sh swift` all pass.
- Running `cargo clippy --workspace --all-targets -- -D warnings` and `mw-test tests/lint_standard.rs` now.
- `cargo clippy --offline --locked -j 2 --workspace --all-targets -- -D warnings` and `cargo test --offline --locked -j 2 --test lint_standard` both passed. Final verification and commit next.
