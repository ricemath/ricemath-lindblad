# ricemath-lindblad

This crate solves the Lindblad master equation for small dense open quantum systems.
It is for engineers and scientists who use Rust.
It uses Liouvillian propagation, Runge-Kutta 4, Dormand-Prince 5(4) and quantum jump trajectories.
All formulas use `hbar = 1`.

- `no_std` (disable the default `std` feature).
- No allocation: the caller supplies all storage.
- No unsafe code.
- `f32` and `f64`.
- All transcendental math uses `libm`.

## Install

```sh
cargo add ricemath-lindblad
```

Or add this line to the `[dependencies]` section of Cargo.toml:

```toml
ricemath-lindblad = "0.1"
```

For `no_std`, add `default-features = false` to the dependency. The default `std` feature is enabled.

For JavaScript, install the WebAssembly package from npm (see [docs/wasm.md](docs/wasm.md)):

```sh
npm install @ricemath/lindblad
```

## Example

This example evolves an excited qubit for one time unit at decay rate one.
Run the body in a function that returns `Result<(), ricemath_lindblad::Error>`.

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

## What you can calculate

- [Build a Lindblad generator, Liouvillian and effective Hamiltonian](docs/guide/build-lindblad-generator.md).
- [Build ladder operators, thermal states and coherent states](docs/guide/build-oscillator-states.md).
- [Compute expectation values, purity and Hermiticity defect](docs/guide/compute-expectation-values.md).
- [Compute a complex matrix exponential by scaling and squaring](docs/guide/compute-matrix-exponential.md).
- [Evolve a density matrix by a propagator, RK4 or Dormand-Prince](docs/guide/evolve-density-matrix.md).
- [Solve a steady state by Gaussian elimination](docs/guide/solve-lindblad-steady-state.md).
- [Compute qubit relaxation and optical Bloch steady states](docs/guide/compute-qubit-relaxation.md).
- [Simulate quantum jump trajectories (Monte Carlo wave functions)](docs/guide/simulate-quantum-jump-trajectories.md).

The [guide index](docs/guide/index.md) maps questions to pages.

## Functions

The crate root re-exports all functions below (see [src/lib.rs](src/lib.rs)).
They return `Result<value, Error>`. A function that returns `()` writes its result into `out`.
Matrices are row-major `Complex<T>` slices. States and kets are dimensionless.
Let `U` be the inverse-time unit that you choose.
`H`, angular frequencies and rates have the unit `U`. Time has the unit `U^-1`.
Jump operators are dimensionless. The crate converts no units.
`Model` borrows `H`, consecutive `d*d` jump-operator blocks and their rates.
The qubit basis is ground, then excited. Oscillator basis index `n` is the Fock state `|n>`.

The error columns give the largest route O error in units of `eps * scale`, for f64 and f32.
The source is `docs/validation-report.json`. The ranges are short forms of each function spec.

| Function | Result or output (units) | Main inputs (units) | Note | Stated range | f64 error (`eps * scale`) | f32 error (`eps * scale`) |
|---|---|---|---|---|---:|---:|
| `lindblad_rhs` | Writes `d rho/dt` (`U`) | Model (`H`, rates: `U`), `rho` (dimensionless) | Lindblad commutator and dissipator. | Model::new: d in 1..=MAX_DIM | 0.144 | 0.318 |
| `liouvillian` | Writes superoperator `S` (`U`) | Model (`H`, rates: `U`) | `d² × d²`; row-major vectorization. | Model::new: d in 1..=MAX_DIM | 0.128 | 0.343 |
| `effective_hamiltonian` | Writes `H_eff` (`U`) | Model (`H`, rates: `U`) | `H - i sum gamma L†L / 2`. | Model::new: d in 1..=MAX_DIM | 0.201 | 0.116 |
| `destroy` | Writes annihilation operator (dimensionless) | `d` (level count) | Truncated Fock basis. | d in 1..=MAX_DIM (else InvalidInput d) | 0.000 | 0.283 |
| `create` | Writes creation operator (dimensionless) | `d` (level count) | Transpose of `destroy`. | d in 1..=MAX_DIM (else InvalidInput d) | 0.000 | 0.283 |
| `number_operator` | Writes occupation operator (dimensionless) | `d` (level count) | Diagonal Fock occupations. | d in 1..=MAX_DIM (else InvalidInput d) | 0.000 | 0.000 |
| `thermal_state` | Writes normalized density matrix (dimensionless) | `d`, `nbar` (dimensionless mean occupation parameter) | Thermal distribution, renormalized over the retained levels. | d in 1..=MAX_DIM (else InvalidInput d) | 0.500 | 0.600 |
| `coherent_ket` | Writes normalized ket (dimensionless) | `d`, `alpha` (dimensionless complex amplitude) | Coherent state, renormalized over the retained levels. | d in 1..=MAX_DIM (else InvalidInput d) | 0.875 | 1.365 |
| `expectation` | Returns complex `Tr(op rho)` (operator units) | `d`, `op` (operator units), `rho` (dimensionless) | No Hermitian check. | d in 1..=MAX_DIM (else InvalidInput d) | 0.171 | 0.351 |
| `trace_of` | Returns complex trace (input units) | `d`, `a` (matrix units) | No normalization check. | d in 1..=MAX_DIM (else InvalidInput d) | 0.000 | 0.388 |
| `purity_of` | Returns real `Tr(rho²)` (dimensionless for a state) | `d`, `rho` (dimensionless) | Real part only; no positivity check. | d in 1..=MAX_DIM (else InvalidInput d) | 0.282 | 0.630 |
| `hermiticity_defect` | Returns `max abs(a_ij - conj(a_ji))` (input units) | `d`, `a` (matrix units) | Deviation from Hermiticity. | d in 1..=MAX_DIM (else InvalidInput d) | 0.000 | 0.210 |
| `complex_expm` | Writes `exp(t A)` (dimensionless) | `n`, `a` (`U`), `t` (`U^-1`) | Scaling and squaring with a Taylor polynomial; `t A` must be dimensionless. | n in 1..=MAX_SUPER (else InvalidInput n) | 170.500 | 118.360 |
| `propagator` | Writes `exp(S t)` (dimensionless) | Model (`H`, rates: `U`), `t` (`U^-1`) | Exponential propagation; negative time is permitted. | model as Model::new | 2.500 | 5.473 |
| `evolve_exact` | Writes `rho(t)` (dimensionless) | Model, `rho0` (dimensionless), `t` (`U^-1`) | Numerical matrix exponential, with rounding error. | model as Model::new | 2775.000 | 1599.748 |
| `evolve_rk4` | Writes approximate `rho(t)` (dimensionless) | Model, `rho0`, `t` (`U^-1`), `steps` (count) | Classical fixed-step Runge-Kutta 4; negative time is permitted. | model as Model::new | 2.500 | 1.264 |
| `evolve_adaptive` | Writes `rho(t)`; returns accepted steps (count) | Model, `rho0`, `t` (`U^-1`), `tol` (dimensionless) | Dormand-Prince 5(4) with step control. | model as Model::new | 1651601581018.551 | 3076.383 |
| `steady_state` | Writes trace-one `rho` (dimensionless) | Model (`H`, rates: `U`) | Gaussian elimination with partial pivoting. | model as Model::new | 1.250 | 0.512 |
| `qubit_relaxation` | Writes qubit `rho(t)` (dimensionless) | `gamma1`, `gamma_phi`, `omega` (`U`), `rho0`, `t` (`U^-1`) | Closed form; the coherence decay rate is `gamma1/2 + gamma_phi`. | gamma1, gamma_phi finite and >= 0 | 0.125 | 0.288 |
| `driven_qubit_steady_state` | Writes qubit steady state (dimensionless) | Rabi frequency, detuning, `gamma1`, `gamma_phi` (`U`) | Optical Bloch closed form; needs `gamma1 > 0`. | gamma1, gamma_phi finite and >= 0 | 0.500 | 0.205 |
| `normalize_ket` | Writes unit ket; returns original norm (dimensionless) | `d`, `psi` (dimensionless amplitudes) | Scales before it calculates the norm. | d in 1..=MAX_DIM (else InvalidInput d) | 0.968 | 0.568 |
| `jump_probabilities` | Writes channel rates; returns their sum (`U`) | Model, `psi` (dimensionless) | Rates, not probabilities; does not normalize `psi`. | d in 1..=MAX_DIM (else InvalidInput d) | 0.101 | 0.135 |
| `apply_jump` | Writes normalized post-jump ket (dimensionless) | Model, `which` (channel index), `psi` (dimensionless) | Normalizes `L_which psi`. | d in 1..=MAX_DIM (else InvalidInput d) | 0.500 | 0.689 |
| `no_jump_evolve` | Writes unnormalized ket; returns squared norm (dimensionless) | Model, `psi` (dimensionless), `t` (`U^-1`) | Survival probability for a normalized start ket. | model as Model::new | 2.000 | 1.673 |
| `jump_trajectory` | Writes normalized final ket; returns jumps (count) | Model, `psi0`, `t` (`U^-1`), uniforms (dimensionless) | The caller supplies randomness and averages the trajectories. | model as Model::new | 12.531 | 30.633 |
| `spin_x` | Writes spin matrix `J_x` (hbar) | `d` (level count) | Spin `j = (d-1)/2`; `d = 1` gives zero. | d in 1..=MAX_DIM (else InvalidInput d) | not measured | not measured |
| `spin_y` | Writes spin matrix `J_y` (hbar) | `d` (level count) | Spin `j = (d-1)/2`; `d = 1` gives zero. | d in 1..=MAX_DIM (else InvalidInput d) | not measured | not measured |
| `spin_z` | Writes spin matrix `J_z` (hbar) | `d` (level count) | Spin `j = (d-1)/2`; `d = 1` gives zero. | d in 1..=MAX_DIM (else InvalidInput d) | not measured | not measured |
| `spin_raise` | Writes spin raising matrix (hbar) | `d` (level count) | Spin `j = (d-1)/2`; `d = 1` gives zero. | d in 1..=MAX_DIM (else InvalidInput d) | not measured | not measured |
| `spin_lower` | Writes spin lowering matrix (hbar) | `d` (level count) | Spin `j = (d-1)/2`; `d = 1` gives zero. | d in 1..=MAX_DIM (else InvalidInput d) | not measured | not measured |
| `hermitian_eigenvalues` | Writes real eigenvalues (input units) | `d`, `a` (matrix units) | Cyclic Jacobi method; Hermitian input. | d in 1..=MAX_DIM (else InvalidInput d) | not measured | not measured |
| `hermitian_eigensystem` | Writes eigenvalues (input units) and eigenvectors (dimensionless) | `d`, `a` (matrix units) | Cyclic Jacobi method; Hermitian input. | d in 1..=MAX_DIM (else InvalidInput d) | not measured | not measured |
| `von_neumann_entropy` | Returns `-Tr(rho ln rho)` (dimensionless, nats) | `d`, `rho` (dimensionless) | A unit state of dimension one has entropy zero. | d in 1..=MAX_DIM (else InvalidInput d) | not measured | not measured |
| `trace_distance` | Returns trace distance (dimensionless) | `d`, `rho`, `sigma` (dimensionless) | Identical states have distance zero. | d in 1..=MAX_DIM (else InvalidInput d) | not measured | not measured |
| `state_fidelity` | Returns fidelity (dimensionless) | `d`, `rho`, `sigma` (dimensionless) | Identical normalized states have fidelity one. | d in 1..=MAX_DIM (else InvalidInput d) | not measured | not measured |
| `qubit_thermal_relaxation` | Writes qubit `rho(t)` (dimensionless) | `gamma1`, `gamma_phi`, `omega` (`U`), `rho0`, `t` (`U^-1`) | Closed form with thermal relaxation. | rates finite and >= 0 | not measured | not measured |
| `bloch_vector` | Writes Bloch coordinates (dimensionless) | `rho` (dimensionless qubit state) | Coordinates in `[-1, 1]` for a density matrix. | qubit state of 4 entries | not measured | not measured |
| `bloch_state` | Writes qubit `rho` (dimensionless) | `x`, `y`, `z` (dimensionless) | Inverse of `bloch_vector`. | finite coordinates | not measured | not measured |
| `two_time_correlation` | Returns complex two-time correlation (operator units) | Model, `tau` (`U^-1`), operators and `rho` | Quantum regression formula. | model as Model::new | not measured | not measured |
| `correlation_series` | Writes a series of correlation values (operator units) | Model, `dtau` (`U^-1`), operators and `rho` | Quantum regression formula at equal steps. | model as Model::new | not measured | not measured |
| `evolve_rk4_driven` | Writes approximate `rho(t)` (dimensionless) | Model, `rho0`, `t` (`U^-1`), `steps` (count), periodic drive | Classical fixed-step Runge-Kutta 4 with a periodic drive. | model as Model::new | not measured | not measured |

## Errors and inputs

`Error` is a non-exhaustive enum. It implements `Display` and `core::error::Error`.

- `InvalidInput { name, reason }` reports the first invalid argument, in argument order.
  Causes are invalid dimensions, non-finite entries, wrong input lengths and short output or work slices.
  Other causes are invalid rates, times, tolerances and channel indices.
  `Model::new` checks its inputs one time.
- `NoValue { reason }` reports a zero vector to normalize (`normalize_ket`, `apply_jump`, `jump_trajectory`).
  It also reports a singular or very small steady-state pivot (`steady_state`).
  It also reports exponential overflow (`complex_expm` and the functions that use it).
- `evolve_adaptive` reports `NoValue` when it reaches its attempt limit.
- `jump_trajectory` reports `NoValue` when the uniforms run out or it reaches the jump limit.

Each function's rustdoc and [specification](spec/) give the exact checks and workspace lengths.

- `1 <= d <= MAX_DIM = 16`. `complex_expm` accepts `1 <= n <= MAX_SUPER = 256`.
- Matrix inputs have exactly `d*d` entries. Kets have exactly `d` entries.
- Output and work slices can be longer than the necessary length. The caller supplies the storage.
- `H` and the `rho0` of `qubit_relaxation` must be Hermitian within the specified rounding bound.
  Accepted Hermitian inputs use the lower triangle and the real diagonal.
- General evolution and observation functions accept finite matrices.
  They do not check positivity or trace one.
- Rates and `nbar` must be nonnegative. `coherent_ket` needs a finite `abs(alpha) <= 64`.
- `driven_qubit_steady_state` needs a strictly positive `gamma1`.
- Adaptive, qubit-relaxation and trajectory times must be nonnegative.
- RK4, exact evolution, propagators and general matrix exponentials accept any finite time.
- RK4 needs `1..=1_048_576` steps. The adaptive tolerance is in `[64*epsilon, 1/16]`.
- Each trajectory uniform must be finite and strictly between zero and one.

## Number types

The sealed `Float` trait supports `f32` and `f64`. Choose `Complex::<f32>` or `Complex::<f64>`.
Use the same type for rates, times and tolerances. All transcendental math uses `libm`.
The library allocates nothing and forbids unsafe code.

## Accuracy and validation

[The validation report](docs/validation-report.json) covers all 25 functions.
For each float type, it has 381 rows: 141 expected-error rows and 236 route X comparisons.

- Route O uses mpmath at 60 digits. Route S checks route O independently.
- Route X uses NumPy and SciPy in float64.
- Route P tests properties, for example trace and Hermiticity preservation.

Each row has a value bound: error <= `k * epsilon * scale`.
The report gives `worst_error` in units of `epsilon * scale`.
`k` is the largest bound factor for that function and type.
The route O check of RK4 checks the discrete RK4 method. Thus its bound excludes time-discretization error.
The adaptive bounds compare with exact evolution at the supplied tolerance.
These fixture results do not give a uniform physical accuracy guarantee.
[PLAN.md](PLAN.md) and [spec/](spec/) record the methods and bounds.

## Other languages

### Python

The Python package in `python/` (PyPI package `pyrmathlindblad`, `import pyrmathlindblad`) uses standard-library ctypes over the C library.
See [docs/python.md](docs/python.md) for setup, the API, threads and a checked example.

The repository of this crate also contains a binding over the C library for Python.
The package is `pyrmathlindblad` (`import pyrmathlindblad`). It uses a compiled pyo3 module, with a ctypes fallback.
Status: complete, not yet published. See [docs/python.md](docs/python.md).

- The unpublished Perl module `Math::RiceMath::Lindblad` in `perl/` binds the C library through FFI::Platypus; see [docs/perl.md](docs/perl.md).

### C

The repository of this crate also contains a C library over this crate in `capi/`.
It exports 85 functions: 41 numerical operations in `double` and `float`, and three helpers.
Status: complete, not yet published. See [docs/c-api.md](docs/c-api.md).

### WebAssembly and JavaScript

The repository of this crate also contains a binding of this crate for WebAssembly and JavaScript.
The module in `wasm/` has all 41 numerical operations in `f64` and `f32`, with a wrapper for Node and browsers.
Install with `npm install @ricemath/lindblad`.
Status: complete, not yet published. See [docs/wasm.md](docs/wasm.md).

### Go

The repository of this crate also contains a complete port for Go in `go/` (package `lindblad`, standard library only).
Install with `go get ricemath.com/lindblad@latest`. Reference: https://pkg.go.dev/ricemath.com/lindblad
Status: complete, not yet published. See [docs/go.md](docs/go.md).

### Perl

The repository of this crate also contains a binding over the C library for Perl.
Status: partial. See [perl/](perl/).

### Excel (Office add-in)

The repository of this crate also contains a binding over the C library for Excel, as an Office.js add-in with 41 functions.
Status: complete, not yet published. See [docs/excel.md](docs/excel.md).

### Excel (XLL add-in)

The repository of this crate also contains a binding over the C library for 64-bit Excel for Windows, as an XLL.
Status: complete, not yet published. See [docs/excel-xll.md](docs/excel-xll.md).

### MATLAB and Octave

The repository of this crate also contains a binding over the C library for MATLAB and Octave, through one MEX file.
Status: complete, not yet published. See [docs/matlab.md](docs/matlab.md).

## Citations and licence

The specifications record each citation below as `read: none`, with locator `missing`.
The exception is mpmath: its locator is the routes O and S of the generator (documentation only).
These are bibliographic attributions. No source text was read to derive the formulas.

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

NumPy 2.5.5 and SciPy 1.18.1 (BSD-3-Clause) supply the route X values.
See [PROVENANCE.md](PROVENANCE.md), [spec/](spec/) and [NOTICE](NOTICE) for the source records.
Licence: **MIT OR Apache-2.0**, as Cargo.toml declares.
