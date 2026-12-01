//! Fixture replay and oscillator algebra checks for both float types.
#[cfg(test)]
mod common;

use ricemath_lindblad::operators::{coherent_ket, create, destroy, number_operator, thermal_state};
use ricemath_lindblad::{Complex, Error, Float};
fn replay_all<T: Float>() {
    for (name, counts) in [
        ("destroy", (8, 2, 6)),
        ("create", (8, 2, 6)),
        ("number_operator", (8, 2, 6)),
        ("thermal_state", (26, 3, 23)),
        ("coherent_ket", (22, 3, 19)),
    ] {
        let r = common::replay::<T, _>(name, |_, i, a| {
            let d = i[0];
            let mut out = common::zeros(if name == "coherent_ket" { d } else { d * d });
            match name {
                "destroy" => destroy(d, &mut out)?,
                "create" => create(d, &mut out)?,
                "number_operator" => number_operator(d, &mut out)?,
                "thermal_state" => thermal_state(d, a[0], &mut out)?,
                _ => coherent_ket(d, Complex::new(a[0], a[1]), &mut out)?,
            }
            Ok::<Vec<T>, Error>(common::flat(&out))
        });
        assert_eq!((r.rows, r.error_rows, r.x_rows), counts);
    }
}
#[test]
fn replay_f64() {
    replay_all::<f64>();
}
#[test]
fn replay_f32() {
    replay_all::<f32>();
}
fn algebra<T: Float>() {
    for d in 1..=16 {
        let mut a = common::zeros::<T>(d * d);
        let mut ad = a.clone();
        let mut number = a.clone();
        destroy(d, &mut a).unwrap();
        create(d, &mut ad).unwrap();
        number_operator(d, &mut number).unwrap();
        let eps = T::EPSILON * T::from_usize(d);
        for i in 0..d {
            for j in 0..d {
                let adjoint = a[j * d + i].conj();
                assert_eq!(
                    ad[i * d + j].re.to_f64().to_bits(),
                    adjoint.re.to_f64().to_bits()
                );
                // Canonicalize signed imaginary zeros before the bit comparison.
                assert_eq!(
                    ad[i * d + j].im.abs().to_f64().to_bits(),
                    adjoint.im.abs().to_f64().to_bits()
                );
                let product = (0..d).fold(Complex::zero(), |s, k| s + ad[i * d + k] * a[k * d + j]);
                assert!((product - number[i * d + j]).abs() <= T::from_usize(4) * eps);
                let reverse = (0..d).fold(Complex::zero(), |s, k| s + a[i * d + k] * ad[k * d + j]);
                let expected = if i != j {
                    T::ZERO
                } else if i + 1 == d {
                    T::ONE - T::from_usize(d)
                } else {
                    T::ONE
                };
                assert!(
                    (reverse - product - Complex::real(expected)).abs() <= T::from_usize(8) * eps
                );
            }
        }
    }
}
fn thermal_properties<T: Float>() {
    for d in 1..=16 {
        for nbar in [0.0, 0.5, 2.0, 1e30] {
            let mut rho = common::zeros::<T>(d * d);
            thermal_state(d, T::from_f64(nbar), &mut rho).unwrap();
            let trace = (0..d).fold(T::ZERO, |s, n| s + rho[n * d + n].re);
            assert!((trace - T::ONE).abs() <= T::from_usize(8 * d) * T::EPSILON);
            for n in 1..d {
                assert!(rho[n * d + n].re <= rho[(n - 1) * d + n - 1].re);
            }
            if nbar.to_bits() == 0.0_f64.to_bits() {
                for (i, z) in rho.iter().enumerate() {
                    assert_eq!(
                        z.re.to_f64().to_bits(),
                        if i == 0 { 1.0_f64 } else { 0.0_f64 }.to_bits()
                    );
                    assert_eq!(z.im.to_f64().to_bits(), 0.0_f64.to_bits());
                }
            }
        }
    }
}
fn coherent_properties<T: Float>() {
    for d in 1..=16 {
        for (re, im) in [
            (0.0, 0.0),
            (0.3, 0.4),
            (-0.5, 0.0),
            (0.0, 64.0),
            (64.0, 0.0),
        ] {
            let alpha = Complex::new(T::from_f64(re), T::from_f64(im));
            let mut ket = common::zeros::<T>(d);
            coherent_ket(d, alpha, &mut ket).unwrap();
            assert!(ket.iter().all(|z| z.is_finite()));
            let norm = ket.iter().fold(T::ZERO, |s, z| s + z.norm_sqr());
            assert!((norm - T::ONE).abs() <= T::from_usize(8 * d) * T::EPSILON);
            if re.to_bits() == 0.0_f64.to_bits() && im.to_bits() == 0.0_f64.to_bits() {
                for (i, z) in ket.iter().enumerate() {
                    assert_eq!(
                        z.re.to_f64().to_bits(),
                        if i == 0 { 1.0_f64 } else { 0.0_f64 }.to_bits()
                    );
                    assert_eq!(z.im.to_f64().to_bits(), 0.0_f64.to_bits());
                }
            }
            if d == 16 && re.abs() <= 0.5 && im.abs() <= 0.5 {
                let mut a = common::zeros::<T>(d * d);
                destroy(d, &mut a).unwrap();
                for n in 0..d - 1 {
                    let applied = (0..d).fold(Complex::zero(), |s, k| s + a[n * d + k] * ket[k]);
                    assert!((applied - alpha * ket[n]).abs() <= T::from_usize(64) * T::EPSILON);
                }
            }
        }
    }
}
#[test]
fn properties_f64() {
    algebra::<f64>();
    thermal_properties::<f64>();
    coherent_properties::<f64>();
}
#[test]
fn properties_f32() {
    algebra::<f32>();
    thermal_properties::<f32>();
    coherent_properties::<f32>();
}
#[test]
fn float_types_agree() {
    for d in [1, 2, 8, 16] {
        for op in 0..5 {
            let len = if op == 4 { d } else { d * d };
            let mut a = common::zeros::<f32>(len);
            let mut b = common::zeros::<f64>(len);
            match op {
                0 => {
                    destroy(d, &mut a).unwrap();
                    destroy(d, &mut b).unwrap();
                }
                1 => {
                    create(d, &mut a).unwrap();
                    create(d, &mut b).unwrap();
                }
                2 => {
                    number_operator(d, &mut a).unwrap();
                    number_operator(d, &mut b).unwrap();
                }
                3 => {
                    thermal_state(d, 2.0, &mut a).unwrap();
                    thermal_state(d, 2.0, &mut b).unwrap();
                }
                _ => {
                    coherent_ket(d, Complex::new(0.25, -0.5), &mut a).unwrap();
                    coherent_ket(d, Complex::new(0.25, -0.5), &mut b).unwrap();
                }
            }
            for (x, y) in a.iter().zip(b) {
                assert!(common::close(x.re, <f32 as Float>::from_f64(y.re), 256.0));
                assert!(common::close(x.im, <f32 as Float>::from_f64(y.im), 256.0));
            }
        }
    }
}
#[test]
fn checks_precede_writes_and_preserve_tails() {
    let sentinel = Complex::new(7.0_f64, -3.0);
    let mut out = [sentinel; 5];
    for op in [destroy::<f64>, create::<f64>, number_operator::<f64>] {
        out.fill(sentinel);
        assert!(matches!(
            op(0, &mut []),
            Err(Error::InvalidInput { name: "d", .. })
        ));
        assert!(matches!(
            op(3, &mut out),
            Err(Error::InvalidInput { name: "out", .. })
        ));
        assert_eq!(out[0].re.to_bits(), sentinel.re.to_bits());
        op(2, &mut out).unwrap();
        assert_eq!(out[4].re.to_bits(), sentinel.re.to_bits());
    }
}
#[test]
fn state_checks_and_tails() {
    let sentinel = Complex::new(7.0_f64, -3.0);
    let mut out = [sentinel; 5];
    assert!(matches!(
        thermal_state(0, -1.0, &mut []),
        Err(Error::InvalidInput { name: "d", .. })
    ));
    assert!(matches!(
        thermal_state(2, f64::NAN, &mut []),
        Err(Error::InvalidInput { name: "nbar", .. })
    ));
    assert!(matches!(
        thermal_state(2, 1.0, &mut []),
        Err(Error::InvalidInput { name: "out", .. })
    ));
    assert!(matches!(
        coherent_ket(0, Complex::new(f64::NAN, 0.0), &mut []),
        Err(Error::InvalidInput { name: "d", .. })
    ));
    for alpha in [
        Complex::new(f64::NAN, 0.0),
        Complex::new(0.0, f64::INFINITY),
        Complex::new(64.0, 1.0),
    ] {
        assert!(matches!(
            coherent_ket(2, alpha, &mut []),
            Err(Error::InvalidInput { name: "alpha", .. })
        ));
    }
    assert!(matches!(
        coherent_ket(2, Complex::<f64>::zero(), &mut []),
        Err(Error::InvalidInput { name: "out", .. })
    ));
    thermal_state(2, 1.0, &mut out).unwrap();
    assert_eq!(out[4].re.to_bits(), sentinel.re.to_bits());
    coherent_ket(2, Complex::one(), &mut out).unwrap();
    assert_eq!(out[4].im.to_bits(), sentinel.im.to_bits());
}
