# ricemath-lindblad

**Languages:** [Rust](https://github.com/ricemath/ricemath-lindblad/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-lindblad/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-lindblad/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-lindblad/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-lindblad/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-lindblad/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#ada) | [Kotlin](https://github.com/ricemath/ricemath-lindblad/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-lindblad/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-lindblad/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-lindblad/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-lindblad/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-lindblad/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-lindblad/blob/main/cobol/README.md)

This library helps you work out how a small quantum system changes when it is not alone. Such a system leaks energy to its surroundings. For example, an atom in an excited state sends out light and falls to its ground state. The library takes a description of the system and gives you the state at a later time, or the state it settles into at the end. It also gives you a way to follow one random history of the system. Physicists, students and engineers who build quantum devices use it. A concrete example: you give it a two-level atom that decays at the rate 1. It tells you that after one unit of time the chance to find the atom still excited is about 0.37. The library works for `f32` and `f64` numbers. It uses no heap memory, and it has no other dependency.

This crate solves the Lindblad master equation for small dense open quantum systems.
It uses Liouvillian propagation, Runge-Kutta 4, Dormand-Prince 5(4) and quantum jump trajectories.
All formulas use `hbar = 1`.

- `no_std` (disable the default `std` feature).
- No allocation: the caller supplies all storage.
- No unsafe code in the default build. The optional feature `simd` uses unsafe code for the processor instructions, in `src/simd/` only.
- `f32` and `f64`.
- All transcendental math uses `libm`.

## Install

See [Worked examples](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/examples.md).

Run this command in your project:

```sh
cargo add ricemath-lindblad
```

Or add this line to the `[dependencies]` section of Cargo.toml:

```toml
ricemath-lindblad = "0.1"
```

- Supported Rust: version 1.85 or newer (edition 2024).
- Supported platforms: all platforms that Rust supports. The crate has no system dependency.
- For `no_std`, add `default-features = false` to the dependency. The default `std` feature is enabled.
- Import line: `use ricemath_lindblad::{Complex, Model, evolve_exact};` (the crate root exports every function).

The crate is available on crates.io.

### Optional SIMD feature

Enable `simd` in a checkout dependency:

```toml
ricemath-lindblad = { path = "../ricemath-lindblad", features = ["simd"] }
```

The feature is off by default. It adds AVX2 kernels on x86-64 for `bloch_state_batch` and `driven_qubit_steady_state_batch`
(measured faster than the scalar loop, see the benchmarks), and NEON kernels on ARM64.
`bloch_vector_batch` uses the scalar kernel on x86-64, because its AVX2 kernel was slower.
These kernels use `f64`. Other types and unsupported processors use the scalar kernel.
Each result has the same bits as a call to the scalar function for that element.
The kernels use no fused multiply-add and keep the scalar order of operations.
The feature compiles small unsafe blocks for the processor intrinsics.
See [the measured batch benchmarks](docs/benchmarks.md) for timings and the repeat command.

### Use from other languages

- Python: `pip install pyrmathlindblad`. See [docs/python.md](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/python.md).
- JavaScript and TypeScript: `npm install @ricemath/lindblad`. See [docs/wasm.md](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/wasm.md).
- Go: `go get ricemath.com/lindblad@v0.1.2`. Or build it from a checkout of the repository with `go build ./...` in the `go/` folder. See [docs/go.md](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/go.md).
- C, MATLAB and Octave, Excel: in the repository only, in no package registry. Build them from a checkout. See [docs/c-api.md](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/c-api.md), [docs/matlab.md](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/matlab.md), [docs/excel.md](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/excel.md).
- Perl: `cpanm Math::RiceMath::Lindblad@0.1.2`. If the registry does not have this version, build it from the source: see [docs/perl.md](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/perl.md) for the steps.

## Quick start

Each example in this page runs in a function that returns `Result<(), Box<dyn core::error::Error>>`.
The examples use `std` to print. The crate itself needs only `core`.
The first program evolves an excited qubit (a system with two levels) for one time unit at the decay rate one:

```rust
use ricemath_lindblad::{Complex, Model, evolve_exact};
let z = Complex::<f64>::zero();
let (h, lower) = ([z; 4], [z, Complex::one(), z, z]);
let model = Model::new(2, &h, &lower, &[1.0])?;
let rho0 = [z, z, z, Complex::one()];
let mut rho = [z; 4];
let mut work = [z; 512];
evolve_exact(&model, &rho0, 1.0, &mut rho, &mut work)?;
println!(
    "excited population: {:.6}",
    rho.iter().map(|c| c.re).last().unwrap_or(0.0),
);
```

Printed result:

```text
excited population: 0.367879
```

The second program gives an invalid size to `Model::new`. It shows the error:

```rust
use ricemath_lindblad::{Model};
let result = Model::<f64>::new(0, &[], &[], &[]);
if let Err(error) = result {
    println!("error: {error}");
}
```

Printed result:

```text
error: invalid input d: is outside its range
```

## Functions

Guides for common tasks:

- [Build a Lindblad generator, Liouvillian and effective Hamiltonian](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/guide/build-lindblad-generator.md).
- [Build ladder operators, thermal states and coherent states](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/guide/build-oscillator-states.md).
- [Compute expectation values, purity and Hermiticity defect](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/guide/compute-expectation-values.md).
- [Compute a complex matrix exponential by scaling and squaring](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/guide/compute-matrix-exponential.md).
- [Evolve a density matrix by a propagator, RK4 or Dormand-Prince](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/guide/evolve-density-matrix.md).
- [Solve a steady state by Gaussian elimination](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/guide/solve-lindblad-steady-state.md).
- [Compute qubit relaxation and optical Bloch steady states](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/guide/compute-qubit-relaxation.md).
- [Simulate quantum jump trajectories (Monte Carlo wave functions)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/guide/simulate-quantum-jump-trajectories.md).

The [guide index](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/guide/index.md) maps questions to pages.

The [guide index](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/guide/index.md) maps questions to pages.

Words to know:

- **State:** the full description of a quantum system at one time, kept as a matrix (the density matrix).
- **Density matrix:** a square table of complex numbers. Its diagonal holds the chances to find each level. Its total (the trace) is 1.
- **Complex number:** a number with a real part and an imaginary part.
- **Hermitian matrix:** a matrix that is equal to its own conjugate transpose. Energies and measurements use such matrices.
- **Hamiltonian:** the energy matrix of the system.
- **Jump operator:** a matrix that describes one way the system loses energy or information to its surroundings.
- **Rate:** how fast a loss channel acts, in 1 per unit time.
- **Lindblad equation:** the rule that gives how the state changes in time, with the energy matrix and the loss channels.
- **Liouvillian:** the Lindblad rule written as one large matrix that acts on the state written as a long vector.
- **Steady state:** the state that no longer changes.
- **Trace:** the sum of the diagonal entries of a matrix.
- **Purity:** a number that tells if a state is pure (1) or mixed (less than 1).
- **Eigenvalue and eigenvector:** a number and a direction that a matrix only scales and does not turn.
- **Entropy:** a number that tells how mixed a state is.
- **Fidelity:** a number that tells how close two states are.
- **Qubit:** a system with two levels.
- **Bloch vector:** three real numbers that give the state of a qubit as a point in a ball.
- **Kronecker product:** a way to join two matrices into one larger matrix.
- **Quantum jump trajectory:** one random history of a system, in which sudden jumps happen at random times.
- **Runge-Kutta:** a common way to follow a change in small time steps.
- **Matrix exponential:** e to the power of a matrix. It gives the exact change for a rule that stays the same in time.
- **Row by row:** a matrix is stored as one list. The first row comes first, then the second row, and so on.

The crate root re-exports all functions below. They return `Result<value, Error>`. A function that returns `()` writes its result into `out`.
Matrices are row-major `Complex<T>` slices. States and kets are dimensionless.
Let `U` be the inverse-time unit that you choose.
`H`, angular frequencies and rates have the unit `U`. Time has the unit `U^-1`.
Jump operators are dimensionless. The crate converts no units.
`Model` borrows `H`, consecutive `d*d` jump-operator blocks and their rates.
The qubit basis is ground, then excited. Oscillator basis index `n` is the Fock state `|n>`.

The index below lists every function. Each name links to its section.
- [`ExactNumber`](#ExactNumber): returns the accepted exact integer or ratio input forms.
- [`Fraction`](#Fraction): returns a reduced exact rational value with a positive denominator.
The error columns give the largest error found against an independent 60-digit calculation, in units of `eps * scale`, for f64 and f32.
The source is [docs/validation-report.json](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/validation-report.json). "not measured" means that no such comparison exists yet.

- [`lindblad_rhs`](#lindblad_rhs): returns writes `d rho/dt` (`U`); inputs Model (`H`, rates: `U`), `rho` (dimensionless). Lindblad commutator and dissipator. Stated range: Model::new: d in 1..=MAX_DIM. f64 error (`eps * scale`): 0.144. f32 error (`eps * scale`): 0.318.
- [`liouvillian`](#liouvillian): returns writes superoperator `S` (`U`); inputs Model (`H`, rates: `U`). `d² × d²`; row-major vectorization. Stated range: Model::new: d in 1..=MAX_DIM. f64 error (`eps * scale`): 0.128. f32 error (`eps * scale`): 0.343.
- [`effective_hamiltonian`](#effective_hamiltonian): returns writes `H_eff` (`U`); inputs Model (`H`, rates: `U`). `H - i sum gamma L†L / 2`. Stated range: Model::new: d in 1..=MAX_DIM. f64 error (`eps * scale`): 0.201. f32 error (`eps * scale`): 0.116.
- [`destroy`](#destroy): returns writes annihilation operator (dimensionless); inputs `d` (level count). Truncated Fock basis. Stated range: d in 1..=MAX_DIM (else InvalidInput d). f64 error (`eps * scale`): 0.000. f32 error (`eps * scale`): 0.283.
- [`create`](#create): returns writes creation operator (dimensionless); inputs `d` (level count). Transpose of `destroy`. Stated range: d in 1..=MAX_DIM (else InvalidInput d). f64 error (`eps * scale`): 0.000. f32 error (`eps * scale`): 0.283.
- [`number_operator`](#number_operator): returns writes occupation operator (dimensionless); inputs `d` (level count). Diagonal Fock occupations. Stated range: d in 1..=MAX_DIM (else InvalidInput d). f64 error (`eps * scale`): 0.000. f32 error (`eps * scale`): 0.000.
- [`thermal_state`](#thermal_state): returns writes normalized density matrix (dimensionless); inputs `d`, `nbar` (dimensionless mean occupation parameter). Thermal distribution, renormalized over the retained levels. Stated range: d in 1..=MAX_DIM (else InvalidInput d). f64 error (`eps * scale`): 0.500. f32 error (`eps * scale`): 0.600.
- [`coherent_ket`](#coherent_ket): returns writes normalized ket (dimensionless); inputs `d`, `alpha` (dimensionless complex amplitude). Coherent state, renormalized over the retained levels. Stated range: d in 1..=MAX_DIM (else InvalidInput d). f64 error (`eps * scale`): 0.875. f32 error (`eps * scale`): 1.365.
- [`expectation`](#expectation): returns complex `Tr(op rho)` (operator units); inputs `d`, `op` (operator units), `rho` (dimensionless). No Hermitian check. Stated range: d in 1..=MAX_DIM (else InvalidInput d). f64 error (`eps * scale`): 0.171. f32 error (`eps * scale`): 0.351.
- [`trace_of`](#trace_of): returns complex trace (input units); inputs `d`, `a` (matrix units). No normalization check. Stated range: d in 1..=MAX_DIM (else InvalidInput d). f64 error (`eps * scale`): 0.000. f32 error (`eps * scale`): 0.388.
- [`purity_of`](#purity_of): returns real `Tr(rho²)` (dimensionless for a state); inputs `d`, `rho` (dimensionless). Real part only; no positivity check. Stated range: d in 1..=MAX_DIM (else InvalidInput d). f64 error (`eps * scale`): 0.282. f32 error (`eps * scale`): 0.630.
- [`hermiticity_defect`](#hermiticity_defect): returns `max abs(a_ij - conj(a_ji))` (input units); inputs `d`, `a` (matrix units). Deviation from Hermiticity. Stated range: d in 1..=MAX_DIM (else InvalidInput d). f64 error (`eps * scale`): 0.000. f32 error (`eps * scale`): 0.210.
- [`complex_expm`](#complex_expm): returns writes `exp(t A)` (dimensionless); inputs `n`, `a` (`U`), `t` (`U^-1`). Scaling and squaring with a Taylor polynomial; `t A` must be dimensionless. Stated range: n in 1..=MAX_SUPER (else InvalidInput n). f64 error (`eps * scale`): 170.500. f32 error (`eps * scale`): 118.360.
- [`propagator`](#propagator): returns writes `exp(S t)` (dimensionless); inputs Model (`H`, rates: `U`), `t` (`U^-1`). Exponential propagation; negative time is permitted. Stated range: model as Model::new. f64 error (`eps * scale`): 2.500. f32 error (`eps * scale`): 5.473.
- [`evolve_exact`](#evolve_exact): returns writes `rho(t)` (dimensionless); inputs Model, `rho0` (dimensionless), `t` (`U^-1`). Numerical matrix exponential, with rounding error. Stated range: model as Model::new. f64 error (`eps * scale`): 2775.000. f32 error (`eps * scale`): 1599.748.
- [`evolve_rk4`](#evolve_rk4): returns writes approximate `rho(t)` (dimensionless); inputs Model, `rho0`, `t` (`U^-1`), `steps` (count). Classical fixed-step Runge-Kutta 4; negative time is permitted. Stated range: model as Model::new. f64 error (`eps * scale`): 2.500. f32 error (`eps * scale`): 1.264.
- [`evolve_adaptive`](#evolve_adaptive): returns writes `rho(t)`; returns accepted steps (count); inputs Model, `rho0`, `t` (`U^-1`), `tol` (dimensionless). Dormand-Prince 5(4) with step control. Stated range: model as Model::new. f64 error (`eps * scale`): 1651601581018.551. f32 error (`eps * scale`): 3076.383.
- [`steady_state`](#steady_state): returns writes trace-one `rho` (dimensionless); inputs Model (`H`, rates: `U`). Gaussian elimination with partial pivoting. Stated range: model as Model::new. f64 error (`eps * scale`): 1.250. f32 error (`eps * scale`): 0.512.
- [`qubit_relaxation`](#qubit_relaxation): returns writes qubit `rho(t)` (dimensionless); inputs `gamma1`, `gamma_phi`, `omega` (`U`), `rho0`, `t` (`U^-1`). Closed form; the coherence decay rate is `gamma1/2 + gamma_phi`. Stated range: gamma1, gamma_phi finite and >= 0. f64 error (`eps * scale`): 0.125. f32 error (`eps * scale`): 0.288.
- [`driven_qubit_steady_state`](#driven_qubit_steady_state): returns writes qubit steady state (dimensionless); inputs Rabi frequency, detuning, `gamma1`, `gamma_phi` (`U`). Optical Bloch closed form; needs `gamma1 > 0`. Stated range: gamma1, gamma_phi finite and >= 0. f64 error (`eps * scale`): 0.500. f32 error (`eps * scale`): 0.205.
- [`normalize_ket`](#normalize_ket): returns writes unit ket; returns original norm (dimensionless); inputs `d`, `psi` (dimensionless amplitudes). Scales before it calculates the norm. Stated range: d in 1..=MAX_DIM (else InvalidInput d). f64 error (`eps * scale`): 0.968. f32 error (`eps * scale`): 0.568.
- [`jump_probabilities`](#jump_probabilities): returns writes channel rates; returns their sum (`U`); inputs Model, `psi` (dimensionless). Rates, not probabilities; does not normalize `psi`. Stated range: d in 1..=MAX_DIM (else InvalidInput d). f64 error (`eps * scale`): 0.101. f32 error (`eps * scale`): 0.135.
- [`apply_jump`](#apply_jump): returns writes normalized post-jump ket (dimensionless); inputs Model, `which` (channel index), `psi` (dimensionless). Normalizes `L_which psi`. Stated range: d in 1..=MAX_DIM (else InvalidInput d). f64 error (`eps * scale`): 0.500. f32 error (`eps * scale`): 0.689.
- [`no_jump_evolve`](#no_jump_evolve): returns writes unnormalized ket; returns squared norm (dimensionless); inputs Model, `psi` (dimensionless), `t` (`U^-1`). Survival probability for a normalized start ket. Stated range: model as Model::new. f64 error (`eps * scale`): 2.000. f32 error (`eps * scale`): 1.673.
- [`jump_trajectory`](#jump_trajectory): returns writes normalized final ket; returns jumps (count); inputs Model, `psi0`, `t` (`U^-1`), uniforms (dimensionless). The caller supplies randomness and averages the trajectories. Stated range: model as Model::new. f64 error (`eps * scale`): 12.531. f32 error (`eps * scale`): 30.633.
- [`spin_x`](#spin_x): returns writes spin matrix `J_x` (hbar); inputs `d` (level count). Spin `j = (d-1)/2`; `d = 1` gives zero. Stated range: d in 1..=MAX_DIM (else InvalidInput d). f64 error (`eps * scale`): not measured. f32 error (`eps * scale`): not measured.
- [`spin_y`](#spin_y): returns writes spin matrix `J_y` (hbar); inputs `d` (level count). Spin `j = (d-1)/2`; `d = 1` gives zero. Stated range: d in 1..=MAX_DIM (else InvalidInput d). f64 error (`eps * scale`): not measured. f32 error (`eps * scale`): not measured.
- [`spin_z`](#spin_z): returns writes spin matrix `J_z` (hbar); inputs `d` (level count). Spin `j = (d-1)/2`; `d = 1` gives zero. Stated range: d in 1..=MAX_DIM (else InvalidInput d). f64 error (`eps * scale`): not measured. f32 error (`eps * scale`): not measured.
- [`spin_raise`](#spin_raise): returns writes spin raising matrix (hbar); inputs `d` (level count). Spin `j = (d-1)/2`; `d = 1` gives zero. Stated range: d in 1..=MAX_DIM (else InvalidInput d). f64 error (`eps * scale`): not measured. f32 error (`eps * scale`): not measured.
- [`spin_lower`](#spin_lower): returns writes spin lowering matrix (hbar); inputs `d` (level count). Spin `j = (d-1)/2`; `d = 1` gives zero. Stated range: d in 1..=MAX_DIM (else InvalidInput d). f64 error (`eps * scale`): not measured. f32 error (`eps * scale`): not measured.
- [`hermitian_eigenvalues`](#hermitian_eigenvalues): returns writes real eigenvalues (input units); inputs `d`, `a` (matrix units). Cyclic Jacobi method; Hermitian input. Stated range: d in 1..=MAX_DIM (else InvalidInput d). f64 error (`eps * scale`): not measured. f32 error (`eps * scale`): not measured.
- [`hermitian_eigensystem`](#hermitian_eigensystem): returns writes eigenvalues (input units) and eigenvectors (dimensionless); inputs `d`, `a` (matrix units). Cyclic Jacobi method; Hermitian input. Stated range: d in 1..=MAX_DIM (else InvalidInput d). f64 error (`eps * scale`): not measured. f32 error (`eps * scale`): not measured.
- [`von_neumann_entropy`](#von_neumann_entropy): returns `-Tr(rho ln rho)` (dimensionless, nats); inputs `d`, `rho` (dimensionless). A unit state of dimension one has entropy zero. Stated range: d in 1..=MAX_DIM (else InvalidInput d). f64 error (`eps * scale`): not measured. f32 error (`eps * scale`): not measured.
- [`trace_distance`](#trace_distance): returns trace distance (dimensionless); inputs `d`, `rho`, `sigma` (dimensionless). Identical states have distance zero. Stated range: d in 1..=MAX_DIM (else InvalidInput d). f64 error (`eps * scale`): not measured. f32 error (`eps * scale`): not measured.
- [`state_fidelity`](#state_fidelity): returns fidelity (dimensionless); inputs `d`, `rho`, `sigma` (dimensionless). Identical normalized states have fidelity one. Stated range: d in 1..=MAX_DIM (else InvalidInput d). f64 error (`eps * scale`): not measured. f32 error (`eps * scale`): not measured.
- [`qubit_thermal_relaxation`](#qubit_thermal_relaxation): returns writes qubit `rho(t)` (dimensionless); inputs `gamma1`, `gamma_phi`, `omega` (`U`), `rho0`, `t` (`U^-1`). Closed form with thermal relaxation. Stated range: rates finite and >= 0. f64 error (`eps * scale`): not measured. f32 error (`eps * scale`): not measured.
- [`bloch_vector`](#bloch_vector): returns writes Bloch coordinates (dimensionless); inputs `rho` (dimensionless qubit state). Coordinates in `[-1, 1]` for a density matrix. Stated range: qubit state of 4 entries. f64 error (`eps * scale`): not measured. f32 error (`eps * scale`): not measured.
- [`bloch_state`](#bloch_state): returns writes qubit `rho` (dimensionless); inputs `x`, `y`, `z` (dimensionless). Inverse of `bloch_vector`. Stated range: finite coordinates. f64 error (`eps * scale`): not measured. f32 error (`eps * scale`): not measured.
- [`two_time_correlation`](#two_time_correlation): returns complex two-time correlation (operator units); inputs Model, `tau` (`U^-1`), operators and `rho`. Quantum regression formula. Stated range: model as Model::new. f64 error (`eps * scale`): not measured. f32 error (`eps * scale`): not measured.
- [`correlation_series`](#correlation_series): returns writes a series of correlation values (operator units); inputs Model, `dtau` (`U^-1`), operators and `rho`. Quantum regression formula at equal steps. Stated range: model as Model::new. f64 error (`eps * scale`): not measured. f32 error (`eps * scale`): not measured.
- [`evolve_rk4_driven`](#evolve_rk4_driven): returns writes approximate `rho(t)` (dimensionless); inputs Model, `rho0`, `t` (`U^-1`), `steps` (count), periodic drive. Classical fixed-step Runge-Kutta 4 with a periodic drive. Stated range: model as Model::new. f64 error (`eps * scale`): not measured. f32 error (`eps * scale`): not measured.
| Cited source | Used for |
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

### `Model::new`

**In plain words:** Packs the energy matrix, the loss channels and their rates into one checked object. You need it before you evolve a state or look for a steady state.

- **Call:**

```rust,ignore
pub fn new(
    d: usize,
    h: &'a [Complex<T>],
    jumps: &'a [Complex<T>],
    rates: &'a [T],
) -> Result<Self, Error>;
```

- **Inputs:**

- `d` (`usize`, unit count): matrix size (a count, no unit). Limits: a whole number from 1 to 16.
- `h` (`&'a [Complex<T>]`, unit U): the energy matrix. Limits: `d*d` complex numbers, row by row, in angular frequency units (rad per unit time); it must be Hermitian (see Words to know).
- `jumps` (`&'a [Complex<T>]`, no unit): all jump matrices one after the other. Limits: `rates.len()*d*d` complex numbers, no unit.
- `rates` (`&'a [T]`, unit U): one rate for each jump matrix. Limits: in 1 per unit time, each at least 0.

- **Result:** `Result<Self, Error>`. A `Model` that borrows your slices.
- **Errors:**
  - `InvalidInput`: `d` is 0 or above 16. To correct it: Keep each value inside the limits in the Inputs table.
  - `InvalidInput`: `h` is not Hermitian or has a NaN or infinite entry. To correct it: Give finite numbers.
  - `InvalidInput`: A jump entry is NaN or infinite. To correct it: Give finite numbers.
  - `InvalidInput`: A rate is negative or not finite. To correct it: Give finite numbers.
- **Example:**

```rust
use ricemath_lindblad::{Complex, Model};
let z = Complex::<f64>::zero();
let (h, lower) = ([z; 4], [z, Complex::one(), z, z]);
let model = Model::new(2, &h, &lower, &[1.0])?;
println!("{} {}", model.dim(), model.jump_count());
```

Printed result:

```text
2 1
```

- **Method:** It checks each input and stores the slices; it copies nothing.

Types that the functions below use:

- `Complex<T>` is a complex number with two public fields. `re: T` is the real part. `im: T` is the imaginary part. Both fields have the unit of the number.
- `Model<'a, T>` holds the energy matrix, the jump matrices and the rates. It borrows your slices. Its fields are private. Use `Model::new` to make it. Use the `Model::` functions below to read it.
- `Error` is a non-exhaustive enum. `InvalidInput { name: &'static str, reason: &'static str }` names the first invalid argument and gives the reason. `NoValue { reason: &'static str }` says that the call has no valid value. `Error` implements `Display` and `core::error::Error`.
- `T` is `f32` or `f64` (the sealed `Float` trait). Every function works with both.

### `Model::dim`

**In plain words:** Tells you the size of the system. Use it when you only hold the model and need the size.

- **Call:**

```rust,ignore
pub fn dim(&self) -> usize;
```

- **Inputs:**

None. The function takes no input except the model.

- **Result:** `usize`. The size `d`, a whole number from 1 to 16.
- **Errors:**
  - None. This function never fails.
- **Example:**

```rust
use ricemath_lindblad::{Complex, Model};
let z = Complex::<f64>::zero();
let (h, lower) = ([z; 4], [z, Complex::one(), z, z]);
let model = Model::new(2, &h, &lower, &[1.0])?;
println!("{}", model.dim());
```

Printed result:

```text
2
```

- **Method:** It returns the stored size.

### `Model::jump_count`

**In plain words:** Tells you how many loss channels the model has. Use it to size the list that `jump_probabilities` fills.

- **Call:**

```rust,ignore
pub fn jump_count(&self) -> usize;
```

- **Inputs:**

None. The function takes no input except the model.

- **Result:** `usize`. The number of jump matrices, a whole number from 0 up.
- **Errors:**
  - None. This function never fails.
- **Example:**

```rust
use ricemath_lindblad::{Complex, Model};
let z = Complex::<f64>::zero();
let (h, lower) = ([z; 4], [z, Complex::one(), z, z]);
let model = Model::new(2, &h, &lower, &[1.0])?;
println!("{}", model.jump_count());
```

Printed result:

```text
1
```

- **Method:** It returns the stored count.

### `Model::hamiltonian`

**In plain words:** Gives you back the energy matrix that you put in. Use it to check what a model holds.

- **Call:**

```rust,ignore
pub fn hamiltonian(&self) -> &'a [Complex<T>];
```

- **Inputs:**

None. The function takes no input except the model.

- **Result:** `&'a [Complex<T>]`. The slice of `d*d` complex numbers, row by row.
- **Errors:**
  - None. This function never fails.
- **Example:**

```rust
use ricemath_lindblad::{Complex, Model};
let z = Complex::<f64>::zero();
let (h, lower) = ([z; 4], [z, Complex::one(), z, z]);
let model = Model::new(2, &h, &lower, &[1.0])?;
println!("{}", model.hamiltonian().len());
```

Printed result:

```text
4
```

- **Method:** It returns the stored slice.

### `Model::jump`

**In plain words:** Gives you one jump matrix of the model. Use it to check which channel has which number.

- **Call:**

```rust,ignore
pub fn jump(&self, k: usize) -> &'a [Complex<T>];
```

- **Inputs:**

- `k` (`usize`, unit count): the number of the jump matrix. Limits: from 0 to `jump_count - 1`.

- **Result:** `&'a [Complex<T>]`. The slice of `d*d` complex numbers, row by row.
- **Errors:**
  - `InvalidInput`: `k` is too large. The call stops the program, so check `k` first. To correct it: Keep each value inside the limits in the Inputs table.
- **Example:**

```rust
use ricemath_lindblad::{Complex, Model};
let z = Complex::<f64>::zero();
let (h, lower) = ([z; 4], [z, Complex::one(), z, z]);
let model = Model::new(2, &h, &lower, &[1.0])?;
println!(
    "{:.4?}",
    model.jump(0).iter().map(|c| c.re).collect::<Vec<_>>(),
);
```

Printed result:

```text
[0.0000, 1.0000, 0.0000, 0.0000]
```

- **Method:** It returns the slice at position `k`.

### `Model::rate`

**In plain words:** Gives you the rate of one loss channel. Use it to check the rates that a model holds.

- **Call:**

```rust,ignore
pub fn rate(&self, k: usize) -> T;
```

- **Inputs:**

- `k` (`usize`, unit count): the number of the jump matrix. Limits: from 0 to `jump_count - 1`.

- **Result:** `T`. The rate, in 1 per unit time.
- **Errors:**
  - `InvalidInput`: `k` is too large. The call stops the program, so check `k` first. To correct it: Keep each value inside the limits in the Inputs table.
- **Example:**

```rust
use ricemath_lindblad::{Complex, Model};
let z = Complex::<f64>::zero();
let (h, lower) = ([z; 4], [z, Complex::one(), z, z]);
let model = Model::new(2, &h, &lower, &[1.0])?;
println!("{}", model.rate(0));
```

Printed result:

```text
1
```

- **Method:** It returns the stored rate at position `k`.

### `lindblad_rhs`

**In plain words:** Tells you how fast each entry of a state changes right now. Use it when you write your own time-step loop.

- **Call:**

```rust,ignore
pub fn lindblad_rhs<T: Float>(
    model: &Model<'_, T>,
    rho: &[Complex<T>],
    out: &mut [Complex<T>],
    work: &mut [Complex<T>],
) -> Result<(), Error>;
```

- **Inputs:**

- `model` (`&Model<'_, T>`, unit see Model::new): the model. Limits: none stated.
- `rho` (`&[Complex<T>]`, no unit): the state. Limits: `d*d` complex numbers, trace 1 in normal use, all finite.
- `out` (`&mut [Complex<T>]`, unit as the result): room for `d*d` results. Limits: none stated.
- `work` (`&mut [Complex<T>]`, unit scratch): scratch space of complex numbers (the Rust docs give the size). Limits: none stated.

- **Result:** `Result<(), Error>`. `out` holds the rate of change of `rho`, per unit time.
- **Errors:**
  - `InvalidInput`: An input has a NaN or infinite entry, or `out` or `work` is too short. To correct it: Give a longer slice.
- **Example:**

```rust
use ricemath_lindblad::{Complex, Model, lindblad_rhs};
let z = Complex::<f64>::zero();
let (h, lower) = ([z; 4], [z, Complex::one(), z, z]);
let model = Model::new(2, &h, &lower, &[1.0])?;
let rho0 = [z, z, z, Complex::one()];
let mut out = [z; 4];
let mut work = [z; 512];
lindblad_rhs(&model, &rho0, &mut out, &mut work)?;
println!("{:.4?}", out.iter().map(|c| c.re).collect::<Vec<_>>());
```

Printed result:

```text
[1.0000, 0.0000, 0.0000, -1.0000]
```

- **Method:** It adds the energy term and one loss term for each jump matrix.

### `liouvillian`

**In plain words:** Builds one big matrix that does the same job as the rule above. Use it when you want to study the rule with linear algebra.

- **Call:**

```rust,ignore
pub fn liouvillian<T: Float>(
    model: &Model<'_, T>,
    out: &mut [Complex<T>],
    work: &mut [Complex<T>],
) -> Result<(), Error>;
```

- **Inputs:**

- `model` (`&Model<'_, T>`, unit see Model::new): the model. Limits: none stated.
- `out` (`&mut [Complex<T>]`, unit as the result): room for `d^2 * d^2` complex numbers. Limits: none stated.
- `work` (`&mut [Complex<T>]`, unit scratch): scratch space. Limits: none stated.

- **Result:** `Result<(), Error>`. The Liouvillian matrix, row by row, for the row-by-row layout of the state.
- **Errors:**
  - `InvalidInput`: `out` or `work` is too short. To correct it: Give a longer slice.
- **Example:**

```rust
use ricemath_lindblad::{Complex, Model, liouvillian};
let z = Complex::<f64>::zero();
let (h, lower) = ([z; 4], [z, Complex::one(), z, z]);
let model = Model::new(2, &h, &lower, &[1.0])?;
let mut out = [z; 16];
let mut work = [z; 512];
liouvillian(&model, &mut out, &mut work)?;
println!(
    "{:.4?}",
    out.iter().take(4).map(|c| c.re).collect::<Vec<_>>(),
);
```

Printed result:

```text
[0.0000, 0.0000, 0.0000, 1.0000]
```

- **Method:** It sums the Kronecker products (see Words to know) of the energy and jump matrices.

### `effective_hamiltonian`

**In plain words:** Gives the energy matrix with the losses added as a decay. Use it for quantum jump work.

- **Call:**

```rust,ignore
pub fn effective_hamiltonian<T: Float>(
    model: &Model<'_, T>,
    out: &mut [Complex<T>],
) -> Result<(), Error>;
```

- **Inputs:**

- `model` (`&Model<'_, T>`, unit see Model::new): the model. Limits: none stated.
- `out` (`&mut [Complex<T>]`, unit as the result): room for `d*d` complex numbers. Limits: none stated.

- **Result:** `Result<(), Error>`. The effective energy matrix (not Hermitian when a rate is above 0).
- **Errors:**
  - `InvalidInput`: `out` is too short. To correct it: Give a longer slice.
- **Example:**

```rust
use ricemath_lindblad::{Complex, Model, effective_hamiltonian};
let z = Complex::<f64>::zero();
let (h, lower) = ([z; 4], [z, Complex::one(), z, z]);
let model = Model::new(2, &h, &lower, &[1.0])?;
let mut out = [z; 4];
effective_hamiltonian(&model, &mut out)?;
println!("{:.4?}", out.iter().map(|c| c.im).collect::<Vec<_>>());
```

Printed result:

```text
[0.0000, -0.0000, 0.0000, -0.5000]
```

- **Method:** It subtracts half of i times each rate times jump-dagger-jump from the energy matrix.

### `destroy`

**In plain words:** Builds the matrix that removes one quantum from a mode. Use it as a loss channel or to build other operators.

- **Call:**

```rust,ignore
pub fn destroy<T: Float>(
    d: usize,
    out: &mut [Complex<T>],
) -> Result<(), Error>;
```

- **Inputs:**

- `d` (`usize`, unit count): matrix size (a count, no unit). Limits: a whole number from 1 to 16.
- `out` (`&mut [Complex<T>]`, unit as the result): room for `d*d` complex numbers. Limits: none stated.

- **Result:** `Result<(), Error>`. `out` holds the matrix, row by row.
- **Errors:**
  - `InvalidInput`: `d` is 0 or above 16, or `out` is too short. To correct it: Give a longer slice.
- **Example:**

```rust
use ricemath_lindblad::{Complex, destroy};
let z = Complex::<f64>::zero();
let mut out = [z; 9];
destroy(3, &mut out)?;
println!("{:.4?}", out.iter().map(|c| c.re).collect::<Vec<_>>());
```

Printed result:

```text
[0.0000, 1.0000, 0.0000, 0.0000, 0.0000, 1.4142, 0.0000, 0.0000, 0.0000]
```

- **Method:** It puts the square root of n on the line just above the diagonal.

### `create`

**In plain words:** Builds the matrix that adds one quantum to a mode. Use it with `destroy` to build drive terms.

- **Call:**

```rust,ignore
pub fn create<T: Float>(
    d: usize,
    out: &mut [Complex<T>],
) -> Result<(), Error>;
```

- **Inputs:**

- `d` (`usize`, unit count): matrix size (a count, no unit). Limits: a whole number from 1 to 16.
- `out` (`&mut [Complex<T>]`, unit as the result): room for `d*d` complex numbers. Limits: none stated.

- **Result:** `Result<(), Error>`. `out` holds the matrix, row by row.
- **Errors:**
  - `InvalidInput`: `d` is 0 or above 16, or `out` is too short. To correct it: Give a longer slice.
- **Example:**

```rust
use ricemath_lindblad::{Complex, create};
let z = Complex::<f64>::zero();
let mut out = [z; 9];
create(3, &mut out)?;
println!("{:.4?}", out.iter().map(|c| c.re).collect::<Vec<_>>());
```

Printed result:

```text
[0.0000, 0.0000, 0.0000, 1.0000, 0.0000, 0.0000, 0.0000, 1.4142, 0.0000]
```

- **Method:** It puts the square root of n on the line just below the diagonal.

### `number_operator`

**In plain words:** Builds the matrix that counts the quanta. Use it to read the mean number of quanta with `expectation`.

- **Call:**

```rust,ignore
pub fn number_operator<T: Float>(
    d: usize,
    out: &mut [Complex<T>],
) -> Result<(), Error>;
```

- **Inputs:**

- `d` (`usize`, unit count): matrix size (a count, no unit). Limits: a whole number from 1 to 16.
- `out` (`&mut [Complex<T>]`, unit as the result): room for `d*d` complex numbers. Limits: none stated.

- **Result:** `Result<(), Error>`. `out` holds the matrix, row by row.
- **Errors:**
  - `InvalidInput`: `d` is 0 or above 16, or `out` is too short. To correct it: Give a longer slice.
- **Example:**

```rust
use ricemath_lindblad::{Complex, number_operator};
let z = Complex::<f64>::zero();
let mut out = [z; 9];
number_operator(3, &mut out)?;
println!("{:.4?}", out.iter().map(|c| c.re).collect::<Vec<_>>());
```

Printed result:

```text
[0.0000, 0.0000, 0.0000, 0.0000, 1.0000, 0.0000, 0.0000, 0.0000, 2.0000]
```

- **Method:** It puts 0, 1, 2 and so on on the diagonal.

### `thermal_state`

**In plain words:** Builds the state of a mode in heat balance. Use it as a start state, or to compare with a steady state.

- **Call:**

```rust,ignore
pub fn thermal_state<T: Float>(
    d: usize,
    nbar: T,
    out: &mut [Complex<T>],
) -> Result<(), Error>;
```

- **Inputs:**

- `d` (`usize`, unit count): matrix size (a count, no unit). Limits: a whole number from 1 to 16.
- `nbar` (`T`, no unit): the mean number of quanta (no unit). Limits: finite, at least 0.
- `out` (`&mut [Complex<T>]`, unit as the result): room for `d*d` complex numbers. Limits: none stated.

- **Result:** `Result<(), Error>`. `out` holds a diagonal matrix with trace 1.
- **Errors:**
  - `InvalidInput`: `d` is 0 or above 16, `nbar` is negative or not finite, or `out` is too short. To correct it: Give a longer slice.
- **Example:**

```rust
use ricemath_lindblad::{Complex, thermal_state};
let z = Complex::<f64>::zero();
let mut out = [z; 9];
thermal_state(3, 0.5, &mut out)?;
println!(
    "{:.4?}",
    out.iter().step_by(4).map(|c| c.re).collect::<Vec<_>>(),
);
```

Printed result:

```text
[0.6923, 0.2308, 0.0769]
```

- **Method:** It uses weights q^n with q = nbar/(1+nbar) and scales them to sum 1.

### `coherent_ket`

**In plain words:** Builds the state of a mode that acts most like a classical wave. Use it as a start state.

- **Call:**

```rust,ignore
pub fn coherent_ket<T: Float>(
    d: usize,
    alpha: Complex<T>,
    out: &mut [Complex<T>],
) -> Result<(), Error>;
```

- **Inputs:**

- `d` (`usize`, unit count): matrix size (a count, no unit). Limits: a whole number from 1 to 16.
- `alpha` (`Complex<T>`, no unit): a complex number. Limits: finite, with size at most 64.
- `out` (`&mut [Complex<T>]`, unit as the result): room for `d` complex numbers. Limits: none stated.

- **Result:** `Result<(), Error>`. `out` holds a vector with length 1.
- **Errors:**
  - `InvalidInput`: `d` is 0 or above 16, `alpha` is not finite or larger than 64, or `out` is too short. To correct it: Give a longer slice.
- **Example:**

```rust
use ricemath_lindblad::{Complex, coherent_ket};
let z = Complex::<f64>::zero();
let mut out = [z; 3];
coherent_ket(3, Complex { re: 0.5, im: 0.0 }, &mut out)?;
println!("{:.4?}", out.iter().map(|c| c.re).collect::<Vec<_>>());
```

Printed result:

```text
[0.8835, 0.4417, 0.1562]
```

- **Method:** It uses alpha^n / sqrt(n!) and scales the vector to length 1 over the `d` levels.

### `spin_z`

**In plain words:** Builds the spin matrix for the z direction, for spin j = (d-1)/2. Use it as an energy term in a magnetic field.

- **Call:**

```rust,ignore
pub fn spin_z<T: Float>(
    d: usize,
    out: &mut [Complex<T>],
) -> Result<(), Error>;
```

- **Inputs:**

- `d` (`usize`, unit count): matrix size (a count, no unit). Limits: a whole number from 1 to 16.
- `out` (`&mut [Complex<T>]`, unit as the result): room for `d*d` complex numbers. Limits: none stated.

- **Result:** `Result<(), Error>`. `out` holds the matrix, row by row.
- **Errors:**
  - `InvalidInput`: `d` is 0 or above 16, or `out` is too short. To correct it: Give a longer slice.
- **Example:**

```rust
use ricemath_lindblad::{Complex, spin_z};
let z = Complex::<f64>::zero();
let mut out = [z; 9];
spin_z(3, &mut out)?;
println!(
    "{:.4?}",
    out.iter().step_by(4).map(|c| c.re).collect::<Vec<_>>(),
);
```

Printed result:

```text
[-1.0000, 0.0000, 1.0000]
```

- **Method:** It puts the values from -j to +j on the diagonal.

### `spin_raise`

**In plain words:** Builds the spin matrix that raises the spin value by one step. Use it to build `spin_x` and `spin_y`, or as a drive.

- **Call:**

```rust,ignore
pub fn spin_raise<T: Float>(
    d: usize,
    out: &mut [Complex<T>],
) -> Result<(), Error>;
```

- **Inputs:**

- `d` (`usize`, unit count): matrix size (a count, no unit). Limits: a whole number from 1 to 16.
- `out` (`&mut [Complex<T>]`, unit as the result): room for `d*d` complex numbers. Limits: none stated.

- **Result:** `Result<(), Error>`. `out` holds the matrix, row by row.
- **Errors:**
  - `InvalidInput`: `d` is 0 or above 16, or `out` is too short. To correct it: Give a longer slice.
- **Example:**

```rust
use ricemath_lindblad::{Complex, spin_raise};
let z = Complex::<f64>::zero();
let mut out = [z; 9];
spin_raise(3, &mut out)?;
println!("{:.4?}", out.iter().map(|c| c.re).collect::<Vec<_>>());
```

Printed result:

```text
[0.0000, 0.0000, 0.0000, 1.4142, 0.0000, 0.0000, 0.0000, 1.4142, 0.0000]
```

- **Method:** It fills the line below the diagonal with sqrt((k+1)(d-1-k)).

### `spin_lower`

**In plain words:** Builds the spin matrix that lowers the spin value by one step. Use it as a loss channel for a spin.

- **Call:**

```rust,ignore
pub fn spin_lower<T: Float>(
    d: usize,
    out: &mut [Complex<T>],
) -> Result<(), Error>;
```

- **Inputs:**

- `d` (`usize`, unit count): matrix size (a count, no unit). Limits: a whole number from 1 to 16.
- `out` (`&mut [Complex<T>]`, unit as the result): room for `d*d` complex numbers. Limits: none stated.

- **Result:** `Result<(), Error>`. `out` holds the matrix, row by row.
- **Errors:**
  - `InvalidInput`: `d` is 0 or above 16, or `out` is too short. To correct it: Give a longer slice.
- **Example:**

```rust
use ricemath_lindblad::{Complex, spin_lower};
let z = Complex::<f64>::zero();
let mut out = [z; 9];
spin_lower(3, &mut out)?;
println!("{:.4?}", out.iter().map(|c| c.re).collect::<Vec<_>>());
```

Printed result:

```text
[0.0000, 1.4142, 0.0000, 0.0000, 0.0000, 1.4142, 0.0000, 0.0000, 0.0000]
```

- **Method:** It is the transpose of `spin_raise`.

### `spin_x`

**In plain words:** Builds the spin matrix for the x direction. Use it as a drive term.

- **Call:**

```rust,ignore
pub fn spin_x<T: Float>(
    d: usize,
    out: &mut [Complex<T>],
) -> Result<(), Error>;
```

- **Inputs:**

- `d` (`usize`, unit count): matrix size (a count, no unit). Limits: a whole number from 1 to 16.
- `out` (`&mut [Complex<T>]`, unit as the result): room for `d*d` complex numbers. Limits: none stated.

- **Result:** `Result<(), Error>`. `out` holds the matrix, row by row.
- **Errors:**
  - `InvalidInput`: `d` is 0 or above 16, or `out` is too short. To correct it: Give a longer slice.
- **Example:**

```rust
use ricemath_lindblad::{Complex, spin_x};
let z = Complex::<f64>::zero();
let mut out = [z; 9];
spin_x(3, &mut out)?;
println!("{:.4?}", out.iter().map(|c| c.re).collect::<Vec<_>>());
```

Printed result:

```text
[0.0000, 0.7071, 0.0000, 0.7071, 0.0000, 0.7071, 0.0000, 0.7071, 0.0000]
```

- **Method:** It is half of the sum of `spin_raise` and `spin_lower`.

### `spin_y`

**In plain words:** Builds the spin matrix for the y direction. Use it as a drive term.

- **Call:**

```rust,ignore
pub fn spin_y<T: Float>(
    d: usize,
    out: &mut [Complex<T>],
) -> Result<(), Error>;
```

- **Inputs:**

- `d` (`usize`, unit count): matrix size (a count, no unit). Limits: a whole number from 1 to 16.
- `out` (`&mut [Complex<T>]`, unit as the result): room for `d*d` complex numbers. Limits: none stated.

- **Result:** `Result<(), Error>`. `out` holds the matrix, row by row.
- **Errors:**
  - `InvalidInput`: `d` is 0 or above 16, or `out` is too short. To correct it: Give a longer slice.
- **Example:**

```rust
use ricemath_lindblad::{Complex, spin_y};
let z = Complex::<f64>::zero();
let mut out = [z; 9];
spin_y(3, &mut out)?;
println!("{:.4?}", out.iter().map(|c| c.im).collect::<Vec<_>>());
```

Printed result:

```text
[0.0000, 0.7071, 0.0000, -0.7071, 0.0000, 0.7071, 0.0000, -0.7071, 0.0000]
```

- **Method:** It is the difference of `spin_raise` and `spin_lower`, divided by 2i.

### `expectation`

**In plain words:** Tells you the average value that a measurement gives on a state. Use it to read out a number such as the mean energy.

- **Call:**

```rust,ignore
pub fn expectation<T: Float>(
    d: usize,
    op: &[Complex<T>],
    rho: &[Complex<T>],
) -> Result<Complex<T>, Error>;
```

- **Inputs:**

- `d` (`usize`, unit count): matrix size (a count, no unit). Limits: a whole number from 1 to 16.
- `op` (`&[Complex<T>]`, unit operator units): the measurement matrix. Limits: `d*d` complex numbers.
- `rho` (`&[Complex<T>]`, no unit): the state. Limits: `d*d` complex numbers.

- **Result:** `Result<Complex<T>, Error>`. One complex number, Tr(op rho). For a Hermitian `op` the imaginary part is near 0.
- **Errors:**
  - `InvalidInput`: `d` is 0 or above 16, or an entry is NaN or infinite. To correct it: Give finite numbers.
- **Example:**

```rust
use ricemath_lindblad::{Complex, expectation, number_operator};
let z = Complex::<f64>::zero();
let mut n = [z; 4];
number_operator(2, &mut n)?;
let rho = [z, z, z, Complex::one()];
let value = expectation(2, &n, &rho)?;
println!("{:.4} {:.4}", value.re, value.im);
```

Printed result:

```text
1.0000 0.0000
```

- **Method:** It sums op[i][j] times rho[j][i].

### `trace_of`

**In plain words:** Tells you the total of the diagonal. Use it to check that a state still has total 1.

- **Call:**

```rust,ignore
pub fn trace_of<T: Float>(
    d: usize,
    a: &[Complex<T>],
) -> Result<Complex<T>, Error>;
```

- **Inputs:**

- `d` (`usize`, unit count): matrix size (a count, no unit). Limits: a whole number from 1 to 16.
- `a` (`&[Complex<T>]`, unit matrix units): a matrix. Limits: `d*d` complex numbers.

- **Result:** `Result<Complex<T>, Error>`. One complex number.
- **Errors:**
  - `InvalidInput`: `d` is 0 or above 16, or an entry is NaN or infinite. To correct it: Give finite numbers.
- **Example:**

```rust
use ricemath_lindblad::{Complex, trace_of};
let z = Complex::<f64>::zero();
let rho = [Complex::real(0.25), z, z, Complex::real(0.75)];
println!("{:.4}", trace_of(2, &rho)?.re);
```

Printed result:

```text
1.0000
```

- **Method:** It sums the diagonal.

### `hermiticity_defect`

**In plain words:** Tells you how far a matrix is from being Hermitian. Use it to find rounding damage in a state.

- **Call:**

```rust,ignore
pub fn hermiticity_defect<T: Float>(
    d: usize,
    a: &[Complex<T>],
) -> Result<T, Error>;
```

- **Inputs:**

- `d` (`usize`, unit count): matrix size (a count, no unit). Limits: a whole number from 1 to 16.
- `a` (`&[Complex<T>]`, unit matrix units): a matrix. Limits: `d*d` complex numbers.

- **Result:** `Result<T, Error>`. A real number at least 0; 0 means Hermitian.
- **Errors:**
  - `InvalidInput`: `d` is 0 or above 16, or an entry is NaN or infinite. To correct it: Give finite numbers.
- **Example:**

```rust
use ricemath_lindblad::{Complex, hermiticity_defect};
let z = Complex::<f64>::zero();
let a = [z, Complex::one(), z, z];
println!("{:.4}", hermiticity_defect(2, &a)?);
```

Printed result:

```text
1.0000
```

- **Method:** It takes the largest size of a[i][j] minus the conjugate of a[j][i].

### `purity_of`

**In plain words:** Tells you if a state is pure or mixed. 1 means pure; a lower number means more mixed.

- **Call:**

```rust,ignore
pub fn purity_of<T: Float>(
    d: usize,
    rho: &[Complex<T>],
) -> Result<T, Error>;
```

- **Inputs:**

- `d` (`usize`, unit count): matrix size (a count, no unit). Limits: a whole number from 1 to 16.
- `rho` (`&[Complex<T>]`, no unit): the state. Limits: `d*d` complex numbers.

- **Result:** `Result<T, Error>`. A real number, 1/d to 1 for a true state.
- **Errors:**
  - `InvalidInput`: `d` is 0 or above 16, or an entry is NaN or infinite. To correct it: Give finite numbers.
- **Example:**

```rust
use ricemath_lindblad::{Complex, purity_of};
let z = Complex::<f64>::zero();
let half = Complex::real(0.5);
let rho = [half, z, z, half];
println!("{:.4}", purity_of(2, &rho)?);
```

Printed result:

```text
0.5000
```

- **Method:** It sums rho[i][j] times rho[j][i] and takes the real part.

### `hermitian_eigenvalues`

**In plain words:** Gives the basic energy-like numbers of a Hermitian matrix, smallest first. Use it to see the spectrum.

- **Call:**

```rust,ignore
pub fn hermitian_eigenvalues<T: Float>(
    d: usize,
    a: &[Complex<T>],
    out: &mut [T],
    work: &mut [Complex<T>],
) -> Result<(), Error>;
```

- **Inputs:**

- `d` (`usize`, unit count): matrix size (a count, no unit). Limits: a whole number from 1 to 16.
- `a` (`&[Complex<T>]`, unit matrix units): a Hermitian matrix. Limits: `d*d` complex numbers.
- `out` (`&mut [T]`, unit as the result): room for `d` real numbers. Limits: none stated.
- `work` (`&mut [Complex<T>]`, unit scratch): scratch space of `d*d` complex numbers. Limits: none stated.

- **Result:** `Result<(), Error>`. `out` holds the eigenvalues in rising order.
- **Errors:**
  - `InvalidInput`: `d` is 0 or above 16. To correct it: Keep each value inside the limits in the Inputs table.
  - `InvalidInput`: `a` is not Hermitian or has a NaN or infinite entry. To correct it: Give finite numbers.
  - `InvalidInput`: A slice is too short. To correct it: Give a longer slice.
  - `InvalidInput`: The method does not converge. To correct it: Keep each value inside the limits in the Inputs table.
- **Example:**

```rust
use ricemath_lindblad::{Complex, hermitian_eigenvalues, spin_x};
let z = Complex::<f64>::zero();
let mut a = [z; 4];
spin_x(2, &mut a)?;
let (mut values, mut work) = ([0.0_f64; 2], [z; 64]);
hermitian_eigenvalues(2, &a, &mut values, &mut work)?;
println!("{:.4?}", values);
```

Printed result:

```text
[-0.5000, 0.5000]
```

- **Method:** It uses the cyclic Jacobi method with at most 64 sweeps.

### `hermitian_eigensystem`

**In plain words:** Gives the eigenvalues and the matching eigenvectors of a Hermitian matrix. Use it when you need the directions too.

- **Call:**

```rust,ignore
pub fn hermitian_eigensystem<T: Float>(
    d: usize,
    a: &[Complex<T>],
    values: &mut [T],
    vectors: &mut [Complex<T>],
    work: &mut [Complex<T>],
) -> Result<(), Error>;
```

- **Inputs:**

- `d` (`usize`, unit count): matrix size (a count, no unit). Limits: a whole number from 1 to 16.
- `a` (`&[Complex<T>]`, unit matrix units): a Hermitian matrix. Limits: `d*d` complex numbers.
- `values` (`&mut [T]`, unit input units): room for `d` real numbers. Limits: none stated.
- `vectors` (`&mut [Complex<T>]`, no unit): room for `d*d` complex numbers. Limits: none stated.
- `work` (`&mut [Complex<T>]`, unit scratch): scratch space of `d*d` complex numbers. Limits: none stated.

- **Result:** `Result<(), Error>`. `values` in rising order; column k of `vectors` belongs to value k.
- **Errors:**
  - `InvalidInput`: The same causes as `hermitian_eigenvalues`, or `vectors` is too short. To correct it: Give a longer slice.
- **Example:**

```rust
use ricemath_lindblad::{Complex, hermitian_eigensystem, spin_x};
let z = Complex::<f64>::zero();
let mut a = [z; 4];
spin_x(2, &mut a)?;
let (mut values, mut vectors, mut work) =
    ([0.0_f64; 2], [z; 4], [z; 64]);
hermitian_eigensystem(2, &a, &mut values, &mut vectors, &mut work)?;
println!("{:.4?}", values);
```

Printed result:

```text
[-0.5000, 0.5000]
```

- **Method:** It uses the cyclic Jacobi method and keeps the rotations.

### `von_neumann_entropy`

**In plain words:** Tells you how mixed a state is, in one number. 0 means pure; larger means more mixed.

- **Call:**

```rust,ignore
pub fn von_neumann_entropy<T: Float>(
    d: usize,
    rho: &[Complex<T>],
    work: &mut [Complex<T>],
) -> Result<T, Error>;
```

- **Inputs:**

- `d` (`usize`, unit count): matrix size (a count, no unit). Limits: a whole number from 1 to 16.
- `rho` (`&[Complex<T>]`, no unit): the state. Limits: Hermitian, `d*d` complex numbers.
- `work` (`&mut [Complex<T>]`, unit scratch): scratch space of `d*d + d` complex numbers. Limits: none stated.

- **Result:** `Result<T, Error>`. A real number from 0 to ln(d), in natural units.
- **Errors:**
  - `InvalidInput`: `d` is 0 or above 16. To correct it: Keep each value inside the limits in the Inputs table.
  - `InvalidInput`: `rho` is not Hermitian or has a NaN or infinite entry. To correct it: Give finite numbers.
  - `InvalidInput`: `work` is too short. To correct it: Give a longer slice.
  - `InvalidInput`: The method does not converge. To correct it: Keep each value inside the limits in the Inputs table.
- **Example:**

```rust
use ricemath_lindblad::{Complex, von_neumann_entropy};
let z = Complex::<f64>::zero();
let half = Complex::real(0.5);
let rho = [half, z, z, half];
let mut work = [z; 64];
println!("{:.4}", von_neumann_entropy(2, &rho, &mut work)?);
```

Printed result:

```text
0.6931
```

- **Method:** It finds the eigenvalues and sums minus lambda times ln(lambda).

### `trace_distance`

**In plain words:** Tells you how well you can tell two states apart. 0 means equal; 1 means fully different.

- **Call:**

```rust,ignore
pub fn trace_distance<T: Float>(
    d: usize,
    rho: &[Complex<T>],
    sigma: &[Complex<T>],
    work: &mut [Complex<T>],
) -> Result<T, Error>;
```

- **Inputs:**

- `d` (`usize`, unit count): matrix size (a count, no unit). Limits: a whole number from 1 to 16.
- `rho` (`&[Complex<T>]`, no unit): two Hermitian states. Limits: `d*d` complex numbers each.
- `sigma` (`&[Complex<T>]`, no unit): two Hermitian states. Limits: `d*d` complex numbers each.
- `work` (`&mut [Complex<T>]`, unit scratch): scratch space of `d*d + d` complex numbers. Limits: none stated.

- **Result:** `Result<T, Error>`. A real number from 0 to 1 for true states.
- **Errors:**
  - `InvalidInput`: `d` is 0 or above 16. To correct it: Keep each value inside the limits in the Inputs table.
  - `InvalidInput`: An input is not Hermitian or has a NaN or infinite entry. To correct it: Give finite numbers.
  - `InvalidInput`: `work` is too short. To correct it: Give a longer slice.
  - `InvalidInput`: The method does not converge. To correct it: Keep each value inside the limits in the Inputs table.
- **Example:**

```rust
use ricemath_lindblad::{Complex, trace_distance};
let z = Complex::<f64>::zero();
let half = Complex::real(0.5);
let (rho, sigma) = ([Complex::one(), z, z, z], [half, z, z, half]);
let mut work = [z; 64];
println!("{:.4}", trace_distance(2, &rho, &sigma, &mut work)?);
```

Printed result:

```text
0.5000
```

- **Method:** It takes half of the sum of the sizes of the eigenvalues of rho minus sigma.

### `state_fidelity`

**In plain words:** Tells you how close two states are. 1 means equal; 0 means fully different.

- **Call:**

```rust,ignore
pub fn state_fidelity<T: Float>(
    d: usize,
    rho: &[Complex<T>],
    sigma: &[Complex<T>],
    work: &mut [Complex<T>],
) -> Result<T, Error>;
```

- **Inputs:**

- `d` (`usize`, unit count): matrix size (a count, no unit). Limits: a whole number from 1 to 16.
- `rho` (`&[Complex<T>]`, no unit): two Hermitian states. Limits: `d*d` complex numbers each.
- `sigma` (`&[Complex<T>]`, no unit): two Hermitian states. Limits: `d*d` complex numbers each.
- `work` (`&mut [Complex<T>]`, unit scratch): scratch space of `4*d*d` complex numbers. Limits: none stated.

- **Result:** `Result<T, Error>`. A real number from 0 to 1 for true states (the squared Uhlmann fidelity).
- **Errors:**
  - `InvalidInput`: `d` is 0 or above 16. To correct it: Keep each value inside the limits in the Inputs table.
  - `InvalidInput`: An input is not Hermitian or has a NaN or infinite entry. To correct it: Give finite numbers.
  - `InvalidInput`: `work` is too short. To correct it: Give a longer slice.
  - `InvalidInput`: The method does not converge. To correct it: Keep each value inside the limits in the Inputs table.
- **Example:**

```rust
use ricemath_lindblad::{Complex, state_fidelity};
let z = Complex::<f64>::zero();
let half = Complex::real(0.5);
let (rho, sigma) = ([Complex::one(), z, z, z], [half, z, z, half]);
let mut work = [z; 64];
println!("{:.4}", state_fidelity(2, &rho, &sigma, &mut work)?);
```

Printed result:

```text
0.5000
```

- **Method:** It computes the square of the sum of the square roots of the eigenvalues of sqrt(rho) sigma sqrt(rho).

### `complex_expm`

**In plain words:** Computes e to the power of a matrix times a number. Use it for exact evolution or for your own linear systems.

- **Call:**

```rust,ignore
pub fn complex_expm<T: Float>(
    n: usize,
    a: &[Complex<T>],
    t: T,
    out: &mut [Complex<T>],
    work: &mut [Complex<T>],
) -> Result<(), Error>;
```

- **Inputs:**

- `n` (`usize`, unit count): matrix size. Limits: a whole number from 1 to 256.
- `a` (`&[Complex<T>]`, unit matrix units): a matrix. Limits: `n*n` complex numbers, all finite.
- `t` (`T`, unit U^-1 (time)): a real number. Limits: finite, any sign.
- `out` (`&mut [Complex<T>]`, unit as the result): room for `n*n` complex numbers. Limits: none stated.
- `work` (`&mut [Complex<T>]`, unit scratch): scratch space (the Rust docs give the size). Limits: none stated.

- **Result:** `Result<(), Error>`. `out` holds exp(t a).
- **Errors:**
  - `InvalidInput`: `n` is 0 or above 256. To correct it: Keep each value inside the limits in the Inputs table.
  - `InvalidInput`: `a` or `t` is not finite. To correct it: Give finite numbers.
  - `InvalidInput`: A slice is too short. To correct it: Give a longer slice.
  - `NoValue`: The size of t a or of the result overflows. To correct it: Use smaller times or smaller rates.
- **Example:**

```rust
use ricemath_lindblad::{Complex, complex_expm};
let z = Complex::<f64>::zero();
let a = [z, z, z, Complex::real(-1.0)];
let mut out = [z; 4];
let mut work = [z; 512];
complex_expm(2, &a, 1.0, &mut out, &mut work)?;
println!(
    "{:.4?}",
    out.iter().step_by(3).map(|c| c.re).collect::<Vec<_>>(),
);
```

Printed result:

```text
[1.0000, 0.3679]
```

- **Method:** It scales the matrix down, sums a Taylor polynomial and squares the result back.

### `propagator`

**In plain words:** Builds the matrix that moves any state forward by a time t. Use it when you move many states by the same time.

- **Call:**

```rust,ignore
pub fn propagator<T: Float>(
    model: &Model<'_, T>,
    t: T,
    out: &mut [Complex<T>],
    work: &mut [Complex<T>],
) -> Result<(), Error>;
```

- **Inputs:**

- `model` (`&Model<'_, T>`, unit see Model::new): the model. Limits: none stated.
- `t` (`T`, unit U^-1 (time)): time. Limits: finite, any sign.
- `out` (`&mut [Complex<T>]`, unit as the result): room for `d^2 * d^2` complex numbers. Limits: none stated.
- `work` (`&mut [Complex<T>]`, unit scratch): scratch space. Limits: none stated.

- **Result:** `Result<(), Error>`. The matrix exp(S t) of the Liouvillian S.
- **Errors:**
  - `InvalidInput`: `t` is not finite. To correct it: Give finite numbers.
  - `InvalidInput`: A slice is too short. To correct it: Give a longer slice.
  - `NoValue`: The result overflows. To correct it: Use smaller times or smaller rates.
- **Example:**

```rust
use ricemath_lindblad::{Complex, Model, propagator};
let z = Complex::<f64>::zero();
let (h, lower) = ([z; 4], [z, Complex::one(), z, z]);
let model = Model::new(2, &h, &lower, &[1.0])?;
let mut out = [z; 16];
let mut work = [z; 512];
propagator(&model, 1.0, &mut out, &mut work)?;
println!(
    "{:.4?}",
    out.iter().step_by(5).map(|c| c.re).collect::<Vec<_>>(),
);
```

Printed result:

```text
[1.0000, 0.6065, 0.6065, 0.3679]
```

- **Method:** It takes the matrix exponential of the Liouvillian times t.

### `evolve_exact`

**In plain words:** Gives the state after a time t, with no step error. Use it for small systems when you want the best answer.

- **Call:**

```rust,ignore
pub fn evolve_exact<T: Float>(
    model: &Model<'_, T>,
    rho0: &[Complex<T>],
    t: T,
    out: &mut [Complex<T>],
    work: &mut [Complex<T>],
) -> Result<(), Error>;
```

- **Inputs:**

- `model` (`&Model<'_, T>`, unit see Model::new): the model. Limits: none stated.
- `rho0` (`&[Complex<T>]`, no unit): the start state. Limits: `d*d` complex numbers, all finite.
- `t` (`T`, unit U^-1 (time)): time. Limits: finite, any sign.
- `out` (`&mut [Complex<T>]`, unit as the result): room for `d*d` complex numbers. Limits: none stated.
- `work` (`&mut [Complex<T>]`, unit scratch): scratch space. Limits: none stated.

- **Result:** `Result<(), Error>`. `out` holds the state at time t.
- **Errors:**
  - `InvalidInput`: `rho0` or `t` is not finite. To correct it: Give finite numbers.
  - `InvalidInput`: A slice is too short. To correct it: Give a longer slice.
  - `NoValue`: The result overflows. To correct it: Use smaller times or smaller rates.
- **Example:**

```rust
use ricemath_lindblad::{Complex, Model, evolve_exact};
let z = Complex::<f64>::zero();
let (h, lower) = ([z; 4], [z, Complex::one(), z, z]);
let model = Model::new(2, &h, &lower, &[1.0])?;
let rho0 = [z, z, z, Complex::one()];
let mut out = [z; 4];
let mut work = [z; 512];
evolve_exact(&model, &rho0, 1.0, &mut out, &mut work)?;
println!("{:.4?}", out.iter().map(|c| c.re).collect::<Vec<_>>());
```

Printed result:

```text
[0.6321, 0.0000, 0.0000, 0.3679]
```

- **Method:** It applies the propagator to the start state.

### `evolve_rk4`

**In plain words:** Gives the state after a time t, by a fixed number of equal steps. Use it when you want a fast, simple answer and know the step size is small enough.

- **Call:**

```rust,ignore
pub fn evolve_rk4<T: Float>(
    model: &Model<'_, T>,
    rho0: &[Complex<T>],
    t: T,
    steps: usize,
    out: &mut [Complex<T>],
    work: &mut [Complex<T>],
) -> Result<(), Error>;
```

- **Inputs:**

- `model` (`&Model<'_, T>`, unit see Model::new): the model. Limits: none stated.
- `rho0` (`&[Complex<T>]`, no unit): the start state. Limits: `d*d` complex numbers.
- `t` (`T`, unit U^-1 (time)): time. Limits: finite.
- `steps` (`usize`, unit count): number of steps. Limits: a whole number from 1 to 1048576.
- `out` (`&mut [Complex<T>]`, unit as the result): room for `d*d` complex numbers. Limits: none stated.
- `work` (`&mut [Complex<T>]`, unit scratch): scratch space of `5*d*d` complex numbers. Limits: none stated.

- **Result:** `Result<(), Error>`. `out` holds the state at time t.
- **Errors:**
  - `InvalidInput`: `rho0` or `t` is not finite. To correct it: Give finite numbers.
  - `InvalidInput`: `steps` is 0 or above 1048576. To correct it: Keep each value inside the limits in the Inputs table.
  - `InvalidInput`: A slice is too short. To correct it: Give a longer slice.
- **Example:**

```rust
use ricemath_lindblad::{Complex, Model, evolve_rk4};
let z = Complex::<f64>::zero();
let (h, lower) = ([z; 4], [z, Complex::one(), z, z]);
let model = Model::new(2, &h, &lower, &[1.0])?;
let rho0 = [z, z, z, Complex::one()];
let mut out = [z; 4];
let mut work = [z; 512];
evolve_rk4(&model, &rho0, 1.0, 100, &mut out, &mut work)?;
println!("{:.4?}", out.iter().map(|c| c.re).collect::<Vec<_>>());
```

Printed result:

```text
[0.6321, 0.0000, 0.0000, 0.3679]
```

- **Method:** It uses the classical fourth-order Runge-Kutta method.

### `evolve_rk4_driven`

**In plain words:** Does the same as `evolve_rk4`, but the energy changes with a cosine drive. Use it for a system under a periodic field.

- **Call:**

```rust,ignore
pub fn evolve_rk4_driven<T: Float>(
    model: &Model<'_, T>,
    h1: &[Complex<T>],
    omega: T,
    rho0: &[Complex<T>],
    t: T,
    steps: usize,
    out: &mut [Complex<T>],
    work: &mut [Complex<T>],
) -> Result<(), Error>;
```

- **Inputs:**

- `model` (`&Model<'_, T>`, unit see Model::new): the model. Limits: none stated.
- `h1` (`&[Complex<T>]`, unit U): the drive matrix. Limits: Hermitian, `d*d` complex numbers, same unit as `h`.
- `omega` (`T`, unit U): drive angular frequency. Limits: rad per unit time, finite, any sign.
- `rho0` (`&[Complex<T>]`, no unit): the start state. Limits: `d*d` complex numbers.
- `t` (`T`, unit U^-1 (time)): time. Limits: finite.
- `steps` (`usize`, unit count): whole number from 1 to 1048576. Limits: none stated.
- `out` (`&mut [Complex<T>]`, unit as the result): room for `d*d` complex numbers. Limits: none stated.
- `work` (`&mut [Complex<T>]`, unit scratch): scratch space of `5*d*d` complex numbers. Limits: none stated.

- **Result:** `Result<(), Error>`. `out` holds the state at time t.
- **Errors:**
  - `InvalidInput`: `h1` is not Hermitian. To correct it: Give a Hermitian matrix.
  - `InvalidInput`: `omega`, `rho0` or `t` is not finite. To correct it: Give finite numbers.
  - `InvalidInput`: `steps` is out of range. To correct it: Keep each value inside the limits in the Inputs table.
  - `InvalidInput`: A slice is too short. To correct it: Give a longer slice.
- **Example:**

```rust
use ricemath_lindblad::{Complex, Model, evolve_rk4_driven};
let z = Complex::<f64>::zero();
let (h, lower) = ([z; 4], [z, Complex::one(), z, z]);
let model = Model::new(2, &h, &lower, &[1.0])?;
let rho0 = [z, z, z, Complex::one()];
let h1 = [z, Complex::one(), Complex::one(), z];
let mut out = [z; 4];
let mut work = [z; 512];
evolve_rk4_driven(
    &model,
    &h1,
    1.0,
    &rho0,
    1.0,
    100,
    &mut out,
    &mut work,
)?;
println!(
    "{:.4?}",
    out.iter().step_by(3).map(|c| c.re).collect::<Vec<_>>(),
);
```

Printed result:

```text
[0.7755, 0.2245]
```

- **Method:** It uses the fourth-order Runge-Kutta method with the energy H + cos(omega s) H1.

### `evolve_adaptive`

**In plain words:** Gives the state after a time t, and picks the step size for you to meet an error limit. Use it when you do not know a good step size.

- **Call:**

```rust,ignore
pub fn evolve_adaptive<T: Float>(
    model: &Model<'_, T>,
    rho0: &[Complex<T>],
    t: T,
    tol: T,
    out: &mut [Complex<T>],
    work: &mut [Complex<T>],
) -> Result<usize, Error>;
```

- **Inputs:**

- `model` (`&Model<'_, T>`, unit see Model::new): the model. Limits: none stated.
- `rho0` (`&[Complex<T>]`, no unit): the start state. Limits: `d*d` complex numbers.
- `t` (`T`, unit U^-1 (time)): time. Limits: finite, at least 0.
- `tol` (`T`, no unit): the error limit. Limits: relative, finite, from 64 times the machine precision to 1/16.
- `out` (`&mut [Complex<T>]`, unit as the result): room for `d*d` complex numbers. Limits: none stated.
- `work` (`&mut [Complex<T>]`, unit scratch): scratch space. Limits: none stated.

- **Result:** `Result<usize, Error>`. `out` holds the state at time t. The function returns the number of accepted steps.
- **Errors:**
  - `InvalidInput`: `t` is negative. To correct it: Give a value of zero or more.
  - `InvalidInput`: `tol` is out of range. To correct it: Keep each value inside the limits in the Inputs table.
  - `InvalidInput`: `rho0` is not finite. To correct it: Give finite numbers.
  - `InvalidInput`: A slice is too short. To correct it: Give a longer slice.
  - `InvalidInput`: The method needs more than 100000 attempts. To correct it: Keep each value inside the limits in the Inputs table.
- **Example:**

```rust
use ricemath_lindblad::{Complex, Model, evolve_adaptive};
let z = Complex::<f64>::zero();
let (h, lower) = ([z; 4], [z, Complex::one(), z, z]);
let model = Model::new(2, &h, &lower, &[1.0])?;
let rho0 = [z, z, z, Complex::one()];
let mut out = [z; 4];
let mut work = [z; 512];
let steps = evolve_adaptive(
    &model,
    &rho0,
    1.0,
    1e-8,
    &mut out,
    &mut work,
)?;
println!("{} steps", steps);
println!("{:.4?}", out.iter().map(|c| c.re).collect::<Vec<_>>());
```

Printed result:

```text
11 steps
[0.6321, 0.0000, 0.0000, 0.3679]
```

- **Method:** It uses the Dormand-Prince 5(4) pair and changes the step size from the error estimate.

### `steady_state`

**In plain words:** Tells you the state that the system reaches after a long time. Use it to see the end point without a time loop.

- **Call:**

```rust,ignore
pub fn steady_state<T: Float>(
    model: &Model<'_, T>,
    out: &mut [Complex<T>],
    work: &mut [Complex<T>],
) -> Result<(), Error>;
```

- **Inputs:**

- `model` (`&Model<'_, T>`, unit see Model::new): the model. Limits: none stated.
- `out` (`&mut [Complex<T>]`, unit as the result): room for `d*d` complex numbers. Limits: none stated.
- `work` (`&mut [Complex<T>]`, unit scratch): scratch space. Limits: none stated.

- **Result:** `Result<(), Error>`. `out` holds the steady state, with trace 1.
- **Errors:**
  - `InvalidInput`: A slice is too short, or the steady state is not unique (for example a model with no loss). To correct it: Give a longer slice.
- **Example:**

```rust
use ricemath_lindblad::{Complex, Model, steady_state};
let z = Complex::<f64>::zero();
let (h, lower) = ([z; 4], [z, Complex::one(), z, z]);
let model = Model::new(2, &h, &lower, &[1.0])?;
let mut out = [z; 4];
let mut work = [z; 512];
steady_state(&model, &mut out, &mut work)?;
println!("{:.4?}", out.iter().map(|c| c.re).collect::<Vec<_>>());
```

Printed result:

```text
[1.0000, -0.0000, -0.0000, -0.0000]
```

- **Method:** It solves the Liouvillian equation with the trace row by Gaussian elimination.

### `two_time_correlation`

**In plain words:** Tells you how a measurement now relates to a measurement after a delay. Use it for spectra and decay times.

- **Call:**

```rust,ignore
pub fn two_time_correlation<T: Float>(
    model: &Model<'_, T>,
    a: &[Complex<T>],
    b: &[Complex<T>],
    rho: &[Complex<T>],
    tau: T,
    work: &mut [Complex<T>],
) -> Result<Complex<T>, Error>;
```

- **Inputs:**

- `model` (`&Model<'_, T>`, unit see Model::new): the model. Limits: none stated.
- `a` (`&[Complex<T>]`, unit matrix units): two measurement matrices. Limits: `d*d` complex numbers each.
- `b` (`&[Complex<T>]`, unit matrix units): two measurement matrices. Limits: `d*d` complex numbers each.
- `rho` (`&[Complex<T>]`, no unit): the state. Limits: `d*d` complex numbers.
- `tau` (`T`, unit U^-1 (time)): the delay. Limits: finite, at least 0.
- `work` (`&mut [Complex<T>]`, unit scratch): scratch space of `4*d^4 + 2*d^2` complex numbers. Limits: none stated.

- **Result:** `Result<Complex<T>, Error>`. One complex number, C(tau).
- **Errors:**
  - `InvalidInput`: An input is not finite. To correct it: Give finite numbers.
  - `InvalidInput`: `tau` is negative. To correct it: Give a value of zero or more.
  - `InvalidInput`: `work` is too short. To correct it: Give a longer slice.
  - `NoValue`: The exponential overflows. To correct it: Use smaller times or smaller rates.
- **Example:**

```rust
use ricemath_lindblad::{Complex, Model, two_time_correlation};
let z = Complex::<f64>::zero();
let (h, lower) = ([z; 4], [z, Complex::one(), z, z]);
let model = Model::new(2, &h, &lower, &[1.0])?;
let rho0 = [z, z, z, Complex::one()];
let raise = [z, z, Complex::one(), z];
let mut work = [z; 512];
let c = two_time_correlation(
    &model,
    &raise,
    &lower,
    &rho0,
    1.0,
    &mut work,
)?;
println!("{:.4} {:.4}", c.re, c.im);
```

Printed result:

```text
0.6065 0.0000
```

- **Method:** It uses the quantum regression rule with the propagator.

### `correlation_series`

**In plain words:** Does the same for many equally spaced delays. Use it to draw a whole curve.

- **Call:**

```rust,ignore
pub fn correlation_series<T: Float>(
    model: &Model<'_, T>,
    a: &[Complex<T>],
    b: &[Complex<T>],
    rho: &[Complex<T>],
    dtau: T,
    out: &mut [Complex<T>],
    work: &mut [Complex<T>],
) -> Result<(), Error>;
```

- **Inputs:**

- `model` (`&Model<'_, T>`, unit see Model::new): the model. Limits: none stated.
- `a` (`&[Complex<T>]`, unit matrix units): two measurement matrices. Limits: `d*d` complex numbers each.
- `b` (`&[Complex<T>]`, unit matrix units): two measurement matrices. Limits: `d*d` complex numbers each.
- `rho` (`&[Complex<T>]`, no unit): the state. Limits: `d*d` complex numbers.
- `dtau` (`T`, unit U^-1 (time)): the gap between delays. Limits: finite, at least 0.
- `out` (`&mut [Complex<T>]`, unit as the result): room for one complex number for each delay. Limits: it must hold at least 1.
- `work` (`&mut [Complex<T>]`, unit scratch): scratch space of `4*d^4 + 2*d^2` complex numbers. Limits: none stated.

- **Result:** `Result<(), Error>`. `out[m]` holds C(m times dtau).
- **Errors:**
  - `InvalidInput`: An input is not finite. To correct it: Give finite numbers.
  - `InvalidInput`: `dtau` is negative. To correct it: Give a value of zero or more.
  - `InvalidInput`: `out` is empty. To correct it: Give a longer slice.
  - `InvalidInput`: `work` is too short. To correct it: Give a longer slice.
  - `NoValue`: The exponential overflows. To correct it: Use smaller times or smaller rates.
- **Example:**

```rust
use ricemath_lindblad::{Complex, Model, correlation_series};
let z = Complex::<f64>::zero();
let (h, lower) = ([z; 4], [z, Complex::one(), z, z]);
let model = Model::new(2, &h, &lower, &[1.0])?;
let rho0 = [z, z, z, Complex::one()];
let raise = [z, z, Complex::one(), z];
let mut out = [z; 3];
let mut work = [z; 512];
correlation_series(
    &model,
    &raise,
    &lower,
    &rho0,
    0.5,
    &mut out,
    &mut work,
)?;
println!("{:.4?}", out.iter().map(|c| c.re).collect::<Vec<_>>());
```

Printed result:

```text
[1.0000, 0.7788, 0.6065]
```

- **Method:** It computes the propagator for `dtau` once and applies it again for each next delay.

### `qubit_relaxation`

**In plain words:** Tells you how a free qubit decays and loses its phase over time.

- **Call:**

```rust,ignore
pub fn qubit_relaxation<T: Float>(
    gamma1: T,
    gamma_phi: T,
    omega: T,
    rho0: &[Complex<T>],
    t: T,
    out: &mut [Complex<T>],
) -> Result<(), Error>;
```

- **Inputs:**

- `gamma1` (`T`, unit U): decay rate. Limits: 1 per unit time, at least 0.
- `gamma_phi` (`T`, unit U): dephasing rate. Limits: 1 per unit time, at least 0.
- `omega` (`T`, unit U): qubit angular frequency. Limits: rad per unit time, finite.
- `rho0` (`&[Complex<T>]`, no unit): the start state. Limits: 4 complex numbers, Hermitian.
- `t` (`T`, unit U^-1 (time)): time. Limits: finite, at least 0.
- `out` (`&mut [Complex<T>]`, unit as the result): room for 4 complex numbers. Limits: none stated.

- **Result:** `Result<(), Error>`. `out` holds the state at time t.
- **Errors:**
  - `InvalidInput`: A rate is negative, `omega` or `t` is not finite or negative, `rho0` is not Hermitian, or `out` is too short. To correct it: Give a longer slice.
- **Example:**

```rust
use ricemath_lindblad::{Complex, qubit_relaxation};
let z = Complex::<f64>::zero();
let rho0 = [z, z, z, Complex::one()];
let mut out = [z; 4];
qubit_relaxation(1.0, 0.0, 0.0, &rho0, 1.0, &mut out)?;
println!("{:.4?}", out.iter().map(|c| c.re).collect::<Vec<_>>());
```

Printed result:

```text
[0.6321, 0.0000, 0.0000, 0.3679]
```

- **Method:** It uses the closed formulas with exp(-gamma1 t) and exp(-gamma2 t).

### `qubit_thermal_relaxation`

**In plain words:** Tells you how a qubit in a warm bath moves to heat balance.

- **Call:**

```rust,ignore
pub fn qubit_thermal_relaxation<T: Float>(
    gamma1: T,
    nbar: T,
    gamma_phi: T,
    omega: T,
    rho0: &[Complex<T>],
    t: T,
    out: &mut [Complex<T>],
) -> Result<(), Error>;
```

- **Inputs:**

- `gamma1` (`T`, unit U): decay rate. Limits: 1 per unit time, at least 0.
- `nbar` (`T`, no unit): mean number of bath quanta. Limits: at least 0.
- `gamma_phi` (`T`, unit U): dephasing rate. Limits: at least 0.
- `omega` (`T`, unit U): angular frequency. Limits: finite.
- `rho0` (`&[Complex<T>]`, no unit): the start state. Limits: 4 complex numbers, Hermitian.
- `t` (`T`, unit U^-1 (time)): time. Limits: finite, at least 0.
- `out` (`&mut [Complex<T>]`, unit as the result): room for 4 complex numbers. Limits: none stated.

- **Result:** `Result<(), Error>`. `out` holds the state at time t.
- **Errors:**
  - `InvalidInput`: A rate or `nbar` is negative. To correct it: Give a value of zero or more.
  - `InvalidInput`: `omega` or `t` is not finite. To correct it: Give finite numbers.
  - `InvalidInput`: `rho0` is not Hermitian. To correct it: Give a Hermitian matrix.
  - `InvalidInput`: `out` is too short. To correct it: Give a longer slice.
  - `InvalidInput`: A result is not finite. To correct it: Give finite numbers.
- **Example:**

```rust
use ricemath_lindblad::{Complex, qubit_thermal_relaxation};
let z = Complex::<f64>::zero();
let rho0 = [z, z, z, Complex::one()];
let mut out = [z; 4];
qubit_thermal_relaxation(1.0, 0.5, 0.0, 0.0, &rho0, 1.0, &mut out)?;
println!("{:.4?}", out.iter().map(|c| c.re).collect::<Vec<_>>());
```

Printed result:

```text
[0.6485, 0.0000, 0.0000, 0.3515]
```

- **Method:** It uses the closed formulas with the total rate gamma1 (2 nbar + 1).

### `driven_qubit_steady_state`

**In plain words:** Tells you the state that a qubit reaches under a steady drive with loss.

- **Call:**

```rust,ignore
pub fn driven_qubit_steady_state<T: Float>(
    omega_rabi: T,
    detuning: T,
    gamma1: T,
    gamma_phi: T,
    out: &mut [Complex<T>],
) -> Result<(), Error>;
```

- **Inputs:**

- `omega_rabi` (`T`, unit U): drive strength. Limits: rad per unit time, finite.
- `detuning` (`T`, unit U): drive minus qubit frequency. Limits: rad per unit time, finite.
- `gamma1` (`T`, unit U): decay rate. Limits: above 0.
- `gamma_phi` (`T`, unit U): dephasing rate. Limits: at least 0.
- `out` (`&mut [Complex<T>]`, unit as the result): room for 4 complex numbers. Limits: none stated.

- **Result:** `Result<(), Error>`. `out` holds the steady state.
- **Errors:**
  - `InvalidInput`: `gamma1` is 0 or negative. To correct it: Give a value of zero or more.
  - `InvalidInput`: `gamma_phi` is negative. To correct it: Give a value of zero or more.
  - `InvalidInput`: An input is not finite. To correct it: Give finite numbers.
  - `InvalidInput`: `out` is too short. To correct it: Give a longer slice.
- **Example:**

```rust
use ricemath_lindblad::{Complex, driven_qubit_steady_state};
let z = Complex::<f64>::zero();
let mut out = [z; 4];
driven_qubit_steady_state(1.0, 0.0, 1.0, 0.0, &mut out)?;
println!("{:.4?}", out.iter().map(|c| c.re).collect::<Vec<_>>());
```

Printed result:

```text
[0.6667, -0.0000, -0.0000, 0.3333]
```

- **Method:** It uses the closed solution of the optical Bloch equations.

### `bloch_vector`

**In plain words:** Turns a qubit state into three coordinates on a ball. Use it to draw the state.

- **Call:**

```rust,ignore
pub fn bloch_vector<T: Float>(
    rho: &[Complex<T>],
    out: &mut [T],
) -> Result<(), Error>;
```

- **Inputs:**

- `rho` (`&[Complex<T>]`, no unit): the state. Limits: 4 complex numbers, Hermitian.
- `out` (`&mut [T]`, unit as the result): room for 3 real numbers. Limits: none stated.

- **Result:** `Result<(), Error>`. `out` holds x, y and z.
- **Errors:**
  - `InvalidInput`: `rho` is not Hermitian or not finite, or `out` is too short. To correct it: Give a longer slice.
- **Example:**

```rust
use ricemath_lindblad::{Complex, bloch_vector};
let z = Complex::<f64>::zero();
let rho = [z, z, z, Complex::one()];
let mut out = [0.0_f64; 3];
bloch_vector(&rho, &mut out)?;
println!("{:.4?}", out);
```

Printed result:

```text
[0.0000, 0.0000, 1.0000]
```

- **Method:** It takes x = 2 Re r10, y = 2 Im r10 and z = r11 - r00.

### `bloch_state`

**In plain words:** Turns three ball coordinates into a qubit state. It is the reverse of `bloch_vector`.

- **Call:**

```rust,ignore
pub fn bloch_state<T: Float>(
    x: T,
    y: T,
    z: T,
    out: &mut [Complex<T>],
) -> Result<(), Error>;
```

- **Inputs:**

- `x` (`T`, no unit): the coordinates. Limits: finite.
- `y` (`T`, no unit): the coordinates. Limits: finite.
- `z` (`T`, no unit): the coordinates. Limits: finite.
- `out` (`&mut [Complex<T>]`, unit as the result): room for 4 complex numbers. Limits: none stated.

- **Result:** `Result<(), Error>`. `out` holds the state.
- **Errors:**
  - `InvalidInput`: A coordinate is not finite, or `out` is too short. To correct it: Give a longer slice.
- **Example:**

```rust
use ricemath_lindblad::{Complex, bloch_state};
let z = Complex::<f64>::zero();
let mut out = [z; 4];
bloch_state(0.0, 0.0, 1.0, &mut out)?;
println!("{:.4?}", out.iter().map(|c| c.re).collect::<Vec<_>>());
```

Printed result:

```text
[0.0000, 0.0000, 0.0000, 1.0000]
```

- **Method:** It puts (1-z)/2 and (1+z)/2 on the diagonal and (x + i y)/2 below it.

### `normalize_ket`

**In plain words:** Scales a state vector so its length is 1.

- **Call:**

```rust,ignore
pub fn normalize_ket<T: Float>(
    d: usize,
    psi: &[Complex<T>],
    out: &mut [Complex<T>],
) -> Result<T, Error>;
```

- **Inputs:**

- `d` (`usize`, unit count): matrix size (a count, no unit). Limits: a whole number from 1 to 16.
- `psi` (`&[Complex<T>]`, no unit): a vector. Limits: `d` complex numbers, finite.
- `out` (`&mut [Complex<T>]`, unit as the result): room for `d` complex numbers. Limits: none stated.

- **Result:** `Result<T, Error>`. `out` holds the scaled vector. The function returns the old length.
- **Errors:**
  - `InvalidInput`: `d` is out of range. To correct it: Keep each value inside the limits in the Inputs table.
  - `InvalidInput`: `psi` is not finite. To correct it: Give finite numbers.
  - `InvalidInput`: `out` is too short. To correct it: Give a longer slice.
  - `NoValue`: `psi` is the zero vector. To correct it: Give a vector that is not zero.
- **Example:**

```rust
use ricemath_lindblad::{Complex, normalize_ket};
let z = Complex::<f64>::zero();
let psi = [Complex::real(3.0), Complex::real(4.0)];
let mut out = [z; 2];
let norm = normalize_ket(2, &psi, &mut out)?;
println!("{:.4}", norm);
println!("{:.4?}", out.iter().map(|c| c.re).collect::<Vec<_>>());
```

Printed result:

```text
5.0000
[0.6000, 0.8000]
```

- **Method:** It divides the vector by its length.

### `jump_probabilities`

**In plain words:** Tells you how likely each loss channel is to fire now.

- **Call:**

```rust,ignore
pub fn jump_probabilities<T: Float>(
    model: &Model<'_, T>,
    psi: &[Complex<T>],
    out: &mut [T],
) -> Result<T, Error>;
```

- **Inputs:**

- `model` (`&Model<'_, T>`, unit see Model::new): the model. Limits: none stated.
- `psi` (`&[Complex<T>]`, no unit): a state vector. Limits: `d` complex numbers.
- `out` (`&mut [T]`, unit as the result): room for one real number for each jump matrix. Limits: none stated.

- **Result:** `Result<T, Error>`. `out[k]` is the rate of channel k, in 1 per unit time. The function returns the total.
- **Errors:**
  - `InvalidInput`: `psi` is not finite, or `out` is too short. To correct it: Give a longer slice.
- **Example:**

```rust
use ricemath_lindblad::{Complex, Model, jump_probabilities};
let z = Complex::<f64>::zero();
let (h, lower) = ([z; 4], [z, Complex::one(), z, z]);
let model = Model::new(2, &h, &lower, &[1.0])?;
let psi = [z, Complex::one()];
let mut rates = [0.0_f64; 1];
let total = jump_probabilities(&model, &psi, &mut rates)?;
println!("{:.4}", total);
```

Printed result:

```text
1.0000
```

- **Method:** It takes rate k times the squared length of jump matrix k applied to `psi`.

### `apply_jump`

**In plain words:** Gives the state right after one loss channel fired.

- **Call:**

```rust,ignore
pub fn apply_jump<T: Float>(
    model: &Model<'_, T>,
    which: usize,
    psi: &[Complex<T>],
    out: &mut [Complex<T>],
) -> Result<(), Error>;
```

- **Inputs:**

- `model` (`&Model<'_, T>`, unit see Model::new): the model. Limits: none stated.
- `which` (`usize`, unit count): the channel number. Limits: below `jump_count`.
- `psi` (`&[Complex<T>]`, no unit): a state vector. Limits: `d` complex numbers.
- `out` (`&mut [Complex<T>]`, unit as the result): room for `d` complex numbers. Limits: none stated.

- **Result:** `Result<(), Error>`. `out` holds the new vector with length 1.
- **Errors:**
  - `InvalidInput`: `which` is too large. To correct it: Keep each value inside the limits in the Inputs table.
  - `InvalidInput`: `psi` is not finite. To correct it: Give finite numbers.
  - `InvalidInput`: `out` is too short. To correct it: Give a longer slice.
  - `NoValue`: The channel gives the zero vector. To correct it: Give a vector that is not zero.
- **Example:**

```rust
use ricemath_lindblad::{Complex, Model, apply_jump};
let z = Complex::<f64>::zero();
let (h, lower) = ([z; 4], [z, Complex::one(), z, z]);
let model = Model::new(2, &h, &lower, &[1.0])?;
let psi = [z, Complex::one()];
let mut out = [z; 2];
apply_jump(&model, 0, &psi, &mut out)?;
println!("{:.4?}", out.iter().map(|c| c.re).collect::<Vec<_>>());
```

Printed result:

```text
[1.0000, 0.0000]
```

- **Method:** It applies the jump matrix and scales the result to length 1.

### `no_jump_evolve`

**In plain words:** Tells you how a state evolves while no jump happens, and how likely that is.

- **Call:**

```rust,ignore
pub fn no_jump_evolve<T: Float>(
    model: &Model<'_, T>,
    psi: &[Complex<T>],
    t: T,
    out: &mut [Complex<T>],
    work: &mut [Complex<T>],
) -> Result<T, Error>;
```

- **Inputs:**

- `model` (`&Model<'_, T>`, unit see Model::new): the model. Limits: none stated.
- `psi` (`&[Complex<T>]`, no unit): a state vector. Limits: `d` complex numbers.
- `t` (`T`, unit U^-1 (time)): time. Limits: finite, at least 0.
- `out` (`&mut [Complex<T>]`, unit as the result): room for `d` complex numbers. Limits: none stated.
- `work` (`&mut [Complex<T>]`, unit scratch): scratch space. Limits: none stated.

- **Result:** `Result<T, Error>`. `out` holds the vector, not scaled. The function returns its squared length: the chance of no jump up to time t.
- **Errors:**
  - `InvalidInput`: `psi` or `t` is not finite. To correct it: Give finite numbers.
  - `InvalidInput`: `t` is negative. To correct it: Give a value of zero or more.
  - `InvalidInput`: A slice is too short. To correct it: Give a longer slice.
- **Example:**

```rust
use ricemath_lindblad::{Complex, Model, no_jump_evolve};
let z = Complex::<f64>::zero();
let (h, lower) = ([z; 4], [z, Complex::one(), z, z]);
let model = Model::new(2, &h, &lower, &[1.0])?;
let psi = [z, Complex::one()];
let mut out = [z; 2];
let mut work = [z; 512];
let survival = no_jump_evolve(&model, &psi, 1.0, &mut out, &mut work)?;
println!("{:.4}", survival);
```

Printed result:

```text
0.3679
```

- **Method:** It applies exp(-i H_eff t) to the vector.

### `jump_trajectory`

**In plain words:** Follows one random history of the system up to time t. You give the random numbers.

- **Call:**

```rust,ignore
pub fn jump_trajectory<T: Float>(
    model: &Model<'_, T>,
    psi0: &[Complex<T>],
    t: T,
    uniforms: &[T],
    out: &mut [Complex<T>],
    work: &mut [Complex<T>],
) -> Result<usize, Error>;
```

- **Inputs:**

- `model` (`&Model<'_, T>`, unit see Model::new): the model. Limits: none stated.
- `psi0` (`&[Complex<T>]`, no unit): the start vector. Limits: `d` complex numbers.
- `t` (`T`, unit U^-1 (time)): time. Limits: finite, at least 0.
- `uniforms` (`&[T]`, no unit): random numbers. Limits: each above 0 and below 1; use two for each jump and the list must be long enough.
- `out` (`&mut [Complex<T>]`, unit as the result): room for `d` complex numbers. Limits: none stated.
- `work` (`&mut [Complex<T>]`, unit scratch): scratch space. Limits: none stated.

- **Result:** `Result<usize, Error>`. `out` holds the vector at time t, with length 1. The function returns the number of jumps.
- **Errors:**
  - `InvalidInput`: An input is not valid. To correct it: Keep each value inside the limits in the Inputs table.
  - `InvalidInput`: A slice is too short. To correct it: Give a longer slice.
  - `NoValue`: `psi0` is the zero vector. To correct it: Give a vector that is not zero.
  - `NoValue`: The random numbers run out. To correct it: Give more random numbers.
  - `NoValue`: There are more than 4096 jumps. To correct it: Keep each value inside the limits in the Inputs table.
- **Example:**

```rust
use ricemath_lindblad::{Complex, Model, jump_trajectory};
let z = Complex::<f64>::zero();
let (h, lower) = ([z; 4], [z, Complex::one(), z, z]);
let model = Model::new(2, &h, &lower, &[1.0])?;
let psi = [z, Complex::one()];
let uniforms = [0.5, 0.5, 0.5, 0.5];
let mut out = [z; 2];
let mut work = [z; 512];
let jumps = jump_trajectory(
    &model,
    &psi,
    1.0,
    &uniforms,
    &mut out,
    &mut work,
)?;
println!("{} jump", jumps);
println!("{:.4?}", out.iter().map(|c| c.re).collect::<Vec<_>>());
```

Printed result:

```text
1 jump
[1.0000, 0.0000]
```

- **Method:** It finds each waiting time by bisection and picks the channel from the second random number.

## Errors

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

Each function's rustdoc and [specification](https://github.com/ricemath/ricemath-lindblad/blob/main/spec/) give the exact checks and workspace lengths.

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

For a function `name`, the plain form takes `f64`. `name_f32` takes `f32` and rounds the result once; `name_u` takes measured numbers; `name_ratio` takes integers and exact ratios. A ratio result is exact when the function has an exact formula. A 64-bit integer that `f64` cannot hold is an error instead of being rounded. For example, `thermal_state(2, 0.5, &mut out)` gives diagonal entries `2/3` and `1/3`; `thermal_state(2, 0.5_f32, &mut out)` gives the same values as `f32`; `thermal_state_ratio(2, (1, 2), &mut out)` gives the exact result for the input ratio. The complete list is in `docs/number-forms.tsv`.

The sealed `Float` trait supports `f32` and `f64`. Choose `Complex::<f32>` or `Complex::<f64>`.
Use the same type for rates, times and tolerances. All transcendental math uses `libm`.
The library allocates nothing. No unsafe code in the default build. The optional feature `simd` uses unsafe code for the processor instructions, in `src/simd/` only.

## Accuracy

The tests compare each function with an independent calculation.
The reference values come from mpmath at 60 digits, and from NumPy and SciPy in float64.
Other tests check properties, for example that the trace and the Hermiticity stay correct.
[The validation report](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/validation-report.json) covers all 41 functions that have reference values (the `Model` methods have none).
For each float type, it gives the number of comparisons and the largest error of each function.

- Each comparison has a bound: error <= `k * epsilon * scale`. `epsilon` is the rounding unit of the float type.
- The report gives the largest error in units of `epsilon * scale`. The index table above shows it for each function.
- The largest f64 error is 1651601581018.551 for `evolve_adaptive`. The adaptive bounds compare with exact evolution at the tolerance that you give, so a loose tolerance gives a large error in these units.
- The comparison of RK4 checks the method with its fixed steps. Its bound excludes the error of the step size.
- These results do not give one accuracy guarantee for all physical cases.
- The methods and the bounds are in the [specifications](https://github.com/ricemath/ricemath-lindblad/blob/main/spec/).

## Sources

The code is written new from the mathematics. No code of another library was copied or ported.
The methods are the Lindblad generator, Liouvillian propagation, Runge-Kutta 4, the Dormand-Prince 5(4) pair, scaling and squaring for the matrix exponential, Gaussian elimination for the steady state, and the quantum jump method.
The books and papers that name these methods are cited. PROVENANCE.md says for each one if its text was read. For most of them it was not.
The tools mpmath, NumPy and SciPy (BSD-3-Clause) gave reference values for the tests.
See [PROVENANCE.md](https://github.com/ricemath/ricemath-lindblad/blob/main/PROVENANCE.md) for the citation table with its "Read" column and for the details.

The [bibliography](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/bibliography.md) names the source of each function.

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-lindblad/blob/main/CHANGELOG.md).

### Latest release

- Sixteen new functions in the Rust crate: `spin_z`, `spin_raise`, `spin_lower`, `spin_x`, `spin_y`, `hermitian_eigenvalues`, `hermitian_eigensystem`, `von_neumann_entropy`, `trace_distance`, `state_fidelity`, `evolve_rk4_driven`, `two_time_correlation`, `correlation_series`, `qubit_thermal_relaxation`, `bloch_vector` and `bloch_state`.

First release of the crate, for `f32` and `f64`, with 25 functions:

- Lindblad equation: `lindblad_rhs`, `liouvillian` and `effective_hamiltonian`.
- Oscillator tools: `destroy`, `create`, `number_operator`, `thermal_state` and `coherent_ket`.
- State checks: `expectation`, `trace_of`, `hermiticity_defect` and `purity_of`.
- Matrix exponential: `complex_expm`.
- Time evolution: `evolve_rk4`, `evolve_adaptive`, `propagator` and `evolve_exact`.
- Steady state: `steady_state`.
- One qubit: `qubit_relaxation` and `driven_qubit_steady_state`.
- Quantum jumps: `normalize_ket`, `jump_probabilities`, `apply_jump`, `no_jump_evolve` and `jump_trajectory`.
- Checked inputs: a `Model` that checks the energy matrix, the jump matrices and the rates.
- Each result agrees with an independent high-precision calculation.
- MIT and Apache 2.0 licences, at your option.

## Help

Ask a question or report a problem on the [issues page](https://github.com/ricemath/ricemath-lindblad/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-lindblad/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-lindblad/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
