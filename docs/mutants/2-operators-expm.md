Mutants not caught before this row: 18 (the 18 lines of the task list, 20 single mutations); killed by this row: 17 mutations (by tests, checked by reasoning, cargo-mutants was not run); listed as equivalent: 1; listed as timeout with no loop limit: 2.

## Killed (17)

| Location | Mutation | Test |
|---|---|---|
| src/error.rs 87 `check_hermitian` | `*` to `/` | `hermitian_tolerance_scales_with_the_entry_size` |
| src/expm.rs 95 and 96 `complex_expm` (3 mutants) | `*` to `/` | `expm_refuses_short_buffers` |
| src/expm.rs 161 `halve_until_half` | `>` to `>=` | `expm::tests::halving_count_at_the_limit` |
| src/expm.rs 195 `set_identity` | body to `()` | `expm::tests::identity_overwrites_every_entry` |
| src/expm.rs 202 `set_identity` | `*` to `/` | `expm::tests::identity_overwrites_every_entry` |
| src/operators.rs 80, 119, 158 (6 mutants) | `d * d` in `take` to `+` or `/` | `operators_clear_the_whole_block` |
| src/operators.rs 199 `thermal_state` | `*` to `/` | `thermal_state_clears_and_checks_room` |
| src/operators.rs 201 `thermal_state` (2 mutants) | `d * d` in `take` to `+` or `/` | `thermal_state_clears_and_checks_room` |
| src/propagate.rs 126 `evolve_exact` | `*` to `/` | `evolve_exact_refuses_short_work` |

## Equivalent

| Location | Mutation | Reason |
|---|---|---|
| src/complex.rs 75 `Complex::zero` | body to `Default::default()` | `Complex` derives `Default`, and the default of each part is `+0.0`, the same bits as `T::ZERO`. |

## Timeout (loop limit)

| Location | Mutation | Loop limit |
|---|---|---|
| src/expm.rs 240 `square_times` | `-=` to `+=` | None that stops it: `s > 0` stays true and `s` grows until `i32` wraps (a debug build panics on overflow after 2^31 turns; a release build wraps to a negative value and stops). |
| src/expm.rs 240 `square_times` | `-=` to `/=` | None: `s / 1` leaves `s` unchanged, so the loop never ends. |

No test can tell these two from the real code without running for ever: any test with `s >= 1` hangs. They are left as timeouts. No code is changed in this row.
