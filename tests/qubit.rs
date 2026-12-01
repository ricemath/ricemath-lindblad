//! Tests of the closed forms of one qubit: replay of every fixture row, and the route P
//! properties (trace, Hermiticity, limits, scaling and `f32` against `f64`).

#[cfg(test)]
mod common;

use ricemath_lindblad::qubit::{driven_qubit_steady_state, qubit_relaxation};
use ricemath_lindblad::{Complex, Error, Float};

fn replay_all<T: Float>() -> [(usize, usize, usize); 2] {
    let relaxation = common::replay::<T, _>("qubit_relaxation", |_, _, a| {
        let mut out = common::zeros(4);
        qubit_relaxation(a[0], a[1], a[2], &common::cm(&a[3..11]), a[11], &mut out)?;
        Ok(common::flat(&out))
    });
    let steady = common::replay::<T, _>("driven_qubit_steady_state", |_, _, a| {
        let mut out = common::zeros(4);
        driven_qubit_steady_state(a[0], a[1], a[2], a[3], &mut out)?;
        Ok(common::flat(&out))
    });
    [
        (relaxation.rows, relaxation.error_rows, relaxation.x_rows),
        (steady.rows, steady.error_rows, steady.x_rows),
    ]
}

#[test]
fn replay_f64() {
    assert_eq!(replay_all::<f64>(), [(13, 5, 8), (12, 4, 8)]);
}

#[test]
fn replay_f32() {
    assert_eq!(replay_all::<f32>(), [(13, 5, 8), (12, 4, 8)]);
}

fn sample_rho() -> [Complex<f64>; 4] {
    let coherence = Complex::new(0.2, -0.15);
    [
        Complex::real(0.25),
        coherence.conj(),
        coherence,
        Complex::real(0.75),
    ]
}

fn hermitian_by_bits(state: &[Complex<f64>]) {
    assert_eq!(state[0].im.to_bits(), 0.0_f64.to_bits());
    assert_eq!(state[3].im.to_bits(), 0.0_f64.to_bits());
    assert_eq!(state[1].re.to_bits(), state[2].re.to_bits());
    assert_eq!(state[1].im.to_bits(), (-state[2].im).to_bits());
}

/// Route P: `t = 0` returns `rho0` on the real diagonal and the lower triangle, by bits.
#[test]
fn zero_time_returns_rho0_by_bits() {
    let rho0 = sample_rho();
    let mut out = [Complex::zero(); 4];
    qubit_relaxation(0.5, 0.25, -1.7, &rho0, 0.0, &mut out).unwrap();
    assert_eq!(out[0].re.to_bits(), rho0[0].re.to_bits());
    assert_eq!(out[3].re.to_bits(), rho0[3].re.to_bits());
    assert_eq!(out[2].re.to_bits(), rho0[2].re.to_bits());
    assert_eq!(out[2].im.to_bits(), rho0[2].im.to_bits());
    hermitian_by_bits(&out);
}

/// Route P: the trace is 1 within 8 eps and the matrix is Hermitian by bits.
#[test]
fn trace_is_one_and_matrix_is_hermitian() {
    let rho0 = sample_rho();
    for t in [0.0_f64, 1.0e-6, 0.5, 2.0, 60.0] {
        let mut out = [Complex::zero(); 4];
        qubit_relaxation(0.3, 0.1, 1.5, &rho0, t, &mut out).unwrap();
        assert!(common::close(out[0].re + out[3].re, 1.0, 8.0));
        hermitian_by_bits(&out);
    }
    let rates = [
        (0.0, 1.0, 1.0, 0.0),
        (1.0, -0.5, 0.25, 0.125),
        (8.0, 3.0, 0.5, 1.0),
    ];
    for (drive, detuning, gamma1, gamma_phi) in rates {
        let mut out = [Complex::zero(); 4];
        driven_qubit_steady_state(drive, detuning, gamma1, gamma_phi, &mut out).unwrap();
        assert!(common::close(out[0].re + out[3].re, 1.0, 8.0));
        hermitian_by_bits(&out);
    }
}

/// Route P: for `t = 60` and `gamma1 = 1` the populations are `|g><g|` within `1e-20`.
#[test]
fn long_time_populations_are_the_ground_state() {
    let rho0 = sample_rho();
    let mut out = [Complex::zero(); 4];
    qubit_relaxation(1.0, 0.25, 2.0, &rho0, 60.0, &mut out).unwrap();
    assert!((out[0].re - 1.0).abs() <= 1e-20);
    assert!(out[3].re.abs() <= 1e-20);
    assert_eq!(out[0].im.to_bits(), 0.0_f64.to_bits());
    assert_eq!(out[3].im.to_bits(), 0.0_f64.to_bits());
}

/// Route P: `|rho_eg(t)| = |rho_eg(0)| exp(-(gamma1 / 2 + gamma_phi) t)` within 64 eps.
#[test]
fn coherence_modulus_follows_the_decay() {
    let rho0 = sample_rho();
    let initial = rho0[2].abs();
    let sets = [
        (0.5, 0.25, 1.0, 1.5),
        (0.0, 0.5, -2.0, 1.0),
        (2.0, 0.125, 10.0, 0.5),
    ];
    for (gamma1, gamma_phi, omega, t) in sets {
        let mut out = [Complex::zero(); 4];
        qubit_relaxation(gamma1, gamma_phi, omega, &rho0, t, &mut out).unwrap();
        let gamma2 = gamma1 / 2.0 + gamma_phi;
        let want = initial * (-(gamma2 * t)).exp();
        assert!(common::close(out[2].abs(), want, 64.0));
    }
}

/// Route P: `rho_ee` of the steady state is below 1/2 and rises with `omega_rabi`.
#[test]
fn steady_excitation_is_below_one_half_and_rises() {
    let mut previous = -1.0_f64;
    for drive in [0.0, 0.25, 1.0, 4.0, 16.0] {
        let mut out = [Complex::zero(); 4];
        driven_qubit_steady_state(drive, 0.5, 1.0, 0.25, &mut out).unwrap();
        let excited = out[3].re;
        assert!(excited < 0.5);
        assert!(excited > previous);
        previous = excited;
    }
}

/// Route P: scaling all four inputs by `2^40` leaves the steady state within 16 eps.
#[test]
fn scaling_the_rates_leaves_the_steady_state() {
    let mut plain = [Complex::zero(); 4];
    let mut scaled = [Complex::zero(); 4];
    driven_qubit_steady_state(1.25, -0.5, 0.75, 0.125, &mut plain).unwrap();
    driven_qubit_steady_state(
        1.25_f64.scale_pow2(40),
        (-0.5_f64).scale_pow2(40),
        0.75_f64.scale_pow2(40),
        0.125_f64.scale_pow2(40),
        &mut scaled,
    )
    .unwrap();
    for (left, right) in plain.iter().zip(&scaled) {
        assert!(common::close(left.re, right.re, 16.0));
        assert!(common::close(left.im, right.im, 16.0));
    }
}

/// Route P: `gamma1 = 0` is `InvalidInput` `"gamma1"`.
#[test]
fn zero_gamma1_is_invalid_input() {
    let mut out = [Complex::zero(); 4];
    let err = driven_qubit_steady_state(1.0, 0.0, 0.0, 0.5, &mut out);
    assert!(matches!(
        err,
        Err(Error::InvalidInput { name: "gamma1", .. })
    ));
}

fn as_f32(value: f64) -> f32 {
    <f32 as Float>::from_f64(value)
}

fn agrees(got: Complex<f32>, expect: Complex<f64>) {
    assert!(common::close(got.re, as_f32(expect.re), 256.0));
    assert!(common::close(got.im, as_f32(expect.im), 256.0));
}

/// Route P: an `f32` result agrees with `f64` within 256 eps of `f32`.
#[test]
fn f32_agrees_with_f64() {
    let rho0 = sample_rho();
    let rho32: [Complex<f32>; 4] = [
        Complex::new(as_f32(rho0[0].re), as_f32(rho0[0].im)),
        Complex::new(as_f32(rho0[1].re), as_f32(rho0[1].im)),
        Complex::new(as_f32(rho0[2].re), as_f32(rho0[2].im)),
        Complex::new(as_f32(rho0[3].re), as_f32(rho0[3].im)),
    ];
    for (gamma1, gamma_phi, omega, t) in [(0.5_f64, 0.25, 1.0, 0.5), (1.0e-6, 1.0e-7, 3.0, 0.5)] {
        let mut wide = [Complex::zero(); 4];
        let mut narrow = [Complex::<f32>::zero(); 4];
        qubit_relaxation(gamma1, gamma_phi, omega, &rho0, t, &mut wide).unwrap();
        qubit_relaxation(
            as_f32(gamma1),
            as_f32(gamma_phi),
            as_f32(omega),
            &rho32,
            as_f32(t),
            &mut narrow,
        )
        .unwrap();
        for (got, expect) in narrow.iter().zip(&wide) {
            agrees(*got, *expect);
        }
    }
    for (drive, detuning, gamma1, gamma_phi) in
        [(1.0_f64, -0.25, 0.5, 0.125), (1.25, -0.5, 0.75, 0.125)]
    {
        let mut wide = [Complex::zero(); 4];
        let mut narrow = [Complex::<f32>::zero(); 4];
        driven_qubit_steady_state(drive, detuning, gamma1, gamma_phi, &mut wide).unwrap();
        driven_qubit_steady_state(
            as_f32(drive),
            as_f32(detuning),
            as_f32(gamma1),
            as_f32(gamma_phi),
            &mut narrow,
        )
        .unwrap();
        for (got, expect) in narrow.iter().zip(&wide) {
            agrees(*got, *expect);
        }
        let mut wide_scaled = [Complex::zero(); 4];
        let mut narrow_scaled = [Complex::<f32>::zero(); 4];
        driven_qubit_steady_state(
            drive.scale_pow2(40),
            detuning.scale_pow2(40),
            gamma1.scale_pow2(40),
            gamma_phi.scale_pow2(40),
            &mut wide_scaled,
        )
        .unwrap();
        driven_qubit_steady_state(
            as_f32(drive).scale_pow2(40),
            as_f32(detuning).scale_pow2(40),
            as_f32(gamma1).scale_pow2(40),
            as_f32(gamma_phi).scale_pow2(40),
            &mut narrow_scaled,
        )
        .unwrap();
        for (got, expect) in narrow_scaled.iter().zip(&wide_scaled) {
            agrees(*got, *expect);
        }
    }
}
