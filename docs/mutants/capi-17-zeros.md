Mutants not caught before this row: 1; killed by this row: 0; listed as equivalent: 1.

# C library mutants: `zeros` and `text` (capi/src/lib.rs)

## Equivalent mutants

| Location | Mutation | Why it is equal |
|---|---|---|
| `capi/src/lib.rs` line 259, `zeros`, col 50 | replace `zeros -> [T; N]` with `[Default::default(); N]` | `Float` is sealed in `src/float.rs` and is implemented only for `f32` and `f64`, whose `Default::default()` is `+0.0` with the same bits as `T::ZERO`, so both bodies return the same array for every permitted type and length. |

The unit test `tests::zeros_match_default_by_bits_for_every_float_type` checks
the bits of both bodies. The new tests `zero_staging_bloch_vector_f64` and
`zero_staging_bloch_vector_f32` in `capi/tests/mutants_17_zeros.rs` call
`rm_lindblad_bloch_vector` (which stages its output in `zeros::<_, 3>()`) with
signed-zero, pure and mixed states at `out_len` 0, 2, 3 and 4. They compare
every output bit (with the untouched tail) with the core `qubit::bloch_vector`
result, and check the return code, the kind, the kind name and the detail
field and reason. These tests exercise the equivalent mutant; they do not kill it.

## Mutants with a test run over 120 seconds

| Location | Mutation | Has the loop a limit? |
|---|---|---|
| `capi/src/lib.rs` line 79, `text`, col 42 | `end -= 1` to `end /= 1` | No. The real loop stops because each pass makes `end` smaller and byte 0 is always a UTF-8 character boundary; with `/= 1` the value of `end` does not change, so a start inside a multi-byte character (for example `text::<2>("é")`, start 1) loops with no limit. |

The real code is correct and is not changed. The unit test
`tests::text_truncates_at_utf8_boundaries_and_keeps_the_final_nul` reaches
this case, so the tool reports the mutant as TIMEOUT.
