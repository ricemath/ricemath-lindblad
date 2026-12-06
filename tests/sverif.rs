//! SVERIF-2 checks: fresh oracle points (tests/sverif/generated/fresh_points.tsv) and the
//! edge and error statements of docs/sverif/dod.md that had no test.

#[cfg(test)]
mod common;

use ricemath_lindblad::observe::{expectation, hermiticity_defect, purity_of, trace_of};
use ricemath_lindblad::operators::thermal_state;
use ricemath_lindblad::qubit::{driven_qubit_steady_state, qubit_relaxation};
use ricemath_lindblad::{Complex, Error, Float, complex_expm};

/// Route O tolerance of the fresh points: `K * eps * max(1, max |o|)` (the fresh file has no k
/// column; the largest k of the route O fixture rows of these functions is the bound's source).
const K: f64 = 64.0;

fn rows() -> Vec<Vec<String>> {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/sverif/generated/fresh_points.tsv"
    );
    let text = std::fs::read_to_string(path).expect("fresh_points.tsv");
    assert!(text.starts_with("# generator: tools/sverif/fresh_points.py "));
    text.lines()
        .skip(2)
        .map(|l| l.split('\t').map(str::to_owned).collect())
        .collect()
}

fn call<T: Float>(f: &str, i: &[usize], a: &[T]) -> Result<Vec<T>, Error> {
    let cm = common::cm::<T>;
    match f {
        "qubit_relaxation" => {
            let mut out = common::zeros(4);
            qubit_relaxation(a[0], a[1], a[2], &cm(&a[3..11]), a[11], &mut out)?;
            Ok(common::flat(&out))
        }
        "driven_qubit_steady_state" => {
            let mut out = common::zeros(4);
            driven_qubit_steady_state(a[0], a[1], a[2], a[3], &mut out)?;
            Ok(common::flat(&out))
        }
        "thermal_state" => {
            let mut out = common::zeros(i[0] * i[0]);
            thermal_state(i[0], a[0], &mut out)?;
            Ok(common::flat(&out))
        }
        "expectation" => {
            let n = 2 * i[0] * i[0];
            Ok(common::flat(&[expectation(
                i[0],
                &cm(&a[..n]),
                &cm(&a[n..]),
            )?]))
        }
        "trace_of" => Ok(common::flat(&[trace_of(i[0], &cm(a))?])),
        "hermiticity_defect" => Ok(vec![hermiticity_defect(i[0], &cm(a))?]),
        "purity_of" => Ok(vec![purity_of(i[0], &cm(a))?]),
        "complex_expm" => {
            let n = i[0];
            let mut out = common::zeros(n * n);
            let mut work = common::zeros(2 * n * n);
            complex_expm(n, &cm(&a[..2 * n * n]), a[2 * n * n], &mut out, &mut work)?;
            Ok(common::flat(&out))
        }
        other => panic!("unknown function {other}"),
    }
}

fn replay_fresh<T: Float>() -> usize {
    let mut failures = Vec::new();
    let all = rows();
    for r in &all {
        let ints = if r[1] == "-" {
            vec![]
        } else {
            common::ints(&r[1])
        };
        let a = common::args::<T>(&r[2]);
        let o = common::nums(&r[3]);
        let y: Vec<f64> = match call::<T>(&r[0], &ints, &a) {
            Ok(y) => y.iter().map(|v| v.to_f64()).collect(),
            Err(e) => {
                failures.push(format!("{} {}: error {e:?}", r[0], r[2]));
                continue;
            }
        };
        let scale = o.iter().fold(1.0_f64, |m, v| m.max(v.abs()));
        let err = y
            .iter()
            .zip(&o)
            .fold(0.0_f64, |m, (p, q)| m.max((p - q).abs()));
        if y.len() != o.len() || !common::within(err, K * common::eps::<T>() * scale) {
            failures.push(format!(
                "{} ints {}: error {err:e}, scale {scale:e}",
                r[0], r[1]
            ));
        }
        if r[4] != "-" {
            let x = common::nums(&r[4]);
            let ex = y
                .iter()
                .zip(&x)
                .fold(0.0_f64, |m, (p, q)| m.max((p - q).abs()));
            assert!(
                common::within(ex, K * common::eps::<T>() * scale),
                "route X {}",
                r[0]
            );
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
    all.len()
}

#[test]
fn fresh_points_f64() {
    assert_eq!(replay_fresh::<f64>(), 36);
}

#[test]
fn fresh_points_f32() {
    assert_eq!(replay_fresh::<f32>(), 36);
}

fn bad(e: Result<(), Error>, want: &str) -> bool {
    matches!(e, Err(Error::InvalidInput { name, .. }) if name == want)
}

#[test]
fn error_names_of_edges() {
    let rho = [
        Complex::<f64>::real(0.5),
        Complex::zero(),
        Complex::zero(),
        Complex::real(0.5),
    ];
    let mut out = common::zeros::<f64>(4);
    assert!(bad(
        qubit_relaxation(-1e-3, 0.0, 0.0, &rho, 1.0, &mut out),
        "gamma1"
    ));
    assert!(bad(
        qubit_relaxation(0.1, -1e-3, 0.0, &rho, 1.0, &mut out),
        "gamma_phi"
    ));
    assert!(bad(
        qubit_relaxation(0.1, 0.0, f64::NAN, &rho, 1.0, &mut out),
        "omega"
    ));
    assert!(bad(
        qubit_relaxation(0.1, 0.0, 0.0, &rho, -1e-12, &mut out),
        "t"
    ));
    assert!(bad(
        qubit_relaxation(0.1, 0.0, 0.0, &rho, 1.0, &mut out[..3]),
        "out"
    ));
    assert!(bad(
        driven_qubit_steady_state(1.0, 0.0, 0.0, 0.0, &mut out),
        "gamma1"
    ));
    assert!(bad(
        driven_qubit_steady_state(f64::INFINITY, 0.0, 1.0, 0.0, &mut out),
        "omega_rabi"
    ));
    let mut big = common::zeros::<f64>(17 * 17);
    assert!(bad(thermal_state(0, 1.0, &mut big), "d"));
    assert!(bad(thermal_state(17, 1.0, &mut big), "d"));
    assert!(bad(thermal_state(2, -0.0001, &mut big), "nbar"));
    assert!(bad(thermal_state(2, 1.0, &mut big[..3]), "out"));
}

#[test]
fn expm_edges_and_errors() {
    let a = [
        Complex::<f64>::new(0.3, -0.2),
        Complex::real(1.0),
        Complex::real(-2.0),
        Complex::new(0.0, 0.5),
    ];
    let mut out = common::zeros::<f64>(4);
    let mut work = common::zeros::<f64>(8);
    complex_expm(2, &a, 0.0, &mut out, &mut work).unwrap();
    let id: [f64; 8] = [1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0];
    assert!(
        out.iter()
            .zip(id.chunks(2))
            .all(|(z, p)| z.re.to_bits() == p[0].to_bits() && z.im.to_bits() == p[1].to_bits())
    );
    assert!(bad(complex_expm(0, &a, 1.0, &mut out, &mut work), "n"));
    assert!(bad(complex_expm(2, &a, f64::NAN, &mut out, &mut work), "t"));
    assert!(bad(
        complex_expm(2, &a, 1.0, &mut out, &mut work[..7]),
        "work"
    ));
    assert!(bad(complex_expm(2, &a[..3], 1.0, &mut out, &mut work), "a"));
    let huge = [Complex::<f64>::real(1.0e300); 4];
    assert!(matches!(
        complex_expm(2, &huge, 1.0, &mut out, &mut work),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn observe_properties() {
    let m = [
        Complex::<f64>::new(1.0, 2.0),
        Complex::new(0.5, -1.0),
        Complex::new(0.5, 1.0),
        Complex::new(-3.0, 0.0),
    ];
    let id = [
        Complex::real(1.0),
        Complex::zero(),
        Complex::zero(),
        Complex::real(1.0),
    ];
    let t = trace_of(2, &m).unwrap();
    let e = expectation(2, &id, &m).unwrap();
    assert!(common::close(t.re, e.re, 4.0) && common::close(t.im, e.im, 4.0));
    assert!(common::close(hermiticity_defect(2, &m).unwrap(), 4.0, 4.0));
    assert!(common::close(purity_of(2, &id).unwrap(), 2.0, 4.0));
    assert!(matches!(
        trace_of(0, &m),
        Err(Error::InvalidInput { name: "d", .. })
    ));
    assert!(matches!(
        trace_of(17, &m),
        Err(Error::InvalidInput { name: "d", .. })
    ));
}
