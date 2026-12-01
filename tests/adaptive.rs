//! Adaptive evolution: fixture routes O/X and independent route P properties.
#[cfg(test)]
mod common;

use ricemath_lindblad::adaptive::evolve_adaptive;
use ricemath_lindblad::{Complex, Error, Float, Model};

fn replay_all<T: Float>() {
    let r = common::replay::<T, _>("evolve_adaptive", |_, i, a| {
        let p = common::parts(i, a);
        let m = p.model()?;
        let dd = i[0] * i[0];
        let rho = common::cm(&p.rest[..2 * dd]);
        let mut out = common::zeros(dd);
        let mut work = common::zeros(12 * dd);
        let steps = evolve_adaptive(
            &m,
            &rho,
            p.rest[2 * dd],
            p.rest[2 * dd + 1],
            &mut out,
            &mut work,
        )?;
        assert!(steps < 100_000);
        Ok(common::flat(&out))
    });
    assert_eq!((r.rows, r.error_rows, r.x_rows), (19, 10, 9));
}

#[test]
fn replay_f64() {
    replay_all::<f64>();
}
#[test]
fn replay_f32() {
    replay_all::<f32>();
}

fn decay<T: Float>(rate: T, t: T, tol: T) -> (usize, Vec<Complex<T>>) {
    let z = Complex::zero();
    let h = [z; 4];
    let jump = [z, Complex::one(), z, z];
    let rates = [rate];
    let m = Model::new(2, &h, &jump, &rates).unwrap();
    let rho = [z, z, z, Complex::one()];
    let mut out = common::zeros(4);
    let mut work = common::zeros(48);
    let steps = evolve_adaptive(&m, &rho, t, tol, &mut out, &mut work).unwrap();
    (steps, out)
}

// Given a decaying qubit, when tolerance shrinks, then accuracy and step count improve.
#[test]
fn decay_accuracy_trace_and_step_control() {
    let mut previous = 0;
    for tol in [1e-6, 1e-10] {
        let (steps, out) = decay(1.0_f64, 2.0, tol);
        assert!((out[3].re - libm::exp(-2.0)).abs() <= 100.0 * tol);
        assert!((out[0] + out[3] - Complex::one()).abs() <= 1e3 * tol);
        assert!(steps > previous);
        previous = steps;
    }
}

// Given zero time and valid buffers, when evolved, then state bits and tails are kept.
#[test]
fn zero_time_copies_bits_and_preserves_tails() {
    let z = Complex::zero();
    let h = [z; 4];
    let m = Model::new(2, &h, &[], &[]).unwrap();
    let rho = [
        Complex::new(0.75_f64, -0.0),
        Complex::new(0.125, -0.25),
        Complex::new(0.125, 0.25),
        Complex::real(0.25),
    ];
    let sentinel = Complex::new(17.0_f64, -3.0);
    let mut out = [sentinel; 5];
    let mut work = [sentinel; 49];
    assert_eq!(
        evolve_adaptive(&m, &rho, 0.0, 1e-6, &mut out, &mut work),
        Ok(0)
    );
    for (a, b) in out.iter().zip(rho) {
        assert_eq!(a.re.to_bits(), b.re.to_bits());
        assert_eq!(a.im.to_bits(), b.im.to_bits());
    }
    evolve_adaptive(&m, &rho, 1.0, 1e-6, &mut out, &mut work).unwrap();
    assert_eq!(out[4].re.to_bits(), sentinel.re.to_bits());
    assert_eq!(work[48].re.to_bits(), sentinel.re.to_bits());
}

// Given a stiff decay or f32, when evolved, then it finishes and agrees with f64.
#[test]
fn stiff_decay_and_float_agreement() {
    let (steps, stiff) = decay(1024.0_f64, 2.0, 1e-6);
    assert!(steps > 100 && steps < 100_000);
    assert!(stiff[3].abs() <= 100.0 * 1e-6);
    let (_, single) = decay(1.0_f32, 2.0, 1e-4);
    let (_, double) = decay(1.0_f64, 2.0, 1e-10);
    for (a, b) in single.iter().zip(double) {
        assert!((f64::from(a.re) - b.re).abs() <= 1e-3);
        assert!((f64::from(a.im) - b.im).abs() <= 1e-3);
    }
}

// Given invalid arguments, when checked, then the earliest invalid argument is named.
#[test]
fn input_checks_follow_argument_order() {
    let z = Complex::zero();
    let h = [z; 4];
    let m = Model::new(2, &h, &[], &[]).unwrap();
    let rho = [z, z, z, Complex::<f64>::one()];
    let mut out = [z; 4];
    let mut work = [z; 48];
    for tol in [1.0, 32.0 * f64::EPSILON, f64::NAN, f64::INFINITY] {
        assert!(matches!(
            evolve_adaptive(&m, &rho, 0.0, tol, &mut out, &mut work),
            Err(Error::InvalidInput { name: "tol", .. })
        ));
    }
    for t in [-1.0, f64::NAN, f64::INFINITY] {
        assert!(matches!(
            evolve_adaptive(&m, &rho, t, 1.0, &mut out, &mut work),
            Err(Error::InvalidInput { name: "t", .. })
        ));
    }
    assert!(matches!(
        evolve_adaptive(&m, &rho[..3], -1.0, 1.0, &mut [], &mut []),
        Err(Error::InvalidInput { name: "rho0", .. })
    ));
    assert!(matches!(
        evolve_adaptive(&m, &rho, 0.0, 1e-6, &mut out[..3], &mut []),
        Err(Error::InvalidInput { name: "out", .. })
    ));
    assert!(matches!(
        evolve_adaptive(&m, &rho, 0.0, 1e-6, &mut out, &mut work[..47]),
        Err(Error::InvalidInput { name: "work", .. })
    ));
    for tol in [64.0 * f64::EPSILON, 1.0 / 16.0] {
        assert_eq!(
            evolve_adaptive(&m, &rho, 0.0, tol, &mut out, &mut work),
            Ok(0)
        );
    }
}
