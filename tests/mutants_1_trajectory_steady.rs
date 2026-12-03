//! Regression tests for trajectory, steady-state and adaptive mutation boundaries.
#[cfg(test)]
mod common;

use ricemath_lindblad::{
    Complex, Error, Model, evolve_adaptive, jump_trajectory, no_jump_evolve, steady_state,
};

// Given exact scratch minima, when one entry is missing, then checks precede computation.
#[test]
fn trajectory_scratch_boundaries() {
    let z = Complex::<f64>::zero();
    let h = [z; 4];
    let model = Model::new(2, &h, &[], &[]).unwrap();
    let psi = [Complex::one(), z];
    let mut out = [z; 2];
    let mut work = [z; 20];
    assert_eq!(
        no_jump_evolve(&model, &psi, 0.0, &mut out, &mut work[..16]),
        Ok(1.0)
    );
    assert!(matches!(
        no_jump_evolve(&model, &psi, 0.0, &mut out, &mut work[..15]),
        Err(Error::InvalidInput { name: "work", .. })
    ));
    assert_eq!(
        jump_trajectory(&model, &psi, 0.0, &[0.5], &mut out, &mut work),
        Ok(0)
    );
    assert!(matches!(
        jump_trajectory(&model, &psi, 0.0, &[0.5], &mut out, &mut work[..19]),
        Err(Error::InvalidInput { name: "work", .. })
    ));
}

// Given an endpoint survival equality and equal channel weights, when sampled, then a jump
// occurs and the channel after the cumulative equality is selected.
#[test]
fn endpoint_and_channel_equalities() {
    let z = Complex::<f64>::zero();
    let o = Complex::one();
    let h = [z; 4];
    let jumps = [z, o, z, z, o, z, z, o];
    let model = Model::new(2, &h, &jumps, &[1.0, 1.0]).unwrap();
    let psi = [z, o];
    let mut out = [z; 2];
    let mut work = [z; 20];
    let q = no_jump_evolve(&model, &psi, 0.5, &mut out, &mut work).unwrap();
    assert_eq!(
        jump_trajectory(&model, &psi, 0.5, &[q, 0.5, 0.5], &mut out, &mut work),
        Ok(1)
    );
    assert!(out[0].abs() <= 0.0);
    assert!((out[1] - o).abs() <= 1e-15);
}

// Given a weak but resolvable decay, when solved, then tiny pivots remain above the threshold.
#[test]
fn steady_small_resolvable_rate() {
    let z = Complex::<f64>::zero();
    let h = [z; 4];
    let lower = [z, Complex::one(), z, z];
    let model = Model::new(2, &h, &lower, &[64.0 * f64::EPSILON]).unwrap();
    let mut out = [z; 4];
    let mut work = [z; 20];
    steady_state(&model, &mut out, &mut work).unwrap();
    assert!((out[0] - Complex::one()).abs() <= 1e-15);
    assert!(out[3].abs() <= 1e-15);
}

// Given a stationary state, when the controller grows zero-error steps by five, then four
// accepted steps cover any positive normal duration from its initial 1/64 step.
#[test]
fn adaptive_zero_error_schedule() {
    let z = Complex::<f64>::zero();
    let h = [z; 4];
    let model = Model::new(2, &h, &[], &[]).unwrap();
    let rho = [Complex::one(), z, z, z];
    let mut out = [z; 4];
    let mut work = [z; 48];
    for t in [0.125, 1.0, 8.0] {
        assert_eq!(
            evolve_adaptive(&model, &rho, t, 1e-6, &mut out, &mut work),
            Ok(4)
        );
        assert_eq!(out[0].re.to_bits(), 1.0_f64.to_bits());
    }
}

// Given states above the unit scale, when amplitudes double, then relative step control
// and linear evolution agree, including the accepted-step count.
#[test]
fn adaptive_relative_scale() {
    let z = Complex::<f64>::zero();
    let h = [z; 4];
    let lower = [z, Complex::one(), z, z];
    let model = Model::new(2, &h, &lower, &[1.0]).unwrap();
    let mut counts = [0; 2];
    for (slot, scale) in counts.iter_mut().zip([32.0, 64.0]) {
        let rho = [z, z, z, Complex::real(scale)];
        let mut out = [z; 4];
        let mut work = [z; 48];
        *slot = evolve_adaptive(&model, &rho, 4.0, 1e-8, &mut out, &mut work).unwrap();
        assert!((out[3].re / scale - libm::exp(-4.0)).abs() < 1e-8);
    }
    assert_eq!(counts[0], counts[1]);
}

// Given a positive subnormal duration whose initial step underflows, when no progress is
// possible, then the finite attempt budget returns its documented error.
#[test]
fn adaptive_underflow_hits_attempt_limit() {
    let z = Complex::<f64>::zero();
    let h = [z];
    let model = Model::new(1, &h, &[], &[]).unwrap();
    let mut out = [z];
    let mut work = [z; 12];
    assert_eq!(
        evolve_adaptive(
            &model,
            &[Complex::one()],
            f64::from_bits(1),
            1e-6,
            &mut out,
            &mut work
        ),
        Err(Error::NoValue {
            reason: "the step limit was reached"
        })
    );
}

// Given subnormal channel weights, when the target rounds up to the total, then the
// fallback selects the last positive channel and skips a trailing zero channel.
#[test]
fn rounded_channel_target_uses_positive_fallback() {
    let z = Complex::<f32>::zero();
    let h = [z];
    let jumps = [Complex::one(), z];
    let rates = [f32::from_bits(4), 1.0];
    let model = Model::new(1, &h, &jumps, &rates).unwrap();
    let mut out = [z];
    let mut work = [z; 5];
    let q = no_jump_evolve(&model, &[Complex::one()], 1e38, &mut out, &mut work).unwrap();
    assert!(q < f32::from_bits(1.0_f32.to_bits() - 1));
    assert_eq!(
        jump_trajectory(
            &model,
            &[Complex::one()],
            1e38,
            &[
                f32::from_bits(1.0_f32.to_bits() - 1),
                f32::from_bits(1.0_f32.to_bits() - 1),
                0.1,
            ],
            &mut out,
            &mut work,
        ),
        Ok(1)
    );
    assert_eq!(out[0].re.to_bits(), 1.0_f32.to_bits());
}

// Given smooth exponential decay, when tolerance is 1e-8, then fifth-order step
// control reaches the accurate solution within forty accepted steps.
#[test]
fn adaptive_controller_efficiency() {
    let z = Complex::<f64>::zero();
    let h = [z; 4];
    let lower = [z, Complex::one(), z, z];
    let model = Model::new(2, &h, &lower, &[1.0]).unwrap();
    let mut out = [z; 4];
    let mut work = [z; 48];
    let steps = evolve_adaptive(
        &model,
        &[z, z, z, Complex::one()],
        4.0,
        1e-8,
        &mut out,
        &mut work,
    )
    .unwrap();
    assert!(steps <= 40, "accepted steps: {steps}");
    assert!((out[3].re - libm::exp(-4.0)).abs() < 1e-8);
}

// Given a trace pivot of one, when the rate makes its scaled threshold exactly
// one, then the solver rejects it; a rate half as large remains resolvable.
#[test]
fn steady_scaled_pivot_threshold() {
    let z = Complex::<f64>::zero();
    let h = [z; 4];
    let lower = [z, Complex::one(), z, z];
    let mut out = [z; 4];
    let mut work = [z; 20];
    for (power, rejected) in [(49, false), (50, true)] {
        let rates = [libm::scalbn(1.0, power)];
        let model = Model::new(2, &h, &lower, &rates).unwrap();
        let result = steady_state(&model, &mut out, &mut work);
        assert_eq!(result.is_err(), rejected);
        if rejected {
            assert_eq!(
                result,
                Err(Error::NoValue {
                    reason: "the steady state is not unique"
                })
            );
        }
    }
}
