Previously missed: 1; killed by this row: 0; equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:259`, `zeros` | Replace `[T::ZERO; N]` with `[Default::default(); N]` | `Float` is sealed to `f32` and `f64`, whose defaults and `Float::ZERO` (`src/float.rs`) are both positive zero with identical bits, so the arrays agree for every length. |

The existing unit test `tests::zeros_match_default_by_bits_for_every_float_type`
checks both types at lengths 0, 1, 3, 16 and 4096. No test can tell this
mutant from the real code.

## Timeout analysis

| Location | Mutation | Loop limit |
|---|---|---|
| `capi/src/lib.rs:79`, `text` | Replace `end -= 1` with `end /= 1` | No limit stops the mutated loop: dividing by one leaves a cursor inside a UTF-8 character unchanged forever. |

The real loop is bounded by the starting cursor, because byte zero is always
a character boundary. With the mutation, `text::<4>("a€")` starts at byte 3,
inside the euro sign, and never moves. The existing unit test
`tests::text_truncates_at_utf8_boundaries_and_keeps_the_final_nul` reaches
this case, so the run reports a timeout, not a miss. Production code is
unchanged; the unbounded loop is reported here, not repaired.

## Coverage of the error-code helpers

The existing tests in `capi/tests/mutants_1_zeros.rs` check every documented
error kind, numeric code and kind name through the exported functions.
`capi/tests/mutants_3_zeros.rs` checks the null-pointer detail fields.
