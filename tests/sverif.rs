//! SVERIF fresh oracle, edge and error checks for `docs/sverif/dod.md`.
#[cfg(test)]
mod common;
use ricemath_lindblad::observe::{
    expectation, hermitian_eigensystem, hermitian_eigenvalues, hermiticity_defect, purity_of,
    state_fidelity, trace_distance, trace_of, von_neumann_entropy,
};
use ricemath_lindblad::operators::{
    coherent_ket, create, destroy, number_operator, spin_lower, spin_raise, spin_x, spin_y, spin_z,
    thermal_state,
};
use ricemath_lindblad::qubit::{
    bloch_state, bloch_vector, driven_qubit_steady_state as driven, qubit_relaxation as relax,
    qubit_thermal_relaxation as thermal_relax,
};
use ricemath_lindblad::{Complex, Error, Float, complex_expm};

fn rows() -> Vec<Vec<String>> {
    let mut all = table();
    all.retain(|r| !r[0].starts_with("route_"));
    all
}
/// The method route rows `route_<name>` of the table.
fn route_rows(name: &str) -> Vec<Vec<String>> {
    let mut all = table();
    all.retain(|r| r[0] == name);
    assert!(all.len() >= 2, "{name}: route rows missing");
    all
}
fn table() -> Vec<Vec<String>> {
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
        "trace_distance" | "state_fidelity" => {
            let (d, mut work) = (i[0], common::zeros(4 * i[0] * i[0]));
            let (r, s) = (cm(&a[..2 * d * d]), cm(&a[2 * d * d..]));
            Ok(vec![if f == "trace_distance" {
                trace_distance(d, &r, &s, &mut work)?
            } else {
                state_fidelity(d, &r, &s, &mut work)?
            }])
        }
        other => call_bloch(other, i, a),
    }
}
fn call_bloch<T: Float>(f: &str, i: &[usize], a: &[T]) -> Result<Vec<T>, Error> {
    let cm = common::cm::<T>;
    match f {
        "von_neumann_entropy" => {
            let mut work = common::zeros(i[0] * i[0] + i[0]);
            Ok(vec![von_neumann_entropy(i[0], &cm(a), &mut work)?])
        }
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
        "normalize_ket" => {
            let mut out = common::zeros(i[0]);
            let norm = ricemath_lindblad::normalize_ket(i[0], &cm(a), &mut out)?;
            Ok([vec![norm], common::flat(&out)].concat())
        }
        _ => dynamics_call(f, i, a),
    }
}
fn dynamics_call<T: Float>(f: &str, i: &[usize], a: &[T]) -> Result<Vec<T>, Error> {
    use ricemath_lindblad::rk4::evolve_rk4_driven;
    use ricemath_lindblad::{
        apply_jump, effective_hamiltonian, evolve_adaptive, evolve_exact, evolve_rk4,
        jump_probabilities, jump_trajectory, lindblad_rhs, liouvillian, no_jump_evolve, propagator,
        steady_state,
    };
    let p = common::parts(i, a);
    let m = p.model()?;
    let d = i[0];
    let n = d * d;
    let r = &p.rest;
    let cm = common::cm::<T>;
    let mut out = common::zeros(n);
    let mut work = common::zeros(4 * n * n + 12 * n);
    match f {
        "lindblad_rhs" => lindblad_rhs(&m, &cm(r), &mut out, &mut work)?,
        "liouvillian" | "propagator" => {
            out = common::zeros(n * n);
            if f == "liouvillian" {
                liouvillian(&m, &mut out, &mut work)?;
            } else {
                propagator(&m, r[0], &mut out, &mut work)?;
            }
        }
        "effective_hamiltonian" => effective_hamiltonian(&m, &mut out)?,
        "steady_state" => steady_state(&m, &mut out, &mut work)?,
        "evolve_exact" => evolve_exact(&m, &cm(&r[..2 * n]), r[2 * n], &mut out, &mut work)?,
        "evolve_rk4" => evolve_rk4(&m, &cm(&r[..2 * n]), r[2 * n], i[4], &mut out, &mut work)?,
        "evolve_adaptive" => {
            let tol = T::from_f64(if T::MANTISSA_DIGITS == 53 {
                1e-12
            } else {
                1e-5
            });
            evolve_adaptive(&m, &cm(&r[..2 * n]), r[2 * n], tol, &mut out, &mut work)?;
        }
        "jump_probabilities" => {
            let mut probabilities = vec![T::ZERO; i[3]];
            let total = jump_probabilities(&m, &cm(r), &mut probabilities)?;
            return Ok([vec![total], probabilities].concat());
        }
        "apply_jump" => {
            out = common::zeros(d);
            apply_jump(&m, i[4], &cm(r), &mut out)?;
        }
        "no_jump_evolve" => {
            out = common::zeros(d);
            let survival = no_jump_evolve(&m, &cm(&r[..2 * d]), r[2 * d], &mut out, &mut work)?;
            return Ok([vec![survival], common::flat(&out)].concat());
        }
        "jump_trajectory" => {
            out = common::zeros(d);
            let count = jump_trajectory(
                &m,
                &cm(&r[..2 * d]),
                r[2 * d],
                &r[2 * d + 1..],
                &mut out,
                &mut work,
            )?;
            return Ok([vec![T::from_usize(count)], common::flat(&out)].concat());
        }
        "evolve_rk4_driven" => evolve_rk4_driven(
            &m,
            &cm(&r[..2 * n]),
            r[2 * n],
            &cm(&r[2 * n + 1..=4 * n]),
            r[4 * n + 1],
            i[4],
            &mut out,
            &mut work,
        )?,
        other => return correlation_call(other, i, a),
    }
    Ok(common::flat(&out))
}
fn correlation_call<T: Float>(f: &str, i: &[usize], values: &[T]) -> Result<Vec<T>, Error> {
    use ricemath_lindblad::propagate::{correlation_series, two_time_correlation};
    let p = common::parts(i, values);
    let m = p.model()?;
    let n = i[0] * i[0];
    let r = &p.rest;
    let cm = common::cm::<T>;
    let (a, b, rho) = (cm(&r[..2 * n]), cm(&r[2 * n..4 * n]), cm(&r[4 * n..6 * n]));
    let mut work = common::zeros(4 * n * n + 2 * n);
    if f == "two_time_correlation" {
        return Ok(common::flat(&[two_time_correlation(
            &m,
            &a,
            &b,
            &rho,
            r[6 * n],
            &mut work,
        )?]));
    }
    assert_eq!(f, "correlation_series", "unknown function");
    let mut out = common::zeros(i[4]);
    correlation_series(&m, &a, &b, &rho, r[6 * n], &mut out, &mut work)?;
    Ok(common::flat(&out))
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
        assert_eq!(r.len(), 12, "fresh metadata columns");
        let scale = common::num(&r[5]);
        assert!(scale >= o.iter().fold(1.0_f64, |m, v| m.max(v.abs())));
        let precision = usize::from(T::MANTISSA_DIGITS != 53);
        let k = common::num(&r[6 + precision]);
        let method = common::num(&r[8 + precision]);
        let bound = (k * common::eps::<T>() + method) * scale;
        let err = y
            .iter()
            .zip(&o)
            .fold(0.0_f64, |m, (p, q)| m.max((p - q).abs()));
        assert_eq!(y.len(), o.len(), "{} output length", r[0]);
        assert!(
            common::within(err, bound),
            "{} error {err:e}, bound {bound:e}",
            r[0]
        );
        if r[4] != "-" {
            let x = common::nums(&r[4]);
            assert_eq!(x.len(), y.len(), "route X length");
            let ex = y
                .iter()
                .zip(&x)
                .fold(0.0_f64, |m, (p, q)| m.max((p - q).abs()));
            assert!(common::within(ex, bound), "route X {}", r[0]);
        }
    }
    all.len()
}
#[test]
fn fresh_points_f64() {
    assert_eq!(replay_fresh::<f64>(), rows().len());
}
#[test]
fn fresh_points_f32() {
    assert_eq!(replay_fresh::<f32>(), rows().len());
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
/// Largest route O fixture k for the spectral checks; bound is `K * eps * max(1, scale)`.
const K: f64 = 64.0;
fn bound(scale: f64) -> f64 {
    K * common::eps::<f64>() * scale.max(1.0)
}
fn near1(x: f64, y: f64) -> bool {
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
        assert!(w.iter().zip(&lone).all(|(p, q)| near1(*p, *q)));
        let scale = w.iter().fold(1.0_f64, |m, x| m.max(x.abs()));
        for k in 0..d {
            for r in 0..d {
                let av = entry(d, &a, &v, (r, k), false);
                assert!(common::within(
                    cdiff(av, v[r * d + k].scale(w[k])),
                    bound(scale)
                ));
                let g = entry(d, &v, &v, (r, k), true);
                assert!(near1(cdiff(g, C::real(f64::from(u8::from(r == k)))), 0.0));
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
    assert!(near1(ent(&p0), 0.0) && near1(ent(&plus), 0.0));
    assert!(near1(ent(&half), core::f64::consts::LN_2));
    let mut w = common::zeros::<f64>(16);
    let mut td = |x: &[C], y: &[C]| trace_distance(2, x, y, &mut w).unwrap();
    assert!(near1(td(&p0, &p1), 1.0) && near1(td(&p0, &p0), 0.0));
    let sigma = common::cm::<f64>(&[0.7, 0.0, 0.1, -0.2, 0.1, 0.2, 0.3, 0.0]);
    let t = td(&plus, &sigma);
    let mut fid = |x: &[C], y: &[C]| state_fidelity(2, x, y, &mut w).unwrap();
    let (f, g) = (fid(&p0, &plus), fid(&plus, &p0));
    assert!(near1(f, 0.5) && near1(f, g));
    assert!(near1(fid(&plus, &plus), 1.0) && near1(fid(&p0, &p1), 0.0));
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
    assert!(a.iter().zip(&b).all(|(p, q)| near1(cdiff(*p, *q), 0.0)));
    thermal_relax(0.9, 1.5, 0.3, -0.4, &rho, 0.7, &mut a).unwrap();
    assert!(near1((a[0] + a[3]).re, 1.0) && near1(a[1].re, a[2].re) && near1(a[1].im, -a[2].im));
    thermal_relax(0.9, 1.5, 0.3, 0.4, &rho, 200.0, &mut a).unwrap();
    assert!(near1(a[3].re, 0.375) && near1(a[1].re, 0.0) && near1(a[1].im, 0.0));
    let (mut xyz, mut back) = ([0.0_f64; 3], common::zeros::<f64>(4));
    bloch_vector(&rho, &mut xyz).unwrap();
    bloch_state(xyz[0], xyz[1], xyz[2], &mut back).unwrap();
    assert!(
        back.iter()
            .zip(&rho)
            .all(|(p, q)| near1(cdiff(*p, *q), 0.0))
    );
    bloch_state(0.3, -0.4, 0.5, &mut back).unwrap();
    bloch_vector(&back, &mut xyz).unwrap();
    assert!(near1(xyz[0], 0.3) && near1(xyz[1], -0.4) && near1(xyz[2], 0.5));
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

#[test]
fn fresh_artifact_shape_and_unique_inputs() {
    // Given the stored fresh rows, when their shape is checked, then each has 12 fields, 251 rows, 41 functions and no repeated input.
    let r = rows();
    assert_eq!(r.len(), 251);
    assert!(
        r.iter()
            .all(|x| x.len() == 12 && x[3].split(';').all(|v| v.parse::<f64>().is_ok()))
    );
    let mut names: Vec<&str> = r.iter().map(|x| x[0].as_str()).collect();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), 41);
    let mut keys: Vec<(&str, &str, &str)> = r
        .iter()
        .map(|x| (&x[0][..], &x[1][..], &x[2][..]))
        .collect();
    keys.sort_unstable();
    keys.dedup();
    assert_eq!(keys.len(), 251, "fresh inputs repeat");
}

#[test]
fn fresh_dynamics_inventory() {
    // Given the dynamics scope, when fresh rows are counted, then every named operation has O/X evidence.
    let all = rows();
    for name in [
        "lindblad_rhs",
        "liouvillian",
        "effective_hamiltonian",
        "propagator",
        "evolve_exact",
        "evolve_rk4",
        "evolve_adaptive",
        "steady_state",
        "normalize_ket",
        "jump_probabilities",
        "apply_jump",
        "no_jump_evolve",
        "jump_trajectory",
        "evolve_rk4_driven",
        "two_time_correlation",
        "correlation_series",
    ] {
        assert!(
            all.iter().any(|r| r[0] == name && r[4] != "-"),
            "missing O/X: {name}"
        );
    }
}

fn near<T: Float>(got: &[Complex<T>], want: &[Complex<T>], k: f64) {
    assert_eq!(got.len(), want.len());
    for (a, b) in got.iter().zip(want) {
        assert!(
            common::close(a.re, b.re, k) && common::close(a.im, b.im, k),
            "{a:?} versus {b:?}"
        );
    }
}
fn dynamics_identities<T: Float>() {
    use ricemath_lindblad::{Model, effective_hamiltonian, lindblad_rhs, liouvillian};
    // Given a complex driven dissipative qubit, when the generator and evolution act, then independent algebraic identities hold.
    let cm = common::cm::<T>;
    let h = cm(&common::args("-0.25;0;0.125;-0.0625;0.125;0.0625;0.25;0"));
    let jumps = cm(&common::args("0;0;1;0;0;0;0;0;0;0;0;0;1;0;0;0"));
    let rates = common::args::<T>("0.75;0.25");
    let m = Model::new(2, &h, &jumps, &rates).unwrap();
    let rho = cm(&common::args("0.375;0;0.125;-0.0625;0.125;0.0625;0.625;0"));
    let mut w = common::zeros(80);
    let mut rhs = common::zeros(4);
    let mut s = common::zeros(16);
    liouvillian(&m, &mut s, &mut w).unwrap();
    for column in 0..4 {
        let mut unit = common::zeros(4);
        unit[column] = Complex::one();
        lindblad_rhs(&m, &unit, &mut rhs, &mut w).unwrap();
        for row in 0..4 {
            near(&[s[row * 4 + column]], &[rhs[row]], 64.);
        }
    }
    lindblad_rhs(&m, &rho, &mut rhs, &mut w).unwrap();
    near(&[trace_of(2, &rhs).unwrap()], &[Complex::zero()], 64.);
    assert!(hermiticity_defect(2, &rhs).unwrap().to_f64() <= 64. * common::eps::<T>());
    for row in 0..4 {
        let action = (0..4).fold(Complex::zero(), |sum, k| sum + s[row * 4 + k] * rho[k]);
        near(&[action], &[rhs[row]], 64.);
    }
    let mut heff = common::zeros(4);
    effective_hamiltonian(&m, &mut heff).unwrap();
    for i in 0..2 {
        for j in 0..2 {
            let mut damping = Complex::zero();
            for k in 0..2 {
                for q in 0..2 {
                    damping = damping
                        + (jumps[k * 4 + q * 2 + i].conj() * jumps[k * 4 + q * 2 + j])
                            .scale(rates[k]);
                }
            }
            near(
                &[heff[i * 2 + j] - heff[j * 2 + i].conj()],
                &[damping.mul_neg_i()],
                64.,
            );
            near(
                &[(heff[i * 2 + j] + heff[j * 2 + i].conj()).scale(T::HALF)],
                &[h[i * 2 + j]],
                64.,
            );
        }
    }
}
fn evolution_identities<T: Float>() {
    use ricemath_lindblad::{
        Model, evolve_adaptive, evolve_exact, evolve_rk4, lindblad_rhs, propagator, steady_state,
    };
    let cm = common::cm::<T>;
    let h = cm(&common::args("-0.25;0;0.125;-0.0625;0.125;0.0625;0.25;0"));
    let jumps = cm(&common::args("0;0;1;0;0;0;0;0;0;0;0;0;1;0;0;0"));
    let rates = common::args::<T>("0.75;0.25");
    let m = Model::new(2, &h, &jumps, &rates).unwrap();
    let rho = cm(&common::args("0.375;0;0.125;-0.0625;0.125;0.0625;0.625;0"));
    let mut w = common::zeros(80);
    let mut rhs = common::zeros(4);
    let mut p = common::zeros(16);
    let mut p2 = common::zeros(16);
    propagator(&m, T::from_f64(0.25), &mut p, &mut w).unwrap();
    propagator(&m, T::from_f64(0.5), &mut p2, &mut w).unwrap();
    for i in 0..4 {
        for j in 0..4 {
            let sum = (0..4).fold(Complex::zero(), |v, k| v + p[i * 4 + k] * p[k * 4 + j]);
            near(&[sum], &[p2[i * 4 + j]], 256.);
        }
    }
    let mut ss = common::zeros(4);
    steady_state(&m, &mut ss, &mut w).unwrap();
    lindblad_rhs(&m, &ss, &mut rhs, &mut w).unwrap();
    near(&rhs, &common::zeros(4), 256.);
    near(&[trace_of(2, &ss).unwrap()], &[Complex::one()], 64.);
    assert!(hermiticity_defect(2, &ss).unwrap().to_f64() <= 256. * common::eps::<T>());
    let mut out = common::zeros(4);
    evolve_exact(&m, &ss, T::ONE, &mut out, &mut w).unwrap();
    near(&out, &ss, 256.);
    evolve_exact(&m, &rho, T::ONE, &mut out, &mut w).unwrap();
    near(&[trace_of(2, &out).unwrap()], &[Complex::one()], 256.);
    assert!(out[0].re >= T::ZERO && out[3].re >= T::ZERO);
    assert!((out[0].re * out[3].re - out[1].norm_sqr()).to_f64() >= -256. * common::eps::<T>());
    let exact = out.clone();
    let mut errors = Vec::new();
    for steps in [2, 4, 8] {
        evolve_rk4(&m, &rho, T::ONE, steps, &mut out, &mut w).unwrap();
        near(&[trace_of(2, &out).unwrap()], &[Complex::one()], 256.);
        errors.push(
            out.iter()
                .zip(&exact)
                .fold(0.0_f64, |v, (a, b)| v.max((*a - *b).abs().to_f64())),
        );
    }
    assert!(
        errors[0] > 10. * errors[1] && errors[1] > 8. * errors[2],
        "RK4 convergence {errors:?}"
    );
    let (loose, tight) = if T::MANTISSA_DIGITS == 53 {
        (1e-5, 1e-10)
    } else {
        (1e-3, 1e-5)
    };
    let a = evolve_adaptive(&m, &rho, T::ONE, T::from_f64(loose), &mut out, &mut w).unwrap();
    let b = evolve_adaptive(&m, &rho, T::ONE, T::from_f64(tight), &mut out, &mut w).unwrap();
    assert!(b >= a);
    let err = out
        .iter()
        .zip(&exact)
        .fold(0.0_f64, |v, (x, y)| v.max((*x - *y).abs().to_f64()));
    assert!(err <= 8. * tight);
    near(&[trace_of(2, &out).unwrap()], &[Complex::one()], 256.);
}
#[test]
fn generator_and_evolution_identities() {
    dynamics_identities::<f64>();
    dynamics_identities::<f32>();
    evolution_identities::<f64>();
    evolution_identities::<f32>();
}

fn drive_correlation_checks<T: Float>() {
    use ricemath_lindblad::propagate::{correlation_series, two_time_correlation};
    use ricemath_lindblad::rk4::evolve_rk4_driven;
    use ricemath_lindblad::{Model, evolve_rk4};
    // Given a mixing qubit, when drive reductions and regression identities are evaluated, then independent products and long-delay limits agree.
    let z = Complex::<T>::zero();
    let one = Complex::one();
    let h = [z; 4];
    let jump = [z, one, z, z];
    let rates = [T::ONE];
    let m = Model::new(2, &h, &jump, &rates).unwrap();
    let drive = [
        z,
        Complex::real(T::from_f64(0.125)),
        Complex::real(T::from_f64(0.125)),
        z,
    ];
    let rho = [Complex::real(T::HALF), z, z, Complex::real(T::HALF)];
    let mut out = [z; 5];
    let mut reference = [z; 4];
    let mut w = [z; 73];
    evolve_rk4_driven(&m, &h, -T::ONE, &rho, -T::HALF, 16, &mut out, &mut w).unwrap();
    evolve_rk4(&m, &rho, -T::HALF, 16, &mut reference, &mut w).unwrap();
    near(&out[..4], &reference, 1.);
    let combined = Model::new(2, &drive, &jump, &rates).unwrap();
    evolve_rk4_driven(&m, &drive, T::ZERO, &rho, T::ONE, 16, &mut out, &mut w).unwrap();
    evolve_rk4(&combined, &rho, T::ONE, 16, &mut reference, &mut w).unwrap();
    near(&out[..4], &reference, 1024.);
    near(&[trace_of(2, &out[..4]).unwrap()], &[one], 64.);
    near(&out[4..], &[z], 0.);
    assert_bad(
        evolve_rk4_driven(&m, &drive[..3], T::NAN, &[], T::NAN, 0, &mut [], &mut []),
        "h1",
    );
    assert_bad(
        evolve_rk4_driven(&m, &drive, T::NAN, &rho, T::ONE, 16, &mut out, &mut w),
        "omega",
    );
    assert_bad(
        evolve_rk4_driven(&m, &drive, T::ONE, &rho, T::ONE, 16, &mut out, &mut w[..19]),
        "work",
    );
    let a = [one, Complex::real(T::HALF), z, z];
    let b = [one, z, z, one];
    let mut series = [z; 4];
    correlation_series(&m, &a, &b, &rho, T::HALF, &mut series, &mut w).unwrap();
    near(&series[..1], &[expectation(2, &a, &rho).unwrap()], 64.);
    for (i, sample) in series.iter().enumerate() {
        let scalar =
            two_time_correlation(&m, &a, &b, &rho, T::from_usize(i) * T::HALF, &mut w).unwrap();
        near(&[*sample], &[scalar], 256.);
    }
    let twice = a.map(|v| v.scale(T::TWO));
    let value = two_time_correlation(&m, &twice, &b, &rho, T::HALF, &mut w).unwrap();
    near(&[value], &[series[1].scale(T::TWO)], 256.);
    let value = two_time_correlation(&m, &a, &b, &rho, T::from_f64(32.), &mut w).unwrap();
    near(&[value], &[one], 512.);
    correlation_series(&m, &a, &b, &rho, T::ZERO, &mut series, &mut w).unwrap();
    near(&series, &[series[0]; 4], 0.);
    assert_bad(
        two_time_correlation(&m, &a[..3], &[], &[], -T::ONE, &mut []),
        "a",
    );
    assert_bad(
        two_time_correlation(&m, &a, &b[..3], &[], -T::ONE, &mut []),
        "b",
    );
    assert_bad(
        two_time_correlation(&m, &a, &b, &rho[..3], -T::ONE, &mut []),
        "rho",
    );
    for time in [-T::ONE, T::NAN, T::INFINITY] {
        assert_bad(two_time_correlation(&m, &a, &b, &rho, time, &mut w), "tau");
    }
    assert_bad(
        two_time_correlation(&m, &a, &b, &rho, T::ZERO, &mut w[..71]),
        "work",
    );
    assert_bad(
        correlation_series(&m, &a, &b, &rho, T::ZERO, &mut [], &mut w),
        "out",
    );
}
#[test]
fn periodic_drive_and_correlation_identities_and_edges() {
    drive_correlation_checks::<f64>();
    drive_correlation_checks::<f32>();
}

fn survival_checks<T: Float>() {
    use ricemath_lindblad::{
        Model, apply_jump, jump_probabilities, jump_trajectory, no_jump_evolve,
    };
    // Given an excited damped qubit, when survival is sampled, then its exponential and ensemble projector bounds hold.
    let z = Complex::<T>::zero();
    let one = Complex::one();
    let h = [z; 4];
    let jumps = [z, one, z, z];
    let rates = [T::ONE];
    let m = Model::new(2, &h, &jumps, &rates).unwrap();
    let psi = [z, one];
    let mut out = [z; 2];
    let mut w = [z; 20];
    let mut previous = T::ONE;
    for time in [0., 0.125, 0.5, 1., 4.] {
        let survival = no_jump_evolve(&m, &psi, T::from_f64(time), &mut out, &mut w).unwrap();
        assert!(survival <= previous);
        assert!(common::close(survival, T::from_f64(libm::exp(-time)), 128.));
        previous = survival;
    }
    let mut weights = [T::ZERO];
    let total = jump_probabilities(&m, &psi, &mut weights).unwrap();
    assert!(common::close(total, T::ONE, 32.));
    apply_jump(&m, 0, &psi, &mut out).unwrap();
    near(&out, &[one, z], 32.);
    // N=128 independent uniform probes: Hoeffding's 99% bound sqrt(ln(200)/(2N)), fixed before sampling.
    let mut seed = 0x913a_1257_u32;
    let mut excited = 0.;
    for _ in 0..128 {
        let mut uniforms = [T::ZERO; 3];
        for u in &mut uniforms {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            *u = T::from_f64((f64::from(seed >> 8) + 0.5) / 16_777_216.);
        }
        let count = jump_trajectory(&m, &psi, T::ONE, &uniforms, &mut out, &mut w).unwrap();
        assert!(count <= 1);
        assert!(common::close(
            out.iter().fold(T::ZERO, |s, v| s + v.norm_sqr()),
            T::ONE,
            128.
        ));
        excited += out[1].norm_sqr().to_f64();
    }
    assert!((excited / 128. - libm::exp(-1.)).abs() <= libm::sqrt(libm::log(200.) / 256.));
    // Equal cumulative weights select the second channel (strict >) at an exactly representable half.
    let reset = [z, one, z, z, z, z, z, one];
    let equal_rates = [T::HALF, T::HALF];
    let two = Model::new(2, &h, &reset, &equal_rates).unwrap();
    let count = jump_trajectory(
        &two,
        &psi,
        T::ONE,
        &[T::from_f64(0.75), T::HALF, T::from_f64(0.01)],
        &mut out,
        &mut w,
    )
    .unwrap();
    assert_eq!(count, 1);
    near(&out, &psi, 128.);
}
#[test]
fn survival_jump_decisions_and_ensemble() {
    survival_checks::<f64>();
    survival_checks::<f32>();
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

/// A fresh or fixture input, with its arguments on the f32 grid as bit patterns.
fn input_key(function: &str, ints: &str, args: &str) -> (String, String, Vec<u32>) {
    let bits = if args == "-" {
        vec![]
    } else {
        common::args::<f32>(args)
            .iter()
            .map(|v| v.to_bits())
            .collect()
    };
    (function.to_owned(), ints.to_owned(), bits)
}

/// Keys of tests/data: its ints also carry lengths, so keep the arguments, else the dimension.
fn later_fixture_keys() -> std::collections::HashSet<(String, String, Vec<u32>)> {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data");
    let mut keys = std::collections::HashSet::new();
    for entry in std::fs::read_dir(dir).expect("tests/data") {
        let text = std::fs::read_to_string(entry.expect("entry").path()).expect("data file");
        let mut lines = text
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty());
        let header: Vec<&str> = lines.next().expect("header").split('\t').collect();
        let col = |name: &str| header.iter().position(|h| *h == name).expect("column");
        let (f, i, a) = (col("function"), col("ints"), col("args"));
        for line in lines {
            let row: Vec<&str> = line.split('\t').collect();
            let first = row[i].split(';').next().unwrap_or("");
            let (name, mut d, args) = input_key(row[f], first, row[a]);
            if !args.is_empty() {
                d.clear();
            }
            keys.insert((name, d, args));
        }
    }
    keys
}

#[test]
fn fresh_inputs_are_excluded_from_every_fixture_set() {
    // Given every fixture file, when fresh inputs are compared on the f32 grid, then none is shared.
    let mut seen = std::collections::HashSet::new();
    for text in [
        include_str!("fixtures/values.tsv"),
        include_str!("fixtures/values_f32.tsv"),
    ] {
        let mut lines = text
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty());
        let header: Vec<&str> = lines.next().expect("header").split('\t').collect();
        let col = |name: &str| header.iter().position(|h| *h == name).expect("column");
        let (f, i, a) = (col("function"), col("ints"), col("args"));
        for line in lines {
            let row: Vec<&str> = line.split('\t').collect();
            seen.insert(input_key(row[f], row[i], row[a]));
        }
    }
    assert!(!seen.is_empty());
    let later = later_fixture_keys();
    assert!(later.len() > 100);
    for r in rows() {
        let (f, mut d, args) = input_key(&r[0], &r[1], &r[2]);
        if !args.is_empty() {
            d.clear();
        }
        assert!(
            !later.contains(&(f, d, args)),
            "tests/data input reused: {}",
            r[0]
        );
        assert!(
            !seen.contains(&input_key(&r[0], &r[1], &r[2])),
            "fixture input reused: {}",
            r[0]
        );
    }
}

#[test]
fn fresh_rows_follow_route_and_bound_policy() {
    // Given the fresh rows, when routes and bound columns are read, then each has O, X and only declared constants.
    for r in rows() {
        assert!(r[3] != "-" && r[4] != "-", "missing O or X: {}", r[0]);
        let (o, x) = (common::nums(&r[3]), common::nums(&r[4]));
        let scale = common::num(&r[5]);
        assert_eq!(o.len(), x.len(), "O/X length: {}", r[0]);
        for (v, w) in o.iter().zip(&x) {
            assert!(
                (v - w).abs() <= 512.0 * f64::EPSILON * scale,
                "O/X: {}",
                r[0]
            );
        }
        for k in [&r[6], &r[7]] {
            assert!(k == "128" || k == "512", "undeclared k: {}", r[0]);
        }
        let methods = [common::num(&r[8]), common::num(&r[9])];
        let want: [f64; 2] = if r[0] == "evolve_adaptive" {
            [8e-12, 8e-5]
        } else {
            [0.0, 0.0]
        };
        assert_eq!(
            methods.map(f64::to_bits),
            want.map(f64::to_bits),
            "{}",
            r[0]
        );
    }
}

/// Every constant and method of the sealed trait, at exactly representable points.
fn float_usage<T: Float>() {
    let (one, two, four) = (T::ONE, T::TWO, T::from_u32(4));
    assert!(T::ZERO + T::HALF * two == one && T::NAN.is_nan() && !T::INFINITY.is_finite());
    assert!(one + T::EPSILON > one && T::MAX.is_finite() && T::MIN_POSITIVE > T::ZERO);
    assert!(T::MANTISSA_DIGITS == 24 || T::MANTISSA_DIGITS == 53);
    assert!((-two).abs() == two && one.min(two) == one && one.max(two) == two);
    assert!(four.sqrt() == two && T::from_u32(3).hypot(four) == T::from_u32(5));
    assert!(T::ZERO.exp() == one && T::ZERO.exp_m1() == T::ZERO);
    assert!(T::ZERO.sin() == T::ZERO && T::ZERO.cos() == one && one.ln() == T::ZERO);
    assert!(four.log2() == two && two.powf(two) == four);
    assert!(four.exponent() == 3 && one.scale_pow2(2) == four);
    assert!(!one.is_nan() && one.is_finite() && T::from_usize(2) == two);
    assert!(T::from_f64(0.5) == T::HALF && T::HALF.to_f64().to_bits() == 0.5_f64.to_bits());
}

fn support_usage<T: Float>() {
    let (z, one) = (Complex::<T>::zero(), Complex::<T>::one());
    let two = Complex::real(T::from_u32(2));
    let i = Complex::new(T::ZERO, T::from_usize(1));
    assert!(one + z == one && two - one == one && one * two == two);
    assert!(
        two / Complex::real(T::from_u32(2)) == one && -(-one) == one && z == Complex::default()
    );
    assert!(i.conj() == -i && i.mul_neg_i() == one);
    assert!(two.scale(T::from_f64(0.5)) == one && two.div_real(two.re) == one);
    assert!(two.is_finite() && common::close(two.norm_sqr(), T::from_u32(4), 0.0));
    assert!(two.abs() == two.re && two.max_part() == two.re);

    let h = [z; 4];
    let jumps = [z, one, z, z];
    let rates = [T::from_u32(2)];
    let model = ricemath_lindblad::Model::new(2, &h, &jumps, &rates).expect("model");
    assert_eq!((model.dim(), model.jump_count()), (2, 1));
    assert!(model.hamiltonian() == h && model.jump(0) == jumps && model.rate(0) == rates[0]);
    assert!(model.jump(1).is_empty() && model.rate(1) == T::ZERO);
    float_usage::<T>();
}

#[test]
fn public_support_api_usage() {
    // Given the public support items, when each is used from outside the crate, then it compiles and behaves.
    support_usage::<f64>();
    support_usage::<f32>();
    assert_eq!(ricemath_lindblad::MAX_DIM, 16);
    assert_eq!(ricemath_lindblad::MAX_SUPER, 256);
    assert_eq!(ricemath_lindblad::VERSION, env!("CARGO_PKG_VERSION"));
    let bad = Error::InvalidInput {
        name: "d",
        reason: "r",
    };
    let none = Error::NoValue { reason: "r" };
    let as_std: &dyn core::error::Error = &bad;
    assert_eq!(as_std.to_string(), "invalid input d: r");
    assert_eq!(none.to_string(), "no value: r");
    assert!(bad != none && format!("{none:?}").contains("NoValue"));
}

#[test]
fn public_functions_have_doc_evidence_or_finding() {
    // Given every public module function, when its doc comment is read, then it has Errors and an example, or F3 names it.
    let sources = [
        include_str!("../src/adaptive.rs"),
        include_str!("../src/expm.rs"),
        include_str!("../src/generator.rs"),
        include_str!("../src/jumps.rs"),
        include_str!("../src/observe.rs"),
        include_str!("../src/operators.rs"),
        include_str!("../src/propagate.rs"),
        include_str!("../src/qubit.rs"),
        include_str!("../src/rk4.rs"),
        include_str!("../src/steady.rs"),
        include_str!("../src/trajectory.rs"),
    ];
    let report = include_str!("../docs/sverif/report.md");
    let finding = report
        .lines()
        .find(|line| line.starts_with("F3, OPEN, grade C: no example"))
        .expect("finding F3");
    let mut total = 0;
    for source in sources {
        let mut doc = String::new();
        for line in source.lines() {
            if let Some(text) = line.strip_prefix("///") {
                doc.push_str(text);
                doc.push('\n');
            } else if let Some(rest) = line.strip_prefix("pub fn ") {
                let name = rest.split(['<', '(']).next().unwrap_or("");
                total += 1;
                assert!(doc.contains("# Errors"), "no Errors section: {name}");
                assert!(
                    doc.contains("```") || finding.contains(&format!("`{name}`")),
                    "no example and not in F3: {name}"
                );
                doc.clear();
            } else if !line.starts_with("#[") {
                doc.clear();
            }
        }
    }
    assert_eq!(total, 41);
}

#[test]
fn root_exports_compile() {
    // Given the original 25 functions of the plan, when each is imported from the crate root, then it compiles (D1.2).
    use ricemath_lindblad::{
        apply_jump, coherent_ket, complex_expm, create, destroy, driven_qubit_steady_state,
        effective_hamiltonian, evolve_adaptive, evolve_exact, evolve_rk4, expectation,
        hermiticity_defect, jump_probabilities, jump_trajectory, lindblad_rhs, liouvillian,
        no_jump_evolve, normalize_ket, number_operator, propagator, purity_of, qubit_relaxation,
        steady_state, thermal_state, trace_of,
    };
    // A function item has no size; naming each one is the compile check.
    let sizes = [
        size_of_val(&apply_jump::<f64>),
        size_of_val(&coherent_ket::<f64>),
        size_of_val(&complex_expm::<f64>),
        size_of_val(&create::<f64>),
        size_of_val(&destroy::<f64>),
        size_of_val(&driven_qubit_steady_state::<f64>),
        size_of_val(&effective_hamiltonian::<f64>),
        size_of_val(&evolve_adaptive::<f64>),
        size_of_val(&evolve_exact::<f64>),
        size_of_val(&evolve_rk4::<f64>),
        size_of_val(&expectation::<f64>),
        size_of_val(&hermiticity_defect::<f64>),
        size_of_val(&jump_probabilities::<f64>),
        size_of_val(&jump_trajectory::<f64>),
        size_of_val(&lindblad_rhs::<f64>),
        size_of_val(&liouvillian::<f64>),
        size_of_val(&no_jump_evolve::<f64>),
        size_of_val(&normalize_ket::<f64>),
        size_of_val(&number_operator::<f64>),
        size_of_val(&propagator::<f64>),
        size_of_val(&purity_of::<f64>),
        size_of_val(&qubit_relaxation::<f64>),
        size_of_val(&steady_state::<f64>),
        size_of_val(&thermal_state::<f64>),
        size_of_val(&trace_of::<f64>),
    ];
    assert_eq!(sizes, [0; 25]);
}

#[test]
fn public_item_doc_gaps_are_all_in_findings() {
    // Given each public item's doc comment, when units, f32 rule, provenance and example are screened, then a gap is named in its finding (D6).
    let sources = [
        include_str!("../src/lib.rs"),
        include_str!("../src/types.rs"),
        include_str!("../src/error.rs"),
        include_str!("../src/float.rs"),
        include_str!("../src/complex.rs"),
        include_str!("../src/model.rs"),
        include_str!("../src/adaptive.rs"),
        include_str!("../src/expm.rs"),
        include_str!("../src/generator.rs"),
        include_str!("../src/jumps.rs"),
        include_str!("../src/observe.rs"),
        include_str!("../src/operators.rs"),
        include_str!("../src/propagate.rs"),
        include_str!("../src/qubit.rs"),
        include_str!("../src/rk4.rs"),
        include_str!("../src/steady.rs"),
        include_str!("../src/trajectory.rs"),
    ];
    let report = include_str!("../docs/sverif/report.md");
    let finding = |id: &str| {
        let start = format!("{id}, OPEN, grade C:");
        report
            .lines()
            .find(|l| l.starts_with(&start))
            .unwrap_or_else(|| panic!("finding {id}"))
    };
    let screens: [(&str, &[&str]); 4] = [
        ("F7", &["unit", "dimensionless", "hbar"]),
        ("F8", &["f32", "single precision"]),
        ("F5", &["Reference", "Citation", "no text"]),
        ("F9", &["```"]),
    ];
    let mut items = 0;
    for source in sources {
        let mut doc = String::new();
        for line in source.lines().map(str::trim) {
            if let Some(text) = line.strip_prefix("///") {
                doc.push_str(text);
                doc.push('\n');
                continue;
            }
            let item = [
                "pub const fn ",
                "pub fn ",
                "pub struct ",
                "pub enum ",
                "pub trait ",
                "pub const ",
            ]
            .iter()
            .find_map(|p| line.strip_prefix(p));
            if let Some(rest) = item {
                let name = rest.split(['<', '(', ':', ' ']).next().unwrap_or("");
                // The private `Sealed` supertrait is not part of the public surface.
                if name != "Sealed" {
                    items += 1;
                    for (id, words) in screens {
                        assert!(
                            words.iter().any(|w| doc.contains(w))
                                || finding(id).contains(&format!("`{name}`"))
                                || finding(id).contains("every public item"),
                            "{id} does not name {name}"
                        );
                    }
                }
            }
            if !line.starts_with("#[") {
                doc.clear();
            }
        }
    }
    assert!(items >= 60, "only {items} public items found");
}

fn worst(got: &[f64], want: &[f64]) -> f64 {
    assert_eq!(got.len(), want.len(), "route length");
    got.iter()
        .zip(want)
        .fold(0.0_f64, |m, (p, q)| m.max((p - q).abs()))
}
fn wide<T: Float>(z: &[Complex<T>]) -> Vec<f64> {
    common::flat(z).iter().map(|v| v.to_f64()).collect()
}
/// Bound of a route row in the precision `T`.
fn route_bound<T: Float>(r: &[String]) -> f64 {
    let p = usize::from(T::MANTISSA_DIGITS != 53);
    (common::num(&r[6 + p]) * common::eps::<T>() + common::num(&r[8 + p])) * common::num(&r[5])
}
fn adaptive_replay<T: Float>() {
    for r in route_rows("route_adaptive") {
        let ints = common::ints(&r[1]);
        let a = common::args::<T>(&r[2]);
        let p = common::parts(&ints, &a);
        let m = p.model().unwrap();
        let n = ints[0] * ints[0];
        let (mut out, mut work) = (common::zeros::<T>(n), common::zeros::<T>(12 * n));
        let (t, tol) = (p.rest[2 * n], p.rest[2 * n + 1]);
        let rho = common::cm::<T>(&p.rest[..2 * n]);
        let count = ricemath_lindblad::evolve_adaptive(&m, &rho, t, tol, &mut out, &mut work);
        let (o, x) = (common::nums(&r[3]), common::nums(&r[4]));
        for want in [o, x] {
            assert_eq!(
                T::from_usize(count.unwrap()).to_f64().to_bits(),
                want[0].to_bits(),
                "accepted steps"
            );
            assert!(common::within(
                worst(&wide(&out), &want[1..]),
                route_bound::<T>(&r)
            ));
        }
    }
}
#[test]
fn adaptive_controller_matches_independent_replay() {
    // D2.7: given generated tableau and controller replays, the accepted count and state agree.
    adaptive_replay::<f64>();
    adaptive_replay::<f32>();
}
fn steady_replay<T: Float>() {
    for r in route_rows("route_steady") {
        let ints = common::ints(&r[1]);
        let a = common::args::<T>(&r[2]);
        let m = common::parts(&ints, &a);
        let n = ints[0] * ints[0];
        let (mut out, mut work) = (common::zeros::<T>(n), common::zeros::<T>(n * n + n));
        ricemath_lindblad::steady_state(&m.model().unwrap(), &mut out, &mut work).unwrap();
        for want in [common::nums(&r[3]), common::nums(&r[4])] {
            assert!(common::within(
                worst(&wide(&out), &want),
                route_bound::<T>(&r)
            ));
        }
    }
}
#[test]
fn steady_state_matches_null_eigenvector_route() {
    // D2.8: given generated normalized null eigenvectors, the bordered solve agrees.
    steady_replay::<f64>();
    steady_replay::<f32>();
}
fn jacobi_replay<T: Float>() {
    for r in route_rows("route_jacobi") {
        let d = common::ints(&r[1])[0];
        let a = common::cm::<T>(&common::args::<T>(&r[2]));
        let (mut values, mut vectors) = (vec![T::ZERO; d], common::zeros::<T>(d * d));
        let mut work = common::zeros::<T>(d * d);
        hermitian_eigensystem(d, &a, &mut values, &mut vectors, &mut work).unwrap();
        let got: Vec<f64> = values.iter().map(|v| v.to_f64()).collect();
        let o = common::nums(&r[3]);
        let half = d + 2 * d * d;
        assert_eq!(o.len(), 2 * half);
        // The first block stops at the f64 eps, the second at the f32 eps.
        let own = &o[if T::MANTISSA_DIGITS == 53 { 0 } else { half }..][..half];
        let bound = route_bound::<T>(&r);
        assert!(common::within(worst(&got, &own[..d]), bound), "{}", r[2]);
        assert!(common::within(worst(&got, &common::nums(&r[4])), bound));
        assert!(
            common::within(worst(&wide(&vectors), &own[d..]), bound),
            "{}",
            r[2]
        );
    }
}
#[test]
fn jacobi_stopping_rule_matches_independent_replay() {
    // D2.14: given generated Jacobi replays, including both sides of the stop threshold, eigenpairs agree.
    jacobi_replay::<f64>();
    jacobi_replay::<f32>();
}

fn no_value<T>(e: Result<T, Error>, why: &str) {
    assert!(
        matches!(e.err(), Some(Error::NoValue { reason }) if reason == why),
        "want NoValue: {why}"
    );
}
fn overflows<T>(e: Result<T, Error>) {
    assert!(matches!(e.err(), Some(Error::NoValue { .. })));
}
fn re<T: Float>(v: &[f64]) -> Vec<Complex<T>> {
    v.iter().map(|&x| Complex::real(T::from_f64(x))).collect()
}
fn bits(z: &[Complex<f64>]) -> Vec<(u64, u64)> {
    z.iter().map(|v| (v.re.to_bits(), v.im.to_bits())).collect()
}
#[test]
fn edge_float_input_classes() {
    // D3.1: each class replaces one argument of an otherwise valid call.
    let rho = re::<f64>(&[0.5, 0.0, 0.0, 0.5]);
    let mut out = common::zeros::<f64>(4);
    let tiny = f64::from_bits(1);
    for v in [0.0, -0.0, tiny, f64::MAX] {
        // Nonnegative arguments: a value or a NoValue, never an invalid input.
        for r in [
            relax(v, 0.0, 0.0, &rho, 1.0, &mut out),
            relax(0.0, v, 0.0, &rho, 1.0, &mut out),
            relax(0.0, 0.0, 0.0, &rho, v, &mut out),
            thermal_relax(v, 0.0, 0.0, 0.0, &rho, 1.0, &mut out),
            thermal_relax(0.0, v, 0.0, 0.0, &rho, 1.0, &mut out),
            thermal_relax(0.0, 0.0, v, 0.0, &rho, 1.0, &mut out),
            thermal_relax(0.0, 0.0, 0.0, 0.0, &rho, v, &mut out),
        ] {
            assert!(!matches!(r, Err(Error::InvalidInput { .. })), "{v}: {r:?}");
        }
    }
    for v in [-1.0, -f64::MAX, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_bad(relax(v, 0.0, 0.0, &rho, 1.0, &mut out), "gamma1");
        assert_bad(relax(0.0, v, 0.0, &rho, 1.0, &mut out), "gamma_phi");
        assert_bad(relax(0.0, 0.0, 0.0, &rho, v, &mut out), "t");
        assert_bad(thermal_relax(0.0, v, 0.0, 0.0, &rho, 1.0, &mut out), "nbar");
        assert_bad(thermal_state(2, v, &mut out), "nbar");
    }
    for v in [-f64::MAX, -1.0, -tiny, -0.0, tiny, f64::MAX] {
        bloch_state(v, 0.0, 0.0, &mut out).unwrap();
        assert!(out.iter().all(|z| z.re.is_finite() && z.im.is_finite()));
    }
    for v in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_bad(bloch_state(v, 0.0, 0.0, &mut out), "x");
        assert_bad(relax(0.0, 0.0, v, &rho, 1.0, &mut out), "omega");
        let mut bad = rho.clone();
        bad[1].im = v;
        assert_bad(trace_of(2, &bad), "a");
    }
}
#[test]
fn edge_dimensions() {
    // D3.2: 1 and the limit are accepted; 0, limit + 1 and usize::MAX are named.
    use ricemath_lindblad::{Model, normalize_ket};
    let mut big = common::zeros::<f64>(256);
    let one = re::<f64>(&[1.0]);
    for f in [destroy::<f64>, create, number_operator, spin_z, spin_x] {
        f(1, &mut big).unwrap();
        f(16, &mut big).unwrap();
        for d in [0, 17, usize::MAX] {
            assert_bad(f(d, &mut big), "d");
        }
    }
    for d in [0, 17, usize::MAX] {
        assert_bad(trace_of(d, &big), "d");
        assert_bad(purity_of(d, &big), "d");
        assert_bad(normalize_ket(d, &one, &mut [Complex::zero()]), "d");
        assert_bad(Model::<f64>::new(d, &[], &[], &[]), "d");
    }
    for n in [0, 257, usize::MAX] {
        assert_bad(complex_expm(n, &one, 1.0, &mut big, &mut []), "n");
    }
}
fn model_and_hermitian<T: Float>() {
    // D3.3 and D3.4.
    use ricemath_lindblad::Model;
    let h = re::<T>(&[1.0, 0.0, 0.0, 1.0]);
    let l = re::<T>(&[0.0, 1.0, 0.0, 0.0]);
    let none: [T; 0] = [];
    assert_eq!(Model::new(2, &h, &[], &none).unwrap().jump_count(), 0);
    Model::new(2, &h, &l, &[T::ZERO]).unwrap();
    assert_bad(Model::new(2, &h[..3], &[], &none), "h");
    assert_bad(Model::new(2, &[&h[..], &h[..]].concat(), &[], &none), "h");
    assert_bad(Model::new(2, &h, &l[..3], &[T::ONE]), "jumps");
    assert_bad(Model::new(2, &h, &l, &none), "jumps");
    for rate in [-T::ONE, T::NAN, T::INFINITY] {
        assert_bad(Model::new(2, &h, &l, &[rate]), "rates");
    }
    let limit = T::from_f64(64.0) * T::EPSILON;
    for (factor, ok) in [(T::HALF, true), (T::ONE, true), (T::TWO, false)] {
        let mut upper = h.clone();
        upper[1].re = limit * factor;
        let mut diagonal = h.clone();
        diagonal[0].im = limit * factor;
        for a in [upper, diagonal] {
            let mut values = [T::ZERO; 2];
            let r = hermitian_eigenvalues(2, &a, &mut values, &mut common::zeros(4));
            if ok {
                r.unwrap();
                // The lower triangle and the real diagonal give exactly the identity.
                assert!(values.iter().all(|v| common::close(*v, T::ONE, 0.0)));
            } else {
                assert_bad(r, "a");
            }
        }
    }
}
#[test]
fn edge_model_and_hermitian_threshold() {
    model_and_hermitian::<f64>();
    model_and_hermitian::<f32>();
}
#[test]
fn edge_buffers_and_argument_order() {
    // D3.5, D3.6: one-short buffers, untouched tails, the first fault wins.
    use ricemath_lindblad::{Model, jump_trajectory, no_jump_evolve, steady_state};
    let h = re::<f64>(&[0.0; 4]);
    let l = re::<f64>(&[0.0, 1.0, 0.0, 0.0]);
    let m = Model::new(2, &h, &l, &[1.0]).unwrap();
    let psi = re::<f64>(&[1.0, 0.0]);
    let mark = Complex::real(7.0);
    let (mut out, mut w) = ([mark; 6], [mark; 32]);
    steady_state(&m, &mut out, &mut w).unwrap();
    assert_eq!(bits(&out[4..]), bits(&[mark; 2]));
    assert_eq!(bits(&w[20..]), bits(&[mark; 12]));
    assert_bad(steady_state(&m, &mut out[..3], &mut w), "out");
    assert_bad(steady_state(&m, &mut out, &mut w[..19]), "work");
    out = [mark; 6];
    no_jump_evolve(&m, &psi, 1.0, &mut out, &mut w).unwrap();
    assert_eq!(bits(&out[2..]), bits(&[mark; 4]));
    assert_bad(no_jump_evolve(&m, &psi, 1.0, &mut out[..1], &mut w), "out");
    let short = no_jump_evolve(&m, &psi, 1.0, &mut out, &mut w[..15]);
    assert_bad(short, "work");
    let short = jump_trajectory(&m, &psi, 1.0, &[0.5], &mut out, &mut w[..19]);
    assert_bad(short, "work");
    assert_bad(no_jump_evolve(&m, &psi[..1], -1.0, &mut [], &mut []), "psi");
    assert_bad(no_jump_evolve(&m, &psi, -1.0, &mut [], &mut []), "t");
    assert_bad(relax(-1.0, -1.0, 0.0, &h, -1.0, &mut []), "gamma1");
}
#[test]
fn edge_oscillator_and_expm() {
    // D3.7, D3.8.
    let above = Complex::real(64.0_f64.next_up());
    assert_bad(coherent_ket(16, above, &mut common::zeros(16)), "alpha");
    let above = Complex::real(64.0_f32.next_up());
    assert_bad(coherent_ket(16, above, &mut common::zeros(16)), "alpha");
    for nbar in [1.0e30, f64::MAX] {
        let mut rho = common::zeros::<f64>(16);
        thermal_state(4, nbar, &mut rho).unwrap();
        assert!((0..4).all(|k| common::close(rho[5 * k].re, 0.25, 8.0)));
    }
    let mut rho = common::zeros::<f32>(16);
    thermal_state(4, f32::MAX, &mut rho).unwrap();
    assert!(common::close(rho[0].re, 0.25, 8.0));
    let (mut out, mut work) = ([Complex::<f64>::zero()], [Complex::zero(); 2]);
    let a = re::<f64>(&[100.0]);
    complex_expm(1, &a, f64::from_bits(1), &mut out, &mut work).unwrap();
    assert!(common::close(out[0].re, 1.0, 1.0));
    complex_expm(1, &a, -1.0, &mut out, &mut work).unwrap();
    assert!(common::close(out[0].re, libm::exp(-100.0), 512.0));
    complex_expm(1, &a, 1.0, &mut out, &mut work).unwrap();
    assert!(out[0].re.is_finite() && out[0].re > 1.0e43);
    let (mut out, mut work) = ([Complex::<f32>::zero()], [Complex::zero(); 2]);
    overflows(complex_expm(1, &re(&[100.0]), 1.0, &mut out, &mut work));
}
#[test]
fn edge_rk4_limits() {
    // D3.9.
    use ricemath_lindblad::{Model, evolve_rk4};
    let h = re::<f64>(&[0.5]);
    let m = Model::new(1, &h, &[], &[]).unwrap();
    let rho = re::<f64>(&[1.0]);
    let mut out = [Complex::zero()];
    let mut w = common::zeros::<f64>(16);
    for steps in [1, 1_048_576] {
        evolve_rk4(&m, &rho, -1.0, steps, &mut out, &mut w).unwrap();
        assert!(common::close(out[0].re, 1.0, 4.0));
    }
    for steps in [0, 1_048_577] {
        let r = evolve_rk4(&m, &rho, 1.0, steps, &mut out, &mut w);
        assert_bad(r, "steps");
    }
}
#[test]
fn edge_adaptive_tolerances() {
    // D3.10: endpoints and neighbours.
    use ricemath_lindblad::{Model, evolve_adaptive};
    let h = re::<f64>(&[0.5]);
    let m = Model::new(1, &h, &[], &[]).unwrap();
    let rho = re::<f64>(&[1.0]);
    let mut out = [Complex::zero()];
    let mut w = common::zeros::<f64>(16);
    let (lo, hi) = (64.0 * f64::EPSILON, 0.0625);
    for tol in [lo, hi] {
        let n = evolve_adaptive(&m, &rho, 0.0, tol, &mut out, &mut w).unwrap();
        assert_eq!(n, 0);
        assert_eq!(bits(&out), bits(&rho));
        evolve_adaptive(&m, &rho, 1.0, tol, &mut out, &mut w).unwrap();
    }
    for tol in [lo.next_down(), hi.next_up()] {
        let r = evolve_adaptive(&m, &rho, 1.0, tol, &mut out, &mut w);
        assert_bad(r, "tol");
    }
    assert_bad(evolve_adaptive(&m, &rho, -1.0, hi, &mut out, &mut w), "t");
}
#[test]
fn edge_adaptive_attempt_limit() {
    // D3.10.
    use ricemath_lindblad::{Model, evolve_adaptive};
    let hi = 0.0625;
    // A decay rate of 2^30 holds h near 3 / rate: more than 100000 attempts to t = 1.
    let zero = re::<f64>(&[0.0; 4]);
    let l = re::<f64>(&[0.0, 1.0, 0.0, 0.0]);
    let stiff = Model::new(2, &zero, &l, &[1_073_741_824.0]).unwrap();
    let excited = re::<f64>(&[0.0, 0.0, 0.0, 1.0]);
    let (mut state, mut work) = (common::zeros::<f64>(4), common::zeros::<f64>(48));
    no_value(
        evolve_adaptive(&stiff, &excited, 1.0, hi, &mut state, &mut work),
        "the step limit was reached",
    );
}
#[test]
fn edge_steady_pivot() {
    // D3.11: a zero generator and a rate under the pivot threshold have no unique state.
    use ricemath_lindblad::{Model, steady_state};
    let zero = re::<f64>(&[0.0; 4]);
    let l = re::<f64>(&[0.0, 1.0, 0.0, 0.0]);
    let (mut out, mut w) = (common::zeros::<f64>(4), common::zeros::<f64>(20));
    let why = "the steady state is not unique";
    let none = Model::new(2, &zero, &[], &[]).unwrap();
    no_value(steady_state(&none, &mut out, &mut w), why);
    let below = Model::new(2, &zero, &l, &[4.0 * f64::EPSILON]).unwrap();
    no_value(steady_state(&below, &mut out, &mut w), why);
    let above = Model::new(2, &zero, &l, &[1.0e-10]).unwrap();
    steady_state(&above, &mut out, &mut w).unwrap();
    assert!(common::close(out[0].re, 1.0, 8.0));
}
#[test]
fn edge_kets_and_jump_indices() {
    // D3.14, D3.15.
    use ricemath_lindblad::{Model, apply_jump, jump_probabilities, normalize_ket};
    let mut out = common::zeros::<f64>(2);
    for scale in [f64::from_bits(1), 1.0e-300, 1.0e300] {
        let norm = normalize_ket(2, &re(&[scale, 0.0]), &mut out).unwrap();
        assert_eq!(norm.to_bits(), scale.to_bits());
        assert!(common::close(out[0].re, 1.0, 1.0));
    }
    no_value(normalize_ket(2, &re(&[0.0, 0.0]), &mut out), "zero ket");
    let h = re::<f64>(&[0.0; 4]);
    let l = re::<f64>(&[0.0, 1.0, 0.0, 0.0]);
    let m = Model::new(2, &h, &l, &[0.0]).unwrap();
    let ground = re::<f64>(&[1.0, 0.0]);
    no_value(apply_jump(&m, 0, &ground, &mut out), "zero jump ket");
    for which in [1, usize::MAX] {
        assert_bad(apply_jump(&m, which, &ground, &mut out), "which");
    }
    let mut p = [7.0];
    let total = jump_probabilities(&m, &re(&[0.0, 1.0]), &mut p).unwrap();
    assert_eq!([total.to_bits(), p[0].to_bits()], [0, 0]);
}
#[test]
fn edge_trajectory() {
    // D3.16, D3.17: endpoints, exhaustion, the jump limit and final-time equality.
    use ricemath_lindblad::{Model, jump_trajectory, no_jump_evolve};
    let h = re::<f64>(&[0.0]);
    let l = re::<f64>(&[1.0]);
    let m = Model::new(1, &h, &l, &[1.0]).unwrap();
    let psi = re::<f64>(&[1.0]);
    let (mut out, mut w) = ([Complex::zero()], common::zeros::<f64>(5));
    let mut run = |model: &Model<'_, f64>, p: &[Complex<f64>], t: f64, u: &[f64]| {
        jump_trajectory(model, p, t, u, &mut out, &mut w)
    };
    for u in [0.0, 1.0, -0.5, f64::NAN, f64::INFINITY] {
        assert_bad(run(&m, &psi, 1.0, &[0.5, u]), "uniforms");
    }
    for t in [-1.0, f64::NAN] {
        assert_bad(run(&m, &psi, t, &[]), "t");
    }
    assert_bad(run(&m, &[], 1.0, &[]), "psi0");
    no_value(run(&m, &re(&[0.0]), 1.0, &[0.5]), "zero ket");
    no_value(run(&m, &psi, 1.0, &[]), "uniforms exhausted");
    let (mut phi, mut work) = ([Complex::zero()], common::zeros::<f64>(4));
    let s = no_jump_evolve(&m, &psi, 0.5, &mut phi, &mut work).unwrap();
    assert_eq!(run(&m, &psi, 0.5, &[s.next_down()]).unwrap(), 0);
    // Survival equal to r at the final time is a jump: it then needs a second uniform.
    no_value(run(&m, &psi, 0.5, &[s]), "uniforms exhausted");
    let fast = Model::new(1, &h, &l, &[1.0e6]).unwrap();
    no_value(run(&fast, &psi, 1.0, &vec![0.5; 8200]), "jump limit");
}
fn spectral_edges<T: Float>(huge: f64, tiny: f64, largest: f64) {
    // D3.18, D3.19.
    let mut values = [T::ZERO; 2];
    let mut work = common::zeros::<T>(16);
    for s in [0.0, tiny, 1.0, huge] {
        hermitian_eigenvalues(2, &re(&[s; 4]), &mut values, &mut work).unwrap();
        let s = T::from_f64(s);
        assert!(values[0].abs() <= T::from_f64(8.0) * T::EPSILON * s);
        assert!(common::close(values[1], s * T::TWO, 8.0));
    }
    let near_one = T::ONE + T::EPSILON;
    let a = [T::ONE, T::ZERO, T::ZERO, near_one].map(Complex::real);
    hermitian_eigenvalues(2, &a, &mut values, &mut work).unwrap();
    assert!(common::close(values[1], near_one, 0.0));
    let top = re::<T>(&[largest; 4]);
    overflows(hermitian_eigenvalues(2, &top, &mut values, &mut work));
    let odd = re::<T>(&[1.5, 0.0, 0.0, -0.5]);
    let entropy = von_neumann_entropy(2, &odd, &mut work).unwrap();
    let want = T::from_f64(-1.5 * libm::log(1.5));
    assert!(common::close(entropy, want, 8.0));
    let one = re::<T>(&[1.0, 0.0, 0.0, 0.0]);
    let f = state_fidelity(2, &odd, &one, &mut work).unwrap();
    assert!(common::close(f, T::from_f64(1.5), 8.0));
}
#[test]
fn edge_spectral() {
    spectral_edges::<f64>(1.0e300, 1.0e-300, f64::MAX);
    spectral_edges::<f32>(1.0e37, 1.0e-37, f64::from(f32::MAX));
}
fn driven_scaling<T: Float>(scales: [f64; 2]) {
    // D3.13: a common scale of all rates and frequencies keeps the steady state.
    let at = |s: f64| {
        let mut out = common::zeros::<T>(4);
        let v = [0.5, -0.75, 1.0, 0.25].map(|x| T::from_f64(x * s));
        driven(v[0], v[1], v[2], v[3], &mut out).unwrap();
        out
    };
    let base = at(1.0);
    for s in scales {
        near(&at(s), &base, 8.0);
    }
    let mut out = common::zeros::<T>(4);
    driven(T::ZERO, -T::ONE, T::ONE, T::ZERO, &mut out).unwrap();
    near(&out, &re::<T>(&[1.0, 0.0, 0.0, 0.0]), 4.0);
    assert_bad(driven(T::ONE, T::ONE, T::ZERO, T::ZERO, &mut out), "gamma1");
}
#[test]
fn edge_driven_scaling() {
    driven_scaling::<f64>([libm::ldexp(1.0, 900), libm::ldexp(1.0, -900)]);
    driven_scaling::<f32>([libm::ldexp(1.0, 100), libm::ldexp(1.0, -100)]);
}
#[test]
fn edge_thermal_drive_correlation_overflow() {
    // D3.20 to D3.23: zero inputs and NoValue propagation.
    use ricemath_lindblad::Model;
    use ricemath_lindblad::propagate::two_time_correlation;
    use ricemath_lindblad::rk4::evolve_rk4_driven;
    let rho = re::<f64>(&[0.5, 0.0, 0.0, 0.5]);
    let mut out = common::zeros::<f64>(4);
    thermal_relax(0.0, 0.0, 0.0, 0.0, &rho, 0.0, &mut out).unwrap();
    near(&out, &rho, 0.0);
    overflows(thermal_relax(f64::MAX, 1.0, 0.0, 0.0, &rho, 1.0, &mut out));
    bloch_state(2.0, 2.0, 2.0, &mut out).unwrap();
    let mut v = [0.0; 3];
    bloch_vector(&out, &mut v).unwrap();
    assert!(v.iter().all(|x| common::close(*x, 2.0, 4.0)));
    let h = re::<f64>(&[0.0]);
    let m = Model::new(1, &h, &[], &[]).unwrap();
    let one = re::<f64>(&[1.0]);
    let mut w = common::zeros::<f64>(8);
    evolve_rk4_driven(&m, &h, 0.0, &one, 0.0, 1, &mut out, &mut w).unwrap();
    assert_eq!(bits(&out[..1]), bits(&one));
    let wide_h = re::<f64>(&[1.0e300, 0.0, 0.0, -1.0e300]);
    let m = Model::new(2, &wide_h, &[], &[]).unwrap();
    let mut w = common::zeros::<f64>(72);
    overflows(two_time_correlation(&m, &rho, &rho, &rho, 1.0e300, &mut w));
}
