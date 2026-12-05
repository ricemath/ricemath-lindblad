Mutants not caught before this row: 1; killed by this row: 0; listed as equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:259`, `zeros` | Replace `[T::ZERO; N]` with `[Default::default(); N]` | `Float` is sealed to `f32` and `f64` in `src/float.rs`, and both defaults have the same positive-zero bits as their `Float::ZERO`, so every returned array is identical for every length. |

The existing private test `tests::zeros_match_default_by_bits_for_every_float_type`
checks both permitted types at lengths 0, 1, 3, 16 and 4096. No distinguishing
test exists for this equivalent mutation.

## Timeout analysis

| Location | Mutation | Loop limit |
|---|---|---|
| `capi/src/lib.rs:79`, `text` | Replace `end -= 1` with `end /= 1` | The mutated loop has no iteration limit and division by one leaves a cursor inside a UTF-8 character unchanged forever. |

For `text::<4>("a€")`, the initial cursor is byte 3 inside the euro sign.
The original loop decrements twice to byte 1; generally it terminates after
at most the initial cursor value iterations because byte zero is a character
boundary. The mutation never advances the cursor. The existing private test
`tests::text_truncates_at_utf8_boundaries_and_keeps_the_final_nul` exercises
this input and checks empty buffers, exact capacities and final nul bytes.
Production code is unchanged; this unbounded loop belongs to the mutation.

## C caller checks

Given pure qubit states on either transverse axis, when
`transverse_bloch_staging_f64` or `transverse_bloch_staging_f32` in
`capi/tests/mutants_9_zeros.rs` calls the exported Bloch-vector function,
then output bits match core `qubit::bloch_vector`, the unused output tail
stays untouched, code and kind are zero with name `ok`, and every detail
field is cleared.

Given a NaN diagonal entry in those inputs, when the same tests call the
exported function, then code 257, kind 1 and name `invalid_input` identify
the rho argument, the output stays untouched, the field and reason match
the core error with full nul padding, and absent numeric fields and presence
bits are zero. These checks do not claim to kill the equivalent mutation.
