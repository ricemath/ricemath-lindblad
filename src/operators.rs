//! Ladder operators, the number operator, and thermal and coherent states of a harmonic
//! oscillator truncated to the Fock states `|0>, ..., |d-1>`.
//!
//! Status: implemented.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn destroy<T: Float>(d: usize, out: &mut [Complex<T>]) -> Result<(), Error>
//! pub fn create<T: Float>(d: usize, out: &mut [Complex<T>]) -> Result<(), Error>
//! pub fn number_operator<T: Float>(d: usize, out: &mut [Complex<T>]) -> Result<(), Error>
//! pub fn thermal_state<T: Float>(d: usize, nbar: T, out: &mut [Complex<T>]) -> Result<(), Error>
//! pub fn coherent_ket<T: Float>(d: usize, alpha: Complex<T>, out: &mut [Complex<T>]) -> Result<(), Error>
//! ```
//!
//! Convention: row-major `d x d` matrices; the basis index `n` is the Fock state `|n>`.
//! `destroy`: `a[(n-1) d + n] = sqrt(n)` for `n = 1 .. d-1`, all other entries 0. `create`: the
//! transpose, `a^dagger[n d + n - 1] = sqrt(n)`. `number_operator`: `diag(0, 1, ..., d-1)`.
//! `thermal_state`: the diagonal density matrix with `p_n` proportional to `q^n`,
//! `q = nbar / (1 + nbar)`, normalized over the `d` levels (for `nbar = 0`: `|0><0|`).
//! `coherent_ket`: `c_n` proportional to `alpha^n / sqrt(n!)`, normalized to `|c| = 1` over the
//! `d` levels (the truncated coherent state; the factor `exp(-|alpha|^2 / 2)` drops out).
//!
//! Inputs, checked first in the order of the arguments (helpers of `crate::error`): `d` in
//! `1..=MAX_DIM` (`check_range`, `"d"`); `nbar` finite and not negative (`check_nonneg`,
//! `"nbar"`); `alpha` finite with `|alpha| <= 64` (`"alpha"`); `out` at least `d * d` entries
//! (`d` for `coherent_ket`; `check_room`, `"out"`). Every entry of `out[..d * d]` is written.
//!
//! Method (the tolerance factors of the fixture rows were measured for it,
//! `tools/oracle/mirror.py`; use `crate::matrix::{get, set}`, not indexing):
//!
//! ```text
//! sqrt(n) = T::from_usize(n).sqrt()
//! thermal_state: q = nbar / (1 + nbar); w_0 = 1, w_n = w_{n-1} q; s = sum_n w_n (n ascending);
//!                p_n = w_n / s
//! coherent_ket:  c_0 = 1, c_n = (c_{n-1} alpha).div_real(sqrt(n)); m = max_n c_n.max_part();
//!                e = m.exponent(); u_n = c_n scaled by 2^-e (scale_pow2 of both parts);
//!                r = sqrt(sum_n |u_n|^2) (norm_sqr, n ascending); out_n = u_n.div_real(r)
//! ```
//!
//! The scaling by `2^-e` keeps `|c_n|^2` finite in `f32` for `|alpha|` up to 64 (`64^15` is
//! `2^90`; its square overflows `f32`): the fixture rows of the case `large` need it.

use crate::error::{check_nonneg, check_range, check_room, invalid};
use crate::matrix::{get, set};
use crate::{Complex, Error, Float, MAX_DIM};

/// Writes `a[n-1, n] = sqrt(n)`, with all other entries zero.
///
/// # Usage
///
/// Use this dimensionless annihilation operator for oscillator loss in the Fock basis;
/// use [`crate::create`] for excitation. Choose `d` in `1..=MAX_DIM` (at most 16)
/// and provide at least `d*d` entries in `out` for the row-major matrix.
/// Truncation changes the commutator at the highest level; `d = 1` gives zero.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `d` outside `1..=MAX_DIM`, then for `out`
/// shorter than `d*d` entries.
///
/// # Examples
///
/// ```
/// use ricemath_lindblad::{destroy, Complex};
/// let mut a = [Complex::<f64>::zero(); 4];
/// destroy(2, &mut a).unwrap();
/// assert_eq!(a[1].re.to_bits(), 1.0_f64.to_bits());
/// ```
///
/// # See also
///
/// - [`crate::create`]: the raising operator.
/// - [`crate::number_operator`]: the occupation observable.
pub fn destroy<T: Float>(d: usize, out: &mut [Complex<T>]) -> Result<(), Error> {
    check_range("d", d, 1, MAX_DIM)?;
    check_room("out", out.len(), d * d)?;
    out.iter_mut()
        .take(d * d)
        .for_each(|z| *z = Complex::zero());
    for n in 1..d {
        set(out, (n - 1) * d + n, Complex::real(T::from_usize(n).sqrt()));
    }
    Ok(())
}

/// Writes `a_dagger[n, n-1] = sqrt(n)`, with all other entries zero.
///
/// # Usage
///
/// Use this dimensionless creation operator for excitation in the Fock basis;
/// use [`crate::destroy`] for loss. Choose `d` in `1..=MAX_DIM` (at most 16)
/// and provide at least `d*d` entries in `out` for the row-major matrix.
/// The highest level cannot be raised within the truncation; `d = 1` gives zero.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `d` outside `1..=MAX_DIM`, then for `out`
/// shorter than `d*d` entries.
///
/// # Examples
///
/// ```
/// use ricemath_lindblad::{create, Complex};
/// let mut a = [Complex::<f64>::zero(); 4];
/// create(2, &mut a).unwrap();
/// assert_eq!(a[2].re.to_bits(), 1.0_f64.to_bits());
/// ```
///
/// # See also
///
/// - [`crate::destroy`]: the lowering operator.
/// - [`crate::number_operator`]: the occupation observable.
pub fn create<T: Float>(d: usize, out: &mut [Complex<T>]) -> Result<(), Error> {
    check_range("d", d, 1, MAX_DIM)?;
    check_room("out", out.len(), d * d)?;
    out.iter_mut()
        .take(d * d)
        .for_each(|z| *z = Complex::zero());
    for n in 1..d {
        set(out, n * d + n - 1, Complex::real(T::from_usize(n).sqrt()));
    }
    Ok(())
}

/// Writes the number operator `diag(0, 1, ..., d-1)`.
///
/// # Usage
///
/// Use this dimensionless observable to measure Fock occupation, rather than
/// [`crate::destroy`] to lower it. Choose `d` in `1..=MAX_DIM` (at most 16)
/// and provide at least `d*d` entries in `out` for the row-major matrix.
/// Its entries count quanta, not energy; `d = 1` gives zero.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `d` outside `1..=MAX_DIM`, then for `out`
/// shorter than `d*d` entries.
///
/// # Examples
///
/// ```
/// use ricemath_lindblad::{number_operator, Complex};
/// let mut n = [Complex::<f64>::zero(); 4];
/// number_operator(2, &mut n).unwrap();
/// assert_eq!(n[3].re.to_bits(), 1.0_f64.to_bits());
/// ```
///
/// # See also
///
/// - [`crate::expectation`]: evaluate the occupation in a density matrix.
/// - [`crate::thermal_state`]: prepare a diagonal oscillator state.
pub fn number_operator<T: Float>(d: usize, out: &mut [Complex<T>]) -> Result<(), Error> {
    check_range("d", d, 1, MAX_DIM)?;
    check_room("out", out.len(), d * d)?;
    out.iter_mut()
        .take(d * d)
        .for_each(|z| *z = Complex::zero());
    for n in 0..d {
        set(out, n * d + n, Complex::real(T::from_usize(n)));
    }
    Ok(())
}

/// Writes the diagonal state `p_n = q^n / sum_m q^m`, `q = nbar/(1+nbar)`.
///
/// # Usage
///
/// Use this density matrix for a thermal oscillator; use [`crate::coherent_ket`]
/// for a pure coherent state. Choose `d` in `1..=MAX_DIM` (at most 16), finite
/// `nbar >= 0`, and at least `d*d` output entries for the row-major matrix.
/// `nbar` is dimensionless occupation, not temperature; zero gives the vacuum.
/// Normalization is over the retained levels, so the truncated mean can differ from `nbar`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `d` outside `1..=MAX_DIM`, nonfinite or negative
/// `nbar`, or `out` shorter than `d*d`, checked in that order.
///
/// # Examples
///
/// ```
/// use ricemath_lindblad::{thermal_state, Complex};
/// let mut rho = [Complex::<f64>::zero(); 4];
/// thermal_state(2, 0.0, &mut rho).unwrap();
/// assert_eq!(rho[0].re.to_bits(), 1.0_f64.to_bits());
/// assert_eq!(rho[3].re.to_bits(), 0.0_f64.to_bits());
/// ```
///
/// # See also
///
/// - [`crate::coherent_ket`]: a normalized pure state vector.
/// - [`crate::number_operator`]: the observable for occupation.
/// - [`crate::trace_of`]: check density-matrix normalization.
pub fn thermal_state<T: Float>(d: usize, nbar: T, out: &mut [Complex<T>]) -> Result<(), Error> {
    check_range("d", d, 1, MAX_DIM)?;
    check_nonneg("nbar", nbar)?;
    check_room("out", out.len(), d * d)?;
    out.iter_mut()
        .take(d * d)
        .for_each(|z| *z = Complex::zero());
    let q = nbar / (T::ONE + nbar);
    let mut w = T::ONE;
    let mut sum = T::ZERO;
    for n in 0..d {
        set(out, n * d + n, Complex::real(w));
        sum = sum + w;
        w = w * q;
    }
    for n in 0..d {
        set(out, n * d + n, get(out, n * d + n).div_real(sum));
    }
    Ok(())
}

/// Writes `c_n` proportional to `alpha^n / sqrt(n!)`, normalized over `d` levels.
///
/// # Usage
///
/// Use this pure oscillator ket; use [`crate::thermal_state`] for a thermal density matrix.
/// Choose `d` in `1..=MAX_DIM` (at most 16), finite dimensionless complex `alpha`
/// with `|alpha| <= 64`, and at least `d` output entries. Zero amplitude gives the vacuum.
/// The ket is normalized over retained levels, not the infinite Fock basis.
/// Both `f32` and `f64` support the amplitude limit through scaled normalization;
/// prefer `f64` when you need smaller rounding error.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `d` outside `1..=MAX_DIM`, nonfinite `alpha`
/// or modulus above 64, or `out` shorter than `d`, checked in that order.
///
/// # Examples
///
/// ```
/// use ricemath_lindblad::{coherent_ket, Complex};
/// let mut ket = [Complex::<f64>::zero(); 2];
/// coherent_ket(2, Complex::zero(), &mut ket).unwrap();
/// assert_eq!(ket[0].re.to_bits(), 1.0_f64.to_bits());
/// assert_eq!(ket[1].re.to_bits(), 0.0_f64.to_bits());
/// ```
///
/// # See also
///
/// - [`crate::thermal_state`]: a mixed oscillator state as a density matrix.
/// - [`crate::normalize_ket`]: normalize an arbitrary ket.
/// - [`crate::destroy`]: the annihilation operator in the same basis.
pub fn coherent_ket<T: Float>(
    d: usize,
    alpha: Complex<T>,
    out: &mut [Complex<T>],
) -> Result<(), Error> {
    check_range("d", d, 1, MAX_DIM)?;
    if !alpha.is_finite() || alpha.abs() > T::from_u32(64) {
        return Err(invalid("alpha", "must be finite with modulus at most 64"));
    }
    check_room("out", out.len(), d)?;
    let mut c = Complex::one();
    let mut m = T::ONE;
    set(out, 0, c);
    for n in 1..d {
        c = (c * alpha).div_real(T::from_usize(n).sqrt());
        set(out, n, c);
        m = m.max(c.max_part());
    }
    let e = m.exponent();
    let mut sum = T::ZERO;
    for z in out.iter_mut().take(d) {
        *z = Complex::new(z.re.scale_pow2(-e), z.im.scale_pow2(-e));
        sum = sum + z.norm_sqr();
    }
    let norm = sum.sqrt();
    for z in out.iter_mut().take(d) {
        *z = z.div_real(norm);
    }
    Ok(())
}
