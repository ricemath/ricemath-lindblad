Mutants not caught before this row: 1; killed by this row: 0; listed as equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs` line 259, `zeros` | replace `zeros -> [T; N]` with `[Default::default(); N]` | `zeros` is only instantiated for `f32` and `f64`, whose `Default` is `0.0`, the same value as `Float::ZERO` (`src/float.rs`), so every returned array is bit-equal. |

## Timeout

| Location | Mutation | Loop limit |
|---|---|---|
| `capi/src/lib.rs` line 79, `text` | `-=` to `/=` in `while !s.is_char_boundary(end) { end -= 1; }` | Real code: `end` falls by 1 per pass and `is_char_boundary(0)` is true, so the loop stops. Mutant: `end /= 1` never changes `end`, so the loop has no limit when `s[end]` is not a char boundary. Every `field` and `reason` string passed to `text` is ASCII, so each index is a boundary and the loop body never runs; no test input can reach the endless case. Location reported to the owner; code not changed. |
