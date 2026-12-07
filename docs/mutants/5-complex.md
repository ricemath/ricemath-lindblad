Mutants not caught before this row: 1; killed by this row: 0; listed as equivalent: 1.

# Mutants in complex

Tests: `tests/mutants_5_complex.rs` (they pin the bits of `Complex::zero`, the fact that makes the
mutant below equivalent).

## Equivalent

| Location | Mutation | Why it is equivalent |
| --- | --- | --- |
| src/complex.rs:75 (`Complex::zero`) | body `Self::real(T::ZERO)` to `Default::default()` | `Float` is sealed to `f32` and `f64`, and the derived `Default` of `Complex` is `(T::default(), T::default())`, which is `+0.0` in both parts, the same bits as `T::ZERO = 0.0` (`src/float.rs`) in both parts of `Self::real(T::ZERO)`. |

## Check

The mutant was the only MISSED line of `cargo mutants -f src/complex.rs`; no test can tell it from
the real code, because no type other than `f32` and `f64` can implement `Float`.

The run with cargo-mutants 27.1.0 tested 93 mutants: 1 missed (the line above), 80 caught, 8
unviable and 4 timeouts. The timeouts (`Complex::abs` body to `Default::default()`, `Complex::scale`
body to `Default::default()`, and `*` to `+` and to `/` in `Complex::scale`) are detected, not missed:
the existing tests do not finish with those mutants, so this row adds no test for them.
