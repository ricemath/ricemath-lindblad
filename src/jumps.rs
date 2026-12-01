//! The steps of the quantum jump method: the normalization of a ket, the jump probabilities
//! and the state after a jump.
//!
//! Status: planned. Row `QUANTUM-JUMP-PRIMITIVES` writes this module and its test file
//! `tests/jumps.rs`, and sets `status: implemented` in `spec/jumps.yaml`. Nothing else is in
//! this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn normalize_ket<T: Float>(d: usize, psi: &[Complex<T>], out: &mut [Complex<T>]) -> Result<T, Error>
//! pub fn jump_probabilities<T: Float>(model: &Model<'_, T>, psi: &[Complex<T>], out: &mut [T]) -> Result<T, Error>
//! pub fn apply_jump<T: Float>(model: &Model<'_, T>, which: usize, psi: &[Complex<T>], out: &mut [Complex<T>]) -> Result<(), Error>
//! pub(crate) fn normalize_into<T: Float>(d: usize, psi: &[Complex<T>], out: &mut [Complex<T>]) -> Option<T>
//! ```
//!
//! Convention: `normalize_ket` writes `psi / |psi|` and returns `|psi|`. `jump_probabilities`
//! writes the rates `p_k = gamma_k |L_k psi|^2` (`k` ascending) in `out[..m]` and returns their
//! sum (`psi` is not normalized by the function). `apply_jump` writes `L_which psi / |L_which
//! psi|`. `normalize_into` is `normalize_ket` without the input checks (`None` for the zero
//! vector); the row `QUANTUM-JUMP-TRAJECTORY` calls it.
//!
//! Inputs, checked first in the order of the arguments (helpers of `crate::error`): `d` in
//! `1..=MAX_DIM` (`"d"`); `which < m` (`"which"`); `psi` with `d` finite entries
//! (`check_values`, `"psi"`); `out` at least `d` entries (`m` for `jump_probabilities`;
//! `check_room`, `"out"`). `NoValue` when the vector to normalize is 0.
//!
//! Method (the tolerance factors of the fixture rows were measured for it,
//! `tools/oracle/mirror.py`; use `crate::matrix::{get, set}`, not indexing).
//! `(L psi)_i = sum_j L_ij psi_j`, `j` ascending, into a stack array of `MAX_DIM` entries.
//!
//! ```text
//! normalize: m = max_i psi_i.max_part(); m == 0: None/NoValue; e = m.exponent();
//!            u_i = psi_i scaled by 2^-e (scale_pow2 of both parts);
//!            r = sqrt(sum_i u_i.norm_sqr()) (i ascending); out_i = u_i.div_real(r);
//!            the norm is r.scale_pow2(e)
//! jump_probabilities: p_k = (sum_i |(L_k psi)_i|^2 by norm_sqr, i ascending) gamma_k;
//!            total = sum_k p_k (k ascending)
//! apply_jump: v = L_which psi; out = normalize(v)
//! ```
