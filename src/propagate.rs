//! Exact time evolution by the exponential of the Liouvillian: the propagator `exp(S t)` and
//! `rho(t)`.
//!
//! Status: planned. Row `EXACT-PROPAGATION` writes this module and its test file
//! `tests/propagate.rs`, and sets `status: implemented` in `spec/propagate.yaml`. Nothing else
//! is in this file yet. The row needs `crate::expm::expm_into` (row `MATRIX-EXPONENTIAL`).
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
