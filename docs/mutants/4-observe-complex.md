Mutants not caught before this row: 8; killed by this row: 3; listed as equivalent: 5.

# Mutants in observe, complex, propagate, qubit and steady

Tests: `tests/mutants_4_observe_complex.rs`.

## Killed

| Location | Mutation | Test |
| --- | --- | --- |
| src/observe.rs:438 (`state_fidelity`) | `4 * n` to `4 / n` | `fidelity_rejects_short_work_for_two_levels` (short work gives an error that names `work`, not a panic) |
| src/propagate.rs:126 (`evolve_exact`) | `4 * size` to `4 / size` | `exact_evolution_rejects_short_work_for_two_levels` (same check for dim 2) |
| src/qubit.rs:243 (`qubit_thermal_relaxation`) | second `\|\|` to `&&` | `thermal_relaxation_never_returns_a_non_finite_ground_population` (`rho0 = diag(MAX, 0)`, `nbar = 0`: the ground population overflows while the excited one stays 0, so the real code fails and the mutant returns `Ok` with `inf`) |

## Equivalent

| Location | Mutation | Why it is equivalent |
| --- | --- | --- |
| src/complex.rs:75 (`Complex::zero`) | body to `Default::default()` | `Complex` derives `Default`, so the default value is `(T::default(), T::default())`, which is `+0.0` in both parts, the same bits as `Self::real(T::ZERO)`. |
| src/observe.rs:300 (`jacobi`) | `*k != p && *k != q` to `\|\|` | With `\|\|` the loop also runs for `k = p` and `k = q`, but those passes write only the four entries of the `(p, q)` block, which the four `set` calls after the loop overwrite from `app`, `aqq` and `t * b` read before the loop. |
| src/observe.rs:447 (`state_fidelity`) | `s + (...)` to `s - (...)` | The mutant builds `-sqrt(rho)` exactly (round to nearest is symmetric), and the matrix `sqrt(rho) sigma sqrt(rho)` uses that factor twice, so the sign cancels in every product. |
| src/observe.rs:469 (`state_fidelity`) | `s + sqrt(...)` to `s - sqrt(...)` | The sum becomes its exact negation, and the result is `sum * sum`, which has the same bits for `x` and `-x`. |
| src/steady.rs:74 (`pivot_row`) | `col + 1` to `col * 1` | The extra first pass compares the entry at `col` with itself, and the strict `v > best` is false for equal values (and for NaN), so `p` and `best` do not change. |

## Check

The five equivalent mutants were applied together by hand and `cargo test --offline` passed; each of the
three killed mutants made its test fail (a panic or an `Ok` with a non-finite entry).
