# Release 0.1 publication checklist

This is a dry run. Nothing has been published, tagged, or pushed. The owner chooses the publication date.

## Checks recorded for this dry run

- Run `tools/gate.sh`; it must finish with `GATE GREEN`.
- Confirm `docs/validation-report.json` is current; the gate compares it with `cargo run --example validation_report`.
- Lint exception baseline: 5 total entries (4 in `examples/validation_report.rs`, 1 in `src/float.rs`); the gate checks the baseline.
- Inspect `cargo package --offline --allow-dirty --no-verify --list`; package contents and exclusions are recorded below.

## Owner publication steps

1. Remove `publish = false` from `Cargo.toml` only when ready to publish.
2. Run `cargo publish --dry-run`.
3. Run `cargo package --list` and compare its output with the expected package file list below.
4. Confirm the repository URL in `Cargo.toml` is `https://github.com/ricemath/ricemath-lindblad-rust`.
5. Choose the publication date, add it to the changelog if desired, and create git tag `v0.1.0` for the release commit.
6. Publish only after these checks and the owner's release decision.

## Expected package file list

The dry-run listing was produced by `cargo package --offline --allow-dirty --no-verify --list`. It must include `src/lib.rs`, the licence files (`LICENSE-APACHE` and `LICENSE-MIT`), and `README.md`. It must exclude `tools/oracle/`, fixture files larger than 1 MB, and `.codegraph/`. No `include` or `exclude` key was required by the inspection.

## PLAN.md open points

The remaining seed caveats are recorded under “Not measured or not done in the seed” in `PLAN.md`: the crate accuracy has not been measured there, adaptive fixtures include method error, some RK4 rows lack route X, QuTiP was not compared, a thumb target and MSRV build were not run, no CI workflow was added, and speed was not measured. The owner can decide whether these points affect publication.
