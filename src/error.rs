//! The error type of every function, and the shared input checks.
//!
//! Design point C3 (`PLAN.md`). The checks are crate-internal. A function checks its inputs
//! first, in the order of its arguments, and computes nothing before they pass. The first
//! input that fails is the name in the error.

use core::fmt;

use crate::complex::Complex;
use crate::float::Float;
use crate::matrix::get;

/// Why a function gave no value.
///
/// The enum is `non_exhaustive`: a `match` in another crate needs a wildcard arm. This one
/// names both variants and does not compile:
///
/// ```compile_fail,E0004
/// use ricemath_lindblad::Error;
/// fn code(e: Error) -> u8 {
///     match e {
///         Error::InvalidInput { .. } => 1,
///         Error::NoValue { .. } => 2,
///     }
/// }
/// ```
///
/// # Examples
/// ```
/// use ricemath_lindblad::{Complex, Error, purity_of};
/// let err = purity_of::<f64>(0, &[Complex::zero()]).unwrap_err();
/// assert!(matches!(err, Error::InvalidInput { name: "d", .. }));
/// ```
///
/// # Notes
/// Units: it has no unit; an error carries only text. f32: f32 and f64 functions give the same errors.
/// Provenance: no text was read for this item; it is a design choice of `PLAN.md` (C3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// An input is not valid: a dimension of 0 or above its limit, a slice of the wrong
    /// length, a NaN or infinite entry, a Hamiltonian that is not Hermitian, a negative rate,
    /// or a parameter outside its range.
    InvalidInput {
        /// The name of the argument, as in the signature of the function.
        name: &'static str,
        /// What is wrong.
        reason: &'static str,
    },
    /// The inputs are valid, but the quantity has no finite or unique value (for example a
    /// steady state that is not unique, a zero vector that cannot be normalized, or an
    /// iteration that reached its step limit).
    NoValue {
        /// Why.
        reason: &'static str,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput { name, reason } => write!(f, "invalid input {name}: {reason}"),
            Self::NoValue { reason } => write!(f, "no value: {reason}"),
        }
    }
}

impl core::error::Error for Error {}

/// The error [`Error::InvalidInput`] of the argument `name`.
pub(crate) fn invalid(name: &'static str, reason: &'static str) -> Error {
    Error::InvalidInput { name, reason }
}

/// Checks that a count is in `lo..=hi`.
pub(crate) fn check_range(name: &'static str, v: usize, lo: usize, hi: usize) -> Result<(), Error> {
    if (lo..=hi).contains(&v) {
        Ok(())
    } else {
        Err(invalid(name, "is outside its range"))
    }
}

/// Checks that a slice has exactly `len` entries and that each entry is finite.
pub(crate) fn check_values<T: Float>(
    name: &'static str,
    values: &[Complex<T>],
    len: usize,
) -> Result<(), Error> {
    if values.len() != len {
        return Err(invalid(name, "has the wrong length"));
    }
    if values.iter().all(|z| z.is_finite()) {
        Ok(())
    } else {
        Err(invalid(name, "each entry must be finite"))
    }
}

/// Checks a `d x d` matrix (row-major, `d * d` finite entries) that must be Hermitian: for
/// `i > j`, `|a_ij - conj(a_ji)|` and `|im a_ii|` (in the largest of the two parts) are at most
/// `64 eps m`, with `m` the largest part of an entry. The functions then read only the lower
/// triangle and the real part of the diagonal (design point C7).
pub(crate) fn check_hermitian<T: Float>(
    name: &'static str,
    d: usize,
    a: &[Complex<T>],
) -> Result<(), Error> {
    check_values(name, a, d * d)?;
    let m = a.iter().fold(T::ZERO, |m, z| m.max(z.max_part()));
    let tol = T::from_u32(64) * T::EPSILON * m;
    for i in 0..d {
        if get(a, i * d + i).im.abs() > tol {
            return Err(invalid(
                name,
                "must be Hermitian (the diagonal is not real)",
            ));
        }
        for j in 0..i {
            let e = get(a, i * d + j) - get(a, j * d + i).conj();
            if e.max_part() > tol {
                return Err(invalid(name, "must be Hermitian"));
            }
        }
    }
    Ok(())
}

/// Checks that a real value is finite.
pub(crate) fn check_finite<T: Float>(name: &'static str, x: T) -> Result<(), Error> {
    if x.is_finite() {
        Ok(())
    } else {
        Err(invalid(name, "must be finite"))
    }
}

/// Checks that a real value is finite and not negative.
pub(crate) fn check_nonneg<T: Float>(name: &'static str, x: T) -> Result<(), Error> {
    check_finite(name, x)?;
    if x >= T::ZERO {
        Ok(())
    } else {
        Err(invalid(name, "must not be negative"))
    }
}

/// Checks that an output or work slice has at least `need` entries.
pub(crate) fn check_room(name: &'static str, len: usize, need: usize) -> Result<(), Error> {
    if len >= need {
        Ok(())
    } else {
        Err(invalid(name, "is too short"))
    }
}

#[cfg(test)]
mod tests {
    use super::{
        Error, check_finite, check_hermitian, check_nonneg, check_range, check_room, check_values,
        invalid,
    };
    use crate::complex::Complex;

    fn c(re: f64, im: f64) -> Complex<f64> {
        Complex::new(re, im)
    }

    #[test]
    fn checks() {
        assert_eq!(check_range("d", 1, 1, 16), Ok(()));
        assert_eq!(check_range("d", 16, 1, 16), Ok(()));
        assert!(matches!(
            check_range("d", 0, 1, 16),
            Err(Error::InvalidInput { name: "d", .. })
        ));
        assert!(check_range("d", 17, 1, 16).is_err());
        assert_eq!(check_values("psi", &[c(1.0, 0.0)], 1), Ok(()));
        assert!(check_values("psi", &[c(1.0, 0.0)], 2).is_err());
        assert!(check_values("psi", &[c(f64::NAN, 0.0)], 1).is_err());
        assert_eq!(check_room("out", 4, 4), Ok(()));
        assert!(matches!(
            check_room("out", 3, 4),
            Err(Error::InvalidInput { name: "out", .. })
        ));
        assert_eq!(check_finite("t", -2.0_f64), Ok(()));
        assert!(check_finite("t", f64::INFINITY).is_err());
        assert_eq!(check_nonneg("g", 0.0_f32), Ok(()));
        assert!(check_nonneg("g", -1e-30_f32).is_err());
        assert!(check_nonneg("g", f32::NAN).is_err());
        assert_eq!(
            invalid("x", "y"),
            Error::InvalidInput {
                name: "x",
                reason: "y"
            }
        );
    }

    #[test]
    fn hermitian_check() {
        let h = [c(1.0, 0.0), c(0.5, -0.25), c(0.5, 0.25), c(2.0, 0.0)];
        assert_eq!(check_hermitian("h", 2, &h), Ok(()));
        let mut bad = h;
        bad[1] = c(0.5, 0.25);
        assert!(matches!(
            check_hermitian("h", 2, &bad),
            Err(Error::InvalidInput { name: "h", .. })
        ));
        let mut diag = h;
        diag[3] = c(2.0, 1e-3);
        assert!(check_hermitian("h", 2, &diag).is_err());
        let mut near = h;
        near[1] = c(0.5 + 1e-15, -0.25);
        assert_eq!(check_hermitian("h", 2, &near), Ok(()));
        assert!(check_hermitian("h", 2, &h[..3]).is_err());
    }

    #[cfg(feature = "std")]
    #[test]
    fn errors_display() {
        let e = Error::InvalidInput {
            name: "rho",
            reason: "x",
        };
        assert_eq!(e.to_string(), "invalid input rho: x");
        assert_eq!(Error::NoValue { reason: "r" }.to_string(), "no value: r");
        let e: &dyn core::error::Error = &e;
        assert!(e.source().is_none());
    }
}
