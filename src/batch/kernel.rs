//! The lane kernel of the batch functions: the scalar kernel, in chunks of at most 64 lanes.

use core::sync::atomic::{AtomicBool, Ordering};

use crate::complex::Complex;
use crate::float::Float;

/// The most lanes in one chunk.
pub(crate) const CHUNK: usize = 64;

/// Names the kernel that runs the batch functions.
///
/// # Usage
///
/// Call it to see which kernel runs the batch functions.
///
/// # Examples
///
/// ```
/// assert_eq!(ricemath_lindblad::batch::batch_kernel(), "scalar");
/// ```
///
/// # See also
///
/// [`bloch_state_batch`](super::bloch_state_batch)
#[must_use]
pub fn batch_kernel() -> &'static str {
    if avx2() { "avx2" } else { "scalar" }
}

static FORCE_SCALAR: AtomicBool = AtomicBool::new(false);

/// Forces the scalar kernel (`true`) or lets the run-time check choose (`false`). A test hook:
/// every kernel gives the same bits.
pub fn force_scalar_kernel(on: bool) {
    FORCE_SCALAR.store(on, Ordering::Relaxed);
}

#[cfg(all(feature = "simd", target_arch = "x86_64"))]
fn avx2() -> bool {
    !FORCE_SCALAR.load(Ordering::Relaxed) && crate::simd::x86_64::available()
}

#[cfg(not(all(feature = "simd", target_arch = "x86_64")))]
fn avx2() -> bool {
    false
}

/// True when `T` is `f64`: the only type with an AVX2 kernel.
fn is_f64<T: Float>() -> bool {
    T::MANTISSA_DIGITS == 53
}

/// The AVX2 kernels run for each full group of four valid lanes, from the start. Each function
/// returns the number of lanes done; the caller runs the other lanes with the scalar function.
#[cfg(all(feature = "simd", target_arch = "x86_64"))]
mod fast {
    use super::{avx2, is_f64};
    use crate::complex::Complex;
    use crate::error::check_hermitian;
    use crate::float::Float;
    use crate::simd::x86_64::{driven4, state4, vector4};

    fn f<T: Float>(s: &[T]) -> [f64; 4] {
        let mut a = [0.0; 4];
        for (d, v) in a.iter_mut().zip(s) {
            *d = v.to_f64();
        }
        a
    }

    fn back<T: Float>(from: &[Complex<f64>; 16], to: &mut [Complex<T>]) {
        for (d, v) in to.iter_mut().zip(from) {
            *d = Complex::new(T::from_f64(v.re), T::from_f64(v.im));
        }
    }

    pub(super) fn state<T: Float>(x: &[T], y: &[T], z: &[T], out: &mut [Complex<T>]) -> usize {
        let mut done = 0;
        if avx2() && is_f64::<T>() {
            let groups = x.chunks_exact(4).zip(y.chunks_exact(4)).zip(z.chunks_exact(4));
            for (((a, b), c), o) in groups.zip(out.chunks_exact_mut(16)) {
                let mut tmp = [Complex::<f64>::zero(); 16];
                // SAFETY: `avx2()` returned true, so the processor has AVX2.
                if !unsafe { state4(&f(a), &f(b), &f(c), &mut tmp) } {
                    break;
                }
                back(&tmp, o);
                done += 4;
            }
        }
        done
    }

    pub(super) fn vector<T: Float>(rho: &[Complex<T>], out: &mut [T]) -> usize {
        let mut done = 0;
        if avx2() && is_f64::<T>() {
            for (r, o) in rho.chunks_exact(16).zip(out.chunks_exact_mut(12)) {
                if !r.chunks_exact(4).all(|l| check_hermitian("rho", 2, l).is_ok()) {
                    break;
                }
                let mut tmp = [Complex::<f64>::zero(); 16];
                for (d, v) in tmp.iter_mut().zip(r) {
                    *d = Complex::new(v.re.to_f64(), v.im.to_f64());
                }
                let mut res = [0.0_f64; 12];
                // SAFETY: `avx2()` returned true, so the processor has AVX2.
                unsafe { vector4(&tmp, &mut res) };
                for (d, v) in o.iter_mut().zip(res) {
                    *d = T::from_f64(v);
                }
                done += 4;
            }
        }
        done
    }

    pub(super) fn driven<T: Float>(
        w: &[T],
        d: &[T],
        g: &[T],
        p: &[T],
        out: &mut [Complex<T>],
    ) -> usize {
        let mut done = 0;
        if avx2() && is_f64::<T>() {
            for (k, o) in out.chunks_exact_mut(16).enumerate() {
                let at = |s: &[T]| f(s.get(4 * k..).unwrap_or_default());
                let (a, b, c, e) = (at(w), at(d), at(g), at(p));
                let mut tmp = [Complex::<f64>::zero(); 16];
                // SAFETY: `avx2()` returned true, so the processor has AVX2.
                if !unsafe { driven4(&a, &b, &c, &e, &mut tmp) } {
                    break;
                }
                back(&tmp, o);
                done += 4;
            }
        }
        done
    }
}

#[cfg(not(all(feature = "simd", target_arch = "x86_64")))]
mod fast {
    use crate::complex::Complex;
    use crate::float::Float;

    pub(super) fn state<T: Float>(_: &[T], _: &[T], _: &[T], _: &mut [Complex<T>]) -> usize {
        0
    }

    pub(super) fn vector<T: Float>(_: &[Complex<T>], _: &mut [T]) -> usize {
        0
    }

    pub(super) fn driven<T: Float>(
        _: &[T],
        _: &[T],
        _: &[T],
        _: &[T],
        _: &mut [Complex<T>],
    ) -> usize {
        0
    }
}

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
