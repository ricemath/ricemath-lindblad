//! Expectation values and checks of a density matrix: `Tr(A rho)`, the trace, the purity and
//! the Hermiticity defect (for the output of an integrator).
//!
//! Status: planned. Row `EXPECTATION-VALUES-AND-STATE-CHECKS` writes this module and its test
//! file `tests/observe.rs`, and sets `status: implemented` in `spec/observe.yaml`. Nothing
//! else is in this file yet.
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
