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

/// Computes the state of a free qubit during energy loss and dephasing.
/// Use it to obtain a direct solution without numerical time steps.
///
/// Relaxation and dephasing of a free qubit.
///
/// # Usage
///
/// Use this closed form for free decay; use [`crate::evolve_rk4`] for a general model.
/// `gamma1`, `gamma_phi` are finite nonnegative inverse times, and finite `omega`
/// is angular frequency; finite `t >= 0` uses the matching time unit (`hbar = 1`).
/// `rho0` has exactly four finite Hermitian row-major entries in basis `(|g>, |e>)`;
/// `out` needs at least four entries. The lower triangle and real diagonal are used.
/// Do not pass a negative time or confuse `gamma_phi` with the `sigma_z` jump rate:
/// that rate is `gamma_phi / 2`; coherence decays at `gamma1 / 2 + gamma_phi`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite or negative `gamma1` or `gamma_phi`,
/// nonfinite `omega`, `rho0` of wrong length, nonfinite or non-Hermitian,
/// nonfinite or negative `t`, or `out` shorter than four, in argument order.
///
/// # Examples
///
/// ```
/// use ricemath_lindblad::{qubit_relaxation, Complex};
/// let z = Complex::<f64>::zero();
/// let rho = [Complex::one(), z, z, z]; // Ground state remains unchanged.
/// let mut out = [z; 4];
/// qubit_relaxation(1.0, 0.5, 1.0, &rho, 1.0, &mut out).unwrap();
/// assert_eq!(out[0].re.to_bits(), 1.0_f64.to_bits());
/// assert_eq!(out[3].re.to_bits(), 0.0_f64.to_bits());
/// ```
///
/// # See also
///
/// - [`crate::driven_qubit_steady_state`]: the stationary state with a drive.
/// - [`crate::evolve_exact`]: exponential propagation for a general model.
///
/// Use [`qubit_thermal_relaxation`] to include thermal excitation.
/// Reading: [Wikipedia: Quantum decoherence](https://en.wikipedia.org/wiki/Quantum_decoherence).
///
/// # Notes
/// f32: the same closed form in single precision; errors scale with the f32 epsilon.
/// Provenance: no text was read for this item; it is the closed form above, with no citation.
///
/// # References
///
/// - Breuer, H.-P. and Petruccione, F. (2002), The Theory of Open Quantum Systems, Oxford University Press. Role: formula. Locator: missing. Read: none.
/// - Allen, L. and Eberly, J. H. (1975), Optical Resonance and Two-Level Atoms, Wiley. Role: formula. Locator: missing. Read: none.
///
/// Method: `docs/methods/qubit.md#qubit_relaxation`.
/// Status: open: published closed form; the books were not read (read: none).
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
    let envelope = (-((gamma1 / T::TWO + gamma_phi) * t)).exp();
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
    crate::generator::check_result(4, out)
}

/// Computes the settled state of a driven, damped qubit.
/// Use it to obtain a direct steady solution for the stated drive convention.
///
/// Steady state of a driven damped qubit (the optical Bloch equations).
///
/// # Usage
///
/// Use this closed form for a driven qubit; use [`crate::steady_state`] for other models.
/// Finite `omega_rabi` and `detuning` are angular frequencies; finite `gamma1 > 0`
/// and `gamma_phi >= 0` are inverse times in the same unit (`hbar = 1`).
/// `out` needs four entries for the row-major density matrix in basis `(|g>, |e>)`.
/// The `sigma_z` jump rate is `gamma_phi / 2`; zero `gamma1` is rejected.
/// Power-of-two scaling handles the documented rates of `2^70` even in `f32`;
/// prefer `f64` for smaller rounding error.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite `omega_rabi` or `detuning`, nonfinite
/// or nonpositive `gamma1`, nonfinite or negative `gamma_phi`, or `out` shorter
/// than four entries, checked in argument order.
///
/// # Examples
///
/// ```
/// use ricemath_lindblad::{driven_qubit_steady_state, Complex};
/// let mut out = [Complex::<f64>::zero(); 4];
/// // With no drive the steady state is the ground state.
/// driven_qubit_steady_state(0.0, 1.0, 1.0, 0.5, &mut out).unwrap();
/// assert_eq!(out[0].re.to_bits(), 1.0_f64.to_bits());
/// assert_eq!(out[3].re.to_bits(), 0.0_f64.to_bits());
/// ```
///
/// # See also
///
/// - [`crate::steady_state`]: solve a general model by elimination.
/// - [`crate::qubit_relaxation`]: free-qubit evolution from an initial state.
///
/// Use [`crate::steady_state`] to solve a more general constant model.
/// Reading: [Wikipedia: Bloch equations](https://en.wikipedia.org/wiki/Bloch_equations).
///
/// # Notes
/// Provenance: no text was read for this item; it is the closed form above, with no citation.
///
/// # References
///
/// - Allen, L. and Eberly, J. H. (1975), Optical Resonance and Two-Level Atoms, Wiley. Role: formula. Locator: missing. Read: none.
/// - Breuer, H.-P. and Petruccione, F. (2002), The Theory of Open Quantum Systems, Oxford University Press. Role: see-also. Locator: missing. Read: none.
///
/// Method: `docs/methods/qubit.md#driven_qubit_steady_state`.
/// Status: open: published closed form (optical Bloch equations); the books were not read (read: none).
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
    let gamma2 = decay / T::TWO + dephasing;
    let quad = gamma2 * gamma2 + delta * delta;
    let weight = (drive * drive) * gamma2;
    let decay_quad = decay * quad;
    let denominator = (decay_quad + weight) * T::TWO;
    let drive_decay = drive * decay;
    let coherence = Complex::new(
        -((drive_decay * delta) / denominator),
        -((drive_decay * gamma2) / denominator),
    );
    write_qubit(
        out,
        (decay_quad * T::TWO + weight) / denominator,
        coherence,
        weight / denominator,
    );
    crate::generator::check_result(4, out)
}

/// Computes qubit relaxation with both energy loss and thermal excitation.
/// Use it to follow a free qubit in a thermal environment.
///
/// Thermal relaxation with downward/upward rates `gamma1*(nbar+1)` and `gamma1*nbar`.
/// # Usage
/// Pass a Hermitian 2 by 2 state; its real trace is preserved. Output tails are untouched.
/// # Errors
/// Checks arguments in order as in `qubit_relaxation`, plus nonnegative finite nbar.
/// Nonfinite combined rate or result gives `NoValue`.
/// # Examples
/// `qubit_thermal_relaxation(1.0, 0.5, 0.0, 0.0, &rho, 40.0, &mut out)?;`
/// ```
/// use ricemath_lindblad::{Complex, qubit::qubit_thermal_relaxation};
/// let z = Complex::<f64>::zero();
/// let rho = [Complex::one(), z, z, z];
/// let mut out = [z; 4];
/// qubit_thermal_relaxation(1.0, 0.0, 0.0, 0.0, &rho, 0.0, &mut out).unwrap();
/// // At zero time the state is unchanged.
/// assert_eq!(out[0].re.to_bits(), 1.0_f64.to_bits());
/// assert_eq!(out[3].re.to_bits(), 0.0_f64.to_bits());
/// ```
/// # See also
/// [`qubit_relaxation`], [`bloch_vector`]
///
/// Use [`qubit_relaxation`] to follow relaxation without thermal excitation.
/// Reading: [Wikipedia: Quantum decoherence](https://en.wikipedia.org/wiki/Quantum_decoherence).
///
/// # Notes
/// Units: `gamma1`, `gamma_phi` and `omega` are in inverse time units and `t` in the matching
/// time unit (`hbar = 1`); `nbar` is dimensionless. f32: the same closed form in single precision.
/// Provenance: no text was read for this item; it is the closed form above, with no citation.
///
/// # References
///
/// - Breuer, H.-P. and Petruccione, F. (2002), The Theory of Open Quantum Systems, Oxford University Press. Role: formula. Locator: missing. Read: none.
///
/// Method: `docs/methods/qubit.md#qubit_thermal_relaxation`.
/// Status: open: published closed form; the book was not read (read: none).
pub fn qubit_thermal_relaxation<T: Float>(
    gamma1: T,
    nbar: T,
    gamma_phi: T,
    omega: T,
    rho0: &[Complex<T>],
    t: T,
    out: &mut [Complex<T>],
) -> Result<(), Error> {
    check_nonneg("gamma1", gamma1)?;
    check_nonneg("nbar", nbar)?;
    check_nonneg("gamma_phi", gamma_phi)?;
    check_finite("omega", omega)?;
    check_hermitian("rho0", 2, rho0)?;
    check_nonneg("t", t)?;
    check_room("out", out.len(), 4)?;
    let factor = T::TWO * nbar + T::ONE;
    let rate = gamma1 * factor;
    let q = nbar / factor;
    let decay = (-(rate * t)).exp();
    let remain = -(-(rate * t)).exp_m1();
    let ground0 = herm_at(rho0, 2, 0, 0).re;
    let excited0 = herm_at(rho0, 2, 1, 1).re;
    let trace = ground0 + excited0;
    let ground = ground0 * decay + trace * (T::ONE - q) * remain;
    let excited = excited0 * decay + trace * q * remain;
    let rotation = Complex::new((omega * t).cos(), -(omega * t).sin());
    let envelope = (-((rate / T::TWO + gamma_phi) * t)).exp();
    let coherence = (herm_at(rho0, 2, 1, 0) * rotation).scale(envelope);
    if !rate.is_finite() || !ground.is_finite() || !excited.is_finite() || !coherence.is_finite() {
        return Err(Error::NoValue {
            reason: "thermal evolution is not finite",
        });
    }
    write_qubit(out, ground, coherence, excited);
    Ok(())
}

/// Converts a qubit density matrix into three real coordinates.
/// Use it to inspect or plot a qubit state.
///
/// Writes `(2 Re rho10, 2 Im rho10, rho11 - rho00)` in the qubit basis.
/// # Usage
/// Reads the lower triangle and real diagonal. Output tails are untouched.
/// # Errors
/// Checks finite Hermitian rho of length four, then out length >=3 (`InvalidInput`).
/// # Examples
/// `bloch_vector(&rho, &mut xyz)?;`
/// ```
/// use ricemath_lindblad::{Complex, qubit::bloch_vector};
/// let z = Complex::<f64>::zero();
/// let rho = [Complex::one(), z, z, z];
/// let mut xyz = [0.0_f64; 3];
/// bloch_vector(&rho, &mut xyz).unwrap();
/// // The ground state is at the south pole.
/// assert_eq!(xyz[2].to_bits(), (-1.0_f64).to_bits());
/// ```
/// # See also
/// [`bloch_state`]
///
/// Use [`bloch_state`] to convert coordinates back to a density matrix.
/// Reading: [Wikipedia: Bloch sphere](https://en.wikipedia.org/wiki/Bloch_sphere).
///
/// # Notes
/// Units: dimensionless coordinates in `[-1, 1]` for a density matrix. f32: the same
/// operations in single precision.
/// Provenance: no text was read for this item; it is the formula above, with no citation.
///
/// # References
///
/// No outside source is needed: it is a definition or simple helper.
/// Method: `docs/methods/qubit.md#bloch_vector`.
/// Status: complete.
pub fn bloch_vector<T: Float>(rho: &[Complex<T>], out: &mut [T]) -> Result<(), Error> {
    check_hermitian("rho", 2, rho)?;
    check_room("out", out.len(), 3)?;
    let coherence = herm_at(rho, 2, 1, 0);
    set(out, 0, T::TWO * coherence.re);
    set(out, 1, T::TWO * coherence.im);
    set(out, 2, herm_at(rho, 2, 1, 1).re - herm_at(rho, 2, 0, 0).re);
    Ok(())
}

/// Converts three Bloch coordinates into a qubit density matrix.
/// Use it to prepare a state for a qubit calculation.
///
/// Writes the trace-one qubit matrix with Bloch coordinates `(x, y, z)`.
/// # Usage
/// Uses `sigma_z=diag(-1,1)` and `sigma_y=[[0,-i],[i,0]]`; output tails are untouched.
/// # Errors
/// Checks finite coordinates, then out length >=4 (`InvalidInput`), in argument order.
/// # Examples
/// `bloch_state(0.0, 0.0, -1.0, &mut rho)?;`
/// ```
/// use ricemath_lindblad::{Complex, qubit::bloch_state};
/// let mut rho = [Complex::<f64>::zero(); 4];
/// bloch_state(0.0, 0.0, -1.0, &mut rho).unwrap();
/// // The south pole is the ground state.
/// assert_eq!(rho[0].re.to_bits(), 1.0_f64.to_bits());
/// assert_eq!(rho[3].re.to_bits(), 0.0_f64.to_bits());
/// ```
/// # See also
/// [`bloch_vector`]
///
/// Use [`bloch_vector`] to recover coordinates from a density matrix.
/// Reading: [Wikipedia: Bloch sphere](https://en.wikipedia.org/wiki/Bloch_sphere).
///
/// # Notes
/// Units: `x`, `y` and `z` are dimensionless Bloch coordinates. f32: the same operations in
/// single precision.
/// Provenance: no text was read for this item; it is the formula above, with no citation.
///
/// # References
///
/// No outside source is needed: it is a definition or simple helper.
/// Method: `docs/methods/qubit.md#bloch_state`.
/// Status: complete.
pub fn bloch_state<T: Float>(x: T, y: T, z: T, out: &mut [Complex<T>]) -> Result<(), Error> {
    check_finite("x", x)?;
    check_finite("y", y)?;
    check_finite("z", z)?;
    check_room("out", out.len(), 4)?;
    write_qubit(
        out,
        (T::ONE - z) * T::HALF,
        Complex::new(x * T::HALF, y * T::HALF),
        (T::ONE + z) * T::HALF,
    );
    Ok(())
}

#[rustfmt::skip]
#[path = "generated/qubit.rs"]
mod forms;
pub use forms::*;
