//! Quantum jump replay routes O/X and independent properties (route P).
#[cfg(test)]
mod common;

use ricemath_lindblad::jumps::{apply_jump, jump_probabilities, normalize_ket};
use ricemath_lindblad::{Complex, Error, Float, Model};

fn replay_all<T: Float>() {
    let r = common::replay::<T, _>("normalize_ket", |_, i, a| {
        let mut out = common::zeros(i[0]);
        let norm = normalize_ket(i[0], &common::cm(a), &mut out)?;
        let mut result = vec![norm];
        result.extend(common::flat(&out));
        Ok(result)
    });
    assert_eq!((r.rows, r.error_rows, r.x_rows), (11, 4, 7));
    let r = common::replay::<T, _>("jump_probabilities", |_, i, a| {
        let p = common::parts(i, a);
        let m = p.model()?;
        let mut out = vec![T::ZERO; m.jump_count()];
        let total = jump_probabilities(&m, &common::cm(&p.rest), &mut out)?;
        let mut result = vec![total];
        result.extend(out);
        Ok(result)
    });
    assert_eq!((r.rows, r.error_rows, r.x_rows), (11, 7, 4));
    let r = common::replay::<T, _>("apply_jump", |_, i, a| {
        let p = common::parts(i, a);
        let m = p.model()?;
        let mut out = common::zeros(i[0]);
        apply_jump(&m, i[4], &common::cm(&p.rest), &mut out)?;
        Ok(common::flat(&out))
    });
    assert_eq!((r.rows, r.error_rows, r.x_rows), (18, 9, 9));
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

fn normalization<T: Float>() {
    for d in [1, 2, 7, 16] {
        let psi: Vec<_> = (0..d)
            .map(|i| Complex::new(T::from_usize(i + 1), T::HALF))
            .collect();
        let mut out = common::zeros(d + 1);
        out[d] = c(7.0, 0.0);
        let norm = normalize_ket(d, &psi, &mut out).unwrap();
        assert!(norm > T::ZERO);
        let sq = out[..d].iter().fold(T::ZERO, |s, z| s + z.norm_sqr());
        assert!(common::close(sq, T::ONE, 4.0 * T::from_usize(d).to_f64()));
        for (a, b) in out.iter().zip(&psi) {
            assert!(common::close(a.re * norm, b.re, 4.0));
            assert!(common::close(a.im * norm, b.im, 4.0));
        }
        assert!(common::close(out[d].re, T::from_f64(7.0), 0.0));
    }
}

#[test]
fn normalized_kets_are_positive_unit_multiples() {
    normalization::<f32>();
    normalization::<f64>();
}

#[test]
fn tiny_and_huge_f32_kets() {
    for exponent in [-100, 100] {
        let scale = Float::scale_pow2(1.0_f32, exponent);
        let psi = [Complex::new(scale, -scale), Complex::real(scale)];
        let mut out = common::zeros(2);
        let norm = normalize_ket(2, &psi, &mut out).unwrap();
        assert!(norm.is_finite() && norm > 0.0);
        assert!(out.iter().all(|z| z.is_finite()));
        assert!(common::close(
            out.iter().map(|z| z.norm_sqr()).sum::<f32>(),
            1.0,
            8.0
        ));
        for (a, b) in out.iter().zip(&psi) {
            assert!(common::close(a.re * (norm / scale), b.re / scale, 8.0));
        }
    }
}

fn jump_properties<T: Float>() -> Vec<T> {
    let z = Complex::zero();
    let h = [z; 4];
    let jumps = [
        c(0.25, 0.5),
        c(1.0, -0.25),
        c(-0.5, 0.25),
        c(0.75, 0.0),
        c(0.0, 1.0),
        z,
        z,
        c(0.0, -1.0),
    ];
    let rates = [T::from_f64(0.75), T::HALF];
    let model = Model::new(2, &h, &jumps, &rates).unwrap();
    let psi = [c(0.75, -0.5), c(-0.25, 0.125)];
    let mut out = [T::ZERO; 3];
    out[2] = T::from_f64(9.0);
    let total = jump_probabilities(&model, &psi, &mut out).unwrap();
    // Independently build sum gamma L^dagger L, then its quadratic form.
    let mut expected = z;
    for i in 0..2 {
        for j in 0..2 {
            let mut entry = z;
            for k in 0..2 {
                for q in 0..2 {
                    entry = entry
                        + (jumps[k * 4 + q * 2 + i].conj() * jumps[k * 4 + q * 2 + j])
                            .scale(rates[k]);
                }
            }
            expected = expected + psi[i].conj() * entry * psi[j];
        }
    }
    assert!(common::close(total, expected.re, 16.0));
    assert!(common::close(expected.im, T::ZERO, 16.0));
    assert!(common::close(total, out[0] + out[1], 16.0));
    assert!(common::close(out[2], T::from_f64(9.0), 0.0));
    let mut ket = [z; 3];
    ket[2] = c(7.0, 0.0);
    apply_jump(&model, 0, &psi, &mut ket).unwrap();
    let mut result = vec![total, out[0], out[1]];
    result.extend(common::flat(&ket[..2]));
    let norm = normalize_ket(2, &psi, &mut ket).unwrap();
    result.push(norm);
    result.extend(common::flat(&ket[..2]));
    let eigenvector = [Complex::one(), z];
    apply_jump(&model, 1, &eigenvector, &mut ket).unwrap();
    assert!(common::close(ket[0].re, T::ZERO, 8.0));
    assert!(common::close(ket[0].im, T::ONE, 8.0));
    assert!(common::close(ket[1].abs(), T::ZERO, 8.0));
    assert!(common::close(ket[2].re, T::from_f64(7.0), 0.0));
    result
}

#[test]
fn rates_quadratic_form_eigenvector_and_precision() {
    let a = jump_properties::<f32>();
    let b = jump_properties::<f64>();
    for (a, b) in a.iter().zip(&b) {
        assert!(common::close(*a, <f32 as Float>::from_f64(*b), 64.0));
    }
}

#[test]
fn errors_and_empty_model() {
    let z = Complex::<f64>::zero();
    let h = [z; 4];
    let jumps = [z, Complex::one(), z, z];
    let m = Model::new(2, &h, &jumps, &[0.0]).unwrap();
    let mut out = [z; 2];
    assert!(matches!(
        normalize_ket(2, &[z; 2], &mut out),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        apply_jump(&m, 0, &[Complex::one(), z], &mut out),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        apply_jump(&m, 1, &[], &mut []),
        Err(Error::InvalidInput { name: "which", .. })
    ));
    apply_jump(&m, 0, &[z, Complex::one()], &mut out).unwrap();
    assert!(common::close(out[0].re, 1.0, 0.0));
}

#[test]
fn argument_order_and_empty_model() {
    let z = Complex::<f64>::zero();
    let h = [z; 4];
    let jumps = [z; 4];
    let m = Model::new(2, &h, &jumps, &[1.0]).unwrap();
    assert!(matches!(
        normalize_ket::<f64>(0, &[], &mut []),
        Err(Error::InvalidInput { name: "d", .. })
    ));
    assert!(matches!(
        normalize_ket::<f64>(2, &[], &mut []),
        Err(Error::InvalidInput { name: "psi", .. })
    ));
    assert!(matches!(
        normalize_ket(2, &[z; 2], &mut []),
        Err(Error::InvalidInput { name: "out", .. })
    ));
    assert!(matches!(
        jump_probabilities(&m, &[], &mut []),
        Err(Error::InvalidInput { name: "psi", .. })
    ));
    assert!(matches!(
        jump_probabilities(&m, &[z; 2], &mut []),
        Err(Error::InvalidInput { name: "out", .. })
    ));
    assert!(matches!(
        apply_jump(&m, 0, &[], &mut []),
        Err(Error::InvalidInput { name: "psi", .. })
    ));
    assert!(matches!(
        apply_jump(&m, 0, &[z; 2], &mut []),
        Err(Error::InvalidInput { name: "out", .. })
    ));
    let empty = Model::new(2, &h, &[], &[]).unwrap();
    assert!(common::close(
        jump_probabilities(&empty, &[z; 2], &mut []).unwrap(),
        0.0,
        0.0
    ));
}
