//! Tests that kill mutants in observe (fidelity work check), propagate (exact evolution) and qubit.

#[cfg(test)]
mod common;

use ricemath_lindblad::observe::state_fidelity;
use ricemath_lindblad::propagate::evolve_exact;
use ricemath_lindblad::qubit::qubit_thermal_relaxation;
use ricemath_lindblad::{Complex, Error, Model};

fn zeros(n: usize) -> Vec<Complex<f64>> {
    vec![Complex::new(0.0_f64, 0.0); n]
}

/// The maximally mixed qubit state `I/2`, entries in row-major order.
fn mixed_qubit() -> [Complex<f64>; 4] {
    [
        Complex::new(0.5_f64, 0.0),
        Complex::new(0.0, 0.0),
        Complex::new(0.0, 0.0),
        Complex::new(0.5, 0.0),
    ]
}

fn names_work(e: &Error) -> bool {
    format!("{e:?}").contains("\"work\"")
}

#[test]
fn fidelity_rejects_short_work_for_two_levels() {
    // d = 2 needs 4 * d * d = 16 work entries. Every shorter buffer is an error that names `work`,
    // never a panic. The length 3 is shorter than one d*d block.
    let rho = mixed_qubit();
    for len in [0_usize, 3, 4, 15] {
        let mut work = zeros(len);
        let e = state_fidelity(2, &rho, &rho, &mut work).unwrap_err();
        assert!(names_work(&e), "len {len}: {e:?}");
    }
    let mut work = zeros(16);
    let f = state_fidelity(2, &rho, &rho, &mut work).unwrap();
    assert!(common::close(f, 1.0, 1.0e-14), "{f}");
}

#[test]
fn exact_evolution_rejects_short_work_for_two_levels() {
    // dim 2 gives n = 4 and size = n * n = 16, so work needs 4 * 16 = 64 entries.
    let h = zeros(4);
    let model = Model::new(2, &h, &[], &[]).unwrap();
    let rho = mixed_qubit();
    let mut out = zeros(4);
    for len in [0_usize, 3, 15, 63] {
        let mut work = zeros(len);
        let e = evolve_exact(&model, &rho, 1.0_f64, &mut out, &mut work).unwrap_err();
        assert!(names_work(&e), "len {len}: {e:?}");
    }
    let mut work = zeros(64);
    evolve_exact(&model, &rho, 1.0_f64, &mut out, &mut work).unwrap();
    // H = 0 and no jump: the state does not change.
    for (k, z) in out.iter().enumerate() {
        assert!(common::close(z.re, rho[k].re, 1.0e-15), "{k}: {z:?}");
        assert!(common::close(z.im, 0.0, 1.0e-15), "{k}: {z:?}");
    }
}

#[test]
fn thermal_relaxation_never_returns_a_non_finite_ground_population() {
    // rho0 = diag(MAX, 0) with nbar = 0: the excited population stays exactly zero, and the
    // ground population is MAX * decay + MAX * remain. Where rounding makes that sum overflow,
    // the call must fail; it must never return Ok with a non-finite entry.
    let rho0 = [
        Complex::new(f64::MAX, 0.0),
        Complex::new(0.0, 0.0),
        Complex::new(0.0, 0.0),
        Complex::new(0.0, 0.0),
    ];
    let mut failures = 0_u32;
    for k in 1..=4000_u32 {
        let t = f64::from(k) * 1.0e-3;
        let mut out = zeros(4);
        match qubit_thermal_relaxation(1.0_f64, 0.0, 0.0, 0.0, &rho0, t, &mut out) {
            Ok(()) => {
                for z in &out {
                    assert!(z.is_finite(), "t {t}: {out:?}");
                }
            }
            Err(e) => {
                assert!(matches!(e, Error::NoValue { .. }), "t {t}: {e:?}");
                failures += 1;
            }
        }
    }
    assert!(failures > 0, "no overflow case in the grid");
}
