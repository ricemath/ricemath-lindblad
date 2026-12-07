//! SVERIF fresh oracle, edge and error checks for `docs/sverif/dod.md`.
#[cfg(test)]
mod common;
<<<<<<< HEAD
use ricemath_lindblad::observe::{
    expectation, hermitian_eigensystem, hermitian_eigenvalues, hermiticity_defect, purity_of,
    state_fidelity, trace_distance, trace_of, von_neumann_entropy,
};
use ricemath_lindblad::operators::thermal_state;
use ricemath_lindblad::qubit::{
    bloch_state, bloch_vector, driven_qubit_steady_state as driven, qubit_relaxation as relax,
    qubit_thermal_relaxation as thermal_relax,
};
=======
use ricemath_lindblad::observe::{expectation, hermiticity_defect, purity_of, trace_of};
use ricemath_lindblad::operators::{
    coherent_ket, create, destroy, number_operator, spin_lower, spin_raise, spin_x, spin_y, spin_z,
    thermal_state,
};
use ricemath_lindblad::qubit::{driven_qubit_steady_state as driven, qubit_relaxation as relax};
>>>>>>> origin/dev-001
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
        "destroy" | "create" | "number_operator" | "spin_z" | "spin_raise" | "spin_lower"
        | "spin_x" | "spin_y" => {
            let mut out = common::zeros(i[0] * i[0]);
            match f {
                "destroy" => destroy(i[0], &mut out)?,
                "create" => create(i[0], &mut out)?,
                "number_operator" => number_operator(i[0], &mut out)?,
                "spin_z" => spin_z(i[0], &mut out)?,
                "spin_raise" => spin_raise(i[0], &mut out)?,
                "spin_lower" => spin_lower(i[0], &mut out)?,
                "spin_x" => spin_x(i[0], &mut out)?,
                _ => spin_y(i[0], &mut out)?,
            }
            Ok(common::flat(&out))
        }
        "coherent_ket" => {
            let mut out = common::zeros(i[0]);
            coherent_ket(i[0], Complex::new(a[0], a[1]), &mut out)?;
            Ok(common::flat(&out))
        }
        "complex_expm" => {
            let n = i[0];
            let mut out = common::zeros(n * n);
            let mut work = common::zeros(2 * n * n);
            complex_expm(n, &cm(&a[..2 * n * n]), a[2 * n * n], &mut out, &mut work)?;
            Ok(common::flat(&out))
        }
        "hermitian_eigenvalues" | "hermitian_eigensystem" => {
            let d = i[0];
            let (mut out, mut vecs) = (vec![T::ZERO; d], common::zeros(d * d));
            let mut work = common::zeros(d * d);
            if f == "hermitian_eigenvalues" {
                hermitian_eigenvalues(d, &cm(a), &mut out, &mut work)?;
            } else {
                hermitian_eigensystem(d, &cm(a), &mut out, &mut vecs, &mut work)?;
            }
            Ok(out)
        }
        "von_neumann_entropy" => {
            let mut work = common::zeros(i[0] * i[0] + i[0]);
            Ok(vec![von_neumann_entropy(i[0], &cm(a), &mut work)?])
        }
        "trace_distance" | "state_fidelity" => {
            let (d, mut work) = (i[0], common::zeros(4 * i[0] * i[0]));
            let (r, s) = (cm(&a[..2 * d * d]), cm(&a[2 * d * d..]));
            Ok(vec![if f == "trace_distance" {
                trace_distance(d, &r, &s, &mut work)?
            } else {
                state_fidelity(d, &r, &s, &mut work)?
            }])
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
<<<<<<< HEAD
    assert_eq!(replay_fresh::<f64>(), 94);
}
#[test]
fn fresh_points_f32() {
    assert_eq!(replay_fresh::<f32>(), 94);
}
const SPECTRAL: [(&str, usize); 8] = [
    ("hermitian_eigenvalues", 3),
    ("hermitian_eigensystem", 3),
    ("von_neumann_entropy", 3),
    ("trace_distance", 3),
    ("state_fidelity", 6),
    ("qubit_thermal_relaxation", 5),
    ("bloch_vector", 3),
    ("bloch_state", 3),
];
#[test]
fn fresh_rows_have_oracle_and_route_x_for_spectral_and_qubit() {
    // Given the spectral and qubit functions, when the fresh table is read, then each has route O digits and route X digits in every row.
    let all = rows();
    for (name, least) in SPECTRAL {
        let own: Vec<&Vec<String>> = all.iter().filter(|r| r[0] == name).collect();
        assert!(own.len() >= least, "{name}: only {} rows", own.len());
        assert!(own.iter().all(|r| r[3] != "-" && r[4] != "-"), "{name}");
    }
=======
    assert_eq!(replay_fresh::<f64>(), 157);
}
#[test]
fn fresh_points_f32() {
    assert_eq!(replay_fresh::<f32>(), 157);
>>>>>>> origin/dev-001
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

type C = Complex<f64>;
fn bound(scale: f64) -> f64 {
    K * common::eps::<f64>() * scale.max(1.0)
}
fn near(x: f64, y: f64) -> bool {
    common::within((x - y).abs(), bound(1.0))
}
fn cdiff(x: C, y: C) -> f64 {
    (x.re - y.re).abs().max((x.im - y.im).abs())
}
fn entry(d: usize, x: &[C], y: &[C], (r, c): (usize, usize), h: bool) -> C {
    (0..d).fold(C::real(0.0), |s, k| {
        s + if h { x[k * d + r].conj() } else { x[r * d + k] } * y[k * d + c]
    })
}
#[test]
<<<<<<< HEAD
fn eigensystem_residuals_and_degeneracy() {
    // Given Hermitian matrices with repeated and distinct eigenvalues, when the eigensystem runs, then A v = w v and V^H V = I within K eps.
    let cases: [[f64; 18]; 3] = [
        [
            2., 0., 0., 1., 0., 0., 0., -1., 2., 0., 0., 0., 0., 0., 0., 0., 1., 0.,
        ],
        core::array::from_fn(|k| if k % 8 == 0 { 0.5 } else { 0.0 }),
        [
            1.5, 0., 0.25, -0.5, -0.75, 0.125, 0.25, 0.5, -2., 0., 0.5, 1., -0.75, -0.125, 0.5,
            -1., 0.75, 0.,
        ],
    ];
    let d = 3;
    for flat in cases {
        let a = common::cm::<f64>(&flat);
        let (mut w, mut lone) = (vec![0.0; d], vec![0.0; d]);
        let (mut v, mut work) = (common::zeros::<f64>(d * d), common::zeros::<f64>(d * d));
        hermitian_eigensystem(d, &a, &mut w, &mut v, &mut work).unwrap();
        hermitian_eigenvalues(d, &a, &mut lone, &mut work).unwrap();
        assert!(w.windows(2).all(|p| p[0] <= p[1]));
        assert!(w.iter().zip(&lone).all(|(p, q)| near(*p, *q)));
        let scale = w.iter().fold(1.0_f64, |m, x| m.max(x.abs()));
        for k in 0..d {
            for r in 0..d {
                let av = entry(d, &a, &v, (r, k), false);
                assert!(common::within(
                    cdiff(av, v[r * d + k].scale(w[k])),
                    bound(scale)
                ));
                let g = entry(d, &v, &v, (r, k), true);
                assert!(near(cdiff(g, C::real(f64::from(u8::from(r == k)))), 0.0));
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
    let half = common::cm::<f64>(&[0.5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.5, 0.0]);
    let mut w = common::zeros::<f64>(16);
    let mut ent = |r: &[C]| von_neumann_entropy(2, r, &mut w).unwrap();
    assert!(near(ent(&p0), 0.0) && near(ent(&plus), 0.0));
    assert!(near(ent(&half), core::f64::consts::LN_2));
    let mut w = common::zeros::<f64>(16);
    let mut td = |x: &[C], y: &[C]| trace_distance(2, x, y, &mut w).unwrap();
    assert!(near(td(&p0, &p1), 1.0) && near(td(&p0, &p0), 0.0));
    let sigma = common::cm::<f64>(&[0.7, 0.0, 0.1, -0.2, 0.1, 0.2, 0.3, 0.0]);
    let t = td(&plus, &sigma);
    let mut fid = |x: &[C], y: &[C]| state_fidelity(2, x, y, &mut w).unwrap();
    let (f, g) = (fid(&p0, &plus), fid(&plus, &p0));
    assert!(near(f, 0.5) && near(f, g));
    assert!(near(fid(&plus, &plus), 1.0) && near(fid(&p0, &p1), 0.0));
    // Fuchs-van de Graaf: 1 - sqrt(F) <= T <= sqrt(1 - F) for the noncommuting pair.
    let f = fid(&plus, &sigma);
    assert!((0.0..=1.0 + bound(1.0)).contains(&f));
    assert!(1.0 - f.sqrt() <= t + bound(1.0) && t <= (1.0 - f).sqrt() + bound(1.0));
}
#[test]
fn qutrit_entropy_is_log_dimension() {
    // Given the maximally mixed state of dimension 3 and 4, when entropy runs, then it is ln d within K eps.
    for (d, df) in [(3_usize, 3.0_f64), (4, 4.0)] {
        let m: Vec<C> = (0..d * d)
            .map(|k| C::real(if k % (d + 1) == 0 { 1.0 / df } else { 0.0 }))
            .collect();
        let s = von_neumann_entropy(d, &m, &mut common::zeros::<f64>(d * d + d)).unwrap();
        assert!(common::within((s - df.ln()).abs(), bound(2.0)));
    }
}
#[test]
fn qubit_thermal_and_bloch_properties() {
    // Given qubit states, when thermal relaxation and Bloch conversion run, then trace, nbar = 0 reduction, the thermal limit and the Bloch round trip hold.
    let rho = common::cm::<f64>(&[0.3, 0.0, 0.1, -0.2, 0.1, 0.2, 0.7, 0.0]);
    let (mut a, mut b) = (common::zeros::<f64>(4), common::zeros::<f64>(4));
    thermal_relax(0.6, 0.0, 0.2, 1.1, &rho, 0.8, &mut a).unwrap();
    relax(0.6, 0.2, 1.1, &rho, 0.8, &mut b).unwrap();
    assert!(a.iter().zip(&b).all(|(p, q)| near(cdiff(*p, *q), 0.0)));
    thermal_relax(0.9, 1.5, 0.3, -0.4, &rho, 0.7, &mut a).unwrap();
    assert!(near((a[0] + a[3]).re, 1.0) && near(a[1].re, a[2].re) && near(a[1].im, -a[2].im));
    thermal_relax(0.9, 1.5, 0.3, 0.4, &rho, 200.0, &mut a).unwrap();
    assert!(near(a[3].re, 0.375) && near(a[1].re, 0.0) && near(a[1].im, 0.0));
    let (mut xyz, mut back) = ([0.0_f64; 3], common::zeros::<f64>(4));
    bloch_vector(&rho, &mut xyz).unwrap();
    bloch_state(xyz[0], xyz[1], xyz[2], &mut back).unwrap();
    assert!(back.iter().zip(&rho).all(|(p, q)| near(cdiff(*p, *q), 0.0)));
    bloch_state(0.3, -0.4, 0.5, &mut back).unwrap();
    bloch_vector(&back, &mut xyz).unwrap();
    assert!(near(xyz[0], 0.3) && near(xyz[1], -0.4) && near(xyz[2], 0.5));
}
#[test]
fn error_names_of_spectral_and_qubit_edges() {
    // Given invalid dimensions, buffers and values, when each function runs, then InvalidInput names the first bad argument.
    let ok = common::cm::<f64>(&[1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]);
    let bad = common::cm::<f64>(&[f64::NAN, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]);
    let (mut w, mut work) = (vec![0.0_f64; 2], common::zeros::<f64>(8));
    let mut v = common::zeros::<f64>(4);
    assert_bad(hermitian_eigenvalues(0, &ok, &mut w, &mut work), "d");
    assert_bad(hermitian_eigenvalues(2, &bad, &mut w, &mut work), "a");
    assert_bad(hermitian_eigenvalues(2, &ok, &mut w[..1], &mut work), "out");
    let eig = hermitian_eigenvalues(2, &ok, &mut w, &mut work[..3]);
    assert_bad(eig, "work");
    let sys = hermitian_eigensystem(2, &ok, &mut w, &mut v[..3], &mut work);
    assert_bad(sys, "vectors");
    let sys = hermitian_eigensystem(2, &ok, &mut w[..1], &mut v, &mut work);
    assert_bad(sys, "values");
    assert_bad(von_neumann_entropy(2, &bad, &mut work), "rho");
    assert_bad(von_neumann_entropy(2, &ok, &mut work[..5]), "work");
    assert_bad(trace_distance(2, &ok, &bad, &mut work), "sigma");
    assert_bad(state_fidelity(2, &ok, &ok, &mut work[..7]), "work");
    assert_bad(state_fidelity(0, &ok, &ok, &mut work), "d");
    let mut out = common::zeros::<f64>(4);
    let tx = |p: [f64; 5], o: &mut [C]| thermal_relax(p[0], p[1], p[2], p[3], &ok, p[4], o);
    assert_bad(tx([-1., 0., 0., 0., 1.], &mut out), "gamma1");
    assert_bad(tx([1., -1., 0., 0., 1.], &mut out), "nbar");
    assert_bad(tx([1., 0., -1., 0., 1.], &mut out), "gamma_phi");
    assert_bad(tx([1., 0., 0., f64::NAN, 1.], &mut out), "omega");
    assert_bad(tx([1., 0., 0., 0., -1.], &mut out), "t");
    assert_bad(tx([1., 0., 0., 0., 1.], &mut out[..3]), "out");
    let mut xyz = [0.0_f64; 3];
    assert_bad(bloch_vector(&bad, &mut xyz), "rho");
    assert_bad(bloch_vector(&ok, &mut xyz[..2]), "out");
    assert_bad(bloch_state(f64::NAN, 0.0, 0.0, &mut out), "x");
    assert_bad(bloch_state(0.0, 0.0, f64::NAN, &mut out), "z");
    assert_bad(bloch_state(0.0, 0.0, 0.0, &mut out[..3]), "out");
}

#[test]
#[ignore = "F1 (grade B): fresh oracle rows cover 16 of 41 functions"]
=======
#[ignore = "F1 (grade B): fresh oracle rows cover 17 of 41 functions"]
>>>>>>> origin/dev-001
fn fresh_oracle_covers_all_functions() {
    // Given fresh oracle rows, when their function names are counted, then all 41 operations are covered (F1).
    let mut names: Vec<String> = rows().into_iter().map(|r| r[0].clone()).collect();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), 41, "F1: missing fresh oracle functions");
}

#[test]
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

type M = Vec<(f64, f64)>;
/// A small count as a float.
fn fl(n: usize) -> f64 {
    f64::from(u16::try_from(n).unwrap())
}
fn op64(f: fn(usize, &mut [Complex<f64>]) -> Result<(), Error>, d: usize) -> M {
    let mut o = common::zeros::<f64>(d * d);
    f(d, &mut o).unwrap();
    o.iter().map(|z| (z.re, z.im)).collect()
}
fn mm(d: usize, a: &M, b: &M) -> M {
    let mut r = vec![(0.0, 0.0); d * d];
    for i in 0..d {
        for j in 0..d {
            for k in 0..d {
                let (p, q) = (a[i * d + k], b[k * d + j]);
                r[i * d + j].0 += p.0 * q.0 - p.1 * q.1;
                r[i * d + j].1 += p.0 * q.1 + p.1 * q.0;
            }
        }
    }
    r
}
fn comm(d: usize, a: &M, b: &M) -> M {
    let (x, y) = (mm(d, a, b), mm(d, b, a));
    x.iter()
        .zip(&y)
        .map(|(p, q)| (p.0 - q.0, p.1 - q.1))
        .collect()
}
/// Largest entry distance between `a` and `b` in units of `eps * max(1, d^2)`.
fn dist(a: &M, b: &M) -> f64 {
    a.iter().zip(b).fold(0.0_f64, |m, (p, q)| {
        m.max((p.0 - q.0).abs()).max((p.1 - q.1).abs())
    })
}
fn scaled(d: usize, v: f64, w: f64, s: f64) -> M {
    (0..d * d)
        .map(|i| if i / d == i % d { (v, w) } else { (0.0, 0.0) })
        .map(|(x, y)| (x * s, y * s))
        .collect()
}
#[test]
fn ladder_identities_d1_to_16() {
    // Given d = 1..16, when the ladder operators are built, then N = a'a, [a,a'] = I except the last level, a' = a^T, and the last column of a' is zero.
    for d in 1..=16 {
        let (a, ad, n) = (op64(destroy, d), op64(create, d), op64(number_operator, d));
        let bound = 4.0 * common::eps::<f64>() * (fl(d));
        assert!(dist(&mm(d, &ad, &a), &n) <= bound, "N = a'a at d={d}");
        let mut want = scaled(d, 1.0, 0.0, 1.0);
        want[d * d - 1].0 = 1.0 - fl(d);
        assert!(
            dist(&comm(d, &a, &ad), &want) <= bound,
            "commutator at d={d}"
        );
        for i in 0..d {
            for j in 0..d {
                assert_eq!(
                    a[i * d + j].0.to_bits(),
                    ad[j * d + i].0.to_bits(),
                    "transpose d={d}"
                );
            }
        }
        for i in 0..d {
            assert!(
                ad[i * d + d - 1].0.abs() <= 0.0,
                "truncation: a'|d-1> = 0 at d={d}"
            );
        }
    }
}
#[test]
fn spin_algebra_d1_to_16() {
    // Given d = 1..16, when the spin operators are built, then [Jx,Jy] = iJz, [Jz,J+] = J+, J^2 = j(j+1) I and Jx, Jy follow J+-.
    for d in 1..=16 {
        let (x, y, z) = (op64(spin_x, d), op64(spin_y, d), op64(spin_z, d));
        let (p, m) = (op64(spin_raise, d), op64(spin_lower, d));
        let bound = 16.0 * common::eps::<f64>() * fl(d * d);
        let cxy = comm(d, &x, &y);
        let iz: M = z.iter().map(|v| (-v.1, v.0)).collect();
        assert!(dist(&cxy, &iz) <= bound, "[Jx,Jy] = iJz at d={d}");
        assert!(dist(&comm(d, &z, &p), &p) <= bound, "[Jz,J+] = J+ at d={d}");
        assert!(
            dist(
                &comm(d, &p, &m),
                &z.iter().map(|v| (2.0 * v.0, 0.0)).collect()
            ) <= bound
        );
        let j = (fl(d) - 1.0) / 2.0;
        let (xx, yy, zz) = (mm(d, &x, &x), mm(d, &y, &y), mm(d, &z, &z));
        let sum: M = (0..d * d)
            .map(|i| (xx[i].0 + yy[i].0 + zz[i].0, xx[i].1 + yy[i].1 + zz[i].1))
            .collect();
        assert!(
            dist(&sum, &scaled(d, j * (j + 1.0), 0.0, 1.0)) <= bound,
            "J^2 at d={d}"
        );
        for i in 0..d * d {
            assert!(
                common::close(x[i].0, f64::midpoint(p[i].0, m[i].0), 2.0),
                "Jx at d={d}"
            );
            assert!(common::close(y[i].1, -0.5 * (p[i].0 - m[i].0), 2.0));
        }
    }
}
#[test]
fn coherent_magnitude_boundaries() {
    // Given |alpha| from 0 to 64, when coherent_ket runs in both precisions, then the ket has unit norm and alpha = 0 gives |0>.
    fn run<T: Float>(d: usize, re: f64, im: f64) {
        let mut o = common::zeros::<T>(d);
        coherent_ket(d, Complex::new(T::from_f64(re), T::from_f64(im)), &mut o).unwrap();
        let n: f64 = o
            .iter()
            .map(|z| z.re.to_f64().powi(2) + z.im.to_f64().powi(2))
            .sum();
        assert!(
            common::within((n - 1.0).abs(), 8.0 * fl(d) * common::eps::<T>()),
            "norm {re} {im}"
        );
    }
    for (d, re, im) in [
        (1, 64.0, 0.0),
        (16, 0.0, -64.0),
        (16, -64.0, 0.0),
        (16, 45.25, 45.25),
        (16, 1e-30, 0.0),
        (7, 0.0, 0.0),
    ] {
        run::<f64>(d, re, im);
        run::<f32>(d, re, im);
    }
    let mut o = common::zeros::<f64>(5);
    coherent_ket(5, Complex::real(0.0), &mut o).unwrap();
    assert!(
        o[0].re.to_bits() == 1.0_f64.to_bits()
            && o[1..]
                .iter()
                .all(|z| z.re.abs() <= 0.0 && z.im.abs() <= 0.0)
    );
}
#[test]
fn observer_identities_on_operators() {
    // Given operators and thermal states, when observed, then tr(A) = <I,A>, tr(thermal) = 1, Jx,Jy,Jz,N are Hermitian and a pure projector has purity 1.
    for d in 1..=16 {
        let mut rho = common::zeros::<f64>(d * d);
        thermal_state(d, 0.8, &mut rho).unwrap();
        assert!(common::close(
            trace_of(d, &rho).unwrap().re,
            1.0,
            4.0 * fl(d)
        ));
        let p = purity_of(d, &rho).unwrap();
        assert!(p > 0.0 && p <= 1.0 + 4.0 * common::eps::<f64>());
        let mut id = common::zeros::<f64>(d * d);
        (0..d).for_each(|k| id[k * d + k] = Complex::real(1.0));
        let mut jx = common::zeros::<f64>(d * d);
        spin_x(d, &mut jx).unwrap();
        let t = trace_of(d, &jx).unwrap();
        let e = expectation(d, &id, &jx).unwrap();
        assert!(common::close(t.re, e.re, 4.0) && common::close(t.im, e.im, 4.0));
        for f in [spin_x, spin_y, spin_z, number_operator] {
            let mut o = common::zeros::<f64>(d * d);
            f(d, &mut o).unwrap();
            assert!(
                common::within(hermiticity_defect(d, &o).unwrap(), 0.0),
                "Hermitian d={d}"
            );
        }
        let mut ket = common::zeros::<f64>(d);
        coherent_ket(d, Complex::new(0.6, -0.8), &mut ket).unwrap();
        let mut proj = common::zeros::<f64>(d * d);
        for i in 0..d {
            for j in 0..d {
                proj[i * d + j] = ket[i] * ket[j].conj();
            }
        }
        assert!(common::close(
            purity_of(d, &proj).unwrap(),
            1.0,
            16.0 * fl(d)
        ));
    }
}
