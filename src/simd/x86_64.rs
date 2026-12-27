//! AVX2 kernels: 4 lanes of `f64`. Each lane does the operations of the scalar function in the
//! same order, with no fused multiply-add. A group of 4 lanes runs only when all 4 lanes are
//! valid; the caller runs every other lane with the scalar function.

use core::arch::x86_64::{
    __m256d, _CMP_GE_OQ, _CMP_GT_OQ, _CMP_LE_OQ, _CMP_LT_OQ, _mm256_add_pd, _mm256_and_pd,
    _mm256_castpd_si256, _mm256_castsi256_pd, _mm256_cmp_pd, _mm256_div_pd, _mm256_loadu_pd,
    _mm256_max_pd, _mm256_movemask_pd, _mm256_mul_pd, _mm256_permute2f128_pd, _mm256_set1_epi64x,
    _mm256_set1_pd, _mm256_setzero_pd, _mm256_slli_epi64, _mm256_srli_epi64, _mm256_storeu_pd,
    _mm256_sub_epi64, _mm256_sub_pd, _mm256_unpackhi_pd, _mm256_unpacklo_pd, _mm256_xor_pd,
};

use crate::batch::{avx2, is_f64};
use crate::complex::Complex;
use crate::float::Float;

/// True when the processor has AVX2 (and the run-time check is available).
pub(crate) fn available() -> bool {
    #[cfg(feature = "std")]
    {
        std::is_x86_feature_detected!("avx2")
    }
    #[cfg(not(feature = "std"))]
    {
        false
    }
}

/// The `f64` view of a slice of `T`; the caller checked that `T` is `f64`.
fn as_f64<T: Float>(s: &[T]) -> &[f64] {
    // SAFETY: `T` is `f64` (the caller checked `is_f64`), so the type, size and alignment agree.
    unsafe { core::slice::from_raw_parts(s.as_ptr().cast::<f64>(), s.len()) }
}

/// The `f64` view of an output slice of `T`; the caller checked that `T` is `f64`.
fn out_f64<T: Float>(s: &mut [Complex<T>]) -> &mut [Complex<f64>] {
    // SAFETY: `T` is `f64` (the caller checked `is_f64`), so `Complex<T>` is `Complex<f64>`.
    unsafe { core::slice::from_raw_parts_mut(s.as_mut_ptr().cast::<Complex<f64>>(), s.len()) }
}

/// Mask of the lanes of `v` that are finite (all ones) in the 4 low bits of the result.
#[target_feature(enable = "avx2")]
fn finite(v: __m256d) -> __m256d {
    let abs = _mm256_and_pd(v, _mm256_castsi256_pd(_mm256_set1_epi64x(i64::MAX)));
    _mm256_cmp_pd::<_CMP_LE_OQ>(abs, _mm256_set1_pd(f64::MAX))
}

/// Writes 4 lanes of `[ground, 0, re, -im, re, im, excited, 0]` to 16 entries of `out`.
#[target_feature(enable = "avx2")]
fn put(out: &mut [Complex<f64>], ground: __m256d, re: __m256d, im: __m256d, excited: __m256d) {
    let zero = _mm256_setzero_pd();
    let nim = _mm256_xor_pd(im, _mm256_set1_pd(-0.0));
    let mut a = [0.0_f64; 16];
    let (rows_a, rows_b) = ([ground, zero, re, nim], [re, im, excited, zero]);
    for (k, rows) in [rows_a, rows_b].into_iter().enumerate() {
        let t0 = _mm256_unpacklo_pd(rows[0], rows[1]);
        let t1 = _mm256_unpackhi_pd(rows[0], rows[1]);
        let t2 = _mm256_unpacklo_pd(rows[2], rows[3]);
        let t3 = _mm256_unpackhi_pd(rows[2], rows[3]);
        let lanes = [
            _mm256_permute2f128_pd::<0x20>(t0, t2),
            _mm256_permute2f128_pd::<0x20>(t1, t3),
            _mm256_permute2f128_pd::<0x31>(t0, t2),
            _mm256_permute2f128_pd::<0x31>(t1, t3),
        ];
        for (j, v) in lanes.into_iter().enumerate() {
            if let Some(dst) = a.get_mut(8 * j + 4 * k..8 * j + 4 * k + 4) {
                // SAFETY: `dst` has room for 4 f64, and the store has no alignment need.
                unsafe { _mm256_storeu_pd(dst.as_mut_ptr(), v) };
            }
        }
    }
    for (o, p) in out.iter_mut().zip(a.chunks_exact(2)) {
        if let [r, i] = p {
            *o = Complex::new(*r, *i);
        }
    }
}

/// `bloch_state` for each full group of 4 lanes, in one loop. Stops at the first group that has
/// a lane not finite. Returns the number of lanes done.
#[target_feature(enable = "avx2")]
fn state_f64(x: &[f64], y: &[f64], z: &[f64], out: &mut [Complex<f64>]) -> usize {
    let (one, half) = (_mm256_set1_pd(1.0), _mm256_set1_pd(0.5));
    let mut done = 0;
    let groups = x
        .chunks_exact(4)
        .zip(y.chunks_exact(4))
        .zip(z.chunks_exact(4));
    for (((a, b), c), o) in groups.zip(out.chunks_exact_mut(16)) {
        // SAFETY: each chunk has exactly 4 f64, and the load has no alignment need.
        let (vx, vy, vz) = unsafe {
            (
                _mm256_loadu_pd(a.as_ptr()),
                _mm256_loadu_pd(b.as_ptr()),
                _mm256_loadu_pd(c.as_ptr()),
            )
        };
        let ok = _mm256_and_pd(_mm256_and_pd(finite(vx), finite(vy)), finite(vz));
        if _mm256_movemask_pd(ok) != 15 {
            break;
        }
        let ground = _mm256_mul_pd(_mm256_sub_pd(one, vz), half);
        let excited = _mm256_mul_pd(_mm256_add_pd(one, vz), half);
        put(
            o,
            ground,
            _mm256_mul_pd(vx, half),
            _mm256_mul_pd(vy, half),
            excited,
        );
        done += 4;
    }
    done
}

/// `driven_qubit_steady_state` for each full group of 4 lanes, in one loop. The scale by a power
/// of two is a multiply by `2^-e` built from the bits of the largest input: it is exact, and
/// rounds like `scalbn` for a subnormal result. Stops at the first group that has an invalid
/// lane, or a largest input that is subnormal or has biased exponent above 2044 (the scalar
/// function runs them). Returns the number of lanes done.
#[target_feature(enable = "avx2")]
fn driven_f64(w: &[f64], d: &[f64], g1: &[f64], gp: &[f64], out: &mut [Complex<f64>]) -> usize {
    let (two, zero) = (_mm256_set1_pd(2.0), _mm256_setzero_pd());
    let lanes = w
        .chunks_exact(4)
        .zip(d.chunks_exact(4))
        .zip(g1.chunks_exact(4));
    let lanes = lanes.zip(gp.chunks_exact(4));
    let mut done = 0;
    for ((((a, b), c), e), o) in lanes.zip(out.chunks_exact_mut(16)) {
        // SAFETY: each chunk has exactly 4 f64, and the load has no alignment need.
        let (vw, vd, vg, vp) = unsafe {
            (
                _mm256_loadu_pd(a.as_ptr()),
                _mm256_loadu_pd(b.as_ptr()),
                _mm256_loadu_pd(c.as_ptr()),
                _mm256_loadu_pd(e.as_ptr()),
            )
        };
        let fin = _mm256_and_pd(
            _mm256_and_pd(finite(vw), finite(vd)),
            _mm256_and_pd(finite(vg), finite(vp)),
        );
        let pos = _mm256_and_pd(
            _mm256_cmp_pd::<_CMP_GT_OQ>(vg, zero),
            _mm256_cmp_pd::<_CMP_GE_OQ>(vp, zero),
        );
        let abs = _mm256_castsi256_pd(_mm256_set1_epi64x(i64::MAX));
        let big = _mm256_max_pd(
            _mm256_max_pd(_mm256_and_pd(vw, abs), _mm256_and_pd(vd, abs)),
            _mm256_max_pd(vg, vp),
        );
        let norm = _mm256_cmp_pd::<_CMP_GE_OQ>(big, _mm256_set1_pd(f64::MIN_POSITIVE));
        // Biased exponent b of the largest input; the scale 2^-e has biased exponent 2045 - b.
        let biased = _mm256_srli_epi64::<52>(_mm256_castpd_si256(big));
        let all = _mm256_and_pd(_mm256_and_pd(fin, pos), norm);
        // `big` below 2^1022 means biased exponent at most 2044 for every lane.
        let limit =
            _mm256_cmp_pd::<_CMP_LT_OQ>(big, _mm256_set1_pd(f64::from_bits(0x7FD0_0000_0000_0000)));
        let all = _mm256_and_pd(all, limit);
        if _mm256_movemask_pd(all) != 15 {
            break;
        }
        let scale_bits =
            _mm256_slli_epi64::<52>(_mm256_sub_epi64(_mm256_set1_epi64x(2045), biased));
        let scale = _mm256_castsi256_pd(scale_bits);
        let (drive, delta) = (_mm256_mul_pd(vw, scale), _mm256_mul_pd(vd, scale));
        let (decay, deph) = (_mm256_mul_pd(vg, scale), _mm256_mul_pd(vp, scale));
        let sign = _mm256_set1_pd(-0.0);
        let gamma2 = _mm256_add_pd(_mm256_div_pd(decay, two), deph);
        let quad = _mm256_add_pd(_mm256_mul_pd(gamma2, gamma2), _mm256_mul_pd(delta, delta));
        let weight = _mm256_mul_pd(_mm256_mul_pd(drive, drive), gamma2);
        let decay_quad = _mm256_mul_pd(decay, quad);
        let den = _mm256_mul_pd(_mm256_add_pd(decay_quad, weight), two);
        let dd = _mm256_mul_pd(drive, decay);
        let re = _mm256_xor_pd(_mm256_div_pd(_mm256_mul_pd(dd, delta), den), sign);
        let im = _mm256_xor_pd(_mm256_div_pd(_mm256_mul_pd(dd, gamma2), den), sign);
        let ground = _mm256_div_pd(_mm256_add_pd(_mm256_mul_pd(decay_quad, two), weight), den);
        put(o, ground, re, im, _mm256_div_pd(weight, den));
        done += 4;
    }
    done
}

pub(crate) fn state<T: Float>(x: &[T], y: &[T], z: &[T], out: &mut [Complex<T>]) -> usize {
    if avx2() && is_f64::<T>() {
        // SAFETY: `avx2()` returned true, so the processor has AVX2.
        return unsafe { state_f64(as_f64(x), as_f64(y), as_f64(z), out_f64(out)) };
    }
    0
}

/// The `bloch_vector` AVX2 kernel is removed: it was 4.0 times slower than the loop (3 operations
/// for each lane do not pay for the lane checks), so the batch function uses the scalar kernel.
pub(crate) fn vector<T: Float>(_: &[Complex<T>], _: &mut [T]) -> usize {
    0
}

pub(crate) fn driven<T: Float>(
    w: &[T],
    d: &[T],
    g: &[T],
    p: &[T],
    out: &mut [Complex<T>],
) -> usize {
    if avx2() && is_f64::<T>() {
        let (w, d, g, p) = (as_f64(w), as_f64(d), as_f64(g), as_f64(p));
        // SAFETY: `avx2()` returned true, so the processor has AVX2.
        return unsafe { driven_f64(w, d, g, p, out_f64(out)) };
    }
    0
}
