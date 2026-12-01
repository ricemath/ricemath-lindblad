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
/// `d` must be in `1..=MAX_DIM`; both row-major matrices must have exactly `d*d`
/// finite entries. Neither matrix needs to be Hermitian.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for invalid `d`, `op`, or `rho`, checked in that order.
///
/// # Example
/// ```
/// use ricemath_lindblad::{Complex, observe::expectation};
/// let z = expectation(1, &[Complex::real(2.0_f64)], &[Complex::real(0.5)])?;
/// assert_eq!(z.re.to_bits(), 1.0_f64.to_bits()); // Exact.
/// # Ok::<(), ricemath_lindblad::Error>(())
/// ```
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
/// `d` must be in `1..=MAX_DIM`; `a` must have exactly `d*d` finite row-major
/// entries. The matrix need not be Hermitian.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for invalid `d` or `a`, checked in that order.
///
/// # Example
/// ```
/// use ricemath_lindblad::{Complex, observe::trace_of};
/// let z = trace_of(1, &[Complex::new(2.0_f64, 1.0)])?;
/// assert_eq!(z.im.to_bits(), 1.0_f64.to_bits()); // Exact.
/// # Ok::<(), ricemath_lindblad::Error>(())
/// ```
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
/// `d` must be in `1..=MAX_DIM`; `a` must have exactly `d*d` finite row-major
/// entries. The matrix need not be Hermitian; this function measures its defect.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for invalid `d` or `a`, checked in that order.
///
/// # Example
/// ```
/// use ricemath_lindblad::{Complex, observe::hermiticity_defect};
/// let defect = hermiticity_defect(1, &[Complex::new(0.0_f64, 0.5)])?;
/// assert_eq!(defect.to_bits(), 1.0_f64.to_bits()); // Exact.
/// # Ok::<(), ricemath_lindblad::Error>(())
/// ```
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
/// `d` must be in `1..=MAX_DIM`; `rho` must have exactly `d*d` finite row-major
/// entries. No Hermiticity, positivity, or normalization is required.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for invalid `d` or `rho`, checked in that order.
///
/// # Example
/// ```
/// use ricemath_lindblad::{Complex, observe::purity_of};
/// let purity = purity_of(1, &[Complex::real(1.0_f64)])?;
/// assert_eq!(purity.to_bits(), 1.0_f64.to_bits()); // Exact.
/// # Ok::<(), ricemath_lindblad::Error>(())
/// ```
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
