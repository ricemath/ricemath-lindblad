//! Time evolution of a density matrix by the classical Runge-Kutta method of order 4 with
//! equal steps.
//!
//! Status: planned. Row `FIXED-STEP-RK4-EVOLUTION` writes this module and its test file
//! `tests/rk4.rs`, and sets `status: implemented` in `spec/rk4.yaml`. Nothing else is in this
//! file yet.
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
