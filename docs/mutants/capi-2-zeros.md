Previously missed: 1; killed by this row: 0; equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:259`, `zeros` | Replace `[T::ZERO; N]` with `[Default::default(); N]` | `Float` is sealed to `f32` and `f64`, whose defaults and `Float::ZERO` have identical positive-zero bits, so both array constructions agree for every permitted type and length. |

The seal and float implementation macro are in `src/float.rs`; an external
implementation cannot supply a different default. The existing unit test
`tests::zeros_match_default_by_bits_for_every_float_type` checks both types
at lengths 0, 1, 3, 16 and 4096. No test can distinguish this equivalent mutant.

## Timeout analysis

| Location | Mutation | Loop limit |
|---|---|---|
| `capi/src/lib.rs:79`, `text` | Replace `end -= 1` with `end /= 1` | The mutated loop has no iteration limit and division by one leaves a cursor inside a UTF-8 character unchanged forever. |

For `text::<4>("a€")`, the cursor starts at byte 3 inside the euro sign.
The real code reaches byte 1 after two decrements; the mutant never advances.
The original loop is bounded by the initial cursor because byte zero is always
a character boundary. The existing unit test
`tests::text_truncates_at_utf8_boundaries_and_keeps_the_final_nul` exercises
this case, exact fits, empty and short capacities, and UTF-8 truncation.
Production code is unchanged; this row reports the unbounded mutant only.

## C caller regression checks

In `capi/tests/mutants_2_zeros.rs`, `eigenvalue_staging_f64` and
`eigenvalue_staging_f32` check the exported eigenvalue functions, another caller
of `zeros`, at dimensions 1 and 16. Given a diagonal matrix containing negative
zero, when exact and extended output buffers are supplied, then all output bits
match the core result, tails retain their sentinels, and every success detail
field is cleared. Given a zero-length output, when validation fails, then the
exact packed code, kind, kind name, detail text and absent numeric fields agree
with the core error and all output sentinels remain intact.

The earlier `capi/tests/mutants_1_zeros.rs` already checks every documented
kind name and unknown kinds with several upper position bits; those tests and
the existing private zero and text checks remain unchanged.

## Validation

The initial full cargo-mutants 27.1.0 run tested 54 mutants: 35 caught,
17 unviable, one missed (`zeros`, the equivalent replacement above) and one
timeout (`text`, the non-advancing cursor above). It exited 3 for those two
reported outcomes. The run used `CARGO_NET_OFFLINE=true`, package
`ricemath-lindblad-capi`, file `capi/src/lib.rs`, `--no-shuffle` and output
`target/mutants-capi-2`, with `-j 2` to obey the repository CPU limit.

Both new tests pass in 0.00 seconds total, and the focused Clippy check passes
without lint exceptions.

The final full mutation run against the new tests reproduced the same counts
and exited 3: 35 caught, 17 unviable, the equivalent `zeros` survivor and the
`text` timeout. The timeout was capped at the automatically selected 20-second
test limit. Thus every reported missed mutant is listed above.

`tools/gate.sh` exited 0 with final line `GATE GREEN`, including workspace and
no_std tests, lint checks, cross builds, C smoke checks and WebAssembly replay.
The invocation used writable `XDG_CACHE_HOME`, `GOCACHE` and
`GOLANGCI_LINT_CACHE` directories under `target/check-cache`.
