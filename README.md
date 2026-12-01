# ricemath-lindblad

The Lindblad master equation in Rust for `f32` and `f64`, for small dense open quantum systems: the
right side of the equation, the Liouvillian matrix and the effective Hamiltonian; ladder operators,
thermal and coherent states; expectation values and state checks; the exponential of a complex matrix;
time evolution by the exact propagator, by fixed-step Runge-Kutta 4 and by the adaptive Dormand-Prince
5(4) pair; the steady state; closed forms for one qubit; and quantum jump trajectories from uniform
numbers that the caller gives. `no_std`, no allocation (caller slices), no unsafe code, complex numbers
inside the crate, results bit-identical on every platform (all math through `libm`).

## Status: release 0.1 ready; the owner publishes

All planned function rows are merged, and the validation report and gate are current. The crate has
`publish = false` until the owner publishes it. Nothing has been published.

Every function is checked against an mpmath oracle at 60 digits (two independent calculations that must
agree), against numpy and scipy in float64, and by properties. Each tolerance is measured for the stated
method; the `f32` rows are tight enough that a ket norm or a driven-qubit steady state without scaling
by a power of two fails.

```rust
use ricemath_lindblad::{Complex, Model, lindblad_rhs};

// A qubit (basis |g>, |e>) that decays |e> -> |g> at the rate 1, in the state |e>.
let z = Complex::zero();
let (h, lower) = ([z; 4], [z, Complex::one(), z, z]);
let model = Model::new(2, &h, &lower, &[1.0_f64]).unwrap();
let rho = [z, z, z, Complex::one()];
let (mut drho, mut work) = ([z; 4], [z; 8]);
lindblad_rhs(&model, &rho, &mut drho, &mut work).unwrap(); // drho_gg = 1, drho_ee = -1
```

Matrices are row-major slices of `Complex<T>`, `d x d` with `d` up to `MAX_DIM = 16`; the vectorization
is row-major (`vec(rho)_{i d + j} = rho_ij`). `hbar = 1`: the time unit is the inverse of the unit of the
Hamiltonian and of the rates. The caller gives output and work slices.

## Functions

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

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
