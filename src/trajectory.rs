//! Quantum jump (Monte Carlo wave function) trajectories: the evolution without a jump and a
//! whole trajectory driven by caller-supplied uniform random numbers.
//!
//! Status: planned. Row `QUANTUM-JUMP-TRAJECTORY` writes this module and its test file
//! `tests/trajectory.rs`, and sets `status: implemented` in `spec/trajectory.yaml`. Nothing
//! else is in this file yet. The row needs `crate::expm::expm_into` (row `MATRIX-EXPONENTIAL`)
//! and `crate::jumps::normalize_into` (row `QUANTUM-JUMP-PRIMITIVES`).
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn no_jump_evolve<T: Float>(model: &Model<'_, T>, psi: &[Complex<T>], t: T, out: &mut [Complex<T>], work: &mut [Complex<T>]) -> Result<T, Error>
//! pub fn jump_trajectory<T: Float>(model: &Model<'_, T>, psi0: &[Complex<T>], t: T, uniforms: &[T], out: &mut [Complex<T>], work: &mut [Complex<T>]) -> Result<usize, Error>
//! ```
//!
//! Convention: `G = -i H_eff` (`crate::generator::heff_into`). `no_jump_evolve` writes the
//! unnormalized `phi = exp(G t) psi` and returns `|phi|^2`. `jump_trajectory` writes the
//! normalized state at the time `t` and returns the number of jumps; the crate has no random
//! generator: each waiting time takes one uniform number and each jump one more. The average
//! of `|psi><psi|` over trajectories approaches `rho(t)`.
//!
//! Inputs, checked first in the order of the arguments (helpers of `crate::error`): `psi`,
//! `psi0` with `d` finite entries (`"psi"`, `"psi0"`); `t` finite and not negative
//! (`check_nonneg`, `"t"`); each uniform finite with `0 < u < 1` (`"uniforms"`); `out` at least
//! `d` entries (`"out"`); `work` at least `5 d * d` entries (`"work"`). `NoValue`: `psi0` is 0;
//! the uniforms run out; 4096 jumps; `expm_into` fails.
//!
//! Method (the tolerance factors of the fixture rows were measured for it,
//! `tools/oracle/mirror.py`; use `crate::matrix::{get, set}`, not indexing). Work layout
//! (`dd = d * d`): `G` in `work[..dd]`, `E` in `work[dd..2dd]`, the work of `expm_into` in
//! `work[2dd..4dd]`, `phi` in `work[4dd..4dd+d]`. `q(s, x)`: `E = expm_into(d, G, s)`,
//! `phi = E x` (sums ascending), `q = sum_i |phi_i|^2` (`norm_sqr`, `i` ascending).
//!
//! ```text
//! no_jump_evolve: phi = E psi with E = exp(G t); out = phi; return q
//! jump_trajectory:
//!   x = normalize_into(psi0) (None: NoValue); tau = 0; jumps = 0
//!   loop:
//!     r = next uniform (none left: NoValue); rem = t - tau
//!     if q(rem, x) > r: out = normalize_into(phi(rem)); return jumps
//!     lo = 0; hi = rem; at most 200 times while hi - lo > 4 eps rem:
//!       mid = lo + (hi - lo) / 2; if q(mid, x) > r { lo = mid } else { hi = mid }
//!     y = normalize_into(phi(hi)); tau = tau + hi
//!     p_k = gamma_k |L_k y|^2 (k ascending); total = sum_k p_k
//!     r2 = next uniform (none left: NoValue); target = r2 total
//!     k = the first k with p_0 + ... + p_k > target (none: the last k with p_k > 0)
//!     x = normalize_into(L_k y); jumps = jumps + 1; jumps == 4096: NoValue
//! ```
//!
//! The fixture rows keep every decision (`q > r`, the choice of `k`) at least `1e-4` away from
//! its edge, so the rounding of `f32` does not change a decision.
