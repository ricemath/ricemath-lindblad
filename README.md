# ricemath-lindblad

**Languages:** [Rust](https://github.com/ricemath/ricemath-lindblad/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-lindblad/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-lindblad/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-lindblad/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#vb)

This library helps you work out how a small quantum system changes when it is not alone. Such a system leaks energy to its surroundings. For example, an atom in an excited state sends out light and falls to its ground state. The library takes a description of the system and gives you the state at a later time, or the state it settles into at the end. It also gives you a way to follow one random history of the system. Physicists, students and engineers who build quantum devices use it. A concrete example: you give it a two-level atom that decays at the rate 1. It tells you that after one unit of time the chance to find the atom still excited is about 0.37. The library works for `f32` and `f64` numbers. It uses no heap memory, and it has no other dependency.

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

- Rust version: 1.85 or newer (edition 2024).
- Platforms: any platform that Rust supports. The crate uses no operating-system call and no allocation.
- For `no_std`, add `default-features = false` to the dependency. The default `std` feature is enabled.
- Import line: `use ricemath_lindblad::{Complex, Model, evolve_exact};` (import the names that you use).

The same library is also in other languages:

- Python: `pip install pyrmathlindblad` (see [docs/python.md](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/python.md)).
- JavaScript: `npm install @ricemath/lindblad` (see [docs/wasm.md](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/wasm.md)).
- Go: not released. `go get` does not work yet. Build from a checkout: `cd go && go build ./...` (see [docs/go.md](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/go.md)).
- C, Perl, MATLAB and Octave, and Excel: in the repository, in no package registry. Build from a checkout (see [docs/c-api.md](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/c-api.md), [docs/perl.md](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/perl.md), [docs/matlab.md](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/matlab.md), [docs/excel.md](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/excel.md) and [docs/excel-xll.md](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/excel-xll.md)).

## Quick start

This program evolves an excited qubit for one time unit at decay rate one.
It prints the chance to find the qubit still excited.

```rust
use ricemath_lindblad::{Complex, Model, evolve_exact};

fn main() -> Result<(), ricemath_lindblad::Error> {
    let z = Complex::<f64>::zero();
    let h = [z; 4];
    let lower = [z, Complex::one(), z, z];
    let model = Model::new(2, &h, &lower, &[1.0])?;
    let rho0 = [z, z, z, Complex::one()];
    let (mut rho, mut work) = ([z; 4], [z; 64]);
    evolve_exact(&model, &rho0, 1.0, &mut rho, &mut work)?;
    let [_, _, _, excited] = rho;
    println!("excited population: {:.4}", excited.re);
    Ok(())
}
```

Printed result:

```text
excited population: 0.3679
```

This program gives a size that is not valid.
The function returns an error, and the program prints its message.

```rust
use ricemath_lindblad::Model;

fn main() {
    // A model with size 0 is not valid.
    if let Err(error) = Model::<f64>::new(0, &[], &[], &[]) {
        println!("{error}");
    }
}
```

Printed result:

```text
invalid input d: is outside its range
```

## Functions

The crate root re-exports all functions below (see [src/lib.rs](https://github.com/ricemath/ricemath-lindblad/blob/main/src/lib.rs)).
They return `Result<value, Error>`. A function that returns `()` writes its result into `out`.
Matrices are row-major `Complex<T>` slices. States and kets are dimensionless.
Let `U` be the inverse-time unit that you choose.
`H`, angular frequencies and rates have the unit `U`. Time has the unit `U^-1`.
Jump operators are dimensionless. The crate converts no units.
`Model` borrows `H`, consecutive `d*d` jump-operator blocks and their rates.
The qubit basis is ground, then excited. Oscillator basis index `n` is the Fock state `|n>`.

Run each example below in a function that returns `Result<(), ricemath_lindblad::Error>`.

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

The error columns give the largest error against a high-precision calculation, in units of `eps * scale`, for f64 and f32.
The source is [docs/validation-report.json](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/validation-report.json). The ranges are short forms of each function spec.

Model: [`Model::new`](#modelnew), [`Model::dim`](#modeldim), [`Model::jump_count`](#modeljump_count), [`Model::hamiltonian`](#modelhamiltonian), [`Model::jump`](#modeljump) and [`Model::rate`](#modelrate).

| Function (link) | Result or output (units) | Main inputs (units) | Note | Stated range | f64 error (`eps * scale`) | f32 error (`eps * scale`) |
|---|---|---|---|---|---:|---:|
| [`lindblad_rhs`](#lindblad_rhs) | Writes `d rho/dt` (`U`) | Model (`H`, rates: `U`), `rho` (dimensionless) | Lindblad commutator and dissipator. | Model::new: d in 1..=MAX_DIM | 0.144 | 0.318 |
| [`liouvillian`](#liouvillian) | Writes superoperator `S` (`U`) | Model (`H`, rates: `U`) | `d² × d²`; row-major vectorization. | Model::new: d in 1..=MAX_DIM | 0.128 | 0.343 |
| [`effective_hamiltonian`](#effective_hamiltonian) | Writes `H_eff` (`U`) | Model (`H`, rates: `U`) | `H - i sum gamma L†L / 2`. | Model::new: d in 1..=MAX_DIM | 0.201 | 0.116 |
| [`destroy`](#destroy) | Writes annihilation operator (dimensionless) | `d` (level count) | Truncated Fock basis. | d in 1..=MAX_DIM (else InvalidInput d) | 0.000 | 0.283 |
| [`create`](#create) | Writes creation operator (dimensionless) | `d` (level count) | Transpose of `destroy`. | d in 1..=MAX_DIM (else InvalidInput d) | 0.000 | 0.283 |
| [`number_operator`](#number_operator) | Writes occupation operator (dimensionless) | `d` (level count) | Diagonal Fock occupations. | d in 1..=MAX_DIM (else InvalidInput d) | 0.000 | 0.000 |
| [`thermal_state`](#thermal_state) | Writes normalized density matrix (dimensionless) | `d`, `nbar` (dimensionless mean occupation parameter) | Thermal distribution, renormalized over the retained levels. | d in 1..=MAX_DIM (else InvalidInput d) | 0.500 | 0.600 |
| [`coherent_ket`](#coherent_ket) | Writes normalized ket (dimensionless) | `d`, `alpha` (dimensionless complex amplitude) | Coherent state, renormalized over the retained levels. | d in 1..=MAX_DIM (else InvalidInput d) | 0.875 | 1.365 |
| [`expectation`](#expectation) | Returns complex `Tr(op rho)` (operator units) | `d`, `op` (operator units), `rho` (dimensionless) | No Hermitian check. | d in 1..=MAX_DIM (else InvalidInput d) | 0.171 | 0.351 |
| [`trace_of`](#trace_of) | Returns complex trace (input units) | `d`, `a` (matrix units) | No normalization check. | d in 1..=MAX_DIM (else InvalidInput d) | 0.000 | 0.388 |
| [`purity_of`](#purity_of) | Returns real `Tr(rho²)` (dimensionless for a state) | `d`, `rho` (dimensionless) | Real part only; no positivity check. | d in 1..=MAX_DIM (else InvalidInput d) | 0.282 | 0.630 |
| [`hermiticity_defect`](#hermiticity_defect) | Returns `max abs(a_ij - conj(a_ji))` (input units) | `d`, `a` (matrix units) | Deviation from Hermiticity. | d in 1..=MAX_DIM (else InvalidInput d) | 0.000 | 0.210 |
| [`complex_expm`](#complex_expm) | Writes `exp(t A)` (dimensionless) | `n`, `a` (`U`), `t` (`U^-1`) | Scaling and squaring with a Taylor polynomial; `t A` must be dimensionless. | n in 1..=MAX_SUPER (else InvalidInput n) | 170.500 | 118.360 |
| [`propagator`](#propagator) | Writes `exp(S t)` (dimensionless) | Model (`H`, rates: `U`), `t` (`U^-1`) | Exponential propagation; negative time is permitted. | model as Model::new | 2.500 | 5.473 |
| [`evolve_exact`](#evolve_exact) | Writes `rho(t)` (dimensionless) | Model, `rho0` (dimensionless), `t` (`U^-1`) | Numerical matrix exponential, with rounding error. | model as Model::new | 2775.000 | 1599.748 |
| [`evolve_rk4`](#evolve_rk4) | Writes approximate `rho(t)` (dimensionless) | Model, `rho0`, `t` (`U^-1`), `steps` (count) | Classical fixed-step Runge-Kutta 4; negative time is permitted. | model as Model::new | 2.500 | 1.264 |
| [`evolve_adaptive`](#evolve_adaptive) | Writes `rho(t)`; returns accepted steps (count) | Model, `rho0`, `t` (`U^-1`), `tol` (dimensionless) | Dormand-Prince 5(4) with step control. | model as Model::new | 1651601581018.551 | 3076.383 |
| [`steady_state`](#steady_state) | Writes trace-one `rho` (dimensionless) | Model (`H`, rates: `U`) | Gaussian elimination with partial pivoting. | model as Model::new | 1.250 | 0.512 |
| [`qubit_relaxation`](#qubit_relaxation) | Writes qubit `rho(t)` (dimensionless) | `gamma1`, `gamma_phi`, `omega` (`U`), `rho0`, `t` (`U^-1`) | Closed form; the coherence decay rate is `gamma1/2 + gamma_phi`. | gamma1, gamma_phi finite and >= 0 | 0.125 | 0.288 |
| [`driven_qubit_steady_state`](#driven_qubit_steady_state) | Writes qubit steady state (dimensionless) | Rabi frequency, detuning, `gamma1`, `gamma_phi` (`U`) | Optical Bloch closed form; needs `gamma1 > 0`. | gamma1, gamma_phi finite and >= 0 | 0.500 | 0.205 |
| [`normalize_ket`](#normalize_ket) | Writes unit ket; returns original norm (dimensionless) | `d`, `psi` (dimensionless amplitudes) | Scales before it calculates the norm. | d in 1..=MAX_DIM (else InvalidInput d) | 0.968 | 0.568 |
| [`jump_probabilities`](#jump_probabilities) | Writes channel rates; returns their sum (`U`) | Model, `psi` (dimensionless) | Rates, not probabilities; does not normalize `psi`. | d in 1..=MAX_DIM (else InvalidInput d) | 0.101 | 0.135 |
| [`apply_jump`](#apply_jump) | Writes normalized post-jump ket (dimensionless) | Model, `which` (channel index), `psi` (dimensionless) | Normalizes `L_which psi`. | d in 1..=MAX_DIM (else InvalidInput d) | 0.500 | 0.689 |
| [`no_jump_evolve`](#no_jump_evolve) | Writes unnormalized ket; returns squared norm (dimensionless) | Model, `psi` (dimensionless), `t` (`U^-1`) | Survival probability for a normalized start ket. | model as Model::new | 2.000 | 1.673 |
| [`jump_trajectory`](#jump_trajectory) | Writes normalized final ket; returns jumps (count) | Model, `psi0`, `t` (`U^-1`), uniforms (dimensionless) | The caller supplies randomness and averages the trajectories. | model as Model::new | 12.531 | 30.633 |
| [`spin_x`](#spin_x) | Writes spin matrix `J_x` (hbar) | `d` (level count) | Spin `j = (d-1)/2`; `d = 1` gives zero. | d in 1..=MAX_DIM (else InvalidInput d) | not measured | not measured |
| [`spin_y`](#spin_y) | Writes spin matrix `J_y` (hbar) | `d` (level count) | Spin `j = (d-1)/2`; `d = 1` gives zero. | d in 1..=MAX_DIM (else InvalidInput d) | not measured | not measured |
| [`spin_z`](#spin_z) | Writes spin matrix `J_z` (hbar) | `d` (level count) | Spin `j = (d-1)/2`; `d = 1` gives zero. | d in 1..=MAX_DIM (else InvalidInput d) | not measured | not measured |
| [`spin_raise`](#spin_raise) | Writes spin raising matrix (hbar) | `d` (level count) | Spin `j = (d-1)/2`; `d = 1` gives zero. | d in 1..=MAX_DIM (else InvalidInput d) | not measured | not measured |
| [`spin_lower`](#spin_lower) | Writes spin lowering matrix (hbar) | `d` (level count) | Spin `j = (d-1)/2`; `d = 1` gives zero. | d in 1..=MAX_DIM (else InvalidInput d) | not measured | not measured |
| [`hermitian_eigenvalues`](#hermitian_eigenvalues) | Writes real eigenvalues (input units) | `d`, `a` (matrix units) | Cyclic Jacobi method; Hermitian input. | d in 1..=MAX_DIM (else InvalidInput d) | not measured | not measured |
| [`hermitian_eigensystem`](#hermitian_eigensystem) | Writes eigenvalues (input units) and eigenvectors (dimensionless) | `d`, `a` (matrix units) | Cyclic Jacobi method; Hermitian input. | d in 1..=MAX_DIM (else InvalidInput d) | not measured | not measured |
| [`von_neumann_entropy`](#von_neumann_entropy) | Returns `-Tr(rho ln rho)` (dimensionless, nats) | `d`, `rho` (dimensionless) | A unit state of dimension one has entropy zero. | d in 1..=MAX_DIM (else InvalidInput d) | not measured | not measured |
| [`trace_distance`](#trace_distance) | Returns trace distance (dimensionless) | `d`, `rho`, `sigma` (dimensionless) | Identical states have distance zero. | d in 1..=MAX_DIM (else InvalidInput d) | not measured | not measured |
| [`state_fidelity`](#state_fidelity) | Returns fidelity (dimensionless) | `d`, `rho`, `sigma` (dimensionless) | Identical normalized states have fidelity one. | d in 1..=MAX_DIM (else InvalidInput d) | not measured | not measured |
| [`qubit_thermal_relaxation`](#qubit_thermal_relaxation) | Writes qubit `rho(t)` (dimensionless) | `gamma1`, `gamma_phi`, `omega` (`U`), `rho0`, `t` (`U^-1`) | Closed form with thermal relaxation. | rates finite and >= 0 | not measured | not measured |
| [`bloch_vector`](#bloch_vector) | Writes Bloch coordinates (dimensionless) | `rho` (dimensionless qubit state) | Coordinates in `[-1, 1]` for a density matrix. | qubit state of 4 entries | not measured | not measured |
| [`bloch_state`](#bloch_state) | Writes qubit `rho` (dimensionless) | `x`, `y`, `z` (dimensionless) | Inverse of `bloch_vector`. | finite coordinates | not measured | not measured |
| [`two_time_correlation`](#two_time_correlation) | Returns complex two-time correlation (operator units) | Model, `tau` (`U^-1`), operators and `rho` | Quantum regression formula. | model as Model::new | not measured | not measured |
| [`correlation_series`](#correlation_series) | Writes a series of correlation values (operator units) | Model, `dtau` (`U^-1`), operators and `rho` | Quantum regression formula at equal steps. | model as Model::new | not measured | not measured |
| [`evolve_rk4_driven`](#evolve_rk4_driven) | Writes approximate `rho(t)` (dimensionless) | Model, `rho0`, `t` (`U^-1`), `steps` (count), periodic drive | Classical fixed-step Runge-Kutta 4 with a periodic drive. | model as Model::new | not measured | not measured |

Guides:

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

### `Model::new`

**In plain words:** Packs the energy matrix, the loss channels and their rates into one checked object. You need it before you evolve a state or look for a steady state.

**Call:**

```rust
// in impl<'a, T: Float> Model<'a, T>
pub fn new(
    d: usize,
    h: &'a [Complex<T>],
    jumps: &'a [Complex<T>],
    rates: &'a [T],
) -> Result<Model<'a, T>, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `usize` | count | matrix size (a count, no unit) | a whole number from 1 to 16 |
| `h` | `&'a [Complex<T>]` | rad per unit time | the energy matrix | `d*d` complex numbers; row by row; in angular frequency units (rad per unit time); it must be Hermitian (see Words to know) |
| `jumps` | `&'a [Complex<T>]` | none | all jump matrices one after the other | `rates.len()*d*d` complex numbers; no unit |
| `rates` | `&'a [T]` | 1 per unit time | one rate for each jump matrix | in 1 per unit time; each at least 0 |

**Result:** Type: `Result<Model<'a, T>, Error>`. Unit: none. A `Model` that borrows your slices.

**Errors:**

- `Error::InvalidInput { name, reason }`: `d` is 0 or above 16; `h` is not Hermitian or has a NaN or infinite entry; a jump entry is NaN or infinite; a rate is negative or not finite. Correct the input that `name` shows.

**Types used by this function:**

- `Model<'a, T>` holds the energy matrix `h`, the jump matrices, the rates and the size `d`. It has no public fields. Read them with `dim`, `jump_count`, `hamiltonian`, `jump` and `rate`. It is `Clone`, `Copy` and `Debug`.
- `Complex<T>` is a complex number. It has two public fields: `re` (the real part, type `T`) and `im` (the imaginary part, type `T`). `Complex::new(re, im)`, `Complex::real(re)`, `Complex::zero()` and `Complex::one()` make values.
- `Error` is a non-exhaustive enum. Its variants are `InvalidInput { name, reason }` (the argument `name` is not valid, and `reason` says why) and `NoValue { reason }` (no value exists, and `reason` says why). Both fields are `&'static str`. Use a wildcard arm in a `match`.
- `Float` is a sealed trait. `f32` and `f64` implement it. `T` in each call is one of these two types.
- `MAX_DIM` is 16 and `MAX_SUPER` is 256 (the largest sizes).

**Example:**

```rust
use ricemath_lindblad::{Complex, Model};
let z = Complex::<f64>::zero();
let h = [z; 4];
let lower = [z, Complex::one(), z, z];
let rates = [1.0];
let model = Model::new(2, &h, &lower, &rates)?;
println!("size {}, channels {}", model.dim(), model.jump_count());
```

Printed result:

```text
size 2, channels 1
```

**Method:** It checks each input and stores the slices; it copies nothing.

### `Model::dim`

**In plain words:** Tells you the size of the system. Use it when you only hold the model and need the size.

**Call:**

```rust
// in impl<'a, T: Float> Model<'a, T>
pub fn dim(&self) -> usize
```

**Inputs:**

This function has no inputs except the model that it is called on.

**Result:** Type: `usize`. Unit: count. The size `d`, a whole number from 1 to 16.

**Errors:**

This function never fails.

**Example:**

```rust
use ricemath_lindblad::{Complex, Model};
let z = Complex::<f64>::zero();
let h = [z; 4];
let lower = [z, Complex::one(), z, z];
let rates = [1.0];
let model = Model::new(2, &h, &lower, &rates)?;
println!("{}", model.dim());
```

Printed result:

```text
2
```

**Method:** It returns the stored size.

### `Model::jump_count`

**In plain words:** Tells you how many loss channels the model has. Use it to size the list that `jump_probabilities` fills.

**Call:**

```rust
// in impl<'a, T: Float> Model<'a, T>
pub fn jump_count(&self) -> usize
```

**Inputs:**

This function has no inputs except the model that it is called on.

**Result:** Type: `usize`. Unit: count. The number of jump matrices, a whole number from 0 up.

**Errors:**

This function never fails.

**Example:**

```rust
use ricemath_lindblad::{Complex, Model};
let z = Complex::<f64>::zero();
let h = [z; 4];
let lower = [z, Complex::one(), z, z];
let rates = [1.0];
let model = Model::new(2, &h, &lower, &rates)?;
println!("{}", model.jump_count());
```

Printed result:

```text
1
```

**Method:** It returns the stored count.

### `Model::hamiltonian`

**In plain words:** Gives you back the energy matrix that you put in. Use it to check what a model holds.

**Call:**

```rust
// in impl<'a, T: Float> Model<'a, T>
pub fn hamiltonian(&self) -> &'a [Complex<T>]
```

**Inputs:**

This function has no inputs except the model that it is called on.

**Result:** Type: `&'a [Complex<T>]`. Unit: rad per unit time. The slice of `d*d` complex numbers, row by row.

**Errors:**

This function never fails.

**Example:**

```rust
use ricemath_lindblad::{Complex, Model};
let z = Complex::<f64>::zero();
let h = [z; 4];
let lower = [z, Complex::one(), z, z];
let rates = [1.0];
let model = Model::new(2, &h, &lower, &rates)?;
println!("{}", model.hamiltonian().len());
```

Printed result:

```text
4
```

**Method:** It returns the stored slice.

### `Model::jump`

**In plain words:** Gives you one jump matrix of the model. Use it to check which channel has which number.

**Call:**

```rust
// in impl<'a, T: Float> Model<'a, T>
pub fn jump(&self, k: usize) -> &'a [Complex<T>]
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | `usize` | count | the number of the jump matrix | from 0 to `jump_count - 1` |

**Result:** Type: `&'a [Complex<T>]`. Unit: none. The slice of `d*d` complex numbers, row by row.

**Errors:**

- `Error::InvalidInput { name, reason }`: `k` is too large. The call stops the program, so check `k` first. Correct the input that `name` shows.

**Example:**

```rust
use ricemath_lindblad::{Complex, Model};
let z = Complex::<f64>::zero();
let h = [z; 4];
let lower = [z, Complex::one(), z, z];
let rates = [1.0];
let model = Model::new(2, &h, &lower, &rates)?;
let entries: Vec<f64> = model.jump(0).iter().map(|c| c.re).collect();
println!("{entries:?}");
```

Printed result:

```text
[0.0, 1.0, 0.0, 0.0]
```

**Method:** It returns the slice at position `k`.

### `Model::rate`

**In plain words:** Gives you the rate of one loss channel. Use it to check the rates that a model holds.

**Call:**

```rust
// in impl<'a, T: Float> Model<'a, T>
pub fn rate(&self, k: usize) -> T
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | `usize` | count | the number of the jump matrix | from 0 to `jump_count - 1` |

**Result:** Type: `T`. Unit: 1 per unit time. The rate, in 1 per unit time.

**Errors:**

- `Error::InvalidInput { name, reason }`: `k` is too large. The call stops the program, so check `k` first. Correct the input that `name` shows.

**Example:**

```rust
use ricemath_lindblad::{Complex, Model};
let z = Complex::<f64>::zero();
let h = [z; 4];
let lower = [z, Complex::one(), z, z];
let rates = [1.0];
let model = Model::new(2, &h, &lower, &rates)?;
println!("{}", model.rate(0));
```

Printed result:

```text
1
```

**Method:** It returns the stored rate at position `k`.

### `lindblad_rhs`

**In plain words:** Tells you how fast each entry of a state changes right now. Use it when you write your own time-step loop.

**Call:**

```rust
pub fn lindblad_rhs<T: Float>(
    model: &Model<'_, T>,
    rho: &[Complex<T>],
    out: &mut [Complex<T>],
    work: &mut [Complex<T>],
) -> Result<(), Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `&Model<'_, T>` | none | the model | made by `Model::new` |
| `rho` | `&[Complex<T>]` | none | the state | `d*d` complex numbers; trace 1 in normal use; all finite |
| `out` | `&mut [Complex<T>]` | none (storage) | room for `d*d` results | at least that many entries; longer is allowed |
| `work` | `&mut [Complex<T>]` | none (storage) | scratch space of `2*d*d` complex numbers | at least that many entries; longer is allowed |

**Result:** Type: `Result<(), Error>`. Unit: 1 per unit time. `out` holds the rate of change of `rho`, per unit time.

**Errors:**

- `Error::InvalidInput { name, reason }`: An input has a NaN or infinite entry, or `out` or `work` is too short. Correct the input that `name` shows.

**Example:**

```rust
use ricemath_lindblad::{Complex, Model, lindblad_rhs};
let z = Complex::<f64>::zero();
let h = [z; 4];
let lower = [z, Complex::one(), z, z];
let rates = [1.0];
let model = Model::new(2, &h, &lower, &rates)?;
let excited = [z, z, z, Complex::one()];
let (mut out, mut work) = ([z; 4], [z; 8]);
lindblad_rhs(&model, &excited, &mut out, &mut work)?;
let [_, _, _, ee] = out;
println!("{:.4}", ee.re);
```

Printed result:

```text
-1.0000
```

**Method:** It adds the energy term and one loss term for each jump matrix.

### `liouvillian`

**In plain words:** Builds one big matrix that does the same job as the rule above. Use it when you want to study the rule with linear algebra.

**Call:**

```rust
pub fn liouvillian<T: Float>(
    model: &Model<'_, T>,
    out: &mut [Complex<T>],
    work: &mut [Complex<T>],
) -> Result<(), Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `&Model<'_, T>` | none | the model | made by `Model::new` |
| `out` | `&mut [Complex<T>]` | none (storage) | room for `d^2 * d^2` complex numbers | at least that many entries; longer is allowed |
| `work` | `&mut [Complex<T>]` | none (storage) | scratch space of `d*d` complex numbers | at least that many entries; longer is allowed |

**Result:** Type: `Result<(), Error>`. Unit: 1 per unit time. The Liouvillian matrix, row by row, for the row-by-row layout of the state.

**Errors:**

- `Error::InvalidInput { name, reason }`: `out` or `work` is too short. Correct the input that `name` shows.

**Example:**

```rust
use ricemath_lindblad::{Complex, Model, liouvillian};
let z = Complex::<f64>::zero();
let h = [z; 4];
let lower = [z, Complex::one(), z, z];
let rates = [1.0];
let model = Model::new(2, &h, &lower, &rates)?;
let (mut out, mut work) = ([z; 16], [z; 4]);
liouvillian(&model, &mut out, &mut work)?;
let diagonal: Vec<f64> = (0..4).map(|k| out.get(5 * k).map_or(0.0, |c| c.re)).collect();
println!("{diagonal:.4?}");
```

Printed result:

```text
[0.0000, -0.5000, -0.5000, -1.0000]
```

**Method:** It sums the Kronecker products (see Words to know) of the energy and jump matrices.

### `effective_hamiltonian`

**In plain words:** Gives the energy matrix with the losses added as a decay. Use it for quantum jump work.

**Call:**

```rust
pub fn effective_hamiltonian<T: Float>(model: &Model<'_, T>, out: &mut [Complex<T>]) -> Result<(), Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `&Model<'_, T>` | none | the model | made by `Model::new` |
| `out` | `&mut [Complex<T>]` | none (storage) | room for `d*d` complex numbers | at least that many entries; longer is allowed |

**Result:** Type: `Result<(), Error>`. Unit: 1 per unit time. The effective energy matrix (not Hermitian when a rate is above 0).

**Errors:**

- `Error::InvalidInput { name, reason }`: `out` is too short. Correct the input that `name` shows.

**Example:**

```rust
use ricemath_lindblad::{Complex, Model, effective_hamiltonian};
let z = Complex::<f64>::zero();
let h = [z; 4];
let lower = [z, Complex::one(), z, z];
let rates = [1.0];
let model = Model::new(2, &h, &lower, &rates)?;
let mut out = [z; 4];
effective_hamiltonian(&model, &mut out)?;
let [_, _, _, ee] = out;
println!("{:.4} {:.4}", ee.re, ee.im);
```

Printed result:

```text
0.0000 -0.5000
```

**Method:** It subtracts half of i times each rate times jump-dagger-jump from the energy matrix.

### `destroy`

**In plain words:** Builds the matrix that removes one quantum from a mode. Use it as a loss channel or to build other operators.

**Call:**

```rust
pub fn destroy<T: Float>(d: usize, out: &mut [Complex<T>]) -> Result<(), Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `usize` | count | matrix size (a count, no unit) | a whole number from 1 to 16 |
| `out` | `&mut [Complex<T>]` | none (storage) | room for `d*d` complex numbers | at least that many entries; longer is allowed |

**Result:** Type: `Result<(), Error>`. Unit: dimensionless. `out` holds the matrix, row by row.

**Errors:**

- `Error::InvalidInput { name, reason }`: `d` is 0 or above 16, or `out` is too short. Correct the input that `name` shows.

**Example:**

```rust
use ricemath_lindblad::{Complex, destroy};
let mut out = [Complex::<f64>::zero(); 9];
destroy(3, &mut out)?;
println!("{:.4?}", out.iter().map(|c| c.re).collect::<Vec<_>>());
```

Printed result:

```text
[0.0000, 1.0000, 0.0000, 0.0000, 0.0000, 1.4142, 0.0000, 0.0000, 0.0000]
```

**Method:** It puts the square root of n on the line just above the diagonal.

### `create`

**In plain words:** Builds the matrix that adds one quantum to a mode. Use it with `destroy` to build drive terms.

**Call:**

```rust
pub fn create<T: Float>(d: usize, out: &mut [Complex<T>]) -> Result<(), Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `usize` | count | matrix size (a count, no unit) | a whole number from 1 to 16 |
| `out` | `&mut [Complex<T>]` | none (storage) | room for `d*d` complex numbers | at least that many entries; longer is allowed |

**Result:** Type: `Result<(), Error>`. Unit: dimensionless. `out` holds the matrix, row by row.

**Errors:**

- `Error::InvalidInput { name, reason }`: `d` is 0 or above 16, or `out` is too short. Correct the input that `name` shows.

**Example:**

```rust
use ricemath_lindblad::{Complex, create};
let mut out = [Complex::<f64>::zero(); 9];
create(3, &mut out)?;
println!("{:.4?}", out.iter().map(|c| c.re).collect::<Vec<_>>());
```

Printed result:

```text
[0.0000, 0.0000, 0.0000, 1.0000, 0.0000, 0.0000, 0.0000, 1.4142, 0.0000]
```

**Method:** It puts the square root of n on the line just below the diagonal.

### `number_operator`

**In plain words:** Builds the matrix that counts the quanta. Use it to read the mean number of quanta with `expectation`.

**Call:**

```rust
pub fn number_operator<T: Float>(d: usize, out: &mut [Complex<T>]) -> Result<(), Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `usize` | count | matrix size (a count, no unit) | a whole number from 1 to 16 |
| `out` | `&mut [Complex<T>]` | none (storage) | room for `d*d` complex numbers | at least that many entries; longer is allowed |

**Result:** Type: `Result<(), Error>`. Unit: dimensionless. `out` holds the matrix, row by row.

**Errors:**

- `Error::InvalidInput { name, reason }`: `d` is 0 or above 16, or `out` is too short. Correct the input that `name` shows.

**Example:**

```rust
use ricemath_lindblad::{Complex, number_operator};
let mut out = [Complex::<f64>::zero(); 9];
number_operator(3, &mut out)?;
println!("{:.4?}", out.iter().map(|c| c.re).collect::<Vec<_>>());
```

Printed result:

```text
[0.0000, 0.0000, 0.0000, 0.0000, 1.0000, 0.0000, 0.0000, 0.0000, 2.0000]
```

**Method:** It puts 0, 1, 2 and so on on the diagonal.

### `thermal_state`

**In plain words:** Builds the state of a mode in heat balance. Use it as a start state, or to compare with a steady state.

**Call:**

```rust
pub fn thermal_state<T: Float>(
    d: usize,
    nbar: T,
    out: &mut [Complex<T>],
) -> Result<(), Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `usize` | count | matrix size (a count, no unit) | a whole number from 1 to 16 |
| `nbar` | `T` | none | the mean number of quanta (no unit) | finite; at least 0 |
| `out` | `&mut [Complex<T>]` | none (storage) | room for `d*d` complex numbers | at least that many entries; longer is allowed |

**Result:** Type: `Result<(), Error>`. Unit: dimensionless. `out` holds a diagonal matrix with trace 1.

**Errors:**

- `Error::InvalidInput { name, reason }`: `d` is 0 or above 16, `nbar` is negative or not finite, or `out` is too short. Correct the input that `name` shows.

**Example:**

```rust
use ricemath_lindblad::{Complex, thermal_state};
let mut out = [Complex::<f64>::zero(); 9];
thermal_state(3, 0.5, &mut out)?;
let diagonal: Vec<f64> = (0..3).map(|n| out.get(4 * n).map_or(0.0, |c| c.re)).collect();
println!("{diagonal:.4?}");
```

Printed result:

```text
[0.6923, 0.2308, 0.0769]
```

**Method:** It uses weights q^n with q = nbar/(1+nbar) and scales them to sum 1.

### `coherent_ket`

**In plain words:** Builds the state of a mode that acts most like a classical wave. Use it as a start state.

**Call:**

```rust
pub fn coherent_ket<T: Float>(
    d: usize,
    alpha: Complex<T>,
    out: &mut [Complex<T>],
) -> Result<(), Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `usize` | count | matrix size (a count, no unit) | a whole number from 1 to 16 |
| `alpha` | `Complex<T>` | none | a complex number | finite; with size at most 64 |
| `out` | `&mut [Complex<T>]` | none (storage) | room for `d` complex numbers | at least that many entries; longer is allowed |

**Result:** Type: `Result<(), Error>`. Unit: dimensionless. `out` holds a vector with length 1.

**Errors:**

- `Error::InvalidInput { name, reason }`: `d` is 0 or above 16, `alpha` is not finite or larger than 64, or `out` is too short. Correct the input that `name` shows.

**Example:**

```rust
use ricemath_lindblad::{Complex, coherent_ket};
let mut out = [Complex::<f64>::zero(); 4];
coherent_ket(4, Complex::new(1.0, 0.0), &mut out)?;
let chances: Vec<f64> = out.iter().map(|c| c.norm_sqr()).collect();
println!("{chances:.4?}");
```

Printed result:

```text
[0.3750, 0.3750, 0.1875, 0.0625]
```

**Method:** It uses alpha^n / sqrt(n!) and scales the vector to length 1 over the `d` levels.

### `spin_z`

**In plain words:** Builds the spin matrix for the z direction, for spin j = (d-1)/2. Use it as an energy term in a magnetic field.

**Call:**

```rust
pub fn spin_z<T: Float>(d: usize, out: &mut [Complex<T>]) -> Result<(), Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `usize` | count | matrix size (a count, no unit) | a whole number from 1 to 16 |
| `out` | `&mut [Complex<T>]` | none (storage) | room for `d*d` complex numbers | at least that many entries; longer is allowed |

**Result:** Type: `Result<(), Error>`. Unit: hbar. `out` holds the matrix, row by row.

**Errors:**

- `Error::InvalidInput { name, reason }`: `d` is 0 or above 16, or `out` is too short. Correct the input that `name` shows.

**Example:**

```rust
use ricemath_lindblad::{Complex, spin_z};
let mut out = [Complex::<f64>::zero(); 9];
spin_z(3, &mut out)?;
println!("{:.4?}", out.iter().map(|c| c.re).collect::<Vec<_>>());
```

Printed result:

```text
[-1.0000, 0.0000, 0.0000, 0.0000, 0.0000, 0.0000, 0.0000, 0.0000, 1.0000]
```

**Method:** It puts the values from -j to +j on the diagonal.

### `spin_raise`

**In plain words:** Builds the spin matrix that raises the spin value by one step. Use it to build `spin_x` and `spin_y`, or as a drive.

**Call:**

```rust
pub fn spin_raise<T: Float>(d: usize, out: &mut [Complex<T>]) -> Result<(), Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `usize` | count | matrix size (a count, no unit) | a whole number from 1 to 16 |
| `out` | `&mut [Complex<T>]` | none (storage) | room for `d*d` complex numbers | at least that many entries; longer is allowed |

**Result:** Type: `Result<(), Error>`. Unit: hbar. `out` holds the matrix, row by row.

**Errors:**

- `Error::InvalidInput { name, reason }`: `d` is 0 or above 16, or `out` is too short. Correct the input that `name` shows.

**Example:**

```rust
use ricemath_lindblad::{Complex, spin_raise};
let mut out = [Complex::<f64>::zero(); 9];
spin_raise(3, &mut out)?;
println!("{:.4?}", out.iter().map(|c| c.re).collect::<Vec<_>>());
```

Printed result:

```text
[0.0000, 0.0000, 0.0000, 1.4142, 0.0000, 0.0000, 0.0000, 1.4142, 0.0000]
```

**Method:** It fills the line below the diagonal with sqrt((k+1)(d-1-k)).

### `spin_lower`

**In plain words:** Builds the spin matrix that lowers the spin value by one step. Use it as a loss channel for a spin.

**Call:**

```rust
pub fn spin_lower<T: Float>(d: usize, out: &mut [Complex<T>]) -> Result<(), Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `usize` | count | matrix size (a count, no unit) | a whole number from 1 to 16 |
| `out` | `&mut [Complex<T>]` | none (storage) | room for `d*d` complex numbers | at least that many entries; longer is allowed |

**Result:** Type: `Result<(), Error>`. Unit: hbar. `out` holds the matrix, row by row.

**Errors:**

- `Error::InvalidInput { name, reason }`: `d` is 0 or above 16, or `out` is too short. Correct the input that `name` shows.

**Example:**

```rust
use ricemath_lindblad::{Complex, spin_lower};
let mut out = [Complex::<f64>::zero(); 9];
spin_lower(3, &mut out)?;
println!("{:.4?}", out.iter().map(|c| c.re).collect::<Vec<_>>());
```

Printed result:

```text
[0.0000, 1.4142, 0.0000, 0.0000, 0.0000, 1.4142, 0.0000, 0.0000, 0.0000]
```

**Method:** It is the transpose of `spin_raise`.

### `spin_x`

**In plain words:** Builds the spin matrix for the x direction. Use it as a drive term.

**Call:**

```rust
pub fn spin_x<T: Float>(d: usize, out: &mut [Complex<T>]) -> Result<(), Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `usize` | count | matrix size (a count, no unit) | a whole number from 1 to 16 |
| `out` | `&mut [Complex<T>]` | none (storage) | room for `d*d` complex numbers | at least that many entries; longer is allowed |

**Result:** Type: `Result<(), Error>`. Unit: hbar. `out` holds the matrix, row by row.

**Errors:**

- `Error::InvalidInput { name, reason }`: `d` is 0 or above 16, or `out` is too short. Correct the input that `name` shows.

**Example:**

```rust
use ricemath_lindblad::{Complex, spin_x};
let mut out = [Complex::<f64>::zero(); 9];
spin_x(3, &mut out)?;
println!("{:.4?}", out.iter().map(|c| c.re).collect::<Vec<_>>());
```

Printed result:

```text
[0.0000, 0.7071, 0.0000, 0.7071, 0.0000, 0.7071, 0.0000, 0.7071, 0.0000]
```

**Method:** It is half of the sum of `spin_raise` and `spin_lower`.

### `spin_y`

**In plain words:** Builds the spin matrix for the y direction. Use it as a drive term.

**Call:**

```rust
pub fn spin_y<T: Float>(d: usize, out: &mut [Complex<T>]) -> Result<(), Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `usize` | count | matrix size (a count, no unit) | a whole number from 1 to 16 |
| `out` | `&mut [Complex<T>]` | none (storage) | room for `d*d` complex numbers | at least that many entries; longer is allowed |

**Result:** Type: `Result<(), Error>`. Unit: hbar. `out` holds the matrix, row by row.

**Errors:**

- `Error::InvalidInput { name, reason }`: `d` is 0 or above 16, or `out` is too short. Correct the input that `name` shows.

**Example:**

```rust
use ricemath_lindblad::{Complex, spin_y};
let mut out = [Complex::<f64>::zero(); 9];
spin_y(3, &mut out)?;
let imaginary_parts: Vec<f64> = out.iter().map(|c| c.im).collect();
println!("{imaginary_parts:.4?}");
```

Printed result:

```text
[0.0000, 0.7071, 0.0000, -0.7071, 0.0000, 0.7071, 0.0000, -0.7071, 0.0000]
```

**Method:** It is the difference of `spin_raise` and `spin_lower`, divided by 2i.

### `expectation`

**In plain words:** Tells you the average value that a measurement gives on a state. Use it to read out a number such as the mean energy.

**Call:**

```rust
pub fn expectation<T: Float>(
    d: usize,
    op: &[Complex<T>],
    rho: &[Complex<T>],
) -> Result<Complex<T>, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `usize` | count | matrix size (a count, no unit) | a whole number from 1 to 16 |
| `op` | `&[Complex<T>]` | unit of the operator | the measurement matrix | `d*d` complex numbers |
| `rho` | `&[Complex<T>]` | none | the state | `d*d` complex numbers |

**Result:** Type: `Result<Complex<T>, Error>`. Unit: op rho; operator units. One complex number, Tr(op rho). For a Hermitian `op` the imaginary part is near 0.

**Errors:**

- `Error::InvalidInput { name, reason }`: `d` is 0 or above 16, or an entry is NaN or infinite. Correct the input that `name` shows.

**Example:**

```rust
use ricemath_lindblad::{Complex, expectation};
let z = Complex::<f64>::zero();
let rho = [Complex::real(0.75), z, z, Complex::real(0.25)];
let op = [z, z, z, Complex::one()];
let value = expectation(2, &op, &rho)?;
println!("{:.4}", value.re);
```

Printed result:

```text
0.2500
```

**Method:** It sums op[i][j] times rho[j][i].

### `trace_of`

**In plain words:** Tells you the total of the diagonal. Use it to check that a state still has total 1.

**Call:**

```rust
pub fn trace_of<T: Float>(d: usize, a: &[Complex<T>]) -> Result<Complex<T>, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `usize` | count | matrix size (a count, no unit) | a whole number from 1 to 16 |
| `a` | `&[Complex<T>]` | unit of the matrix | a matrix | `d*d` complex numbers |

**Result:** Type: `Result<Complex<T>, Error>`. Unit: input units. One complex number.

**Errors:**

- `Error::InvalidInput { name, reason }`: `d` is 0 or above 16, or an entry is NaN or infinite. Correct the input that `name` shows.

**Example:**

```rust
use ricemath_lindblad::{Complex, trace_of};
let z = Complex::<f64>::zero();
let rho = [Complex::real(0.75), z, z, Complex::real(0.25)];
let trace = trace_of(2, &rho)?;
println!("{:.4}", trace.re);
```

Printed result:

```text
1.0000
```

**Method:** It sums the diagonal.

### `hermiticity_defect`

**In plain words:** Tells you how far a matrix is from being Hermitian. Use it to find rounding damage in a state.

**Call:**

```rust
pub fn hermiticity_defect<T: Float>(d: usize, a: &[Complex<T>]) -> Result<T, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `usize` | count | matrix size (a count, no unit) | a whole number from 1 to 16 |
| `a` | `&[Complex<T>]` | unit of the matrix | a matrix | `d*d` complex numbers |

**Result:** Type: `Result<T, Error>`. Unit: a_ji; input units. A real number at least 0; 0 means Hermitian.

**Errors:**

- `Error::InvalidInput { name, reason }`: `d` is 0 or above 16, or an entry is NaN or infinite. Correct the input that `name` shows.

**Example:**

```rust
use ricemath_lindblad::{Complex, hermiticity_defect};
let z = Complex::<f64>::zero();
let a = [z, Complex::real(1.0), z, z];
let defect = hermiticity_defect(2, &a)?;
println!("{defect:.4}");
```

Printed result:

```text
1.0000
```

**Method:** It takes the largest size of a[i][j] minus the conjugate of a[j][i].

### `purity_of`

**In plain words:** Tells you if a state is pure or mixed. 1 means pure; a lower number means more mixed.

**Call:**

```rust
pub fn purity_of<T: Float>(d: usize, rho: &[Complex<T>]) -> Result<T, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `usize` | count | matrix size (a count, no unit) | a whole number from 1 to 16 |
| `rho` | `&[Complex<T>]` | none | the state | `d*d` complex numbers |

**Result:** Type: `Result<T, Error>`. Unit: rho²; dimensionless for a state. A real number, 1/d to 1 for a true state.

**Errors:**

- `Error::InvalidInput { name, reason }`: `d` is 0 or above 16, or an entry is NaN or infinite. Correct the input that `name` shows.

**Example:**

```rust
use ricemath_lindblad::{Complex, purity_of};
let z = Complex::<f64>::zero();
let rho = [Complex::real(0.75), z, z, Complex::real(0.25)];
let purity = purity_of(2, &rho)?;
println!("{purity:.4}");
```

Printed result:

```text
0.6250
```

**Method:** It sums rho[i][j] times rho[j][i] and takes the real part.

### `hermitian_eigenvalues`

**In plain words:** Gives the basic energy-like numbers of a Hermitian matrix, smallest first. Use it to see the spectrum.

**Call:**

```rust
pub fn hermitian_eigenvalues<T: Float>(
    d: usize,
    a: &[Complex<T>],
    out: &mut [T],
    work: &mut [Complex<T>],
) -> Result<(), Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `usize` | count | matrix size (a count, no unit) | a whole number from 1 to 16 |
| `a` | `&[Complex<T>]` | unit of the matrix | a Hermitian matrix | `d*d` complex numbers |
| `out` | `&mut [T]` | none (storage) | room for `d` real numbers | at least that many entries; longer is allowed |
| `work` | `&mut [Complex<T>]` | none (storage) | scratch space of `d*d` complex numbers | at least that many entries; longer is allowed |

**Result:** Type: `Result<(), Error>`. Unit: input units. `out` holds the eigenvalues in rising order.

**Errors:**

- `Error::InvalidInput { name, reason }`: `d` is 0 or above 16; `a` is not Hermitian or has a NaN or infinite entry; a slice is too short; the method does not converge. Correct the input that `name` shows.

**Example:**

```rust
use ricemath_lindblad::{Complex, hermitian_eigenvalues};
let z = Complex::<f64>::zero();
let (two, one) = (Complex::real(2.0), Complex::real(1.0));
let a = [two, one, one, two];
let (mut values, mut work) = ([0.0; 2], [z; 64]);
hermitian_eigenvalues(2, &a, &mut values, &mut work)?;
println!("{values:.4?}");
```

Printed result:

```text
[1.0000, 3.0000]
```

**Method:** It uses the cyclic Jacobi method with at most 64 sweeps.

### `hermitian_eigensystem`

**In plain words:** Gives the eigenvalues and the matching eigenvectors of a Hermitian matrix. Use it when you need the directions too.

**Call:**

```rust
pub fn hermitian_eigensystem<T: Float>(
    d: usize,
    a: &[Complex<T>],
    values: &mut [T],
    vectors: &mut [Complex<T>],
    work: &mut [Complex<T>],
) -> Result<(), Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `usize` | count | matrix size (a count, no unit) | a whole number from 1 to 16 |
| `a` | `&[Complex<T>]` | unit of the matrix | a Hermitian matrix | `d*d` complex numbers |
| `values` | `&mut [T]` | none (storage) | room for `d` real numbers | at least that many entries; longer is allowed |
| `vectors` | `&mut [Complex<T>]` | none (storage) | room for `d*d` complex numbers | at least that many entries; longer is allowed |
| `work` | `&mut [Complex<T>]` | none (storage) | scratch space of `d*d` complex numbers | at least that many entries; longer is allowed |

**Result:** Type: `Result<(), Error>`. Unit: input units; dimensionless. `values` in rising order; column k of `vectors` belongs to value k.

**Errors:**

- `Error::InvalidInput { name, reason }`: The same causes as `hermitian_eigenvalues`, or `vectors` is too short. Correct the input that `name` shows.

**Example:**

```rust
use ricemath_lindblad::{Complex, hermitian_eigensystem};
let z = Complex::<f64>::zero();
let (two, one) = (Complex::real(2.0), Complex::real(1.0));
let a = [two, one, one, two];
let (mut values, mut vectors, mut work) = ([0.0; 2], [z; 4], [z; 64]);
hermitian_eigensystem(2, &a, &mut values, &mut vectors, &mut work)?;
println!("{values:.4?}");
```

Printed result:

```text
[1.0000, 3.0000]
```

**Method:** It uses the cyclic Jacobi method and keeps the rotations.

### `von_neumann_entropy`

**In plain words:** Tells you how mixed a state is, in one number. 0 means pure; larger means more mixed.

**Call:**

```rust
pub fn von_neumann_entropy<T: Float>(
    d: usize,
    rho: &[Complex<T>],
    work: &mut [Complex<T>],
) -> Result<T, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `usize` | count | matrix size (a count, no unit) | a whole number from 1 to 16 |
| `rho` | `&[Complex<T>]` | none | the state | Hermitian; `d*d` complex numbers |
| `work` | `&mut [Complex<T>]` | none (storage) | scratch space of `d*d + d` complex numbers | at least that many entries; longer is allowed |

**Result:** Type: `Result<T, Error>`. Unit: rho ln rho; dimensionless, nats. A real number from 0 to ln(d), in natural units.

**Errors:**

- `Error::InvalidInput { name, reason }`: `d` is 0 or above 16; `rho` is not Hermitian or has a NaN or infinite entry; `work` is too short; the method does not converge. Correct the input that `name` shows.

**Example:**

```rust
use ricemath_lindblad::{Complex, von_neumann_entropy};
let z = Complex::<f64>::zero();
let rho = [Complex::real(0.5), z, z, Complex::real(0.5)];
let mut work = [z; 64];
let entropy = von_neumann_entropy(2, &rho, &mut work)?;
println!("{entropy:.4}");
```

Printed result:

```text
0.6931
```

**Method:** It finds the eigenvalues and sums minus lambda times ln(lambda).

### `trace_distance`

**In plain words:** Tells you how well you can tell two states apart. 0 means equal; 1 means fully different.

**Call:**

```rust
pub fn trace_distance<T: Float>(
    d: usize,
    rho: &[Complex<T>],
    sigma: &[Complex<T>],
    work: &mut [Complex<T>],
) -> Result<T, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `usize` | count | matrix size (a count, no unit) | a whole number from 1 to 16 |
| `rho` | `&[Complex<T>]` | none | two Hermitian states | `d*d` complex numbers each |
| `sigma` | `&[Complex<T>]` | none | two Hermitian states | `d*d` complex numbers each |
| `work` | `&mut [Complex<T>]` | none (storage) | scratch space of `d*d + d` complex numbers | at least that many entries; longer is allowed |

**Result:** Type: `Result<T, Error>`. Unit: dimensionless. A real number from 0 to 1 for true states.

**Errors:**

- `Error::InvalidInput { name, reason }`: `d` is 0 or above 16; an input is not Hermitian or has a NaN or infinite entry; `work` is too short; the method does not converge. Correct the input that `name` shows.

**Example:**

```rust
use ricemath_lindblad::{Complex, trace_distance};
let z = Complex::<f64>::zero();
let rho = [Complex::one(), z, z, z];
let sigma = [z, z, z, Complex::one()];
let mut work = [z; 64];
let distance = trace_distance(2, &rho, &sigma, &mut work)?;
println!("{distance:.4}");
```

Printed result:

```text
1.0000
```

**Method:** It takes half of the sum of the sizes of the eigenvalues of rho minus sigma.

### `state_fidelity`

**In plain words:** Tells you how close two states are. 1 means equal; 0 means fully different.

**Call:**

```rust
pub fn state_fidelity<T: Float>(
    d: usize,
    rho: &[Complex<T>],
    sigma: &[Complex<T>],
    work: &mut [Complex<T>],
) -> Result<T, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `usize` | count | matrix size (a count, no unit) | a whole number from 1 to 16 |
| `rho` | `&[Complex<T>]` | none | two Hermitian states | `d*d` complex numbers each |
| `sigma` | `&[Complex<T>]` | none | two Hermitian states | `d*d` complex numbers each |
| `work` | `&mut [Complex<T>]` | none (storage) | scratch space of `4*d*d` complex numbers | at least that many entries; longer is allowed |

**Result:** Type: `Result<T, Error>`. Unit: dimensionless. A real number from 0 to 1 for true states (the squared Uhlmann fidelity).

**Errors:**

- `Error::InvalidInput { name, reason }`: `d` is 0 or above 16; an input is not Hermitian or has a NaN or infinite entry; `work` is too short; the method does not converge. Correct the input that `name` shows.

**Example:**

```rust
use ricemath_lindblad::{Complex, state_fidelity};
let z = Complex::<f64>::zero();
let rho = [Complex::one(), z, z, z];
let sigma = [Complex::real(0.5), z, z, Complex::real(0.5)];
let mut work = [z; 64];
let fidelity = state_fidelity(2, &rho, &sigma, &mut work)?;
println!("{fidelity:.4}");
```

Printed result:

```text
0.5000
```

**Method:** It computes the square of the sum of the square roots of the eigenvalues of sqrt(rho) sigma sqrt(rho).

### `complex_expm`

**In plain words:** Computes e to the power of a matrix times a number. Use it for exact evolution or for your own linear systems.

**Call:**

```rust
pub fn complex_expm<T: Float>(
    n: usize,
    a: &[Complex<T>],
    t: T,
    out: &mut [Complex<T>],
    work: &mut [Complex<T>],
) -> Result<(), Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `usize` | count | matrix size | a whole number from 1 to 256 |
| `a` | `&[Complex<T>]` | 1 per unit time | a matrix | `n*n` complex numbers; all finite |
| `t` | `T` | unit time | a real number | finite; any sign |
| `out` | `&mut [Complex<T>]` | none (storage) | room for `n*n` complex numbers | at least that many entries; longer is allowed |
| `work` | `&mut [Complex<T>]` | none (storage) | scratch space of `2*n*n` complex numbers | at least that many entries; longer is allowed |

**Result:** Type: `Result<(), Error>`. Unit: t A; dimensionless. `out` holds exp(t a).

**Errors:**

- `Error::InvalidInput { name, reason }`: `n` is 0 or above 256; `a` or `t` is not finite; a slice is too short; the size of t a or of the result overflows. Correct the input that `name` shows.
- `Error::NoValue { reason }`: The exponential overflows because the norm of `t A` is too large. Use a smaller `t` or a smaller matrix.

**Example:**

```rust
use ricemath_lindblad::{Complex, complex_expm};
let z = Complex::<f64>::zero();
let a = [z, Complex::one(), z, z];
let (mut out, mut work) = ([z; 4], [z; 8]);
complex_expm(2, &a, 2.0, &mut out, &mut work)?;
println!("{:.4?}", out.iter().map(|c| c.re).collect::<Vec<_>>());
```

Printed result:

```text
[1.0000, 2.0000, 0.0000, 1.0000]
```

**Method:** It scales the matrix down, sums a Taylor polynomial and squares the result back.

### `propagator`

**In plain words:** Builds the matrix that moves any state forward by a time t. Use it when you move many states by the same time.

**Call:**

```rust
pub fn propagator<T: Float>(
    model: &Model<'_, T>,
    t: T,
    out: &mut [Complex<T>],
    work: &mut [Complex<T>],
) -> Result<(), Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `&Model<'_, T>` | none | the model | made by `Model::new` |
| `t` | `T` | unit time | time | finite; any sign |
| `out` | `&mut [Complex<T>]` | none (storage) | room for `d^2 * d^2` complex numbers | at least that many entries; longer is allowed |
| `work` | `&mut [Complex<T>]` | none (storage) | scratch space of `3*d^4` complex numbers | at least that many entries; longer is allowed |

**Result:** Type: `Result<(), Error>`. Unit: S t; dimensionless. The matrix exp(S t) of the Liouvillian S.

**Errors:**

- `Error::InvalidInput { name, reason }`: `t` is not finite; a slice is too short; the result overflows. Correct the input that `name` shows.
- `Error::NoValue { reason }`: The matrix exponential overflows because `S t` is too large. Use a smaller `t` or smaller rates.

**Example:**

```rust
use ricemath_lindblad::{Complex, Model, propagator};
let z = Complex::<f64>::zero();
let h = [z; 4];
let lower = [z, Complex::one(), z, z];
let rates = [1.0];
let model = Model::new(2, &h, &lower, &rates)?;
let (mut out, mut work) = ([z; 16], [z; 48]);
propagator(&model, 1.0, &mut out, &mut work)?;
let diagonal: Vec<f64> = (0..4).map(|k| out.get(5 * k).map_or(0.0, |c| c.re)).collect();
println!("{diagonal:.4?}");
```

Printed result:

```text
[1.0000, 0.6065, 0.6065, 0.3679]
```

**Method:** It takes the matrix exponential of the Liouvillian times t.

### `evolve_exact`

**In plain words:** Gives the state after a time t, with no step error. Use it for small systems when you want the best answer.

**Call:**

```rust
pub fn evolve_exact<T: Float>(
    model: &Model<'_, T>,
    rho0: &[Complex<T>],
    t: T,
    out: &mut [Complex<T>],
    work: &mut [Complex<T>],
) -> Result<(), Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `&Model<'_, T>` | none | the model | made by `Model::new` |
| `rho0` | `&[Complex<T>]` | none | the start state | `d*d` complex numbers; all finite |
| `t` | `T` | unit time | time | finite; any sign |
| `out` | `&mut [Complex<T>]` | none (storage) | room for `d*d` complex numbers | at least that many entries; longer is allowed |
| `work` | `&mut [Complex<T>]` | none (storage) | scratch space of `4*d^4` complex numbers | at least that many entries; longer is allowed |

**Result:** Type: `Result<(), Error>`. Unit: t; dimensionless. `out` holds the state at time t.

**Errors:**

- `Error::InvalidInput { name, reason }`: `rho0` or `t` is not finite; a slice is too short; the result overflows. Correct the input that `name` shows.
- `Error::NoValue { reason }`: The matrix exponential overflows because `S t` is too large. Use a smaller `t` or smaller rates.

**Example:**

```rust
use ricemath_lindblad::{Complex, Model, evolve_exact};
let z = Complex::<f64>::zero();
let h = [z; 4];
let lower = [z, Complex::one(), z, z];
let rates = [1.0];
let model = Model::new(2, &h, &lower, &rates)?;
let excited = [z, z, z, Complex::one()];
let (mut out, mut work) = ([z; 4], [z; 64]);
evolve_exact(&model, &excited, 1.0, &mut out, &mut work)?;
let [_, _, _, ee] = out;
println!("{:.4}", ee.re);
```

Printed result:

```text
0.3679
```

**Method:** It applies the propagator to the start state.

### `evolve_rk4`

**In plain words:** Gives the state after a time t, by a fixed number of equal steps. Use it when you want a fast, simple answer and know the step size is small enough.

**Call:**

```rust
pub fn evolve_rk4<T: Float>(
    model: &Model<'_, T>,
    rho0: &[Complex<T>],
    t: T,
    steps: usize,
    out: &mut [Complex<T>],
    work: &mut [Complex<T>],
) -> Result<(), Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `&Model<'_, T>` | none | the model | made by `Model::new` |
| `rho0` | `&[Complex<T>]` | none | the start state | `d*d` complex numbers |
| `t` | `T` | unit time | time | finite |
| `steps` | `usize` | count | number of steps | a whole number from 1 to 1048576 |
| `out` | `&mut [Complex<T>]` | none (storage) | room for `d*d` complex numbers | at least that many entries; longer is allowed |
| `work` | `&mut [Complex<T>]` | none (storage) | scratch space of `5*d*d` complex numbers | at least that many entries; longer is allowed |

**Result:** Type: `Result<(), Error>`. Unit: t; dimensionless. `out` holds the state at time t.

**Errors:**

- `Error::InvalidInput { name, reason }`: `rho0` or `t` is not finite; `steps` is 0 or above 1048576; a slice is too short. Correct the input that `name` shows.

**Example:**

```rust
use ricemath_lindblad::{Complex, Model, evolve_rk4};
let z = Complex::<f64>::zero();
let h = [z; 4];
let lower = [z, Complex::one(), z, z];
let rates = [1.0];
let model = Model::new(2, &h, &lower, &rates)?;
let excited = [z, z, z, Complex::one()];
let (mut out, mut work) = ([z; 4], [z; 64]);
evolve_rk4(&model, &excited, 1.0, 100, &mut out, &mut work)?;
let [_, _, _, ee] = out;
println!("{:.4}", ee.re);
```

Printed result:

```text
0.3679
```

**Method:** It uses the classical fourth-order Runge-Kutta method.

### `evolve_rk4_driven`

**In plain words:** Does the same as `evolve_rk4`, but the energy changes with a cosine drive. Use it for a system under a periodic field.

**Call:**

```rust
pub fn evolve_rk4_driven<T: Float>(
    model: &Model<'_, T>,
    h1: &[Complex<T>],
    omega: T,
    rho0: &[Complex<T>],
    t: T,
    steps: usize,
    out: &mut [Complex<T>],
    work: &mut [Complex<T>],
) -> Result<(), Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `&Model<'_, T>` | none | the model | made by `Model::new` |
| `h1` | `&[Complex<T>]` | rad per unit time | the drive matrix | Hermitian; `d*d` complex numbers; same unit as `h` |
| `omega` | `T` | rad per unit time | drive angular frequency | rad per unit time; finite; any sign |
| `rho0` | `&[Complex<T>]` | none | the start state | `d*d` complex numbers |
| `t` | `T` | unit time | time | finite |
| `steps` | `usize` | count | whole number from 1 to 1048576 | none |
| `out` | `&mut [Complex<T>]` | none (storage) | room for `d*d` complex numbers | at least that many entries; longer is allowed |
| `work` | `&mut [Complex<T>]` | none (storage) | scratch space of `5*d*d` complex numbers | at least that many entries; longer is allowed |

**Result:** Type: `Result<(), Error>`. Unit: t; dimensionless. `out` holds the state at time t.

**Errors:**

- `Error::InvalidInput { name, reason }`: `h1` is not Hermitian; `omega`, `rho0` or `t` is not finite; `steps` is out of range; a slice is too short. Correct the input that `name` shows.

**Example:**

```rust
use ricemath_lindblad::{Complex, Model, evolve_rk4_driven};
let z = Complex::<f64>::zero();
let h = [z; 4];
let lower = [z, Complex::one(), z, z];
let rates = [1.0];
let model = Model::new(2, &h, &lower, &rates)?;
let excited = [z, z, z, Complex::one()];
let h1 = [z, Complex::real(0.5), Complex::real(0.5), z];
let (mut out, mut work) = ([z; 4], [z; 64]);
evolve_rk4_driven(&model, &h1, 1.0, &excited, 1.0, 200, &mut out, &mut work)?;
let [_, _, _, ee] = out;
println!("{:.4}", ee.re);
```

Printed result:

```text
0.3221
```

**Method:** It uses the fourth-order Runge-Kutta method with the energy H + cos(omega s) H1.

### `evolve_adaptive`

**In plain words:** Gives the state after a time t, and picks the step size for you to meet an error limit. Use it when you do not know a good step size.

**Call:**

```rust
pub fn evolve_adaptive<T: Float>(
    model: &Model<'_, T>,
    rho0: &[Complex<T>],
    t: T,
    tol: T,
    out: &mut [Complex<T>],
    work: &mut [Complex<T>],
) -> Result<usize, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `&Model<'_, T>` | none | the model | made by `Model::new` |
| `rho0` | `&[Complex<T>]` | none | the start state | `d*d` complex numbers |
| `t` | `T` | unit time | time | finite; at least 0 |
| `tol` | `T` | none | the error limit | relative; finite; from 64 times the machine precision to 1/16 |
| `out` | `&mut [Complex<T>]` | none (storage) | room for `d*d` complex numbers | at least that many entries; longer is allowed |
| `work` | `&mut [Complex<T>]` | none (storage) | scratch space | at least that many entries; longer is allowed |

**Result:** Type: `Result<usize, Error>`. Unit: t; count. `out` holds the state at time t. The function returns the number of accepted steps.

**Errors:**

- `Error::InvalidInput { name, reason }`: `t` is negative; `tol` is out of range; `rho0` is not finite; a slice is too short; the method needs more than 100000 attempts. Correct the input that `name` shows.
- `Error::NoValue { reason }`: The method reaches its limit of attempts. Use a larger `tol`, a shorter `t` or smaller rates.

**Example:**

```rust
use ricemath_lindblad::{Complex, Model, evolve_adaptive};
let z = Complex::<f64>::zero();
let h = [z; 4];
let lower = [z, Complex::one(), z, z];
let rates = [1.0];
let model = Model::new(2, &h, &lower, &rates)?;
let excited = [z, z, z, Complex::one()];
let (mut out, mut work) = ([z; 4], [z; 64]);
let steps = evolve_adaptive(&model, &excited, 1.0, 1e-8, &mut out, &mut work)?;
let [_, _, _, ee] = out;
println!("{:.4} after {steps} steps", ee.re);
```

Printed result:

```text
0.3679 after 11 steps
```

**Method:** It uses the Dormand-Prince 5(4) pair and changes the step size from the error estimate.

### `steady_state`

**In plain words:** Tells you the state that the system reaches after a long time. Use it to see the end point without a time loop.

**Call:**

```rust
pub fn steady_state<T: Float>(
    model: &Model<'_, T>,
    out: &mut [Complex<T>],
    work: &mut [Complex<T>],
) -> Result<(), Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `&Model<'_, T>` | none | the model | made by `Model::new` |
| `out` | `&mut [Complex<T>]` | none (storage) | room for `d*d` complex numbers | at least that many entries; longer is allowed |
| `work` | `&mut [Complex<T>]` | none (storage) | scratch space | at least that many entries; longer is allowed |

**Result:** Type: `Result<(), Error>`. Unit: dimensionless. `out` holds the steady state, with trace 1.

**Errors:**

- `Error::InvalidInput { name, reason }`: A slice is too short, or the steady state is not unique (for example a model with no loss). Correct the input that `name` shows.
- `Error::NoValue { reason }`: A pivot of the elimination is zero or very small, so the steady state is not unique or not stable. Check that the model has one steady state.

**Example:**

```rust
use ricemath_lindblad::{Complex, Model, steady_state};
let z = Complex::<f64>::zero();
let h = [z; 4];
let lower = [z, Complex::one(), z, z];
let rates = [1.0];
let model = Model::new(2, &h, &lower, &rates)?;
let (mut out, mut work) = ([z; 4], [z; 64]);
steady_state(&model, &mut out, &mut work)?;
let [ground, ..] = out;
println!("ground population {:.4}", ground.re);
```

Printed result:

```text
ground population 1.0000
```

**Method:** It solves the Liouvillian equation with the trace row by Gaussian elimination.

### `two_time_correlation`

**In plain words:** Tells you how a measurement now relates to a measurement after a delay. Use it for spectra and decay times.

**Call:**

```rust
pub fn two_time_correlation<T: Float>(
    model: &Model<'_, T>,
    a: &[Complex<T>],
    b: &[Complex<T>],
    rho: &[Complex<T>],
    tau: T,
    work: &mut [Complex<T>],
) -> Result<Complex<T>, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `&Model<'_, T>` | none | the model | made by `Model::new` |
| `a` | `&[Complex<T>]` | unit of the operator | two measurement matrices | `d*d` complex numbers each |
| `b` | `&[Complex<T>]` | unit of the operator | two measurement matrices | `d*d` complex numbers each |
| `rho` | `&[Complex<T>]` | none | the state | `d*d` complex numbers |
| `tau` | `T` | unit time | the delay | finite; at least 0 |
| `work` | `&mut [Complex<T>]` | none (storage) | scratch space of `4*d^4 + 2*d^2` complex numbers | at least that many entries; longer is allowed |

**Result:** Type: `Result<Complex<T>, Error>`. Unit: operator units. One complex number, C(tau).

**Errors:**

- `Error::InvalidInput { name, reason }`: An input is not finite; `tau` is negative; `work` is too short; the exponential overflows. Correct the input that `name` shows.
- `Error::NoValue { reason }`: The matrix exponential overflows because `S tau` is too large. Use a smaller `tau` or smaller rates.

**Example:**

```rust
use ricemath_lindblad::{Complex, Model, two_time_correlation};
let z = Complex::<f64>::zero();
let h = [z; 4];
let lower = [z, Complex::one(), z, z];
let rates = [1.0];
let model = Model::new(2, &h, &lower, &rates)?;
let excited = [z, z, z, Complex::one()];
let raise = [z, z, Complex::one(), z];
let mut work = [z; 72];
let value = two_time_correlation(&model, &raise, &lower, &excited, 1.0, &mut work)?;
println!("{:.4}", value.re);
```

Printed result:

```text
0.6065
```

**Method:** It uses the quantum regression rule with the propagator.

### `correlation_series`

**In plain words:** Does the same for many equally spaced delays. Use it to draw a whole curve.

**Call:**

```rust
pub fn correlation_series<T: Float>(
    model: &Model<'_, T>,
    a: &[Complex<T>],
    b: &[Complex<T>],
    rho: &[Complex<T>],
    dtau: T,
    out: &mut [Complex<T>],
    work: &mut [Complex<T>],
) -> Result<(), Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `&Model<'_, T>` | none | the model | made by `Model::new` |
| `a` | `&[Complex<T>]` | unit of the operator | two measurement matrices | `d*d` complex numbers each |
| `b` | `&[Complex<T>]` | unit of the operator | two measurement matrices | `d*d` complex numbers each |
| `rho` | `&[Complex<T>]` | none | the state | `d*d` complex numbers |
| `dtau` | `T` | unit time | the gap between delays | finite; at least 0 |
| `out` | `&mut [Complex<T>]` | none (storage) | room for one complex number for each delay; it must hold at least 1 | at least that many entries; longer is allowed |
| `work` | `&mut [Complex<T>]` | none (storage) | scratch space of `4*d^4 + 2*d^2` complex numbers | at least that many entries; longer is allowed |

**Result:** Type: `Result<(), Error>`. Unit: operator units. `out[m]` holds C(m times dtau).

**Errors:**

- `Error::InvalidInput { name, reason }`: An input is not finite; `dtau` is negative; `out` is empty; `work` is too short; the exponential overflows. Correct the input that `name` shows.
- `Error::NoValue { reason }`: The matrix exponential overflows because `S dtau` is too large. Use a smaller `dtau` or smaller rates.

**Example:**

```rust
use ricemath_lindblad::{Complex, Model, correlation_series};
let z = Complex::<f64>::zero();
let h = [z; 4];
let lower = [z, Complex::one(), z, z];
let rates = [1.0];
let model = Model::new(2, &h, &lower, &rates)?;
let excited = [z, z, z, Complex::one()];
let raise = [z, z, Complex::one(), z];
let (mut out, mut work) = ([z; 3], [z; 72]);
correlation_series(&model, &raise, &lower, &excited, 0.5, &mut out, &mut work)?;
println!("{:.4?}", out.iter().map(|c| c.re).collect::<Vec<_>>());
```

Printed result:

```text
[1.0000, 0.7788, 0.6065]
```

**Method:** It computes the propagator for `dtau` once and applies it again for each next delay.

### `qubit_relaxation`

**In plain words:** Tells you how a free qubit decays and loses its phase over time.

**Call:**

```rust
pub fn qubit_relaxation<T: Float>(
    gamma1: T,
    gamma_phi: T,
    omega: T,
    rho0: &[Complex<T>],
    t: T,
    out: &mut [Complex<T>],
) -> Result<(), Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gamma1` | `T` | 1 per unit time | decay rate | 1 per unit time; at least 0 |
| `gamma_phi` | `T` | 1 per unit time | dephasing rate | 1 per unit time; at least 0 |
| `omega` | `T` | rad per unit time | qubit angular frequency | rad per unit time; finite |
| `rho0` | `&[Complex<T>]` | none | the start state | 4 complex numbers; Hermitian |
| `t` | `T` | unit time | time | finite; at least 0 |
| `out` | `&mut [Complex<T>]` | none (storage) | room for 4 complex numbers | at least that many entries; longer is allowed |

**Result:** Type: `Result<(), Error>`. Unit: t; dimensionless. `out` holds the state at time t.

**Errors:**

- `Error::InvalidInput { name, reason }`: A rate is negative, `omega` or `t` is not finite or negative, `rho0` is not Hermitian, or `out` is too short. Correct the input that `name` shows.

**Example:**

```rust
use ricemath_lindblad::{Complex, qubit_relaxation};
let z = Complex::<f64>::zero();
let excited = [z, z, z, Complex::one()];
let mut out = [z; 4];
qubit_relaxation(1.0, 0.0, 0.0, &excited, 1.0, &mut out)?;
let [_, _, _, ee] = out;
println!("{:.4}", ee.re);
```

Printed result:

```text
0.3679
```

**Method:** It uses the closed formulas with exp(-gamma1 t) and exp(-gamma2 t).

### `qubit_thermal_relaxation`

**In plain words:** Tells you how a qubit in a warm bath moves to heat balance.

**Call:**

```rust
pub fn qubit_thermal_relaxation<T: Float>(
    gamma1: T,
    nbar: T,
    gamma_phi: T,
    omega: T,
    rho0: &[Complex<T>],
    t: T,
    out: &mut [Complex<T>],
) -> Result<(), Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gamma1` | `T` | 1 per unit time | decay rate | 1 per unit time; at least 0 |
| `nbar` | `T` | none | mean number of bath quanta | at least 0 |
| `gamma_phi` | `T` | 1 per unit time | dephasing rate | at least 0 |
| `omega` | `T` | rad per unit time | angular frequency | finite |
| `rho0` | `&[Complex<T>]` | none | the start state | 4 complex numbers; Hermitian |
| `t` | `T` | unit time | time | finite; at least 0 |
| `out` | `&mut [Complex<T>]` | none (storage) | room for 4 complex numbers | at least that many entries; longer is allowed |

**Result:** Type: `Result<(), Error>`. Unit: t; dimensionless. `out` holds the state at time t.

**Errors:**

- `Error::InvalidInput { name, reason }`: A rate or `nbar` is negative; `omega` or `t` is not finite; `rho0` is not Hermitian; `out` is too short; a result is not finite. Correct the input that `name` shows.

**Example:**

```rust
use ricemath_lindblad::{Complex, qubit_thermal_relaxation};
let z = Complex::<f64>::zero();
let excited = [z, z, z, Complex::one()];
let mut out = [z; 4];
qubit_thermal_relaxation(1.0, 0.5, 0.0, 0.0, &excited, 1.0, &mut out)?;
let [_, _, _, ee] = out;
println!("{:.4}", ee.re);
```

Printed result:

```text
0.3515
```

**Method:** It uses the closed formulas with the total rate gamma1 (2 nbar + 1).

### `driven_qubit_steady_state`

**In plain words:** Tells you the state that a qubit reaches under a steady drive with loss.

**Call:**

```rust
pub fn driven_qubit_steady_state<T: Float>(
    omega_rabi: T,
    detuning: T,
    gamma1: T,
    gamma_phi: T,
    out: &mut [Complex<T>],
) -> Result<(), Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `omega_rabi` | `T` | rad per unit time | drive strength | rad per unit time; finite |
| `detuning` | `T` | rad per unit time | drive minus qubit frequency | rad per unit time; finite |
| `gamma1` | `T` | 1 per unit time | decay rate | above 0 |
| `gamma_phi` | `T` | 1 per unit time | dephasing rate | at least 0 |
| `out` | `&mut [Complex<T>]` | none (storage) | room for 4 complex numbers | at least that many entries; longer is allowed |

**Result:** Type: `Result<(), Error>`. Unit: dimensionless. `out` holds the steady state.

**Errors:**

- `Error::InvalidInput { name, reason }`: `gamma1` is 0 or negative; `gamma_phi` is negative; an input is not finite; `out` is too short. Correct the input that `name` shows.

**Example:**

```rust
use ricemath_lindblad::{Complex, driven_qubit_steady_state};
let mut out = [Complex::<f64>::zero(); 4];
driven_qubit_steady_state(1.0, 0.0, 1.0, 0.0, &mut out)?;
let [_, _, _, ee] = out;
println!("{:.4}", ee.re);
```

Printed result:

```text
0.3333
```

**Method:** It uses the closed solution of the optical Bloch equations.

### `bloch_vector`

**In plain words:** Turns a qubit state into three coordinates on a ball. Use it to draw the state.

**Call:**

```rust
pub fn bloch_vector<T: Float>(rho: &[Complex<T>], out: &mut [T]) -> Result<(), Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rho` | `&[Complex<T>]` | none | the state | 4 complex numbers; Hermitian |
| `out` | `&mut [T]` | none (storage) | room for 3 real numbers | at least that many entries; longer is allowed |

**Result:** Type: `Result<(), Error>`. Unit: dimensionless. `out` holds x, y and z.

**Errors:**

- `Error::InvalidInput { name, reason }`: `rho` is not Hermitian or not finite, or `out` is too short. Correct the input that `name` shows.

**Example:**

```rust
use ricemath_lindblad::{Complex, bloch_vector};
let z = Complex::<f64>::zero();
let excited = [z, z, z, Complex::one()];
let mut out = [0.0; 3];
bloch_vector(&excited, &mut out)?;
println!("{out:.4?}");
```

Printed result:

```text
[0.0000, 0.0000, 1.0000]
```

**Method:** It takes x = 2 Re r10, y = 2 Im r10 and z = r11 - r00.

### `bloch_state`

**In plain words:** Turns three ball coordinates into a qubit state. It is the reverse of `bloch_vector`.

**Call:**

```rust
pub fn bloch_state<T: Float>(
    x: T,
    y: T,
    z: T,
    out: &mut [Complex<T>],
) -> Result<(), Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | none | the coordinates | finite |
| `y` | `T` | none | the coordinates | finite |
| `z` | `T` | none | the coordinates | finite |
| `out` | `&mut [Complex<T>]` | none (storage) | room for 4 complex numbers | at least that many entries; longer is allowed |

**Result:** Type: `Result<(), Error>`. Unit: dimensionless. `out` holds the state.

**Errors:**

- `Error::InvalidInput { name, reason }`: A coordinate is not finite, or `out` is too short. Correct the input that `name` shows.

**Example:**

```rust
use ricemath_lindblad::{Complex, bloch_state};
let mut out = [Complex::<f64>::zero(); 4];
bloch_state(0.0, 0.0, 1.0, &mut out)?;
println!("{:.4?}", out.iter().map(|c| c.re).collect::<Vec<_>>());
```

Printed result:

```text
[0.0000, 0.0000, 0.0000, 1.0000]
```

**Method:** It puts (1-z)/2 and (1+z)/2 on the diagonal and (x + i y)/2 below it.

### `normalize_ket`

**In plain words:** Scales a state vector so its length is 1.

**Call:**

```rust
pub fn normalize_ket<T: Float>(
    d: usize,
    psi: &[Complex<T>],
    out: &mut [Complex<T>],
) -> Result<T, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `usize` | count | matrix size (a count, no unit) | a whole number from 1 to 16 |
| `psi` | `&[Complex<T>]` | none | a vector | `d` complex numbers; finite |
| `out` | `&mut [Complex<T>]` | none (storage) | room for `d` complex numbers | at least that many entries; longer is allowed |

**Result:** Type: `Result<T, Error>`. Unit: dimensionless. `out` holds the scaled vector. The function returns the old length.

**Errors:**

- `Error::InvalidInput { name, reason }`: `d` is out of range; `psi` is not finite; `out` is too short; `psi` is the zero vector. Correct the input that `name` shows.
- `Error::NoValue { reason }`: `psi` is the zero vector, so it has no direction. Give a vector that is not zero.

**Example:**

```rust
use ricemath_lindblad::{Complex, normalize_ket};
let psi = [Complex::real(3.0), Complex::real(4.0)];
let mut out = [Complex::<f64>::zero(); 2];
let norm = normalize_ket(2, &psi, &mut out)?;
println!("{norm:.4} {:.4?}", out.iter().map(|c| c.re).collect::<Vec<_>>());
```

Printed result:

```text
5.0000 [0.6000, 0.8000]
```

**Method:** It divides the vector by its length.

### `jump_probabilities`

**In plain words:** Tells you how likely each loss channel is to fire now.

**Call:**

```rust
pub fn jump_probabilities<T: Float>(
    model: &Model<'_, T>,
    psi: &[Complex<T>],
    out: &mut [T],
) -> Result<T, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `&Model<'_, T>` | none | the model | made by `Model::new` |
| `psi` | `&[Complex<T>]` | none | a state vector | `d` complex numbers |
| `out` | `&mut [T]` | none (storage) | room for one real number for each jump matrix | at least that many entries; longer is allowed |

**Result:** Type: `Result<T, Error>`. Unit: 1 per unit time. `out[k]` is the rate of channel k, in 1 per unit time. The function returns the total.

**Errors:**

- `Error::InvalidInput { name, reason }`: `psi` is not finite, or `out` is too short. Correct the input that `name` shows.

**Example:**

```rust
use ricemath_lindblad::{Complex, Model, jump_probabilities};
let z = Complex::<f64>::zero();
let h = [z; 4];
let lower = [z, Complex::one(), z, z];
let rates = [1.0];
let model = Model::new(2, &h, &lower, &rates)?;
let psi = [z, Complex::one()];
let mut out = [0.0; 1];
let total = jump_probabilities(&model, &psi, &mut out)?;
println!("{total:.4} {out:.4?}");
```

Printed result:

```text
1.0000 [1.0000]
```

**Method:** It takes rate k times the squared length of jump matrix k applied to `psi`.

### `apply_jump`

**In plain words:** Gives the state right after one loss channel fired.

**Call:**

```rust
pub fn apply_jump<T: Float>(
    model: &Model<'_, T>,
    which: usize,
    psi: &[Complex<T>],
    out: &mut [Complex<T>],
) -> Result<(), Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `&Model<'_, T>` | none | the model | made by `Model::new` |
| `which` | `usize` | count | the channel number | below `jump_count` |
| `psi` | `&[Complex<T>]` | none | a state vector | `d` complex numbers |
| `out` | `&mut [Complex<T>]` | none (storage) | room for `d` complex numbers | at least that many entries; longer is allowed |

**Result:** Type: `Result<(), Error>`. Unit: dimensionless. `out` holds the new vector with length 1.

**Errors:**

- `Error::InvalidInput { name, reason }`: `which` is too large; `psi` is not finite; `out` is too short; the channel gives the zero vector. Correct the input that `name` shows.
- `Error::NoValue { reason }`: The chosen jump matrix turns `psi` into the zero vector, so the result has no direction. Choose another channel or another `psi`.

**Example:**

```rust
use ricemath_lindblad::{Complex, Model, apply_jump};
let z = Complex::<f64>::zero();
let h = [z; 4];
let lower = [z, Complex::one(), z, z];
let rates = [1.0];
let model = Model::new(2, &h, &lower, &rates)?;
let psi = [z, Complex::one()];
let mut out = [z; 2];
apply_jump(&model, 0, &psi, &mut out)?;
println!("{:.4?}", out.iter().map(|c| c.re).collect::<Vec<_>>());
```

Printed result:

```text
[1.0000, 0.0000]
```

**Method:** It applies the jump matrix and scales the result to length 1.

### `no_jump_evolve`

**In plain words:** Tells you how a state evolves while no jump happens, and how likely that is.

**Call:**

```rust
pub fn no_jump_evolve<T: Float>(
    model: &Model<'_, T>,
    psi: &[Complex<T>],
    t: T,
    out: &mut [Complex<T>],
    work: &mut [Complex<T>],
) -> Result<T, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `&Model<'_, T>` | none | the model | made by `Model::new` |
| `psi` | `&[Complex<T>]` | none | a state vector | `d` complex numbers |
| `t` | `T` | unit time | time | finite; at least 0 |
| `out` | `&mut [Complex<T>]` | none (storage) | room for `d` complex numbers | at least that many entries; longer is allowed |
| `work` | `&mut [Complex<T>]` | none (storage) | scratch space | at least that many entries; longer is allowed |

**Result:** Type: `Result<T, Error>`. Unit: dimensionless. `out` holds the vector, not scaled. The function returns its squared length: the chance of no jump up to time t.

**Errors:**

- `Error::InvalidInput { name, reason }`: `psi` or `t` is not finite; `t` is negative; a slice is too short. Correct the input that `name` shows.

**Example:**

```rust
use ricemath_lindblad::{Complex, Model, no_jump_evolve};
let z = Complex::<f64>::zero();
let h = [z; 4];
let lower = [z, Complex::one(), z, z];
let rates = [1.0];
let model = Model::new(2, &h, &lower, &rates)?;
let psi = [z, Complex::one()];
let (mut out, mut work) = ([z; 2], [z; 64]);
let survival = no_jump_evolve(&model, &psi, 1.0, &mut out, &mut work)?;
println!("{survival:.4}");
```

Printed result:

```text
0.3679
```

**Method:** It applies exp(-i H_eff t) to the vector.

### `jump_trajectory`

**In plain words:** Follows one random history of the system up to time t. You give the random numbers.

**Call:**

```rust
pub fn jump_trajectory<T: Float>(
    model: &Model<'_, T>,
    psi0: &[Complex<T>],
    t: T,
    uniforms: &[T],
    out: &mut [Complex<T>],
    work: &mut [Complex<T>],
) -> Result<usize, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `&Model<'_, T>` | none | the model | made by `Model::new` |
| `psi0` | `&[Complex<T>]` | none | the start vector | `d` complex numbers |
| `t` | `T` | unit time | time | finite; at least 0 |
| `uniforms` | `&[T]` | none | random numbers | each above 0 and below 1; use two for each jump and the list must be long enough |
| `out` | `&mut [Complex<T>]` | none (storage) | room for `d` complex numbers | at least that many entries; longer is allowed |
| `work` | `&mut [Complex<T>]` | none (storage) | scratch space | at least that many entries; longer is allowed |

**Result:** Type: `Result<usize, Error>`. Unit: count. `out` holds the vector at time t, with length 1. The function returns the number of jumps.

**Errors:**

- `Error::InvalidInput { name, reason }`: An input is not valid; a slice is too short; `psi0` is the zero vector; the random numbers run out; there are more than 4096 jumps. Correct the input that `name` shows.
- `Error::NoValue { reason }`: The start vector is the zero vector, the random numbers run out, or the history has more than 4096 jumps. Give a vector that is not zero, more random numbers, or a shorter time.

**Example:**

```rust
use ricemath_lindblad::{Complex, Model, jump_trajectory};
let z = Complex::<f64>::zero();
let h = [z; 4];
let lower = [z, Complex::one(), z, z];
let rates = [1.0];
let model = Model::new(2, &h, &lower, &rates)?;
let psi = [z, Complex::one()];
let uniforms = [0.3, 0.6, 0.9, 0.2];
let (mut out, mut work) = ([z; 2], [z; 64]);
let jumps = jump_trajectory(&model, &psi, 3.0, &uniforms, &mut out, &mut work)?;
let chances: Vec<f64> = out.iter().map(|c| c.norm_sqr()).collect();
println!("{jumps} jumps, final chances {chances:.4?}");
```

Printed result:

```text
1 jumps, final chances [1.0000, 0.0000]
```

**Method:** It finds each waiting time by bisection and picks the channel from the second random number.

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

The sealed `Float` trait supports `f32` and `f64`. Choose `Complex::<f32>` or `Complex::<f64>`.
Use the same type for rates, times and tolerances. All transcendental math uses `libm`.
The library allocates nothing and forbids unsafe code.

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/validation-report.json) covers all 25 functions of release 0.1.
For each float type, it has 381 rows: 141 expected-error rows and 236 comparison rows against NumPy and SciPy.

What was compared:

- Each function against a high-precision calculation (mpmath at 60 digits). A second calculation checks the first one.
- Each function against NumPy and SciPy in float64.
- Properties, for example that evolution keeps the trace and the Hermitian form.

Each row has a bound: error <= `k * epsilon * scale`.
The report gives `worst_error` in units of `epsilon * scale`.
`k` is the largest bound factor for that function and type.

The largest error:

- Of the exact methods, `evolve_exact` has the largest error: 2775.000 for `f64` and 1599.748 for `f32`.
- `evolve_adaptive` has a larger number for `f64` (1651601581018.551) and for `f32` (3076.383), because its rows include the error of the method at the tolerance that the caller supplies.
- The check of RK4 tests the discrete RK4 method. Thus its bound excludes time-discretization error.
- These results do not give a uniform physical accuracy guarantee.
- The methods and bounds are in the [specifications](https://github.com/ricemath/ricemath-lindblad/blob/main/spec/).

## Sources

The methods come from the published literature. The code is new: no upstream code is ported.

- Lindblad equation and generator: Lindblad (1976); Gorini, Kossakowski and Sudarshan (1976).
- Master equation, propagation, steady state and qubits: Breuer and Petruccione.
- Oscillator operators and states: Walls and Milburn; Gerry and Knight.
- Expectation values and state checks: Nielsen and Chuang.
- Qubit optical Bloch equations: Allen and Eberly.
- Runge-Kutta 4: Butcher.
- Adaptive Dormand-Prince pair: Dormand and Prince (1980); Hairer, Norsett and Wanner.
- Matrix exponential: Moler and Van Loan (2003); Higham (2005).
- Steady-state elimination: Golub and Van Loan.
- Quantum jump method: Dalibard, Castin and Molmer (1992); Dum, Zoller and Ritsch (1992); Plenio and Knight (1998).
- Test values: mpmath 1.4.1, NumPy 2.5.5 and SciPy 1.18.1 (BSD-3-Clause).

[PROVENANCE.md](https://github.com/ricemath/ricemath-lindblad/blob/main/PROVENANCE.md) lists each source, its licence and whether its text was read. See also [spec/](https://github.com/ricemath/ricemath-lindblad/blob/main/spec/) and [NOTICE](https://github.com/ricemath/ricemath-lindblad/blob/main/NOTICE).

## Release notes

### Unreleased

- Sixteen new functions: `spin_z`, `spin_raise`, `spin_lower`, `spin_x`, `spin_y`, `hermitian_eigenvalues`, `hermitian_eigensystem`, `von_neumann_entropy`, `trace_distance`, `state_fidelity`, `evolve_rk4_driven`, `two_time_correlation`, `correlation_series`, `qubit_thermal_relaxation`, `bloch_vector` and `bloch_state`.
- A page for each function, with plain words, inputs, result, errors, an example and the method.

### 0.1.1 (2026-12-08)

- Crate `ricemath-lindblad` 0.1.1 on crates.io.

### 0.1.0 (2026-12-08)

First release, for `f32` and `f64`, with 25 functions:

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

Other packages of this library have their own pages: Python `pyrmathlindblad` 0.1.1 (2026-12-11) and JavaScript `@ricemath/lindblad` 0.1.1 (2026-12-12).

See the full list in [CHANGELOG.md](https://github.com/ricemath/ricemath-lindblad/blob/main/CHANGELOG.md).

## Help

Ask a question or report a problem on the [issues page](https://github.com/ricemath/ricemath-lindblad/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-lindblad/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-lindblad/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
