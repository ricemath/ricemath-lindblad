Mutants not caught before this row: 10; killed by this row: 0; listed as equivalent: 10.

# Equivalent mutants in float, observe, complex and steady

No test can tell any of these mutants from the real code, so this row adds no test and no
`tests/mutants_8_float_observe.rs`. Line numbers are those of the head of this row.

How this was checked: each reason below comes from reading the code. All 10 changes were also made by
hand, together, and `cargo test --offline` passed. `cargo mutants` was not run for this table.

| Location | Mutation | Reason |
|---|---|---|
| `src/complex.rs:75:9` (`Complex::zero`) | body to `Default::default()` | `Float` is sealed to `f32` and `f64`, and the derived `Default` of `Complex` gives `+0.0` in both parts, the same bits as `Self::real(T::ZERO)`. |
| `src/float.rs:216:36` (`f32_from_f64_bits`) | `\|` to `^` | `sign` can hold only bit 31 and `0x7f80_0000` holds only bits 23 to 30, so the operands share no bit. |
| `src/float.rs:216:50` (`f32_from_f64_bits`) | `\|` to `^` | `payload` is 0 or `0x0040_0000 \| (frac >> 29)` with `frac < 2^52`, so it holds only bits 0 to 22, which the left operand never holds. |
| `src/float.rs:223:27` (`f32_from_f64_bits`) | `\|` to `^` | `frac` is masked with `(1 << 52) - 1`, so it never holds bit 52. |
| `src/float.rs:226:36` (`f32_from_f64_bits`) | `\|` to `^` | `sign` can hold only bit 31 and `0x7f80_0000` holds only bits 23 to 30, so the operands share no bit. |
| `src/float.rs:244:25` (`f32_from_f64_bits`) | `\|` to `^` | `e < 128` gives `base <= 253 << 23` and `q <= 2^24`, so `base + q <= 0x7f80_0000` never holds bit 31, the only bit of `sign`. |
| `src/observe.rs:300:52` (`jacobi`) | `&&` to `\|\|` | The extra passes `k == p` and `k == q` write only the entries `(p,p)`, `(p,q)`, `(q,p)` and `(q,q)`, which no other pass reads and which the four `set` calls after the loop overwrite from values read before it. |
| `src/observe.rs:447:15` (`state_fidelity`) | `+` to `-` | The fold negates `r` (an exact zero stays `+0.0`), `r` enters `r sigma r` twice, and the later folds start at `+0.0`, so the matrix given to `jacobi` has the same bits. |
| `src/observe.rs:469:45` (`state_fidelity`) | `+` to `-` | The fold only changes the sign of `sum`, and the result is `sum * sum`. |
| `src/steady.rs:74:21` (`pivot_row`) | `+` to `*` | `col * 1` adds the pass `row == col`, whose norm is `best`, and the strict `v > best` is false for it (also for NaN). |
