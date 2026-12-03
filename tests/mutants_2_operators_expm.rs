//! Tests that kill mutants in operators, expm, error and propagate: buffer sizes and tolerances.

use ricemath_lindblad::{
    Complex, Error, Model, complex_expm, create, destroy, evolve_exact, number_operator,
    thermal_state,
};

fn junk() -> Complex<f64> {
    Complex::new(7.0_f64, -3.0)
}

fn num(k: usize) -> f64 {
    f64::from(u32::try_from(k).unwrap())
}

fn bits(z: Complex<f64>) -> (u64, u64) {
    (z.re.to_bits(), z.im.to_bits())
}

fn zero_bits() -> (u64, u64) {
    (0.0_f64.to_bits(), 0.0_f64.to_bits())
}

#[test]
fn operators_clear_the_whole_block() {
    // d = 3: d * d = 9 differs from d + d = 6 and d / d = 1.
    let d = 3;
    let mut a = [junk(); 9];
    destroy(d, &mut a).unwrap();
    let mut c = [junk(); 9];
    create(d, &mut c).unwrap();
    let mut n = [junk(); 9];
    number_operator(d, &mut n).unwrap();
    for i in 0..d {
        for j in 0..d {
            let k = i * d + j;
            let want_a = if j == i + 1 { num(i + 1).sqrt() } else { 0.0 };
            let want_c = if i == j + 1 { num(j + 1).sqrt() } else { 0.0 };
            let want_n = if i == j { num(i) } else { 0.0 };
            assert_eq!(bits(a[k]), (want_a.to_bits(), 0.0_f64.to_bits()));
            assert_eq!(bits(c[k]), (want_c.to_bits(), 0.0_f64.to_bits()));
            assert_eq!(bits(n[k]), (want_n.to_bits(), 0.0_f64.to_bits()));
        }
    }
}

#[test]
fn thermal_state_clears_and_checks_room() {
    let d = 3;
    let mut rho = [junk(); 9];
    thermal_state(d, 0.0_f64, &mut rho).unwrap();
    for (k, z) in rho.iter().enumerate() {
        let want = if k == 0 { 1.0_f64 } else { 0.0 };
        assert_eq!(bits(*z), (want.to_bits(), 0.0_f64.to_bits()));
    }
    // Weights are 1, q, q^2 with q = 1/2: the sum is 7/4, exact in binary.
    thermal_state(d, 1.0_f64, &mut rho).unwrap();
    assert_eq!(rho[0].re.to_bits(), (4.0_f64 / 7.0).to_bits());
    assert_eq!(rho[4].re.to_bits(), (2.0_f64 / 7.0).to_bits());
    assert_eq!(rho[8].re.to_bits(), (1.0_f64 / 7.0).to_bits());
    assert_eq!(bits(rho[1]), zero_bits());
    // An output one entry short is refused.
    let mut short = [Complex::<f64>::zero(); 3];
    assert!(matches!(
        thermal_state(2, 0.5_f64, &mut short),
        Err(Error::InvalidInput { name: "out", .. })
    ));
}

#[test]
fn expm_refuses_short_buffers() {
    let a = [Complex::<f64>::zero(); 4];
    let mut out3 = [Complex::<f64>::zero(); 3];
    let mut work8 = [Complex::<f64>::zero(); 8];
    assert!(matches!(
        complex_expm(2, &a, 1.0, &mut out3, &mut work8),
        Err(Error::InvalidInput { name: "out", .. })
    ));
    let mut out4 = [Complex::<f64>::zero(); 4];
    let mut work7 = [Complex::<f64>::zero(); 7];
    assert!(matches!(
        complex_expm(2, &a, 1.0, &mut out4, &mut work7),
        Err(Error::InvalidInput { name: "work", .. })
    ));
    assert_eq!(complex_expm(2, &a, 1.0, &mut out4, &mut work8), Ok(()));
}

fn pair(m: f64, delta: f64) -> [Complex<f64>; 4] {
    let z = Complex::new(m, 0.0);
    [z, Complex::new(m + delta, 0.0), Complex::new(m, 0.0), z]
}

#[test]
fn hermitian_tolerance_scales_with_the_entry_size() {
    let h = |m: f64, delta: f64| Model::new(2, &pair(m, delta), &[], &[]).map(|_| ());
    // Tolerance is 64 eps m: 32 eps m is accepted for large m, 128 eps m is refused for small m.
    let big = 1000.0_f64;
    assert!(h(big, 32.0 * f64::EPSILON * big).is_ok());
    let small = 0.001_f64;
    assert!(matches!(
        h(small, 128.0 * f64::EPSILON * small),
        Err(Error::InvalidInput { name: "h", .. })
    ));
}

#[test]
fn evolve_exact_refuses_short_work() {
    let h = [Complex::<f64>::zero(); 4];
    let model = Model::new(2, &h, &[], &[]).unwrap();
    let rho = [Complex::<f64>::zero(); 4];
    let mut out = [Complex::<f64>::zero(); 4];
    let mut work = [Complex::<f64>::zero(); 63];
    assert!(matches!(
        evolve_exact(&model, &rho, 1.0_f64, &mut out, &mut work),
        Err(Error::InvalidInput { name: "work", .. })
    ));
    let mut work = [Complex::<f64>::zero(); 64];
    assert_eq!(
        evolve_exact(&model, &rho, 1.0_f64, &mut out, &mut work),
        Ok(())
    );
}
