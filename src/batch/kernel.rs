//! The lane kernel of the batch functions: the scalar kernel, in chunks of at most 64 lanes.

use core::sync::atomic::{AtomicBool, Ordering};

#[cfg(any(
    all(feature = "simd", target_arch = "x86_64"),
    all(feature = "simd", target_arch = "aarch64")
))]
use crate::float::Float;

/// The most lanes in one chunk.
pub(crate) const CHUNK: usize = 64;

/// Reports which implementation runs the batch calculations.
/// Use it to inspect the selected batch kernel.
///
/// Names the kernel that runs the batch functions.
///
/// # Usage
///
/// Call it to see which kernel runs the batch functions.
///
/// # Examples
///
/// ```
/// let kernel = ricemath_lindblad::batch::batch_kernel();
/// assert!(matches!(kernel, "scalar" | "avx2" | "neon"));
/// ```
///
/// # See also
///
/// [`bloch_state_batch`](super::bloch_state_batch)
///
/// Use [`super::bloch_state_batch`] to calculate a batch of qubit states.
/// Reading: [Wikipedia: SIMD](https://en.wikipedia.org/wiki/SIMD).
///
///
/// # References
///
/// No outside source is needed: it is a definition or simple helper.
/// Method: `docs/methods/kernel.md#batch_kernel`.
/// Status: complete.
#[must_use]
pub fn batch_kernel() -> &'static str {
    if avx2() {
        "avx2"
    } else if neon() {
        "neon"
    } else {
        "scalar"
    }
}

static FORCE_SCALAR: AtomicBool = AtomicBool::new(false);

/// Selects scalar execution or restores automatic kernel selection.
/// Use it to compare batch implementations during tests.
///
/// Forces the scalar kernel (`true`) or lets the run-time check choose (`false`). A test hook:
/// every kernel gives the same bits.
///
/// # Usage
///
/// Call it in a test to compare the kernels. It sets a flag for the whole process.
///
/// # Examples
///
/// ```
/// use ricemath_lindblad::batch::{batch_kernel, force_scalar_kernel};
/// force_scalar_kernel(true);
/// assert_eq!(batch_kernel(), "scalar");
/// force_scalar_kernel(false);
/// ```
///
/// # See also
///
/// [`batch_kernel`]
///
/// Use [`batch_kernel`] to inspect the resulting kernel selection.
/// Reading: [Wikipedia: SIMD](https://en.wikipedia.org/wiki/SIMD).
///
///
/// # References
///
/// No outside source is needed: it is a definition or simple helper.
/// Method: `docs/methods/kernel.md#force_scalar_kernel`.
/// Status: complete.
pub fn force_scalar_kernel(on: bool) {
    FORCE_SCALAR.store(on, Ordering::Relaxed);
}

#[cfg(all(feature = "simd", target_arch = "x86_64"))]
pub(crate) fn avx2() -> bool {
    !FORCE_SCALAR.load(Ordering::Relaxed) && crate::simd::x86_64::available()
}

#[cfg(not(all(feature = "simd", target_arch = "x86_64")))]
fn avx2() -> bool {
    false
}

/// NEON is always present on ARM64, so there is no run-time check.
#[cfg(all(feature = "simd", target_arch = "aarch64"))]
pub(crate) fn neon() -> bool {
    !FORCE_SCALAR.load(Ordering::Relaxed)
}

#[cfg(not(all(feature = "simd", target_arch = "aarch64")))]
fn neon() -> bool {
    false
}

/// True when `T` is `f64`: the only type with an AVX2 kernel.
#[cfg(any(
    all(feature = "simd", target_arch = "x86_64"),
    all(feature = "simd", target_arch = "aarch64")
))]
pub(crate) fn is_f64<T: Float>() -> bool {
    T::MANTISSA_DIGITS == 53
}

/// The AVX2 kernels run for each full group of four valid lanes, from the start. Each function
/// returns the number of lanes done; the caller runs the other lanes with the scalar function.
#[cfg(not(any(
    all(feature = "simd", target_arch = "x86_64"),
    all(feature = "simd", target_arch = "aarch64")
)))]
mod fast {
    use crate::complex::Complex;
    use crate::float::Float;

    pub(crate) fn state<T: Float>(_: &[T], _: &[T], _: &[T], _: &mut [Complex<T>]) -> usize {
        0
    }

    pub(crate) fn vector<T: Float>(_: &[Complex<T>], _: &mut [T]) -> usize {
        0
    }

    pub(crate) fn driven<T: Float>(
        _: &[T],
        _: &[T],
        _: &[T],
        _: &[T],
        _: &mut [Complex<T>],
    ) -> usize {
        0
    }
}

#[cfg(all(feature = "simd", target_arch = "aarch64"))]
pub(crate) use crate::simd::aarch64::{
    driven as fast_driven, state as fast_state, vector as fast_vector,
};
#[cfg(all(feature = "simd", target_arch = "x86_64"))]
pub(crate) use crate::simd::x86_64::{
    driven as fast_driven, state as fast_state, vector as fast_vector,
};
#[cfg(not(any(
    all(feature = "simd", target_arch = "x86_64"),
    all(feature = "simd", target_arch = "aarch64")
)))]
pub(crate) use fast::{driven as fast_driven, state as fast_state, vector as fast_vector};

/// Runs `lane` for each lane in order, one chunk of at most 64 lanes at a time.
/// Each lane does the operations of the scalar function, in the same order.
/// It returns the first lane that failed, with its error. A failed lane writes nothing.
pub(crate) fn run<E, I, F>(lanes: I, mut lane: F) -> Option<(usize, E)>
where
    I: Iterator,
    F: FnMut(I::Item) -> Result<(), E>,
{
    let mut first = None;
    let mut lanes = lanes.enumerate().peekable();
    while lanes.peek().is_some() {
        for (i, item) in lanes.by_ref().take(CHUNK) {
            if let Err(e) = lane(item) {
                first.get_or_insert((i, e));
            }
        }
    }
    first
}
