//! The steady state of a Lindblad model: the density matrix with `L(rho) = 0` and trace 1.
//!
//! Status: planned. Row `STEADY-STATE-BY-ELIMINATION` writes this module and its test file
//! `tests/steady.rs`, and sets `status: implemented` in `spec/steady.yaml`. Nothing else is in
//! this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn steady_state<T: Float>(model: &Model<'_, T>, out: &mut [Complex<T>], work: &mut [Complex<T>]) -> Result<(), Error>
//! ```
//!
//! Convention: the unique `rho` with `S vec(rho) = 0` and `Tr rho = 1` (the Liouvillian `S` of
//! `crate::generator`). When the steady state is not unique (for example pure dephasing: every
//! diagonal state is steady) the function gives `NoValue`.
//!
//! Inputs, checked first in the order of the arguments: `out` at least `d * d` and `work` at
//! least `d^4 + d * d` entries (`check_room`, `"out"`, `"work"`).
//!
//! Method (the tolerance factors of the fixture rows were measured for it,
//! `tools/oracle/mirror.py`; use `crate::matrix::{get, set}`, not indexing). `n = d * d`;
//! `A = work[..n*n]`, `b = work[n*n..n*n+n]`. `|z|_1` is `|re z| + |im z|`.
//!
//! ```text
//! 1. A = S by crate::generator::liouvillian_into(model, A, b)   (b as its d*d work)
//! 2. row 0 of A: A_0c = 1 for c = k d + k (k = 0..d-1), else 0; b = e_0 (b_0 = 1, else 0)
//! 3. amax = max over all entries of |A_rc|_1; tiny = T::from_usize(n) * eps * amax
//! 4. for c = 0..n-1:
//!      p = the first row r >= c with the largest |A_rc|_1; |A_pc|_1 <= tiny: NoValue
//!      ("the steady state is not unique"); swap rows p and c of A and of b
//!      for r = c+1..n-1: f = A_rc / A_cc (Complex division); A_rj = A_rj - f A_cj for
//!        j = c+1..n-1; b_r = b_r - f b_c
//! 5. for c = n-1 down to 0: x_c = (b_c - sum_{j = c+1..n-1} A_cj x_j) / A_cc (j ascending;
//!    x_c overwrites b_c)
//! 6. out_ij = x_{i d + j}
//! ```
//!
//! Hard cases in the fixtures: a damped oscillator at a temperature (the thermal state),
//! a driven damped qubit (a closed form), pure dephasing and a closed system (`NoValue`),
//! rates with a ratio of 2^20.
