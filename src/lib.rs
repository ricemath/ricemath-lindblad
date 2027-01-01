//! The Lindblad master equation for `f32` and `f64`: the generator, time evolution, steady
//! states and quantum jump trajectories of small open quantum systems.
//!
//! A [`Model`] holds the Hamiltonian `H`, the jump operators `L_k` and their rates
//! `gamma_k`; the master equation is
//! `d rho / dt = -i [H, rho] + sum_k gamma_k (L_k rho L_k^dagger - (1/2) {L_k^dagger L_k, rho})`
//! with `hbar = 1`. The crate gives the right side of the equation, the Liouvillian matrix
//! and the effective Hamiltonian; ladder operators, spin operators and oscillator states;
//! expectation values, Hermitian eigenvalues and eigenvectors, entropy, fidelity and trace
//! distance; the exponential of a complex matrix; time evolution by the exact propagator, by
//! fixed-step Runge-Kutta 4 (also with a periodic drive) and by the adaptive Dormand-Prince
//! 5(4) pair; two-time correlations; the steady state; closed forms for one qubit; and quantum
//! jump trajectories from caller-supplied uniform numbers. Every function returns a value or
//! an [`Error`]. The functions are generic over the sealed trait [`Float`].
//!
//! Matrices are row-major caller slices of [`Complex`] entries, `d x d` with `d` up to
//! [`MAX_DIM`]; the Liouvillian is `d^2 x d^2` for the row-major vectorization
//! `vec(rho)_{i d + j} = rho_ij`. The functions take output and work slices from the caller.
//!
//! Physical-state identities require a positive semidefinite matrix with trace one.
//! Functions that accept unchecked matrix inputs need not satisfy these identities; for example,
//! entropy and fidelity need not have their physical-state bounds for such inputs. Hermiticity
//! checks alone do not establish positivity or normalization. See each function's input rules.
//!
//! The crate has 41 public functions: the 25 of release 0.1 and 16 added later. Each one is
//! reachable at the crate root, for example `ricemath_lindblad::lindblad_rhs`, and by its
//! module path. The file `docs/validation-report.json` in the repository holds the result of
//! the fixture replay of release 0.1.
//!
//! The `_f32` forms take `f32`. The `_ratio` forms take integers and exact ratios ([`ExactNumber`]).
//!
//! The crate is `no_std` without the default feature `std`. It allocates nothing. All
//! transcendental math goes through `libm`, so results are the same bits on every platform.
//!
//! ```
//! use ricemath_lindblad::{Complex, Model, lindblad_rhs};
//! // A qubit (basis |g>, |e>) that decays |e> -> |g> at the rate 1, in the state |e>.
//! let z = Complex::zero();
//! let (h, lower) = ([z; 4], [z, Complex::one(), z, z]);
//! let model = Model::new(2, &h, &lower, &[1.0_f64]).unwrap();
//! let rho = [z, z, z, Complex::one()];
//! let (mut drho, mut work) = ([z; 4], [z; 8]);
//! lindblad_rhs(&model, &rho, &mut drho, &mut work).unwrap();
//! assert!((drho[3].re + 1.0).abs() < 1e-15 && (drho[0].re - 1.0).abs() < 1e-15);
//! ```
//!
//! One function of each other function module, through the root path:
//!
//! ```
//! use ricemath_lindblad::{Complex, Model, complex_expm, destroy, evolve_adaptive,
//!     evolve_exact, evolve_rk4, jump_probabilities, no_jump_evolve, qubit_relaxation,
//!     steady_state, trace_of};
//! let z = Complex::<f64>::zero();
//! let mut lower = [z; 4];
//! destroy(2, &mut lower).unwrap();
//! let h = [z; 4];
//! let model = Model::new(2, &h, &lower, &[1.0]).unwrap();
//! let rho = [z, z, z, Complex::one()];
//! let excited = (-1.0_f64).exp();
//! assert!((trace_of(2, &rho).unwrap().re - 1.0).abs() < 1e-15);
//!
//! // `lower` is nilpotent, so exp(lower) = 1 + lower.
//! let mut out = [z; 4];
//! complex_expm(2, &lower, 1.0, &mut out, &mut [z; 8]).unwrap();
//! assert!((out[1].re - 1.0).abs() < 1e-14 && (out[0].re - 1.0).abs() < 1e-14);
//!
//! evolve_rk4(&model, &rho, 1.0, 64, &mut out, &mut [z; 20]).unwrap();
//! assert!((out[3].re - excited).abs() < 1e-8);
//! evolve_adaptive(&model, &rho, 1.0, 1e-10, &mut out, &mut [z; 48]).unwrap();
//! assert!((out[3].re - excited).abs() < 1e-8);
//! evolve_exact(&model, &rho, 1.0, &mut out, &mut [z; 64]).unwrap();
//! assert!((out[3].re - excited).abs() < 1e-12);
//! qubit_relaxation(1.0, 0.0, 0.0, &rho, 1.0, &mut out).unwrap();
//! assert!((out[3].re - excited).abs() < 1e-14);
//! steady_state(&model, &mut out, &mut [z; 20]).unwrap();
//! assert!((out[0].re - 1.0).abs() < 1e-14);
//!
//! let psi = [z, Complex::one()];
//! let total = jump_probabilities(&model, &psi, &mut [0.0]).unwrap();
//! assert!((total - 1.0).abs() < 1e-15);
//! let norm = no_jump_evolve(&model, &psi, 1.0, &mut [z; 2], &mut [z; 16]).unwrap();
//! assert!((norm - excited).abs() < 1e-12);
//! ```
#![cfg_attr(not(feature = "std"), no_std)]
#![cfg_attr(not(feature = "simd"), forbid(unsafe_code))]
#![cfg_attr(feature = "simd", deny(unsafe_code))]

mod complex;
mod error;
mod float;
mod matrix;
mod model;
mod number;
mod types;

pub mod adaptive;
pub mod batch;
pub mod expm;
pub mod generator;
pub mod jumps;
pub mod observe;
pub mod operators;
pub mod propagate;
pub mod qubit;
pub mod rk4;
#[cfg(feature = "simd")]
mod simd;
pub mod steady;
pub mod trajectory;

pub use complex::Complex;
pub use error::Error;
pub use float::Float;
pub use model::Model;
pub use number::{ExactNumber, Fraction};
pub use types::{MAX_DIM, MAX_SUPER};

// Root-level re-exports of the 41 public functions.
pub use adaptive::evolve_adaptive;
pub use expm::complex_expm;
pub use generator::{effective_hamiltonian, lindblad_rhs, liouvillian};
pub use jumps::{apply_jump, jump_probabilities, normalize_ket};
pub use observe::expectation;
pub use observe::hermitian_eigensystem;
pub use observe::hermitian_eigenvalues;
pub use observe::hermiticity_defect;
pub use observe::purity_of;
pub use observe::state_fidelity;
pub use observe::trace_distance;
pub use observe::trace_of;
pub use observe::von_neumann_entropy;
pub use operators::coherent_ket;
pub use operators::create;
pub use operators::destroy;
pub use operators::number_operator;
pub use operators::spin_lower;
pub use operators::spin_raise;
pub use operators::spin_x;
pub use operators::spin_y;
pub use operators::spin_z;
pub use operators::thermal_state;
pub use propagate::{correlation_series, evolve_exact, propagator, two_time_correlation};
pub use qubit::bloch_state;
pub use qubit::bloch_vector;
pub use qubit::driven_qubit_steady_state;
pub use qubit::qubit_relaxation;
pub use qubit::qubit_thermal_relaxation;
pub use rk4::{evolve_rk4, evolve_rk4_driven};
pub use steady::steady_state;
pub use trajectory::{jump_trajectory, no_jump_evolve};

// Generated number forms are also reachable at the crate root.
pub use adaptive::evolve_adaptive_ratio;
pub use expm::complex_expm_ratio;
pub use operators::thermal_state_ratio;
pub use propagate::{
    correlation_series_ratio, evolve_exact_ratio, propagator_ratio, two_time_correlation_ratio,
};
pub use qubit::{
    bloch_state_ratio, driven_qubit_steady_state_ratio, qubit_relaxation_ratio,
    qubit_thermal_relaxation_ratio,
};
pub use rk4::{evolve_rk4_driven_ratio, evolve_rk4_ratio};
pub use trajectory::{jump_trajectory_ratio, no_jump_evolve_ratio};

/// The crate version, from `Cargo.toml`.
///
/// # Examples
/// ```
/// assert!(ricemath_lindblad::VERSION.contains('.'));
/// ```
///
/// # Notes
/// Units: it has no unit; it is a text value. f32: it does not depend on the float type (f32 or f64).
/// Provenance: no text was read for this item; it is the package version of `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert!(super::VERSION.contains('.'));
    }
}
