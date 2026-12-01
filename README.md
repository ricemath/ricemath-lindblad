# ricemath-lindblad

Solve the Lindblad master equation for small dense open quantum systems in Rust, for engineers and scientists using Liouvillian propagation, Runge-Kutta 4, Dormand-Prince 5(4), or quantum jump trajectories, with `hbar = 1`.

## Status: release 0.1 ready; the owner publishes

All planned function rows are merged, and the validation report and gate are current. The crate has
`publish = false` until the owner publishes it. Nothing has been published.

## What you can compute

- [Build a Lindblad generator, Liouvillian and effective Hamiltonian](docs/guide/build-lindblad-generator.md).
- [Build ladder operators, thermal states and coherent states](docs/guide/build-oscillator-states.md).
- [Compute expectation values, purity and Hermiticity defect](docs/guide/compute-expectation-values.md).
- [Compute a complex matrix exponential by scaling and squaring](docs/guide/compute-matrix-exponential.md).
- [Evolve a density matrix by a propagator, RK4 or Dormand-Prince](docs/guide/evolve-density-matrix.md).
- [Solve a steady state by Gaussian elimination](docs/guide/solve-lindblad-steady-state.md).
- [Compute qubit relaxation and optical Bloch steady states](docs/guide/compute-qubit-relaxation.md).
- [Simulate quantum jump trajectories (Monte Carlo wave functions)](docs/guide/simulate-quantum-jump-trajectories.md).

These guide paths are reserved for the next documentation tasks; the pages are not present yet.
The function index below covers the implemented API.

## Install and evolve a decaying qubit

The package is unpublished (`publish = false`). Add a local checkout as a Cargo dependency,
replacing the path with its location:

```toml
[dependencies]
ricemath-lindblad = { path = "../ricemath-lindblad" }
```

This example evolves an initially excited qubit for one time unit at decay rate one.
Run the body in a function returning `Result<(), ricemath_lindblad::Error>`.

```rust
use ricemath_lindblad::{Complex, Model, evolve_exact};
let z = Complex::<f64>::zero();
let h = [z; 4];
let lower = [z, Complex::one(), z, z];
let model = Model::new(2, &h, &lower, &[1.0])?;
let rho0 = [z, z, z, Complex::one()];
let (mut rho, mut work) = ([z; 4], [z; 64]);
evolve_exact(&model, &rho0, 1.0, &mut rho, &mut work)?;
assert!(rho.get(3).is_some_and(|ee| (ee.re - (-1.0_f64).exp()).abs() < 1e-12));
Ok::<(), ricemath_lindblad::Error>(())
```

## Measured agreement and stated ranges

The route O agreement is the largest observed error in units of `eps * scale`, reported separately for
f64 and f32 in `docs/validation-report.json`. Ranges are shortened from each function spec.

| Function | What it gives | Stated range | f64 error (`eps * scale`) | f32 error (`eps * scale`) |
|---|---|---|---:|---:|
| `apply_jump` | the normalization of a ket, the jump rates gamma_k |L_k psi|^2 and the normalized state after a jump | d in 1..=MAX_DIM (else InvalidInput d) | 0.500 | 0.689 |
| `coherent_ket` | the truncated ladder operators, the number operator, the truncated thermal state and the truncated coherent ket of a harmonic oscillator | d in 1..=MAX_DIM (else InvalidInput d) | 0.875 | 1.365 |
| `complex_expm` | the exponential exp(t A) of a general complex matrix by scaling and squaring with a Taylor polynomial | n in 1..=MAX_SUPER (else InvalidInput n) | 170.500 | 118.360 |
| `create` | the truncated ladder operators, the number operator, the truncated thermal state and the truncated coherent ket of a harmonic oscillator | d in 1..=MAX_DIM (else InvalidInput d) | 0.000 | 0.283 |
| `destroy` | the truncated ladder operators, the number operator, the truncated thermal state and the truncated coherent ket of a harmonic oscillator | d in 1..=MAX_DIM (else InvalidInput d) | 0.000 | 0.283 |
| `driven_qubit_steady_state` | closed forms for one qubit: relaxation and dephasing of a free qubit, and the steady state of a driven damped qubit (the optical Bloch equations) | gamma1, gamma_phi finite and >= 0 | 0.500 | 0.205 |
| `effective_hamiltonian` | the right side of the Lindblad master equation, the Liouvillian matrix (row-major vectorization) and the effective Hamiltonian of the jump method | Model::new: d in 1..=MAX_DIM | 0.201 | 0.116 |
| `evolve_adaptive` | rho(t) by the embedded Dormand-Prince 5(4) pair with step-size control; the value is the number of accepted steps | model as Model::new | 1651601581018.551 | 3076.383 |
| `evolve_exact` | the propagator exp(S t) of the Liouvillian and rho(t) by it | model as Model::new | 2775.000 | 1599.748 |
| `evolve_rk4` | the classical Runge-Kutta 4 approximation of rho(t) after a given number of equal steps | model as Model::new | 2.500 | 1.264 |
| `expectation` | Tr(op rho), the trace, the Hermiticity defect and the purity of a matrix that an integrator made | d in 1..=MAX_DIM (else InvalidInput d) | 0.171 | 0.351 |
| `hermiticity_defect` | Tr(op rho), the trace, the Hermiticity defect and the purity of a matrix that an integrator made | d in 1..=MAX_DIM (else InvalidInput d) | 0.000 | 0.210 |
| `jump_probabilities` | the normalization of a ket, the jump rates gamma_k |L_k psi|^2 and the normalized state after a jump | d in 1..=MAX_DIM (else InvalidInput d) | 0.101 | 0.135 |
| `jump_trajectory` | the evolution without a jump by exp(-i H_eff t) and a whole quantum jump trajectory from caller-supplied uniform numbers | model as Model::new | 12.531 | 30.633 |
| `lindblad_rhs` | the right side of the Lindblad master equation, the Liouvillian matrix (row-major vectorization) and the effective Hamiltonian of the jump method | Model::new: d in 1..=MAX_DIM | 0.144 | 0.318 |
| `liouvillian` | the right side of the Lindblad master equation, the Liouvillian matrix (row-major vectorization) and the effective Hamiltonian of the jump method | Model::new: d in 1..=MAX_DIM | 0.128 | 0.343 |
| `no_jump_evolve` | the evolution without a jump by exp(-i H_eff t) and a whole quantum jump trajectory from caller-supplied uniform numbers | model as Model::new | 2.000 | 1.673 |
| `normalize_ket` | the normalization of a ket, the jump rates gamma_k |L_k psi|^2 and the normalized state after a jump | d in 1..=MAX_DIM (else InvalidInput d) | 0.968 | 0.568 |
| `number_operator` | the truncated ladder operators, the number operator, the truncated thermal state and the truncated coherent ket of a harmonic oscillator | d in 1..=MAX_DIM (else InvalidInput d) | 0.000 | 0.000 |
| `propagator` | the propagator exp(S t) of the Liouvillian and rho(t) by it | model as Model::new | 2.500 | 5.473 |
| `purity_of` | Tr(op rho), the trace, the Hermiticity defect and the purity of a matrix that an integrator made | d in 1..=MAX_DIM (else InvalidInput d) | 0.282 | 0.630 |
| `qubit_relaxation` | closed forms for one qubit: relaxation and dephasing of a free qubit, and the steady state of a driven damped qubit (the optical Bloch equations) | gamma1, gamma_phi finite and >= 0 | 0.125 | 0.288 |
| `steady_state` | the unique steady state of a Lindblad model by Gaussian elimination of the Liouvillian with the trace row | model as Model::new | 1.250 | 0.512 |
| `thermal_state` | the truncated ladder operators, the number operator, the truncated thermal state and the truncated coherent ket of a harmonic oscillator | d in 1..=MAX_DIM (else InvalidInput d) | 0.500 | 0.600 |
| `trace_of` | Tr(op rho), the trace, the Hermiticity defect and the purity of a matrix that an integrator made | d in 1..=MAX_DIM (else InvalidInput d) | 0.000 | 0.388 |

## Find a function by quantity

All functions below are re-exported at the crate root in [src/lib.rs](src/lib.rs).
They return `Result<value, Error>`; functions returning `()` write their result into `out`.
Matrices are row-major `Complex<T>` slices. States and kets are dimensionless.
Let `U` be the chosen inverse-time unit: `H`, angular frequencies and rates have units `U`,
and time has units `U^-1`. Jump operators are dimensionless; the crate converts no units.
`Model` borrows `H`, consecutive `d*d` jump-operator blocks and their rates.
The qubit basis is ground then excited; oscillator basis index `n` means Fock state `|n>`.

| Function | Result or output (units) | Main inputs (units) | Note |
|---|---|---|---|
| `lindblad_rhs` | Writes `d rho/dt` (`U`) | Model (`H`, rates: `U`), `rho` (dimensionless) | Lindblad commutator and dissipator. |
| `liouvillian` | Writes superoperator `S` (`U`) | Model (`H`, rates: `U`) | `d² × d²`; row-major vectorization. |
| `effective_hamiltonian` | Writes `H_eff` (`U`) | Model (`H`, rates: `U`) | `H - i sum gamma L†L / 2`. |
| `destroy` | Writes annihilation operator (dimensionless) | `d` (level count) | Truncated Fock basis. |
| `create` | Writes creation operator (dimensionless) | `d` (level count) | Transpose of `destroy`. |
| `number_operator` | Writes occupation operator (dimensionless) | `d` (level count) | Diagonal Fock occupations. |
| `thermal_state` | Writes normalized density matrix (dimensionless) | `d`, `nbar` (dimensionless mean occupation parameter) | Thermal distribution renormalized over retained levels. |
| `coherent_ket` | Writes normalized ket (dimensionless) | `d`, `alpha` (dimensionless complex amplitude) | Coherent state renormalized over retained levels. |
| `expectation` | Returns complex `Tr(op rho)` (operator units) | `d`, `op` (operator units), `rho` (dimensionless) | No Hermitian check. |
| `trace_of` | Returns complex trace (input units) | `d`, `a` (matrix units) | No normalization check. |
| `purity_of` | Returns real `Tr(rho²)` (dimensionless for a state) | `d`, `rho` (dimensionless) | Computes real part; no positivity check. |
| `hermiticity_defect` | Returns `max abs(a_ij - conj(a_ji))` (input units) | `d`, `a` (matrix units) | Measures deviation from Hermiticity. |
| `complex_expm` | Writes `exp(t A)` (dimensionless) | `n`, `a` (`U`), `t` (`U^-1`) | Scaling and squaring with Taylor polynomial; `t A` must be dimensionless. |
| `propagator` | Writes `exp(S t)` (dimensionless) | Model (`H`, rates: `U`), `t` (`U^-1`) | Exponential propagation; permits negative time. |
| `evolve_exact` | Writes `rho(t)` (dimensionless) | Model, `rho0` (dimensionless), `t` (`U^-1`) | Applies numerical matrix exponential, with rounding error. |
| `evolve_rk4` | Writes approximate `rho(t)` (dimensionless) | Model, `rho0`, `t` (`U^-1`), `steps` (count) | Classical fixed-step Runge-Kutta 4; permits negative time. |
| `evolve_adaptive` | Writes `rho(t)`; returns accepted steps (count) | Model, `rho0`, `t` (`U^-1`), `tol` (dimensionless) | Dormand-Prince 5(4) with step control. |
| `steady_state` | Writes trace-one `rho` (dimensionless) | Model (`H`, rates: `U`) | Gaussian elimination with partial pivoting. |
| `qubit_relaxation` | Writes qubit `rho(t)` (dimensionless) | `gamma1`, `gamma_phi`, `omega` (`U`), `rho0`, `t` (`U^-1`) | Closed form; coherence decay rate is `gamma1/2 + gamma_phi`. |
| `driven_qubit_steady_state` | Writes qubit steady state (dimensionless) | Rabi frequency, detuning, `gamma1`, `gamma_phi` (`U`) | Optical Bloch closed form; requires `gamma1 > 0`. |
| `normalize_ket` | Writes unit ket; returns original norm (dimensionless) | `d`, `psi` (dimensionless amplitudes) | Scales before computing the norm. |
| `jump_probabilities` | Writes channel rates; returns their sum (`U`) | Model, `psi` (dimensionless) | Rates, despite the name; does not normalize `psi`. |
| `apply_jump` | Writes normalized post-jump ket (dimensionless) | Model, `which` (channel index), `psi` (dimensionless) | Normalizes `L_which psi`. |
| `no_jump_evolve` | Writes unnormalized ket; returns squared norm (dimensionless) | Model, `psi` (dimensionless), `t` (`U^-1`) | Survival probability for an initially normalized ket. |
| `jump_trajectory` | Writes normalized final ket; returns jumps (count) | Model, `psi0`, `t` (`U^-1`), uniforms (dimensionless) | Caller supplies randomness; caller averages trajectories. |

## Handle errors and prepare inputs

`Error` is a non-exhaustive enum implementing `Display` and `core::error::Error`.
`InvalidInput { name, reason }` reports the first invalid argument in argument order:
invalid dimensions, non-finite entries, wrong input lengths, short output/work slices,
invalid rates, times, tolerances or channel indices. `Model::new` checks its inputs once.
`NoValue { reason }` reports a zero vector to normalize (`normalize_ket`, `apply_jump`,
`jump_trajectory`), a singular or numerically tiny steady-state pivot (`steady_state`),
or exponential overflow (`complex_expm` and functions that use it).
`evolve_adaptive` also reports `NoValue` on reaching its attempt limit;
`jump_trajectory` reports it when uniforms run out or the jump limit is reached.
See each function's rustdoc and [specification](spec/) for exact checks and workspace lengths.

- `1 <= d <= MAX_DIM = 16`; `complex_expm` accepts `1 <= n <= MAX_SUPER = 256`.
- Matrix inputs have exactly `d*d` entries; kets have exactly `d`.
  Output and work slices may be longer than the required length. The caller supplies storage.
- `H` and `qubit_relaxation`'s `rho0` must be Hermitian within the specified rounding bound.
  Accepted Hermitian inputs use the lower triangle and real diagonal. General evolution and
  observation functions accept finite matrices without checking positivity or trace one.
- Rates and `nbar` must be nonnegative. `coherent_ket` requires finite `abs(alpha) <= 64`.
  `driven_qubit_steady_state` requires strictly positive `gamma1`.
- Adaptive, qubit-relaxation and trajectory times must be nonnegative; RK4, exact evolution,
  propagators and general matrix exponentials accept any finite time.
  RK4 needs `1..=1_048_576` steps. Adaptive tolerance is in `[64*epsilon, 1/16]`.
  Each trajectory uniform must be finite and strictly between zero and one.

The sealed `Float` trait supports `f32` and `f64`. Choose `Complex::<f32>` or `Complex::<f64>`
and use the same type for rates, times and tolerances. All transcendental math uses `libm`.
For `no_std`, add `default-features = false` to the dependency. The library allocates nothing
and forbids unsafe code. The default `std` feature is enabled.

## Assess accuracy and validation

[The validation report](docs/validation-report.json) covers all 25 functions: per float type, 381 rows include 141 expected-error rows and 236 route X comparisons.
Route O uses mpmath at 60 digits, checked by independent route S; route X uses NumPy and SciPy in float64; route P tests properties such as trace and Hermiticity preservation.
Value bounds are per row: error <= `k * epsilon * scale`; report `worst_error` is in units of `epsilon * scale`, and `k` is the largest bound factor for that function and type.
RK4's route O checks the discrete RK4 method, so its bound excludes time-discretization error; adaptive bounds compare against exact evolution at the supplied tolerance.
These fixture results do not establish a uniform physical accuracy guarantee; [PLAN.md](PLAN.md) and [spec/](spec/) record the methods and bounds.

## Check citations and licence

The specifications record every citation below as `read: none`, with locator `missing`,
except mpmath's locator, recorded as the generator's routes O and S (documentation only).
These are bibliographic attributions; no source text was read to derive the formulas.

| Cited source | Used for |
|---|---|
| Lindblad, *On the generators of quantum dynamical semigroups* (1976); Gorini, Kossakowski and Sudarshan, *Completely positive dynamical semigroups of N-level systems* (1976) | Lindblad generator. |
| Breuer and Petruccione, *The Theory of Open Quantum Systems* | Master equation, propagation, steady state and qubits. |
| Walls and Milburn, *Quantum Optics*; Gerry and Knight, *Introductory Quantum Optics* | Oscillator operators and states. |
| Nielsen and Chuang, *Quantum Computation and Quantum Information* | Expectation values and state checks. |
| Allen and Eberly, *Optical Resonance and Two-Level Atoms* | Qubit optical Bloch equations. |
| Butcher, *Numerical Methods for Ordinary Differential Equations* | Runge-Kutta 4. |
| Dormand and Prince, *A family of embedded Runge-Kutta formulae* (1980); Hairer, Norsett and Wanner, *Solving Ordinary Differential Equations I* | Adaptive Dormand-Prince pair. |
| Moler and Van Loan, *Nineteen dubious ways to compute the exponential of a matrix, twenty-five years later* (2003); Higham, *The scaling and squaring method for the matrix exponential revisited* (2005) | Matrix exponential. |
| Golub and Van Loan, *Matrix Computations* | Steady-state elimination. |
| Dalibard, Castin and Molmer, *Wave-function approach to dissipative processes in quantum optics* (1992); Dum, Zoller and Ritsch, *Monte Carlo simulation of the atomic master equation for spontaneous emission* (1992); Plenio and Knight, *The quantum-jump approach to dissipative dynamics in quantum optics* (1998) | Quantum jump method. |
| mpmath 1.4.1 (BSD-3-Clause) | Oracle values, routes O and S. |

NumPy 2.5.5 and SciPy 1.18.1 (BSD-3-Clause) supply route X values.
See [PROVENANCE.md](PROVENANCE.md), [spec/](spec/) and [NOTICE](NOTICE) for source records.
Licence: **MIT OR Apache-2.0**, as declared in Cargo.toml.
