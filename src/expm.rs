//! The exponential `exp(t A)` of a general complex `n x n` matrix (scaling and squaring with a
//! Taylor polynomial).
//!
//! Status: planned. Row `MATRIX-EXPONENTIAL` writes this module and its test file
//! `tests/expm.rs`, and sets `status: implemented` in `spec/expm.yaml`. Nothing else is in
//! this file yet.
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
