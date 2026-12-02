//! Routes O and X replay the generated entropy tables; route P checks state identities.
#[cfg(test)]
mod common;

use ricemath_lindblad::observe::{hermitian_eigenvalues, trace_distance, von_neumann_entropy};
use ricemath_lindblad::{Complex, Error, Float};

fn call<T: Float>(name: &str, i: &[usize], a: &[T]) -> Result<Vec<T>, Error> {
    let (d, an, bn, on, wn) = (i[0], i[1], i[2], i[3], i[4]);
    let rho = common::cm(&a[..2 * an]);
    let sigma = common::cm(&a[2 * an..2 * (an + bn)]);
    let mut work = common::zeros(wn);
    match name {
        "hermitian_eigenvalues" => {
            let mut out = vec![T::ZERO; on];
            hermitian_eigenvalues(d, &rho, &mut out, &mut work)?;
            Ok(out[..d].to_vec())
        }
        "von_neumann_entropy" => Ok(vec![von_neumann_entropy(d, &rho, &mut work)?]),
        _ => Ok(vec![trace_distance(d, &rho, &sigma, &mut work)?]),
    }
}

fn replay<T: Float>() {
    let t = common::Table::read_file(if T::MANTISSA_DIGITS == 53 {
        "../data/entropy.tsv"
    } else {
        "../data/entropy_f32.tsv"
    });
    assert_eq!(t.rows.len(), 36);
    for r in &t.rows {
        let name = &r[t.col("function")];
        let got = call::<T>(
            name,
            &common::ints(&r[t.col("ints")]),
            &common::args(&r[t.col("args")]),
        );
        let error = &r[t.col("error")];
        if let Some(want) = error.strip_prefix("InvalidInput:") {
            assert!(
                matches!(got, Err(Error::InvalidInput { name, .. }) if name == want),
                "{r:?}"
            );
        } else {
            let y: Vec<_> = got.unwrap().iter().map(|v| v.to_f64()).collect();
            let o = common::nums(&r[t.col("o")]);
            let x = common::nums(&r[t.col("x")]);
            let bound =
                common::num(&r[t.col("k")]) * common::eps::<T>() * common::num(&r[t.col("scale")]);
            assert_eq!(y.len(), o.len());
            assert_eq!(x.len(), o.len());
            for ((y, o), x) in y.iter().zip(&o).zip(&x) {
                assert!(common::within((y - o).abs(), bound), "O {r:?}: {y} vs {o}");
                assert!(
                    common::within((y - x).abs(), bound + (x - o).abs()),
                    "X {r:?}"
                );
            }
            if name == "hermitian_eigenvalues" {
                assert!(y.windows(2).all(|p| p[0] <= p[1]));
                let a = common::nums(&r[t.col("args")]);
                let d = y.len();
                let trace: f64 = (0..d).map(|i| a[2 * (i * d + i)]).sum();
                assert!(common::within(
                    (y.iter().sum::<f64>() - trace).abs(),
                    bound * f64::from_usize(d)
                ));
            }
        }
    }
}

#[test]
fn replay_f64() {
    replay::<f64>();
}
#[test]
fn replay_f32() {
    replay::<f32>();
}

fn properties<T: Float>() {
    for d in [1, 2, 3, 4, 8, 16] {
        let mut pure = common::zeros(d * d);
        pure[0] = Complex::one();
        let mixed: Vec<_> = (0..d * d)
            .map(|i| {
                Complex::real(if i / d == i % d {
                    T::ONE / T::from_usize(d)
                } else {
                    T::ZERO
                })
            })
            .collect();
        let mut w = common::zeros(d * d + d);
        let sp = von_neumann_entropy(d, &pure, &mut w).unwrap();
        let sm = von_neumann_entropy(d, &mixed, &mut w).unwrap();
        let aa = trace_distance(d, &pure, &pure, &mut w).unwrap();
        let ab = trace_distance(d, &pure, &mixed, &mut w).unwrap();
        let ba = trace_distance(d, &mixed, &pure, &mut w).unwrap();
        for (got, want) in [
            (sp, T::ZERO),
            (sm, T::from_usize(d).ln()),
            (aa, T::ZERO),
            (ab, ba),
        ] {
            assert!(common::close(got, want, 32.0));
        }
        assert!(ab >= T::ZERO && ab <= T::ONE);
    }
}
#[test]
fn state_properties() {
    properties::<f32>();
    properties::<f64>();
}

#[test]
fn precision_and_hermitian_view() {
    let a = [
        Complex::real(0.5),
        Complex::new(0.125, -0.25),
        Complex::new(0.125, 0.25),
        Complex::real(0.5),
    ];
    let b: Vec<_> = a
        .iter()
        .map(|z| Complex::new(f32::from_f64(z.re), f32::from_f64(z.im)))
        .collect();
    let mut x = [0.0; 3];
    let mut y = [0.0_f32; 2];
    let mut w = [Complex::zero(); 6];
    hermitian_eigenvalues(2, &a, &mut x, &mut w).unwrap();
    hermitian_eigenvalues(2, &b, &mut y, &mut [Complex::zero(); 4]).unwrap();
    for i in 0..2 {
        assert!(common::close(y[i], f32::from_f64(x[i]), 32.0));
    }
    let mut perturbed = a;
    perturbed[1].re += f64::EPSILON;
    perturbed[0].im = f64::EPSILON;
    let mut z = [0.0; 2];
    hermitian_eigenvalues(2, &perturbed, &mut z, &mut w).unwrap();
    for i in 0..2 {
        assert_eq!(x[i].to_bits(), z[i].to_bits());
    }
    assert_eq!(x[2].to_bits(), 0.0_f64.to_bits());
    assert_eq!(w[5].re.to_bits(), 0.0_f64.to_bits());
}
