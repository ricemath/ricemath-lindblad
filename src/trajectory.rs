//! Quantum jump (Monte Carlo wave function) trajectories: the evolution without a jump and a
//! whole trajectory driven by caller-supplied uniform random numbers.
//!
//! Status: implemented.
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

use crate::complex::Complex;
use crate::error::{Error, check_nonneg, check_room, check_values, invalid};
use crate::float::Float;
use crate::matrix::{get, set};
use crate::model::Model;
use crate::types::MAX_DIM;

/// Advances a ket between jumps and returns its survival weight.
/// Use it to follow an interval conditioned on no jump.
///
/// Writes `phi = exp(-i H_eff t) psi`, returning `sum |phi_i|^2`.
///
/// # Usage
///
/// Use for evolution conditioned on no jump; use [`crate::jump_trajectory`] for sampled jumps.
/// For a checked [`Model`] of dimension `d`, `psi` has exactly `d` finite amplitudes;
/// finite `t >= 0` uses the inverse unit of the Hamiltonian and rates (`hbar = 1`).
/// Provide `d` output entries and `4*d*d` scratch entries.
/// The output stays unnormalized. Its squared norm is a survival probability only
/// when the input ket is normalized; a zero ket is accepted here.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `psi` of wrong length or with nonfinite entries,
/// nonfinite or negative `t`, `out` shorter than `d`, or `work` shorter than
/// `4*d*d`, checked in argument order. [`Error::NoValue`] if the matrix
/// exponential has a nonfinite norm of `t*(-i H_eff)` or nonfinite result.
///
/// # Examples
///
/// ```
/// use ricemath_lindblad::{no_jump_evolve, Complex, Model};
/// let z = Complex::<f64>::zero();
/// let h = [z; 4];
/// let model = Model::new(2, &h, &[], &[]).unwrap();
/// let psi = [Complex::one(), z];
/// let (mut out, mut work) = ([z; 2], [z; 16]);
/// let q = no_jump_evolve(&model, &psi, 1.0, &mut out, &mut work).unwrap();
/// assert_eq!(q.to_bits(), 1.0_f64.to_bits());
/// assert_eq!(out[0].re.to_bits(), 1.0_f64.to_bits());
/// ```
///
/// # See also
///
/// - [`crate::jump_trajectory`]: a complete normalized trajectory with jumps.
/// - [`crate::effective_hamiltonian`]: build the Hamiltonian governing no-jump motion.
/// - [`crate::normalize_ket`]: normalize the conditional state afterwards.
///
/// Use [`crate::apply_jump`] to update the ket when a channel fires.
/// Reading: [Wikipedia: Quantum jump method](https://en.wikipedia.org/wiki/Quantum_jump_method).
///
/// # Notes
/// f32: the same operations in single precision.
/// Provenance: no text was read for this item; it is written from the stated formula, with no citation.
///
/// # References
///
/// - Dalibard, J. and others (1992), Wave-function approach to dissipative processes in quantum optics, Physical Review Letters 68 (5), 580-583, doi 10.1103/physrevlett.68.580. Role: algorithm. Locator: missing. Read: none.
///
/// Method: `docs/methods/trajectory.md#no_jump_evolve`.
/// Status: open: algorithm (quantum jump method); Dalibard, Castin and Molmer was not read (read: none).
pub fn no_jump_evolve<T: Float>(
    model: &Model<'_, T>,
    psi: &[Complex<T>],
    t: T,
    out: &mut [Complex<T>],
    work: &mut [Complex<T>],
) -> Result<T, Error> {
    let d = model.dim();
    check_values("psi", psi, d)?;
    check_nonneg("t", t)?;
    check_room("out", out.len(), d)?;
    check_room("work", work.len(), 4 * d * d)?;
    generator(model, work);
    evolve(d, psi, t, out, work)
}

/// Samples one state history from caller-supplied random numbers.
/// Use it to follow individual jumps rather than an averaged density matrix.
///
/// Writes a normalized quantum jump trajectory and returns its jump count.
///
/// # Usage
///
/// Use for one stochastic pure-state path; use [`crate::evolve_exact`] for density evolution.
/// For a checked [`Model`] of dimension `d`, `psi0` has exactly `d` finite amplitudes
/// and must be nonzero; it is normalized internally. Finite `t >= 0` uses the inverse
/// unit of the Hamiltonian and rates (`hbar = 1`). Provide `d` output and `5*d*d` scratch entries.
/// Supply dimensionless caller-generated `uniforms`, all finite and strictly in `(0, 1)`.
/// Each waiting decision consumes one number, each jump another; even `t = 0` needs one.
/// Do not include endpoints or assume that the jump count equals the number consumed.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `psi0` of wrong length or with nonfinite entries,
/// nonfinite or negative `t`, any nonfinite uniform or one outside `(0, 1)`,
/// `out` shorter than `d`, or `work` shorter than `5*d*d`, in argument order.
/// [`Error::NoValue`] for a zero ket (initial or intermediate), exhausted uniforms,
/// zero jump weights, reaching 4096 jumps, or a matrix exponential with a
/// nonfinite norm of `t*(-i H_eff)` or nonfinite result.
///
/// # Examples
///
/// ```
/// use ricemath_lindblad::{jump_trajectory, Complex, Model};
/// let z = Complex::<f64>::zero();
/// let h = [z; 4];
/// let model = Model::new(2, &h, &[], &[]).unwrap();
/// let psi = [Complex::one(), z];
/// let (mut out, mut work) = ([z; 2], [z; 20]);
/// let count = jump_trajectory(&model, &psi, 1.0, &[0.5], &mut out, &mut work).unwrap();
/// assert_eq!(count, 0);
/// assert_eq!(out[0].re.to_bits(), 1.0_f64.to_bits());
/// ```
///
/// # See also
///
/// - [`crate::no_jump_evolve`]: unnormalized propagation without jumps.
/// - [`crate::jump_probabilities`]: instantaneous channel weights.
/// - [`crate::apply_jump`]: apply a selected jump and normalize.
/// - [`crate::evolve_exact`]: deterministic density-matrix evolution.
///
/// Use [`crate::jump_probabilities`] to inspect the channel rates at a ket.
/// Reading: [Wikipedia: Quantum jump method](https://en.wikipedia.org/wiki/Quantum_jump_method).
///
/// # Notes
/// f32: the same operations in single precision.
/// Provenance: no text was read for this item; it is written from the stated formula, with no citation.
///
/// # References
///
/// - Dalibard, J. and others (1992), Wave-function approach to dissipative processes in quantum optics, Physical Review Letters 68 (5), 580-583, doi 10.1103/physrevlett.68.580. Role: algorithm. Locator: missing. Read: none.
/// - Dum, R. and others (1992), Monte Carlo simulation of the atomic master equation for spontaneous emission, Physical Review A 45 (7), 4879-4887, doi 10.1103/physreva.45.4879. Role: see-also. Locator: missing. Read: none.
///
/// Method: `docs/methods/trajectory.md#jump_trajectory`.
/// Status: open: algorithm (quantum jump method); Dalibard, Castin and Molmer, and Dum, Zoller and Ritsch, were not read (read: none).
pub fn jump_trajectory<T: Float>(
    model: &Model<'_, T>,
    psi0: &[Complex<T>],
    t: T,
    uniforms: &[T],
    out: &mut [Complex<T>],
    work: &mut [Complex<T>],
) -> Result<usize, Error> {
    let d = model.dim();
    check_values("psi0", psi0, d)?;
    check_nonneg("t", t)?;
    if uniforms
        .iter()
        .any(|u| !u.is_finite() || *u <= T::ZERO || *u >= T::ONE)
    {
        return Err(invalid(
            "uniforms",
            "must be finite and strictly between 0 and 1",
        ));
    }
    check_room("out", out.len(), d)?;
    check_room("work", work.len(), 5 * d * d)?;
    let (core, phi) = work.split_at_mut(4 * d * d);
    generator(model, core);
    normalize(d, psi0, out)?;
    let mut numbers = uniforms.iter().copied();
    let mut tau = T::ZERO;
    let mut jumps = 0;
    loop {
        let r = next_uniform(&mut numbers)?;
        let rem = t - tau;
        if evolve(d, out, rem, phi, core)? > r {
            normalize(d, phi, out)?;
            return Ok(jumps);
        }
        let hi = waiting_time(d, out, rem, r, phi, core)?;
        normalize(d, phi, out)?;
        tau = tau + hi;
        let mut v = [Complex::zero(); MAX_DIM];
        let total =
            (0..model.jump_count()).fold(T::ZERO, |s, k| s + jump_weight(model, k, out, &mut v));
        let target = next_uniform(&mut numbers)? * total;
        let mut partial = T::ZERO;
        let mut chosen = None;
        for k in 0..model.jump_count() {
            let p = jump_weight(model, k, out, &mut v);
            if p > T::ZERO {
                chosen = Some(k);
            }
            partial = partial + p;
            if partial > target {
                chosen = Some(k);
                break;
            }
        }
        let k = chosen.ok_or(Error::NoValue {
            reason: "zero jump weights",
        })?;
        multiply(d, model.jump(k), out, &mut v);
        normalize(d, &v, out)?;
        jumps += 1;
        if jumps == 4096 {
            return Err(Error::NoValue {
                reason: "jump limit",
            });
        }
    }
}

fn generator<T: Float>(model: &Model<'_, T>, work: &mut [Complex<T>]) {
    let (g, _) = work.split_at_mut(model.dim() * model.dim());
    crate::generator::heff_into(model, g);
    for z in g {
        *z = z.mul_neg_i();
    }
}
fn multiply<T: Float>(d: usize, a: &[Complex<T>], x: &[Complex<T>], out: &mut [Complex<T>]) {
    for i in 0..d {
        let mut sum = Complex::zero();
        for j in 0..d {
            sum = sum + get(a, i * d + j) * get(x, j);
        }
        set(out, i, sum);
    }
}
fn evolve<T: Float>(
    d: usize,
    x: &[Complex<T>],
    t: T,
    phi: &mut [Complex<T>],
    work: &mut [Complex<T>],
) -> Result<T, Error> {
    let (g, rest) = work.split_at_mut(d * d);
    let (e, scratch) = rest.split_at_mut(d * d);
    crate::expm::expm_into(d, g, t, e, scratch)?;
    multiply(d, e, x, phi);
    crate::generator::check_result(d, phi)?;
    Ok((0..d).fold(T::ZERO, |s, i| s + get(phi, i).norm_sqr()))
}
fn normalize<T: Float>(d: usize, psi: &[Complex<T>], out: &mut [Complex<T>]) -> Result<(), Error> {
    crate::jumps::normalize_into(d, psi, out).ok_or(Error::NoValue { reason: "zero ket" })?;
    crate::generator::check_result(d, out)
}
fn next_uniform<T: Float>(numbers: &mut impl Iterator<Item = T>) -> Result<T, Error> {
    numbers.next().ok_or(Error::NoValue {
        reason: "uniforms exhausted",
    })
}
fn waiting_time<T: Float>(
    d: usize,
    x: &[Complex<T>],
    rem: T,
    r: T,
    phi: &mut [Complex<T>],
    work: &mut [Complex<T>],
) -> Result<T, Error> {
    let mut lo = T::ZERO;
    let mut hi = rem;
    for _ in 0..200 {
        if hi - lo <= T::from_u32(4) * T::EPSILON * rem {
            break;
        }
        let mid = lo + (hi - lo) / T::TWO;
        if evolve(d, x, mid, phi, work)? > r {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    evolve(d, x, hi, phi, work)?;
    Ok(hi)
}
fn jump_weight<T: Float>(
    model: &Model<'_, T>,
    k: usize,
    x: &[Complex<T>],
    v: &mut [Complex<T>],
) -> T {
    multiply(model.dim(), model.jump(k), x, v);
    (0..model.dim()).fold(T::ZERO, |s, i| s + get(v, i).norm_sqr()) * model.rate(k)
}

#[rustfmt::skip]
#[path = "generated/trajectory.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod mutant_tests {
    use super::*;

    // Given an exactly sampled midpoint survival, when bisected, then equality sets hi.
    #[test]
    fn waiting_midpoint_equality() {
        let z = Complex::<f64>::zero();
        let h = [z; 4];
        let lower = [z, Complex::one(), z, z];
        let model = Model::new(2, &h, &lower, &[1.0]).unwrap();
        let psi = [z, Complex::one()];
        let mut work = [z; 16];
        let mut phi = [z; 2];
        generator(&model, &mut work);
        let r = evolve(2, &psi, 2.0, &mut phi, &mut work).unwrap();
        let hi = waiting_time(2, &psi, 4.0, r, &mut phi, &mut work).unwrap();
        assert_eq!(hi.to_bits(), 2.0_f64.to_bits());
    }

    // Given a non-dyadic decay root, when stopped at the width bound, then the
    // returned upper bracket remains on the final bisection grid.
    #[test]
    fn waiting_stops_on_tolerance_grid() {
        let z = Complex::<f64>::zero();
        let h = [z];
        let jumps = [Complex::one()];
        let model = Model::new(1, &h, &jumps, &[1.0]).unwrap();
        let mut work = [z; 4];
        let mut phi = [z];
        generator(&model, &mut work);
        let hi = waiting_time(1, &[Complex::one()], 4.0, 0.5, &mut phi, &mut work).unwrap();
        assert!((hi - libm::log(2.0)).abs() < 8.0e-15);
        assert_eq!(hi.to_bits() & 31, 0);
    }

    // Given a zero-rate channel, when weighted, then its probability is exactly zero.
    #[test]
    fn zero_rate_weight() {
        let z = Complex::<f64>::zero();
        let h = [z; 4];
        let lower = [z, Complex::one(), z, z];
        let model = Model::new(2, &h, &lower, &[0.0]).unwrap();
        let mut v = [z; 2];
        assert!(jump_weight(&model, 0, &[z, Complex::one()], &mut v).abs() <= 0.0);
    }
}
