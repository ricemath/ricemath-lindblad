Not caught before this row: 10. Killed by this row: 0. Listed as equivalent: 10.

# Equivalent mutants: src/float.rs, src/observe.rs, src/complex.rs, src/steady.rs

The run of `cargo mutants` (27.1.0) on these four files reported 10 MISSED mutants. No test can tell
any of them from the real code, for the reason given in each row. Lines are those of the head of this row.
The run on the four files gave 6 MISSED in src/float.rs and src/complex.rs (285 caught, 0 timeout, 17
unviable) before it reached its time limit; a second run with `--re` on the observe.rs and steady.rs lines
gave the other 4 MISSED (19 caught). No mutant in this table shows a fault in the real code.

| Location | Mutation | Why it is equivalent |
|---|---|---|
| src/complex.rs:75:9 (`Complex::zero`) | replace the body with `Default::default()` | `Complex` derives `Default`, and `Float` is implemented only for `f32` and `f64`, whose `Default` is `+0.0`; so both give `re = +0.0, im = +0.0` with the same bits. |
| src/float.rs:216:36 (`f32_from_f64_bits`) | `sign \| 0x7f80_0000` to `^` | `sign` holds only bit 31 and `0x7f80_0000` holds only bits 23 to 30, so the fields share no bit and `\|` equals `^`. |
| src/float.rs:216:50 (`f32_from_f64_bits`) | `... \| payload` to `^` | `payload` is 0 or `0x0040_0000 \| (frac >> 29)` with `frac < 2^52`, so it holds only bits 0 to 22, which neither `sign` nor `0x7f80_0000` holds. |
| src/float.rs:223:27 (`f32_from_f64_bits`) | `(1 << 52) \| frac` to `^` | `frac` is masked with `(1 << 52) - 1`, so bit 52 is never set in `frac` and `\|` equals `^`. |
| src/float.rs:226:36 (`f32_from_f64_bits`) | `sign \| 0x7f80_0000` to `^` | As for line 216 col 36: bit 31 and bits 23 to 30 are disjoint. |
| src/float.rs:244:25 (`f32_from_f64_bits`) | `sign \| u32(base + q)` to `^` | `e < 128` gives `base <= 253 << 23` and `q <= 2^24`, so `base + q <= 0x7f80_0000` never sets bit 31, the only bit of `sign`. |
| src/observe.rs:300:52 (`jacobi`) | `*k != p && *k != q` to `\|\|` | With `p < q` the mutated filter also runs `k = p` and `k = q`, which write only the four entries `(p,p)`, `(p,q)`, `(q,p)`, `(q,q)`; lines 311 to 314 then overwrite all four from `app`, `aqq`, `t` and `b`, which were read before the loop, and no other row reads them in between. |
| src/observe.rs:447:15 (`state_fidelity`) | `s + (v_ik conj(v_jk)) sqrt(l_k)` to `s - ...` | The fold starts at zero, so the mutant makes `r = -sqrt(rho)` exactly (IEEE negation is exact and rounding is sign-symmetric), and the next two products form `(-r) sigma (-r) = r sigma r` with the same bits. |
| src/observe.rs:469:45 (`state_fidelity`) | `s + sqrt(max(a_ii, 0))` to `s - ...` | The fold starts at zero, so the mutant gives `sum` with the opposite sign and the same magnitude, and the result is `f = sum * sum`, which is the same. |
| src/steady.rs:74:21 (`pivot_row`) | `(col + 1)..n` to `(col * 1)..n` | The extra first row is `col` itself, whose norm equals `best`, and the strict `v > best` is false for it (also for NaN), so `p` and `best` stay the same. |
