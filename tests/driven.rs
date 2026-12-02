//! Given driven models, when RK4 evolves them, then O/X bounds and route P properties hold.
#[cfg(test)]
mod common;

use ricemath_lindblad::rk4::{evolve_rk4, evolve_rk4_driven};
use ricemath_lindblad::{Complex, Error, Float, Model};

fn replay<T: Float>() {
    let file = if T::MANTISSA_DIGITS == 53 {
        "../data/driven.tsv"
    } else {
        "../data/driven_f32.tsv"
    };
    let table = common::Table::read_file(file);
    let mut counts = [0; 3];
    for row in &table.rows {
        let field = |name| row[table.col(name)].as_str();
        let i = common::ints(field("ints"));
        let a = common::args::<T>(field("args"));
        let p = common::parts(&i, &a);
        let m = p.model().unwrap();
        let drive = common::cm(&p.rest[..2 * i[5]]);
        let omega = p.rest[2 * i[5]];
        let rho = common::cm(&p.rest[2 * i[5] + 1..2 * i[5] + 1 + 2 * i[6]]);
        let (mut out, mut work) = (common::zeros(i[7]), common::zeros(i[8]));
        let t = *p.rest.last().unwrap();
        let got = evolve_rk4_driven(&m, &drive, omega, &rho, t, i[4], &mut out, &mut work);
        counts[0] += 1;
        if let Some(want) = field("error").strip_prefix("InvalidInput:") {
            counts[1] += 1;
            assert!(
                matches!(got, Err(Error::InvalidInput { name, .. }) if name == want),
                "{}: {got:?}",
                field("case")
            );
            continue;
        }
        got.unwrap();
        let y: Vec<f64> = common::flat(&out).iter().map(|v| v.to_f64()).collect();
        let o = common::nums(field("o"));
        let x = common::nums(field("x"));
        let diff = |a: &[f64], b: &[f64]| {
            a.iter().zip(b).fold(0.0_f64, |m, (a, b)| {
                let e = (a - b).abs();
                if e.is_nan() { f64::INFINITY } else { m.max(e) }
            })
        };
        let bound = common::num(field("k")) * common::eps::<T>() * common::num(field("scale"));
        assert_eq!(y.len(), o.len());
        assert!(common::within(diff(&y, &o), bound), "O: {}", field("case"));
        assert_eq!(x.len(), o.len());
        assert!(
            common::within(diff(&y, &x), bound + diff(&x, &o)),
            "X: {}",
            field("case")
        );
        counts[2] += 1;
    }
    assert_eq!(counts, [16, 8, 8]);
}

#[test]
fn replay_f64() {
    replay::<f64>();
}
#[test]
fn replay_f32() {
    replay::<f32>();
}

fn properties<T: Float>() -> Vec<T> {
    let z = Complex::zero();
    let half = Complex::real(T::HALF);
    let h = [-half, z, z, half];
    let q = Complex::real(T::from_f64(0.25));
    let drive = [z, q, q, z];
    let jumps = [z, Complex::one(), z, z];
    let rates = [T::from_f64(0.125)];
    let model = Model::new(2, &h, &jumps, &rates).unwrap();
    let rho = [half; 4];
    let (mut a, mut b, mut work) = ([z; 4], [z; 4], [z; 20]);
    // Given zero drive, when evolved, then autonomous RK4 agrees within k=1.
    evolve_rk4(&model, &rho, T::TWO, 64, &mut a, &mut work).unwrap();
    evolve_rk4_driven(&model, &[z; 4], T::ONE, &rho, T::TWO, 64, &mut b, &mut work).unwrap();
    for (a, b) in common::flat(&a).into_iter().zip(common::flat(&b)) {
        assert!(common::close(a, b, 1.0));
    }
    // Given omega=0, when evolved, then the model with H+H1 agrees within k=1024.
    let sum: Vec<_> = h.iter().zip(drive).map(|(h, d)| *h + d).collect();
    let combined = Model::new(2, &sum, &jumps, &rates).unwrap();
    evolve_rk4(&combined, &rho, T::TWO, 64, &mut a, &mut work).unwrap();
    evolve_rk4_driven(&model, &drive, T::ZERO, &rho, T::TWO, 64, &mut b, &mut work).unwrap();
    for (a, b) in common::flat(&a).into_iter().zip(common::flat(&b)) {
        assert!(common::close(a, b, 1024.0));
    }
    // Given a periodic drive and either time sign, when evolved, then trace is preserved.
    for time in [T::TWO, -T::HALF] {
        evolve_rk4_driven(&model, &drive, T::ONE, &rho, time, 128, &mut b, &mut work).unwrap();
        assert!(common::close((b[0] + b[3]).re, T::ONE, 64.0));
        assert!(common::close((b[0] + b[3]).im, T::ZERO, 64.0));
    }
    common::flat(&b)
}

// Given identical inputs, when both precisions evolve, then f32 agrees with f64.
#[test]
fn route_p() {
    for (a, b) in properties::<f32>().iter().zip(properties::<f64>()) {
        assert!(common::within(
            (f64::from(*a) - b).abs(),
            1024.0 * common::eps::<f32>()
        ));
    }
}
