//! Time evolution of a density matrix by the classical Runge-Kutta method of order 4 with
//! equal steps.
//!
//! Status: implemented.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn evolve_rk4<T: Float>(model: &Model<'_, T>, rho0: &[Complex<T>], t: T, steps: usize, out: &mut [Complex<T>], work: &mut [Complex<T>]) -> Result<(), Error>
//! ```
//!
//! Convention: the result is the RK4 approximation of `rho(t)` after `steps` equal steps of
//! `h = t / steps` (not the exact `rho(t)`): the fixture oracle evaluates the same RK4 steps
//! at 60 digits, so the tolerance covers only rounding. `rho0` may be any complex matrix; `t`
//! may be negative.
//!
//! Inputs, checked first in the order of the arguments (helpers of `crate::error`): `rho0`
//! with `d * d` finite entries (`check_values`, `"rho0"`); `t` finite (`check_finite`, `"t"`);
//! `steps` in `1..=1_048_576` (`check_range`, `"steps"`); `out` at least `d * d` and `work` at
//! least `5 d * d` entries (`check_room`, `"out"`, `"work"`).
//!
//! Method (the tolerance factors of the fixture rows were measured for it,
//! `tools/oracle/mirror.py`; use `crate::matrix::{get, set}`, not indexing). `f(y)` is
//! `crate::generator::rhs_into(model, y, k, rhs_work)`. Work layout: `acc = work[..dd]`,
//! `k = work[dd..2dd]`, `s = work[2dd..3dd]`, `rhs_work = work[3dd..5dd]` (`dd = d * d`); `y`
//! is `out`.
//!
//! ```text
//! h = t / T::from_usize(steps); h2 = h * 1/2; h6 = h / 6
//! y = rho0
//! repeat steps times:
//!   k = f(y);  acc = k;              s = y + k.scale(h2)
//!   k = f(s);  acc = acc + (k + k);  s = y + k.scale(h2)
//!   k = f(s);  acc = acc + (k + k);  s = y + k.scale(h)
//!   k = f(s);  acc = acc + k
//!   y = y + acc.scale(h6)
//! ```

use crate::complex::Complex;
use crate::error::{Error, check_finite, check_hermitian, check_range, check_room, check_values};
use crate::float::Float;
use crate::generator::rhs_into;
use crate::matrix::{get, herm_at, set};
use crate::model::Model;

/// Advances a density matrix with fixed time steps.
/// Use it to choose the step count for a constant model.
///
/// Evolves `rho0` through `steps` equal classical RK4 steps of `d rho / dt = L(rho)`.
///
/// # Usage
///
/// Use for a fixed computational budget; use [`crate::evolve_adaptive`] to control error.
/// For a checked [`Model`] with dimension `d`, `rho0` has exactly `d*d` finite
/// row-major entries. Finite `t` uses the inverse unit of the model's Hamiltonian
/// and rates (`hbar = 1`); negative time is allowed. Set `steps` in `1..=1_048_576`.
/// `out` needs `d*d` entries and scratch `work` needs `5*d*d`; extra entries are untouched.
/// The step is `t / steps`: too few steps can be inaccurate or unstable.
/// At zero time the input is copied exactly; `steps = 0` is still invalid.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `rho0` of wrong length or with nonfinite entries,
/// nonfinite `t`, `steps` outside `1..=1_048_576`, `out` shorter than `d*d`,
/// or `work` shorter than `5*d*d`, checked in argument order before writing.
///
/// # Examples
///
/// ```
/// use ricemath_lindblad::{evolve_rk4, Complex, Model};
/// let z = Complex::<f64>::zero();
/// let h = [z; 4];
/// let model = Model::new(2, &h, &[], &[]).unwrap();
/// let rho = [Complex::one(), z, z, z];
/// let (mut out, mut work) = ([z; 4], [z; 20]);
/// evolve_rk4(&model, &rho, 1.0, 4, &mut out, &mut work).unwrap();
/// // With a zero generator the ground-state population stays exactly one.
/// assert_eq!(out[0].re.to_bits(), 1.0_f64.to_bits());
/// ```
///
/// # See also
///
/// - [`crate::evolve_adaptive`]: choose step sizes from an error tolerance.
/// - [`crate::evolve_exact`]: propagate with the matrix exponential.
/// - [`crate::lindblad_rhs`]: evaluate the derivative used by each stage.
///
/// Use [`crate::evolve_adaptive`] to choose step sizes from an error estimate instead.
/// Reading: [Wikipedia: Runge–Kutta methods](https://en.wikipedia.org/wiki/Runge%E2%80%93Kutta_methods).
///
/// # Notes
/// f32: the same steps in single precision; errors scale with the f32 epsilon.
/// Provenance: no text was read for this item; it is written from the stated step rule, with no citation.
///
/// # References
///
/// - Butcher, J. C. (2016), Numerical Methods for Ordinary Differential Equations, Wiley. Role: algorithm. Locator: missing. Read: none.
/// - Breuer, H.-P. and Petruccione, F. (2002), The Theory of Open Quantum Systems, Oxford University Press. Role: see-also. Locator: missing. Read: none.
///
/// Method: `docs/methods/rk4.md#evolve_rk4`.
/// Status: open: algorithm (classical Runge-Kutta 4); the books were not read (read: none).
pub fn evolve_rk4<T: Float>(
    model: &Model<'_, T>,
    rho0: &[Complex<T>],
    t: T,
    steps: usize,
    out: &mut [Complex<T>],
    work: &mut [Complex<T>],
) -> Result<(), Error> {
    evolve_with(model, rho0, t, steps, out, work, |_, y, k, w| {
        rhs_into(model, y, k, w);
    })
}

/// Advances a density matrix with a sinusoidal energy drive.
/// Use it to follow a model whose extra drive varies in time.
///
/// Evolves with `H(s) = H + cos(omega*s) H1` using classical RK4.
///
/// # Usage
///
/// `h1` has `d*d` finite Hermitian entries (C7), in inverse time units.
/// Finite `omega` has inverse time units; negative frequencies and times are allowed.
/// Other arguments follow [`evolve_rk4`], including `5*d*d` scratch entries.
/// Stage times: `n*h`, `n*h+h/2`, `n*h+h/2`, `n*h+h`, with `h = t/steps`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for invalid arguments, checked in signature order before writing.
///
/// # Examples
///
/// ```
/// use ricemath_lindblad::{Complex, Model, rk4::evolve_rk4_driven};
/// let h = [Complex::real(0.0_f64)];
/// let model = Model::new(1, &h, &[], &[]).unwrap();
/// let (mut out, mut work) = ([Complex::zero(); 1], [Complex::zero(); 5]);
/// evolve_rk4_driven(&model, &h, 1.0, &h, 2.0, 128, &mut out, &mut work).unwrap();
/// ```
///
/// # See also
///
/// [`evolve_rk4`] evolves an autonomous Hamiltonian.
///
/// Use [`evolve_rk4`] to advance a constant model.
/// Reading: [Wikipedia: Runge–Kutta methods](https://en.wikipedia.org/wiki/Runge%E2%80%93Kutta_methods).
///
/// # Notes
/// f32: the same steps in single precision; errors scale with the f32 epsilon.
/// Provenance: no text was read for this item; it is written from the stated step rule, with no citation.
///
/// # References
///
/// - Butcher, J. C. (2016), Numerical Methods for Ordinary Differential Equations, Wiley. Role: algorithm. Locator: missing. Read: none.
///
/// Method: `docs/methods/rk4.md#evolve_rk4_driven`.
/// Status: open: algorithm (classical Runge-Kutta 4 with a driven term); the book was not read (read: none).
pub fn evolve_rk4_driven<T: Float>(
    model: &Model<'_, T>,
    h1: &[Complex<T>],
    omega: T,
    rho0: &[Complex<T>],
    t: T,
    steps: usize,
    out: &mut [Complex<T>],
    work: &mut [Complex<T>],
) -> Result<(), Error> {
    let d = model.dim();
    check_hermitian("h1", d, h1)?;
    check_finite("omega", omega)?;
    evolve_with(model, rho0, t, steps, out, work, |time, y, k, w| {
        rhs_into(model, y, k, w);
        let c = (omega * time).cos();
        for i in 0..d {
            for j in 0..d {
                let (mut left, mut right) = (Complex::zero(), Complex::zero());
                for l in 0..d {
                    left = left + herm_at(h1, d, i, l) * get(y, l * d + j);
                    right = right + get(y, i * d + l) * herm_at(h1, d, l, j);
                }
                let pos = i * d + j;
                set(k, pos, get(k, pos) + (left - right).mul_neg_i().scale(c));
            }
        }
    })
}

fn evolve_with<T: Float>(
    model: &Model<'_, T>,
    rho0: &[Complex<T>],
    t: T,
    steps: usize,
    out: &mut [Complex<T>],
    work: &mut [Complex<T>],
    rhs: impl Fn(T, &[Complex<T>], &mut [Complex<T>], &mut [Complex<T>]),
) -> Result<(), Error> {
    let dd = model.dim() * model.dim();
    check_values("rho0", rho0, dd)?;
    check_finite("t", t)?;
    check_range("steps", steps, 1, 1_048_576)?;
    check_room("out", out.len(), dd)?;
    check_room("work", work.len(), 5 * dd)?;
    let (y, _) = out.split_at_mut(dd);
    y.copy_from_slice(rho0);
    if t.abs() <= T::ZERO {
        return Ok(());
    }
    let (acc, rest) = work.split_at_mut(dd);
    let (k, rest) = rest.split_at_mut(dd);
    let (s, rest) = rest.split_at_mut(dd);
    let (rhs_work, _) = rest.split_at_mut(2 * dd);
    let h = t / T::from_usize(steps);
    let h2 = h * T::HALF;
    let h6 = h / T::from_usize(6);
    for n in 0..steps {
        let time = T::from_usize(n) * h;
        rhs(time, y, k, rhs_work);
        acc.copy_from_slice(k);
        for i in 0..dd {
            set(s, i, get(y, i) + get(k, i).scale(h2));
        }
        for factor in [h2, h] {
            rhs(time + h2, s, k, rhs_work);
            for i in 0..dd {
                let v = get(k, i);
                set(acc, i, get(acc, i) + (v + v));
                set(s, i, get(y, i) + v.scale(factor));
            }
        }
        rhs(time + h, s, k, rhs_work);
        for i in 0..dd {
            set(acc, i, get(acc, i) + get(k, i));
            set(y, i, get(y, i) + get(acc, i).scale(h6));
        }
        crate::generator::check_result(dd, y)?;
    }
    Ok(())
}

#[rustfmt::skip]
#[path = "generated/rk4.rs"]
mod forms;
pub use forms::*;
