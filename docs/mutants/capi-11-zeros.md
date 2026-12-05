Mutants not caught before this row: 1; killed by this row: 0; listed as equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:259`, `zeros` | Replace `[T::ZERO; N]` with `[Default::default(); N]` | `Float` is sealed to `f32` and `f64` in `src/float.rs`, and both defaults have exactly the positive-zero bits of their `Float::ZERO`, so every returned array is identical for every length. |

The existing private test `tests::zeros_match_default_by_bits_for_every_float_type`
checks both permitted types at lengths 0, 1, 3, 16 and 4096. No test can
distinguish this equivalent mutation.

## Timeout analysis

| Location | Mutation | Loop limit |
|---|---|---|
| `capi/src/lib.rs:79`, `text` | Replace `end -= 1` with `end /= 1` | Division by one leaves a cursor inside a UTF-8 character unchanged, and the mutated loop has no iteration limit. |

For `text::<4>("a€")`, the initial cursor is byte 3 inside the euro sign.
The original loop reaches byte 1 after two decrements; it always terminates
within the initial cursor value iterations because byte zero is a character
boundary. The mutation leaves the cursor at byte 3 forever. The existing
private test `tests::text_truncates_at_utf8_boundaries_and_keeps_the_final_nul`
covers this input, empty buffers, exact capacities and final nul bytes.
Production code is unchanged; no fault was found in the original implementation.

## C caller checks

Given a scalar zero matrix and output capacities zero, one and two, when
`scalar_eigenvalue_staging_f64` and `scalar_eigenvalue_staging_f32` in
`capi/tests/mutants_11_zeros.rs` call the exported eigenvalue functions,
then output bits match core `hermitian_eigenvalues`, unused tails stay
untouched, and every detail field is cleared on success.

Given a short or null output, when those tests call the exported functions,
then the exact code (1025 or 1027), kind (1 or 3) and name (`invalid_input`
or `null_pointer`) identify the output argument; output stays untouched,
field and reason have full nul padding, and absent numeric fields and
presence bits are zero. The short-output field and reason come from the
core error. These tests do not claim to kill the equivalent mutation.

## Validation

The two new tests passed in 0.00 seconds total. All workspace tests passed
with `cargo test --offline --locked --workspace -j 2`.

Both offline cargo-mutants 27.1.0 sweeps tested 54 mutants: 35 caught,
17 unviable, one missed (the equivalent `zeros` replacement above), and one
timeout (the non-advancing `text` cursor above). Both exited 3 and took four
minutes, using the automatic 20-second test timeout. Both used package
`ricemath-lindblad-capi`, file `capi/src/lib.rs`, `--no-shuffle`, `-j 4`,
output `target/mutants-capi-11`, `CARGO_BUILD_JOBS=2` and nice level 10.

The final `tools/gate.sh` run, started after the repeat sweep, exited 0 and
ended with `GATE GREEN`. It included workspace Clippy, no_std checks, cross
builds, 855 C smoke checks, 1109 WebAssembly fixture rows, 1180 Python tests
and 445 Perl checks. Tool caches were directed under `target/check-cache`.

Only this report, the new C API test file and the required worker notes were
added. No production source, existing test, fixture or dependency was changed.
