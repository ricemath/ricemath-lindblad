//! Time evolution of a density matrix by the embedded Runge-Kutta pair 5(4) of Dormand and
//! Prince with step-size control.
//!
//! Status: planned. Row `ADAPTIVE-DORMAND-PRINCE-EVOLUTION` writes this module and its test
//! file `tests/adaptive.rs`, and sets `status: implemented` in `spec/adaptive.yaml`. Nothing
//! else is in this file yet.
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
