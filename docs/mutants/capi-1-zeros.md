Previously missed: 1; killed by this row: 0; equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:259`, `zeros` | Replace the body with `[Default::default(); N]` | `Float` is sealed to `f32` and `f64`, whose defaults and `Float::ZERO` are bit-identical positive zeros, so every element and every array length has identical results. |

The unit test `tests::zeros_match_default_by_bits_for_every_float_type` checks
both permitted types by bits at lengths 0, 1, 3, 16 and 4096, including the
Bloch, eigenvalue and jump-probability staging capacities. It explicitly checks
positive-zero bits as well as `Float::ZERO` and the default value; the equivalent
mutant must continue to pass it. The sealed implementations are in
`src/float.rs`, and their `ZERO` constant is defined by its float implementation
macro as `0.0`.

## Timeout analysis

| Location | Mutation | Loop limit |
|---|---|---|
| `capi/src/lib.rs:79`, `text` | Replace `end -= 1` with `end /= 1` | There is no iteration limit, and division by one leaves a non-boundary cursor unchanged, so a truncation inside a UTF-8 character loops forever. |

For example, `text::<4>("a€")` starts at byte 3, inside the three-byte character;
the original decrement reaches byte 1 in two iterations, whereas the mutation
never advances. The original loop terminates after at most the initial `end`
decrements because byte zero is always a UTF-8 boundary. Production code is
unchanged. The private unit test
`tests::text_truncates_at_utf8_boundaries_and_keeps_the_final_nul` covers zero
and one-byte capacities, exact ASCII and UTF-8 fits, and truncation inside two-,
three- and four-byte characters, including the terminating nul and zero tail.

## C caller regression checks

`capi/tests/mutants_1_zeros.rs` compares the three real Bloch outputs with
`qubit::bloch_vector` by bits for both precisions, at exact and extended output
lengths, and checks untouched tails and fully cleared success details. A short
output checks the packed return code, kind, detail field and preserved output.
The exported kind helpers are checked for every documented kind and an unknown
kind, with and without upper position bits. These checks do not distinguish
the equivalent `zeros` replacement.

## Mutation validation

The initial full run with cargo-mutants 27.1.0 tested 54 mutants: 35 caught,
17 unviable, one missed (`zeros`, listed above), and one timeout (`text`,
analyzed above). The run used `CARGO_NET_OFFLINE=true`, package
`ricemath-lindblad-capi`, file `capi/src/lib.rs`, `--no-shuffle`, and output
`target/mutants-capi-1`; `-j 2` obeys the repository CPU limit.

Both full revalidation runs with cargo-mutants 27.1.0 reproduce the same 54-mutant result:
35 caught, 17 unviable, the equivalent `zeros` replacement missed, and the
non-advancing `text` cursor timed out at the automatically selected 20-second
test limit. Cargo-mutants exits 3 for this result. The three C caller tests
pass in 0.05 seconds total; the expanded zero and UTF-8 truncation unit tests
each pass in 0.00 seconds.

`tools/gate.sh` exits 0 with final line `GATE GREEN`, including workspace
tests, no_std tests, C checks and WebAssembly replay. The successful run sets
`XDG_CACHE_HOME`, `GOCACHE` and `GOLANGCI_LINT_CACHE` to writable directories
under `target/check-cache`; the first attempt stopped because staticcheck's
default cache was read-only.
