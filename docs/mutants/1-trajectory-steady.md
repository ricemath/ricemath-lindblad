Before: 39 uncaught mutants; killed: pending sweep; equivalent: pending sweep.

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
| trial_step 183 | `/` to `*` | Finite stages; 100,000 trials |
| trial_step 184 | `/` to `*` | Finite stages; 100,000 trials |
| trial_step 185 | `/` to `*` | Finite stages; 100,000 trials |
| trial_step 186 | `/` to `*` | Finite stages; 100,000 trials |
| trial_step 189 | `/` to `*` | Finite stages; 100,000 trials |
| trial_step 191 | `/` to `*` | Finite stages; 100,000 trials |
| trial_step 193 | `/` to `*` | Finite stages; 100,000 trials |
| trial_step 196 | `/` to `*` | Finite stages; 100,000 trials |
| trial_step 198 | `/` to `%`; `/` to `*` | Finite stages; 100,000 trials each |
| trial_step 199 | `/` to `%`; `/` to `*` | Finite stages; 100,000 trials each |
| trial_step 200 | `/` to `%`; `/` to `*` | Finite stages; 100,000 trials each |
| trial_step 201 | `/` to `*` | Finite stages; 100,000 trials |
| trial_step 218 | `/` to `%`; `/` to `*` | Finite stages; 100,000 trials each |
| trial_step 220 | `/` to `%`; `/` to `*` | Finite stages; 100,000 trials each |
| trial_step 221 | `/` to `%`; `/` to `*` | Finite stages; 100,000 trials each |
| trial_step 222 | `/` to `%`; `/` to `*` | Finite stages; 100,000 trials each |
| trial_step 223 | `/` to `%`; `/` to `*` | Finite stages; 100,000 trials each |
| trial_step 224 | `/` to `*` | Finite stages; 100,000 trials |

The separate historical MISSED mutation at `evolve_adaptive:154`, `attempts += 1` to
`attempts *= 1`, removes the attempt bound: a positive subnormal duration makes the initial
step zero, so tau never advances and attempts remains zero indefinitely. The regression
`adaptive_underflow_hits_attempt_limit` exposes this as a timeout; production code is not changed.
