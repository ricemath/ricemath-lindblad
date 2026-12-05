Previously missed: 1; killed by this row: 0; equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:259`, `zeros` | Replace `[T::ZERO; N]` with `[Default::default(); N]` | `Float` is sealed to `f32` and `f64`, whose defaults and `Float::ZERO` have identical positive-zero bits, so both arrays agree for every length. |

The seal is in `src/float.rs`. Existing unit test
`tests::zeros_match_default_by_bits_for_every_float_type` checks both types
at lengths 0, 1, 3, 16 and 4096. No C caller can distinguish these arrays.

## Timeout analysis

| Location | Mutation | Loop limit |
|---|---|---|
| `capi/src/lib.rs:79`, `text` | Replace `end -= 1` with `end /= 1` | There is no iteration limit, and division by one leaves a cursor inside a UTF-8 character unchanged forever. |

For `text::<4>("a€")`, the initial cursor is byte 3, inside the euro sign.
The original loop reaches byte 1 after two decrements; it terminates within
the initial cursor value because byte zero is always a character boundary.
The mutated loop does not terminate. Existing unit test
`tests::text_truncates_at_utf8_boundaries_and_keeps_the_final_nul` exercises
this input, exact fits, empty buffers and final nul bytes. Production code
is unchanged; the unbounded mutant is reported rather than repaired.

## C caller regression checks

`capi/tests/mutants_5_zeros.rs` checks the real staging buffer used by the
exported Bloch-vector functions in both precisions. These regression checks
do not claim to kill the equivalent initialization mutant.
