//! Batch functions: slices in, slices out, for the closed forms of one qubit.
//!
//! Each `<name>_batch` function runs the scalar function `<name>` for every lane. A lane gives the
//! same bits as the scalar function for that element. Lanes run in chunks of at most 64 on the
//! stack; the functions do not allocate. A wrong slice length gives [`BatchError::Length`] and
//! writes nothing. A lane with invalid input gives [`BatchError::Lane`] after all lanes ran; that
//! lane writes nothing, and the other lanes are complete.
//!
//! Chosen: `bloch_state`, `bloch_vector` and `driven_qubit_steady_state` (a fixed sequence of
//! add, multiply and divide). Left out: `qubit_relaxation` and `qubit_thermal_relaxation` (time is
//! in exp, sin and cos), `thermal_state` and `coherent_ket` (exp and pow), and all functions with a
//! matrix solve, an eigen search or a step loop (`steady_state`, `hermitian_eigenvalues`,
//! `evolve_*`), which stop early or are too long for one lane.

mod kernel;

#[cfg(all(feature = "simd", target_arch = "x86_64"))]
pub(crate) use kernel::avx2;
#[cfg(all(feature = "simd", any(target_arch = "x86_64", target_arch = "aarch64")))]
pub(crate) use kernel::is_f64;
#[cfg(all(feature = "simd", target_arch = "aarch64"))]
pub(crate) use kernel::neon;
pub use kernel::{batch_kernel, force_scalar_kernel};

use crate::complex::Complex;
use crate::error::Error;
use crate::float::Float;
use crate::qubit::{bloch_state, bloch_vector, driven_qubit_steady_state};

/// The error of a batch function.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum BatchError {
    /// A slice has the wrong length. Nothing was written.
    Length {
        /// The argument name.
        name: &'static str,
        /// The length that the call needs.
        expected: usize,
        /// The length that the call got.
        actual: usize,
    },
    /// The first lane with an error, and the error of the scalar function for it.
    Lane {
        /// The index of the lane.
        index: usize,
        /// The error of the scalar function.
        error: Error,
    },
}

fn want(name: &'static str, expected: usize, actual: usize) -> Result<(), BatchError> {
    if expected == actual {
        Ok(())
    } else {
        Err(BatchError::Length {
            name,
            expected,
            actual,
        })
    }
}

fn finish(failed: Option<(usize, Error)>, skipped: usize) -> Result<(), BatchError> {
    failed.map_or(Ok(()), |(i, error)| {
        Err(BatchError::Lane {
            index: i + skipped,
            error,
        })
    })
}

/// Builds a qubit density matrix for every lane of coordinates.
/// Use it to prepare many independent qubit states.
///
/// Writes [`bloch_state`] for each lane: lane `i` is `out[4*i..4*i+4]`.
///
/// # Errors
///
/// [`BatchError::Length`] when `y` or `z` is not as long as `x`, or `out` is not four times as long.
/// [`BatchError::Lane`] with the [`Error`] of `bloch_state` for the first invalid lane.
///
/// # Usage
///
/// Pass one slice for each argument and an output of four entries for each lane.
///
/// # Examples
///
/// ```
/// use ricemath_lindblad::{batch::bloch_state_batch, Complex};
/// let mut out = [Complex::<f64>::zero(); 4];
/// bloch_state_batch(&[0.0], &[0.0], &[-1.0], &mut out).unwrap();
/// assert_eq!(out[0].re.to_bits(), 1.0_f64.to_bits());
/// ```
///
/// # See also
///
/// [`bloch_state`]
///
/// Use [`bloch_state`] to prepare a single state.
/// Reading: [Wikipedia: Bloch sphere](https://en.wikipedia.org/wiki/Bloch_sphere).
///
///
/// # References
///
/// Same calculation as `bloch_state`.
/// Status: complete.
pub fn bloch_state_batch<T: Float>(
    x: &[T],
    y: &[T],
    z: &[T],
    out: &mut [Complex<T>],
) -> Result<(), BatchError> {
    want("y", x.len(), y.len())?;
    want("z", x.len(), z.len())?;
    want("out", x.len() * 4, out.len())?;
    let done = kernel::fast_state(x, y, z, out);
    let lanes = x
        .iter()
        .zip(y)
        .zip(z)
        .zip(out.chunks_exact_mut(4))
        .skip(done);
    finish(
        kernel::run(lanes, |(((a, b), c), o)| bloch_state(*a, *b, *c, o)),
        done,
    )
}

/// Converts each qubit matrix into three real coordinates.
/// Use it to inspect many independent qubit states.
///
/// Writes [`bloch_vector`] for each lane: `rho` has four entries per lane and `out` has three.
///
/// # Errors
///
/// [`BatchError::Length`] when `out` is not a multiple of three long, or `rho` is not four
/// entries per lane of `out`. [`BatchError::Lane`] with the [`Error`] of `bloch_vector` for the
/// first invalid lane.
///
/// # Usage
///
/// Pass four entries of `rho` and three of `out` for each lane.
///
/// # Examples
///
/// ```
/// use ricemath_lindblad::{batch::bloch_vector_batch, Complex};
/// let rho = [Complex::<f64>::real(1.0), Complex::zero(), Complex::zero(), Complex::zero()];
/// let mut out = [0.0_f64; 3];
/// bloch_vector_batch(&rho, &mut out).unwrap();
/// assert_eq!(out[2].to_bits(), (-1.0_f64).to_bits());
/// ```
///
/// # See also
///
/// [`bloch_vector`]
///
/// Use [`bloch_vector`] to convert a single state.
/// Reading: [Wikipedia: Bloch sphere](https://en.wikipedia.org/wiki/Bloch_sphere).
///
///
/// # References
///
/// Same calculation as `bloch_vector`.
/// Status: complete.
pub fn bloch_vector_batch<T: Float>(rho: &[Complex<T>], out: &mut [T]) -> Result<(), BatchError> {
    want("out", out.len() / 3 * 3, out.len())?;
    want("rho", out.len() / 3 * 4, rho.len())?;
    let done = kernel::fast_vector(rho, out);
    let lanes = rho.chunks_exact(4).zip(out.chunks_exact_mut(3)).skip(done);
    finish(kernel::run(lanes, |(r, o)| bloch_vector(r, o)), done)
}

/// Computes a driven qubit's settled state in every lane.
/// Use it to compare many independent drive and decay settings.
///
/// Writes [`driven_qubit_steady_state`] for each lane: lane `i` is `out[4*i..4*i+4]`.
///
/// # Errors
///
/// [`BatchError::Length`] when `detuning`, `gamma1` or `gamma_phi` is not as long as `omega_rabi`,
/// or `out` is not four times as long. [`BatchError::Lane`] with the [`Error`] of
/// `driven_qubit_steady_state` for the first invalid lane.
///
/// # Usage
///
/// Pass one slice for each argument and an output of four entries for each lane.
///
/// # Examples
///
/// ```
/// use ricemath_lindblad::{batch::driven_qubit_steady_state_batch, Complex};
/// let mut out = [Complex::<f64>::zero(); 4];
/// driven_qubit_steady_state_batch(&[0.0], &[1.0], &[1.0], &[0.5], &mut out).unwrap();
/// assert_eq!(out[0].re.to_bits(), 1.0_f64.to_bits());
/// ```
///
/// # See also
///
/// [`driven_qubit_steady_state`]
///
/// Use [`driven_qubit_steady_state`] to solve a single set of parameters.
/// Reading: [Wikipedia: Bloch equations](https://en.wikipedia.org/wiki/Bloch_equations).
///
///
/// # References
///
/// Same calculation as `driven_qubit_steady_state`.
/// Status: open: same as `driven_qubit_steady_state`, which is open.
pub fn driven_qubit_steady_state_batch<T: Float>(
    omega_rabi: &[T],
    detuning: &[T],
    gamma1: &[T],
    gamma_phi: &[T],
    out: &mut [Complex<T>],
) -> Result<(), BatchError> {
    let n = omega_rabi.len();
    want("detuning", n, detuning.len())?;
    want("gamma1", n, gamma1.len())?;
    want("gamma_phi", n, gamma_phi.len())?;
    want("out", n * 4, out.len())?;
    let done = kernel::fast_driven(omega_rabi, detuning, gamma1, gamma_phi, out);
    for (index, lane) in out.chunks_exact(4).take(done).enumerate() {
        crate::generator::check_result(4, lane)
            .map_err(|error| BatchError::Lane { index, error })?;
    }
    let lanes = omega_rabi
        .iter()
        .zip(detuning)
        .zip(gamma1)
        .zip(gamma_phi)
        .zip(out.chunks_exact_mut(4))
        .skip(done);
    finish(
        kernel::run(lanes, |((((w, d), g), p), o)| {
            driven_qubit_steady_state(*w, *d, *g, *p, o)
        }),
        done,
    )
}

#[rustfmt::skip]
#[path = "generated/batch.rs"]
mod forms;
pub use forms::*;
