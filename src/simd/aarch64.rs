//! NEON kernels: 2 lanes of `f64`. Each lane does the operations of the scalar function in the
//! same order. The code uses separate multiply and add intrinsics and never a fused multiply-add.
//! A group of 2 lanes runs only when both lanes are valid; the caller runs every other lane with
//! the scalar function. NEON is always present on ARM64, so there is no run-time check.

use core::arch::aarch64::{
    float64x2_t, vaddq_f64, vdivq_f64, vdupq_n_f64, vld1q_f64, vmulq_f64, vnegq_f64, vst1q_f64,
    vsubq_f64,
};

use crate::batch::{is_f64, neon};
use crate::complex::Complex;
use crate::error::check_hermitian;
use crate::float::Float;

#[target_feature(enable = "neon")]
fn ld(a: &[f64; 2]) -> float64x2_t {
    // SAFETY: `a` is a reference to 2 f64, and the load has no alignment need.
    unsafe { vld1q_f64(a.as_ptr()) }
}

#[target_feature(enable = "neon")]
fn st(v: float64x2_t) -> [f64; 2] {
    let mut a = [0.0; 2];
    // SAFETY: `a` has room for 2 f64, and the store has no alignment need.
    unsafe { vst1q_f64(a.as_mut_ptr(), v) };
    a
}

fn put(out: &mut [Complex<f64>], ground: [f64; 2], co: [[f64; 2]; 2], excited: [f64; 2]) {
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

fn two(s: &[f64]) -> Option<&[f64; 2]> {
    s.first_chunk::<2>()
}

/// `bloch_state` for 2 lanes. Returns false, and writes nothing, when a lane is not finite.
#[target_feature(enable = "neon")]
fn state2(x: &[f64], y: &[f64], z: &[f64], out: &mut [Complex<f64>]) -> bool {
    let (Some(x), Some(y), Some(z)) = (two(x), two(y), two(z)) else {
        return false;
    };
    if !x.iter().chain(y).chain(z).all(|v| v.is_finite()) {
        return false;
    }
    let (vx, vy, vz) = (ld(x), ld(y), ld(z));
    let (one, half) = (vdupq_n_f64(1.0), vdupq_n_f64(0.5));
    let ground = st(vmulq_f64(vsubq_f64(one, vz), half));
    let excited = st(vmulq_f64(vaddq_f64(one, vz), half));
    put(
        out,
        ground,
        [st(vmulq_f64(vx, half)), st(vmulq_f64(vy, half))],
        excited,
    );
    true
}

/// `bloch_vector` for 2 lanes (8 entries of `rho`); the caller checked them.
#[target_feature(enable = "neon")]
fn vector2(rho: &[Complex<f64>], out: &mut [f64]) {
    let pick = |i: usize, im: bool| -> [f64; 2] {
        let mut a = [0.0; 2];
        for (v, r) in a.iter_mut().zip(rho.chunks_exact(4)) {
            let z = r.get(i).copied().unwrap_or_else(Complex::zero);
            *v = if im { z.im } else { z.re };
        }
        a
    };
    let c2 = vdupq_n_f64(2.0);
    let a = st(vmulq_f64(c2, ld(&pick(2, false))));
    let b = st(vmulq_f64(c2, ld(&pick(2, true))));
    let c = st(vsubq_f64(ld(&pick(3, false)), ld(&pick(0, false))));
    for (((o, a), b), c) in out.chunks_exact_mut(3).zip(a).zip(b).zip(c) {
        if let [p, q, r] = o {
            *p = a;
            *q = b;
            *r = c;
        }
    }
}

/// `driven_qubit_steady_state` for 2 lanes. Returns false, and writes nothing, when a lane is
/// invalid. The scaling by a power of two is exact and runs per lane; the rest is vector code.
#[target_feature(enable = "neon")]
fn driven2(w: &[f64], d: &[f64], g1: &[f64], gp: &[f64], out: &mut [Complex<f64>]) -> bool {
    let (Some(w), Some(d), Some(g1), Some(gp)) = (two(w), two(d), two(g1), two(gp)) else {
        return false;
    };
    let (mut sw, mut sd, mut s1, mut sp) = ([0.0; 2], [0.0; 2], [0.0; 2], [0.0; 2]);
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
    let c2 = vdupq_n_f64(2.0);
    let gamma2 = vaddq_f64(vdivq_f64(decay, c2), deph);
    let quad = vaddq_f64(vmulq_f64(gamma2, gamma2), vmulq_f64(delta, delta));
    let weight = vmulq_f64(vmulq_f64(drive, drive), gamma2);
    let decay_quad = vmulq_f64(decay, quad);
    let den = vmulq_f64(vaddq_f64(decay_quad, weight), c2);
    let dd = vmulq_f64(drive, decay);
    let re = vnegq_f64(vdivq_f64(vmulq_f64(dd, delta), den));
    let im = vnegq_f64(vdivq_f64(vmulq_f64(dd, gamma2), den));
    let ground = vdivq_f64(vaddq_f64(vmulq_f64(decay_quad, c2), weight), den);
    put(
        out,
        st(ground),
        [st(re), st(im)],
        st(vdivq_f64(weight, den)),
    );
    true
}

fn f<T: Float>(s: &[T]) -> [f64; 2] {
    let mut a = [0.0; 2];
    for (d, v) in a.iter_mut().zip(s) {
        *d = v.to_f64();
    }
    a
}

fn back<T: Float>(from: &[Complex<f64>; 8], to: &mut [Complex<T>]) {
    for (d, v) in to.iter_mut().zip(from) {
        *d = Complex::new(T::from_f64(v.re), T::from_f64(v.im));
    }
}

pub(crate) fn state<T: Float>(x: &[T], y: &[T], z: &[T], out: &mut [Complex<T>]) -> usize {
    let mut done = 0;
    if neon() && is_f64::<T>() {
        let groups = x
            .chunks_exact(2)
            .zip(y.chunks_exact(2))
            .zip(z.chunks_exact(2));
        for (((a, b), c), o) in groups.zip(out.chunks_exact_mut(8)) {
            let mut tmp = [Complex::<f64>::zero(); 8];
            // SAFETY: `neon()` returned true, so the processor has NEON.
            if !unsafe { state2(&f(a), &f(b), &f(c), &mut tmp) } {
                break;
            }
            back(&tmp, o);
            done += 2;
        }
    }
    done
}

pub(crate) fn vector<T: Float>(rho: &[Complex<T>], out: &mut [T]) -> usize {
    let mut done = 0;
    if neon() && is_f64::<T>() {
        for (r, o) in rho.chunks_exact(8).zip(out.chunks_exact_mut(6)) {
            if !r
                .chunks_exact(4)
                .all(|l| check_hermitian("rho", 2, l).is_ok())
            {
                break;
            }
            let mut tmp = [Complex::<f64>::zero(); 8];
            for (d, v) in tmp.iter_mut().zip(r) {
                *d = Complex::new(v.re.to_f64(), v.im.to_f64());
            }
            let mut res = [0.0_f64; 6];
            // SAFETY: `neon()` returned true, so the processor has NEON.
            unsafe { vector2(&tmp, &mut res) };
            for (d, v) in o.iter_mut().zip(res) {
                *d = T::from_f64(v);
            }
            done += 2;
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
    if neon() && is_f64::<T>() {
        for (k, o) in out.chunks_exact_mut(8).enumerate() {
            let at = |s: &[T]| f(s.get(2 * k..).unwrap_or_default());
            let (a, b, c, e) = (at(w), at(d), at(g), at(p));
            let mut tmp = [Complex::<f64>::zero(); 8];
            // SAFETY: `neon()` returned true, so the processor has NEON.
            if !unsafe { driven2(&a, &b, &c, &e, &mut tmp) } {
                break;
            }
            back(&tmp, o);
            done += 2;
        }
    }
    done
}
