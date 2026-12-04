Mutants not caught before this row: 18 lines (20 single mutations); killed by this row: 9 mutations (checked by hand-applied changes, cargo-mutants was not run); listed as equivalent: 11 mutations.

## Killed (9)

| Location | Mutation | Test |
|---|---|---|
| src/observe.rs 250 `jacobi` | `*` to `+`; `*` to `/` | `scale_uses_every_entry` |
| src/observe.rs 262 `jacobi` | `*` to `/` | `off_diagonal_at_the_tolerance_is_converged` |
| src/observe.rs 287 `jacobi` | `<` to `<=` | `equal_diagonal_gives_the_positive_first_vector` |
| src/observe.rs 407 `hermitian_eigensystem` | `<` to `<=` | `equal_eigenvalues_keep_their_vectors` |
| src/propagate.rs 190 `correlation_series` (4 mutations) | `*` to `/`, `+` to `-` | `correlation_series_work_boundary` |
| src/qubit.rs 243 `qubit_thermal_relaxation` | `||` to `&&` at col 73 | `thermal_relaxation_rejects_overflowing_coherence_alone` |

## Equivalent (11)

| Location | Mutation | Reason |
|---|---|---|
| src/complex.rs 75 `zero` | body to `Default::default()` | For `f32` and `f64`, `Default` gives `+0.0`, the same bits as `T::ZERO`. |
| src/observe.rs 300 `jacobi` | `&&` to `||` | For `k` equal to `p` or `q` the loop writes only the entries (p,p), (p,q), (q,p), (q,q), and the code overwrites all four right after the loop. |
| src/observe.rs 438 `state_fidelity` | `*` to `/` | A work slice shorter than `4*n` leaves `a` shorter than `n`, and `hermitian_eigensystem` then returns the same `InvalidInput` for `work`. |
| src/observe.rs 447 `state_fidelity` | `+` to `-` | The fold starts at zero, so the result is exactly `-r`; `r` is used twice in the product `r sigma r`, and the two signs cancel bit for bit. |
| src/observe.rs 469 `state_fidelity` | `+` to `-` | The sum is exactly the negative of the real sum, and `f = sum * sum` has the same bits. |
| src/propagate.rs 126 `evolve_exact` | `*` to `/` | A work slice shorter than `4*size` leaves the scratch shorter than `3*size`, and `propagator` returns the same `InvalidInput` for `work`. |
| src/qubit.rs 243 `qubit_thermal_relaxation` | `||` to `&&` at col 49 | `ground` and `excited` use the same `trace`; both are non-finite together (trace overflow), so a test cannot make only one of them non-finite. |
| src/steady.rs 74 `pivot_row` | `+` to `*` | `col * 1` is `col`; the extra row `col` has a norm equal to `best`, and the comparison is strict, so it never changes `p`. |
