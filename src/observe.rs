//! Expectation values and checks of a density matrix: `Tr(A rho)`, the trace, the purity and
//! the Hermiticity defect (for the output of an integrator).
//!
//! Status: implemented.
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

use crate::complex::Complex;
use crate::error::{Error, check_hermitian, check_range, check_room, check_values};
use crate::float::Float;
use crate::matrix::{get, herm_at, set};
use crate::types::MAX_DIM;

/// Computes `Tr(op rho) = sum_ij op_ij rho_ji` in ascending row, then column order.
///
/// # Usage
///
/// Use for an observable mean; use [`crate::trace_of`] to check state normalization.
/// `d` is in `1..=MAX_DIM`; `op` and `rho` each have exactly `d*d` finite row-major entries.
/// For a dimensionless normalized state, the result has the units of `op`.
/// Neither matrix is checked for Hermiticity; a complex result is retained.
/// The function neither normalizes `rho` nor conjugates `op` as an inner product would.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `d` outside `1..=MAX_DIM`, or `op` or `rho` with a length
/// other than `d*d` or a non-finite entry, checked in argument order.
///
/// # Examples
///
/// ```
/// use ricemath_lindblad::{Complex, expectation};
/// let z = Complex::<f64>::zero();
/// let excited_projector = [z, z, z, Complex::one()];
/// let mixed = [Complex::real(0.5), z, z, Complex::real(0.5)];
/// let population = expectation(2, &excited_projector, &mixed).unwrap();
/// assert_eq!(population.re.to_bits(), 0.5_f64.to_bits());
/// ```
///
/// # See also
///
/// [`crate::trace_of`] checks normalization; [`crate::purity_of`] measures mixedness.
pub fn expectation<T: Float>(
    d: usize,
    op: &[Complex<T>],
    rho: &[Complex<T>],
) -> Result<Complex<T>, Error> {
    check_range("d", d, 1, MAX_DIM)?;
    check_values("op", op, d * d)?;
    check_values("rho", rho, d * d)?;
    let mut sum = Complex::zero();
    for i in 0..d {
        for j in 0..d {
            sum = sum + get(op, i * d + j) * get(rho, j * d + i);
        }
    }
    Ok(sum)
}

/// Computes `Tr(a) = sum_i a_ii` in ascending diagonal order.
///
/// # Usage
///
/// Use to check density-matrix normalization; use [`crate::expectation`] for an observable mean.
/// `d` is in `1..=MAX_DIM`; `a` has exactly `d*d` finite row-major entries.
/// The result has the units of `a` and may be complex: Hermiticity is not required.
/// A unit trace alone does not establish positivity or Hermiticity.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `d` outside `1..=MAX_DIM`, or `a` with a length
/// other than `d*d` or a non-finite entry, checked in argument order.
///
/// # Examples
///
/// ```
/// use ricemath_lindblad::{Complex, trace_of};
/// let z = Complex::<f64>::zero();
/// let mixed = [Complex::real(0.5), z, z, Complex::real(0.5)];
/// let trace = trace_of(2, &mixed).unwrap();
/// assert_eq!(trace.re.to_bits(), 1.0_f64.to_bits());
/// ```
///
/// # See also
///
/// [`crate::hermiticity_defect`] checks Hermiticity; [`crate::purity_of`] computes purity.
pub fn trace_of<T: Float>(d: usize, a: &[Complex<T>]) -> Result<Complex<T>, Error> {
    check_range("d", d, 1, MAX_DIM)?;
    check_values("a", a, d * d)?;
    let mut sum = Complex::zero();
    for i in 0..d {
        sum = sum + get(a, i * d + i);
    }
    Ok(sum)
}

/// Computes `max_ij |a_ij - conj(a_ji)|`, using `hypot` for each modulus.
///
/// # Usage
///
/// Use to measure Hermiticity drift after evolution; use [`crate::trace_of`] for normalization.
/// `d` is in `1..=MAX_DIM`; `a` has exactly `d*d` finite row-major entries.
/// The result has the units of `a`; no Hermiticity is required on input.
/// This is an absolute defect, not a relative error, and it includes imaginary diagonal parts.
/// A zero defect does not establish positivity or unit trace.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `d` outside `1..=MAX_DIM`, or `a` with a length
/// other than `d*d` or a non-finite entry, checked in argument order.
///
/// # Examples
///
/// ```
/// use ricemath_lindblad::{Complex, hermiticity_defect};
/// let z = Complex::<f64>::zero();
/// let candidate = [Complex::real(0.5), Complex::real(0.25), z, Complex::real(0.5)];
/// let defect = hermiticity_defect(2, &candidate).unwrap();
/// assert_eq!(defect.to_bits(), 0.25_f64.to_bits());
/// ```
///
/// # See also
///
/// [`crate::trace_of`] checks normalization; [`crate::purity_of`] measures mixedness.
pub fn hermiticity_defect<T: Float>(d: usize, a: &[Complex<T>]) -> Result<T, Error> {
    check_range("d", d, 1, MAX_DIM)?;
    check_values("a", a, d * d)?;
    let mut defect = T::ZERO;
    for i in 0..d {
        for j in 0..d {
            defect = defect.max((get(a, i * d + j) - get(a, j * d + i).conj()).abs());
        }
    }
    Ok(defect)
}

/// Computes `re Tr(rho rho)` with the complex sum in ascending row, then column order.
///
/// # Usage
///
/// Use to measure mixedness of a density matrix; use [`crate::expectation`] for an observable mean.
/// `d` is in `1..=MAX_DIM`; `rho` has exactly `d*d` finite row-major entries.
/// Purity is dimensionless for a dimensionless normalized state.
/// No Hermiticity, positivity, or normalization is checked; the result is `re Tr(rho rho)`,
/// not a squared Frobenius norm for arbitrary non-Hermitian inputs.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `d` outside `1..=MAX_DIM`, or `rho` with a length
/// other than `d*d` or a non-finite entry, checked in argument order.
///
/// # Examples
///
/// ```
/// use ricemath_lindblad::{Complex, purity_of};
/// let z = Complex::<f64>::zero();
/// let mixed = [Complex::real(0.5), z, z, Complex::real(0.5)];
/// let purity = purity_of(2, &mixed).unwrap();
/// assert_eq!(purity.to_bits(), 0.5_f64.to_bits());
/// ```
///
/// # See also
///
/// [`crate::trace_of`] checks normalization; [`crate::hermiticity_defect`] measures
/// Hermiticity drift before interpreting purity as a state diagnostic.
pub fn purity_of<T: Float>(d: usize, rho: &[Complex<T>]) -> Result<T, Error> {
    check_range("d", d, 1, MAX_DIM)?;
    check_values("rho", rho, d * d)?;
    let mut sum = Complex::zero();
    for i in 0..d {
        for j in 0..d {
            sum = sum + get(rho, i * d + j) * get(rho, j * d + i);
        }
    }
    Ok(sum.re)
}

/// Returns ascending eigenvalues of a Hermitian matrix by cyclic Jacobi rotations.
///
/// # Usage
/// `a` has `d*d` entries, `out` needs `d`, and `work` needs `d*d` entries.
/// The C7 lower triangle and real diagonal define the matrix; tails are untouched.
///
/// # Errors
/// Invalid `d`, non-Hermitian `a`, short `out`, then short `work`, in that order.
/// Returns [`Error::NoValue`] on nonconvergence after 64 sweeps or overflow.
///
/// # Examples
/// ```
/// use ricemath_lindblad::{Complex, observe::hermitian_eigenvalues};
/// let mut out = [0.0_f64];
/// hermitian_eigenvalues(1, &[Complex::real(2.0)], &mut out, &mut [Complex::zero()])?;
/// assert_eq!(out[0].to_bits(), 2.0_f64.to_bits());
/// # Ok::<(), ricemath_lindblad::Error>(())
/// ```
///
/// # See also
/// [`von_neumann_entropy`], [`trace_distance`].
pub fn hermitian_eigenvalues<T: Float>(
    d: usize,
    a: &[Complex<T>],
    out: &mut [T],
    work: &mut [Complex<T>],
) -> Result<(), Error> {
    check_range("d", d, 1, MAX_DIM)?;
    check_hermitian("a", d, a)?;
    check_room("out", out.len(), d)?;
    check_room("work", work.len(), d * d)?;
    for (i, z) in work.iter_mut().take(d * d).enumerate() {
        *z = herm_at(a, d, i / d, i % d);
    }
    jacobi(d, work)?;
    for i in 0..d {
        let v = get(work, i * d + i).re;
        let mut j = i;
        while j > 0 && get(out, j - 1) > v {
            set(out, j, get(out, j - 1));
            j -= 1;
        }
        set(out, j, v);
    }
    Ok(())
}

fn jacobi<T: Float>(d: usize, a: &mut [Complex<T>]) -> Result<(), Error> {
    let scale = a
        .iter()
        .take(d * d)
        .fold(T::ZERO, |m, z| m.max(z.max_part()));
    if scale <= T::ZERO {
        return Ok(());
    }
    let mut norm = T::ZERO;
    for z in a.iter_mut().take(d * d) {
        *z = z.div_real(scale);
        norm = norm.hypot(z.abs());
    }
    for sweep in 0..=64 {
        let mut off = T::ZERO;
        for p in 0..d {
            for q in 0..d {
                if p != q {
                    off = off.hypot(get(a, p * d + q).abs());
                }
            }
        }
        if off <= T::EPSILON * norm {
            for i in 0..d {
                let v = get(a, i * d + i).re * scale;
                if !v.is_finite() {
                    return Err(Error::NoValue {
                        reason: "eigenvalue overflow",
                    });
                }
                set(a, i * d + i, Complex::real(v));
            }
            return Ok(());
        }
        if sweep == 64 {
            break;
        }
        for p in 0..d {
            for q in p + 1..d {
                let apq = get(a, p * d + q);
                let b = apq.abs();
                if b <= T::ZERO {
                    continue;
                }
                let phase = apq.div_real(b);
                let app = get(a, p * d + p).re;
                let aqq = get(a, q * d + q).re;
                let delta = (aqq - app) * T::HALF;
                // Equivalent to sign(z)/(|z|+hypot(1,z)); avoids forming a large z.
                let t = b / (delta.abs() + delta.hypot(b));
                let t = if delta < T::ZERO { -t } else { t };
                let c = T::ONE / T::ONE.hypot(t);
                let s = t * c;
                // U = [[c, s phase], [-s conj(phase), c]]; replace A with U^* A U.
                for k in 0..d {
                    if k != p && k != q {
                        let x = get(a, k * d + p);
                        let y = get(a, k * d + q);
                        let xp = x.scale(c) - (y * phase.conj()).scale(s);
                        let yq = (x * phase).scale(s) + y.scale(c);
                        set(a, k * d + p, xp);
                        set(a, p * d + k, xp.conj());
                        set(a, k * d + q, yq);
                        set(a, q * d + k, yq.conj());
                    }
                }
                set(a, p * d + p, Complex::real(app - t * b));
                set(a, q * d + q, Complex::real(aqq + t * b));
                set(a, p * d + q, Complex::zero());
                set(a, q * d + p, Complex::zero());
            }
        }
    }
    Err(Error::NoValue {
        reason: "Jacobi sweep limit",
    })
}

/// Computes `-sum(lambda ln lambda)` over positive eigenvalues, in natural units.
///
/// # Usage
/// `rho` is Hermitian with `d*d` entries; `work` needs `d*d+d` entries.
/// Positivity and unit trace are the caller's responsibility; negative eigenvalues are skipped.
///
/// # Errors
/// Checks `d`, Hermitian `rho`, then workspace. Jacobi failure or overflow gives `NoValue`.
///
/// # Examples
/// ```
/// use ricemath_lindblad::{Complex, observe::von_neumann_entropy};
/// let s = von_neumann_entropy(1, &[Complex::real(1.0_f64)], &mut [Complex::zero(); 2])?;
/// assert!(s.abs() < 1e-15);
/// # Ok::<(), ricemath_lindblad::Error>(())
/// ```
///
/// # See also
/// [`hermitian_eigenvalues`], [`trace_distance`].
pub fn von_neumann_entropy<T: Float>(
    d: usize,
    rho: &[Complex<T>],
    work: &mut [Complex<T>],
) -> Result<T, Error> {
    check_range("d", d, 1, MAX_DIM)?;
    check_hermitian("rho", d, rho)?;
    check_room("work", work.len(), d * d + d)?;
    for (i, z) in work.iter_mut().take(d * d).enumerate() {
        *z = herm_at(rho, d, i / d, i % d);
    }
    jacobi(d, work)?;
    let mut sum = T::ZERO;
    for i in 0..d {
        let v = get(work, i * d + i).re;
        if v > T::ZERO {
            sum = sum - v * v.ln();
        }
    }
    sum.is_finite().then_some(sum).ok_or(Error::NoValue {
        reason: "spectral sum overflow",
    })
}

/// Computes half the sum of absolute eigenvalues of `rho - sigma`.
///
/// # Usage
/// Both states have `d*d` Hermitian entries; `work` needs `d*d+d` entries.
/// For normalized positive states the result lies in `[0,1]`.
///
/// # Errors
/// Checks `d`, `rho`, `sigma`, then workspace. Overflow or Jacobi failure gives `NoValue`.
///
/// # Examples
/// ```
/// use ricemath_lindblad::{Complex, observe::trace_distance};
/// let rho = [Complex::real(1.0_f64)];
/// let d = trace_distance(1, &rho, &rho, &mut [Complex::zero(); 2])?;
/// assert!(d.abs() < 1e-15);
/// # Ok::<(), ricemath_lindblad::Error>(())
/// ```
///
/// # See also
/// [`hermitian_eigenvalues`], [`von_neumann_entropy`].
pub fn trace_distance<T: Float>(
    d: usize,
    rho: &[Complex<T>],
    sigma: &[Complex<T>],
    work: &mut [Complex<T>],
) -> Result<T, Error> {
    check_range("d", d, 1, MAX_DIM)?;
    check_hermitian("rho", d, rho)?;
    check_hermitian("sigma", d, sigma)?;
    check_room("work", work.len(), d * d + d)?;
    for i in 0..d {
        for j in 0..d {
            let z = herm_at(rho, d, i, j) - herm_at(sigma, d, i, j);
            if !z.is_finite() {
                return Err(Error::NoValue {
                    reason: "state difference overflow",
                });
            }
            set(work, i * d + j, z);
        }
    }
    jacobi(d, work)?;
    let mut sum = T::ZERO;
    for i in 0..d {
        sum = sum + get(work, i * d + i).re.abs() * T::HALF;
    }
    sum.is_finite().then_some(sum).ok_or(Error::NoValue {
        reason: "spectral sum overflow",
    })
}
