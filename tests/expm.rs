//! Tests of `complex_expm`: fixture replay (routes O and X) and the route P properties.

#[cfg(test)]
mod common;

use ricemath_lindblad::expm::complex_expm;
use ricemath_lindblad::{Complex, Error, Float};

fn expm_row<T: Float>(_: &str, i: &[usize], args: &[T]) -> Result<Vec<T>, Error> {
    let n = i[0];
    // A short error row has fewer than `2 n n` floats; `split` stops at the end.
    let (mat, tail) = common::split(args, 2 * n * n);
    let a = common::cm(mat);
    let t = tail.first().copied().unwrap_or(T::ZERO);
    let mut out = common::zeros(n * n);
    let mut work = common::zeros(2 * n * n);
    complex_expm(n, &a, t, &mut out, &mut work)?;
    Ok(common::flat(&out))
}

fn replay_all<T: Float>() -> (usize, usize, usize) {
    let r = common::replay::<T, _>("complex_expm", expm_row);
    (r.rows, r.error_rows, r.x_rows)
}

#[test]
fn replay_f64() {
    assert_eq!(replay_all::<f64>(), (22, 6, 16));
}

#[test]
fn replay_f32() {
    assert_eq!(replay_all::<f32>(), (22, 6, 16));
}

fn c(re: f64, im: f64) -> Complex<f64> {
    Complex::new(re, im)
}

fn pair() -> [Complex<f64>; 4] {
    [
        c(0.25, -0.125),
        c(0.5, 0.25),
        c(-0.25, 0.125),
        c(-0.125, 0.5),
    ]
}

fn call<T: Float>(n: usize, a: &[Complex<T>], t: T) -> Vec<Complex<T>> {
    let mut out = common::zeros(n * n);
    let mut work = common::zeros(2 * n * n);
    complex_expm(n, a, t, &mut out, &mut work).unwrap();
    out
}

fn k_entries(n: usize) -> f64 {
    <f64 as Float>::from_u32(64) * <f64 as Float>::from_usize(n)
}

fn near_identity(n: usize, p: &[Complex<f64>], k: f64) {
    for i in 0..n {
        for j in 0..n {
            let z = p[i * n + j];
            let re = if i == j { 1.0 } else { 0.0 };
            assert!(common::close(z.re, re, k), "{i},{j} re");
            assert!(common::close(z.im, 0.0, k), "{i},{j} im");
        }
    }
}

fn product(n: usize, x: &[Complex<f64>], y: &[Complex<f64>]) -> Vec<Complex<f64>> {
    let mut w = vec![c(0.0, 0.0); n * n];
    for i in 0..n {
        for j in 0..n {
            let mut acc = c(0.0, 0.0);
            for k in 0..n {
                acc = acc + x[i * n + k] * y[k * n + j];
            }
            w[i * n + j] = acc;
        }
    }
    w
}

/// Route P: `t = 0` is the identity by bits.
#[test]
fn zero_time_is_identity_by_bits() {
    let out = call(2, &pair(), 0.0);
    for i in 0..2 {
        for j in 0..2 {
            let z = out[i * 2 + j];
            let re = if i == j { 1.0_f64 } else { 0.0 };
            assert_eq!(z.re.to_bits(), re.to_bits());
            assert_eq!(z.im.to_bits(), 0.0_f64.to_bits());
        }
    }
}

/// Route P: `exp(t A) exp(-t A) = I` within `64 eps n` scale, for 3 matrices.
#[test]
fn exponentials_of_opposite_times_are_inverse() {
    let mats: [&[Complex<f64>]; 3] = [
        &[c(0.5, 0.0)],
        &pair(),
        &[
            c(-0.125, 0.25),
            c(0.0625, 0.0),
            c(0.0, 0.125),
            c(0.25, -0.125),
        ],
    ];
    let times = [0.5_f64, 1.0, 0.25];
    for (a, t) in mats.into_iter().zip(times) {
        let n = match a.len() {
            1 => 1,
            _ => 2,
        };
        let p = product(n, &call(n, a, t), &call(n, a, -t));
        near_identity(n, &p, k_entries(n));
    }
}

/// Route P: a diagonal matrix gives the exponentials of the diagonal within `16 eps`.
#[test]
fn diagonal_exponential_is_scalar_exponentials() {
    let diag = [0.5_f64, -0.25, 0.125];
    let mut a = [c(0.0, 0.0); 9];
    for (i, d) in diag.iter().enumerate() {
        a[i * 3 + i] = c(*d, 0.0);
    }
    let out = call(3, &a, 1.0);
    for i in 0..3 {
        for j in 0..3 {
            let z = out[i * 3 + j];
            if i == j {
                assert!(common::close(z.re, <f64 as Float>::exp(diag[i]), 16.0));
                assert!(common::close(z.im, 0.0, 16.0));
            } else {
                assert!(common::close(z.re, 0.0, 16.0));
                assert!(common::close(z.im, 0.0, 16.0));
            }
        }
    }
}

/// Route P: `exp(-i t H)` is unitary within `64 n eps` for a Hermitian `H` at `t = 64`.
#[test]
fn imaginary_hermitian_exponential_is_unitary() {
    let h = [c(0.5, 0.0), c(0.25, -0.125), c(0.25, 0.125), c(-0.25, 0.0)];
    let a: Vec<Complex<f64>> = h.iter().copied().map(Complex::mul_neg_i).collect();
    let u = call(2, &a, 64.0);
    let mut g = vec![c(0.0, 0.0); 4];
    for i in 0..2 {
        for j in 0..2 {
            let mut acc = c(0.0, 0.0);
            for k in 0..2 {
                acc = acc + u[k * 2 + i].conj() * u[k * 2 + j];
            }
            g[i * 2 + j] = acc;
        }
    }
    near_identity(2, &g, k_entries(2));
}

/// Route P: for `n = 2`, `det exp(A) = exp(Tr A)` within `64 eps` scale.
#[test]
fn determinant_of_exponential_is_exponential_of_trace() {
    let a = [
        c(0.25, -0.5),
        c(0.5, 0.25),
        c(-0.125, 0.0625),
        c(-0.125, 0.25),
    ];
    let e = call(2, &a, 1.0);
    let det = e[0] * e[3] - e[1] * e[2];
    let tr = a[0] + a[3];
    let mag = <f64 as Float>::exp(tr.re);
    let etr = c(
        mag * <f64 as Float>::cos(tr.im),
        mag * <f64 as Float>::sin(tr.im),
    );
    assert!(common::close(det.re, etr.re, 64.0));
    assert!(common::close(det.im, etr.im, 64.0));
}

/// Route P: a short `out` or `work` is `InvalidInput` with that argument's name.
#[test]
fn short_slice_names_the_argument() {
    let a = [c(0.5, -0.25)];
    let mut out = [c(0.0, 0.0)];
    let mut work = [c(0.0, 0.0); 2];
    let mut no_out: [Complex<f64>; 0] = [];
    assert!(matches!(
        complex_expm(1, &a, 1.0, &mut no_out, &mut work),
        Err(Error::InvalidInput { name: "out", .. })
    ));
    let mut no_work = [c(0.0, 0.0)];
    assert!(matches!(
        complex_expm(1, &a, 1.0, &mut out, &mut no_work),
        Err(Error::InvalidInput { name: "work", .. })
    ));
}

fn as_f32(a: &[Complex<f64>]) -> Vec<Complex<f32>> {
    a.iter()
        .map(|z| {
            Complex::new(
                <f32 as Float>::from_f64(z.re),
                <f32 as Float>::from_f64(z.im),
            )
        })
        .collect()
}

/// Route P: `f32` agrees with `f64` within `512 eps` of `f32` scale.
#[test]
fn f32_agrees_with_f64() {
    for (n, a, t) in [(1, &[c(0.5, -0.25)][..], 1.0), (2, &pair()[..], 0.5)] {
        let wide = call(n, a, t);
        let narrow = call(n, &as_f32(a), <f32 as Float>::from_f64(t));
        for (x, y) in narrow.iter().zip(&wide) {
            assert!(common::close(x.re, <f32 as Float>::from_f64(y.re), 512.0));
            assert!(common::close(x.im, <f32 as Float>::from_f64(y.im), 512.0));
        }
    }
}
