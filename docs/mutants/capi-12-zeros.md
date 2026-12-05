Mutants not caught before this row: 1; killed by this row: 0; listed as equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:259`, `zeros` | Replace `[T::ZERO; N]` with `[Default::default(); N]` | `Float` is sealed to `f32` and `f64`, whose defaults and `Float::ZERO` have the same positive-zero bits, so every array entry is identical for every permitted type and length. |

The existing private test `tests::zeros_match_default_by_bits_for_every_float_type`
checks both permitted types at lengths 0, 1, 3, 16 and 4096.
No test can distinguish the equivalent replacement.

## Timeout analysis

| Location | Mutation | Loop limit |
|---|---|---|
| `capi/src/lib.rs:79`, `text` | Replace `end -= 1` with `end /= 1` | The mutated loop has no iteration limit and division by one leaves a cursor inside a UTF-8 character unchanged forever. |

For `text::<4>("a€")`, the initial cursor is byte 3 inside the euro sign.
The original loop decreases the cursor to byte 1; it terminates in at most
its initial cursor value iterations because byte zero is a character boundary.
The existing private test
`tests::text_truncates_at_utf8_boundaries_and_keeps_the_final_nul` covers this
input, empty buffers, exact capacities and final nul bytes.
Production code is unchanged; the unbounded behavior belongs to the mutation.

## C caller checks

Given a state with signed zeros and output capacities zero through four,
when `bloch_staging_boundaries_f64` and `bloch_staging_boundaries_f32` in
`capi/tests/mutants_12_zeros.rs` call the exported Bloch-vector functions,
then their output bits match core `bloch_vector`, including unused tails.
Given short or null output, when those tests call the exported functions,
then exact codes 769 and 771 identify the output argument, all detail fields
match the core error or null-pointer contract, and outputs stay untouched.
Given every defined kind and an unknown kind with upper position bits,
when `positioned_codes_keep_exact_kind_names` calls the exported helpers,
then exact kinds and nul-terminated names match the C API contract.
These checks do not claim to kill the equivalent mutation.

## Validation

The three new tests passed in 0.00 seconds total. The offline locked workspace
test run passed. Both cargo-mutants 27.1.0 sweeps tested 54 mutants and
reported 35 caught, 17 unviable, one missed (the equivalent `zeros`
replacement above) and one timeout (the non-advancing `text` cursor above).
Both sweeps exited 3, as expected for these reported cases; the first took
six minutes and the repeat took five minutes. Both used package
`ricemath-lindblad-capi`, file `capi/src/lib.rs`, `--no-shuffle`, output
`target/mutants-capi-12`, offline mode and nice level 10. Worker count was
reduced to `-j 2` with `CARGO_BUILD_JOBS=2` to respect the repository CPU limit.
No production source, existing test, fixture or dependency was changed.

The final `tools/gate.sh` run, started after the repeat sweep, exited 0 and
ended with `GATE GREEN`. It included workspace lint and tests, no_std checks,
cross builds, 855 C smoke checks, 1109 WebAssembly fixture rows, 1180 Python
tests and 445 Perl checks. Tool caches were directed under `target/check-cache`.
