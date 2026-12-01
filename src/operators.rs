//! Ladder operators, the number operator, and thermal and coherent states of a harmonic
//! oscillator truncated to the Fock states `|0>, ..., |d-1>`.
//!
//! Status: planned. Row `LADDER-OPERATORS-AND-OSCILLATOR-STATES` writes this module and its
//! test file `tests/operators.rs`, and sets `status: implemented` in `spec/operators.yaml`.
//! Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn destroy<T: Float>(d: usize, out: &mut [Complex<T>]) -> Result<(), Error>
//! pub fn create<T: Float>(d: usize, out: &mut [Complex<T>]) -> Result<(), Error>
//! pub fn number_operator<T: Float>(d: usize, out: &mut [Complex<T>]) -> Result<(), Error>
//! pub fn thermal_state<T: Float>(d: usize, nbar: T, out: &mut [Complex<T>]) -> Result<(), Error>
//! pub fn coherent_ket<T: Float>(d: usize, alpha: Complex<T>, out: &mut [Complex<T>]) -> Result<(), Error>
//! ```
//!
//! Convention: row-major `d x d` matrices; the basis index `n` is the Fock state `|n>`.
//! `destroy`: `a[(n-1) d + n] = sqrt(n)` for `n = 1 .. d-1`, all other entries 0. `create`: the
//! transpose, `a^dagger[n d + n - 1] = sqrt(n)`. `number_operator`: `diag(0, 1, ..., d-1)`.
//! `thermal_state`: the diagonal density matrix with `p_n` proportional to `q^n`,
//! `q = nbar / (1 + nbar)`, normalized over the `d` levels (for `nbar = 0`: `|0><0|`).
//! `coherent_ket`: `c_n` proportional to `alpha^n / sqrt(n!)`, normalized to `|c| = 1` over the
//! `d` levels (the truncated coherent state; the factor `exp(-|alpha|^2 / 2)` drops out).
//!
//! Inputs, checked first in the order of the arguments (helpers of `crate::error`): `d` in
//! `1..=MAX_DIM` (`check_range`, `"d"`); `nbar` finite and not negative (`check_nonneg`,
//! `"nbar"`); `alpha` finite with `|alpha| <= 64` (`"alpha"`); `out` at least `d * d` entries
//! (`d` for `coherent_ket`; `check_room`, `"out"`). Every entry of `out[..d * d]` is written.
//!
//! Method (the tolerance factors of the fixture rows were measured for it,
//! `tools/oracle/mirror.py`; use `crate::matrix::{get, set}`, not indexing):
//!
//! ```text
//! sqrt(n) = T::from_usize(n).sqrt()
//! thermal_state: q = nbar / (1 + nbar); w_0 = 1, w_n = w_{n-1} q; s = sum_n w_n (n ascending);
//!                p_n = w_n / s
//! coherent_ket:  c_0 = 1, c_n = (c_{n-1} alpha).div_real(sqrt(n)); m = max_n c_n.max_part();
//!                e = m.exponent(); u_n = c_n scaled by 2^-e (scale_pow2 of both parts);
//!                r = sqrt(sum_n |u_n|^2) (norm_sqr, n ascending); out_n = u_n.div_real(r)
//! ```
//!
//! The scaling by `2^-e` keeps `|c_n|^2` finite in `f32` for `|alpha|` up to 64 (`64^15` is
//! `2^90`; its square overflows `f32`): the fixture rows of the case `large` need it.
