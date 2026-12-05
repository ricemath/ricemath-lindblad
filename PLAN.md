# PLAN: ricemath-lindblad

Status 2026-12-01: release 0.1 ready, all rows merged, not published.
The rows below record the SkyBuild project scope; a row key is written here by its tail (the service
adds the project prefix `LINDBLAD-`). The owner publishes the release.
Plan source: the owner's `ricemathplan` directory (domains/quantum-information.md row
QUANTUM-4; 08-owner-decisions.md; 14-citations-and-validation.md; 29-lint-standard-and-refactory.md).

## Scope of release 0.1

The Lindblad master equation of small dense open quantum systems, for `f32` and `f64`.
Matrices are `d x d` with `d` up to `MAX_DIM = 16`; the Liouvillian is `d^2 x d^2`:

- The model type `Model` (Hamiltonian, jump operators, rates; checked once), the right side
  `L(rho)`, the Liouvillian matrix and the effective Hamiltonian of the jump method (seed).
- Ladder operators, the number operator, truncated thermal and coherent states.
- Expectation values, the trace, the purity and the Hermiticity defect of a computed state.
- The exponential of a general complex matrix (scaling and squaring, Taylor).
- Time evolution: the exact propagator `exp(S t)`, fixed-step Runge-Kutta 4, and the adaptive
  Dormand-Prince 5(4) pair.
- The steady state (Gaussian elimination of the Liouvillian with the trace row).
- Closed forms for one qubit: relaxation and dephasing; the driven damped steady state.
- The quantum jump method: jump rates, the state after a jump, the evolution without a jump,
  and whole trajectories from caller-supplied uniform numbers.

Units: `hbar = 1`. The time unit is the inverse of the unit of `H` and of the rates; the crate
does not convert units.

Owner rules: licence `MIT OR Apache-2.0`, copyright holder Kevin J. Rice; all transcendental math
through `libm`; `no_std` with the default feature `std`; no allocation; no unsafe code;
`publish = false` until the owner publishes; dependency `libm` only, no dev-dependency, no
dependency on another ricemath crate; lint standard v1 from the first commit.

Why this crate is worth it (the plan row names QuTiP as the existing tool):

1. No mature Rust crate solves the Lindblad equation; QuTiP is Python only and needs NumPy.
2. This crate is `no_std`, allocation-free and runs in `f32`: it fits controllers and WebAssembly.
3. Every function has fixtures from two independent mpmath routes at 60 digits, and a measured
   tolerance per row; results are the same bits on every platform (`libm`).
4. The small C-like API (caller slices) is easy to bind to C, Python and JavaScript later.
5. The provenance is clean: no QuTiP code was read; the code is written from the mathematics.

Adjustments to the plan row QUANTUM-4 (2026-12-01):

1. The plan row says "depends on `num` ODE solvers". The owner rule is `libm` only and the gate is
   offline, so the integrators (RK4, Dormand-Prince) and the matrix exponential are in the crate.
2. The plan row names QuTiP (BSD-3) as a source. It was not installed and not read; a row does
   not write QuTiP code from memory. Route X uses numpy and scipy (installed, called for values).
3. Dense matrices only, `d <= 16`. Sparse Liouvillians, iterative steady-state solvers and large
   systems are later work.
4. The steady state is by direct elimination with partial pivoting. A steady state that is not
   unique gives `NoValue` (no choice of one state of the null space).
5. The crate has no random generator: a trajectory takes uniform numbers from the caller. The
   waiting time is found by bisection on `|exp(-i H_eff s) psi|^2 = r` (no first-order fixed-step
   jump method). The average over trajectories is the caller's job.
6. Added for checks and use: ladder operators and oscillator states, expectation helpers, and
   closed forms for one qubit (they are also route S checks of the general functions).
7. Not in 0.1 (they need more than the plan row states): time-dependent Hamiltonians, the
   spectrum of the Liouvillian (a general eigen solver), two-time correlation functions,
   Bloch-Redfield and non-Markovian equations.

Later, not in 0.1: the items of adjustment 7; sparse storage; the Python package (its own
repository), calculator pages, a C ABI and other languages, the platform matrix of the owner
decision of 2026-11-28 (a row of its own after 0.1).

## Design points

| # | Point |
|---|---|
| C1 | A sealed trait `Float`, implemented for `f32` and `f64` only, with the constants (`ZERO`, `ONE`, `TWO`, `HALF`, `NAN`, `INFINITY`, `EPSILON`, `MAX`, `MIN_POSITIVE`, `MANTISSA_DIGITS`) and the operations (`abs`, `min`, `max`, `sqrt`, `hypot`, `exp`, `exp_m1`, `sin`, `cos`, `ln`, `log2`, `powf`, `exponent`, `scale_pow2`, `is_nan`, `is_finite`, the conversions `from_f64`, `from_u32`, `from_usize`, `to_f64`). All math goes through `libm`. |
| C2 | `Complex<T>` (`re`, `im`) is in the crate: `new`, `real`, `zero`, `one`, `conj`, `norm_sqr`, `abs` (by `hypot`), `scale`, `div_real`, `mul_neg_i`, `max_part`, `is_finite`, and `+`, `-`, `*`, `/` (the method of Smith), unary `-`. No dependency. |
| C3 | `Error` (one `#[non_exhaustive]` enum, `Display`, `core::error::Error`): `InvalidInput { name, reason }`, `NoValue { reason }`. Inputs are checked first, in the order of the arguments; the name is the name of the argument. Helpers: `crate::error::{invalid, check_range, check_values, check_hermitian, check_finite, check_nonneg, check_room}`. |
| C4 | The functions are free functions with names that are unique in the crate, so the crate root can re-export all of them. |
| C5 | Layout: every matrix is a row-major slice of `Complex<T>`, `d x d`; the vectorization is row-major, `vec(rho)_{i d + j} = rho_ij`, so `vec(A X B) = (A x B^T) vec(X)`; jump operators are blocks of `d * d` one after the other. Output and work slices come from the caller; each stub doc states the work length. `MAX_DIM = 16`, `MAX_SUPER = 256` (the order of a Liouvillian). Entry access without indexing: `crate::matrix::{get, set, herm_at}` (generic `get` and `set` serve complex and real slices). |
| C6 | `Model<'a, T>` holds caller slices of `H`, the jumps and the rates; `Model::new(d, h, jumps, rates)` checks `d`, `h` (Hermitian), `jumps` (length `rates.len() d^2`, finite) and `rates` (finite, not negative). Functions that take `&Model` check only their other arguments. Accessors: `dim`, `jump_count`, `hamiltonian`, `jump(k)`, `rate(k)`. |
| C7 | Hermitian inputs (`H`, the `rho0` of `qubit_relaxation`): `check_hermitian` accepts `|a_ij - conj(a_ji)| <= 64 eps m` (`m` the largest part of an entry) and a real diagonal within the same bound. The functions then read only the lower triangle and the real part of the diagonal (`herm_at`). States `rho` of the generator and of the integrators may be any complex matrix (the equation is linear; an integrator stage is not exactly Hermitian). |
| C8 | Accuracy. Each fixture row holds its bound: `max_i |y_i - o_i| <= k eps scale` (`eps = 2^-52` or `2^-23`). `scale = max(1, max |o_i|, the term size)`; the term size is `|H||rho| + sum gamma |L|^2 |rho|` for `lindblad_rhs`, `|H| + sum gamma |L|^2` for `liouvillian` and `effective_hamiltonian`, `|rho0|` for the evolutions, and as the fixture header states for the others (Frobenius norms). `k` is the smallest power of two at least 8 times the largest error of the float mirror of the stated method, per function, case and type, at least 32. |
| C9 | Fixtures: one file pair `tests/fixtures/values.tsv` and `values_f32.tsv` for all 25 functions, columns `function variant case ints args error o scale k x`; every input is an f32 value, so both files hold the same inputs. A model function has `ints = d;hn;jn;rn` first and its `args` start with `h`, `jumps`, `rates` (`tests/common` has `parts`). |
| C10 | One public module per row (`operators`, `observe`, `expm`, `rk4`, `adaptive`, `steady`, `qubit`, `jumps`, `propagate`, `trajectory`), declared in the seed. A stub holds only its doc (row, signatures, input rules, method). Crate-internal entries for other rows: `generator::{rhs_into, liouvillian_into, heff_into, dagger_product}` (seed), `expm::expm_into` (row MATRIX-EXPONENTIAL), `jumps::normalize_into` (row QUANTUM-JUMP-PRIMITIVES). Only the seed functions are re-exported at the crate root now; the report row adds the others. |
| C11 | Conventions: the qubit basis is `|g> = 0`, `|e> = 1`, `sigma_z = |e><e| - |g><g|`, `sigma_- = |g><e|`; dephasing `sigma_z` at the rate `gamma_phi / 2` gives the coherence decay `gamma2 = gamma1 / 2 + gamma_phi`. The Fock basis index is the number of quanta. |

## Sources and validation routes

No source text was read in the seed session, and nothing was downloaded: the formulas are written
from the definitions (`PROVENANCE.md`). Each spec cites the book or paper with `read: none` and
the locator `missing`. No code of QuTiP or of another quantum or ODE library was read or copied.

| Route | What | Where |
|---|---|---|
| O | The definition in mpmath at 60 digits: the commutator form, mpmath `expm` (Taylor), the bordered steady-state system, the closed forms; for `evolve_rk4` and `jump_trajectory` the stated discrete method with exact arithmetic and exact roots | `tools/oracle/formulas.py`, the `o` column |
| S | An independent mpmath calculation: the Kronecker form of the Liouvillian, the Liouvillian column by column, `expm` (Pade), the null eigenvector of mpmath `eig`, the qubit model through its propagator, the Illinois root finder. The generator stops when O and S differ by more than 1e-35 scale (largest difference 8.54e-61) | the generator only |
| X | numpy 2.5.5 and scipy 1.18.1 in float64 (`kron`, `linalg.solve`, `linalg.expm`, `optimize.brentq`): a coarse check (an `x` farther than 1e-6 scale from `o` is dropped; 4 rows, all RK4 rows with a large step error) | the `x` column |
| P | Properties: trace kept, Hermiticity kept, Liouvillian columns, semigroup law, known limits, f32 against f64 | the test files |

Hard cases in the fixtures: the right side at a steady state (cancellation) and with `H` and
rates scaled by `2^40` and `2^-40`; the exponential of `-i t H` with `t = 64`, of a stiff
Liouvillian and of a large norm, and its overflow (`NoValue`); a steady state that is not unique
(`NoValue`) and rates with a ratio of `2^20`; kets of entries near `2^-100` and `2^100` (their
squares underflow or overflow `f32`: the norm needs the scaling by a power of two); coherent
amplitudes up to 64; thermal states with `nbar` up to `1e30`; the driven qubit with rates of
`2^70` and `2^-70` (the steady state needs the scaling); relaxation with `gamma1 t = 5e-7` and
`60`; an adaptive evolution with a rate of 1024; trajectories with no jump, one jump, several
jumps and too few uniform numbers (`NoValue`). `tests/replay_guard.rs` shows that the unscaled
norm and the unscaled driven-qubit form fail the `f32` rows.

## Fixture rule for the rows

The rows of 0.1 may NOT change a fixture, the generator or `tests/common/`. The tolerances of the
stub functions are set from a float mirror of the stated method, not from the code of the row. If
a row cannot meet a tolerance with a correct method, the author does not change the fixture and
writes in the commit message: the function, the fixture rows (case, ints), the largest measured
error in units of the fixture bound, and the method used. The owner then decides on a new
generator run.

## Rows

| Row (key tail) | Content | Depends on | Status |
|---|---|---|---|
| seed | Shared API, `Model`, `generator`, oracle, fixtures, stubs, specs, lint standard v1, gate | - | done |
| LADDER-OPERATORS-AND-OSCILLATOR-STATES | `operators`: 5 functions | - | done |
| EXPECTATION-VALUES-AND-STATE-CHECKS | `observe`: 4 functions | - | done |
| MATRIX-EXPONENTIAL | `expm`: 1 function and `expm_into` | - | done |
| FIXED-STEP-RK4-EVOLUTION | `rk4`: 1 function | - | done |
| ADAPTIVE-DORMAND-PRINCE-EVOLUTION | `adaptive`: 1 function | - | done |
| STEADY-STATE-BY-ELIMINATION | `steady`: 1 function | - | done |
| QUBIT-CLOSED-FORMS | `qubit`: 2 functions | - | done |
| QUANTUM-JUMP-PRIMITIVES | `jumps`: 3 functions and `normalize_into` | - | done |
| EXACT-PROPAGATION | `propagate`: 2 functions | MATRIX-EXPONENTIAL | done |
| QUANTUM-JUMP-TRAJECTORY | `trajectory`: 2 functions | MATRIX-EXPONENTIAL, QUANTUM-JUMP-PRIMITIVES | done |
| ROOT-RE-EXPORTS-AND-VALIDATION-REPORT | Root re-exports, `examples/validation_report.rs`, `docs/validation-report.json`, gate step | all rows above | done |
| C-LIBRARY-1 to -8 | C library: 85 functions, generated header, replay and thread tests, `docs/c-api.md` and checked C99 example | release 0.1 | done |
| WASM-1 to -5 | WebAssembly module: 41 operations in both precisions, private JavaScript wrapper, fixture replay, `docs/wasm.md` and checked Node example | C-LIBRARY-1 to -8 | done |
| PYTHON-1 to -4 | Python ctypes package: all 41 operations in both precisions, fixture replay, thread tests, `docs/python.md` and checked example | C-LIBRARY-1 to -8 | done |
| RELEASE-0-1-DRY-RUN | README table, CHANGELOG, PLAN status, version 0.1.0, `docs/release-checklist-0.1.md` (the owner publishes) | report row | done |

Each function row edits only its own module file and spec file and creates its own test file, so
the eight rows without a dependency run in parallel without conflicts. They call only the seed
functions and the crate-internal helpers; the two dependent rows also call `expm_into` and
`normalize_into`.

## Not measured or not done in the seed

- The tolerances of the stub functions are not yet met by crate code (no code exists); the seed
  tests prove that the oracle values meet them and that broken values fail
  (`tests/replay_guard.rs`). The float mirror uses numpy (the C library of the host) for `sqrt`,
  `exp`, `expm1`, `sin`, `cos` and the power function; the crate uses `libm`; the factor 8 covers
  the difference.
- The `evolve_adaptive` rows compare with the exact solution: their `k` is large (about `2^44` in
  `f64`) because it holds the error of the method at the given `tol`, not only rounding.
- 4 value rows of each file have no route X (`evolve_rk4` rows whose step error is above 1e-6).
- No comparison with QuTiP (not installed, not read).
- The no_std build for `thumbv7em-none-eabihf` is a gate step; `cargo test --no-default-features`
  runs the no_std mode on the host.
- The MSRV (1.85) is declared and kept by clippy's `incompatible_msrv` lint; no 1.85 toolchain build.
- No CI workflow file: adding one is an owner step.
- Speed is not measured. The Liouvillian of `d = 16` has 65536 entries; its exponential costs
  about `(16 + s) 256^3` complex products.
