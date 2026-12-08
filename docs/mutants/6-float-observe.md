Mutants not caught before this row: 11; killed by this row: 1; listed as equivalent: 10.

# Mutants in float, observe, complex and steady

Tests: `tests/mutants_6_float_observe.rs`. Production code is unchanged. A cargo-mutants 27.1.0 run restricted (`--re`) to the 11 listed locations, with the new tests, reports `214:46` as caught and the 10 mutants below as missed.

## Killed (1)

| Location | Mutation | Test |
|---|---|---|
| `src/float.rs:214:46` (`f32_from_f64_bits`) | `>>` to `<<` | `nan_payload_keeps_top_fraction_bits`: with `<<` the payload overflows `u32`, `try_from` gives 0, and the f32 NaN loses its payload bits. |

## Equivalent (10)

| Location | Mutation | Reason |
|---|---|---|
| `src/complex.rs:75:9` (`Complex::zero`) | body to `Default::default()` | `Complex` derives `Default`, so the result is `{ re: T::default(), im: T::default() }`, and `f32::default()` and `f64::default()` are `+0.0`, the same bits as `T::ZERO` that `Self::real(T::ZERO)` writes in both parts. |
| `src/float.rs:216:36` (`f32_from_f64_bits`) | `\|` to `^` | `sign` has only bit 31 set and `0x7f80_0000` has only bits 23 to 30, so the two operands share no bit and XOR equals OR. |
| `src/float.rs:216:50` (`f32_from_f64_bits`) | `\|` to `^` | `payload` is `0` or `0x0040_0000 \| (frac >> 29)` with `frac < 2^52`, so it fits in bits 0 to 22 and shares no bit with `sign \| 0x7f80_0000`. |
| `src/float.rs:223:27` (`f32_from_f64_bits`) | `\|` to `^` | `frac` is masked by `(1 << 52) - 1`, so it has no bit 52 and shares no bit with `1_u64 << 52`. |
| `src/float.rs:226:36` (`f32_from_f64_bits`) | `\|` to `^` | `sign` is bit 31 only and `0x7f80_0000` is bits 23 to 30, so the operands share no bit. |
| `src/float.rs:244:25` (`f32_from_f64_bits`) | `\|` to `^` | `base` is at most `253 << 23` and `q` at most `2^24`, so `base + q` is at most `0x7f80_0000 < 2^31` and shares no bit with `sign` (bit 31 only). |
| `src/observe.rs:300:52` (`jacobi`) | `&&` to `\|\|` | With `\|\|` the loop also runs for `k == p` and `k == q`, but those passes write only the entries `(p,p)`, `(p,q)`, `(q,p)` and `(q,q)`, which no other `k` reads and which lines 311 to 314 overwrite from `app`, `aqq` and `b`, all read before the loop. |
| `src/observe.rs:447:15` (`state_fidelity`) | `+` to `-` | The fold starts at zero, so `-` gives exactly `-sqrt(rho)` (negation is exact), and `r` enters the product `r sigma r` twice, so the sign cancels and the matrix passed to `jacobi` is the same. |
| `src/observe.rs:469:45` (`state_fidelity`) | `+` to `-` | The fold starts at zero, so `-` gives exactly the negated sum, and the result is `sum * sum`, which has the same bits for `sum` and `-sum`. |
| `src/steady.rs:74:21` (`pivot_row`) | `+` to `*` | `col * 1` makes the loop also visit `row == col`, whose norm is `best`, and the strict test `v > best` is false for it, so `p` and `best` do not change. |
