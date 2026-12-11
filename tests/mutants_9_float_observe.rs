//! Tests for the mutation audit of `src/observe.rs`: the Jacobi sweep on a 3 x 3 matrix and the
//! fidelity of two states whose roots do not commute.

use ricemath_lindblad::Complex;
use ricemath_lindblad::observe::{hermitian_eigensystem, state_fidelity};

fn c(re: f64, im: f64) -> Complex<f64> {
    Complex { re, im }
}

/// A Hermitian 3 x 3 matrix with no zero off-diagonal entry.
fn herm_a() -> Vec<Complex<f64>> {
    vec![
        c(0.5, 0.0),
        c(0.2, 0.1),
        c(0.1, -0.05),
        c(0.2, -0.1),
        c(0.3, 0.0),
        c(0.15, 0.1),
        c(0.1, 0.05),
        c(0.15, -0.1),
        c(0.2, 0.0),
    ]
}

/// A second Hermitian 3 x 3 matrix of trace 1, not a function of `herm_a`.
fn herm_b() -> Vec<Complex<f64>> {
    vec![
        c(0.2, 0.0),
        c(-0.1, 0.05),
        c(0.05, 0.0),
        c(-0.1, -0.05),
        c(0.3, 0.0),
        c(0.1, -0.1),
        c(0.05, 0.0),
        c(0.1, 0.1),
        c(0.5, 0.0),
    ]
}

#[test]
fn eigensystem_3x3_residual_is_small() {
    let a = herm_a();
    let mut values = [0.0_f64; 3];
    let mut v = vec![Complex::<f64>::zero(); 9];
    let mut work = vec![Complex::<f64>::zero(); 9];
    assert!(hermitian_eigensystem(3, &a, &mut values, &mut v, &mut work).is_ok());
    assert!((values.iter().sum::<f64>() - 1.0).abs() < 1e-13);
    // A v_k = lambda_k v_k for every column k.
    for k in 0..3 {
        for i in 0..3 {
            let mut s = Complex::<f64>::zero();
            for j in 0..3 {
                s = s + a[i * 3 + j] * v[j * 3 + k];
            }
            let want = v[i * 3 + k].scale(values[k]);
            assert!((s - want).abs() < 1e-12, "k {k} i {i}");
        }
    }
}

#[test]
fn fidelity_3x3_is_symmetric_and_in_range() {
    let (a, b) = (herm_a(), herm_b());
    let mut work = vec![Complex::<f64>::zero(); 36];
    let f_ab = state_fidelity(3, &a, &b, &mut work).unwrap_or(f64::NAN);
    let f_ba = state_fidelity(3, &b, &a, &mut work).unwrap_or(f64::NAN);
    assert!((f_ab - f_ba).abs() < 1e-12, "{f_ab} {f_ba}");
    assert!(f_ab > 0.0 && f_ab <= 1.0 + 1e-12);
    let f_self = state_fidelity(3, &a, &a, &mut work).unwrap_or(f64::NAN);
    assert!((f_self - f_a_norm(&a)).abs() < 1e-12);
}

/// F(a, a) = (tr a)^2 for a positive matrix; here tr a = 1.
fn f_a_norm(a: &[Complex<f64>]) -> f64 {
    let t = a[0].re + a[4].re + a[8].re;
    t * t
}
