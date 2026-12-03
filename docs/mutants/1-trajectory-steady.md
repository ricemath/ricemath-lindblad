Before: 39 uncaught mutants; killed: 38 (including 2 detected by timeout); equivalent: 1.
The regression tests use exact matrix operations, exponential decay, controller scale invariance,
and survival and channel equality boundaries. Production code is unchanged.

## Termination audit of the 42 historical timeouts
Every entry below is in `src/adaptive.rs`. Each trial step contains only finite loops over the
matrix entries, seven stages, and the fixed coefficient arrays. The enclosing `evolve_adaptive`
loop checks `attempts == 100_000` before each trial and increments attempts unconditionally after
it, including rejected trials. None of these 42 mutations changes that counter or its check;
therefore each retains the 100,000-trial bound, even if expensive trials exceed 120 seconds.

| Location (historical line) | Mutation(s), individually covered | Loop bound |
|---|---|---|
| evolve_adaptive 126 | `<` to `<=` | 100,000 trials |
| evolve_adaptive 132 | `>=` to `<` | 100,000 trials |
| evolve_adaptive 134 | `-` to `+`; `-` to `/` | 100,000 trials each |
| evolve_adaptive 139 | `<=` to `>` | 100,000 trials |
| evolve_adaptive 143 | `+` to `*`; `+` to `-` | 100,000 trials each |
| evolve_adaptive 146 | `<=` to `>` | 100,000 trials |
| evolve_adaptive 149 | first `/` to `%`; first `/` to `*`; `*` to `+`; `*` to `/`; delete exponent minus | 100,000 trials each |
| evolve_adaptive 150 | `/` to `*` | 100,000 trials |
| evolve_adaptive 153 | `*` to `+`; `*` to `/` | 100,000 trials each |
| trial_step 183, 184, 185, 186, 189, 191, 193, 196, 201, 224 | Each `/` to `*` | Finite stages; 100,000 trials each |
| trial_step 198, 199, 200, 218, 220, 221, 222, 223 | Each `/` to `%` and `/` to `*` | Finite stages; 100,000 trials each |

The separate historical MISSED mutations at `evolve_adaptive:154`, `attempts += 1` to
`attempts -= 1` or `attempts *= 1`, defeat the attempt bound: a positive subnormal duration makes the initial
step zero, so tau never advances; multiplication keeps attempts zero indefinitely, while
decrementing moves away from the limit and relies on eventual integer overflow. The regression
`adaptive_underflow_hits_attempt_limit` exposes this as a timeout; production code is not changed.

## Historical survivor coverage
Locations use the historical line and column numbers; production source is unchanged.
The focused sweep and supplementary checks verify these regressions.

| Location | Mutation(s) | Regression or code fact |
|---|---|---|
| adaptive 122:19 | `/` to `*` | `adaptive_zero_error_schedule` checks four accepted steps. |
| adaptive 137:22 | `*` to `/` | `adaptive_relative_scale` checks relative controller scaling. |
| adaptive 149:64 | `/` to `%`; `/` to `*` | `adaptive_relative_scale` bounds accepted steps and checks exponential decay. |
| adaptive 154:18 | `+=` to `*=`; `+=` to `-=` | `adaptive_underflow_hits_attempt_limit` requires a finite error. |
| adaptive 175:27 | `/` to `%`; `/` to `*` | `trial_error_and_solution_orders` checks exact polynomial and error order. |
| adaptive 230:23 | `+` to `-` | `trial_error_and_solution_orders` checks the embedded error. |
| steady 73:39,43 | `*` to `+` or `/`; `+` to `*` or `-` | `pivot_uses_column_and_first_maximum` checks a nonzero column. |
| steady 74:21 | `+` to `*` | Equivalent: the range starts at col instead of col+1, and the extra comparison of the initialized pivot against itself cannot satisfy strict `>`. |
| steady 75:40; 77:14 | `+` to `*`; `>` to `==` or `>=` | `pivot_uses_column_and_first_maximum` checks both ordering and ties. |
| steady 93:5,10 | body to `()`; `==` to `!=` | `swap_and_eliminate_nonzero_column` checks matrix and right-side row movement. |
| steady 118:21 | `+` to `*` | `swap_and_eliminate_nonzero_column` checks that the lower column is left unchanged. |
| steady 189:46 | `*` to `/` | `steady_scaled_pivot_threshold` checks the exact rejection boundary and the resolvable side. |
| trajectory 106:38,42; 173:38,42 | each `*` to `+` or `/` | `trajectory_scratch_boundaries` checks exact and one-short workspace lengths. |
| trajectory 183:44; 202:24 | each `>` to `>=` | `endpoint_and_channel_equalities` checks survival and cumulative equality. |
| trajectory 198:18 | `>` to `<`, `==`, or `>=` | `rounded_channel_target_uses_positive_fallback` requires the last positive channel despite target rounding and a trailing zero channel. |
| trajectory 270:15,51 | `-` to `+` or `/`; `*` to `/` | `waiting_stops_on_tolerance_grid` and `waiting_midpoint_equality` check tolerance stopping and bracketing. |
| trajectory 274:42 | `>` to `>=` | `waiting_midpoint_equality` checks exact midpoint survival equality. |
| trajectory 290:69 | `*` to `+` | `zero_rate_weight` requires zero probability for a zero-rate channel. |
The 55-location sweep also found `trajectory:202:24`, `>` to `<`, outside the historical
39; `endpoint_and_channel_equalities` now samples below, at, and above the channel boundary.
The signed-error, controller, and scaled-pivot supplementary sweeps caught 9, 2, and 2
mutants respectively; the two counter mutations are detected by timeout, not an assertion.

## Previous validation
The final 55-mutation location sweep reports 51 caught, 2 timeouts, 1 equivalent survivor,
and 1 unrelated unviable mutant; matching the original 39 identities gives 36 caught,
2 counter timeouts and 1 equivalent. The unrestricted 337-mutation command was attempted
but did not finish: temporary-space exhaustion and subsequent build timeouts prevented
completion. No complete unrestricted sweep is claimed.

## Continuation validation
The merged tests pass independently: 26 library tests and 9 integration tests,
with the integration suite completing in 1.43 seconds. A fresh unrestricted
337-mutant sweep passed its baseline and caught 12 mutants before it was stopped
because rebuilding all test targets was too slow for the session.
The completed historical-location sweep used `--lib` and
`--test=mutants_1_trajectory_steady`: 73 tested, 69 caught, 2 timeouts,
1 equivalent survivor, and 1 unviable mutation (`adaptive:122`, `/` to `%`).
The sole survivor is `steady:74:21`, `+` to `*`, explained in the table above.
Both timeouts are the attempt-counter mutations at `adaptive:154`.
For the original 39 identities this leaves 36 assertion failures, 2 counter
timeouts, and the single equivalent pivot-range mutation; none is unaccounted for.
The final `tools/gate.sh` run exited zero and ended with `GATE GREEN`, including
Rust tests in both feature modes, lint checks, documentation, the microcontroller
build, Go race tests, and cross builds. Earlier retries encountered a read-only
staticcheck cache and a full `/tmp`; the successful run set `TMPDIR`, `GOTMPDIR`,
`XDG_CACHE_HOME`, and `GOCACHE` to writable directories under `target/`.
