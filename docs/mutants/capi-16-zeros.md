Not caught before this row: 1; killed by this row: 0; listed as equivalent: 1.

# C library mutants: `zeros` and `text` (capi/src/lib.rs)

## Equivalent mutants

| Location | Mutation | Why it is equal |
|---|---|---|
| `capi/src/lib.rs` line 259, `zeros`, col 50 | replace `zeros -> [T; N]` with `[Default::default(); N]` | `Float` is sealed (`src/float.rs`, `private::Sealed`) and is implemented only for `f32` and `f64`, whose `Default::default()` is `+0.0`, which has the same bits as `T::ZERO = 0.0` (`src/float.rs`, `impl_common!`), so `rload` makes the same buffer in both versions. |

## Mutants with a test run over 120 seconds

| Location | Mutation | Has the loop a limit? |
|---|---|---|
| `capi/src/lib.rs` line 79, `text`, col 42 | `end -= 1` to `end /= 1` | No. With `/=` the value of `end` does not change, so `while !s.is_char_boundary(end)` never stops when `end` is not on a UTF-8 boundary. In the real code `end` goes down by 1 each pass and `str::is_char_boundary(0)` is always true, so the loop stops after at most 3 passes. The existing test `text_truncates_at_utf8_boundaries_and_keeps_the_final_nul` in the `#[cfg(test)]` module calls `text::<3>("aé")`, which enters this loop, so the mutant hangs that test; cargo-mutants reports it as TIMEOUT, which counts as caught. The code is not changed in this row. |
