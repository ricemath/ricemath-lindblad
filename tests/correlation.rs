//! Correlation fixture routes O/X and quantum regression properties (route P).
#[cfg(test)]
mod common;
use ricemath_lindblad::propagate::{correlation_series, two_time_correlation};
use ricemath_lindblad::{Complex, Error, Float, Model};

fn replay<T: Float>() {
    let file = if T::MANTISSA_DIGITS == 53 {
        "../data/correlation.tsv"
    } else {
        "../data/correlation_f32.tsv"
    };
    let t = common::Table::read_file(file);
    let mut errors = 0;
    for row in &t.rows {
        let field = |key| row[t.col(key)].as_str();
        let i = common::ints(field("ints"));
        let p = common::parts(&i, &common::args::<T>(field("args")));
        let result = (|| {
            let m = p.model()?;
            let n = i[0] * i[0];
            let a = common::cm(&p.rest[..2 * n]);
            let b = common::cm(&p.rest[2 * n..4 * n]);
            let rho = common::cm(&p.rest[4 * n..6 * n]);
            let mut work = common::zeros(i[5]);
            if field("function") == "two_time_correlation" {
                two_time_correlation(&m, &a, &b, &rho, p.rest[6 * n], &mut work).map(|z| vec![z])
            } else {
                let mut out = common::zeros(i[4]);
                correlation_series(&m, &a, &b, &rho, p.rest[6 * n], &mut out, &mut work)?;
                Ok(out)
            }
        })();
        if field("error") != "-" {
            errors += 1;
            assert!(
                match field("error").strip_prefix("InvalidInput:") {
                    Some(want) =>
                        matches!(result, Err(Error::InvalidInput { name, .. }) if name == want),
                    None => matches!(result, Err(Error::NoValue { .. })),
                },
                "{row:?}: {result:?}"
            );
        } else {
            let y = common::flat(&result.unwrap());
            let o = common::nums(field("o"));
            let x = common::nums(field("x"));
            let bound = common::num(field("k")) * common::eps::<T>() * common::num(field("scale"));
            assert_eq!(y.len(), o.len());
            for ((y, o), x) in y.iter().zip(o).zip(x) {
                assert!(
                    common::within((y.to_f64() - o).abs(), bound),
                    "{row:?}: {y:?} vs {o}, bound {bound}"
                );
                assert!(common::within(
                    (y.to_f64() - x).abs(),
                    bound + (x - o).abs()
                ));
            }
        }
    }
    assert_eq!((t.rows.len(), errors), (28, 8));
}
#[test]
fn fixtures_f64() {
    replay::<f64>();
}
#[test]
fn fixtures_f32() {
    replay::<f32>();
}

#[test]
fn regression_properties() {
    let z = Complex::zero();
    let one = Complex::one();
    let h = [z; 4];
    let b = [z, one, z, z];
    let a = [z, z, one, z];
    let rho = [
        Complex::real(0.25),
        Complex::new(0.125, 0.25),
        Complex::new(0.125, -0.25),
        Complex::real(0.75),
    ];
    let model = Model::new(2, &h, &b, &[1.0_f64]).unwrap();
    let mut work = [z; 72];
    let ab = [z, z, z, one];
    let at_zero = two_time_correlation(&model, &a, &b, &rho, 0.0, &mut work).unwrap();
    let expected = ricemath_lindblad::expectation(2, &ab, &rho).unwrap();
    assert!(common::close(at_zero.re, expected.re, 64.0));
    assert!(common::close(at_zero.im, expected.im, 64.0));
    let mut ss = [z; 4];
    ricemath_lindblad::steady_state(&model, &mut ss, &mut [z; 20]).unwrap();
    let limit = ricemath_lindblad::expectation(2, &a, &ss).unwrap()
        * ricemath_lindblad::expectation(2, &b, &rho).unwrap();
    let long = two_time_correlation(&model, &a, &b, &rho, 64.0, &mut work).unwrap();
    assert!(common::within((long - limit).abs(), 1e-9));
    let scaled = a.map(|v| v * Complex::new(0.5, -0.25));
    let mut out = [z; 8];
    correlation_series(&model, &a, &b, &rho, 0.5, &mut out, &mut work).unwrap();
    for (k, value) in out.into_iter().enumerate() {
        let time = <f64 as Float>::from_usize(k) * 0.5;
        let single = two_time_correlation(&model, &a, &b, &rho, time, &mut work).unwrap();
        assert!(common::close(value.re, single.re, 64.0));
        assert!(common::close(value.im, single.im, 64.0));
        let linear = two_time_correlation(&model, &scaled, &b, &rho, time, &mut work).unwrap();
        assert!(common::close(
            linear.re,
            (single * Complex::new(0.5, -0.25)).re,
            64.0
        ));
        assert!(common::close(
            linear.im,
            (single * Complex::new(0.5, -0.25)).im,
            64.0
        ));
    }
}
