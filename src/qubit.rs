//! Closed forms for one qubit: free relaxation and dephasing, and the steady state of a
//! driven damped qubit (the optical Bloch equations).
//!
//! Status: planned. Row `QUBIT-CLOSED-FORMS` writes this module and its test file
//! `tests/qubit.rs`, and sets `status: implemented` in `spec/qubit.yaml`. Nothing else is in
//! this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn qubit_relaxation<T: Float>(gamma1: T, gamma_phi: T, omega: T, rho0: &[Complex<T>], t: T, out: &mut [Complex<T>]) -> Result<(), Error>
//! pub fn driven_qubit_steady_state<T: Float>(omega_rabi: T, detuning: T, gamma1: T, gamma_phi: T, out: &mut [Complex<T>]) -> Result<(), Error>
//! ```
//!
//! Convention: the basis is `|g> = index 0`, `|e> = index 1`; `sigma_z = |e><e| - |g><g|`,
//! `sigma_- = |g><e|`, `sigma_x = |g><e| + |e><g|`. The model of `qubit_relaxation` is
//! `H = (omega / 2) sigma_z`, jumps `sigma_-` at the rate `gamma1` and `sigma_z` at the rate
//! `gamma_phi / 2`; the model of `driven_qubit_steady_state` is `H = (detuning / 2) sigma_z +
//! (omega_rabi / 2) sigma_x` with the same jumps. The coherence decays at
//! `gamma2 = gamma1 / 2 + gamma_phi`. `out` is the row-major 2 x 2 density matrix.
//!
//! Inputs, checked first in the order of the arguments (helpers of `crate::error`):
//! `gamma1`, `gamma_phi` finite and not negative (`check_nonneg`); `omega`, `omega_rabi`,
//! `detuning` finite (`check_finite`); `rho0` a Hermitian 2 x 2 matrix with finite entries
//! (`check_hermitian`, `"rho0"`; read with `herm_at`); `t` finite and not negative
//! (`check_nonneg`, `"t"`); `driven_qubit_steady_state`: `gamma1 > 0` (`"gamma1"`: the steady
//! state is not unique for 0); `out` at least 4 entries (`check_room`, `"out"`).
//!
//! Method (the tolerance factors of the fixture rows were measured for it,
//! `tools/oracle/mirror.py`; use `crate::matrix::{get, set, herm_at}`, not indexing):
//!
//! ```text
//! qubit_relaxation:
//!   x = gamma1 t; e1 = exp(-x); m1 = -exp_m1(-x)
//!   c = exp(-(gamma1 / 2 + gamma_phi) t); phi = omega t; rot = (cos phi, -sin phi)
//!   out_00 = re rho_00 + re rho_11 m1;  out_11 = re rho_11 e1   (imaginary parts 0)
//!   out_10 = (rho_10 rot).scale(c);     out_01 = conj(out_10)
//! driven_qubit_steady_state:
//!   m = max(|omega_rabi|, |detuning|, gamma1, gamma_phi); e = m.exponent();
//!   W, D, G1, GP = the four inputs scaled by 2^-e (scale_pow2; exact)
//!   G2 = G1 / 2 + GP; q = G2 G2 + D D; w = (W W) G2; den = (G1 q + w) 2
//!   out_11 = w / den; out_00 = ((G1 q) 2 + w) / den
//!   out_10 = (-((W G1) D) / den, -((W G1) G2) / den); out_01 = conj(out_10)
//! ```
//!
//! The scaling makes the steady state free of overflow: the fixture rows of the case `scaled`
//! have rates of 2^70, whose squares overflow `f32`.
