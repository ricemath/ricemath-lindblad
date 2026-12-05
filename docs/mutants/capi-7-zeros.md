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

Both new tests passed in 0.00 seconds total. Workspace tests and workspace
Clippy with warnings denied passed without new lint exceptions.

Both offline cargo-mutants 27.1.0 sweeps tested all 54 mutants: 35 caught,
17 unviable, one missed (the equivalent `zeros` replacement above) and one
timeout (the non-advancing `text` cursor above). Each exited 3 and took three
minutes; the automatic test timeout was 20 seconds. Both used package
`ricemath-lindblad-capi`, file `capi/src/lib.rs`, `--no-shuffle`, `-j 4` and
output `target/mutants-capi-7`; the repeat also set `CARGO_BUILD_JOBS=2`.

The declared `tools/gate.sh` passed with exit 0 and last line `GATE GREEN`,
including no_std tests, lint checks, cross builds, 855 C smoke checks,
1109 WebAssembly fixture rows, 1180 Python tests and 445 Perl checks.
Commands ran at nice level 10; writable tool caches were kept under
`target/check-cache` using `XDG_CACHE_HOME` and `GOLANGCI_LINT_CACHE`.

Only this report, the new C API test and the required worker notes were
written. Production source, existing tests, dependencies and fixtures were
not changed.

The final gate repeated after the second mutation sweep also exited 0 with
last line `GATE GREEN`.
