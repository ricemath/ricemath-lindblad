Mutants not caught before this row: 1; killed by this row: 0; listed as equivalent: 1.

| Location | Mutation | Why it is equal |
|---|---|---|
| capi/src/lib.rs line 259 (`zeros`), col 50 | replace `zeros -> [T; N]` with `[Default::default(); N]` | `T: Float` is only `f32` or `f64`, and `Default::default()` for both is `+0.0`, the same bits as `T::ZERO`; the existing test `zeros_match_default_by_bits_for_every_float_type` in the `#[cfg(test)]` module of `capi/src/lib.rs` checks this. |

## Timeout

capi/src/lib.rs line 79 (`text`), col 42, `-=` to `/=`: in `while !s.is_char_boundary(end) { end -= 1; }` the changed `end /= 1` never changes `end`. The real loop has a limit: `end` falls by 1 each pass, and index 0 is always a char boundary. With the mutant, a text that is cut inside a multi-byte char makes the loop run with no limit. This is a hang only in the mutant; the real code is correct. No code is changed in this row. Location to report: capi/src/lib.rs line 79, in `text`.
