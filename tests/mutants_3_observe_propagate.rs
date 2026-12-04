//! Tests that kill mutants in observe (Jacobi), propagate (correlation series) and qubit.

use ricemath_lindblad::observe::{hermitian_eigensystem, hermitian_eigenvalues};
use ricemath_lindblad::propagate::correlation_series;
use ricemath_lindblad::qubit::qubit_thermal_relaxation;
use ricemath_lindblad::{Complex, Error, Model};

fn zeros(n: usize) -> Vec<Complex<f64>> {
    vec![Complex::new(0.0_f64, 0.0); n]
}

#[test]
fn scale_uses_every_entry() {
    // The last diagonal entry is far larger than all others. The scale must see it,
    // or the scaled entry overflows and the call fails.
    let mut a = zeros(9);
    for k in [0, 1, 3, 4] {
        a[k] = Complex::new(1.0e-300_f64, 0.0);
    }
    a[8] = Complex::new(1.0e300_f64, 0.0);
    let mut out = [0.0_f64; 3];
    let mut work = zeros(9);
    hermitian_eigenvalues(3, &a, &mut out, &mut work).unwrap();
    assert_eq!(out[2].to_bits(), 1.0e300_f64.to_bits());
}

#[test]
fn off_diagonal_at_the_tolerance_is_converged() {
    // Off-diagonal norm 2.1e-16 is below eps * norm: no rotation, diagonal returned exactly.
    let tiny = 1.5e-16_f64;
    let a = [
        Complex::new(1.0_f64, 0.0),
        Complex::new(tiny, 0.0),
        Complex::new(tiny, 0.0),
        Complex::new(1.0, 0.0),
    ];
    let mut out = [0.0_f64; 2];
    let mut work = zeros(4);
    hermitian_eigenvalues(2, &a, &mut out, &mut work).unwrap();
    assert_eq!(out[0].to_bits(), 1.0_f64.to_bits());
    assert_eq!(out[1].to_bits(), 1.0_f64.to_bits());
}

#[test]
fn equal_diagonal_gives_the_positive_first_vector() {
    // [[1,1],[1,1]]: eigenvalues 0 and 2; the eigenvalue-0 vector is (1,-1)/sqrt 2.
    let one = Complex::new(1.0_f64, 0.0);
    let a = [one; 4];
    let mut values = [0.0_f64; 2];
    let mut vectors = zeros(4);
    let mut work = zeros(4);
    hermitian_eigensystem(2, &a, &mut values, &mut vectors, &mut work).unwrap();
    let r = 0.5_f64.sqrt();
    assert!(values[0].abs() < 1e-15 && (values[1] - 2.0).abs() < 1e-15);
    assert!((vectors[0].re - r).abs() < 1e-14);
    assert!((vectors[2].re + r).abs() < 1e-14);
    assert!((vectors[1].re - r).abs() < 1e-14);
    assert!((vectors[3].re - r).abs() < 1e-14);
}

#[test]
fn equal_eigenvalues_keep_their_vectors() {
    let mut a = zeros(9);
    for k in [0, 4, 8] {
        a[k] = Complex::new(1.0_f64, 0.0);
    }
    let mut values = [0.0_f64; 3];
    let mut vectors = zeros(9);
    let mut work = zeros(9);
    hermitian_eigensystem(3, &a, &mut values, &mut vectors, &mut work).unwrap();
    for (k, z) in vectors.iter().enumerate() {
        let want = if k % 4 == 0 { 1.0_f64 } else { 0.0 };
        assert_eq!(z.re.to_bits(), want.to_bits());
    }
}

#[test]
fn correlation_series_work_boundary() {
    // d = 2: n = 4, the work needs 4 n^2 + 2 n = 72 entries.
    let h = zeros(4);
    let model = Model::new(2, &h, &[], &[]).unwrap();
    let id = zeros(4);
    let mut out = zeros(2);
    let mut short = zeros(71);
    let got = correlation_series(&model, &id, &id, &id, 0.5_f64, &mut out, &mut short);
    assert!(matches!(got, Err(Error::InvalidInput { name: "work", .. })));
    let mut exact = zeros(72);
    assert_eq!(
        correlation_series(&model, &id, &id, &id, 0.5_f64, &mut out, &mut exact),
        Ok(())
    );
}

#[test]
fn thermal_relaxation_rejects_overflowing_coherence_alone() {
    // Populations are finite; only the rotated coherence overflows (cos = sin at pi/4).
    let big = 1.7e308_f64;
    let rho = [
        Complex::new(0.0_f64, 0.0),
        Complex::new(big, big),
        Complex::new(big, -big),
        Complex::new(0.0, 0.0),
    ];
    let mut out = zeros(4);
    let omega = core::f64::consts::FRAC_PI_4;
    let got = qubit_thermal_relaxation(0.0, 0.0, 0.0, omega, &rho, 1.0, &mut out);
    assert!(matches!(got, Err(Error::NoValue { .. })), "{got:?}");
}
