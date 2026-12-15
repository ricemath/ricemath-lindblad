Mutants not caught before this row: 10; killed by this row: 0; listed as equivalent: 10.

The list comes from the task text. `cargo mutants` could not run in the work session, so each change was applied by hand to the code, the tests were run, and the change was undone. Lines were found by function and operator. `tests/mutants_9_float_observe.rs` adds two guard tests (the 3 x 3 eigensystem residual and the symmetry of the fidelity), which pass with the real code.

| Location | Mutation | Why it is equal |
| --- | --- | --- |
| `src/complex.rs` `Complex::zero` | body replaced by `Default::default()` | `Complex` derives `Default`, and the `Default` of `f32` and `f64` is `+0.0`, which is `T::ZERO`, so both build the same value. |
| `src/float.rs` `f32_from_f64_bits`, `sign \| 0x7f80_0000 \| payload` (2 mutations) | `\|` to `^` | `sign` is bit 31, `0x7f80_0000` is bits 23 to 30 and `payload` is at most `0x007f_ffff`, so no two have a common bit and `\|` equals `^`. |
| `src/float.rs` `f32_from_f64_bits`, `(1_u64 << 52) \| frac` | `\|` to `^` | `frac` is masked to 52 bits, so it has no common bit with bit 52. |
| `src/float.rs` `f32_from_f64_bits`, `0x0040_0000 \| ...` or `sign \| base + q` | `\|` to `^` | `base + q` is at most `0x7f80_0000` (a carry moves into the exponent, never to bit 31), so it has no common bit with `sign`; the NaN payload case is checked by `tests/mutants_6_float_observe.rs`. |
| `src/float.rs` `f32_from_f64_bits`, final `sign \| base + q` | `\|` to `^` | Same fact: `base + q` never sets bit 31, so `sign` and the sum are disjoint. |
| `src/observe.rs` `jacobi`, `*k != p && *k != q` | `&&` to `\|\|` | The extra `k = p` and `k = q` passes write only the four entries `(p,p)`, `(p,q)`, `(q,p)`, `(q,q)`, and the code sets these four entries again right after the loop. |
| `src/observe.rs` `state_fidelity`, fold that builds the root of `rho` | `+` to `-` | The fold starts at zero, so the result is `-sqrt(rho)`; the next steps use it twice (`r * sigma * r`), and the sign cancels. |
| `src/observe.rs` `state_fidelity`, final fold of the square roots | `+` to `-` | The sum is `-S` instead of `S`, and the code returns `sum * sum`, which is the same for `S` and `-S`. |
| `src/steady.rs` `pivot_row`, `(col + 1)..n` | `+` to `*` | `col * 1` is `col`, so the scan also compares row `col` with itself, and the strict `>` test cannot choose it, so `p` does not change. |
