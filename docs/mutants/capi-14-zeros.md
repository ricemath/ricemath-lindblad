Previously not caught: 1; killed by this row: 0; equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:259`, `zeros` | Replace `[T::ZERO; N]` with `[Default::default(); N]` | `Float` is sealed to `f32` and `f64` in `src/float.rs`, and both types have positive-zero defaults with exactly the bits of their `Float::ZERO`, so the arrays are identical for every length. |

The existing private test
`tests::zeros_match_default_by_bits_for_every_float_type` checks both types
at lengths 0, 1, 3, 16 and 4096. No test can distinguish this equivalent mutant.

## Timeout analysis

| Location | Mutation | Loop limit |
|---|---|---|
| `capi/src/lib.rs:79`, `text` | Replace `end -= 1` with `end /= 1` | The mutant has no iteration limit: division by one leaves `end` unchanged whenever truncation splits a UTF-8 character. |

For `text::<4>("a€")`, byte 3 is inside the euro sign, so the mutant loops
forever. The original decrements to byte 1, a character boundary, and stops;
byte zero is always a boundary, so its iterations are bounded by the initial
cursor value. The existing private test
`tests::text_truncates_at_utf8_boundaries_and_keeps_the_final_nul` exercises
this case. No production code is changed.

## C boundary regression checks

Given state lengths zero through four and optional NaN entries at either end,
when `invalid_bloch_staging_f64` and `invalid_bloch_staging_f32` in
`capi/tests/mutants_14_zeros.rs` call the exported Bloch-vector functions with
output capacities zero, two, three and four, then output bits and error text
match the core result. The tests check exact return codes 0, 257 and 769,
kind and terminated kind name, every detail field and presence bit, full
padded text arrays, and preservation of output tails. Dirty initial details
verify that success and failure both replace all previous fields.
These checks do not claim to kill the equivalent replacement.

## Validation

The focused offline, locked C integration test run passed both tests in
0.00 seconds total. Both cargo-mutants 27.1.0 sweeps tested 54 mutants each:
35 caught, 17 unviable, one missed (the equivalent replacement above) and
one timeout (the text loop above), each exiting 3.

Sweeps use offline mode, nice level 10, `CARGO_BUILD_JOBS=2`, package
`ricemath-lindblad-capi`, file `capi/src/lib.rs`, `--no-shuffle` and output
`target/mutants-capi-14`. The worker count is reduced to `-j 2` to respect
the repository CPU limit.

Both full gate runs exited 0 and ended with `GATE GREEN`; the final run
started after the repeat mutation sweep. They included workspace tests,
no_std checks, cross builds, C smoke tests, WebAssembly replay, 1180 Python
tests and 445 Perl checks. No production source, existing test, fixture or
dependency was changed.
