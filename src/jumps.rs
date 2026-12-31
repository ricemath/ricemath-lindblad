//! The steps of the quantum jump method: the normalization of a ket, the jump probabilities
//! and the state after a jump.
//!
//! Status: implemented (spec `spec/jumps.yaml`).
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn normalize_ket<T: Float>(d: usize, psi: &[Complex<T>], out: &mut [Complex<T>]) -> Result<T, Error>
//! pub fn jump_probabilities<T: Float>(model: &Model<'_, T>, psi: &[Complex<T>], out: &mut [T]) -> Result<T, Error>
//! pub fn apply_jump<T: Float>(model: &Model<'_, T>, which: usize, psi: &[Complex<T>], out: &mut [Complex<T>]) -> Result<(), Error>
//! pub(crate) fn normalize_into<T: Float>(d: usize, psi: &[Complex<T>], out: &mut [Complex<T>]) -> Option<T>
//! ```
//!
//! Convention: `normalize_ket` writes `psi / |psi|` and returns `|psi|`. `jump_probabilities`
//! writes the rates `p_k = gamma_k |L_k psi|^2` (`k` ascending) in `out[..m]` and returns their
//! sum (`psi` is not normalized by the function). `apply_jump` writes `L_which psi / |L_which
//! psi|`. `normalize_into` is `normalize_ket` without the input checks (`None` for the zero
//! vector); the row `QUANTUM-JUMP-TRAJECTORY` calls it.
//!
//! Inputs, checked first in the order of the arguments (helpers of `crate::error`): `d` in
//! `1..=MAX_DIM` (`"d"`); `which < m` (`"which"`); `psi` with `d` finite entries
//! (`check_values`, `"psi"`); `out` at least `d` entries (`m` for `jump_probabilities`;
//! `check_room`, `"out"`). `NoValue` when the vector to normalize is 0.
//!
//! Method (the tolerance factors of the fixture rows were measured for it,
//! `tools/oracle/mirror.py`; use `crate::matrix::{get, set}`, not indexing).
//! `(L psi)_i = sum_j L_ij psi_j`, `j` ascending, into a stack array of `MAX_DIM` entries.
//!
//! ```text
//! normalize: m = max_i psi_i.max_part(); m == 0: None/NoValue; e = m.exponent();
//!            u_i = psi_i scaled by 2^-e (scale_pow2 of both parts);
//!            r = sqrt(sum_i u_i.norm_sqr()) (i ascending); out_i = u_i.div_real(r);
//!            the norm is r.scale_pow2(e)
//! jump_probabilities: p_k = (sum_i |(L_k psi)_i|^2 by norm_sqr, i ascending) gamma_k;
//!            total = sum_k p_k (k ascending)
//! apply_jump: v = L_which psi; out = normalize(v)
//! ```

use crate::complex::Complex;
use crate::error::{Error, check_range, check_room, check_values, invalid};
use crate::float::Float;
use crate::matrix::{get, set};
use crate::model::Model;
use crate::types::MAX_DIM;

/// Scales a state vector to unit length and returns its original length.
/// Use it to prepare a ket for jump calculations.
///
/// Writes `psi / |psi|` into the first `d` entries of `out`, returning `|psi|`.
///
/// # Usage
///
/// Use to give a ket unit norm; use [`crate::apply_jump`] to apply an operator as well.
/// `d` is in `1..=MAX_DIM`; `psi` has exactly `d` finite dimensionless amplitudes.
/// `out` needs at least `d` entries. The returned norm is that of the original ket.
/// Power-of-two scaling handles tiny or huge kets whose squared entries underflow or overflow
/// in `f32`; a zero ket cannot be normalized. This accepts a ket, not a density matrix.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `d` outside `1..=MAX_DIM`, `psi` of the wrong length or
/// with non-finite entries, or `out` shorter than `d`, checked in that order.
/// [`Error::NoValue`] for a zero ket.
///
/// # Examples
///
/// ```
/// use ricemath_lindblad::{Complex, normalize_ket};
/// let z = Complex::<f64>::zero();
/// let mut out = [z; 2];
/// let norm = normalize_ket(2, &[z, Complex::real(2.0)], &mut out).unwrap();
/// assert_eq!(norm.to_bits(), 2.0_f64.to_bits());
/// assert_eq!(out[1].re.to_bits(), 1.0_f64.to_bits());
/// ```
///
/// # See also
///
/// [`crate::apply_jump`] applies and normalizes a selected jump;
/// [`crate::jump_probabilities`] computes rates without normalizing its input.
///
/// Use [`jump_probabilities`] to inspect the normalized ket's channel rates.
/// Reading: [Wikipedia: Quantum state](https://en.wikipedia.org/wiki/Quantum_state).
///
/// # Notes
/// Provenance: no text was read for this item; it is written from the stated formula, with no citation.
///
/// # References
///
/// No outside source is needed: it is a definition or simple helper.
/// Method: `docs/methods/jumps.md#normalize_ket`.
/// Status: complete.
pub fn normalize_ket<T: Float>(
    d: usize,
    psi: &[Complex<T>],
    out: &mut [Complex<T>],
) -> Result<T, Error> {
    check_range("d", d, 1, MAX_DIM)?;
    check_values("psi", psi, d)?;
    check_room("out", out.len(), d)?;
    normalize_into(d, psi, out).ok_or(Error::NoValue { reason: "zero ket" })
}

/// Computes the instantaneous jump rate for every channel.
/// Use it to select a jump channel using its relative weight.
///
/// Writes `p_k = gamma_k |L_k psi|^2` into `out[..m]`, returning `sum_k p_k`.
///
/// # Usage
///
/// Use to compute instantaneous jump rates; use [`crate::jump_trajectory`] for a whole path.
/// The checked model supplies `d` and jump count `m`; `psi` has exactly `d` finite amplitudes
/// and `out` needs at least `m` entries. For a unit ket, rates have inverse time units.
/// Despite the name, outputs are rates, not probabilities over a finite time interval.
/// The ket is not normalized: use [`crate::normalize_ket`] first when unit norm is intended.
/// With no jumps, the returned total is zero and no output entries are required.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `psi` of length other than `d` or with non-finite entries,
/// or `out` shorter than `model.jump_count()`, checked in that order.
///
/// # Examples
///
/// ```
/// use ricemath_lindblad::{Complex, Model, jump_probabilities};
/// let z = Complex::<f64>::zero();
/// let h = [z; 4];
/// let lower = [z, Complex::one(), z, z];
/// let model = Model::new(2, &h, &lower, &[0.5]).unwrap();
/// let mut rates = [0.0];
/// let total = jump_probabilities(&model, &[z, Complex::one()], &mut rates).unwrap();
/// assert_eq!(total.to_bits(), 0.5_f64.to_bits());
/// assert_eq!(rates[0].to_bits(), total.to_bits());
/// ```
///
/// # See also
///
/// [`crate::normalize_ket`] normalizes the input; [`crate::apply_jump`] applies a selected
/// jump; [`crate::jump_trajectory`] samples a path from caller-supplied uniforms.
///
/// Use [`apply_jump`] to update the ket after selecting a channel.
/// Reading: [Wikipedia: Quantum jump method](https://en.wikipedia.org/wiki/Quantum_jump_method).
///
/// # Notes
/// f32: the same sums in single precision; errors scale with the f32 epsilon.
/// Provenance: no text was read for this item; it is written from the stated formula, with no citation.
///
/// # References
///
/// - Dalibard, J. and others (1992), Wave-function approach to dissipative processes in quantum optics, Physical Review Letters 68 (5), 580-583, doi 10.1103/physrevlett.68.580. Role: see-also. Locator: missing. Read: none.
/// - Plenio, M. B. and Knight, P. L. (1998), The quantum-jump approach to dissipative dynamics in quantum optics, Reviews of Modern Physics 70 (1), 101-144, doi 10.1103/revmodphys.70.101. Role: see-also. Locator: missing. Read: none.
///
/// Method: `docs/methods/jumps.md#jump_probabilities`.
/// Status: complete.
pub fn jump_probabilities<T: Float>(
    model: &Model<'_, T>,
    psi: &[Complex<T>],
    out: &mut [T],
) -> Result<T, Error> {
    let d = model.dim();
    check_values("psi", psi, d)?;
    check_room("out", out.len(), model.jump_count())?;
    let mut v = [Complex::zero(); MAX_DIM];
    let mut total = T::ZERO;
    for k in 0..model.jump_count() {
        multiply_into(d, model.jump(k), psi, &mut v);
        let mut squared = T::ZERO;
        for i in 0..d {
            squared = squared + get(&v, i).norm_sqr();
        }
        let p = squared * model.rate(k);
        set(out, k, p);
        total = total + p;
    }
    if total.is_nan() {
        return Err(Error::NoValue {
            reason: "jump probabilities contain NaN",
        });
    }
    Ok(total)
}

/// Applies one jump channel and normalizes the resulting ket.
/// Use it to update a trajectory when that channel fires.
///
/// Writes `L_which psi / |L_which psi|` into the first `d` entries of `out`.
///
/// # Usage
///
/// Use after selecting a jump; use [`crate::jump_probabilities`] to compute selection rates.
/// For a checked model of dimension `d`, `which` is in `0..model.jump_count()`;
/// `psi` has exactly `d` finite dimensionless amplitudes and `out` needs at least `d` entries.
/// The output is a unit ket, independent of the rate. A zero `L_which psi` cannot be normalized.
/// The index selects a jump operator, not a basis state.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `which >= model.jump_count()`, `psi` of the wrong length
/// or with non-finite entries, or `out` shorter than `d`, checked in that order.
/// [`Error::NoValue`] when `L_which psi` is zero.
///
/// # Examples
///
/// ```
/// use ricemath_lindblad::{Complex, Model, apply_jump};
/// let z = Complex::<f64>::zero();
/// let h = [z; 4];
/// let lower = [z, Complex::one(), z, z];
/// let model = Model::new(2, &h, &lower, &[0.5]).unwrap();
/// let mut out = [z; 2];
/// apply_jump(&model, 0, &[z, Complex::one()], &mut out).unwrap();
/// assert_eq!(out[0].re.to_bits(), 1.0_f64.to_bits());
/// assert_eq!(out[1].re.to_bits(), 0.0_f64.to_bits());
/// ```
///
/// # See also
///
/// [`crate::jump_probabilities`] computes selection rates; [`crate::normalize_ket`]
/// normalizes without applying an operator; [`crate::no_jump_evolve`] evolves between jumps.
///
/// Use [`crate::no_jump_evolve`] to advance between jumps.
/// Reading: [Wikipedia: Quantum jump method](https://en.wikipedia.org/wiki/Quantum_jump_method).
///
/// # Notes
/// f32: the same operations in single precision.
/// Provenance: no text was read for this item; it is written from the stated formula, with no citation.
///
/// # References
///
/// - Dalibard, J. and others (1992), Wave-function approach to dissipative processes in quantum optics, Physical Review Letters 68 (5), 580-583, doi 10.1103/physrevlett.68.580. Role: see-also. Locator: missing. Read: none.
/// - Plenio, M. B. and Knight, P. L. (1998), The quantum-jump approach to dissipative dynamics in quantum optics, Reviews of Modern Physics 70 (1), 101-144, doi 10.1103/revmodphys.70.101. Role: see-also. Locator: missing. Read: none.
///
/// Method: `docs/methods/jumps.md#apply_jump`.
/// Status: complete.
pub fn apply_jump<T: Float>(
    model: &Model<'_, T>,
    which: usize,
    psi: &[Complex<T>],
    out: &mut [Complex<T>],
) -> Result<(), Error> {
    if which >= model.jump_count() {
        return Err(invalid("which", "is outside its range"));
    }
    let d = model.dim();
    check_values("psi", psi, d)?;
    check_room("out", out.len(), d)?;
    let mut v = [Complex::zero(); MAX_DIM];
    multiply_into(d, model.jump(which), psi, &mut v);
    normalize_into(d, &v, out).ok_or(Error::NoValue {
        reason: "zero jump ket",
    })?;
    crate::generator::check_result(d, out)
}

/// Normalizes the first `d` entries without input checks; returns `None` for zero.
pub(crate) fn normalize_into<T: Float>(
    d: usize,
    psi: &[Complex<T>],
    out: &mut [Complex<T>],
) -> Option<T> {
    let mut m = T::ZERO;
    for i in 0..d {
        m = m.max(get(psi, i).max_part());
    }
    if m <= T::ZERO {
        return None;
    }
    let e = m.exponent();
    let mut squared = T::ZERO;
    for i in 0..d {
        let z = get(psi, i);
        let u = Complex::new(z.re.scale_pow2(-e), z.im.scale_pow2(-e));
        set(out, i, u);
        squared = squared + u.norm_sqr();
    }
    let r = squared.sqrt();
    for i in 0..d {
        set(out, i, get(out, i).div_real(r));
    }
    Some(r.scale_pow2(e))
}

/// Matrix times ket, with each row accumulated in ascending column order.
fn multiply_into<T: Float>(d: usize, l: &[Complex<T>], psi: &[Complex<T>], out: &mut [Complex<T>]) {
    for i in 0..d {
        let mut v = Complex::zero();
        for j in 0..d {
            v = v + get(l, i * d + j) * get(psi, j);
        }
        set(out, i, v);
    }
}
