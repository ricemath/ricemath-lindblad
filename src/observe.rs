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
//! Hermitian spectra, entropy and trace distance use cyclic Jacobi and the C7 matrix view.

use crate::complex::Complex;
use crate::error::{Error, check_hermitian, check_range, check_room, check_values};
use crate::float::Float;
use crate::matrix::{get, herm_at, set};
use crate::types::MAX_DIM;

/// Computes the mean of a measurement matrix in a state.
/// Use it to predict a measurement average.
///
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
///
/// Use [`trace_of`] to check the state's normalization.
/// Reading: [Wikipedia: Expectation value (quantum mechanics)](https://en.wikipedia.org/wiki/Expectation_value_(quantum_mechanics)).
///
/// # Notes
/// f32: the same sums in single precision; errors scale with the f32 epsilon.
/// Provenance: no text was read for this item; it is the formula above, with no citation.
///
/// # References
///
/// - Nielsen, M. A. and Chuang, I. L. (2000), Quantum Computation and Quantum Information, Cambridge University Press. Role: see-also. Locator: missing. Read: none.
///
/// Method: `docs/methods/observe.md#expectation`.
/// Status: complete.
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
    crate::generator::check_result(1, core::slice::from_ref(&sum))?;
    Ok(sum)
}

/// Sums the diagonal entries of a matrix.
/// Use it to check density-matrix normalization.
///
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
///
/// Use [`hermiticity_defect`] to also check symmetry after evolution.
/// Reading: [Wikipedia: Trace (linear algebra)](https://en.wikipedia.org/wiki/Trace_(linear_algebra)).
///
/// # Notes
/// f32: the same sum in single precision; errors scale with the f32 epsilon.
/// Provenance: no text was read for this item; it is the formula above, with no citation.
///
/// # References
///
/// No outside source is needed: it is a definition or simple helper.
/// Method: `docs/methods/observe.md#trace_of`.
/// Status: complete.
pub fn trace_of<T: Float>(d: usize, a: &[Complex<T>]) -> Result<Complex<T>, Error> {
    check_range("d", d, 1, MAX_DIM)?;
    check_values("a", a, d * d)?;
    let mut sum = Complex::zero();
    for i in 0..d {
        sum = sum + get(a, i * d + i);
    }
    crate::generator::check_result(1, core::slice::from_ref(&sum))?;
    Ok(sum)
}

/// Measures the largest mismatch from conjugate symmetry.
/// Use it to check whether numerical evolution has drifted from Hermiticity.
///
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
///
/// Use [`trace_of`] to check normalization as well.
/// Reading: [Wikipedia: Hermitian matrix](https://en.wikipedia.org/wiki/Hermitian_matrix).
///
/// # Notes
/// f32: the same operations in single precision.
/// Provenance: no text was read for this item; it is the formula above, with no citation.
///
/// # References
///
/// No outside source is needed: it is a definition or simple helper.
/// Method: `docs/methods/observe.md#hermiticity_defect`.
/// Status: complete.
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

/// Computes a measure of how mixed a state is.
/// Use it to distinguish a pure state from a mixture.
///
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
///
/// Use [`von_neumann_entropy`] to measure mixedness through entropy.
/// Reading: [Wikipedia: Purity (quantum mechanics)](https://en.wikipedia.org/wiki/Purity_(quantum_mechanics)).
///
/// # Notes
/// f32: the same sum in single precision; errors scale with the f32 epsilon.
/// Provenance: no text was read for this item; it is the formula above, with no citation.
///
/// # References
///
/// No outside source is needed: it is a definition or simple helper.
/// Method: `docs/methods/observe.md#purity_of`.
/// Status: complete.
pub fn purity_of<T: Float>(d: usize, rho: &[Complex<T>]) -> Result<T, Error> {
    check_range("d", d, 1, MAX_DIM)?;
    check_values("rho", rho, d * d)?;
    let mut sum = Complex::zero();
    for i in 0..d {
        for j in 0..d {
            sum = sum + get(rho, i * d + j) * get(rho, j * d + i);
        }
    }
    crate::generator::check_result(1, core::slice::from_ref(&sum))?;
    Ok(sum.re)
}

const NO_SPECTRUM: Error = Error::NoValue {
    reason: "spectral overflow or nonconvergence",
};
/// Computes the sorted spectrum of a Hermitian matrix.
/// Use it to inspect energy levels or state eigenvalues without eigenvectors.
///
/// # Usage
/// Ascending cyclic-Jacobi eigenvalues: `a` has `d*d` C7 Hermitian entries; `out` needs `d`, `work` needs `d*d`; tails are untouched.
/// # Errors
/// Checks `d`, Hermitian `a`, `out`, then `work`; overflow or 64-sweep failure gives `NoValue`.
/// # Examples
/// The spectrum of the one-dimensional matrix `[2]` is `[2]`.
/// ```
/// use ricemath_lindblad::{Complex, observe::hermitian_eigenvalues};
/// let mut out = [0.0_f64];
/// hermitian_eigenvalues(1, &[Complex::real(2.0)], &mut out, &mut [Complex::zero()]).unwrap();
/// assert_eq!(out[0].to_bits(), 2.0_f64.to_bits());
/// ```
/// # See also
/// [`von_neumann_entropy`], [`trace_distance`].
///
/// Use [`hermitian_eigensystem`] to also obtain the eigenvectors.
/// Reading: [Wikipedia: Jacobi eigenvalue algorithm](https://en.wikipedia.org/wiki/Jacobi_eigenvalue_algorithm).
///
/// # Notes
/// Units: the eigenvalues have the unit of `a`. f32: the same algorithm in single
/// precision; the stop test uses the f32 epsilon.
/// Provenance: no text was read for this item; the cyclic Jacobi method is written from
/// its plain definition, with no citation.
///
/// # References
///
/// - Golub, G. H. and Van Loan, C. F. (2013), Matrix Computations, Johns Hopkins University Press. Role: algorithm. Locator: missing. Read: none.
///
/// Method: `docs/methods/observe.md#hermitian_eigenvalues`.
/// Status: open: algorithm (cyclic Jacobi); Golub and Van Loan was not read (read: none).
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
    jacobi(d, work, None)?;
    for (i, v) in out.iter_mut().take(d).enumerate() {
        *v = get(work, i * d + i).re;
    }
    let (values, _) = out.split_at_mut(d);
    values.sort_unstable_by(|a, b| a.partial_cmp(b).unwrap_or(core::cmp::Ordering::Equal));
    Ok(())
}
fn jacobi<T: Float>(
    d: usize,
    a: &mut [Complex<T>],
    mut vectors: Option<&mut [Complex<T>]>,
) -> Result<(), Error> {
    if let Some(v) = vectors.as_deref_mut() {
        for (i, z) in v.iter_mut().take(d * d).enumerate() {
            *z = Complex::real(if i / d == i % d { T::ONE } else { T::ZERO });
        }
    }
    let scale = a
        .iter()
        .take(d * d)
        .fold(T::MIN_POSITIVE, |m, z| m.max(z.max_part()));
    let norm = a.iter_mut().take(d * d).fold(T::ZERO, |n, z| {
        *z = z.div_real(scale);
        n.hypot(z.abs())
    });
    for sweep in 0..=64 {
        let off = a
            .iter()
            .enumerate()
            .filter(|(i, _)| *i < d * d && i / d != i % d)
            .fold(T::ZERO, |n, (_, z)| n.hypot(z.abs()));
        if off <= T::EPSILON * norm {
            for i in 0..d {
                let v = get(a, i * d + i).re * scale;
                if !v.is_finite() {
                    return Err(NO_SPECTRUM);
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
                let (app, aqq) = (get(a, p * d + p).re, get(a, q * d + q).re);
                let delta = (aqq - app) * T::HALF;
                // Equivalent to sign(z)/(|z|+hypot(1,z)); avoids forming a large z.
                let t = b / (delta.abs() + delta.hypot(b));
                let t = if delta < T::ZERO { -t } else { t };
                let c = T::ONE / T::ONE.hypot(t);
                let s = t * c;
                // U = [[c, s phase], [-s conj(phase), c]]; replace A with U^* A U.
                if let Some(v) = vectors.as_deref_mut() {
                    for k in 0..d {
                        let x = get(v, k * d + p);
                        let y = get(v, k * d + q);
                        // V U: column p = c Vp - s conj(phase) Vq, column q = s phase Vp + c Vq.
                        set(v, k * d + p, x.scale(c) - (y * phase.conj()).scale(s));
                        set(v, k * d + q, (x * phase).scale(s) + y.scale(c));
                    }
                }
                for k in (0..d).filter(|k| *k != p && *k != q) {
                    let x = get(a, k * d + p);
                    let y = get(a, k * d + q);
                    for (j, v) in [
                        (p, x.scale(c) - (y * phase.conj()).scale(s)),
                        (q, (x * phase).scale(s) + y.scale(c)),
                    ] {
                        set(a, k * d + j, v);
                        set(a, j * d + k, v.conj());
                    }
                }
                set(a, p * d + p, Complex::real(app - t * b));
                set(a, q * d + q, Complex::real(aqq + t * b));
                set(a, p * d + q, Complex::zero());
                set(a, q * d + p, Complex::zero());
            }
        }
    }
    Err(NO_SPECTRUM)
}
/// Computes the natural-logarithm entropy of a density matrix.
/// Use it to quantify how mixed a physical state is.
///
/// # Usage
/// Natural entropy `-sum(v ln v)` for `v>0`: `rho` has `d*d` C7 Hermitian entries, `work` needs `d*d+d`; positivity/unit trace are unchecked.
/// # Errors
/// Checks `d`, Hermitian `rho`, then workspace. Jacobi failure or overflow gives `NoValue`.
/// # Examples
/// A one-dimensional unit state has entropy zero.
/// ```
/// use ricemath_lindblad::{Complex, observe::von_neumann_entropy};
/// let s = von_neumann_entropy(1, &[Complex::one()], &mut [Complex::<f64>::zero(); 2]).unwrap();
/// assert_eq!(s.to_bits(), 0.0_f64.to_bits());
/// ```
/// # See also
/// [`hermitian_eigenvalues`], [`trace_distance`].
///
/// Use [`purity_of`] to obtain another measure of mixedness.
/// Reading: [Wikipedia: Von Neumann entropy](https://en.wikipedia.org/wiki/Von_Neumann_entropy).
///
/// # Notes
/// Units: dimensionless, in nats (natural logarithm). f32: the same algorithm in single
/// precision.
/// Provenance: no text was read for this item; it is the formula above, with no citation.
///
/// # References
///
/// - Nielsen, M. A. and Chuang, I. L. (2000), Quantum Computation and Quantum Information, Cambridge University Press. Role: see-also. Locator: missing. Read: none.
///
/// Method: `docs/methods/observe.md#von_neumann_entropy`.
/// Status: complete.
pub fn von_neumann_entropy<T: Float>(
    d: usize,
    rho: &[Complex<T>],
    work: &mut [Complex<T>],
) -> Result<T, Error> {
    check_range("d", d, 1, MAX_DIM)?;
    check_hermitian("rho", d, rho)?;
    check_room("work", work.len(), d * d + d)?;
    let mut out = [T::ZERO; MAX_DIM];
    hermitian_eigenvalues(d, rho, &mut out, work)?;
    let sum = out
        .iter()
        .filter(|v| **v > T::ZERO)
        .fold(T::ZERO, |s, v| s - *v * v.ln());
    sum.is_finite().then_some(sum).ok_or(NO_SPECTRUM)
}
/// Computes the trace distance between two Hermitian states.
/// Use it to measure how distinguishable two physical states are.
///
/// # Usage
/// Half the absolute eigenvalue sum of `rho-sigma`; each state has `d*d` C7 Hermitian entries; `work` needs `d*d+d`; density-state distance is in `[0,1]`.
/// # Errors
/// Checks `d`, `rho`, `sigma`, then workspace. Overflow or Jacobi failure gives `NoValue`.
/// # Examples
/// Identical states have distance zero.
/// ```
/// use ricemath_lindblad::{Complex, observe::trace_distance};
/// let z = Complex::<f64>::zero();
/// let rho = [Complex::real(0.5), z, z, Complex::real(0.5)];
/// let t = trace_distance(2, &rho, &rho, &mut [z; 6]).unwrap();
/// assert_eq!(t.to_bits(), 0.0_f64.to_bits());
/// ```
/// # See also
/// [`hermitian_eigenvalues`], [`von_neumann_entropy`].
///
/// Use [`state_fidelity`] to compare their overlap instead.
/// Reading: [Wikipedia: Trace distance](https://en.wikipedia.org/wiki/Trace_distance).
///
/// # Notes
/// Units: dimensionless for dimensionless states. f32: the same algorithm in single precision.
/// Provenance: no text was read for this item; it is the formula above, with no citation.
///
/// # References
///
/// - Nielsen, M. A. and Chuang, I. L. (2000), Quantum Computation and Quantum Information, Cambridge University Press. Role: see-also. Locator: missing. Read: none.
///
/// Method: `docs/methods/observe.md#trace_distance`.
/// Status: complete.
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
    for (i, z) in work.iter_mut().take(d * d).enumerate() {
        *z = herm_at(rho, d, i / d, i % d) - herm_at(sigma, d, i / d, i % d);
        if !z.is_finite() {
            return Err(NO_SPECTRUM);
        }
    }
    jacobi(d, work, None)?;
    let sum = work
        .iter()
        .take(d * d)
        .step_by(d + 1)
        .fold(T::ZERO, |s, v| s + v.re.abs() * T::HALF);
    sum.is_finite().then_some(sum).ok_or(NO_SPECTRUM)
}
/// Computes sorted eigenvalues and their eigenvectors for a Hermitian matrix.
/// Use it to obtain both levels and their state directions.
///
/// # Usage
/// Ascending Hermitian eigenvalues and orthonormal eigenvectors in columns of a row-major matrix.
/// C7 Hermitian `a` needs `d*d` entries, `values` needs `d`, `vectors`/`work` need `d*d`.
/// Tails are untouched; the C7 lower triangle is used.
/// # Errors
/// Checks `d`, `a`, `values`, `vectors`, then `work`. Spectral overflow or nonconvergence gives `NoValue`.
/// # Examples
/// The eigensystem of `[2]` is the eigenvalue `[2]` and vector `[1]`.
/// ```
/// use ricemath_lindblad::{Complex, observe::hermitian_eigensystem};
/// let (mut values, mut vectors) = ([0.0_f64], [Complex::zero()]);
/// hermitian_eigensystem(1, &[Complex::real(2.0)], &mut values, &mut vectors,
///     &mut [Complex::zero()]).unwrap();
/// assert_eq!(values[0].to_bits(), 2.0_f64.to_bits());
/// assert_eq!(vectors[0].re.to_bits(), 1.0_f64.to_bits());
/// ```
/// # See also
/// [`hermitian_eigenvalues`], [`state_fidelity`].
///
/// Use [`hermitian_eigenvalues`] to obtain only the spectrum.
/// Reading: [Wikipedia: Jacobi eigenvalue algorithm](https://en.wikipedia.org/wiki/Jacobi_eigenvalue_algorithm).
///
/// # Notes
/// Units: the eigenvalues have the unit of `a`; the eigenvectors are dimensionless.
/// f32: the same algorithm in single precision; the stop test uses the f32 epsilon.
/// Provenance: no text was read for this item; the cyclic Jacobi method is written from
/// its plain definition, with no citation.
///
/// # References
///
/// - Golub, G. H. and Van Loan, C. F. (2013), Matrix Computations, Johns Hopkins University Press. Role: algorithm. Locator: missing. Read: none.
///
/// Method: `docs/methods/observe.md#hermitian_eigensystem`.
/// Status: open: algorithm (cyclic Jacobi with vectors); Golub and Van Loan was not read (read: none).
pub fn hermitian_eigensystem<T: Float>(
    d: usize,
    a: &[Complex<T>],
    values: &mut [T],
    vectors: &mut [Complex<T>],
    work: &mut [Complex<T>],
) -> Result<(), Error> {
    check_range("d", d, 1, MAX_DIM)?;
    check_hermitian("a", d, a)?;
    check_room("values", values.len(), d)?;
    check_room("vectors", vectors.len(), d * d)?;
    check_room("work", work.len(), d * d)?;
    for (i, z) in work.iter_mut().take(d * d).enumerate() {
        *z = herm_at(a, d, i / d, i % d);
    }
    jacobi(d, work, Some(vectors))?;
    for (i, v) in values.iter_mut().take(d).enumerate() {
        *v = get(work, i * d + i).re;
    }
    for i in 1..d {
        let mut j = i;
        while j > 0 && get(values, j) < get(values, j - 1) {
            values.swap(j, j - 1);
            for k in 0..d {
                vectors.swap(k * d + j, k * d + j - 1);
            }
            j -= 1;
        }
    }
    Ok(())
}
/// Computes the squared overlap measure for two density matrices.
/// Use it to compare how close two physical states are.
///
/// # Usage
/// Squared Uhlmann fidelity `(Tr sqrt(sqrt(rho) sigma sqrt(rho)))^2`.
/// Inputs have exactly `d*d` finite C7 Hermitian entries; `work` needs `4*d*d` entries.
/// Positivity/unit trace are unchecked; negative eigenvalues are clamped before square roots.
/// C7 lower triangles and real diagonals are used; tails are untouched.
/// # Errors
/// Checks `d`, `rho`, `sigma`, then `work`. Non-finite results or Jacobi failure give `NoValue`.
/// # Examples
/// Two identical normalized states have fidelity one.
/// ```
/// use ricemath_lindblad::{Complex, observe::state_fidelity};
/// let rho = [Complex::<f64>::one()];
/// let f = state_fidelity(1, &rho, &rho, &mut [Complex::zero(); 4]).unwrap();
/// assert_eq!(f.to_bits(), 1.0_f64.to_bits());
/// ```
/// # See also
/// [`hermitian_eigensystem`], [`trace_distance`].
///
/// Use [`trace_distance`] to compare distinguishability instead.
/// Reading: [Wikipedia: Fidelity of quantum states](https://en.wikipedia.org/wiki/Fidelity_of_quantum_states).
///
/// # Notes
/// Units: dimensionless for dimensionless states. f32: the same algorithm in single precision.
/// Provenance: no text was read for this item; it is the formula above, with no citation.
///
/// # References
///
/// No outside source is needed: it is a definition or simple helper.
/// Method: `docs/methods/observe.md#state_fidelity`.
/// Status: open: published formula (Uhlmann, Jozsa); the sources are not in the register and were not read.
pub fn state_fidelity<T: Float>(
    d: usize,
    rho: &[Complex<T>],
    sigma: &[Complex<T>],
    work: &mut [Complex<T>],
) -> Result<T, Error> {
    check_range("d", d, 1, MAX_DIM)?;
    check_hermitian("rho", d, rho)?;
    check_hermitian("sigma", d, sigma)?;
    let n = d * d;
    check_room("work", work.len(), 4 * n)?;
    let (v, rest) = work.split_at_mut(n);
    let (r, rest) = rest.split_at_mut(n);
    let (temp, a) = rest.split_at_mut(n);
    let mut values = [T::ZERO; MAX_DIM];
    hermitian_eigensystem(d, rho, &mut values, v, a)?;
    for (index, z) in r.iter_mut().enumerate() {
        let (i, j) = (index / d, index % d);
        *z = (0..d).fold(Complex::zero(), |s, k| {
            s + (get(v, i * d + k) * get(v, j * d + k).conj())
                .scale(get(&values, k).max(T::ZERO).sqrt())
        });
    }
    for (index, z) in temp.iter_mut().enumerate() {
        let (i, j) = (index / d, index % d);
        *z = (0..d).fold(Complex::zero(), |s, k| {
            s + get(r, i * d + k) * herm_at(sigma, d, k, j)
        });
    }
    for i in 0..d {
        for j in 0..=i {
            let sum = (0..d).fold(Complex::zero(), |s, k| {
                s + get(temp, i * d + k) * get(r, k * d + j)
            });
            let sum = sum.is_finite().then_some(sum).ok_or(NO_SPECTRUM)?;
            let sum = if i == j { Complex::real(sum.re) } else { sum };
            set(a, i * d + j, sum);
            set(a, j * d + i, sum.conj());
        }
    }
    jacobi(d, a, None)?;
    let sum = (0..d).fold(T::ZERO, |s, i| s + get(a, i * d + i).re.max(T::ZERO).sqrt());
    let f = sum * sum;
    f.is_finite().then_some(f).ok_or(NO_SPECTRUM)
}
