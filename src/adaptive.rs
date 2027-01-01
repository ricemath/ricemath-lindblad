//! Time evolution of a density matrix by the embedded Runge-Kutta pair 5(4) of Dormand and
//! Prince with step-size control.
//!
//! Status: implemented.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn evolve_adaptive<T: Float>(model: &Model<'_, T>, rho0: &[Complex<T>], t: T, tol: T, out: &mut [Complex<T>], work: &mut [Complex<T>]) -> Result<usize, Error>
//! ```
//!
//! Convention: `out` gets the approximation of `rho(t)`; the value is the number of accepted
//! steps. The fixture oracle is the exact `rho(t) = exp(S t) vec(rho0)` (mpmath at 60 digits);
//! the tolerance factor of a row was measured with the float mirror of this method, so a
//! correct implementation meets it and a method of lower order or a looser control does not.
//!
//! Inputs, checked first in the order of the arguments (helpers of `crate::error`): `rho0`
//! with `d * d` finite entries (`"rho0"`); `t` finite and not negative (`check_nonneg`, `"t"`);
//! `tol` finite with `64 eps <= tol <= 1/16` (`"tol"`); `out` at least `d * d` and `work` at
//! least `12 d * d` entries (`"out"`, `"work"`).
//!
//! Method (the tolerance factors of the fixture rows were measured for it,
//! `tools/oracle/mirror.py`; use `crate::matrix::{get, set}`, not indexing). `f(y)` is
//! `crate::generator::rhs_into`. The tableau (Dormand and Prince 1980), each coefficient as
//! `T::from_f64(p / q)` of the fraction:
//!
//! ```text
//! a2 = [1/5]
//! a3 = [3/40, 9/40]
//! a4 = [44/45, -56/15, 32/9]
//! a5 = [19372/6561, -25360/2187, 64448/6561, -212/729]
//! a6 = [9017/3168, -355/33, 46732/5247, 49/176, -5103/18656]
//! b  = [35/384, 0, 500/1113, 125/192, -2187/6784, 11/84]          (order 5; also a7)
//! e  = [71/57600, 0, -71/16695, 71/1920, -17253/339200, 22/525, -1/40]
//!      (e = b - b*, with b* the order-4 weights; e_7 multiplies k7 = f(y5))
//! ```
//!
//! ```text
//! y = rho0; if t == 0: return 0
//! h = t / 64; tau = 0; accepted = 0; attempts = 0
//! while tau < t:
//!   if attempts == 100_000: NoValue ("the step limit was reached")
//!   last = h >= t - tau; if last: h = t - tau
//!   k1 = f(y); k_s = f(y + h sum_{j<s} a_sj k_j) for s = 2..6 (the sum j ascending)
//!   y5 = y + h sum_j b_j k_j;  k7 = f(y5);  err_ij = h sum_{j=1..7} e_j (k_j)_ij
//!   sc = tol max(1, max_ij |y_ij|)   (|.| = abs by hypot)
//!   r = max_ij |err_ij| / sc
//!   if r <= 1: y = y5; tau = if last { t } else { tau + h }; accepted += 1
//!   fac = 5 when r == 0, else min(5, max(1/5, (9/10) r.powf(-1/5)))
//!   h = h fac; attempts += 1
//! return accepted
//! ```
//!
//! Work layout (`dd = d * d`): `k1..k7` in `work[..7dd]`, the stage `work[7dd..8dd]`, `y5`
//! `work[8dd..9dd]`, `err` `work[9dd..10dd]`, the work of `rhs_into` `work[10dd..12dd]`; `y` is
//! `out`. A stiff row (a rate of 2^10) needs many steps: it stays below the step limit.

use crate::complex::Complex;
use crate::error::{Error, check_nonneg, check_room, check_values, invalid};
use crate::float::Float;
use crate::generator::rhs_into;
use crate::matrix::{get, set};
use crate::model::Model;

/// Advances a density matrix while adjusting the time step.
/// Use it to control estimated local error for a constant model.
///
/// Approximates `rho(t) = exp(S t) vec(rho0)` with the Dormand–Prince 5(4) pair.
/// Returns the number of accepted steps, with local error bounded by
/// `tol max(1, max |rho_ij|)` as described in the module documentation.
///
/// # Usage
///
/// Use for density-matrix evolution with automatic step sizes; use [`crate::evolve_exact`]
/// for matrix-exponential evolution, or [`crate::evolve_rk4`] for a fixed step count.
/// For a checked model of dimension `d`, `rho0` has exactly `d*d` finite row-major entries.
/// Time `t` is finite and nonnegative, in inverse Hamiltonian/rate units (`hbar = 1`).
/// `tol` is finite in `64 eps..=1/16`; use `f64` when the `f32` lower bound is too coarse.
/// `out` needs `d*d` entries and `work` needs `12*d*d`; only required prefixes are written.
/// `tol` controls local error, not a guaranteed final error. At `t = 0`, no steps are taken.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `rho0` of the wrong length or with non-finite entries,
/// `t` non-finite or negative, `tol` non-finite or outside `64 eps..=1/16`, or
/// `out` / `work` shorter than `d*d` / `12*d*d`. Checks follow argument order.
/// [`Error::NoValue`] after 100,000 attempted steps.
///
/// # Examples
///
/// ```
/// use ricemath_lindblad::{Complex, Model, evolve_adaptive};
/// let z = Complex::<f64>::zero();
/// let h = [z; 4];
/// let model = Model::new(2, &h, &[], &[]).unwrap();
/// let excited = [z, z, z, Complex::one()];
/// let (mut out, mut work) = ([z; 4], [z; 48]);
/// evolve_adaptive(&model, &excited, 1.0, 1e-6, &mut out, &mut work).unwrap();
/// assert_eq!(out[3].re.to_bits(), 1.0_f64.to_bits());
/// ```
///
/// # See also
///
/// [`crate::evolve_exact`] uses the exponential; [`crate::evolve_rk4`] uses fixed steps.
/// [`crate::lindblad_rhs`] evaluates the derivative without evolving the state.
///
/// Use [`crate::evolve_exact`] to compare against matrix-exponential evolution.
/// Reading: [Wikipedia: Dormand–Prince method](https://en.wikipedia.org/wiki/Dormand%E2%80%93Prince_method).
///
/// # Notes
/// Provenance: no text was read for this item; it is written from the stated step rule, with no citation.
///
/// # References
///
/// - Dormand, J. R. and Prince, P. J. (1980), A family of embedded Runge-Kutta formulae, Journal of Computational and Applied Mathematics 6 (1), 19-26, doi 10.1016/0771-050x(80)90013-3. Role: algorithm. Locator: missing. Read: none.
/// - Hairer, E. and others (1993), Solving Ordinary Differential Equations I: Nonstiff Problems, Springer. Role: see-also. Locator: missing. Read: none.
///
/// Method: `docs/methods/adaptive.md#evolve_adaptive`.
/// Status: open: algorithm; the Dormand-Prince paper and the book were not read (read: none).
pub fn evolve_adaptive<T: Float>(
    model: &Model<'_, T>,
    rho0: &[Complex<T>],
    t: T,
    tol: T,
    out: &mut [Complex<T>],
    work: &mut [Complex<T>],
) -> Result<usize, Error> {
    let dd = model.dim() * model.dim();
    check_values("rho0", rho0, dd)?;
    check_nonneg("t", t)?;
    if !tol.is_finite() || tol < T::from_f64(64.0) * T::EPSILON || tol > T::from_f64(1.0 / 16.0) {
        return Err(invalid("tol", "must be finite and in [64 eps, 1/16]"));
    }
    check_room("out", out.len(), dd)?;
    check_room("work", work.len(), 12 * dd)?;
    let (y, _) = out.split_at_mut(dd);
    y.copy_from_slice(rho0);
    let mut h = t / T::from_f64(64.0);
    let mut tau = T::ZERO;
    let mut accepted = 0;
    let mut attempts = 0;
    while tau < t {
        if attempts == 100_000 {
            return Err(Error::NoValue {
                reason: "the step limit was reached",
            });
        }
        if tau + h <= tau {
            return Err(Error::NoValue {
                reason: "the step limit was reached",
            });
        }
        let last = h >= t - tau;
        if last {
            h = t - tau;
        }
        let error = trial_step(model, y, h, work);
        let sc = tol * y.iter().fold(T::ONE, |m, z| m.max(z.abs()));
        let r = error / sc;
        if r <= T::ONE {
            for i in 0..dd {
                set(y, i, get(work, 8 * dd + i));
            }
            crate::generator::check_result(dd, y)?;
            tau = if last { t } else { tau + h };
            accepted += 1;
        }
        let fac = if r <= T::ZERO {
            T::from_f64(5.0)
        } else {
            (T::from_f64(9.0 / 10.0) * r.powf(T::from_f64(-1.0 / 5.0)))
                .max(T::from_f64(1.0 / 5.0))
                .min(T::from_f64(5.0))
        };
        h = h * fac;
        attempts += 1;
    }
    Ok(accepted)
}

/// Computes a trial state and its unscaled maximum error in the documented workspace.
fn trial_step<T: Float>(
    model: &Model<'_, T>,
    y: &[Complex<T>],
    h: T,
    work: &mut [Complex<T>],
) -> T {
    let dd = y.len();
    let (ks, rest) = work.split_at_mut(7 * dd);
    let (stage, rest) = rest.split_at_mut(dd);
    let (y5, rest) = rest.split_at_mut(dd);
    let (err, rest) = rest.split_at_mut(dd);
    let (rhs_work, _) = rest.split_at_mut(2 * dd);
    let (k1, _) = ks.split_at_mut(dd);
    rhs_into(model, y, k1, rhs_work);
    let tableau: [&[T]; 6] = [
        &[T::from_f64(1.0 / 5.0)],
        &[T::from_f64(3.0 / 40.0), T::from_f64(9.0 / 40.0)],
        &[
            T::from_f64(44.0 / 45.0),
            T::from_f64(-56.0 / 15.0),
            T::from_f64(32.0 / 9.0),
        ],
        &[
            T::from_f64(19372.0 / 6561.0),
            T::from_f64(-25360.0 / 2187.0),
            T::from_f64(64448.0 / 6561.0),
            T::from_f64(-212.0 / 729.0),
        ],
        &[
            T::from_f64(9017.0 / 3168.0),
            T::from_f64(-355.0 / 33.0),
            T::from_f64(46732.0 / 5247.0),
            T::from_f64(49.0 / 176.0),
            T::from_f64(-5103.0 / 18656.0),
        ],
        &[
            T::from_f64(35.0 / 384.0),
            T::ZERO,
            T::from_f64(500.0 / 1113.0),
            T::from_f64(125.0 / 192.0),
            T::from_f64(-2187.0 / 6784.0),
            T::from_f64(11.0 / 84.0),
        ],
    ];
    for (s, coefficients) in tableau.iter().enumerate() {
        let (previous, next) = ks.split_at_mut((s + 1) * dd);
        for i in 0..dd {
            let mut sum = Complex::zero();
            for (j, &a) in coefficients.iter().enumerate() {
                sum = sum + get(previous, j * dd + i).scale(a);
            }
            set(stage, i, get(y, i) + sum.scale(h));
        }
        let (next, _) = next.split_at_mut(dd);
        rhs_into(model, stage, next, rhs_work);
    }
    y5.copy_from_slice(stage);
    let weights = [
        T::from_f64(71.0 / 57600.0),
        T::ZERO,
        T::from_f64(-71.0 / 16695.0),
        T::from_f64(71.0 / 1920.0),
        T::from_f64(-17253.0 / 339_200.0),
        T::from_f64(22.0 / 525.0),
        T::from_f64(-1.0 / 40.0),
    ];
    let mut norm = T::ZERO;
    for i in 0..dd {
        let mut sum = Complex::zero();
        for (j, &e) in weights.iter().enumerate() {
            sum = sum + get(ks, j * dd + i).scale(e);
        }
        let value = sum.scale(h);
        set(err, i, value);
        norm = norm.max(value.abs());
    }
    norm
}

#[rustfmt::skip]
#[path = "generated/adaptive.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod mutant_tests {
    use super::*;

    // Given scalar exponential decay, when a trial is halved, then its error has order five.
    #[test]
    fn trial_error_and_solution_orders() {
        let z = Complex::<f64>::zero();
        let h = [z; 4];
        let lower = [z, Complex::one(), z, z];
        let model = Model::new(2, &h, &lower, &[1.0]).unwrap();
        let y = [z, z, z, Complex::one()];
        let mut work = [z; 48];
        let e1 = trial_step(&model, &y, 1.0, &mut work);
        // For y'=-y, the fifth-order stability polynomial at -1 is 221/600.
        assert!((get(&work, 35).re - 221.0 / 600.0).abs() < 1e-14);
        // The signed fifth-minus-fourth scalar error at -1 is 47/40000.
        assert!((get(&work, 39).re - 47.0 / 40000.0).abs() < 1e-14);
        let e2 = trial_step(&model, &y, 0.5, &mut work);
        assert!(e1 > 0.0001 && e1 < 0.002);
        assert!(e1 / e2 > 32.0 && e1 / e2 < 45.0);
    }
}
