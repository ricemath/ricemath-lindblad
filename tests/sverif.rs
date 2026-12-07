//! SVERIF fresh oracle, edge and error checks for `docs/sverif/dod.md`.
#[cfg(test)]
mod common;
use ricemath_lindblad::observe::{expectation, hermiticity_defect, purity_of, trace_of};
use ricemath_lindblad::operators::thermal_state;
use ricemath_lindblad::qubit::{driven_qubit_steady_state as driven, qubit_relaxation as relax};
use ricemath_lindblad::{Complex, Error, Float, complex_expm};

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
        "normalize_ket" => {
            let mut out = common::zeros(i[0]);
            let norm = ricemath_lindblad::normalize_ket(i[0], &cm(a), &mut out)?;
            Ok([vec![norm], common::flat(&out)].concat())
        }
        _ => dynamics_call(f, i, a),
    }
}
fn dynamics_call<T: Float>(f: &str, i: &[usize], a: &[T]) -> Result<Vec<T>, Error> {
    use ricemath_lindblad::{apply_jump, effective_hamiltonian, evolve_adaptive, evolve_exact,
        evolve_rk4, jump_probabilities, jump_trajectory, lindblad_rhs, liouvillian,
        no_jump_evolve, propagator, steady_state};
    use ricemath_lindblad::propagate::{correlation_series, two_time_correlation};
    use ricemath_lindblad::rk4::evolve_rk4_driven;
    let p = common::parts(i, a);
    let m = p.model()?;
    let d = i[0];
    let n = d*d;
    let r = &p.rest;
    let cm = common::cm::<T>;
    let mut out = common::zeros(n);
    let mut work = common::zeros(4*n*n+12*n);
    match f {
        "lindblad_rhs" => lindblad_rhs(&m, &cm(r), &mut out, &mut work)?,
        "liouvillian" | "propagator" => {
            out = common::zeros(n*n);
            if f == "liouvillian" { liouvillian(&m, &mut out, &mut work)?; }
            else { propagator(&m, r[0], &mut out, &mut work)?; }
        }
        "effective_hamiltonian" => effective_hamiltonian(&m, &mut out)?,
        "steady_state" => steady_state(&m, &mut out, &mut work)?,
        "evolve_exact" => evolve_exact(&m, &cm(&r[..2*n]), r[2*n], &mut out, &mut work)?,
        "evolve_rk4" => evolve_rk4(&m, &cm(&r[..2*n]), r[2*n], i[4], &mut out, &mut work)?,
        "evolve_adaptive" => {
            let tol = T::from_f64(if T::MANTISSA_DIGITS == 53 { 1e-12 } else { 1e-5 });
            evolve_adaptive(&m, &cm(&r[..2*n]), r[2*n], tol, &mut out, &mut work)?;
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
            let survival = no_jump_evolve(&m, &cm(&r[..2*d]), r[2*d], &mut out, &mut work)?;
            return Ok([vec![survival], common::flat(&out)].concat());
        }
        "jump_trajectory" => {
            out = common::zeros(d);
            let count = jump_trajectory(&m, &cm(&r[..2*d]), r[2*d], &r[2*d+1..], &mut out, &mut work)?;
            return Ok([vec![T::from_usize(count)], common::flat(&out)].concat());
        }
        "evolve_rk4_driven" => evolve_rk4_driven(&m, &cm(&r[..2*n]), r[2*n],
            &cm(&r[2*n+1..4*n+1]), r[4*n+1], i[4], &mut out, &mut work)?,
        "two_time_correlation" | "correlation_series" => {
            let (a, b, rho) = (cm(&r[..2*n]), cm(&r[2*n..4*n]), cm(&r[4*n..6*n]));
            if f == "two_time_correlation" {
                return Ok(common::flat(&[two_time_correlation(&m, &a, &b, &rho, r[6*n], &mut work)?]));
            }
            out = common::zeros(i[4]);
            correlation_series(&m, &a, &b, &rho, r[6*n], &mut out, &mut work)?;
        }
        other => panic!("unknown function {other}"),
    }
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
            assert!(
                common::within(ex, bound),
                "route X {}",
                r[0]
            );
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

#[test]
#[ignore = "F1 (grade B): fresh oracle rows cover 24 of 41 functions"]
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

#[test]
fn fresh_dynamics_inventory() {
    // Given the dynamics scope, when fresh rows are counted, then every named operation has O/X evidence.
    let all = rows();
    for name in ["lindblad_rhs", "liouvillian", "effective_hamiltonian", "propagator",
        "evolve_exact", "evolve_rk4", "evolve_adaptive", "steady_state", "normalize_ket",
        "jump_probabilities", "apply_jump", "no_jump_evolve", "jump_trajectory",
        "evolve_rk4_driven", "two_time_correlation", "correlation_series"] {
        assert!(all.iter().any(|r| r[0] == name && r[4] != "-"), "missing O/X: {name}");
    }
}
