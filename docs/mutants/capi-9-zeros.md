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

## Validation

The focused tests passed: two tests, 0.00 seconds total. All workspace tests
passed with `cargo test --offline --locked --workspace -j 2`.

Both offline cargo-mutants 27.1.0 sweeps tested 54 mutants: 35 caught,
17 unviable, one missed (the equivalent `zeros` replacement above), and one
timeout (the non-advancing `text` cursor above). The sweeps exited 3 and took
six and five minutes, respectively, using the automatic 20-second test timeout.
Both used package `ricemath-lindblad-capi`, file `capi/src/lib.rs`,
`--no-shuffle`, `-j 4`, and output `target/mutants-capi-9`, with
`CARGO_BUILD_JOBS=2` and nice level 10.

The declared `tools/gate.sh` exited 0 with its last line `GATE GREEN`,
including workspace Clippy, no_std tests, cross builds, 855 C smoke checks,
1109 WebAssembly fixture rows, 1180 Python tests and 445 Perl checks.
Tool caches were directed to `target/check-cache` for the gate.

Only this report, the new C API test file and the required worker notes were
added. No production source, existing test, fixture or dependency was changed.
No fault in the original implementation was found.
