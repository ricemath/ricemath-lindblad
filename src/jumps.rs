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

/// Writes `psi / |psi|` into the first `d` entries of `out`, returning `|psi|`.
///
/// Requires `1 <= d <= MAX_DIM`, exactly `d` finite entries in `psi`, and at least
/// `d` entries in `out`. Power-of-two scaling avoids squaring the original magnitudes.
///
/// # Errors
/// Returns `InvalidInput` for the first invalid argument, or `NoValue` for a zero ket.
///
/// # Example
/// ```
/// use ricemath_lindblad::Complex;
/// let mut out = [Complex::zero(); 1];
/// let norm = ricemath_lindblad::jumps::normalize_ket(1, &[Complex::real(2.0_f64)], &mut out)?;
/// assert!((norm - 2.0).abs() < f64::EPSILON);
/// assert!((out[0].re - 1.0).abs() < f64::EPSILON);
/// # Ok::<(), ricemath_lindblad::Error>(())
/// ```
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

/// Writes `p_k = gamma_k |L_k psi|^2` into `out[..m]`, returning `sum_k p_k`.
///
/// The checked model supplies `d` and `m`. Requires exactly `d` finite entries in
/// `psi` and at least `m` entries in `out`; the ket need not have unit norm.
///
/// # Errors
/// Returns `InvalidInput` for the first invalid argument (`psi`, then `out`).
///
/// # Example
/// ```
/// use ricemath_lindblad::{Complex, Model};
/// let h = [Complex::zero()];
/// let jump = [Complex::one()];
/// let model = Model::new(1, &h, &jump, &[0.5_f64])?;
/// let mut rates = [0.0];
/// let total = ricemath_lindblad::jumps::jump_probabilities(&model, &[Complex::one()], &mut rates)?;
/// assert!((total - 0.5).abs() < f64::EPSILON);
/// # Ok::<(), ricemath_lindblad::Error>(())
/// ```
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
    Ok(total)
}

/// Writes `L_which psi / |L_which psi|` into the first `d` entries of `out`.
///
/// Requires `which < model.jump_count()`, exactly `d` finite entries in `psi`,
/// and at least `d` entries in `out`. The rate does not affect the normalized ket.
///
/// # Errors
/// Returns `InvalidInput` for the first invalid argument (`which`, `psi`, `out`),
/// or `NoValue` when `L_which psi` is zero.
///
/// # Example
/// ```
/// use ricemath_lindblad::{Complex, Model};
/// let h = [Complex::zero()];
/// let jump = [Complex::one()];
/// let model = Model::new(1, &h, &jump, &[1.0_f64])?;
/// let mut out = [Complex::zero()];
/// ricemath_lindblad::jumps::apply_jump(&model, 0, &[Complex::real(2.0)], &mut out)?;
/// assert!((out[0].re - 1.0).abs() < f64::EPSILON);
/// # Ok::<(), ricemath_lindblad::Error>(())
/// ```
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
    Ok(())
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
