# LINDBLAD-MATRIX-EXPONENTIAL

Implement `complex_expm` and `expm_into` in `src/expm.rs` by the module doc: scale `t A` until the 1-norm is at most 1/2, Taylor degree 16 (f64) or 8 (f32), then square. Prove it with `tests/expm.rs` (fixture replay plus route P) and set `spec/expm.yaml` to `implemented`. No other files. Tolerances were measured for that operation order, so the products stay `k` ascending and the norm is `|re| + |im|`.

- Read AGENTS.md, PLAN.md, the expm stub, the spec, the generator tests and the float mirror of `expm`.
- Wrote `tests/expm.rs` (replay 22/6/16 and route P) and `src/expm.rs` (scaling and squaring, Taylor 16/8). Next: `cargo test --offline --test expm`.
- `cargo test --offline --test expm` passed (11 tests, replay f64 and f32 included). Next: clippy, then the gate.
- 2026-12-01T09:17:49Z launcher: no commit for 60 s; 870 s elapsed. Files changed so far: docs/worker-notes/demand-93d2ae7cdf8e45f8b100e15a2ccdb31c.md, spec/expm.yaml, src/expm.rs, tests/expm.rs.
- 2026-12-01T09:18:49Z launcher: no commit for 60 s; 930 s elapsed. Files changed so far: docs/worker-notes/demand-93d2ae7cdf8e45f8b100e15a2ccdb31c.md, spec/expm.yaml, src/expm.rs, tests/expm.rs.
