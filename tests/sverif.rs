//! SVERIF fresh oracle, edge and error checks for `docs/sverif/dod.md`.
#[cfg(test)]
mod common;
use ricemath_lindblad::observe::{
    expectation, hermitian_eigensystem, hermitian_eigenvalues, hermiticity_defect, purity_of,
    state_fidelity, trace_distance, trace_of, von_neumann_entropy,
};
use ricemath_lindblad::operators::thermal_state;
use ricemath_lindblad::qubit::{
    bloch_state, bloch_vector, driven_qubit_steady_state as driven, qubit_relaxation as relax,
    qubit_thermal_relaxation as thermal_relax,
};
use ricemath_lindblad::{Complex, Error, Float, complex_expm};
/// Largest route O fixture k for these functions; bound is `K * eps * max(1, max |o|)`.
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
            relax(a[0], a[1], a[2], &cm(&a[3..11]), a[11], &mut out)?;
            Ok(common::flat(&out))
        }
        "driven_qubit_steady_state" => {
            let mut out = common::zeros(4);
            driven(a[0], a[1], a[2], a[3], &mut out)?;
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
        "hermitian_eigenvalues" => {
            let mut out = vec![T::ZERO; i[0]];
            let mut work = common::zeros(i[0] * i[0]);
            hermitian_eigenvalues(i[0], &cm(a), &mut out, &mut work)?;
            Ok(out)
        }
        "hermitian_eigensystem" => {
            let mut out = vec![T::ZERO; i[0]];
            let mut vectors = common::zeros(i[0] * i[0]);
            let mut work = common::zeros(i[0] * i[0]);
            hermitian_eigensystem(i[0], &cm(a), &mut out, &mut vectors, &mut work)?;
            Ok(out)
        }
        "von_neumann_entropy" => {
            let mut work = common::zeros(i[0] * i[0] + i[0]);
            Ok(vec![von_neumann_entropy(i[0], &cm(a), &mut work)?])
        }
        "trace_distance" => {
            let (n, mut work) = (2 * i[0] * i[0], common::zeros(i[0] * i[0] + i[0]));
            Ok(vec![trace_distance(
                i[0],
                &cm(&a[..n]),
                &cm(&a[n..]),
                &mut work,
            )?])
        }
        "state_fidelity" => {
            let (n, mut work) = (2 * i[0] * i[0], common::zeros(4 * i[0] * i[0]));
            Ok(vec![state_fidelity(
                i[0],
                &cm(&a[..n]),
                &cm(&a[n..]),
                &mut work,
            )?])
        }
        other => call_bloch(other, a),
    }
}
fn call_bloch<T: Float>(f: &str, a: &[T]) -> Result<Vec<T>, Error> {
    let cm = common::cm::<T>;
    match f {
        "qubit_thermal_relaxation" => {
            let mut out = common::zeros(4);
            thermal_relax(a[0], a[1], a[2], a[3], &cm(&a[4..12]), a[12], &mut out)?;
            Ok(common::flat(&out))
        }
        "bloch_vector" => {
            let mut out = vec![T::ZERO; 3];
            bloch_vector(&cm(a), &mut out)?;
            Ok(out)
        }
        "bloch_state" => {
            let mut out = common::zeros(4);
            bloch_state(a[0], a[1], a[2], &mut out)?;
            Ok(common::flat(&out))
        }
        other => panic!("unknown function {other}"),
    }
}
fn replay_fresh<T: Float>() -> usize {
    let all = rows();
    for r in &all {
        let ints = if r[1] == "-" {
            vec![]
        } else {
            common::ints(&r[1])
        };
        let a = common::args::<T>(&r[2]);
        let o = common::nums(&r[3]);
        let y: Vec<f64> = call::<T>(&r[0], &ints, &a)
            .unwrap_or_else(|e| panic!("{} {}: {e:?}", r[0], r[2]))
            .iter()
            .map(|v| v.to_f64())
            .collect();
        let scale = o.iter().fold(1.0_f64, |m, v| m.max(v.abs()));
        let err = y
            .iter()
            .zip(&o)
            .fold(0.0_f64, |m, (p, q)| m.max((p - q).abs()));
        assert_eq!(y.len(), o.len(), "{} output length", r[0]);
        assert!(
            common::within(err, K * common::eps::<T>() * scale),
            "{} error {err:e}",
            r[0]
        );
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
    all.len()
}
#[test]
fn fresh_points_f64() {
    assert_eq!(replay_fresh::<f64>(), 94);
}
#[test]
fn fresh_points_f32() {
    assert_eq!(replay_fresh::<f32>(), 94);
}
const SPECTRAL: [&str; 8] = [
    "hermitian_eigenvalues",
    "hermitian_eigensystem",
    "von_neumann_entropy",
    "trace_distance",
    "state_fidelity",
    "qubit_thermal_relaxation",
    "bloch_vector",
    "bloch_state",
];
#[test]
fn fresh_rows_have_oracle_and_route_x_for_spectral_and_qubit() {
    // Given the spectral and qubit functions, when the fresh table is read, then each has route O digits and route X digits in every row.
    let all = rows();
    for name in SPECTRAL {
        let own: Vec<&Vec<String>> = all.iter().filter(|r| r[0] == name).collect();
        assert!(own.len() >= 3, "{name}: only {} rows", own.len());
        assert!(own.iter().all(|r| r[3] != "-" && r[4] != "-"), "{name}");
    }
    // Noncommuting fidelity pairs and thermal rows with several nbar are present.
    let fid = all.iter().filter(|r| r[0] == "state_fidelity").count();
    let thermal = all
        .iter()
        .filter(|r| r[0] == "qubit_thermal_relaxation")
        .count();
    assert!(fid >= 6 && thermal >= 5);
}
fn assert_bad<T>(e: Result<T, Error>, want: &str) {
    assert!(matches!(e.err(), Some(Error::InvalidInput { name, .. }) if name == want));
}
#[test]
fn error_names_of_edges() {
    let rho = common::cm::<f64>(&[0.5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.5, 0.0]);
    let mut out = common::zeros::<f64>(4);
    assert_bad(relax(-1e-3, 0.0, 0.0, &rho, 1.0, &mut out), "gamma1");
    assert_bad(relax(0.1, -1e-3, 0.0, &rho, 1.0, &mut out), "gamma_phi");
    assert_bad(relax(0.1, 0.0, f64::NAN, &rho, 1.0, &mut out), "omega");
    assert_bad(relax(0.1, 0.0, 0.0, &rho, -1e-12, &mut out), "t");
    assert_bad(relax(0.1, 0.0, 0.0, &rho, 1.0, &mut out[..3]), "out");
    assert_bad(driven(1.0, 0.0, 0.0, 0.0, &mut out), "gamma1");
    assert_bad(driven(f64::INFINITY, 0.0, 1.0, 0.0, &mut out), "omega_rabi");
    let mut big = common::zeros::<f64>(17 * 17);
    assert_bad(thermal_state(0, 1.0, &mut big), "d");
    assert_bad(thermal_state(17, 1.0, &mut big), "d");
    assert_bad(thermal_state(2, -0.0001, &mut big), "nbar");
    assert_bad(thermal_state(2, 1.0, &mut big[..3]), "out");
}
#[test]
fn expm_edges_and_errors() {
    let a = common::cm::<f64>(&[0.3, -0.2, 1.0, 0.0, -2.0, 0.0, 0.0, 0.5]);
    let mut out = common::zeros::<f64>(4);
    let mut work = common::zeros::<f64>(8);
    complex_expm(2, &a, 0.0, &mut out, &mut work).unwrap();
    let id: [f64; 8] = [1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0];
    assert!(
        out.iter()
            .zip(id.chunks(2))
            .all(|(z, p)| z.re.to_bits() == p[0].to_bits() && z.im.to_bits() == p[1].to_bits())
    );
    assert_bad(complex_expm(0, &a, 1.0, &mut out, &mut work), "n");
    assert_bad(complex_expm(2, &a, f64::NAN, &mut out, &mut work), "t");
    assert_bad(complex_expm(2, &a, 1.0, &mut out, &mut work[..7]), "work");
    assert_bad(complex_expm(2, &a[..3], 1.0, &mut out, &mut work), "a");
    let huge = [Complex::<f64>::real(1.0e300); 4];
    assert!(matches!(
        complex_expm(2, &huge, 1.0, &mut out, &mut work),
        Err(Error::NoValue { .. })
    ));
}
#[test]
fn observe_properties() {
    let m = common::cm::<f64>(&[1.0, 2.0, 0.5, -1.0, 0.5, 1.0, -3.0, 0.0]);
    let id = common::cm::<f64>(&[1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0]);
    let t = trace_of(2, &m).unwrap();
    let e = expectation(2, &id, &m).unwrap();
    assert!(common::close(t.re, e.re, 4.0) && common::close(t.im, e.im, 4.0));
    assert!(common::close(hermiticity_defect(2, &m).unwrap(), 4.0, 4.0));
    assert!(common::close(purity_of(2, &id).unwrap(), 2.0, 4.0));
    assert_bad(trace_of(0, &m), "d");
    assert_bad(trace_of(17, &m), "d");
}
#[test]
fn error_names_of_operators_and_model() {
    use ricemath_lindblad::Model;
    use ricemath_lindblad::operators::{
        coherent_ket, create, destroy, number_operator, spin_lower, spin_raise, spin_x, spin_y,
        spin_z,
    };
    type Op = fn(usize, &mut [Complex<f64>]) -> Result<(), Error>;
    let mut o = common::zeros::<f64>(16);
    let ops: [Op; 8] = [
        destroy,
        create,
        number_operator,
        spin_z,
        spin_raise,
        spin_lower,
        spin_x,
        spin_y,
    ];
    for f in ops {
        assert_bad(f(0, &mut o), "d");
        assert_bad(f(17, &mut o), "d");
        assert_bad(f(4, &mut o[..15]), "out");
        f(4, &mut o).unwrap();
    }
    let ok = Complex::<f64>::real(0.5);
    assert_bad(coherent_ket(0, ok, &mut o), "d");
    assert_bad(coherent_ket(2, Complex::real(f64::NAN), &mut o), "alpha");
    assert_bad(coherent_ket(2, Complex::real(65.0), &mut o), "alpha");
    assert_bad(coherent_ket(4, ok, &mut o[..3]), "out");
    coherent_ket(4, Complex::real(64.0), &mut o).unwrap();
    let h = common::cm::<f64>(&[1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0]);
    let l = common::cm::<f64>(&[0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0]);
    Model::new(2, &h, &l, &[0.0]).unwrap();
    assert_bad(Model::new(0, &h, &l, &[0.0]), "d");
    assert_bad(Model::new(2, &h[..3], &l, &[0.0]), "h");
    assert_bad(Model::new(2, &h, &l[..3], &[0.0]), "jumps");
    assert_bad(Model::new(2, &h, &l, &[-1.0]), "rates");
}
#[test]
fn binding_report_lists_41_functions() {
    // Given the SVERIF report, when its binding table is read, then each of the 41 functions has one row naming Python, Go and C.
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/docs/sverif/report.md");
    let text = std::fs::read_to_string(path).expect("report.md");
    let (_, table) = text
        .split_once("## SVERIF-FIX-2 binding replay coverage")
        .expect("section");
    let rows: Vec<Vec<&str>> = table
        .lines()
        .filter(|l| l.starts_with("| ") && !l.starts_with("| Function"))
        .map(|l| l.split('|').map(str::trim).collect())
        .collect();
    assert_eq!(rows.len(), 41);
    for r in &rows {
        assert!(r[2].starts_with("python/") && r[3].starts_with("go/"));
        assert!(r[4].starts_with("capi/") || r[4].contains("grade C"));
    }
    let mut names: Vec<&str> = rows.iter().map(|r| r[1]).collect();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), 41);
}

fn bound(scale: f64) -> f64 {
    K * common::eps::<f64>() * scale.max(1.0)
}
#[test]
fn eigensystem_residuals_and_degeneracy() {
    // Given Hermitian matrices with repeated and distinct eigenvalues, when the eigensystem runs, then A v = w v and V^H V = I within K eps.
    let cases: [(usize, Vec<f64>); 3] = [
        (
            3,
            vec![
                2.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, -1.0, 2.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
                1.0, 0.0,
            ],
        ),
        (
            3,
            vec![
                0.5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
                0.5, 0.0,
            ],
        ),
        (
            3,
            vec![
                1.5, 0.0, 0.25, -0.5, -0.75, 0.125, 0.25, 0.5, -2.0, 0.0, 0.5, 1.0, -0.75, -0.125,
                0.5, -1.0, 0.75, 0.0,
            ],
        ),
    ];
    for (d, flat) in cases {
        let a = common::cm::<f64>(&flat);
        let (mut w, mut v, mut work) = (
            vec![0.0; d],
            common::zeros::<f64>(d * d),
            common::zeros::<f64>(d * d),
        );
        hermitian_eigensystem(d, &a, &mut w, &mut v, &mut work).unwrap();
        assert!(w.windows(2).all(|p| p[0] <= p[1]));
        let mut lone = vec![0.0; d];
        let mut work2 = common::zeros::<f64>(d * d);
        hermitian_eigenvalues(d, &a, &mut lone, &mut work2).unwrap();
        assert!(
            w.iter()
                .zip(&lone)
                .all(|(p, q)| common::within((p - q).abs(), bound(1.0)))
        );
        let scale = w.iter().fold(1.0_f64, |m, x| m.max(x.abs()));
        for k in 0..d {
            for r in 0..d {
                let mut s = Complex::<f64>::real(0.0);
                for c in 0..d {
                    s = s + a[r * d + c] * v[c * d + k];
                }
                let diff = s - v[r * d + k].scale(w[k]);
                assert!(
                    common::within(diff.re.abs().max(diff.im.abs()), bound(scale)),
                    "residual"
                );
            }
            for l in 0..d {
                let mut g = Complex::<f64>::real(0.0);
                for r in 0..d {
                    g = g + v[r * d + k].conj() * v[r * d + l];
                }
                let want = if k == l { 1.0 } else { 0.0 };
                assert!(
                    common::within((g.re - want).abs().max(g.im.abs()), bound(1.0)),
                    "orthonormal"
                );
            }
        }
    }
}
#[test]
fn physical_state_identities() {
    // Given normalized qubit and qutrit states, when entropy, distance and fidelity run, then the standard identities hold within K eps.
    let p0 = common::cm::<f64>(&[1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]);
    let plus = common::cm::<f64>(&[0.5, 0.0, 0.5, 0.0, 0.5, 0.0, 0.5, 0.0]);
    let p1 = common::cm::<f64>(&[0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0]);
    let mixed = common::cm::<f64>(&[0.25, 0.0, 0.0, 0.0, 0.0, 0.0, 0.25, 0.0]);
    let mut w = common::zeros::<f64>(16);
    let mut ent = |r: &[Complex<f64>]| von_neumann_entropy(2, r, &mut w).unwrap();
    assert!(common::within(ent(&p0).abs(), bound(1.0)));
    assert!(common::within((ent(&plus)).abs(), bound(1.0)));
    let half = common::cm::<f64>(&[0.5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.5, 0.0]);
    assert!(common::within(
        (ent(&half) - core::f64::consts::LN_2).abs(),
        bound(1.0)
    ));
    let mut w2 = common::zeros::<f64>(16);
    assert!(common::within(
        trace_distance(2, &p0, &p1, &mut w2).unwrap() - 1.0,
        bound(1.0)
    ));
    assert!(common::within(
        trace_distance(2, &p0, &p0, &mut w2).unwrap().abs(),
        bound(1.0)
    ));
    let f = state_fidelity(2, &p0, &plus, &mut w2).unwrap();
    let g = state_fidelity(2, &plus, &p0, &mut w2).unwrap();
    assert!(
        common::within((f - 0.5).abs(), bound(1.0)) && common::within((f - g).abs(), bound(1.0))
    );
    assert!(common::within(
        (state_fidelity(2, &plus, &plus, &mut w2).unwrap() - 1.0).abs(),
        bound(1.0)
    ));
    assert!(common::within(
        (state_fidelity(2, &p0, &p1, &mut w2).unwrap()).abs(),
        bound(1.0)
    ));
    // Fuchs-van de Graaf: 1 - sqrt(F) <= T <= sqrt(1 - F) for the noncommuting pair.
    let sigma = common::cm::<f64>(&[0.7, 0.0, 0.1, -0.2, 0.1, 0.2, 0.3, 0.0]);
    let (t, f) = (
        trace_distance(2, &plus, &sigma, &mut w2).unwrap(),
        state_fidelity(2, &plus, &sigma, &mut w2).unwrap(),
    );
    assert!((0.0..=1.0 + bound(1.0)).contains(&f));
    assert!(1.0 - f.sqrt() <= t + bound(1.0) && t <= (1.0 - f).sqrt() + bound(1.0));
    let _ = mixed;
}
#[test]
fn qutrit_entropy_is_log_dimension() {
    // Given the maximally mixed state of dimension 3 and 4, when entropy runs, then it is ln d within K eps.
    for (d, df) in [(3_usize, 3.0_f64), (4, 4.0)] {
        let mut m = common::zeros::<f64>(d * d);
        for k in 0..d {
            m[k * d + k] = Complex::real(1.0 / df);
        }
        let mut w = common::zeros::<f64>(d * d + d);
        let s = von_neumann_entropy(d, &m, &mut w).unwrap();
        assert!(common::within((s - df.ln()).abs(), bound(2.0)));
    }
}
#[test]
fn qubit_thermal_and_bloch_properties() {
    // Given qubit states, when thermal relaxation and Bloch conversion run, then trace, nbar = 0 reduction, the thermal limit and the Bloch round trip hold.
    let rho = common::cm::<f64>(&[0.3, 0.0, 0.1, -0.2, 0.1, 0.2, 0.7, 0.0]);
    let mut a = common::zeros::<f64>(4);
    let mut b = common::zeros::<f64>(4);
    thermal_relax(0.6, 0.0, 0.2, 1.1, &rho, 0.8, &mut a).unwrap();
    relax(0.6, 0.2, 1.1, &rho, 0.8, &mut b).unwrap();
    assert!(
        a.iter()
            .zip(&b)
            .all(|(p, q)| common::within((p.re - q.re).abs().max((p.im - q.im).abs()), bound(1.0)))
    );
    thermal_relax(0.9, 1.5, 0.3, -0.4, &rho, 0.7, &mut a).unwrap();
    assert!(common::within(((a[0] + a[3]).re - 1.0).abs(), bound(1.0)));
    assert!(
        common::within(a[1].re - a[2].re, bound(1.0))
            && common::within(a[1].im + a[2].im, bound(1.0))
    );
    thermal_relax(0.9, 1.5, 0.3, 0.4, &rho, 200.0, &mut a).unwrap();
    assert!(common::within(
        (a[3].re - 0.375)
            .abs()
            .max(a[1].re.abs())
            .max(a[1].im.abs()),
        bound(1.0)
    ));
    let mut xyz = [0.0_f64; 3];
    bloch_vector(&rho, &mut xyz).unwrap();
    let mut back = common::zeros::<f64>(4);
    bloch_state(xyz[0], xyz[1], xyz[2], &mut back).unwrap();
    assert!(
        back.iter()
            .zip(&rho)
            .all(|(p, q)| common::within((p.re - q.re).abs().max((p.im - q.im).abs()), bound(1.0)))
    );
    let mut again = [0.0_f64; 3];
    bloch_state(0.3, -0.4, 0.5, &mut back).unwrap();
    bloch_vector(&back, &mut again).unwrap();
    assert!(common::within(
        (again[0] - 0.3)
            .abs()
            .max((again[1] + 0.4).abs())
            .max((again[2] - 0.5).abs()),
        bound(1.0)
    ));
}
#[test]
fn error_names_of_spectral_and_qubit_edges() {
    // Given invalid dimensions, buffers and values, when each function runs, then InvalidInput names the first bad argument.
    let ok = common::cm::<f64>(&[1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]);
    let bad = common::cm::<f64>(&[f64::NAN, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]);
    let (mut w, mut work) = (vec![0.0_f64; 2], common::zeros::<f64>(8));
    let mut v = common::zeros::<f64>(4);
    assert_bad(hermitian_eigenvalues(0, &ok, &mut w, &mut work), "d");
    assert_bad(hermitian_eigenvalues(17, &ok, &mut w, &mut work), "d");
    assert_bad(hermitian_eigenvalues(2, &bad, &mut w, &mut work), "a");
    assert_bad(hermitian_eigenvalues(2, &ok, &mut w[..1], &mut work), "out");
    assert_bad(
        hermitian_eigenvalues(2, &ok, &mut w, &mut work[..3]),
        "work",
    );
    assert_bad(
        hermitian_eigensystem(2, &ok, &mut w, &mut v[..3], &mut work),
        "vectors",
    );
    assert_bad(
        hermitian_eigensystem(2, &ok, &mut w[..1], &mut v, &mut work),
        "values",
    );
    assert_bad(von_neumann_entropy(2, &bad, &mut work), "rho");
    assert_bad(von_neumann_entropy(2, &ok, &mut work[..5]), "work");
    assert_bad(trace_distance(2, &ok, &bad, &mut work), "sigma");
    assert_bad(trace_distance(2, &bad, &ok, &mut work), "rho");
    assert_bad(state_fidelity(2, &ok, &ok, &mut work[..7]), "work");
    assert_bad(state_fidelity(0, &ok, &ok, &mut work), "d");
    let mut out = common::zeros::<f64>(4);
    assert_bad(
        thermal_relax(-1.0, 0.0, 0.0, 0.0, &ok, 1.0, &mut out),
        "gamma1",
    );
    assert_bad(
        thermal_relax(1.0, -1.0, 0.0, 0.0, &ok, 1.0, &mut out),
        "nbar",
    );
    assert_bad(
        thermal_relax(1.0, 0.0, -1.0, 0.0, &ok, 1.0, &mut out),
        "gamma_phi",
    );
    assert_bad(
        thermal_relax(1.0, 0.0, 0.0, f64::NAN, &ok, 1.0, &mut out),
        "omega",
    );
    assert_bad(thermal_relax(1.0, 0.0, 0.0, 0.0, &ok, -1.0, &mut out), "t");
    assert_bad(
        thermal_relax(1.0, 0.0, 0.0, 0.0, &ok, 1.0, &mut out[..3]),
        "out",
    );
    let mut xyz = [0.0_f64; 3];
    assert_bad(bloch_vector(&bad, &mut xyz), "rho");
    assert_bad(bloch_vector(&ok, &mut xyz[..2]), "out");
    assert_bad(bloch_state(f64::NAN, 0.0, 0.0, &mut out), "x");
    assert_bad(bloch_state(0.0, f64::INFINITY, 0.0, &mut out), "y");
    assert_bad(bloch_state(0.0, 0.0, f64::NAN, &mut out), "z");
    assert_bad(bloch_state(0.0, 0.0, 0.0, &mut out[..3]), "out");
}

#[test]
#[ignore = "F1 (grade B): fresh oracle rows cover 16 of 41 functions"]
fn fresh_oracle_covers_all_functions() {
    // Given fresh oracle rows, when their function names are counted, then all 41 operations are covered (F1).
    let mut names: Vec<String> = rows().into_iter().map(|r| r[0].clone()).collect();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), 41, "F1: missing fresh oracle functions");
}

#[test]
#[ignore = "F2 (grade C): C fixture replay table covers 17 of 41 functions"]
fn c_fixture_replay_covers_missing_functions() {
    // Given all 41 reported operations, when the C replay table is read, then every operation has a complete replay entry.
    let replay = include_str!("../capi/tests/replay.rs");
    let (_, table) = replay.split_once("functions! {").expect("C replay table");
    let (table, _) = table.split_once("\n}").expect("C replay table end");
    let report = include_str!("../docs/sverif/report.md");
    let (_, inventory) = report
        .split_once("## SVERIF-FIX-2 binding replay coverage")
        .expect("binding inventory");
    let names: Vec<&str> = inventory
        .lines()
        .filter(|line| line.starts_with("| ") && !line.starts_with("| Function"))
        .filter_map(|line| line.split('|').nth(1).map(str::trim))
        .collect();
    assert_eq!(names.len(), 41);
    let missing: Vec<&str> = names
        .into_iter()
        .filter(|name| !table.contains(&format!("\"{name}\"")))
        .collect();
    assert!(
        missing.is_empty(),
        "F2: no complete C fixture replay for {missing:?}"
    );
}
