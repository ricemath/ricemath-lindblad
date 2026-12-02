//! Spin-j oracle replay and algebra in the ascending magnetic basis.
#[cfg(test)]
mod common;
use common::{Table, eps, flat, ints, num, nums, within, zeros};
use ricemath_lindblad::operators::{spin_lower, spin_raise, spin_x, spin_y, spin_z};
use ricemath_lindblad::{Complex, Error, Float};

type Operator<T> = fn(usize, &mut [Complex<T>]) -> Result<(), Error>;

fn replay<T: Float>(file: &str) {
    let operators: [(&str, Operator<T>); 5] = [
        ("spin_z", spin_z),
        ("spin_raise", spin_raise),
        ("spin_lower", spin_lower),
        ("spin_x", spin_x),
        ("spin_y", spin_y),
    ];
    let table = Table::read_file(file);
    assert_eq!(table.rows.len(), 40);
    for r in &table.rows {
        let name = &r[table.col("function")];
        let i = ints(&r[table.col("ints")]);
        let mut out = vec![Complex::new(T::NAN, T::NAN); i[1]];
        let (_, call) = operators.iter().find(|(n, _)| n == name).unwrap();
        let got = call(i[0], &mut out);
        if let Some(want) = r[table.col("error")].strip_prefix("InvalidInput:") {
            assert!(matches!(got, Err(Error::InvalidInput { name, .. }) if name == want));
            assert!(
                out.iter()
                    .all(|z| z.re.to_f64().is_nan() && z.im.to_f64().is_nan())
            );
            continue;
        }
        got.unwrap();
        let n = i[0] * i[0];
        assert!(
            out[n..]
                .iter()
                .all(|z| z.re.to_f64().is_nan() && z.im.to_f64().is_nan())
        );
        let y = flat(&out[..n]);
        let o = nums(&r[table.col("o")]);
        let x = nums(&r[table.col("x")]);
        let bound = num(&r[table.col("k")]) * eps::<T>() * num(&r[table.col("scale")]);
        assert_eq!((y.len(), x.len()), (o.len(), o.len()));
        for ((y, o), x) in y.iter().zip(&o).zip(&x) {
            assert!(within((y.to_f64() - o).abs(), bound), "O {r:?}");
            assert!(
                within((y.to_f64() - x).abs(), bound + (x - o).abs()),
                "X {r:?}"
            );
        }
    }
    properties::<T>();
}

fn properties<T: Float>() {
    let operators: [(Operator<T>, Operator<f64>); 5] = [
        (spin_z, spin_z),
        (spin_raise, spin_raise),
        (spin_lower, spin_lower),
        (spin_x, spin_x),
        (spin_y, spin_y),
    ];
    for d in 1..=16 {
        let product = |a: &[Complex<T>], b: &[Complex<T>]| -> Vec<Complex<T>> {
            (0..d * d)
                .map(|ij| {
                    (0..d).fold(Complex::zero(), |s, k| {
                        s + a[ij / d * d + k] * b[k * d + ij % d]
                    })
                })
                .collect()
        };
        let mut ops = Vec::new();
        for (call, call_f64) in operators {
            let mut a = zeros::<T>(d * d);
            call(d, &mut a).unwrap();
            let mut hi = zeros::<f64>(d * d);
            call_f64(d, &mut hi).unwrap();
            for (lo, hi) in a.iter().zip(hi) {
                let delta = Complex::new(lo.re.to_f64(), lo.im.to_f64()) - hi;
                assert!(within(delta.abs(), 8.0 * eps::<T>() * hi.abs().max(1.0)));
            }
            ops.push(a);
        }
        let (z, p, m, x, y) = (&ops[0], &ops[1], &ops[2], &ops[3], &ops[4]);
        let j = f64::from_usize(d - 1) * 0.5;
        let bound = 64.0 * eps::<T>() * j * j;
        for (a, b, expected) in [
            (z, p, p.clone()),
            (p, m, z.iter().map(|v| v.scale(T::TWO)).collect()),
            (
                x,
                y,
                z.iter()
                    .map(|v| *v * Complex::new(T::ZERO, T::ONE))
                    .collect(),
            ),
        ] {
            for ((ab, ba), want) in product(a, b).iter().zip(product(b, a)).zip(expected) {
                assert!(within((*ab - ba - want).abs().to_f64(), bound));
            }
        }
        let (xx, yy, zz) = (product(x, x), product(y, y), product(z, z));
        for k in 0..d * d {
            let want = if k / d == k % d {
                T::from_usize(d * d - 1) * T::HALF * T::HALF
            } else {
                T::ZERO
            };
            assert!(within(
                (xx[k] + yy[k] + zz[k] - Complex::real(want)).abs().to_f64(),
                bound
            ));
            for a in [x, y, z] {
                assert!(within(
                    (a[k] - a[k % d * d + k / d].conj()).abs().to_f64(),
                    bound
                ));
            }
            assert!(within((p[k] - m[k % d * d + k / d]).abs().to_f64(), bound));
        }
        if d == 2 {
            // C11: sigma_z = |e><e| - |g><g|; sigma_- = |g><e|.
            for (k, (sz, sm)) in [(-0.5, 0.0), (0.0, 1.0), (0.0, 0.0), (0.5, 0.0)]
                .into_iter()
                .enumerate()
            {
                assert!(within(
                    (z[k] - Complex::real(T::from_f64(sz))).abs().to_f64(),
                    bound
                ));
                assert!(within(
                    (m[k] - Complex::real(T::from_f64(sm))).abs().to_f64(),
                    bound
                ));
            }
            assert!(within(
                (y[1] - Complex::new(T::ZERO, T::HALF)).abs().to_f64(),
                bound
            ));
        }
    }
}
#[test]
fn replay_commutators_casimir_and_conventions() {
    replay::<f64>("../data/spin.tsv");
    replay::<f32>("../data/spin_f32.tsv");
}
