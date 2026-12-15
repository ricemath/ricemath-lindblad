//! AVX2 kernels: 4 lanes of `f64`. Each lane does the operations of the scalar function in the
//! same order, with no fused multiply-add. A group of 4 lanes runs only when all 4 lanes are
//! valid; the caller runs every other lane with the scalar function.

use core::arch::x86_64::{
    __m256d, _mm256_add_pd, _mm256_div_pd, _mm256_loadu_pd, _mm256_mul_pd, _mm256_set1_pd,
    _mm256_storeu_pd, _mm256_sub_pd, _mm256_xor_pd,
};

use crate::batch::{avx2, is_f64};
use crate::complex::Complex;
use crate::error::check_hermitian;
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

#[target_feature(enable = "avx2")]
fn ld(a: &[f64; 4]) -> __m256d {
    // SAFETY: `a` is a reference to 4 f64, and the load has no alignment need.
    unsafe { _mm256_loadu_pd(a.as_ptr()) }
}

#[target_feature(enable = "avx2")]
fn st(v: __m256d) -> [f64; 4] {
    let mut a = [0.0; 4];
    // SAFETY: `a` has room for 4 f64, and the store has no alignment need.
    unsafe { _mm256_storeu_pd(a.as_mut_ptr(), v) };
    a
}

fn put(out: &mut [Complex<f64>], ground: [f64; 4], co: [[f64; 4]; 2], excited: [f64; 4]) {
    let lanes = out
        .chunks_exact_mut(4)
        .zip(ground)
        .zip(co[0])
        .zip(co[1])
        .zip(excited);
    for ((((o, g), re), im), e) in lanes {
        if let [a, b, c, d] = o {
            *a = Complex::real(g);
            *b = Complex::new(re, -im);
            *c = Complex::new(re, im);
            *d = Complex::real(e);
        }
    }
}

fn four(s: &[f64]) -> Option<&[f64; 4]> {
    s.first_chunk::<4>()
}

/// `bloch_state` for 4 lanes. Returns false, and writes nothing, when a lane is not finite.
#[target_feature(enable = "avx2")]
fn state4(x: &[f64], y: &[f64], z: &[f64], out: &mut [Complex<f64>]) -> bool {
    let (Some(x), Some(y), Some(z)) = (four(x), four(y), four(z)) else {
        return false;
    };
    if !x.iter().chain(y).chain(z).all(|v| v.is_finite()) {
        return false;
    }
    let (vx, vy, vz) = (ld(x), ld(y), ld(z));
    let (one, half) = (_mm256_set1_pd(1.0), _mm256_set1_pd(0.5));
    let ground = st(_mm256_mul_pd(_mm256_sub_pd(one, vz), half));
    let excited = st(_mm256_mul_pd(_mm256_add_pd(one, vz), half));
    put(
        out,
        ground,
        [st(_mm256_mul_pd(vx, half)), st(_mm256_mul_pd(vy, half))],
        excited,
    );
    true
}

/// `bloch_vector` for 4 lanes (16 entries of `rho`); the caller checked them.
#[target_feature(enable = "avx2")]
fn vector4(rho: &[Complex<f64>], out: &mut [f64]) {
    let pick = |i: usize, im: bool| -> [f64; 4] {
        let mut a = [0.0; 4];
        for (v, r) in a.iter_mut().zip(rho.chunks_exact(4)) {
            let z = r.get(i).copied().unwrap_or_else(Complex::zero);
            *v = if im { z.im } else { z.re };
        }
        a
    };
    let two = _mm256_set1_pd(2.0);
    let a = st(_mm256_mul_pd(two, ld(&pick(2, false))));
    let b = st(_mm256_mul_pd(two, ld(&pick(2, true))));
    let c = st(_mm256_sub_pd(ld(&pick(3, false)), ld(&pick(0, false))));
    for (((o, a), b), c) in out.chunks_exact_mut(3).zip(a).zip(b).zip(c) {
        if let [p, q, r] = o {
            *p = a;
            *q = b;
            *r = c;
        }
    }
}

/// `driven_qubit_steady_state` for 4 lanes. Returns false, and writes nothing, when a lane is
/// invalid. The scaling by a power of two is exact and runs per lane; the rest is vector code.
#[target_feature(enable = "avx2")]
fn driven4(w: &[f64], d: &[f64], g1: &[f64], gp: &[f64], out: &mut [Complex<f64>]) -> bool {
    let (Some(w), Some(d), Some(g1), Some(gp)) = (four(w), four(d), four(g1), four(gp)) else {
        return false;
    };
    let (mut sw, mut sd, mut s1, mut sp) = ([0.0; 4], [0.0; 4], [0.0; 4], [0.0; 4]);
    let lanes = w.iter().zip(d).zip(g1).zip(gp);
    let slots = sw.iter_mut().zip(&mut sd).zip(&mut s1).zip(&mut sp);
    for ((((a, b), c), e), (((x, y), u), v)) in lanes.zip(slots) {
        let ok = a.is_finite() && b.is_finite() && c.is_finite() && *c > 0.0;
        if !(ok && e.is_finite() && *e >= 0.0) {
            return false;
        }
        let n = -a.abs().max(b.abs()).max(*c).max(*e).exponent();
        (*x, *y, *u, *v) = (
            a.scale_pow2(n),
            b.scale_pow2(n),
            c.scale_pow2(n),
            e.scale_pow2(n),
        );
    }
    let (drive, delta, decay, deph) = (ld(&sw), ld(&sd), ld(&s1), ld(&sp));
    let (two, sign) = (_mm256_set1_pd(2.0), _mm256_set1_pd(-0.0));
    let gamma2 = _mm256_add_pd(_mm256_div_pd(decay, two), deph);
    let quad = _mm256_add_pd(_mm256_mul_pd(gamma2, gamma2), _mm256_mul_pd(delta, delta));
    let weight = _mm256_mul_pd(_mm256_mul_pd(drive, drive), gamma2);
    let decay_quad = _mm256_mul_pd(decay, quad);
    let den = _mm256_mul_pd(_mm256_add_pd(decay_quad, weight), two);
    let dd = _mm256_mul_pd(drive, decay);
    let re = _mm256_xor_pd(_mm256_div_pd(_mm256_mul_pd(dd, delta), den), sign);
    let im = _mm256_xor_pd(_mm256_div_pd(_mm256_mul_pd(dd, gamma2), den), sign);
    let ground = _mm256_div_pd(_mm256_add_pd(_mm256_mul_pd(decay_quad, two), weight), den);
    put(
        out,
        st(ground),
        [st(re), st(im)],
        st(_mm256_div_pd(weight, den)),
    );
    true
}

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

pub(crate) fn state<T: Float>(x: &[T], y: &[T], z: &[T], out: &mut [Complex<T>]) -> usize {
    let mut done = 0;
    if avx2() && is_f64::<T>() {
        let groups = x
            .chunks_exact(4)
            .zip(y.chunks_exact(4))
            .zip(z.chunks_exact(4));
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

pub(crate) fn vector<T: Float>(rho: &[Complex<T>], out: &mut [T]) -> usize {
    let mut done = 0;
    if avx2() && is_f64::<T>() {
        for (r, o) in rho.chunks_exact(16).zip(out.chunks_exact_mut(12)) {
            if !r
                .chunks_exact(4)
                .all(|l| check_hermitian("rho", 2, l).is_ok())
            {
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

pub(crate) fn driven<T: Float>(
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
