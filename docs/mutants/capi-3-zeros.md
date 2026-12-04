Previously missed: 1; killed by this row: 0; equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:259`, `zeros` | Replace `[T::ZERO; N]` with `[Default::default(); N]` | `Float` is sealed to `f32` and `f64`, whose defaults and `Float::ZERO` have identical positive-zero bits, so the arrays agree for every length. |

The seal and positive-zero constant are in `src/float.rs`. The existing unit
test `tests::zeros_match_default_by_bits_for_every_float_type` checks both
implementations at lengths 0, 1, 3, 16 and 4096. A distinguishing test cannot
exist for this equivalent mutant.

## Timeout analysis

| Location | Mutation | Loop limit |
|---|---|---|
| `capi/src/lib.rs:79`, `text` | Replace `end -= 1` with `end /= 1` | There is no iteration limit and division by one leaves a cursor inside a UTF-8 character unchanged forever. |

For `text::<4>("a€")`, the cursor starts at byte 3 inside the euro sign.
The original loop reaches byte 1 after two decrements and is bounded by the
initial cursor, since byte zero is always a character boundary. The mutated
loop never advances. Existing unit test
`tests::text_truncates_at_utf8_boundaries_and_keeps_the_final_nul` exercises
this truncation, exact fits, zero capacity and the final nul. Production code
is unchanged; the unbounded mutation is reported rather than repaired.

## C caller regression checks

`capi/tests/mutants_3_zeros.rs` adds `zero_jump_staging_f64` and
`zero_jump_staging_f32`. Given zero jumps or a zero rate at dimension one,
when exact and extended output buffers are passed to the exported jump
probability function, then output and total bits match the core result,
unused tails retain their sentinels and success clears every detail field.
Given zero jumps and a null output pointer, when pointer validation runs,
then the return code is 2563, kind is 3, name is `null_pointer`, detail names
`out` with absent numeric fields zeroed, and total retains its sentinel.
These are C boundary regression checks, not claims to kill the equivalent
zero-initialization mutant. Existing tests in `capi/tests/mutants_1_zeros.rs`
cover every documented error kind and kind name.

## Validation

The initial cargo-mutants 27.1.0 sweep tested 54 mutants in six minutes:
35 caught, 17 unviable, one missed (the equivalent `zeros` replacement) and
one timeout (the non-advancing `text` cursor). It exited 3 for these expected
outcomes. The run used offline mode, package `ricemath-lindblad-capi`, file
`capi/src/lib.rs`, `--no-shuffle`, output `target/mutants-capi-3` and `-j 2`
to obey the repository CPU limit. The timeout was automatically set to
20 seconds. Thus every reported missed mutant has an entry above.

Both new tests pass in 0.00 seconds total, and their focused Clippy check
passes without exceptions.

The final sweep against the new tests reproduced those counts in seven
minutes and exited 3: the only missed mutant is the equivalent replacement
listed above, and the only timeout is the documented text mutation.

The first `tools/gate.sh` run exited 0 with final line `GATE GREEN`, including
workspace and no_std tests, lint checks, cross builds, C smoke checks and
WebAssembly replay of 1109 fixture rows with equal bits. Gate caches use
writable `XDG_CACHE_HOME`, `GOCACHE` and `GOLANGCI_LINT_CACHE` paths under
`target/check-cache`.

The final gate rerun, started after the second mutation sweep, also exited 0
with final line `GATE GREEN`.
