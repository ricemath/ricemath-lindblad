//! RK4 fixture replay and independent route P checks.
#[cfg(test)]
mod common;

use ricemath_lindblad::generator::lindblad_rhs;
use ricemath_lindblad::rk4::evolve_rk4;
use ricemath_lindblad::{Complex, Error, Float, Model};

fn replay_all<T: Float>() {
    let r = common::replay::<T, _>("evolve_rk4", |_, i, a| {
        let p = common::parts(i, a);
        let m = p.model()?;
        let dd = i[0] * i[0];
        let rho = common::cm(&p.rest[..2 * dd]);
        let mut out = common::zeros(dd);
        let mut work = common::zeros(5 * dd);
        evolve_rk4(&m, &rho, p.rest[2 * dd], i[4], &mut out, &mut work)?;
        Ok(common::flat(&out))
    });
    assert_eq!((r.rows, r.error_rows, r.x_rows), (17, 9, 4));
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

/// Driven three-level system with decay and complex coherence.
fn three_level<T: Float>() -> [Vec<Complex<T>>; 3] {
    let z = Complex::zero();
    let h = vec![
        c(0.5, 0.0),
        c(0.25, -0.125),
        z,
        c(0.25, 0.125),
        c(-0.25, 0.0),
        c(0.0, 0.5),
        z,
        c(0.0, -0.5),
        c(1.0, 0.0),
    ];
    let mut jumps = vec![z; 18];
    jumps[1] = Complex::one();
    jumps[14] = c(0.5, 0.25);
    let rho = vec![
        c(0.5, 0.0),
        c(0.125, 0.0625),
        c(0.0, -0.125),
        c(0.125, -0.0625),
        c(0.25, 0.0),
        c(0.0625, 0.0),
        c(0.0, 0.125),
        c(0.0625, 0.0),
        c(0.25, 0.0),
    ];
    [h, jumps, rho]
}

fn properties<T: Float>() {
    let [h, jumps, mut rho] = three_level::<T>();
    let rates = [T::from_f64(0.75), T::HALF];
    let model = Model::new(3, &h, &jumps, &rates).unwrap();
    let mut out = common::zeros(9);
    let mut work = common::zeros(45);
    // Given signed zeros, when t = 0, then every input bit is preserved.
    rho[2] = c(-0.0, -0.0);
    for time in [T::ZERO, -T::ZERO] {
        evolve_rk4(&model, &rho, time, 1_048_576, &mut out, &mut work).unwrap();
        for (a, b) in common::flat(&out).iter().zip(common::flat(&rho)) {
            assert_eq!(a.to_f64().to_bits(), b.to_f64().to_bits());
        }
    }
    // Given a driven three-level model, when evolved, then trace remains one.
    for time in [T::from_f64(2.0), T::from_f64(-0.5)] {
        let steps = 64;
        evolve_rk4(&model, &rho, time, steps, &mut out, &mut work).unwrap();
        let trace = out[0] + out[4] + out[8];
        assert!((trace - Complex::one()).abs() <= T::from_usize(64 * steps) * T::EPSILON);
    }
    // Given one step, when compared to four independently computed stages, then agree.
    let time = T::from_f64(0.125);
    let mut stages = vec![common::zeros(9); 4];
    let mut state = rho.clone();
    let mut rhs_work = common::zeros(18);
    for (stage, k) in stages.iter_mut().enumerate() {
        lindblad_rhs(&model, &state, k, &mut rhs_work).unwrap();
        let factor = if stage < 2 { time * T::HALF } else { time };
        state = rho
            .iter()
            .zip(k.iter())
            .map(|(y, k)| *y + k.scale(factor))
            .collect();
    }
    evolve_rk4(&model, &rho, time, 1, &mut out, &mut work).unwrap();
    for n in 0..9 {
        let sum =
            stages[0][n] + stages[1][n].scale(T::TWO) + stages[2][n].scale(T::TWO) + stages[3][n];
        let expected = rho[n] + sum.scale(time / T::from_usize(6));
        assert!(
            (out[n] - expected).abs()
                <= T::from_usize(16) * T::EPSILON * expected.abs().max(T::ONE)
        );
    }
    // Given invalid arguments, when checked, then the first argument names the error.
    for steps in [0, 1_048_577] {
        assert!(matches!(
            evolve_rk4(&model, &rho, T::ONE, steps, &mut [], &mut []),
            Err(Error::InvalidInput { name: "steps", .. })
        ));
    }
    for (input, time, steps, out_len, work_len, name) in [
        (&rho[..8], T::NAN, 0, 0, 0, "rho0"),
        (&rho[..], T::INFINITY, 0, 0, 0, "t"),
        (&rho[..], T::ONE, 1, 8, 0, "out"),
        (&rho[..], T::ONE, 1, 9, 44, "work"),
    ] {
        assert!(matches!(evolve_rk4(&model, input, time, steps,
            &mut out[..out_len], &mut work[..work_len]),
            Err(Error::InvalidInput { name: got, .. }) if got == name));
    }
    // Given extra buffer capacity, when evolved, then tails stay untouched.
    let sentinel = c(17.0, -3.0);
    let mut padded_out = vec![sentinel; 11];
    let mut padded_work = vec![sentinel; 47];
    evolve_rk4(&model, &rho, time, 1, &mut padded_out, &mut padded_work).unwrap();
    for z in padded_out[9..].iter().chain(&padded_work[45..]) {
        assert!((*z - sentinel).abs() <= T::ZERO);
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

/// Given decay at rate one, when steps double, then fourth-order error falls about sixteenfold.
#[test]
fn fourth_order_convergence() {
    let z = Complex::<f64>::zero();
    let h = [z; 4];
    let jumps = [z, Complex::one(), z, z];
    let model = Model::new(2, &h, &jumps, &[1.0]).unwrap();
    let rho = [z, z, z, Complex::one()];
    let mut out = [z; 4];
    let mut work = [z; 20];
    let mut errors = Vec::new();
    for steps in [16, 32] {
        evolve_rk4(&model, &rho, 1.0, steps, &mut out, &mut work).unwrap();
        errors.push((out[3].re - libm::exp(-1.0)).abs());
    }
    assert!((12.0..20.0).contains(&(errors[0] / errors[1])));
}

fn evolved<T: Float>() -> Vec<T> {
    let [h, jumps, rho] = three_level::<T>();
    let rates = [T::from_f64(0.75), T::HALF];
    let model = Model::new(3, &h, &jumps, &rates).unwrap();
    let mut out = common::zeros(9);
    let mut work = common::zeros(45);
    evolve_rk4(&model, &rho, T::from_f64(2.0), 64, &mut out, &mut work).unwrap();
    common::flat(&out)
}

/// Given identical dyadic inputs, when evolved in both types, then f32 agrees with f64.
#[test]
fn precisions_agree() {
    for (a, b) in evolved::<f32>().iter().zip(evolved::<f64>()) {
        assert!((f64::from(*a) - b).abs() <= 1024.0 * common::eps::<f32>() * b.abs().max(1.0));
    }
}
