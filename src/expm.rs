//! The exponential `exp(t A)` of a general complex `n x n` matrix (scaling and squaring with a
//! Taylor polynomial).
//!
//! Status: implemented.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn complex_expm<T: Float>(n: usize, a: &[Complex<T>], t: T, out: &mut [Complex<T>], work: &mut [Complex<T>]) -> Result<(), Error>
//! pub(crate) fn expm_into<T: Float>(n: usize, a: &[Complex<T>], t: T, out: &mut [Complex<T>], work: &mut [Complex<T>]) -> Result<(), Error>
//! ```
//!
//! `expm_into` is the same calculation without the input checks (the slices have the stated
//! lengths); the rows `EXACT-PROPAGATION` and `QUANTUM-JUMP-TRAJECTORY` call it. It returns
//! only the errors `NoValue` of steps 2 and 6.
//!
//! Inputs of `complex_expm`, checked first in the order of the arguments (helpers of
//! `crate::error`): `n` in `1..=MAX_SUPER` (`check_range`, `"n"`); `a` with `n * n` finite
//! entries (`check_values`, `"a"`); `t` finite (`check_finite`, `"t"`); `out` at least `n * n`
//! and `work` at least `2 n * n` entries (`check_room`, `"out"`, `"work"`).
//!
//! Method (the tolerance factors of the fixture rows were measured for it,
//! `tools/oracle/mirror.py`; use `crate::matrix::{get, set}`, not indexing). Products
//! `(XY)_ij = sum_k X_ik Y_kj`, `k` ascending. `B` is in `work[..n*n]`, `P` in `out`, the
//! product in `work[n*n..2*n*n]`.
//!
//! ```text
//! 1. B = (a_ij).scale(t)
//! 2. v = max over columns j of sum_i (|re B_ij| + |im B_ij|); v not finite: NoValue
//!    ("the norm of t A overflows")
//! 3. s = 0; while v > 1/2 { v = v / 2; s = s + 1 }; B_ij = B_ij scaled by 2^-s (scale_pow2)
//! 4. q = 16 for f64 (MANTISSA_DIGITS 53), q = 8 for f32; P = I;
//!    for k = q down to 1: W = B P; P = I + W.div_real(T::from_usize(k))
//! 5. s times: W = P P; P = W
//! 6. an entry of P not finite: NoValue ("the exponential overflows")
//! ```
//!
//! The Taylor remainder for `|B| <= 1/2` is below `eps` for both degrees. Hard cases in the
//! fixtures: large norms (many squarings), a non-normal matrix with large cancellation (a
//! stiff decaying Liouvillian at a long time), `t = 0`, a negative `t`, the zero matrix and a
//! nilpotent matrix.

use crate::complex::Complex;
use crate::error::{Error, check_finite, check_range, check_room, check_values};
use crate::float::Float;
use crate::matrix::{get, set};
use crate::types::MAX_SUPER;

/// Advances a constant matrix rule by computing its exponential.
/// Use it to advance a state or build a propagator.
///
/// The exponential `exp(t A)` of a general complex `n x n` matrix, in `out[..n * n]`.
///
/// # Usage
///
/// Use for a general matrix exponential; use [`crate::propagator`] for a Lindblad model.
/// `n` is in `1..=MAX_SUPER`; `a` has exactly `n*n` finite row-major entries.
/// `t` is any finite scalar, including negative values; choose units so `t A` is dimensionless.
/// `out` needs `n*n` entries and `work` needs `2*n*n`; workspace contents are unspecified.
/// The Taylor degree is 8 for `f32` and 16 for `f64`; prefer `f64` for greater precision.
/// This is a matrix exponential, not entrywise exponentiation; `t = 0` gives the identity.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first bad argument: `"n"` outside `1..=MAX_SUPER`,
/// `"a"` of the wrong length or with a non-finite entry, `"t"` not finite, or `"out"` or
/// `"work"` shorter than its rule. [`Error::NoValue`] when the norm of `t A` or the
/// exponential overflows.
///
/// # Examples
///
/// ```
/// use ricemath_lindblad::{Complex, complex_expm};
/// // The qubit lowering matrix is nilpotent: exp(L) = I + L.
/// let z = Complex::<f64>::zero();
/// let lower = [z, Complex::one(), z, z];
/// let (mut out, mut work) = ([z; 4], [z; 8]);
/// complex_expm(2, &lower, 1.0, &mut out, &mut work).unwrap();
/// assert_eq!(out[0].re.to_bits(), 1.0_f64.to_bits());
/// assert_eq!(out[1].re.to_bits(), 1.0_f64.to_bits());
/// ```
///
/// # See also
///
/// [`crate::propagator`] builds the model propagator; [`crate::evolve_exact`] applies it
/// to a density matrix; [`crate::no_jump_evolve`] evolves a ket with the effective Hamiltonian.
///
/// Use [`crate::propagator`] to build the advance matrix directly from a model.
/// Reading: [Wikipedia: Matrix exponential](https://en.wikipedia.org/wiki/Matrix_exponential).
///
/// # Notes
/// Provenance: no text was read for this item; it is written from the stated method, with no citation.
///
/// # References
///
/// - Moler, C. and Van Loan, C. (2003), Nineteen Dubious Ways to Compute the Exponential of a Matrix, Twenty-Five Years Later, SIAM Review 45 (1), 3-49, doi 10.1137/s00361445024180. Role: algorithm. Locator: missing. Read: none.
/// - Higham, N. J. (2005), The Scaling and Squaring Method for the Matrix Exponential Revisited, SIAM Journal on Matrix Analysis and Applications 26 (4), 1179-1193, doi 10.1137/04061101x. Role: algorithm. Locator: missing. Read: none.
///
/// Method: `docs/methods/expm.md#complex_expm`.
/// Status: open: algorithm; Moler and Van Loan, and Higham, were not read (read: none).
pub fn complex_expm<T: Float>(
    n: usize,
    a: &[Complex<T>],
    t: T,
    out: &mut [Complex<T>],
    work: &mut [Complex<T>],
) -> Result<(), Error> {
    check_range("n", n, 1, MAX_SUPER)?;
    check_values("a", a, n * n)?;
    check_finite("t", t)?;
    check_room("out", out.len(), n * n)?;
    check_room("work", work.len(), 2 * n * n)?;
    expm_into(n, a, t, out, work)
}

/// `exp(t A)` into `out[..n * n]` (no input check: the slices have the lengths of the module
/// doc). Returns [`Error::NoValue`] when the norm of `t A` or an entry of the result is not
/// finite.
pub(crate) fn expm_into<T: Float>(
    n: usize,
    a: &[Complex<T>],
    t: T,
    out: &mut [Complex<T>],
    work: &mut [Complex<T>],
) -> Result<(), Error> {
    let nn = n * n;
    let (base, prod) = work.split_at_mut(nn);
    copy_scaled(nn, a, t, base);
    let norm = column_norm(n, base);
    if !norm.is_finite() {
        return Err(Error::NoValue {
            reason: "the norm of t A overflows",
        });
    }
    let s = halve_until_half(norm);
    scale_entries(nn, base, -s);
    taylor(n, base, out, prod);
    square_times(n, s, out, prod);
    if entries_finite(nn, out) {
        Ok(())
    } else {
        Err(Error::NoValue {
            reason: "the exponential overflows",
        })
    }
}

/// Taylor degree: 16 when the significand has 53 bits (`f64`), else 8 (`f32`).
fn taylor_degree<T: Float>() -> usize {
    if T::MANTISSA_DIGITS >= 53 { 16 } else { 8 }
}

/// `B = (a_ij).scale(t)` into `b[..nn]`.
fn copy_scaled<T: Float>(nn: usize, a: &[Complex<T>], t: T, b: &mut [Complex<T>]) {
    for idx in 0..nn {
        set(b, idx, get(a, idx).scale(t));
    }
}

/// Max over columns `j` of `sum_i (|re B_ij| + |im B_ij|)`, `i` ascending.
fn column_norm<T: Float>(n: usize, b: &[Complex<T>]) -> T {
    let mut v = T::ZERO;
    for j in 0..n {
        let mut sum = T::ZERO;
        for i in 0..n {
            let z = get(b, i * n + j);
            sum = sum + z.re.abs() + z.im.abs();
        }
        v = v.max(sum);
    }
    v
}

/// `s` with `v / 2^s <= 1/2`: count the halvings, do not scale the matrix here.
fn halve_until_half<T: Float>(mut v: T) -> i32 {
    let mut s = 0_i32;
    while v > T::HALF {
        v = v / T::TWO;
        s += 1;
    }
    s
}

/// Scale each entry by `2^pow` (`scale_pow2` on each part).
fn scale_entries<T: Float>(nn: usize, b: &mut [Complex<T>], pow: i32) {
    for idx in 0..nn {
        let z = get(b, idx);
        set(
            b,
            idx,
            Complex::new(z.re.scale_pow2(pow), z.im.scale_pow2(pow)),
        );
    }
}

/// `(XY)_ij = sum_k X_ik Y_kj`, `k` ascending, into `w`.
fn product<T: Float>(n: usize, x: &[Complex<T>], y: &[Complex<T>], w: &mut [Complex<T>]) {
    for i in 0..n {
        for j in 0..n {
            let mut acc = Complex::zero();
            for k in 0..n {
                acc = acc + get(x, i * n + k) * get(y, k * n + j);
            }
            set(w, i * n + j, acc);
        }
    }
}

/// `P = I`.
fn set_identity<T: Float>(n: usize, p: &mut [Complex<T>]) {
    for i in 0..n {
        for j in 0..n {
            let v = if i == j {
                Complex::one()
            } else {
                Complex::zero()
            };
            set(p, i * n + j, v);
        }
    }
}

/// `P = I + W / k`.
fn add_identity_over<T: Float>(n: usize, w: &[Complex<T>], k: usize, p: &mut [Complex<T>]) {
    let denom = T::from_usize(k);
    for i in 0..n {
        for j in 0..n {
            let term = get(w, i * n + j).div_real(denom);
            let v = if i == j { Complex::one() + term } else { term };
            set(p, i * n + j, v);
        }
    }
}

/// Copy `nn` entries.
fn copy_block<T: Float>(nn: usize, src: &[Complex<T>], dst: &mut [Complex<T>]) {
    for idx in 0..nn {
        set(dst, idx, get(src, idx));
    }
}

/// Horner form of the Taylor polynomial of `taylor_degree`, into `p`.
fn taylor<T: Float>(n: usize, b: &[Complex<T>], p: &mut [Complex<T>], w: &mut [Complex<T>]) {
    set_identity(n, p);
    for k in (1..=taylor_degree::<T>()).rev() {
        product(n, b, p, w);
        add_identity_over(n, w, k, p);
    }
}

/// `s` squarings: `W = P P`, then `P = W`.
fn square_times<T: Float>(n: usize, mut s: i32, p: &mut [Complex<T>], w: &mut [Complex<T>]) {
    while s > 0 {
        product(n, p, p, w);
        copy_block(n * n, w, p);
        s -= 1;
    }
}

/// True when every one of the `nn` entries is finite.
fn entries_finite<T: Float>(nn: usize, p: &[Complex<T>]) -> bool {
    for idx in 0..nn {
        if !get(p, idx).is_finite() {
            return false;
        }
    }
    true
}

#[rustfmt::skip]
#[path = "generated/expm.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod tests {
    use super::{halve_until_half, set_identity};
    use crate::complex::Complex;
    use crate::matrix::get;

    #[test]
    fn halving_count_at_the_limit() {
        assert_eq!(halve_until_half(0.0_f64), 0);
        assert_eq!(halve_until_half(0.5_f64), 0);
        assert_eq!(halve_until_half(0.500_000_1_f64), 1);
        assert_eq!(halve_until_half(1.0_f64), 1);
        assert_eq!(halve_until_half(2.0_f64), 2);
    }

    #[test]
    fn identity_overwrites_every_entry() {
        let junk = Complex::new(7.0_f64, -3.0);
        let mut p = [junk; 9];
        set_identity(3, &mut p);
        for i in 0..3 {
            for j in 0..3 {
                let z = get(&p, i * 3 + j);
                let want = if i == j { 1.0_f64 } else { 0.0 };
                assert_eq!(z.re.to_bits(), want.to_bits());
                assert_eq!(z.im.to_bits(), 0.0_f64.to_bits());
            }
        }
    }
}
