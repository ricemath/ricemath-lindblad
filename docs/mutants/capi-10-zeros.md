Mutants not caught before this row: 1; killed by this row: 0; listed as equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:259`, `zeros` | Replace `[T::ZERO; N]` with `[Default::default(); N]` | `Float` is sealed to `f32` and `f64` in `src/float.rs`, and each type's default has exactly the positive-zero bits of its `Float::ZERO`, making both arrays identical at every length. |

The existing private test `tests::zeros_match_default_by_bits_for_every_float_type`
checks both permitted types at lengths 0, 1, 3, 16 and 4096. No test can
distinguish this equivalent mutation.

## Timeout analysis

| Location | Mutation | Loop limit |
|---|---|---|
| `capi/src/lib.rs:79`, `text` | Replace `end -= 1` with `end /= 1` | Division by one leaves a cursor inside a UTF-8 character unchanged, so the mutated loop has no terminating iteration limit. |

For `text::<4>("a€")`, byte 3 splits the euro sign. The original loop
reaches byte 1 after two decrements; generally it stops within the initial
cursor value iterations because byte zero is always a character boundary.
The mutated cursor stays at byte 3 forever. The existing private test
`tests::text_truncates_at_utf8_boundaries_and_keeps_the_final_nul` covers this
input, empty buffers, exact capacities and the final nul. Production code
is unchanged; no fault was found in the original implementation.

## C caller checks

Given zero or one jump and output capacities zero, one and two, when
`jump_staging_boundaries_f64` and `jump_staging_boundaries_f32` in
`capi/tests/mutants_10_zeros.rs` call the exported jump-probability functions,
then output and total bits match the core result, unused output tails stay
untouched, and error detail fields match the core error with full nul padding.
The tests check code 0, kind 0 and name `ok` on success, and code 2561,
kind 1 and name `invalid_input` on a short output, with zero numeric fields
and presence bits. These boundary checks do not kill the equivalent mutant.

## Validation

Both new tests passed in 0.00 seconds total. All workspace tests passed with
`cargo test --offline --locked --workspace -j 2`.

Both offline cargo-mutants 27.1.0 sweeps tested 54 mutants: 35 caught,
17 unviable, one missed (the equivalent `zeros` replacement above), and one
timeout (the non-advancing `text` cursor above). They exited 3 and took six
and five minutes, respectively, with the automatic 20-second test timeout.
Both used package `ricemath-lindblad-capi`, file `capi/src/lib.rs`,
`--no-shuffle`, `-j 4`, and output `target/mutants-capi-10`, with
`CARGO_NET_OFFLINE=true`, `CARGO_BUILD_JOBS=2` and nice level 10.

The declared `tools/gate.sh` exited 0 and ended with `GATE GREEN`, including
workspace Clippy, no_std checks, cross builds, 855 C smoke checks,
1109 WebAssembly fixture rows, 1180 Python tests and 445 Perl checks.
Tool caches were directed under `target/check-cache`.

Only this report, the new C API test file and the required worker notes were
added. No production source, existing test, fixture or dependency was changed.
