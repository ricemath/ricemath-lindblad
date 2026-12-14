//! AVX2 kernels: 4 lanes of `f64`. Each lane does the operations of the scalar function in the
//! same order, with no fused multiply-add. A group of 4 lanes runs only when all 4 lanes are
//! valid; the caller runs every other lane with the scalar function.

use core::arch::x86_64::{
    __m256d, _mm256_add_pd, _mm256_div_pd, _mm256_loadu_pd, _mm256_mul_pd, _mm256_set1_pd,
    _mm256_storeu_pd, _mm256_sub_pd, _mm256_xor_pd,
};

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

fn neg(v: __m256d) -> __m256d {
    // SAFETY: the caller checked AVX2; the intrinsics only read registers.
    unsafe { _mm256_xor_pd(v, _mm256_set1_pd(-0.0)) }
}

fn put(out: &mut [Complex<f64>], k: usize, ground: [f64; 4], co: [[f64; 4]; 2], excited: [f64; 4]) {
    for (lane, o) in out.chunks_exact_mut(4).enumerate().take(4) {
        let (re, im) = (co[0][lane], co[1][lane]);
        let _ = k;
        if let [a, b, c, d] = o {
            *a = Complex::real(ground[lane]);
            *b = Complex::new(re, -im);
            *c = Complex::new(re, im);
            *d = Complex::real(excited[lane]);
        }
    }
}

/// `bloch_state` for 4 lanes. Returns false, and writes nothing, when a lane is not finite.
#[target_feature(enable = "avx2")]
pub(crate) fn state4(x: &[f64], y: &[f64], z: &[f64], out: &mut [Complex<f64>]) -> bool {
    let (Some(x), Some(y), Some(z)) = (x.first_chunk::<4>(), y.first_chunk::<4>(), z.first_chunk::<4>())
    else {
        return false;
    };
    if !x.iter().chain(y).chain(z).all(|v| v.is_finite()) {
        return false;
    }
    let (mut g, mut cr, mut ci, mut e) = ([0.0; 4], [0.0; 4], [0.0; 4], [0.0; 4]);
    // SAFETY: AVX2 is enabled for this function; each load reads 4 f64 from a 4-element array
    // and each store writes 4 f64 into a 4-element array.
    unsafe {
        let (vx, vy, vz) = (
            _mm256_loadu_pd(x.as_ptr()),
            _mm256_loadu_pd(y.as_ptr()),
            _mm256_loadu_pd(z.as_ptr()),
        );
        let (one, half) = (_mm256_set1_pd(1.0), _mm256_set1_pd(0.5));
        _mm256_storeu_pd(g.as_mut_ptr(), _mm256_mul_pd(_mm256_sub_pd(one, vz), half));
        _mm256_storeu_pd(cr.as_mut_ptr(), _mm256_mul_pd(vx, half));
        _mm256_storeu_pd(ci.as_mut_ptr(), _mm256_mul_pd(vy, half));
        _mm256_storeu_pd(e.as_mut_ptr(), _mm256_mul_pd(_mm256_add_pd(one, vz), half));
    }
    put(out, 0, g, [cr, ci], e);
    true
}

/// `bloch_vector` for 4 lanes of the entries `rho[4 i .. 4 i + 4]`; the caller checked them.
#[target_feature(enable = "avx2")]
pub(crate) fn vector4(rho: &[Complex<f64>], out: &mut [f64]) {
    let pick = |f: fn(&[Complex<f64>]) -> f64| -> [f64; 4] {
        let mut a = [0.0; 4];
        for (v, r) in a.iter_mut().zip(rho.chunks_exact(4)) {
            *v = f(r);
        }
        a
    };
    let (re10, im10) = (pick(|r| r.get(2).map_or(0.0, |c| c.re)), pick(|r| r.get(2).map_or(0.0, |c| c.im)));
    let (r00, r11) = (pick(|r| r.first().map_or(0.0, |c| c.re)), pick(|r| r.get(3).map_or(0.0, |c| c.re)));
    let (mut a, mut b, mut c) = ([0.0; 4], [0.0; 4], [0.0; 4]);
    // SAFETY: AVX2 is enabled; every load and store uses a 4-element array.
    unsafe {
        let two = _mm256_set1_pd(2.0);
        _mm256_storeu_pd(a.as_mut_ptr(), _mm256_mul_pd(two, _mm256_loadu_pd(re10.as_ptr())));
        _mm256_storeu_pd(b.as_mut_ptr(), _mm256_mul_pd(two, _mm256_loadu_pd(im10.as_ptr())));
        _mm256_storeu_pd(
            c.as_mut_ptr(),
            _mm256_sub_pd(_mm256_loadu_pd(r11.as_ptr()), _mm256_loadu_pd(r00.as_ptr())),
        );
    }
    for (lane, o) in out.chunks_exact_mut(3).enumerate().take(4) {
        if let [p, q, r] = o {
            *p = a[lane];
            *q = b[lane];
            *r = c[lane];
        }
    }
}

/// `driven_qubit_steady_state` for 4 lanes. Returns false, and writes nothing, when a lane is
/// invalid. The scaling by a power of two is exact and runs per lane; the rest is vector code.
#[target_feature(enable = "avx2")]
pub(crate) fn driven4(
    w: &[f64],
    d: &[f64],
    g1: &[f64],
    gp: &[f64],
    out: &mut [Complex<f64>],
) -> bool {
    let (Some(w), Some(d), Some(g1), Some(gp)) = (
        w.first_chunk::<4>(),
        d.first_chunk::<4>(),
        g1.first_chunk::<4>(),
        gp.first_chunk::<4>(),
    ) else {
        return false;
    };
    let ok = (0..4).all(|i| {
        let at = |s: &[f64; 4]| s.get(i).copied().unwrap_or(f64::NAN);
        let (a, b, c, e) = (at(w), at(d), at(g1), at(gp));
        a.is_finite() && b.is_finite() && c.is_finite() && c > 0.0 && e.is_finite() && e >= 0.0
    });
    if !ok {
        return false;
    }
    let (mut sw, mut sd, mut s1, mut sp) = ([0.0; 4], [0.0; 4], [0.0; 4], [0.0; 4]);
    for i in 0..4 {
        let at = |s: &[f64; 4]| s.get(i).copied().unwrap_or(f64::NAN);
        let (a, b, c, e) = (at(w), at(d), at(g1), at(gp));
        let n = -a.abs().max(b.abs()).max(c).max(e).exponent();
        for (dst, v) in [&mut sw, &mut sd, &mut s1, &mut sp].into_iter().zip([a, b, c, e]) {
            if let Some(slot) = dst.get_mut(i) {
                *slot = v.scale_pow2(n);
            }
        }
    }
    let (mut re_g, mut cr, mut ci, mut re_e) = ([0.0; 4], [0.0; 4], [0.0; 4], [0.0; 4]);
    // SAFETY: AVX2 is enabled; every load and store uses a 4-element array.
    unsafe {
        let ld = |s: &[f64; 4]| _mm256_loadu_pd(s.as_ptr());
        let (drive, delta, decay, deph) = (ld(&sw), ld(&sd), ld(&s1), ld(&sp));
        let two = _mm256_set1_pd(2.0);
        let gamma2 = _mm256_add_pd(_mm256_div_pd(decay, two), deph);
        let quad = _mm256_add_pd(_mm256_mul_pd(gamma2, gamma2), _mm256_mul_pd(delta, delta));
        let weight = _mm256_mul_pd(_mm256_mul_pd(drive, drive), gamma2);
        let decay_quad = _mm256_mul_pd(decay, quad);
        let den = _mm256_mul_pd(_mm256_add_pd(decay_quad, weight), two);
        let dd = _mm256_mul_pd(drive, decay);
        let st = |p: &mut [f64; 4], v: __m256d| _mm256_storeu_pd(p.as_mut_ptr(), v);
        st(&mut cr, neg(_mm256_div_pd(_mm256_mul_pd(dd, delta), den)));
        st(&mut ci, neg(_mm256_div_pd(_mm256_mul_pd(dd, gamma2), den)));
        st(&mut re_g, _mm256_div_pd(_mm256_add_pd(_mm256_mul_pd(decay_quad, two), weight), den));
        st(&mut re_e, _mm256_div_pd(weight, den));
    }
    put(out, 0, re_g, [cr, ci], re_e);
    true
}
