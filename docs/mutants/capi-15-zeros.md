Mutants not caught before this row: 1; killed by this row: 0; equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:259`, `zeros` | Replace `[T::ZERO; N]` with `[Default::default(); N]` | `Float` is sealed to `f32` and `f64` in `src/float.rs`, whose `ZERO` constants and `Default` values have the same positive-zero bits, so both expressions return identical arrays for every permitted type and length. |

The existing unit test `tests::zeros_match_default_by_bits_for_every_float_type`
checks both types at lengths 0, 1, 3, 16 and 4096. The new tests
`zero_eigenvalue_staging_f64` and `zero_eigenvalue_staging_f32` in
`capi/tests/mutants_15_zeros.rs` compare exported eigenvalue results with the
core function for signed-zero matrices at dimensions 1, 2 and 16, with short,
exact and oversized output capacities. They check every output bit (including
the unused tail), full return codes, kinds, names and all error-detail fields.
These tests exercise the equivalent replacement without claiming to kill it.

The listed timeout is `capi/src/lib.rs:79`, `text`, replacing `end -= 1`
with `end /= 1`. The original loop terminates because each iteration reduces
`end`, and byte zero is always a UTF-8 character boundary. The mutation leaves
`end` unchanged and has no iteration limit: `text::<2>("é")` starts at byte 1,
which is not a boundary, and loops forever. The existing unit test
`tests::text_truncates_at_utf8_boundaries_and_keeps_the_final_nul` reaches this
case. The production code is unchanged.

Validation uses cargo-mutants 27.1.0 with `CARGO_NET_OFFLINE=true`, package
`ricemath-lindblad-capi`, file `capi/src/lib.rs`, `--no-shuffle` and output
`target/mutants-capi-15`. Runs use `nice -n 10` and `-j 2` to obey the
repository CPU limit. The initial sweep tested 54 mutants: 35 caught,
17 unviable, the one equivalent `zeros` survivor and the one `text` timeout.
The final sweep against the new tests returned the same counts and locations:
54 tested, 35 caught, 17 unviable, one equivalent survivor and one timeout.
The two new tests passed in 0.00 seconds total; workspace and no_std tests
passed in the project gate. The final `tools/gate.sh` run exited zero with
`GATE GREEN`, using writable `XDG_CACHE_HOME` and `GOLANGCI_LINT_CACHE`
directories under `target/`.
