Previously missed: 1; killed by this row: 0; equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:259`, `zeros` | Replace the body with `[Default::default(); N]` | `Float` is sealed to `f32` and `f64`, whose `Default` and `Float::ZERO` are both positive `0.0`, so every element has the same bits. |

Test `capi/tests/mutants_19_zeros.rs` checks through the exported functions that
the zero-staged outputs stay positive zero bits; the equivalent mutant passes it.

## Timeout analysis

| Location | Mutation | Loop limit |
|---|---|---|
| `capi/src/lib.rs:79`, `text` | Replace `end -= 1` with `end /= 1` | No limit stops it: division by one leaves a non-boundary cursor unchanged, so the loop never ends if the cut falls inside a UTF-8 character. The inputs of `text` are static ASCII field and reason strings, so no C call reaches the loop; the code is not changed in this row. |
