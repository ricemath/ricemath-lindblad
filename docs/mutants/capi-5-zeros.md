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

Given states constructed by core `bloch_state` at z = -1, 0 and 1, when
`bloch_zero_staging_f32` or `bloch_zero_staging_f64` calls the corresponding
C function with three or four output entries, then every output bit matches
core `bloch_vector`, the unused tail retains its sentinel and all detail
fields are zero. Given lengths zero through two, when the call fails, then
code 769, kind 1 and name `invalid_input` agree, detail field and reason match
the core error, absent numeric fields are zero and outputs remain untouched.

Given every documented kind and an unknown kind, when
`every_kind_preserves_its_exact_name_with_position_bits` calls both exported
helpers with different upper bits, then each exact low byte and nul-terminated
name agrees with the C contract.

## Validation

The three new tests pass in 0.00 seconds total. Their focused Clippy check
passes with warnings denied and no lint exceptions.

The initial cargo-mutants 27.1.0 run tested 54 mutants in three minutes:
35 caught, 17 unviable, one missed (the equivalent `zeros` replacement above)
and one timeout (the non-advancing `text` cursor above). It exited 3 for
these expected outcomes. The command used offline mode, package
`ricemath-lindblad-capi`, file `capi/src/lib.rs`, `--no-shuffle`, `-j 4` and
output `target/mutants-capi-5`, with build jobs limited to two and nice level
10. The tool selected a 20-second per-mutant test timeout.

The final sweep, including the new tests, tested all 54 mutants in four
minutes and reproduced the same counts, exiting 3. Its only `MISSED` line
is the equivalent `zeros` replacement listed above; its only `TIMEOUT`
line is the documented `text` mutation.

The first full `tools/gate.sh` run exited 0 with final line `GATE GREEN`.
It included workspace and no_std tests, lint checks, cross builds, 855 C
smoke checks, WebAssembly replay of 1109 fixture rows with equal bits,
1177 Python tests and 11 Perl checks. Gate caches use writable paths under
`target/check-cache`.

The final gate rerun, started after the final mutation sweep, also exited 0
with final line `GATE GREEN`.
