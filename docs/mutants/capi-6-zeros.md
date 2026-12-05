Previously missed: 1; killed by this row: 0; equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:259`, `zeros` | Replace `[T::ZERO; N]` with `[Default::default(); N]` | `Float` is sealed to `f32` and `f64` in `src/float.rs`, and both types have identical positive-zero bits for `Float::ZERO` and `Default::default()`, so every array entry agrees at every length. |

The existing private test `tests::zeros_match_default_by_bits_for_every_float_type`
checks both types at lengths 0, 1, 3, 16 and 4096. No caller can distinguish the
listed replacement. No test is claimed to kill this equivalent mutant.

## Timeout analysis

| Location | Mutation | Loop limit |
|---|---|---|
| `capi/src/lib.rs:79`, `text` | Replace `end -= 1` with `end /= 1` | No iteration limit exists, and division by one leaves a cursor inside a UTF-8 character unchanged, so this mutation can loop forever. |

For example, `text::<4>("a€")` starts at byte 3, inside the euro sign.
The original loop decrements twice to byte 1; in general it terminates after
at most the initial cursor value because byte zero is always a boundary.
The mutated cursor never advances. Existing private test
`tests::text_truncates_at_utf8_boundaries_and_keeps_the_final_nul` covers this
case, empty buffers, exact capacities and final nul bytes. Production code
is unchanged. The mutation demonstrates no fault in the original loop.

## C caller regression checks

Given a one-dimensional model with no jumps and a normalized ket, when
`empty_jump_staging_f32` or `empty_jump_staging_f64` in
`capi/tests/mutants_6_zeros.rs` calls the exported jump-probability function
with output length zero or one, then total bits match core `jump_probabilities`,
the output tail stays untouched and every error-detail field is cleared.

Given the same model and a null output pointer, when either test calls the
exported function at either length, then code 2563, kind 3 and name
`null_pointer` identify `out`, every absent numeric detail is zero, field and
reason arrays have their complete nul padding, and total remains untouched.

These checks exercise the `zeros` staging caller and the zero-length boundary;
they do not distinguish equivalent positive-zero initializers.

## Validation

The two new tests pass in 0.00 seconds total. Workspace Clippy passes with
warnings denied and no new lint exceptions. Workspace and no_std tests pass.

Both cargo-mutants 27.1.0 sweeps tested all 54 mutants: 35 caught, 17 unviable,
one missed and one timeout (exit 3). The only `MISSED` line is the equivalent
`zeros` replacement above; the only `TIMEOUT` line is the `text` mutation
above. Each sweep took three minutes with a 20-second automatic test timeout.
Both used offline mode, package `ricemath-lindblad-capi`, file `capi/src/lib.rs`,
`--no-shuffle`, `-j 4` and output `target/mutants-capi-6`; the final sweep also
set `CARGO_BUILD_JOBS=2`. Commands ran at nice level 10.

The final `tools/gate.sh` run exited 0 with last line `GATE GREEN` after
both mutation sweeps. It included workspace and no_std tests, all lint
checks, cross builds, 855 C smoke checks, 1109 WebAssembly fixture rows,
1180 Python tests and 445 Perl checks. `XDG_CACHE_HOME` and
`GOLANGCI_LINT_CACHE` pointed under `target/check-cache` because the default
Staticcheck cache was read-only. No gate or production source was changed.

The base comparison contains only the new C test, this report and the
required worker notes; `capi/src/lib.rs` has no changes.
