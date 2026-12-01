# ricemath-lindblad

The Lindblad master equation in Rust for `f32` and `f64`, for small dense open quantum systems: the
right side of the equation, the Liouvillian matrix and the effective Hamiltonian; ladder operators,
thermal and coherent states; expectation values and state checks; the exponential of a complex matrix;
time evolution by the exact propagator, by fixed-step Runge-Kutta 4 and by the adaptive Dormand-Prince
5(4) pair; the steady state; closed forms for one qubit; and quantum jump trajectories from uniform
numbers that the caller gives. `no_std`, no allocation (caller slices), no unsafe code, complex numbers
inside the crate, results bit-identical on every platform (all math through `libm`).

## Status: started, nothing published

The repository is seeded: the shared API, the model type, the generator (right side, Liouvillian,
effective Hamiltonian), the oracle fixtures of every planned function and the gate. The SkyBuild factory
writes the other functions row by row (`PLAN.md`). Nothing is on crates.io; the crate has
`publish = false`.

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

The release row fills this table (function, what it gives, stated range, measured agreement).

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
