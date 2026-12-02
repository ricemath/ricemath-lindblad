//! Generated O/X bounds and P spectral identities, including both float precisions.
#[cfg(test)]
mod common;
use common::{Table, args, close, cm, eps, ints, num, nums, within, zeros};
use ricemath_lindblad::observe::{
    hermitian_eigenvalues as eigen, trace_distance as distance, von_neumann_entropy as entropy,
};
use ricemath_lindblad::{Complex, Error, Float};
fn call<T: Float>(name: &str, i: &[usize], a: &[T]) -> Result<Vec<T>, Error> {
    let (d, an, bn, on, wn) = (i[0], i[1], i[2], i[3], i[4]);
    let rho = cm(&a[..2 * an]);
    let sigma = cm(&a[2 * an..2 * (an + bn)]);
    let mut w = zeros(wn);
    if name == "hermitian_eigenvalues" {
        let mut out = vec![T::ZERO; on];
        eigen(d, &rho, &mut out, &mut w)?;
        Ok(out[..d].to_vec())
    } else if name == "von_neumann_entropy" {
        Ok(vec![entropy(d, &rho, &mut w)?])
    } else {
        Ok(vec![distance(d, &rho, &sigma, &mut w)?])
    }
}
fn replay<T: Float>(file: &str) {
    let t = Table::read_file(file);
    assert_eq!(t.rows.len(), 36);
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
            let dx = (y.to_f64() - x).abs();
            assert!(within(dx, bound + (x - o).abs()), "X {r:?}");
        }
        let f32_args: Vec<_> = a.iter().map(|v| f32::from_f64(v.to_f64())).collect();
        for (hi, lo) in y.iter().zip(call(name, &i, &f32_args).unwrap()) {
            assert!(close(lo, f32::from_f64(hi.to_f64()), 256.0));
        }
        if name == "hermitian_eigenvalues" {
            assert!(y.windows(2).all(|p| p[0] <= p[1]));
            let trace: T = (0..i[0]).fold(T::ZERO, |s, j| s + a[2 * (j * i[0] + j)]);
            let sum = y.iter().fold(T::ZERO, |s, v| s + *v);
            let trace_error = (sum - trace).to_f64().abs();
            assert!(within(trace_error, bound * f64::from_usize(i[0])));
        }
    }
    properties::<T>();
}
fn properties<T: Float>() {
    for d in [1, 2, 3, 4, 8, 16] {
        let mut pure = zeros(d * d);
        pure[0] = Complex::one();
        let mut mixed = zeros(d * d);
        for i in 0..d {
            mixed[i * d + i] = Complex::real(T::ONE / T::from_usize(d));
        }
        let mut w = zeros(d * d + d);
        let ab = distance(d, &pure, &mixed, &mut w).unwrap();
        let values = [
            entropy(d, &pure, &mut w).unwrap(),
            entropy(d, &mixed, &mut w).unwrap(),
            distance(d, &pure, &pure, &mut w).unwrap(),
            distance(d, &mixed, &pure, &mut w).unwrap(),
        ];
        for (got, want) in values
            .into_iter()
            .zip([T::ZERO, T::from_usize(d).ln(), T::ZERO, ab])
        {
            assert!(close(got, want, 32.0));
        }
        assert!(ab >= T::ZERO && ab <= T::ONE);
    }
}
#[test]
fn replay_f64() {
    replay::<f64>("../data/entropy.tsv");
}
#[test]
fn replay_f32() {
    replay::<f32>("../data/entropy_f32.tsv");
}
