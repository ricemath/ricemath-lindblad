//! Replay routes O and X, and route P properties of state observations.
#[cfg(test)]
mod common;

use ricemath_lindblad::observe::{expectation, hermiticity_defect, purity_of, trace_of};
use ricemath_lindblad::{Complex, Error, Float, MAX_DIM};

fn replay_all<T: Float>() {
    let r = common::replay::<T, _>("expectation", |_, i, a| {
        let d = i[0];
        let op = common::cm(&a[..2 * d * d]);
        let rho = common::cm(&a[2 * d * d..]);
        let z = expectation(d, &op, &rho)?;
        Ok(vec![z.re, z.im])
    });
    assert_eq!((r.rows, r.error_rows, r.x_rows), (16, 3, 13));
    let r = common::replay::<T, _>("trace_of", |_, i, a| {
        Ok(common::flat(&[trace_of(i[0], &common::cm(a))?]))
    });
    assert_eq!((r.rows, r.error_rows, r.x_rows), (12, 3, 9));
    let r = common::replay::<T, _>("hermiticity_defect", |_, i, a| {
        Ok(vec![hermiticity_defect(i[0], &common::cm(a))?])
    });
    assert_eq!((r.rows, r.error_rows, r.x_rows), (12, 3, 9));
    let r = common::replay::<T, _>("purity_of", |_, i, a| {
        Ok(vec![purity_of(i[0], &common::cm(a))?])
    });
    assert_eq!((r.rows, r.error_rows, r.x_rows), (12, 3, 9));
}

#[test]
fn replay_f64() {
    replay_all::<f64>();
}
#[test]
fn replay_f32() {
    replay_all::<f32>();
}

fn c<T: Float>(re: f64, im: f64) -> Complex<T> {
    Complex::new(T::from_f64(re), T::from_f64(im))
}

fn same<T: Float>(a: T, b: T) {
    assert_eq!(a.to_f64().to_bits(), b.to_f64().to_bits());
}

fn properties<T: Float>() {
    let z = Complex::<T>::zero();
    let one = Complex::<T>::one();
    let identity = [one, z, z, one];
    let states = [
        [one, z, z, z],
        [c(0.5, 0.0), c(0.0, -0.5), c(0.0, 0.5), c(0.5, 0.0)],
        [c(0.75, 0.0), c(0.125, 0.25), c(0.125, -0.25), c(0.25, 0.0)],
    ];
    for rho in states {
        let e = expectation(2, &identity, &rho).unwrap();
        let t = trace_of(2, &rho).unwrap();
        same(e.re, t.re);
        same(e.im, t.im);
        same(hermiticity_defect(2, &rho).unwrap(), T::ZERO);
    }
    same(hermiticity_defect(2, &[z, one, z, z]).unwrap(), T::ONE);
    // Equal amplitudes with nontrivial phases form a normalized pure state.
    for d in 1..=MAX_DIM {
        let n = T::from_usize(d);
        let psi: Vec<_> = (0..d)
            .map(|i| {
                let angle = T::from_usize(i);
                Complex::new(angle.cos(), angle.sin()).div_real(n.sqrt())
            })
            .collect();
        let rho: Vec<_> = (0..d * d).map(|k| psi[k / d] * psi[k % d].conj()).collect();
        assert!(common::close(
            purity_of(d, &rho).unwrap(),
            T::ONE,
            8.0 * n.to_f64()
        ));
        let mut mixed = vec![z; d * d];
        for i in 0..d {
            mixed[i * d + i] = Complex::real(T::ONE / n);
        }
        assert!(common::close(
            purity_of(d, &mixed).unwrap(),
            T::ONE / n,
            4.0
        ));
    }
    let a = [c(0.3, 0.2), c(-0.7, 0.1), c(0.5, -0.4), c(0.8, 0.6)];
    let b = [c(0.1, -0.6), c(0.9, 0.2), c(-0.3, 0.8), c(0.4, -0.1)];
    let alpha = c::<T>(0.7, -0.2);
    let beta = c::<T>(-0.4, 0.3);
    let combined: Vec<_> = a
        .iter()
        .zip(b)
        .map(|(x, y)| alpha * *x + beta * y)
        .collect();
    for rho in states {
        let want =
            alpha * expectation(2, &a, &rho).unwrap() + beta * expectation(2, &b, &rho).unwrap();
        let got = expectation(2, &combined, &rho).unwrap();
        assert!(common::close(got.re, want.re, 16.0));
        assert!(common::close(got.im, want.im, 16.0));
    }
    // General matrices must retain both triangles and imaginary diagonal entries.
    let rho = [c(0.0, 1.0), c(2.0, 0.0), c(3.0, 0.0), c(0.0, 0.0)];
    let e = expectation(2, &identity, &rho).unwrap();
    same(e.re, T::ZERO);
    same(e.im, T::ONE);
    same(trace_of(2, &rho).unwrap().im, T::ONE);
    same(hermiticity_defect(2, &rho).unwrap(), T::TWO);
    same(purity_of(2, &rho).unwrap(), T::from_f64(11.0));
}

#[test]
fn properties_f64() {
    properties::<f64>();
}
#[test]
fn properties_f32() {
    properties::<f32>();
}

#[test]
fn f32_agrees_with_f64() {
    let a = [c::<f64>(0.3, 0.2), c(-0.7, 0.1), c(0.5, -0.4), c(0.8, 0.6)];
    let b = [c::<f64>(0.1, -0.6), c(0.9, 0.2), c(-0.3, 0.8), c(0.4, -0.1)];
    let convert = |v: &[Complex<f64>]| v.iter().map(|z| c::<f32>(z.re, z.im)).collect::<Vec<_>>();
    let a32 = convert(&a);
    let b32 = convert(&b);
    let e = expectation(2, &a, &b).unwrap();
    let e32 = expectation(2, &a32, &b32).unwrap();
    let t = trace_of(2, &b).unwrap();
    let t32 = trace_of(2, &b32).unwrap();
    for (x, y) in [
        (e32.re, e.re),
        (e32.im, e.im),
        (t32.re, t.re),
        (t32.im, t.im),
        (
            hermiticity_defect(2, &b32).unwrap(),
            hermiticity_defect(2, &b).unwrap(),
        ),
        (purity_of(2, &b32).unwrap(), purity_of(2, &b).unwrap()),
    ] {
        assert!(common::close(x, <f32 as Float>::from_f64(y), 64.0));
    }
}

fn invalid<R: Copy>(result: Result<R, Error>, want: &str) {
    assert!(matches!(result, Err(Error::InvalidInput { name, .. }) if name == want));
}

#[test]
fn checks_in_argument_order() {
    let good = [c::<f64>(1.0, 0.0)];
    for d in [0, MAX_DIM + 1, usize::MAX] {
        invalid(expectation::<f64>(d, &[], &[]), "d");
        invalid(trace_of::<f64>(d, &[]), "d");
        invalid(hermiticity_defect::<f64>(d, &[]), "d");
        invalid(purity_of::<f64>(d, &[]), "d");
    }
    for bad in [
        vec![],
        vec![good[0]; 2],
        vec![c(f64::NAN, 0.0)],
        vec![c(0.0, f64::INFINITY)],
    ] {
        invalid(expectation(1, &bad, &bad), "op");
        invalid(expectation(1, &good, &bad), "rho");
        invalid(trace_of(1, &bad), "a");
        invalid(hermiticity_defect(1, &bad), "a");
        invalid(purity_of(1, &bad), "rho");
    }
}
