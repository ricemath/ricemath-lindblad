//! Exact propagation: fixture routes O/X, mathematical route P, and input contracts.
#[cfg(test)]
mod common;

use ricemath_lindblad::propagate::{evolve_exact, propagator};
use ricemath_lindblad::{Complex, Error, Float, Model};

fn replay_all<T: Float>() {
    let r = common::replay::<T, _>("propagator", |_, i, a| {
        let p = common::parts(i, a);
        let m = p.model()?;
        let n = i[0] * i[0];
        let mut out = common::zeros(n * n);
        let mut work = common::zeros(3 * n * n);
        propagator(&m, p.rest[0], &mut out, &mut work)?;
        Ok(common::flat(&out))
    });
    assert_eq!((r.rows, r.error_rows, r.x_rows), (13, 7, 6));
    let r = common::replay::<T, _>("evolve_exact", |_, i, a| {
        let p = common::parts(i, a);
        let m = p.model()?;
        let n = i[0] * i[0];
        let rho = common::cm(&p.rest[..2 * n]);
        let mut out = common::zeros(n);
        let mut work = common::zeros(4 * n * n);
        evolve_exact(&m, &rho, p.rest[2 * n], &mut out, &mut work)?;
        Ok(common::flat(&out))
    });
    assert_eq!((r.rows, r.error_rows, r.x_rows), (14, 8, 6));
}

#[test]
fn replay_f64() {
    replay_all::<f64>();
}
#[test]
fn replay_f32() {
    replay_all::<f32>();
}

fn driven<T: Float>() -> [Complex<T>; 4] {
    [
        Complex::real(T::HALF),
        Complex::new(T::from_f64(0.25), T::from_f64(-0.125)),
        Complex::new(T::from_f64(0.25), T::from_f64(0.125)),
        Complex::real(-T::HALF),
    ]
}
fn decay<T: Float>() -> [Complex<T>; 4] {
    [
        Complex::zero(),
        Complex::one(),
        Complex::zero(),
        Complex::zero(),
    ]
}
fn prop<T: Float>(m: &Model<'_, T>, t: T) -> Vec<Complex<T>> {
    let n = m.dim() * m.dim();
    let mut out = common::zeros(n * n);
    propagator(m, t, &mut out, &mut common::zeros(3 * n * n)).unwrap();
    out
}
fn evolve<T: Float>(m: &Model<'_, T>, rho: &[Complex<T>], t: T) -> Vec<Complex<T>> {
    let n = m.dim() * m.dim();
    let mut out = common::zeros(n);
    evolve_exact(m, rho, t, &mut out, &mut common::zeros(4 * n * n)).unwrap();
    out
}
fn near<T: Float>(a: Complex<T>, b: Complex<T>, k: f64) {
    assert!(common::close(a.re, b.re, k), "{a:?} != {b:?}");
    assert!(common::close(a.im, b.im, k), "{a:?} != {b:?}");
}

fn properties<T: Float>() {
    let h = driven();
    let j = decay();
    let rates = [T::ONE];
    let m = Model::new(2, &h, &j, &rates).unwrap();
    let p0 = prop(&m, T::ZERO);
    for r in 0..4 {
        for c in 0..4 {
            let re = if r == c { T::ONE } else { T::ZERO };
            assert_eq!(p0[r * 4 + c].re.to_f64().to_bits(), re.to_f64().to_bits());
            assert_eq!(p0[r * 4 + c].im.to_f64().to_bits(), 0.0_f64.to_bits());
        }
    }
    let n = <f64 as Float>::from_usize(4);
    for (t1, t2) in [(0.25, 0.5), (-0.125, 0.375)] {
        let p = prop(&m, T::from_f64(t1));
        let q = prop(&m, T::from_f64(t2));
        let total = prop(&m, T::from_f64(t1 + t2));
        for c in 0..4 {
            let target = if c == 0 || c == 3 {
                Complex::one()
            } else {
                Complex::zero()
            };
            near(p[c] + p[12 + c], target, 64.0 * n);
        }
        for r in 0..4 {
            for c in 0..4 {
                let sum = (0..4).fold(Complex::zero(), |s, k| s + p[r * 4 + k] * q[k * 4 + c]);
                near(sum, total[r * 4 + c], 256.0 * n);
            }
        }
    }
    let h = [Complex::zero(); 4];
    let m = Model::new(2, &h, &j, &rates).unwrap();
    let ground = [
        Complex::one(),
        Complex::zero(),
        Complex::zero(),
        Complex::zero(),
    ];
    let excited = [
        Complex::zero(),
        Complex::zero(),
        Complex::zero(),
        Complex::one(),
    ];
    for time in [0.0, 0.125, 1.0, 4.0, -0.25] {
        let t = T::from_f64(time);
        for (a, b) in evolve(&m, &ground, t).into_iter().zip(ground) {
            near(a, b, 64.0);
        }
        let rho = evolve(&m, &excited, t);
        let ee = (-t).exp();
        near(rho[3], Complex::real(ee), 64.0);
        near(rho[0], Complex::real(T::ONE - ee), 64.0);
        near(rho[1], Complex::zero(), 64.0);
        near(rho[2], Complex::zero(), 64.0);
    }
}
#[test]
fn route_p_f64() {
    properties::<f64>();
}
#[test]
fn route_p_f32() {
    properties::<f32>();
}

#[test]
fn f32_agrees_with_f64() {
    let h64 = driven::<f64>();
    let h32 = driven::<f32>();
    let j64 = decay::<f64>();
    let j32 = decay::<f32>();
    let m64 = Model::new(2, &h64, &j64, &[1.0]).unwrap();
    let m32 = Model::new(2, &h32, &j32, &[1.0]).unwrap();
    let rho64 = [
        Complex::real(0.5),
        Complex::new(0.125, -0.25),
        Complex::new(0.125, 0.25),
        Complex::real(0.5),
    ];
    let rho32: Vec<_> = rho64
        .iter()
        .map(|z| {
            Complex::new(
                <f32 as Float>::from_f64(z.re),
                <f32 as Float>::from_f64(z.im),
            )
        })
        .collect();
    for t in [-0.25, 0.0, 0.5, 2.0] {
        let t32 = <f32 as Float>::from_f64(t);
        for (a, b) in prop(&m32, t32).into_iter().zip(prop(&m64, t)) {
            near(
                a,
                Complex::new(
                    <f32 as Float>::from_f64(b.re),
                    <f32 as Float>::from_f64(b.im),
                ),
                2048.0,
            );
        }
        for (a, b) in evolve(&m32, &rho32, t32)
            .into_iter()
            .zip(evolve(&m64, &rho64, t))
        {
            near(
                a,
                Complex::new(
                    <f32 as Float>::from_f64(b.re),
                    <f32 as Float>::from_f64(b.im),
                ),
                2048.0,
            );
        }
    }
}

#[test]
fn checks_precede_writes_and_name_first_bad_argument() {
    let h = [Complex::<f64>::zero(); 4];
    let m = Model::new(2, &h, &[], &[]).unwrap();
    let mut out = [Complex::real(7.0); 17];
    let mut work = [Complex::real(9.0); 65];
    for (len, t, out_len, work_len, name) in [
        (3, f64::NAN, 0, 0, "rho0"),
        (4, f64::NAN, 0, 0, "t"),
        (4, 0.0, 3, 0, "out"),
        (4, 0.0, 4, 63, "work"),
    ] {
        assert!(
            matches!(evolve_exact(&m, &h[..len], t, &mut out[..out_len], &mut work[..work_len]),
            Err(Error::InvalidInput { name: actual, .. }) if actual == name)
        );
    }
    for (t, out_len, work_len, name) in [
        (f64::NAN, 0, 0, "t"),
        (0.0, 15, 0, "out"),
        (0.0, 16, 47, "work"),
    ] {
        assert!(
            matches!(propagator(&m, t, &mut out[..out_len], &mut work[..work_len]),
            Err(Error::InvalidInput { name: actual, .. }) if actual == name)
        );
    }
    assert!(out.iter().all(|z| z.re.to_bits() == 7.0_f64.to_bits()));
    assert!(work.iter().all(|z| z.re.to_bits() == 9.0_f64.to_bits()));
    propagator(&m, 0.0, &mut out, &mut work).unwrap();
    assert_eq!(out[16].re.to_bits(), 7.0_f64.to_bits());
    evolve_exact(&m, &h, 0.0, &mut out, &mut work).unwrap();
    assert_eq!(out[4].re.to_bits(), 0.0_f64.to_bits());
    assert_eq!(work[64].re.to_bits(), 9.0_f64.to_bits());
}
