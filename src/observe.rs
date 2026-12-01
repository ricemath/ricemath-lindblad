//! Expectation values and checks of a density matrix: `Tr(A rho)`, the trace, the purity and
//! the Hermiticity defect (for the output of an integrator).
//!
//! Status: implemented.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn expectation<T: Float>(d: usize, op: &[Complex<T>], rho: &[Complex<T>]) -> Result<Complex<T>, Error>
//! pub fn trace_of<T: Float>(d: usize, a: &[Complex<T>]) -> Result<Complex<T>, Error>
//! pub fn hermiticity_defect<T: Float>(d: usize, a: &[Complex<T>]) -> Result<T, Error>
//! pub fn purity_of<T: Float>(d: usize, rho: &[Complex<T>]) -> Result<T, Error>
//! ```
//!
//! Convention: row-major `d x d` matrices, any complex entries (no Hermitian check: these
//! functions measure states that an integrator made). `expectation = Tr(op rho)`;
//! `trace_of = Tr a`; `hermiticity_defect = max_ij |a_ij - conj(a_ji)|`; `purity_of =
//! re Tr(rho rho)`.
//!
//! Inputs, checked first in the order of the arguments (helpers of `crate::error`): `d` in
//! `1..=MAX_DIM` (`check_range`, `"d"`); `op`, `rho`, `a` with `d * d` finite entries
//! (`check_values`, the argument name).
//!
//! Method (the tolerance factors of the fixture rows were measured for it,
//! `tools/oracle/mirror.py`; use `crate::matrix::get`, not indexing):
//!
//! ```text
//! expectation:        sum over i ascending, then j ascending, of op_ij rho_ji
//! trace_of:           sum over i ascending of a_ii
//! hermiticity_defect: max over i, j of (a_ij - conj(a_ji)).abs()   (abs by hypot)
//! purity_of:          re of the sum over i, then j, of rho_ij rho_ji
//! ```

use crate::complex::Complex;
use crate::error::{Error, check_range, check_values};
use crate::float::Float;
use crate::matrix::get;
use crate::types::MAX_DIM;

/// Computes `Tr(op rho) = sum_ij op_ij rho_ji` in ascending row, then column order.
///
/// # Usage
///
/// Use for an observable mean; use [`crate::trace_of`] to check state normalization.
/// `d` is in `1..=MAX_DIM`; `op` and `rho` each have exactly `d*d` finite row-major entries.
/// For a dimensionless normalized state, the result has the units of `op`.
/// Neither matrix is checked for Hermiticity; a complex result is retained.
/// The function neither normalizes `rho` nor conjugates `op` as an inner product would.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `d` outside `1..=MAX_DIM`, or `op` or `rho` with a length
/// other than `d*d` or a non-finite entry, checked in argument order.
///
/// # Examples
///
/// ```
/// use ricemath_lindblad::{Complex, expectation};
/// let z = Complex::<f64>::zero();
/// let excited_projector = [z, z, z, Complex::one()];
/// let mixed = [Complex::real(0.5), z, z, Complex::real(0.5)];
/// let population = expectation(2, &excited_projector, &mixed).unwrap();
/// assert_eq!(population.re.to_bits(), 0.5_f64.to_bits());
/// ```
///
/// # See also
///
/// [`crate::trace_of`] checks normalization; [`crate::purity_of`] measures mixedness.
pub fn expectation<T: Float>(
    d: usize,
    op: &[Complex<T>],
    rho: &[Complex<T>],
) -> Result<Complex<T>, Error> {
    check_range("d", d, 1, MAX_DIM)?;
    check_values("op", op, d * d)?;
    check_values("rho", rho, d * d)?;
    let mut sum = Complex::zero();
    for i in 0..d {
        for j in 0..d {
            sum = sum + get(op, i * d + j) * get(rho, j * d + i);
        }
    }
    Ok(sum)
}

/// Computes `Tr(a) = sum_i a_ii` in ascending diagonal order.
///
/// # Usage
///
/// Use to check density-matrix normalization; use [`crate::expectation`] for an observable mean.
/// `d` is in `1..=MAX_DIM`; `a` has exactly `d*d` finite row-major entries.
/// The result has the units of `a` and may be complex: Hermiticity is not required.
/// A unit trace alone does not establish positivity or Hermiticity.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `d` outside `1..=MAX_DIM`, or `a` with a length
/// other than `d*d` or a non-finite entry, checked in argument order.
///
/// # Examples
///
/// ```
/// use ricemath_lindblad::{Complex, trace_of};
/// let z = Complex::<f64>::zero();
/// let mixed = [Complex::real(0.5), z, z, Complex::real(0.5)];
/// let trace = trace_of(2, &mixed).unwrap();
/// assert_eq!(trace.re.to_bits(), 1.0_f64.to_bits());
/// ```
///
/// # See also
///
/// [`crate::hermiticity_defect`] checks Hermiticity; [`crate::purity_of`] computes purity.
pub fn trace_of<T: Float>(d: usize, a: &[Complex<T>]) -> Result<Complex<T>, Error> {
    check_range("d", d, 1, MAX_DIM)?;
    check_values("a", a, d * d)?;
    let mut sum = Complex::zero();
    for i in 0..d {
        sum = sum + get(a, i * d + i);
    }
    Ok(sum)
}

/// Computes `max_ij |a_ij - conj(a_ji)|`, using `hypot` for each modulus.
///
/// # Usage
///
/// Use to measure Hermiticity drift after evolution; use [`crate::trace_of`] for normalization.
/// `d` is in `1..=MAX_DIM`; `a` has exactly `d*d` finite row-major entries.
/// The result has the units of `a`; no Hermiticity is required on input.
/// This is an absolute defect, not a relative error, and it includes imaginary diagonal parts.
/// A zero defect does not establish positivity or unit trace.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `d` outside `1..=MAX_DIM`, or `a` with a length
/// other than `d*d` or a non-finite entry, checked in argument order.
///
/// # Examples
///
/// ```
/// use ricemath_lindblad::{Complex, hermiticity_defect};
/// let z = Complex::<f64>::zero();
/// // A candidate state with mismatched off-diagonal entries.
/// let candidate = [Complex::real(0.5), Complex::real(0.25), z, Complex::real(0.5)];
/// let defect = hermiticity_defect(2, &candidate).unwrap();
/// assert_eq!(defect.to_bits(), 0.25_f64.to_bits());
/// ```
///
/// # See also
///
/// [`crate::trace_of`] checks normalization; [`crate::purity_of`] measures mixedness.
pub fn hermiticity_defect<T: Float>(d: usize, a: &[Complex<T>]) -> Result<T, Error> {
    check_range("d", d, 1, MAX_DIM)?;
    check_values("a", a, d * d)?;
    let mut defect = T::ZERO;
    for i in 0..d {
        for j in 0..d {
            defect = defect.max((get(a, i * d + j) - get(a, j * d + i).conj()).abs());
        }
    }
    Ok(defect)
}

/// Computes `re Tr(rho rho)` with the complex sum in ascending row, then column order.
///
/// # Usage
///
/// Use to measure mixedness of a density matrix; use [`crate::expectation`] for an observable mean.
/// `d` is in `1..=MAX_DIM`; `rho` has exactly `d*d` finite row-major entries.
/// Purity is dimensionless for a dimensionless normalized state.
/// No Hermiticity, positivity, or normalization is checked; the result is `re Tr(rho rho)`,
/// not a squared Frobenius norm for arbitrary non-Hermitian inputs.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `d` outside `1..=MAX_DIM`, or `rho` with a length
/// other than `d*d` or a non-finite entry, checked in argument order.
///
/// # Examples
///
/// ```
/// use ricemath_lindblad::{Complex, purity_of};
/// let z = Complex::<f64>::zero();
/// let mixed = [Complex::real(0.5), z, z, Complex::real(0.5)];
/// let purity = purity_of(2, &mixed).unwrap();
/// assert_eq!(purity.to_bits(), 0.5_f64.to_bits());
/// ```
///
/// # See also
///
/// [`crate::trace_of`] checks normalization; [`crate::hermiticity_defect`] measures
/// Hermiticity drift before interpreting purity as a state diagnostic.
pub fn purity_of<T: Float>(d: usize, rho: &[Complex<T>]) -> Result<T, Error> {
    check_range("d", d, 1, MAX_DIM)?;
    check_values("rho", rho, d * d)?;
    let mut sum = Complex::zero();
    for i in 0..d {
        for j in 0..d {
            sum = sum + get(rho, i * d + j) * get(rho, j * d + i);
        }
    }
    Ok(sum.re)
}
