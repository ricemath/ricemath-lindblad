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

fn dynamics_edges<T: Float>() {
    use ricemath_lindblad::{
        Model, effective_hamiltonian, evolve_adaptive, evolve_exact, evolve_rk4, lindblad_rhs,
        liouvillian, propagator, steady_state,
    };
    // Given minimal and oversized buffers, when dynamics validates inputs, then names, precedence, and untouched tails agree with the contracts.
    let z = Complex::<T>::zero();
    let one = Complex::one();
    let h = [z; 4];
    let jump = [z, one, z, z];
    let rates = [T::ONE];
    let m = Model::new(2, &h, &jump, &rates).unwrap();
    let rho = [z, z, z, one];
    let mut out = [Complex::real(T::from_f64(7.)); 17];
    let mut w = [z; 81];
    assert_bad(lindblad_rhs(&m, &rho[..3], &mut out, &mut w), "rho");
    assert_bad(lindblad_rhs(&m, &rho, &mut out[..3], &mut w), "out");
    assert_bad(lindblad_rhs(&m, &rho, &mut out, &mut w[..7]), "work");
    assert_bad(liouvillian(&m, &mut out[..15], &mut w), "out");
    assert_bad(liouvillian(&m, &mut out, &mut w[..3]), "work");
    assert_bad(effective_hamiltonian(&m, &mut out[..3]), "out");
    assert_bad(propagator(&m, T::NAN, &mut [], &mut []), "t");
    assert_bad(propagator(&m, T::ZERO, &mut out[..15], &mut w), "out");
    assert_bad(propagator(&m, T::ZERO, &mut out, &mut w[..47]), "work");
    assert_bad(
        evolve_exact(&m, &rho[..3], T::NAN, &mut [], &mut []),
        "rho0",
    );
    assert_bad(
        evolve_exact(&m, &rho, T::ZERO, &mut out, &mut w[..63]),
        "work",
    );
    assert_bad(evolve_rk4(&m, &rho, T::ONE, 0, &mut out, &mut w), "steps");
    assert_bad(
        evolve_rk4(&m, &rho, T::ONE, 1_048_577, &mut out, &mut w),
        "steps",
    );
    assert_bad(
        evolve_rk4(&m, &rho, T::ONE, 1, &mut out, &mut w[..19]),
        "work",
    );
    for tol in [T::from_f64(32.) * T::EPSILON, T::from_f64(0.063), T::NAN] {
        assert_bad(
            evolve_adaptive(&m, &rho, T::ZERO, tol, &mut out, &mut w),
            "tol",
        );
    }
    for tol in [T::from_f64(64.) * T::EPSILON, T::from_f64(0.0625)] {
        assert_eq!(
            evolve_adaptive(&m, &rho, T::ZERO, tol, &mut out, &mut w).unwrap(),
            0
        );
        near(&out[..4], &rho, 0.);
    }
    assert_bad(
        evolve_adaptive(&m, &rho, -T::ONE, T::from_f64(0.01), &mut out, &mut w),
        "t",
    );
    assert_bad(
        evolve_adaptive(&m, &rho, T::ONE, T::from_f64(0.01), &mut out, &mut w[..47]),
        "work",
    );
    assert_bad(steady_state(&m, &mut out[..3], &mut w), "out");
    assert_bad(steady_state(&m, &mut out, &mut w[..19]), "work");
}
fn jump_edges<T: Float>() {
    use ricemath_lindblad::{
        Model, apply_jump, jump_probabilities, jump_trajectory, no_jump_evolve, normalize_ket,
        steady_state,
    };
    let z = Complex::<T>::zero();
    let one = Complex::one();
    let h = [z; 4];
    let jump = [z, one, z, z];
    let rates = [T::ONE];
    let m = Model::new(2, &h, &jump, &rates).unwrap();
    let psi = [z, one];
    let mut out = [Complex::real(T::from_f64(7.)); 17];
    let mut w = [z; 81];
    let closed = Model::new(2, &h, &[], &[]).unwrap();
    assert!(matches!(
        steady_state(&closed, &mut out, &mut w),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        normalize_ket(2, &[z, z], &mut out),
        Err(Error::NoValue { .. })
    ));
    for scale in [T::from_f64(2_f64.powi(-100)), T::from_f64(2_f64.powi(100))] {
        normalize_ket(2, &[z, Complex::real(scale)], &mut out).unwrap();
        near(&out[..2], &psi, 8.);
    }
    assert_bad(apply_jump(&m, 1, &[], &mut []), "which");
    assert_bad(apply_jump(&m, usize::MAX, &psi, &mut out), "which");
    assert!(matches!(
        apply_jump(&m, 0, &[one, z], &mut out),
        Err(Error::NoValue { .. })
    ));
    let zero = [T::ZERO];
    let zero_rate = Model::new(2, &h, &jump, &zero).unwrap();
    let mut weights = [T::ONE; 2];
    let total = jump_probabilities(&zero_rate, &psi, &mut weights).unwrap();
    assert!(total.to_f64().abs() <= 0. && weights[0].to_f64().abs() <= 0.);
    assert!(common::close(weights[1], T::ONE, 0.));
    assert_bad(no_jump_evolve(&m, &psi, -T::ONE, &mut out, &mut w), "t");
    assert_bad(
        no_jump_evolve(&m, &psi, T::ONE, &mut out, &mut w[..15]),
        "work",
    );
    for u in [T::ZERO, T::ONE, -T::ONE, T::NAN, T::INFINITY] {
        assert_bad(
            jump_trajectory(&m, &psi, T::ZERO, &[u], &mut out, &mut w),
            "uniforms",
        );
    }
    assert!(matches!(
        jump_trajectory(&m, &psi, T::ZERO, &[], &mut out, &mut w),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        jump_trajectory(&m, &[z, z], T::ZERO, &[T::HALF], &mut out, &mut w),
        Err(Error::NoValue { .. })
    ));
    assert_bad(
        jump_trajectory(&m, &psi, T::ZERO, &[T::HALF], &mut out, &mut w[..19]),
        "work",
    );
    assert_eq!(
        jump_trajectory(&closed, &psi, T::ONE, &[T::HALF], &mut out, &mut w).unwrap(),
        0
    );
}
fn dynamics_tails<T: Float>() {
    use ricemath_lindblad::{
        Model, apply_jump, effective_hamiltonian, evolve_adaptive, evolve_exact, evolve_rk4,
        jump_trajectory, lindblad_rhs, liouvillian, no_jump_evolve, normalize_ket, propagator,
        steady_state,
    };
    let z = Complex::<T>::zero();
    let one = Complex::one();
    let h = [z; 4];
    let jump = [z, one, z, z];
    let rates = [T::ONE];
    let m = Model::new(2, &h, &jump, &rates).unwrap();
    let rho = [z, z, z, one];
    let psi = [z, one];
    let mut out = [Complex::real(T::from_f64(7.)); 17];
    let mut w = [z; 81];
    // Every output-producing dynamics operation leaves its surplus output entries intact.
    for (name, length) in [
        ("lindblad_rhs", 4),
        ("liouvillian", 16),
        ("effective_hamiltonian", 4),
        ("propagator", 16),
        ("evolve_exact", 4),
        ("evolve_rk4", 4),
        ("evolve_adaptive", 4),
        ("steady_state", 4),
        ("normalize_ket", 2),
        ("apply_jump", 2),
        ("no_jump_evolve", 2),
        ("jump_trajectory", 2),
    ] {
        out.fill(Complex::real(T::from_f64(7.)));
        match name {
            "lindblad_rhs" => lindblad_rhs(&m, &rho, &mut out, &mut w).unwrap(),
            "liouvillian" => liouvillian(&m, &mut out, &mut w).unwrap(),
            "effective_hamiltonian" => effective_hamiltonian(&m, &mut out).unwrap(),
            "propagator" => propagator(&m, T::ZERO, &mut out, &mut w).unwrap(),
            "evolve_exact" => evolve_exact(&m, &rho, T::ZERO, &mut out, &mut w).unwrap(),
            "evolve_rk4" => evolve_rk4(&m, &rho, -T::ONE, 1, &mut out, &mut w).unwrap(),
            "evolve_adaptive" => {
                evolve_adaptive(&m, &rho, T::ZERO, T::from_f64(0.01), &mut out, &mut w).unwrap();
            }
            "steady_state" => steady_state(&m, &mut out, &mut w).unwrap(),
            "normalize_ket" => {
                normalize_ket(2, &psi, &mut out).unwrap();
            }
            "apply_jump" => apply_jump(&m, 0, &psi, &mut out).unwrap(),
            "no_jump_evolve" => {
                no_jump_evolve(&m, &psi, T::ZERO, &mut out, &mut w).unwrap();
            }
            "jump_trajectory" => {
                jump_trajectory(&m, &psi, T::ZERO, &[T::HALF], &mut out, &mut w).unwrap();
            }
            _ => panic!("unknown output operation"),
        }
        near(
            &out[length..],
            &vec![Complex::real(T::from_f64(7.)); 17 - length],
            0.,
        );
    }
}
#[test]
fn dynamics_errors_buffers_and_limits() {
    dynamics_edges::<f64>();
    dynamics_edges::<f32>();
    jump_edges::<f64>();
    jump_edges::<f32>();
    dynamics_tails::<f64>();
    dynamics_tails::<f32>();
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

#[test]
fn fresh_dynamics_precision_agreement() {
    // Given common representable inputs, when both precisions run, then their difference meets the sum of the independently declared bounds.
    for r in rows() {
        let ints = if r[1] == "-" {
            vec![]
        } else {
            common::ints(&r[1])
        };
        let a = call::<f64>(&r[0], &ints, &common::args(&r[2])).unwrap();
        let b = call::<f32>(&r[0], &ints, &common::args(&r[2])).unwrap();
        let scale = common::num(&r[5]);
        let bound = scale
            * (common::num(&r[6]) * f64::EPSILON
                + common::num(&r[7]) * f64::from(f32::EPSILON)
                + common::num(&r[8])
                + common::num(&r[9]));
        assert_eq!(a.len(), b.len());
        for (x, y) in a.iter().zip(b) {
            assert!((*x - f64::from(y)).abs() <= bound, "{} precision", r[0]);
        }
        if r[0] == "jump_trajectory" {
            assert!(common::num(&r[11]) > 0.01);
        }
    }
}
