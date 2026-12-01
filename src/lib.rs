//! The Lindblad master equation for `f32` and `f64`: the generator, time evolution, steady
//! states and quantum jump trajectories of small open quantum systems.
//!
//! A [`Model`] holds the Hamiltonian `H`, the jump operators `L_k` and their rates
//! `gamma_k`; the master equation is
//! `d rho / dt = -i [H, rho] + sum_k gamma_k (L_k rho L_k^dagger - (1/2) {L_k^dagger L_k, rho})`
//! with `hbar = 1`. The crate gives the right side of the equation, the Liouvillian matrix
//! and the effective Hamiltonian; ladder operators and oscillator states; expectation values;
//! the exponential of a complex matrix; time evolution by the exact propagator, by fixed-step
//! Runge-Kutta 4 and by the adaptive Dormand-Prince 5(4) pair; the steady state; closed forms
//! for one qubit; and quantum jump trajectories from caller-supplied uniform numbers. Every
//! function returns a value or an [`Error`]. The functions are generic over the sealed trait
//! [`Float`].
//!
//! Matrices are row-major caller slices of [`Complex`] entries, `d x d` with `d` up to
//! [`MAX_DIM`]; the Liouvillian is `d^2 x d^2` for the row-major vectorization
//! `vec(rho)_{i d + j} = rho_ij`. The functions take output and work slices from the caller.
//!
//! This crate is at its start: `PLAN.md` in the repository lists the rows that build it.
//! Today the type [`Model`] and the module [`generator`] are written. Each other function
//! module holds the description of the functions that a row writes; functions are called by
//! their module path, for example `ricemath_lindblad::generator::lindblad_rhs`.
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
#![cfg_attr(not(feature = "std"), no_std)]
#![forbid(unsafe_code)]

mod complex;
mod error;
mod float;
mod matrix;
mod model;
mod types;

pub mod adaptive;
pub mod expm;
pub mod generator;
pub mod jumps;
pub mod observe;
pub mod operators;
pub mod propagate;
pub mod qubit;
pub mod rk4;
pub mod steady;
pub mod trajectory;

pub use complex::Complex;
pub use error::Error;
pub use float::Float;
pub use model::Model;
pub use types::{MAX_DIM, MAX_SUPER};

// Root-level re-exports of the functions. A function row adds nothing here: the report row of
// release 0.1 adds the re-exports of the functions that the other rows wrote.
pub use generator::{effective_hamiltonian, lindblad_rhs, liouvillian};

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert!(super::VERSION.contains('.'));
    }
}
