//! O/X reference replay and P eigenvector and squared-fidelity identities.
#[cfg(test)]
mod common;
use common::{Table, args, close, cm, eps, ints, num, nums, within, zeros};
use ricemath_lindblad::observe::{
    hermitian_eigensystem as eigen, state_fidelity as fidelity, trace_distance,
};
use ricemath_lindblad::{Complex, Error, Float};
fn call<T: Float>(name: &str, i: &[usize], a: &[T]) -> Result<Vec<T>, Error> {
    let (d, an, bn, on, vn, wn) = (i[0], i[1], i[2], i[3], i[4], i[5]);
    let rho = cm(&a[..2 * an]);
    let sigma = cm(&a[2 * an..2 * (an + bn)]);
    let mut w = zeros(wn);
    if name == "hermitian_eigensystem" {
        let mut out = vec![T::ZERO; on];
        let mut v = zeros(vn);
        eigen(d, &rho, &mut out, &mut v, &mut w)?;
        vectors(d, &rho, &out, &v);
        Ok(out[..d].to_vec())
    } else {
        let f = fidelity(d, &rho, &sigma, &mut w)?;
        assert!(close(f, fidelity(d, &sigma, &rho, &mut w)?, 256.0));
        let tr = (0..d).fold(T::ZERO, |s, j| s + rho[j * d + j].re);
        assert!(close(fidelity(d, &rho, &rho, &mut w)?, tr * tr, 256.0));
        let distance = trace_distance(d, &rho, &sigma, &mut w)?;
        let slack = T::from_f64(256.0) * T::EPSILON;
        assert!(T::ONE - f.sqrt() <= distance + slack);
        assert!(distance <= (T::ONE - f).max(T::ZERO).sqrt() + slack);
        Ok(vec![f])
    }
}
fn vectors<T: Float>(d: usize, a: &[Complex<T>], l: &[T], v: &[Complex<T>]) {
    let norm = a.iter().fold(T::ZERO, |s, z| s.hypot(z.abs()));
    let bound = 64.0 * f64::from_usize(d) * eps::<T>() * norm.to_f64().max(1.0);
    assert!(l[..d].windows(2).all(|p| p[0] <= p[1]));
    let mut orthogonal = T::ZERO;
    for k in 0..d {
        let mut residual = T::ZERO;
        for i in 0..d {
            let av = (0..d).fold(Complex::zero(), |s, j| s + a[i * d + j] * v[j * d + k]);
            assert!(within(
                (av - v[i * d + k].scale(l[k])).abs().to_f64(),
                bound
            ));
            let dot = (0..d).fold(Complex::zero(), |s, j| {
                s + v[j * d + i].conj() * v[j * d + k]
            });
            let want = if i == k {
                Complex::one()
            } else {
                Complex::zero()
            };
            orthogonal = orthogonal.hypot((dot - want).abs());
        }
        assert!(within(residual.to_f64(), bound));
    }
    assert!(within(orthogonal.to_f64(), bound));
}
fn replay<T: Float>(file: &str) {
    let t = Table::read_file(file);
    assert_eq!(t.rows.len(), 26);
    for r in &t.rows {
        let name = &r[t.col("function")];
        let i = ints(&r[t.col("ints")]);
        let a = args::<T>(&r[t.col("args")]);
        let got = call(name, &i, &a);
        if let Some(want) = r[t.col("error")].strip_prefix("InvalidInput:") {
            assert!(matches!(got, Err(Error::InvalidInput { name, .. }) if name == want));
            continue;
        }
        let y = got.unwrap();
        let o = nums(&r[t.col("o")]);
        let x = nums(&r[t.col("x")]);
        let bound = num(&r[t.col("k")]) * eps::<T>() * num(&r[t.col("scale")]);
        assert_eq!((y.len(), x.len()), (o.len(), o.len()));
        for ((y, o), x) in y.iter().zip(&o).zip(&x) {
            assert!(within((y.to_f64() - o).abs(), bound), "O {r:?}");
            assert!(
                within((y.to_f64() - x).abs(), bound + (x - o).abs()),
                "X {r:?}"
            );
        }
        let low: Vec<_> = a.iter().map(|v| f32::from_f64(v.to_f64())).collect();
        for (hi, lo) in y.iter().zip(call(name, &i, &low).unwrap()) {
            assert!(close(lo, f32::from_f64(hi.to_f64()), 256.0));
        }
    }
}
#[test]
fn replay_both_precisions() {
    replay::<f64>("../data/fidelity.tsv");
    replay::<f32>("../data/fidelity_f32.tsv");
}
#[test]
fn pure_states_and_workspace_tails() {
    let z = Complex::<f64>::zero();
    let rho = [Complex::one(), z, z, z];
    let sigma = [
        Complex::real(0.5),
        Complex::new(0.0, -0.5),
        Complex::new(0.0, 0.5),
        Complex::real(0.5),
    ];
    let mut w = vec![Complex::real(7.0); 17];
    assert!(within(
        (fidelity(2, &rho, &sigma, &mut w).unwrap() - 0.5).abs(),
        1e-6
    ));
    assert!(close(w[16].re, 7.0, 0.0));
    w.fill(Complex::real(7.0));
    let mut l = [9.0; 3];
    let mut v = [Complex::real(9.0); 5];
    eigen(2, &sigma, &mut l, &mut v, &mut w[..5]).unwrap();
    vectors(2, &sigma, &l, &v);
    assert!(close(l[2], 9.0, 0.0) && close(v[4].re, 9.0, 0.0) && close(w[4].re, 7.0, 0.0));
}

#[test]
fn c7_view_and_nonfinite_results() {
    edge_cases::<f64>();
    edge_cases::<f32>();
}
fn edge_cases<T: Float>() {
    let mut a = vec![Complex::real(T::HALF); 4];
    let mut w = zeros(16);
    let mut l = vec![T::ZERO; 2];
    let mut v = zeros(4);
    eigen(2, &a, &mut l, &mut v, &mut w).unwrap();
    let original = v.clone();
    a[1].im = T::EPSILON;
    a[0].im = T::EPSILON;
    eigen(2, &a, &mut l, &mut v, &mut w).unwrap();
    assert!(
        v.iter()
            .zip(original)
            .all(|(x, y)| close((*x - y).abs(), T::ZERO, 0.0))
    );
    assert!(close(fidelity(2, &a, &a, &mut w).unwrap(), T::ONE, 32.0));
    a.fill(Complex::real(T::MAX));
    assert!(matches!(
        eigen(2, &a, &mut l, &mut v, &mut w),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        fidelity(2, &a, &a, &mut w),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        fidelity(1, &a[..1], &a[..1], &mut w),
        Err(Error::NoValue { .. })
    ));
    a[0] = Complex::real(T::NAN);
    assert!(matches!(
        eigen(2, &a, &mut l, &mut v, &mut w),
        Err(Error::InvalidInput { name: "a", .. })
    ));
}
