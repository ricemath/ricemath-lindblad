//! Exact time evolution by the exponential of the Liouvillian: the propagator `exp(S t)` and
//! `rho(t)`.
//!
//! Status: implemented.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn propagator<T: Float>(model: &Model<'_, T>, t: T, out: &mut [Complex<T>], work: &mut [Complex<T>]) -> Result<(), Error>
//! pub fn evolve_exact<T: Float>(model: &Model<'_, T>, rho0: &[Complex<T>], t: T, out: &mut [Complex<T>], work: &mut [Complex<T>]) -> Result<(), Error>
//! ```
//!
//! Convention: `propagator` writes `exp(S t)` (`n x n`, `n = d^2`, row-major, the row-major
//! vectorization of `crate::generator`); `evolve_exact` writes `rho(t)` with
//! `vec(rho(t)) = exp(S t) vec(rho0)`. `t` may be negative (a backward propagator).
//!
//! Inputs, checked first in the order of the arguments (helpers of `crate::error`): `rho0`
//! with `d * d` finite entries (`"rho0"`); `t` finite (`check_finite`, `"t"`); `out` at least
//! `d^4` entries (`d * d` for `evolve_exact`; `"out"`); `work` at least `3 d^4` entries
//! (`4 d^4` for `evolve_exact`; `"work"`). `NoValue` from `expm_into` when the norm of `S t`
//! overflows.
//!
//! Method (the tolerance factors of the fixture rows were measured for it,
//! `tools/oracle/mirror.py`; use `crate::matrix::{get, set}`, not indexing). `N = d^4`.
//!
//! ```text
//! propagator:   S = crate::generator::liouvillian_into(model, work[..N], out[..d*d] as its work)
//!               crate::expm::expm_into(d*d, S, t, out[..N], work[N..3N])
//! evolve_exact: P = propagator into work[..N] (work[N..4N] as its work);
//!               out_ij = sum_c P[(i d + j) n + c] rho0_c   (c = k d + l ascending)
//! ```

use crate::complex::Complex;
use crate::error::{Error, check_finite, check_room, check_values};
use crate::float::Float;
use crate::matrix::{get, set};
use crate::model::Model;

/// Builds the matrix that advances a constant model through time.
/// Use it to reuse the same time interval for several states.
///
/// Writes `exp(S t)` for the model's Liouvillian `S`, in row-major order with `n = d^2`.
///
/// # Usage
///
/// Time must be finite; negative time is accepted. `out` needs at least `d^4` entries
/// and `work` at least `3 d^4`. Only the first `d^4` output entries are written.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for invalid `t`, `out`, or `work`, checked in that
/// order. Returns [`Error::NoValue`] if the norm of `S t` or the exponential overflows.
///
/// # Examples
/// ```
/// use ricemath_lindblad::{Complex, Model};
/// let h = [Complex::zero(); 4];
/// let model = Model::new(2, &h, &[], &[]).unwrap();
/// let mut out = [Complex::zero(); 16];
/// let mut work = [Complex::zero(); 48];
/// ricemath_lindblad::propagate::propagator(&model, 0.0_f64, &mut out, &mut work).unwrap();
/// // At zero time the propagator is the identity, exactly.
/// assert_eq!(out[0].re.to_bits(), 1.0_f64.to_bits());
/// assert_eq!(out[1].re.to_bits(), 0.0_f64.to_bits());
/// ```
///
/// # See also
/// [`evolve_exact`], [`crate::liouvillian`], [`crate::complex_expm`].
///
/// Use [`evolve_exact`] to advance a single state directly.
/// Reading: [Wikipedia: Matrix exponential](https://en.wikipedia.org/wiki/Matrix_exponential).
///
/// # Notes
/// Units: `t` is in the inverse unit of `H` and the rates (`hbar = 1`); the entries are
/// dimensionless. f32: the same algorithm in single precision.
/// Provenance: no text was read for this item; it is the formula above, with no citation.
///
/// # References
///
/// - Breuer, H.-P. and Petruccione, F. (2002), The Theory of Open Quantum Systems, Oxford University Press. Role: see-also. Locator: missing. Read: none.
///
/// Method: `docs/methods/propagate.md#propagator`.
/// Status: complete.
pub fn propagator<T: Float>(
    model: &Model<'_, T>,
    t: T,
    out: &mut [Complex<T>],
    work: &mut [Complex<T>],
) -> Result<(), Error> {
    let n = model.dim() * model.dim();
    let size = n * n;
    check_finite("t", t)?;
    check_room("out", out.len(), size)?;
    check_room("work", work.len(), 3 * size)?;
    let (s, scratch) = work.split_at_mut(size);
    let (out, _) = out.split_at_mut(size);
    let (generator_work, _) = out.split_at_mut(n);
    crate::generator::liouvillian_into(model, s, generator_work);
    crate::expm::expm_into(n, s, t, out, scratch)
}

/// Advances a density matrix with a matrix exponential.
/// Use it to solve a constant model without choosing time steps.
///
/// Writes `rho(t)` with `vec(rho(t)) = exp(S t) vec(rho0)`, using row-major vectorization.
///
/// # Usage
///
/// `rho0` must have exactly `d^2` finite entries; it need not be Hermitian or normalized.
/// Time must be finite and may be negative. `out` needs at least `d^2` entries and
/// `work` at least `4 d^4`. Only the first `d^2` output entries are written.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for invalid `rho0`, `t`, `out`, or `work`, checked
/// in that order. Returns [`Error::NoValue`] if the propagator calculation overflows.
///
/// # Examples
/// ```
/// use ricemath_lindblad::{Complex, Model};
/// let h = [Complex::zero()];
/// let model = Model::new(1, &h, &[], &[]).unwrap();
/// let rho = [Complex::one()];
/// let mut out = [Complex::zero()];
/// let mut work = [Complex::zero(); 4];
/// ricemath_lindblad::propagate::evolve_exact(
///     &model, &rho, 1.0_f64, &mut out, &mut work,
/// ).unwrap();
/// // The one-dimensional state is stationary, exactly.
/// assert_eq!(out[0].re.to_bits(), 1.0_f64.to_bits());
/// assert_eq!(out[0].im.to_bits(), 0.0_f64.to_bits());
/// ```
///
/// # See also
/// [`propagator`], [`crate::evolve_rk4`], [`crate::evolve_adaptive`].
///
/// Use [`propagator`] to retain the advance matrix for reuse.
/// Reading: [Wikipedia: Matrix exponential](https://en.wikipedia.org/wiki/Matrix_exponential).
///
/// # Notes
/// Units: `t` is in the inverse unit of `H` and the rates (`hbar = 1`); `out` has the unit
/// of `rho0`. f32: the same algorithm in single precision.
/// Provenance: no text was read for this item; it is the formula above, with no citation.
///
/// # References
///
/// - Breuer, H.-P. and Petruccione, F. (2002), The Theory of Open Quantum Systems, Oxford University Press. Role: see-also. Locator: missing. Read: none.
///
/// Method: `docs/methods/propagate.md#evolve_exact`.
/// Status: complete.
pub fn evolve_exact<T: Float>(
    model: &Model<'_, T>,
    rho0: &[Complex<T>],
    t: T,
    out: &mut [Complex<T>],
    work: &mut [Complex<T>],
) -> Result<(), Error> {
    let n = model.dim() * model.dim();
    let size = n * n;
    check_values("rho0", rho0, n)?;
    check_finite("t", t)?;
    check_room("out", out.len(), n)?;
    check_room("work", work.len(), 4 * size)?;
    let (p, scratch) = work.split_at_mut(size);
    propagator(model, t, p, scratch)?;
    for r in 0..n {
        let mut sum = Complex::zero();
        for c in 0..n {
            sum = sum + get(p, r * n + c) * get(rho0, c);
        }
        set(out, r, sum);
    }
    crate::generator::check_result(n, out)
}

/// Relates two measurement matrices at a chosen time delay.
/// Use it to compute an ordered correlation for one delay.
///
/// Evaluates `Tr(A exp(S tau) vec(B rho))` by quantum regression.
/// # Usage
/// `a`, `b`, `rho`: `d^2` finite entries; `tau`: finite, nonnegative; `work`: `4 d^4 + 2 d^2` entries.
/// # Errors
/// [`Error::InvalidInput`] for `a`, `b`, `rho`, `tau`, `work`, in order; [`Error::NoValue`] from the propagator.
/// # Examples
/// See [`correlation_series`] for workspace setup.
/// ```
/// use ricemath_lindblad::{Complex, Model, propagate::two_time_correlation};
/// let one = [Complex::one()];
/// let m = Model::new(1, &one, &[], &[]).unwrap();
/// let c = two_time_correlation(&m, &one, &one, &one, 0.5_f64, &mut [Complex::zero(); 6]).unwrap();
/// assert!((c.re - 1.0).abs() < 1e-12 && c.im.abs() < 1e-12);
/// ```
/// # See also
/// [`propagator`], [`correlation_series`].
///
/// Use [`correlation_series`] to sample several equally spaced delays.
/// Reading: [Wikipedia: Correlation function (statistical mechanics)](https://en.wikipedia.org/wiki/Correlation_function_(statistical_mechanics)).
///
/// # Notes
/// Units: `tau` is in the inverse unit of `H` and the rates (`hbar = 1`); the result has
/// the unit of `a` times `b`. f32: the same algorithm in single precision.
/// Provenance: no text was read for this item; the quantum regression formula above is
/// written from its plain definition, with no citation.
///
/// # References
///
/// - Breuer, H.-P. and Petruccione, F. (2002), The Theory of Open Quantum Systems, Oxford University Press. Role: formula. Locator: missing. Read: none.
///
/// Method: `docs/methods/propagate.md#two_time_correlation`.
/// Status: open: published rule (quantum regression); Breuer and Petruccione was not read (read: none).
pub fn two_time_correlation<T: Float>(
    model: &Model<'_, T>,
    a: &[Complex<T>],
    b: &[Complex<T>],
    rho: &[Complex<T>],
    tau: T,
    work: &mut [Complex<T>],
) -> Result<Complex<T>, Error> {
    correlation_check(model, a, b, rho, "tau", tau)?;
    let mut out = [Complex::zero(); 2];
    correlation_series(model, a, b, rho, tau, &mut out, work)?;
    Ok(get(&out, 1))
}

/// Computes ordered measurement correlations at equally spaced delays.
/// Use it to build a correlation curve while reusing a propagator.
///
/// Writes correlations at delays `m dtau`, starting at zero, reusing one propagator.
/// # Usage
/// `a`, `b`, `rho`: exactly `d^2` finite entries; `dtau`: finite, nonnegative.
/// `out.len()` is the positive sample count; `work` needs `4 d^4 + 2 d^2` entries.
/// # Errors
/// [`Error::InvalidInput`] for `a`, `b`, `rho`, `dtau`, `out`, `work`, in order; [`Error::NoValue`] from the propagator.
/// # Examples
/// ```
/// use ricemath_lindblad::{Complex, Model, propagate::correlation_series};
/// let one = [Complex::one()];
/// let m = Model::new(1, &one, &[], &[]).unwrap();
/// correlation_series(&m, &one, &one, &one, 0.5_f64,
///     &mut [Complex::zero(); 2], &mut [Complex::zero(); 6]).unwrap();
/// ```
/// # See also
/// [`two_time_correlation`], [`propagator`].
///
/// Use [`two_time_correlation`] to evaluate a single delay.
/// Reading: [Wikipedia: Correlation function (statistical mechanics)](https://en.wikipedia.org/wiki/Correlation_function_(statistical_mechanics)).
///
/// # Notes
/// Units: `dtau` is in the inverse unit of `H` and the rates (`hbar = 1`); each value has
/// the unit of `a` times `b`. f32: the same algorithm in single precision.
/// Provenance: no text was read for this item; it is the formula above, with no citation.
///
/// # References
///
/// Same calculation as `two_time_correlation`.
/// Status: open: same as `two_time_correlation`, which is open.
pub fn correlation_series<T: Float>(
    model: &Model<'_, T>,
    a: &[Complex<T>],
    b: &[Complex<T>],
    rho: &[Complex<T>],
    dtau: T,
    out: &mut [Complex<T>],
    work: &mut [Complex<T>],
) -> Result<(), Error> {
    correlation_check(model, a, b, rho, "dtau", dtau)?;
    let n = model.dim() * model.dim();
    check_room("out", out.len(), 1)?;
    check_room("work", work.len(), 4 * n * n + 2 * n)?;
    let (p, scratch) = work.split_at_mut(n * n);
    let (scratch, vectors) = scratch.split_at_mut(3 * n * n);
    let (vectors, _) = vectors.split_at_mut(2 * n);
    let (mut x, mut y) = vectors.split_at_mut(n);
    propagator(model, dtau, p, scratch)?;
    product(model.dim(), b, rho, x);
    for value in out {
        *value = correlation_trace(model.dim(), a, x);
        crate::generator::check_result(1, core::slice::from_ref(value))?;
        product(n, p, x, y);
        core::mem::swap(&mut x, &mut y);
    }
    Ok(())
}
fn correlation_check<T: Float>(
    model: &Model<'_, T>,
    a: &[Complex<T>],
    b: &[Complex<T>],
    rho: &[Complex<T>],
    name: &'static str,
    time: T,
) -> Result<(), Error> {
    let n = model.dim() * model.dim();
    check_values("a", a, n)?;
    check_values("b", b, n)?;
    check_values("rho", rho, n)?;
    crate::error::check_nonneg(name, time)
}
fn product<T: Float>(d: usize, a: &[Complex<T>], b: &[Complex<T>], out: &mut [Complex<T>]) {
    let cols = b.len() / d;
    for (r, value) in out.iter_mut().take(d * cols).enumerate() {
        *value = (0..d).fold(Complex::zero(), |sum, k| {
            sum + get(a, r / cols * d + k) * get(b, k * cols + r % cols)
        });
    }
}
fn correlation_trace<T: Float>(d: usize, a: &[Complex<T>], x: &[Complex<T>]) -> Complex<T> {
    (0..d * d).fold(Complex::zero(), |sum, k| {
        sum + get(a, k) * get(x, k % d * d + k / d)
    })
}

#[rustfmt::skip]
#[path = "generated/propagate.rs"]
mod forms;
pub use forms::*;
