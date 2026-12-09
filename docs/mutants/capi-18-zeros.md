Mutants not caught before this row: 1; killed by this row: 0; listed as equivalent: 1.

# C library mutants: `zeros` and `text` (capi/src/lib.rs)

## Equivalent mutants

| Location | Mutation | Why it is equal |
|---|---|---|
| `capi/src/lib.rs` line 259, `zeros`, col 50 | replace `zeros -> [T; N]` with `[Default::default(); N]` | `Float` is sealed (`src/float.rs` lines 11-13 and 30, `private::Sealed`) and is implemented only for `f32` and `f64`, whose `Default::default()` is `+0.0`, which has the same bits as `T::ZERO = 0.0` (`src/float.rs` line 110, `impl_common!`), so every caller gets the same array in both versions. |

This mutant was applied by hand and the whole `ricemath-lindblad-capi` test
suite passed with it, as the reason above predicts. The new tests
`zero_staging_eigensystem_f64` and `zero_staging_eigensystem_f32` in
`capi/tests/mutants_18_zeros.rs` call `rm_lindblad_hermitian_eigensystem`,
which stages its `values` output in `zeros::<_, 16>()`. They use zero,
signed-zero and diagonal 2x2 matrices with `values_len` 0, 1, 2 and 3. They
compare every value and vector bit, including the untouched tail, with the core
`observe::hermitian_eigensystem` result. They also check the return code, the
kind, the kind name and the detail field and reason. These tests run the
equivalent mutant, but they cannot kill it.

## Mutants with a test run over 120 seconds

| Location | Mutation | Has the loop a limit? |
|---|---|---|
| `capi/src/lib.rs` line 79, `text`, col 42 | `end -= 1` to `end /= 1` | No. With `/= 1` the value of `end` does not change, so `while !s.is_char_boundary(end)` never stops when `end` is inside a multi-byte UTF-8 character. In the real code `end` goes down by 1 on each pass, and `str::is_char_boundary(0)` is always true, so the loop stops after at most 3 passes. The test `text_truncates_at_utf8_boundaries_and_keeps_the_final_nul` in the `#[cfg(test)]` module enters this loop, so the mutant hangs that test. cargo-mutants reports this as TIMEOUT, which counts as caught. The real code is correct and is not changed in this row. |
