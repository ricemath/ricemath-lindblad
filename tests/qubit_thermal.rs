//! Thermal O/X replay and P limits, trace, conversions, tails and float precision.
#[cfg(test)]
mod common;
use common::{Table, args, close, cm, eps, flat, ints, num, nums, within, zeros};
use ricemath_lindblad::qubit::{
    bloch_state, bloch_vector, qubit_relaxation, qubit_thermal_relaxation,
};
use ricemath_lindblad::{Complex, Error, Float};
fn call<T: Float>(name: &str, i: &[usize], a: &[T]) -> Result<Vec<T>, Error> {
    let mut out = zeros(i[1]);
    if name == "bloch_vector" {
        let mut v = vec![T::ZERO; i[1]];
        bloch_vector(&cm(&a[..2 * i[0]]), &mut v)?;
        Ok(v[..3].to_vec())
    } else {
        if name == "bloch_state" {
            bloch_state(a[0], a[1], a[2], &mut out)?;
        } else {
            qubit_thermal_relaxation(
                a[0],
                a[1],
                a[2],
                a[3],
                &cm(&a[4..4 + 2 * i[0]]),
                a[12],
                &mut out,
            )?;
        }
        Ok(flat(&out[..4]))
    }
}
fn replay<T: Float>(file: &str) {
    let table = Table::read_file(file);
    assert!(table.rows.len() >= 30);
    for r in &table.rows {
        let name = &r[table.col("function")];
        let i = ints(&r[table.col("ints")]);
        let a = args::<T>(&r[table.col("args")]);
        let got = call(name, &i, &a);
        let error = &r[table.col("error")];
        if let Some(want) = error.strip_prefix("InvalidInput:") {
            assert!(
                matches!(got, Err(Error::InvalidInput { name, .. }) if name == want),
                "{r:?}"
            );
        } else if error == "NoValue" {
            assert!(matches!(got, Err(Error::NoValue { .. })), "{r:?}");
        } else {
            let y = got.unwrap();
            let o = nums(&r[table.col("o")]);
            let x = nums(&r[table.col("x")]);
            let bound = num(&r[table.col("k")]) * eps::<T>() * num(&r[table.col("scale")]);
            assert_eq!((y.len(), x.len()), (o.len(), o.len()));
            let low: Vec<_> = a.iter().map(|v| f32::from_f64(v.to_f64())).collect();
            for (((y, o), x), lo) in y.iter().zip(o).zip(x).zip(call(name, &i, &low).unwrap()) {
                assert!(within((y.to_f64() - o).abs(), bound), "O {r:?}");
                assert!(
                    within((y.to_f64() - x).abs(), bound + (x - o).abs()),
                    "X {r:?}"
                );
                assert!(close(lo, f32::from_f64(y.to_f64()), 64.0));
            }
        }
    }
}
#[test]
fn replay_both_precisions() {
    replay::<f64>("../data/qubit_thermal.tsv");
    replay::<f32>("../data/qubit_thermal_f32.tsv");
}
fn properties<T: Float>() {
    let mut rho = [Complex::zero(); 4];
    bloch_state(T::HALF, -T::HALF, T::HALF, &mut rho).unwrap();
    let mut vector = [T::ZERO; 4];
    vector[3] = T::TWO;
    bloch_vector(&rho, &mut vector).unwrap();
    for (got, want) in vector.into_iter().zip([T::HALF, -T::HALF, T::HALF, T::TWO]) {
        assert!(close(got, want, 32.0));
    }
    for t in [T::ZERO, T::from_f64(1e-6), T::ONE, T::from_u32(40)] {
        let mut out = [Complex::real(T::TWO); 5];
        let mut cold = [Complex::zero(); 4];
        qubit_thermal_relaxation(T::ONE, T::ZERO, T::HALF, -T::ONE, &rho, t, &mut out).unwrap();
        qubit_relaxation(T::ONE, T::HALF, -T::ONE, &rho, t, &mut cold).unwrap();
        for (a, b) in flat(&out[..4]).into_iter().zip(flat(&cold)) {
            assert!(close(a, b, 64.0));
        }
        assert!(close(out[4].re, T::TWO, 1.0));
        for n in [T::HALF, T::from_u32(3), T::from_u32(1_000_000)] {
            qubit_thermal_relaxation(T::ONE, n, T::HALF, T::ONE, &rho, t, &mut out).unwrap();
            assert!(close(out[0].re + out[3].re, T::ONE, 64.0));
            if t >= T::from_u32(40) {
                assert!(close(out[3].re, n / (T::TWO * n + T::ONE), 64.0));
            }
        }
    }
    bloch_state(T::TWO, T::ONE, -T::ONE, &mut rho).unwrap();
    let scaled = rho.map(|v| v.scale(T::TWO));
    qubit_thermal_relaxation(
        T::ONE,
        T::ONE,
        T::ZERO,
        T::ZERO,
        &scaled,
        T::from_u32(40),
        &mut rho,
    )
    .unwrap();
    assert!(close(rho[0].re + rho[3].re, T::TWO, 64.0));
    assert!(close(rho[3].re, T::TWO / T::from_u32(3), 64.0));
}
#[test]
fn limits_trace_roundtrip_and_tails() {
    properties::<f64>();
    properties::<f32>();
}
