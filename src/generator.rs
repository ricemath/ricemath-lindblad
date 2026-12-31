//! The Lindblad generator: the right side `L(rho)` of the master equation, the Liouvillian
//! superoperator matrix and the effective non-Hermitian Hamiltonian of the jump method.
//!
//! Status: implemented in the seed (spec `spec/generator.yaml`). The function rows use the
//! crate-internal entries `rhs_into`, `liouvillian_into` and `heff_into` (no input checks,
//! for inputs that a row checked or computed).
//!
//! Method (`tools/oracle/mirror.py` follows it). All products are `(XY)_ij = sum_k X_ik Y_kj`
//! with `k` ascending; `H_ij` is the entry of the Hermitian matrix of the lower triangle and
//! the real diagonal of `H` (`crate::matrix::herm_at`); `N_k = L_k^dagger L_k`,
//! `(N_k)_ij = sum_l conj((L_k)_li) (L_k)_lj` with `l` ascending.
//!
//! ```text
//! lindblad_rhs:   out_ij = -i (sum_k H_ik rho_kj - sum_k rho_ik H_kj)
//!                 for each jump k ascending, with g = gamma_k, L = L_k, N = N_k:
//!                   P = L rho, a_ij = sum_l P_il conj(L_jl),
//!                   b_ij = sum_l N_il rho_lj + sum_l rho_il N_lj,
//!                   out_ij = out_ij + (a_ij - b_ij / 2) g
//! liouvillian:    S[(i d + j) n + (k d + l)], n = d^2 (row-major vec: vec(rho)_{i d + j} = rho_ij):
//!                   -i (H_ik [j = l] - [i = k] H_lj)
//!                   + sum_k g (L_ik conj(L_jl) - (N_ik [j = l] + [i = k] N_lj) / 2)
//! effective_hamiltonian:  H_eff = H - (i/2) sum_k gamma_k N_k (the sum over k ascending first)
//! ```

use crate::complex::Complex;
use crate::error::{Error, check_room, check_values};
use crate::float::Float;
use crate::matrix::{get, herm_at, set};
use crate::model::Model;

/// Computes the current rate of change of a density matrix.
/// Use it to supply the derivative to a time-stepping calculation.
///
/// The right side `L(rho)` of the master equation for the `d x d` matrix `rho`, in
/// `out[..d * d]`.
///
/// # Usage
///
/// Use to evaluate a derivative; use [`crate::evolve_adaptive`] to integrate over time.
/// The checked model supplies `d`, with Hamiltonian and rates in inverse time units (`hbar = 1`).
/// `rho` has exactly `d*d` finite row-major entries and need not be Hermitian.
/// `out` needs `d*d` entries and `work` needs `2*d*d`; workspace contents are unspecified.
/// The result has units of `rho` per time. It is a derivative, not the state after a time step.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"rho"` for a length other than `d*d` or a NaN or infinite
/// entry; `"out"` for fewer than `d*d` entries; `"work"` for fewer than `2*d*d` entries.
///
/// # Examples
///
/// ```
/// use ricemath_lindblad::{Complex, Model, lindblad_rhs};
/// // Decay |e> -> |g> (basis |g>, |e>) at the rate 2: d rho_ee / dt = -2 rho_ee.
/// let z = Complex::zero();
/// let lower = [z, Complex::one(), z, z];
/// let h = [z; 4];
/// let model = Model::new(2, &h, &lower, &[2.0_f64]).unwrap();
/// let excited = [z, z, z, Complex::one()];
/// let (mut out, mut work) = ([z; 4], [z; 8]);
/// lindblad_rhs(&model, &excited, &mut out, &mut work).unwrap();
/// assert_eq!(out[3].re.to_bits(), (-2.0_f64).to_bits());
/// assert_eq!(out[0].re.to_bits(), 2.0_f64.to_bits());
/// ```
///
/// # See also
///
/// [`crate::liouvillian`] represents the same derivative as a matrix;
/// [`crate::evolve_adaptive`] integrates it with step-size control.
///
/// Use [`crate::evolve_rk4`] to advance the state through a complete time interval.
/// Reading: [Wikipedia: Lindblad equation](https://en.wikipedia.org/wiki/Lindblad_equation).
///
/// # Notes
/// f32: the same operations in single precision.
/// Provenance: no text was read for this item; it is the master equation of [`crate::Model`], with no citation.
///
/// # References
///
/// - Lindblad, G. (1976), On the generators of quantum dynamical semigroups, Communications in Mathematical Physics 48 (2), 119-130, doi 10.1007/bf01608499. Role: see-also. Locator: missing. Read: none.
/// - Gorini, V. and others (1976), Completely positive dynamical semigroups of N -level systems, Journal of Mathematical Physics 17 (5), 821-825, doi 10.1063/1.522979. Role: see-also. Locator: missing. Read: none.
/// - Breuer, H.-P. and Petruccione, F. (2002), The Theory of Open Quantum Systems, Oxford University Press. Role: see-also. Locator: missing. Read: none.
///
/// Method: `docs/methods/generator.md#lindblad_rhs`.
/// Status: complete.
pub fn lindblad_rhs<T: Float>(
    model: &Model<'_, T>,
    rho: &[Complex<T>],
    out: &mut [Complex<T>],
    work: &mut [Complex<T>],
) -> Result<(), Error> {
    let d = model.dim();
    check_values("rho", rho, d * d)?;
    check_room("out", out.len(), d * d)?;
    check_room("work", work.len(), 2 * d * d)?;
    rhs_into(model, rho, out, work);
    check_result(d * d, out)
}

/// Builds the matrix that maps a flattened state to its rate of change.
/// Use it to inspect the full rule or construct a propagator.
///
/// The Liouvillian `S` (`n x n`, `n = d^2`, row-major) with `vec(L(rho)) = S vec(rho)` for
/// the row-major vectorization `vec(rho)_{i d + j} = rho_ij`, in `out[..d^4]`.
///
/// # Usage
///
/// Use to build a matrix acting on vectorized states; use [`crate::lindblad_rhs`]
/// to evaluate one derivative without storing the superoperator.
/// The checked model supplies `d`; `out` needs `d^4` entries and `work` needs `d*d`.
/// The result has inverse time units, with `hbar = 1`; workspace contents are unspecified.
/// Vectorization is row-major (`i*d + j`), not column-major; reserve `d^4`, not `d*d`, outputs.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"out"` for fewer than `d^4` entries or `"work"` for fewer
/// than `d*d` entries.
///
/// # Examples
///
/// ```
/// use ricemath_lindblad::{Complex, Model, liouvillian};
/// // Pure dephasing of a qubit, L = sigma_z at the rate 1: coherences decay at the rate 2.
/// let z = Complex::zero();
/// let sz = [Complex::one(), z, z, Complex::real(-1.0_f64)];
/// let h = [z; 4];
/// let model = Model::new(2, &h, &sz, &[1.0]).unwrap();
/// let (mut s, mut work) = ([z; 16], [z; 4]);
/// liouvillian(&model, &mut s, &mut work).unwrap();
/// assert_eq!(s[5].re.to_bits(), (-2.0_f64).to_bits());
/// ```
///
/// # See also
///
/// [`crate::lindblad_rhs`] acts directly on a state; [`crate::propagator`] exponentiates
/// the Liouvillian for a specified time.
///
/// Use [`lindblad_rhs`] to evaluate the same rule without building this matrix.
/// Reading: [Wikipedia: Lindbladian](https://en.wikipedia.org/wiki/Lindbladian).
///
/// # Notes
/// f32: the same operations in single precision.
/// Provenance: no text was read for this item; it is the master equation of [`crate::Model`], with no citation.
///
/// # References
///
/// - Lindblad, G. (1976), On the generators of quantum dynamical semigroups, Communications in Mathematical Physics 48 (2), 119-130, doi 10.1007/bf01608499. Role: see-also. Locator: missing. Read: none.
/// - Breuer, H.-P. and Petruccione, F. (2002), The Theory of Open Quantum Systems, Oxford University Press. Role: see-also. Locator: missing. Read: none.
///
/// Method: `docs/methods/generator.md#liouvillian`.
/// Status: complete.
pub fn liouvillian<T: Float>(
    model: &Model<'_, T>,
    out: &mut [Complex<T>],
    work: &mut [Complex<T>],
) -> Result<(), Error> {
    let d = model.dim();
    check_room("out", out.len(), d * d * d * d)?;
    check_room("work", work.len(), d * d)?;
    liouvillian_into(model, out, work);
    check_result(d * d * d * d, out)
}

/// Builds the energy matrix including survival loss between jumps.
/// Use it to prepare evolution of a ket during an interval without a jump.
///
/// The effective Hamiltonian `H_eff = H - (i/2) sum_k gamma_k L_k^dagger L_k` of the quantum
/// jump method, in `out[..d * d]`.
///
/// # Usage
///
/// Use to inspect the non-Hermitian Hamiltonian for evolution between quantum jumps;
/// use [`crate::no_jump_evolve`] to evolve a ket directly.
/// The checked model supplies `d`; `out` needs at least `d*d` row-major entries.
/// The result has inverse time units (`hbar = 1`), like the model Hamiltonian.
/// Do not pass this generally non-Hermitian result as the Hamiltonian to [`Model::new`].
///
/// # Errors
///
/// [`Error::InvalidInput`] `"out"` for a slice shorter than `d*d`.
///
/// # Examples
///
/// ```
/// use ricemath_lindblad::{Complex, Model, effective_hamiltonian};
/// let z = Complex::zero();
/// let lower = [z, Complex::one(), z, z];
/// let h = [z; 4];
/// let model = Model::new(2, &h, &lower, &[2.0_f64]).unwrap();
/// let mut heff = [z; 4];
/// effective_hamiltonian(&model, &mut heff).unwrap();
/// assert_eq!(heff[3].im.to_bits(), (-1.0_f64).to_bits());
/// ```
///
/// # See also
///
/// [`crate::no_jump_evolve`] evolves with this Hamiltonian; [`crate::liouvillian`]
/// includes the jump terms for density-matrix evolution.
///
/// Use [`crate::no_jump_evolve`] to apply this evolution to a ket.
/// Reading: [Wikipedia: Quantum jump method](https://en.wikipedia.org/wiki/Quantum_jump_method).
///
/// # Notes
/// f32: the same operations in single precision.
/// Provenance: no text was read for this item; it is the master equation of [`crate::Model`], with no citation.
///
/// # References
///
/// - Dalibard, J. and others (1992), Wave-function approach to dissipative processes in quantum optics, Physical Review Letters 68 (5), 580-583, doi 10.1103/physrevlett.68.580. Role: see-also. Locator: missing. Read: none.
///
/// Method: `docs/methods/generator.md#effective_hamiltonian`.
/// Status: complete.
pub fn effective_hamiltonian<T: Float>(
    model: &Model<'_, T>,
    out: &mut [Complex<T>],
) -> Result<(), Error> {
    let d = model.dim();
    check_room("out", out.len(), d * d)?;
    heff_into(model, out);
    check_result(d * d, out)
}

/// `(L^dagger L)_ij` of the `d x d` matrix `l` (the sum over the row index ascending).
pub(crate) fn dagger_product<T: Float>(
    l: &[Complex<T>],
    d: usize,
    i: usize,
    j: usize,
) -> Complex<T> {
    let mut s = Complex::zero();
    for k in 0..d {
        s = s + get(l, k * d + i).conj() * get(l, k * d + j);
    }
    s
}

/// `L(rho)` into `out[..d * d]` (no input check: `rho` has `d * d` entries, `out` and the
/// `2 d * d` entries of `work` exist). The module doc states the method.
pub(crate) fn rhs_into<T: Float>(
    model: &Model<'_, T>,
    rho: &[Complex<T>],
    out: &mut [Complex<T>],
    work: &mut [Complex<T>],
) {
    let d = model.dim();
    let dd = d * d;
    let h = model.hamiltonian();
    for i in 0..d {
        for j in 0..d {
            let mut left = Complex::zero();
            let mut right = Complex::zero();
            for k in 0..d {
                left = left + herm_at(h, d, i, k) * get(rho, k * d + j);
            }
            for k in 0..d {
                right = right + get(rho, i * d + k) * herm_at(h, d, k, j);
            }
            set(out, i * d + j, (left - right).mul_neg_i());
        }
    }
    let (p, n) = work.split_at_mut(dd);
    for m in 0..model.jump_count() {
        let l = model.jump(m);
        let g = model.rate(m);
        for i in 0..d {
            for j in 0..d {
                let mut s = Complex::zero();
                for k in 0..d {
                    s = s + get(l, i * d + k) * get(rho, k * d + j);
                }
                set(p, i * d + j, s);
                set(n, i * d + j, dagger_product(l, d, i, j));
            }
        }
        for i in 0..d {
            for j in 0..d {
                let mut a = Complex::zero();
                for k in 0..d {
                    a = a + get(p, i * d + k) * get(l, j * d + k).conj();
                }
                let mut b = Complex::zero();
                for k in 0..d {
                    b = b + get(n, i * d + k) * get(rho, k * d + j);
                }
                for k in 0..d {
                    b = b + get(rho, i * d + k) * get(n, k * d + j);
                }
                let v = get(out, i * d + j) + (a - b.scale(T::HALF)).scale(g);
                set(out, i * d + j, v);
            }
        }
    }
}

/// The Liouvillian into `out[..d^4]` (no input check; `work` has `d * d` entries). The module
/// doc states the entries.
pub(crate) fn liouvillian_into<T: Float>(
    model: &Model<'_, T>,
    out: &mut [Complex<T>],
    work: &mut [Complex<T>],
) {
    let d = model.dim();
    let n = d * d;
    let h = model.hamiltonian();
    for i in 0..d {
        for j in 0..d {
            for k in 0..d {
                for l in 0..d {
                    let mut v = Complex::zero();
                    if j == l {
                        v = v + herm_at(h, d, i, k);
                    }
                    if i == k {
                        v = v - herm_at(h, d, l, j);
                    }
                    set(out, (i * d + j) * n + k * d + l, v.mul_neg_i());
                }
            }
        }
    }
    for m in 0..model.jump_count() {
        let lm = model.jump(m);
        let g = model.rate(m);
        for i in 0..d {
            for j in 0..d {
                set(work, i * d + j, dagger_product(lm, d, i, j));
            }
        }
        for i in 0..d {
            for j in 0..d {
                for k in 0..d {
                    for l in 0..d {
                        let mut b = Complex::zero();
                        if j == l {
                            b = b + get(work, i * d + k);
                        }
                        if i == k {
                            b = b + get(work, l * d + j);
                        }
                        let a = get(lm, i * d + k) * get(lm, j * d + l).conj();
                        let at = (i * d + j) * n + k * d + l;
                        set(out, at, get(out, at) + (a - b.scale(T::HALF)).scale(g));
                    }
                }
            }
        }
    }
}

/// `H_eff` into `out[..d * d]` (no input check). The module doc states the method.
pub(crate) fn heff_into<T: Float>(model: &Model<'_, T>, out: &mut [Complex<T>]) {
    let d = model.dim();
    let h = model.hamiltonian();
    for i in 0..d {
        for j in 0..d {
            let mut acc = Complex::zero();
            for m in 0..model.jump_count() {
                acc = acc + dagger_product(model.jump(m), d, i, j).scale(model.rate(m));
            }
            let half = acc.scale(T::HALF);
            set(out, i * d + j, herm_at(h, d, i, j) + half.mul_neg_i());
        }
    }
}

/// Rejects NaN from arithmetic overflow in a computed matrix prefix.
pub(crate) fn check_result<T: Float>(n: usize, out: &[Complex<T>]) -> Result<(), Error> {
    if out.iter().take(n).all(|z| !z.re.is_nan() && !z.im.is_nan()) {
        Ok(())
    } else {
        Err(Error::NoValue {
            reason: "the computed matrix contains NaN",
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{effective_hamiltonian, lindblad_rhs, liouvillian};
    use crate::complex::Complex;
    use crate::error::Error;
    use crate::float::Float;
    use crate::model::Model;

    fn c(re: f64, im: f64) -> Complex<f64> {
        Complex::new(re, im)
    }

    /// The Liouvillian applied to `vec(rho)` equals the right side, for a model with a drive,
    /// a decay and a dephasing.
    #[test]
    fn liouvillian_matches_the_right_side() {
        let z = c(0.0, 0.0);
        let h = [c(0.5, 0.0), c(0.25, -0.125), c(0.25, 0.125), c(-0.5, 0.0)];
        let jumps = [z, c(1.0, 0.0), z, z, c(1.0, 0.0), z, z, c(-1.0, 0.0)];
        let model = Model::new(2, &h, &jumps, &[0.75, 0.25]).unwrap();
        let rho = [
            c(0.625, 0.0),
            c(0.125, 0.25),
            c(0.125, -0.25),
            c(0.375, 0.0),
        ];
        let (mut out, mut work) = ([z; 4], [z; 8]);
        lindblad_rhs(&model, &rho, &mut out, &mut work).unwrap();
        let mut s = [z; 16];
        liouvillian(&model, &mut s, &mut work).unwrap();
        for r in 0..4 {
            let mut v = z;
            for k in 0..4 {
                v = v + s[r * 4 + k] * rho[k];
            }
            assert!((v - out[r]).abs() < 1e-15);
        }
        // The trace is kept: the diagonal of L(rho) sums to 0.
        assert!((out[0] + out[3]).abs() < 1e-15);
    }

    #[test]
    fn effective_hamiltonian_of_a_closed_system_is_h() {
        let h = [c(1.0, 0.0), c(2.0, 0.5), c(2.0, -0.5), c(3.0, 0.0)];
        let model = Model::new(2, &h, &[], &[]).unwrap();
        let mut out = [c(0.0, 0.0); 4];
        effective_hamiltonian(&model, &mut out).unwrap();
        assert_eq!(out[1], c(2.0, 0.5));
        assert_eq!(out[2], c(2.0, -0.5));
        assert!(Float::abs(out[3].re - 3.0) <= 0.0);
    }

    #[test]
    fn input_checks() {
        let z = Complex::<f32>::zero();
        let h = [z; 4];
        let model = Model::new(2, &h, &[], &[]).unwrap();
        let mut out = [z; 4];
        let mut work = [z; 8];
        assert!(matches!(
            lindblad_rhs(&model, &[z; 3], &mut out, &mut work),
            Err(Error::InvalidInput { name: "rho", .. })
        ));
        assert!(matches!(
            lindblad_rhs(&model, &[z; 4], &mut out[..3], &mut work),
            Err(Error::InvalidInput { name: "out", .. })
        ));
        assert!(matches!(
            lindblad_rhs(&model, &[z; 4], &mut out, &mut work[..7]),
            Err(Error::InvalidInput { name: "work", .. })
        ));
        let mut s = [z; 15];
        assert!(matches!(
            liouvillian(&model, &mut s, &mut work),
            Err(Error::InvalidInput { name: "out", .. })
        ));
        let mut s16 = [z; 16];
        assert!(matches!(
            liouvillian(&model, &mut s16, &mut work[..3]),
            Err(Error::InvalidInput { name: "work", .. })
        ));
        assert!(matches!(
            effective_hamiltonian(&model, &mut out[..2]),
            Err(Error::InvalidInput { name: "out", .. })
        ));
    }
}
