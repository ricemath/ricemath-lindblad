Counts: 10 mutants not caught before this row, 0 killed by this row, 10 listed as equivalent.

| Location | Mutation | Reason |
|---|---|---|
| src/complex.rs `Complex::zero` | body replaced by `Default::default()` | `Complex` derives `Default`, which gives `re` and `im` both `0`, the same value as `real(T::ZERO)`. |
| src/float.rs line 292 `f32_from_f64_bits` (both `\|`) | `\|` to `^` | `sign` is bit 31, `0x7f80_0000` is bits 23 to 30 and `payload` is at most bit 22, so no two operands share a bit. |
| src/float.rs line 299 | `\|` to `^` | `1 << 52` is bit 52 and `frac` is masked to bits 0 to 51, so the operands share no bit. |
| src/float.rs line 302 | `\|` to `^` | `sign` is bit 31 and `0x7f80_0000` has bit 31 clear, so the operands share no bit. |
| src/float.rs line 320 | `\|` to `^` | `base + q` is at most `0x7f80_0000`, so bit 31 is clear and does not meet `sign`. |
| src/observe.rs line 328 `jacobi` | `&&` to `\|\|` | The filter then admits `k == p` and `k == q`, but those passes write only the entries (p,p), (p,q), (q,p) and (q,q), which are overwritten after the loop, and no other row reads them. |
| src/observe.rs line 520 `state_fidelity` | `+` to `-` | The fold then gives `-sqrt(rho)`; `temp` and `a` use `r` twice, so the two signs cancel and `a` is unchanged. |
| src/observe.rs line 542 `state_fidelity` | `+` to `-` | The fold then gives `-sum`, and the result is `sum * sum`, which has the same bits. |
| src/steady.rs line 74 `pivot_row` | `col + 1` to `col * 1` | The loop then also compares row `col` with itself; the test is strict `>`, so a tie never replaces `best`. |
