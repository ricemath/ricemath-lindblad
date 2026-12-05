Mutants not caught before this row: 1; killed by this row: 0; listed as equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:259`, `zeros` | Replace `[T::ZERO; N]` with `[Default::default(); N]` | The sealed `Float` trait permits only `f32` and `f64`, whose defaults have the same positive-zero bits as `Float::ZERO`, so both expressions produce identical arrays for every length. |

The existing private test `tests::zeros_match_default_by_bits_for_every_float_type`
checks both types at lengths 0, 1, 3, 16 and 4096.
No test can distinguish this equivalent mutant.

## Timeout analysis

| Location | Mutation | Loop limit |
|---|---|---|
| `capi/src/lib.rs:79`, `text` | Replace `end -= 1` with `end /= 1` | The mutated loop has no iteration limit, and division by one leaves a cursor inside a UTF-8 character unchanged forever. |

For example, `text::<4>("a€")` starts at byte 3 inside the euro sign.
The original loop decrements the cursor to byte 1 and terminates; its decreasing
cursor bounds its iterations by the initial cursor value because byte zero
is always a character boundary. The mutant never advances.
The existing private test
`tests::text_truncates_at_utf8_boundaries_and_keeps_the_final_nul`
already exercises this case, split multibyte characters, empty capacities,
exact capacities and the final nul. No production code is changed.

## C caller checks

Given zero, one or two jump operators and rates including negative zero,
when `jump_staging_f64` and `jump_staging_f32` in
`capi/tests/mutants_13_zeros.rs` call the exported functions with output
capacities zero through three, then output and total bits match core
`jump_probabilities`, unused tails remain unchanged, and short outputs
return exactly 2561 with kind 1 and name `invalid_input`.
Given an empty rate list and a null rate pointer, when those tests call C,
then code 1539, kind 3 and name `null_pointer` identify `rates`, and outputs
remain unchanged. Both tests check every detail field, zero presence bits,
and the complete padded field and reason arrays.
Given every defined kind and an unknown kind, when
`all_kind_names_preserve_nul_and_ignore_position_bits` calls the exported
helpers with upper position bits, then exact kinds and terminated names match.
These tests exercise real staging behavior without claiming to kill the
equivalent replacement.

## Validation

The three new tests passed in 0.01 seconds total; focused clippy and the
offline locked workspace test run passed. Both cargo-mutants 27.1.0 sweeps
tested 54 mutants in eight minutes each: 35 caught, 17 unviable, one missed
(the equivalent `zeros` replacement above) and one timeout (the `text` loop
above). Both exited 3, as expected for these reported cases.

Sweeps used package `ricemath-lindblad-capi`, file `capi/src/lib.rs`,
`--no-shuffle`, output `target/mutants-capi-13`, offline mode and nice level 10.
Worker count was reduced to `-j 2` to obey the repository CPU limit; the
repeat also explicitly set `CARGO_BUILD_JOBS=2`. No production source,
existing test, fixture or dependency was changed.

Both full `tools/gate.sh` runs exited 0 and ended with `GATE GREEN`; the
final run started after the repeat mutation sweep completed. They included
workspace lint and tests, no_std checks, cross builds, 855 C smoke checks,
1109 WebAssembly fixture rows, 1180 Python tests and 445 Perl checks.
Tool caches were directed under `target/check-cache`.
