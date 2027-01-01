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

/// Builds the matrix that removes one oscillator excitation.
/// Use it to model energy loss between adjacent levels.
///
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
///
/// Use [`create`] to build the matching raising matrix.
/// Reading: [Wikipedia: Ladder operator](https://en.wikipedia.org/wiki/Ladder_operator).
///
/// # Notes
/// f32: the entries are exact in single precision up to the f32 square root.
/// Provenance: no text was read for this item; it is the standard ladder matrix, with no citation.
///
/// # References
///
/// - Walls, D. F. and Milburn, G. J. (1994), Quantum Optics, Springer. Role: see-also. Locator: missing. Read: none.
/// - Gerry, C. C. and Knight, P. L. (2005), Introductory Quantum Optics, Cambridge University Press. Role: see-also. Locator: missing. Read: none.
///
/// Method: `docs/methods/operators.md#destroy`.
/// Status: complete.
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

/// Builds the matrix that adds one oscillator excitation.
/// Use it to describe an oscillator drive or excitation channel.
///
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
///
/// Use [`destroy`] to build the matching lowering matrix.
/// Reading: [Wikipedia: Ladder operator](https://en.wikipedia.org/wiki/Ladder_operator).
///
/// # Notes
/// f32: the entries are exact in single precision up to the f32 square root.
/// Provenance: no text was read for this item; it is the standard ladder matrix, with no citation.
///
/// # References
///
/// - Walls, D. F. and Milburn, G. J. (1994), Quantum Optics, Springer. Role: see-also. Locator: missing. Read: none.
/// - Gerry, C. C. and Knight, P. L. (2005), Introductory Quantum Optics, Cambridge University Press. Role: see-also. Locator: missing. Read: none.
///
/// Method: `docs/methods/operators.md#create`.
/// Status: complete.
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

/// Builds the matrix that counts oscillator excitations.
/// Use it to measure the mean occupation of a state.
///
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
///
/// Use [`crate::expectation`] to calculate the mean occupation with this matrix.
/// Reading: [Wikipedia: Number operator](https://en.wikipedia.org/wiki/Number_operator).
///
/// # Notes
/// f32: the diagonal entries are small integers, exact in single precision.
/// Provenance: no text was read for this item; it is the standard number matrix, with no citation.
///
/// # References
///
/// - Walls, D. F. and Milburn, G. J. (1994), Quantum Optics, Springer. Role: see-also. Locator: missing. Read: none.
/// - Gerry, C. C. and Knight, P. L. (2005), Introductory Quantum Optics, Cambridge University Press. Role: see-also. Locator: missing. Read: none.
///
/// Method: `docs/methods/operators.md#number_operator`.
/// Status: complete.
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

/// Prepares an oscillator mixture in heat balance within the retained levels.
/// Use it to start with a thermal population distribution.
///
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
///
/// Use [`number_operator`] to measure the retained occupation.
/// Reading: [Wikipedia: Density matrix](https://en.wikipedia.org/wiki/Density_matrix).
///
/// # Notes
/// f32: the same operations in single precision.
/// Provenance: no text was read for this item; it is the standard thermal distribution, with no citation.
///
/// # References
///
/// - Walls, D. F. and Milburn, G. J. (1994), Quantum Optics, Springer. Role: see-also. Locator: missing. Read: none.
/// - Gerry, C. C. and Knight, P. L. (2005), Introductory Quantum Optics, Cambridge University Press. Role: see-also. Locator: missing. Read: none.
///
/// Method: `docs/methods/operators.md#thermal_state`.
/// Status: complete.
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

/// Prepares a normalized oscillator state with a chosen complex amplitude.
/// Use it to start a trajectory from a coherent state.
///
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
///
/// Use [`crate::jump_trajectory`] to evolve this starting ket.
/// Reading: [Wikipedia: Coherent state](https://en.wikipedia.org/wiki/Coherent_state).
///
/// # Notes
/// Provenance: no text was read for this item; it is the standard coherent state, with no citation.
///
/// # References
///
/// - Walls, D. F. and Milburn, G. J. (1994), Quantum Optics, Springer. Role: see-also. Locator: missing. Read: none.
/// - Gerry, C. C. and Knight, P. L. (2005), Introductory Quantum Optics, Cambridge University Press. Role: see-also. Locator: missing. Read: none.
///
/// Method: `docs/methods/operators.md#coherent_ket`.
/// Status: complete.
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

/// Builds the matrix for the spin component along the z axis.
/// Use it to describe a spin energy splitting.
///
/// Writes `J_z[k,k] = k - (d-1)/2` in ascending magnetic order.
/// # Usage
/// Provide a row-major matrix of at least `d*d` entries, `1 <= d <= MAX_DIM`.
/// The spin is `j = (d-1)/2`; `d = 1` gives zero.
/// # Errors
/// Returns [`Error::InvalidInput`] for invalid `d`, then insufficient `out`.
/// # Examples
/// ```
/// use ricemath_lindblad::{operators::spin_z, Complex};
/// let mut z = [Complex::<f64>::zero(); 4];
/// spin_z(2, &mut z).unwrap();
/// assert_eq!(z[0].re.to_bits(), (-0.5_f64).to_bits());
/// ```
/// # See also
/// [`spin_raise`], [`spin_lower`], [`spin_x`], [`spin_y`].
///
/// Use [`spin_x`] to build a transverse spin component.
/// Reading: [Wikipedia: Spin (physics)](https://en.wikipedia.org/wiki/Spin_(physics)).
///
/// # Notes
/// Units: a dimensionless matrix in units of hbar. f32: the entries are exact for small `d` in single precision.
/// Provenance: no text was read for this item; it is the standard spin matrix, with no citation.
///
/// # References
///
/// No outside source is needed: it is a definition or simple helper.
/// Method: `docs/methods/operators.md#spin_z`.
/// Status: complete.
pub fn spin_z<T: Float>(d: usize, out: &mut [Complex<T>]) -> Result<(), Error> {
    number_operator(d, out)?;
    let j = T::from_usize(d - 1) * T::HALF;
    for k in 0..d {
        set(out, k * d + k, Complex::real(get(out, k * d + k).re - j));
    }
    Ok(())
}

/// Builds the matrix that raises the spin level.
/// Use it to describe upward transitions between spin levels.
///
/// Writes `J_+[k+1,k] = sqrt((k+1)(d-1-k))`.
/// # Usage
/// Use ascending magnetic order for spin `j = (d-1)/2`, `1 <= d <= MAX_DIM`.
/// Supply at least `d*d` row-major entries; `d = 1` gives zero.
/// # Errors
/// Returns [`Error::InvalidInput`] for invalid `d`, then insufficient `out`.
/// # Examples
/// ```
/// use ricemath_lindblad::{operators::spin_raise, Complex};
/// let mut p = [Complex::<f64>::zero(); 4];
/// spin_raise(2, &mut p).unwrap();
/// assert_eq!(p[2].re.to_bits(), 1.0_f64.to_bits());
/// ```
/// # See also
/// [`spin_lower`], [`spin_z`].
///
/// Use [`spin_lower`] to build the reverse transition.
/// Reading: [Wikipedia: Ladder operator](https://en.wikipedia.org/wiki/Ladder_operator).
///
/// # Notes
/// Units: a dimensionless matrix in units of hbar. f32: the same operations in single precision.
/// Provenance: no text was read for this item; it is the standard spin matrix, with no citation.
///
/// # References
///
/// No outside source is needed: it is a definition or simple helper.
/// Method: `docs/methods/operators.md#spin_raise`.
/// Status: complete.
pub fn spin_raise<T: Float>(d: usize, out: &mut [Complex<T>]) -> Result<(), Error> {
    check_range("d", d, 1, MAX_DIM)?;
    check_room("out", out.len(), d * d)?;
    out.iter_mut()
        .take(d * d)
        .for_each(|z| *z = Complex::zero());
    for k in 0..d - 1 {
        let v = T::from_usize((k + 1) * (d - 1 - k)).sqrt();
        set(out, (k + 1) * d + k, Complex::real(v));
    }
    Ok(())
}

/// Builds the matrix that lowers the spin level.
/// Use it to describe downward transitions between spin levels.
///
/// Writes `J_-`, the transpose of `J_+` in ascending magnetic order.
/// # Usage
/// Supply at least `d*d` row-major entries, `1 <= d <= MAX_DIM`.
/// At `d = 2` this is `sigma_- = |g><e|`; `d = 1` gives zero.
/// # Errors
/// Returns [`Error::InvalidInput`] for invalid `d`, then insufficient `out`.
/// # Examples
/// ```
/// use ricemath_lindblad::{operators::spin_lower, Complex};
/// let mut m = [Complex::<f64>::zero(); 4];
/// spin_lower(2, &mut m).unwrap();
/// assert_eq!(m[1].re.to_bits(), 1.0_f64.to_bits());
/// ```
/// # See also
/// [`spin_raise`], [`spin_z`].
///
/// Use [`spin_raise`] to build the reverse transition.
/// Reading: [Wikipedia: Ladder operator](https://en.wikipedia.org/wiki/Ladder_operator).
///
/// # Notes
/// Units: a dimensionless matrix in units of hbar. f32: the same operations in single precision.
/// Provenance: no text was read for this item; it is the standard spin matrix, with no citation.
///
/// # References
///
/// No outside source is needed: it is a definition or simple helper.
/// Method: `docs/methods/operators.md#spin_lower`.
/// Status: complete.
pub fn spin_lower<T: Float>(d: usize, out: &mut [Complex<T>]) -> Result<(), Error> {
    spin_raise(d, out)?;
    for k in 0..d - 1 {
        set(out, k * d + k + 1, get(out, (k + 1) * d + k));
        set(out, (k + 1) * d + k, Complex::zero());
    }
    Ok(())
}

/// Builds the matrix for the spin component along the x axis.
/// Use it to describe a transverse spin drive.
///
/// Writes `J_x = (J_+ + J_-)/2`.
/// # Usage
/// Supply at least `d*d` row-major entries in ascending magnetic order.
/// Choose `1 <= d <= MAX_DIM`; `d = 1` gives zero.
/// # Errors
/// Returns [`Error::InvalidInput`] for invalid `d`, then insufficient `out`.
/// # Examples
/// ```
/// use ricemath_lindblad::{operators::spin_x, Complex};
/// let mut x = [Complex::<f64>::zero(); 4];
/// spin_x(2, &mut x).unwrap();
/// assert_eq!(x[1].re.to_bits(), 0.5_f64.to_bits());
/// ```
/// # See also
/// [`spin_y`], [`spin_z`], [`spin_raise`].
///
/// Use [`spin_z`] to build the diagonal spin component.
/// Reading: [Wikipedia: Spin (physics)](https://en.wikipedia.org/wiki/Spin_(physics)).
///
/// # Notes
/// Units: a dimensionless matrix in units of hbar. f32: the same operations in single precision.
/// Provenance: no text was read for this item; it is the standard spin matrix, with no citation.
///
/// # References
///
/// No outside source is needed: it is a definition or simple helper.
/// Method: `docs/methods/operators.md#spin_x`.
/// Status: complete.
pub fn spin_x<T: Float>(d: usize, out: &mut [Complex<T>]) -> Result<(), Error> {
    spin_raise(d, out)?;
    for k in 0..d - 1 {
        let v = get(out, (k + 1) * d + k).scale(T::HALF);
        set(out, k * d + k + 1, v);
        set(out, (k + 1) * d + k, v);
    }
    Ok(())
}

/// Builds the matrix for the spin component along the y axis.
/// Use it to describe a transverse spin drive with a different phase.
///
/// Writes `J_y = (J_+ - J_-)/(2i)`, with upper entry `+i/2` at `d = 2`.
/// # Usage
/// Supply at least `d*d` row-major entries in ascending magnetic order.
/// Choose `1 <= d <= MAX_DIM`; `d = 1` gives zero.
/// # Errors
/// Returns [`Error::InvalidInput`] for invalid `d`, then insufficient `out`.
/// # Examples
/// ```
/// use ricemath_lindblad::{operators::spin_y, Complex};
/// let mut y = [Complex::<f64>::zero(); 4];
/// spin_y(2, &mut y).unwrap();
/// assert_eq!(y[1].im.to_bits(), 0.5_f64.to_bits());
/// ```
/// # See also
/// [`spin_x`], [`spin_z`], [`spin_lower`].
///
/// Use [`spin_x`] to build the other transverse component.
/// Reading: [Wikipedia: Spin (physics)](https://en.wikipedia.org/wiki/Spin_(physics)).
///
/// # Notes
/// Units: a dimensionless matrix in units of hbar. f32: the same operations in single precision.
/// Provenance: no text was read for this item; it is the standard spin matrix, with no citation.
///
/// # References
///
/// No outside source is needed: it is a definition or simple helper.
/// Method: `docs/methods/operators.md#spin_y`.
/// Status: complete.
pub fn spin_y<T: Float>(d: usize, out: &mut [Complex<T>]) -> Result<(), Error> {
    spin_x(d, out)?;
    for k in 0..d - 1 {
        let v = get(out, k * d + k + 1).re;
        set(out, k * d + k + 1, Complex::new(T::ZERO, v));
        set(out, (k + 1) * d + k, Complex::new(T::ZERO, -v));
    }
    Ok(())
}

#[rustfmt::skip]
#[path = "generated/operators.rs"]
mod forms;
pub use forms::*;
