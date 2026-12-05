Previously missed: 1; killed by this row: 0; equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:259`, `zeros` | Replace `[T::ZERO; N]` with `[Default::default(); N]` | `Float` is sealed to `f32` and `f64` in `src/float.rs`, whose defaults and `Float::ZERO` have identical positive-zero bits, so every array entry agrees at every length. |

The existing private test `tests::zeros_match_default_by_bits_for_every_float_type`
checks both types at lengths 0, 1, 3, 16 and 4096. No test can distinguish
this equivalent replacement for the permitted types.

## Timeout analysis

| Location | Mutation | Loop limit |
|---|---|---|
| `capi/src/lib.rs:79`, `text` | Replace `end -= 1` with `end /= 1` | The mutated loop has no iteration limit and dividing by one leaves a cursor inside a UTF-8 character unchanged forever. |

For `text::<4>("a€")`, the initial cursor is byte 3 inside the euro sign.
The original loop decrements twice to byte 1 and terminates; in general,
zero is a character boundary, so at most the initial cursor value iterations
are needed. The mutation never advances the cursor. The existing private
`tests::text_truncates_at_utf8_boundaries_and_keeps_the_final_nul` exercises
this input, empty buffers, exact capacities and final nul bytes. This finding
is confined to the mutation; no fault in the original implementation was found.

## C caller checks

Given zero matrices at dimensions 1 and 16, when `zero_eigensystem_f64` or
`zero_eigensystem_f32` in `capi/tests/mutants_7_zeros.rs` calls the exported
eigensystem function with exact or extended value capacity, then both eigenvalue
and eigenvector bits agree with core `hermitian_eigensystem`, tails stay untouched,
and every error-detail field is cleared.

Given zero value capacity, when either test calls the function, then code 1537,
kind 1 and name `invalid_input` identify the values argument, both outputs stay
untouched, the core field and reason agree including complete nul padding, and
all absent numeric detail fields and presence bits are zero. These regression
checks do not claim to kill the equivalent initializer replacement.

## Validation

Validation results will be recorded after the required checks finish.
