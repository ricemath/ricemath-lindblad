//! Closed forms for one qubit: free relaxation and dephasing, and the steady state of a
//! driven damped qubit (the optical Bloch equations).
//!
//! Status: implemented (spec `spec/qubit.yaml`).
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

use crate::complex::Complex;
use crate::error::{Error, check_finite, check_hermitian, check_nonneg, check_room, invalid};
use crate::float::Float;
use crate::matrix::{herm_at, set};

/// Writes the row-major qubit `(ground, conj(coherence); coherence, excited)`.
fn write_qubit<T: Float>(out: &mut [Complex<T>], ground: T, coherence: Complex<T>, excited: T) {
    set(out, 0, Complex::real(ground));
    set(out, 1, coherence.conj());
    set(out, 2, coherence);
    set(out, 3, Complex::real(excited));
}

/// Relaxation and dephasing of a free qubit.
///
/// For a Hermitian initial state the populations and the coherence at time `t` are
/// `rho_ee(t) = rho_ee exp(-gamma1 t)`,
/// `rho_gg(t) = rho_gg + rho_ee (1 - exp(-gamma1 t))` and
/// `rho_eg(t) = rho_eg exp(-gamma2 t) exp(-i omega t)`,
/// with `gamma2 = gamma1 / 2 + gamma_phi`. The basis is `|g>` at index 0 and `|e>` at
/// index 1. `out` receives the row-major 2 by 2 density matrix in its first 4 entries.
///
/// `gamma1` and `gamma_phi` are finite and not negative, `omega` is finite, `rho0` is a
/// Hermitian 2 by 2 matrix with finite entries, and `t` is finite and not negative.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first bad argument: `"gamma1"`, `"gamma_phi"`,
/// `"omega"`, `"rho0"`, `"t"` or `"out"` (fewer than 4 entries).
///
/// # Example
///
/// At `t = 0` the result is `rho0` on the real diagonal and the lower triangle, exactly.
///
/// ```
/// use ricemath_lindblad::Complex;
/// let eg = Complex::new(0.2_f64, -0.15);
/// let rho0 = [Complex::real(0.4), eg.conj(), eg, Complex::real(0.6)];
/// let mut out = [Complex::zero(); 4];
/// ricemath_lindblad::qubit::qubit_relaxation(0.5, 0.25, 1.0, &rho0, 0.0, &mut out).unwrap();
/// assert_eq!(out[0].re.to_bits(), 0.4_f64.to_bits());
/// assert_eq!(out[3].re.to_bits(), 0.6_f64.to_bits());
/// assert_eq!(out[2].re.to_bits(), eg.re.to_bits());
/// assert_eq!(out[2].im.to_bits(), eg.im.to_bits());
/// ```
pub fn qubit_relaxation<T: Float>(
    gamma1: T,
    gamma_phi: T,
    omega: T,
    rho0: &[Complex<T>],
    t: T,
    out: &mut [Complex<T>],
) -> Result<(), Error> {
    check_nonneg("gamma1", gamma1)?;
    check_nonneg("gamma_phi", gamma_phi)?;
    check_finite("omega", omega)?;
    check_hermitian("rho0", 2, rho0)?;
    check_nonneg("t", t)?;
    check_room("out", out.len(), 4)?;
    let x = gamma1 * t;
    let decay = (-x).exp();
    let remain = -(-x).exp_m1();
    let half = gamma1 / T::TWO;
    let coherence_rate = half + gamma_phi;
    let envelope = (-(coherence_rate * t)).exp();
    let phase = omega * t;
    let rotation = Complex::new(phase.cos(), -phase.sin());
    let ground0 = herm_at(rho0, 2, 0, 0).re;
    let excited0 = herm_at(rho0, 2, 1, 1).re;
    let coherence0 = herm_at(rho0, 2, 1, 0);
    write_qubit(
        out,
        ground0 + excited0 * remain,
        (coherence0 * rotation).scale(envelope),
        excited0 * decay,
    );
    Ok(())
}

/// Steady state of a driven damped qubit (the optical Bloch equations).
///
/// With `W = omega_rabi`, `D = detuning`, `G1 = gamma1` and `G2 = gamma1 / 2 + gamma_phi`,
/// `rho_ee = W^2 G2 / (2 G1 (G2^2 + D^2) + 2 W^2 G2)`,
/// `rho_eg = -W G1 (D + i G2)` over that same denominator,
/// `rho_gg = 1 - rho_ee` and `rho_ge` is the conjugate of `rho_eg`. The four inputs are
/// scaled by one power of two before the products, so large rates do not overflow.
/// The basis is `|g>` at index 0 and `|e>` at index 1. `out` receives the row-major
/// 2 by 2 density matrix in its first 4 entries.
///
/// `omega_rabi` and `detuning` are finite, `gamma_phi` is finite and not negative, and
/// `gamma1` is finite and greater than 0.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first bad argument: `"omega_rabi"`, `"detuning"`,
/// `"gamma1"` (not finite, negative, or 0), `"gamma_phi"` or `"out"` (fewer than 4 entries).
///
/// # Example
///
/// With no drive the steady state is the ground state. The populations are exact; the
/// coherence is 0 within `1e-15`.
///
/// ```
/// use ricemath_lindblad::Complex;
/// let mut out = [Complex::<f64>::zero(); 4];
/// ricemath_lindblad::qubit::driven_qubit_steady_state(0.0, 1.0, 1.0, 0.5, &mut out).unwrap();
/// assert_eq!(out[0].re.to_bits(), 1.0_f64.to_bits());
/// assert_eq!(out[3].re.to_bits(), 0.0_f64.to_bits());
/// assert!(out[1].abs() < 1e-15 && out[2].abs() < 1e-15);
/// ```
pub fn driven_qubit_steady_state<T: Float>(
    omega_rabi: T,
    detuning: T,
    gamma1: T,
    gamma_phi: T,
    out: &mut [Complex<T>],
) -> Result<(), Error> {
    check_finite("omega_rabi", omega_rabi)?;
    check_finite("detuning", detuning)?;
    check_nonneg("gamma1", gamma1)?;
    // gamma1 = 0 leaves every ground-excited mixture steady.
    if gamma1 <= T::ZERO {
        return Err(invalid("gamma1", "must be positive"));
    }
    check_nonneg("gamma_phi", gamma_phi)?;
    check_room("out", out.len(), 4)?;
    let largest = omega_rabi
        .abs()
        .max(detuning.abs())
        .max(gamma1)
        .max(gamma_phi);
    let exponent = largest.exponent();
    let drive = omega_rabi.scale_pow2(-exponent);
    let delta = detuning.scale_pow2(-exponent);
    let decay = gamma1.scale_pow2(-exponent);
    let dephasing = gamma_phi.scale_pow2(-exponent);
    let half_decay = decay / T::TWO;
    let gamma2 = half_decay + dephasing;
    let gamma2_sq = gamma2 * gamma2;
    let delta_sq = delta * delta;
    let quad = gamma2_sq + delta_sq;
    let drive_sq = drive * drive;
    let weight = drive_sq * gamma2;
    let decay_quad = decay * quad;
    let denominator = (decay_quad + weight) * T::TWO;
    let excited = weight / denominator;
    let twice_decay_quad = decay_quad * T::TWO;
    let ground = (twice_decay_quad + weight) / denominator;
    let drive_decay = drive * decay;
    let coherence = Complex::new(
        -((drive_decay * delta) / denominator),
        -((drive_decay * gamma2) / denominator),
    );
    write_qubit(out, ground, coherence, excited);
    Ok(())
}
