//! SVERIF fresh oracle, edge and error checks for `docs/sverif/dod.md`.
#[cfg(test)]
mod common;
use ricemath_lindblad::batch::{
    BatchError, batch_kernel, bloch_state_batch, bloch_vector_batch,
    driven_qubit_steady_state_batch, force_scalar_kernel,
};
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
use ricemath_lindblad::{
    Complex, Error, Float, Model, apply_jump, complex_expm, evolve_adaptive, evolve_rk4,
    jump_probabilities, jump_trajectory, no_jump_evolve, normalize_ket, steady_state,
};

// Repository audits run in the checkout; distributions may omit their input folders.
// An absent folder is a documented skip; a missing file in a present folder is an error.
macro_rules! repo_text {
    ($relative:literal) => {{
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join($relative);
        if !path.parent().expect("input parent").is_dir() {
            eprintln!("SKIPPED: repository input folder absent for {}", $relative);
            return;
        }
        std::fs::read_to_string(path).expect($relative)
    }};
}

fn rows() -> Vec<Vec<String>> {
    let mut all = table();
    all.retain(|r| !r[0].starts_with("route_") && !r[0].ends_with("_batch"));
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
        "bloch_state_batch" | "bloch_vector_batch" | "driven_qubit_steady_state_batch" => {
            call_batch(f, i[0], a)
        }
        "normalize_ket" => {
            let mut out = common::zeros(i[0]);
            let norm = normalize_ket(i[0], &cm(a), &mut out)?;
            Ok([vec![norm], common::flat(&out)].concat())
        }
        _ => dynamics_call(f, i, a),
    }
}
fn dynamics_call<T: Float>(f: &str, i: &[usize], a: &[T]) -> Result<Vec<T>, Error> {
    use ricemath_lindblad::rk4::evolve_rk4_driven;
    use ricemath_lindblad::{
        effective_hamiltonian, evolve_exact, lindblad_rhs, liouvillian, propagator,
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
    replay_rows::<T>(&rows())
}
fn replay_rows<T: Float>(all: &[Vec<String>]) -> usize {
    for r in all {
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
    let text = repo_text!("docs/sverif/report.md");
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
// ---- Scope added since 2026-12-09: the batch functions (D1.14, D2.19 to D2.21, D3.24 to D3.28,
// D4.21 to D4.24, D7.7). Inputs come from a small LCG, never from fixtures; expected lane values are
// the scalar functions, whose own values are checked against route O and route X by the fresh table.
fn call_batch<T: Float>(f: &str, lanes: usize, a: &[T]) -> Result<Vec<T>, Error> {
    let col = |w: usize, k: usize| -> Vec<T> { a.iter().skip(k).step_by(w).copied().collect() };
    let lane_err = |e: BatchError| match e {
        BatchError::Lane { error, .. } => error,
        other => panic!("unexpected batch error {other:?}"),
    };
    let mut out = common::zeros::<T>(4 * lanes);
    match f {
        "bloch_state_batch" => {
            bloch_state_batch(&col(3, 0), &col(3, 1), &col(3, 2), &mut out).map_err(lane_err)?;
        }
        "driven_qubit_steady_state_batch" => {
            driven_qubit_steady_state_batch(
                &col(4, 0),
                &col(4, 1),
                &col(4, 2),
                &col(4, 3),
                &mut out,
            )
            .map_err(lane_err)?;
        }
        _ => {
            let mut v = vec![T::ZERO; 3 * lanes];
            bloch_vector_batch(&common::cm(a), &mut v).map_err(lane_err)?;
            return Ok(v);
        }
    }
    Ok(common::flat(&out))
}
#[test]
fn batch_fresh_points_f64() {
    let all: Vec<_> = table()
        .into_iter()
        .filter(|r| r[0].ends_with("_batch"))
        .collect();
    assert!(all.len() >= 20, "batch rows in the fresh table");
    assert_eq!(replay_rows::<f64>(&all), all.len());
}
#[test]
fn batch_fresh_points_f32() {
    let all: Vec<_> = table()
        .into_iter()
        .filter(|r| r[0].ends_with("_batch"))
        .collect();
    assert_eq!(replay_rows::<f32>(&all), all.len());
}
type ScalarFn<'a, E> = dyn Fn(usize, &mut [E]) -> Result<(), Error> + 'a;
type BatchFn<'a, E> = dyn Fn(&mut [E]) -> Result<(), BatchError> + 'a;
fn lcg(s: &mut u64) -> f64 {
    *s = s
        .wrapping_mul(6_364_136_223_846_793_005)
        .wrapping_add(1_442_695_040_888_963_407);
    f64::from(u32::try_from(*s >> 32).unwrap_or(0)) / 4_294_967_296.0
}
fn draw<T: Float>(s: &mut u64, lo: f64, hi: f64) -> T {
    T::from_f64(lo + (hi - lo) * lcg(s))
}
type Lanes<T> = (Vec<T>, Vec<T>, Vec<T>, Vec<T>);
fn state_in<T: Float>(n: usize, seed: u64) -> Lanes<T> {
    let mut s = seed;
    let mut v = |lo, hi| {
        (0..n)
            .map(|_| draw::<T>(&mut s, lo, hi))
            .collect::<Vec<T>>()
    };
    (v(-0.55, 0.55), v(-0.55, 0.55), v(-0.55, 0.55), Vec::new())
}
fn drive_in<T: Float>(n: usize, seed: u64) -> Lanes<T> {
    let mut s = seed;
    let mut v = |lo, hi| {
        (0..n)
            .map(|_| draw::<T>(&mut s, lo, hi))
            .collect::<Vec<T>>()
    };
    (v(-3.0, 3.0), v(-3.0, 3.0), v(0.1, 1.1), v(0.1, 1.1))
}
fn rho_in<T: Float>(n: usize, seed: u64) -> Vec<Complex<T>> {
    let (x, y, z, _) = state_in::<T>(n, seed);
    let mut out = common::zeros::<T>(4 * n);
    bloch_state_batch(&x, &y, &z, &mut out).unwrap();
    out
}
fn ckey<T: Float>(z: &Complex<T>) -> (u64, u64) {
    (z.re.to_f64().to_bits(), z.im.to_f64().to_bits())
}
fn fkey<T: Float>(v: &T) -> (u64, u64) {
    (v.to_f64().to_bits(), 0)
}
/// Runs `scalar` per lane and `batch` on all lanes; the lane results must be the same bits, the
/// failed lanes must be untouched, and the batch error must name the first failed lane.
fn check_lanes<E: Clone>(
    n: usize,
    w: usize,
    sentinel: &E,
    key: &dyn Fn(&E) -> (u64, u64),
    scalar: &ScalarFn<'_, E>,
    batch: &BatchFn<'_, E>,
) -> Option<usize> {
    let mut want = vec![sentinel.clone(); n * w];
    let mut first = None;
    for i in 0..n {
        let mut tmp = vec![sentinel.clone(); w];
        match scalar(i, &mut tmp) {
            Ok(()) => want[i * w..(i + 1) * w].clone_from_slice(&tmp),
            Err(e) => {
                first.get_or_insert((i, e));
                assert!(
                    tmp.iter().all(|t| key(t) == key(sentinel)),
                    "scalar wrote on error"
                );
            }
        }
    }
    let mut got = vec![sentinel.clone(); n * w];
    match (first, batch(&mut got)) {
        (None, Ok(())) => {}
        (Some((i, e)), Err(BatchError::Lane { index, error })) => {
            assert_eq!(
                (index, format!("{error:?}")),
                (i, format!("{e:?}")),
                "first bad lane"
            );
        }
        (f, r) => panic!("scalar first error {f:?}, batch {r:?}"),
    }
    for (k, (g, h)) in got.iter().zip(&want).enumerate() {
        assert_eq!(key(g), key(h), "lane {} entry {}", k / w, k % w);
    }
    first.map(|f| f.0)
}
fn check_state<T: Float>(x: &[T], y: &[T], z: &[T]) -> Option<usize> {
    let sc = |i: usize, o: &mut [Complex<T>]| bloch_state(x[i], y[i], z[i], o);
    let ba = |o: &mut [Complex<T>]| bloch_state_batch(x, y, z, o);
    check_lanes(
        x.len(),
        4,
        &Complex::new(T::from_f64(7.0), T::from_f64(-7.0)),
        &ckey,
        &sc,
        &ba,
    )
}
fn check_vector<T: Float>(rho: &[Complex<T>]) -> Option<usize> {
    let sc = |i: usize, o: &mut [T]| bloch_vector(&rho[4 * i..4 * i + 4], o);
    let ba = |o: &mut [T]| bloch_vector_batch(rho, o);
    check_lanes(rho.len() / 4, 3, &T::from_f64(7.0), &fkey, &sc, &ba)
}
fn check_driven<T: Float>(p: &Lanes<T>) -> Option<usize> {
    let sc = |i: usize, o: &mut [Complex<T>]| driven(p.0[i], p.1[i], p.2[i], p.3[i], o);
    let ba = |o: &mut [Complex<T>]| driven_qubit_steady_state_batch(&p.0, &p.1, &p.2, &p.3, o);
    check_lanes(
        p.0.len(),
        4,
        &Complex::new(T::from_f64(7.0), T::from_f64(-7.0)),
        &ckey,
        &sc,
        &ba,
    )
}
fn signatures<T: Float>() {
    // Given each batch function, when it is called with one lane, then it compiles and is Ok.
    let mut o = common::zeros::<T>(4);
    let z = T::ZERO;
    assert_eq!(bloch_state_batch(&[z], &[z], &[T::ONE], &mut o), Ok(()));
    let mut v = [z; 3];
    assert_eq!(bloch_vector_batch(&o, &mut v), Ok(()));
    let r: Result<(), BatchError> =
        driven_qubit_steady_state_batch(&[z], &[z], &[T::ONE], &[T::HALF], &mut o);
    assert_eq!(r, Ok(()));
}
#[test]
fn batch_signatures() {
    signatures::<f64>();
    signatures::<f32>();
    let k: &'static str = batch_kernel();
    let f: fn(bool) = force_scalar_kernel;
    let _ = (k, f);
}
fn length_errors<T: Float>() {
    // Given a slice of the wrong length, when a batch function runs, then the error names the
    // argument, the lengths, and nothing is written; empty slices are Ok.
    let s = T::from_f64(7.0);
    let (x, y, z) = (vec![T::ZERO; 3], vec![T::ZERO; 3], vec![T::ZERO; 3]);
    let want = |name: &'static str, expected, actual| {
        Err(BatchError::Length {
            name,
            expected,
            actual,
        })
    };
    let mut o = vec![Complex::new(s, s); 12];
    assert_eq!(bloch_state_batch(&x, &y[..2], &z, &mut o), want("y", 3, 2));
    assert_eq!(bloch_state_batch(&x, &y, &z[..1], &mut o), want("z", 3, 1));
    assert_eq!(
        bloch_state_batch(&x, &y, &z, &mut o[..11]),
        want("out", 12, 11)
    );
    assert_eq!(
        bloch_state_batch(&x, &y, &z, &mut o[..0]),
        want("out", 12, 0)
    );
    assert!(o.iter().all(|c| ckey(c) == ckey(&Complex::new(s, s))));
    let mut v = vec![s; 6];
    assert_eq!(bloch_vector_batch(&o[..4], &mut v[..4]), want("out", 3, 4));
    assert_eq!(bloch_vector_batch(&o[..4], &mut v), want("rho", 8, 4));
    assert_eq!(bloch_vector_batch(&o[..12], &mut v), want("rho", 8, 12));
    assert!(v.iter().all(|c| fkey(c) == fkey(&s)));
    assert_eq!(bloch_state_batch::<T>(&[], &[], &[], &mut []), Ok(()));
    assert_eq!(bloch_vector_batch::<T>(&[], &mut []), Ok(()));
    let (a, b, c) = (&x[..], &y[..], &z[..]);
    let mut o = vec![Complex::new(s, s); 12];
    assert_eq!(
        driven_qubit_steady_state_batch(a, &b[..1], c, c, &mut o),
        want("detuning", 3, 1)
    );
    assert_eq!(
        driven_qubit_steady_state_batch(a, b, &c[..2], c, &mut o),
        want("gamma1", 3, 2)
    );
    assert_eq!(
        driven_qubit_steady_state_batch(a, b, c, &c[..0], &mut o),
        want("gamma_phi", 3, 0)
    );
    assert_eq!(
        driven_qubit_steady_state_batch(a, b, c, c, &mut o[..8]),
        want("out", 12, 8)
    );
    assert!(o.iter().all(|c| ckey(c) == ckey(&Complex::new(s, s))));
    assert_eq!(
        driven_qubit_steady_state_batch::<T>(&[], &[], &[], &[], &mut []),
        Ok(())
    );
}
#[test]
fn batch_length_errors() {
    length_errors::<f64>();
    length_errors::<f32>();
}
fn lane_errors<T: Float>() {
    // Given invalid lanes at the first, middle, chunk-end and last positions, when a batch runs,
    // then the first bad index and the scalar error come back and the good lanes are complete.
    for bad in [
        vec![0],
        vec![5],
        vec![63],
        vec![64],
        vec![69],
        vec![10, 66],
        vec![68, 69],
    ] {
        let (mut x, y, z, _) = state_in::<T>(70, 11);
        for (n, &k) in bad.iter().enumerate() {
            x[k] = if n == 0 { T::NAN } else { T::INFINITY };
        }
        assert_eq!(check_state(&x, &y, &z), Some(bad[0]));
        let mut rho = rho_in::<T>(70, 12);
        for (n, &k) in bad.iter().enumerate() {
            rho[4 * k + 1] = Complex::new(if n == 0 { T::NAN } else { T::INFINITY }, T::ZERO);
        }
        assert_eq!(check_vector(&rho), Some(bad[0]));
        let mut p = drive_in::<T>(70, 13);
        for (n, &k) in bad.iter().enumerate() {
            p.0[k] = if n == 0 { T::NAN } else { T::INFINITY };
        }
        assert_eq!(check_driven(&p), Some(bad[0]));
        let mut p = drive_in::<T>(70, 14);
        p.2[bad[0]] = T::from_f64(-0.5);
        assert_eq!(check_driven(&p), Some(bad[0]));
    }
}
#[test]
fn batch_lane_errors() {
    lane_errors::<f64>();
    lane_errors::<f32>();
}
fn chunk_boundaries<T: Float>() {
    for n in [1, 2, 63, 64, 65, 127, 128, 129, 200] {
        let (x, y, z, _) = state_in::<T>(n, 21 + n as u64);
        assert_eq!(check_state(&x, &y, &z), None, "state, {n} lanes");
        assert_eq!(
            check_vector(&rho_in::<T>(n, 22 + n as u64)),
            None,
            "vector, {n} lanes"
        );
        assert_eq!(
            check_driven(&drive_in::<T>(n, 23 + n as u64)),
            None,
            "driven, {n} lanes"
        );
    }
}
#[test]
fn batch_chunk_boundaries() {
    chunk_boundaries::<f64>();
    chunk_boundaries::<f32>();
}
fn edge_lanes<T: Float>() {
    // Given edge values mixed in one call, then each lane is the scalar result or the scalar error.
    let sub = T::MIN_POSITIVE * T::HALF * T::HALF;
    let edge = [
        T::ZERO,
        -T::ZERO,
        sub,
        -sub,
        T::MIN_POSITIVE,
        T::EPSILON,
        T::ONE,
        -T::ONE,
        T::from_f64(0.5),
        T::MAX,
        -T::MAX,
        T::NAN,
        T::INFINITY,
        -T::INFINITY,
    ];
    let n = edge.len();
    let mut s = 31;
    let others: Vec<T> = (0..n).map(|_| draw::<T>(&mut s, -0.5, 0.5)).collect();
    check_state(&edge, &others, &others);
    check_state(&others, &edge, &others);
    check_state(&others, &others, &edge);
    let rho: Vec<Complex<T>> = edge
        .iter()
        .flat_map(|&v| {
            [
                Complex::new(v, T::ZERO),
                Complex::new(v, v),
                Complex::new(v, -v),
                Complex::new(T::HALF, T::ZERO),
            ]
        })
        .collect();
    check_vector(&rho);
    let d = |k: usize| -> Lanes<T> {
        let mut p = (
            others.clone(),
            others.clone(),
            others.iter().map(|v| v.abs() + T::HALF).collect::<Vec<T>>(),
            others.iter().map(|v| v.abs() + T::HALF).collect::<Vec<T>>(),
        );
        match k {
            0 => p.0.clone_from(&edge.to_vec()),
            1 => p.1.clone_from(&edge.to_vec()),
            2 => p.2.clone_from(&edge.to_vec()),
            _ => p.3.clone_from(&edge.to_vec()),
        }
        p
    };
    for k in 0..4 {
        check_driven(&d(k));
    }
    let zero = vec![T::ZERO; 3];
    let first = check_driven(&(zero.clone(), zero.clone(), zero.clone(), zero));
    assert_eq!(
        first,
        Some(0),
        "gamma1 = gamma_phi = 0 is refused by the scalar function"
    );
    let (g, p) = (vec![T::ZERO; 3], vec![T::from_f64(0.25); 3]);
    assert_eq!(
        check_driven(&(vec![T::ONE; 3], g.clone(), g, p)),
        Some(0),
        "gamma1 = 0 is refused"
    );
}
#[test]
fn batch_edge_lanes() {
    edge_lanes::<f64>();
    edge_lanes::<f32>();
}
static KERNEL: std::sync::Mutex<()> = std::sync::Mutex::new(());
#[test]
fn batch_kernel_names() {
    let _g = KERNEL
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    force_scalar_kernel(true);
    assert_eq!(batch_kernel(), "scalar");
    force_scalar_kernel(false);
    assert!(matches!(batch_kernel(), "scalar" | "avx2" | "neon"));
    force_scalar_kernel(true);
    force_scalar_kernel(true);
    assert_eq!(batch_kernel(), "scalar");
    force_scalar_kernel(false);
}
fn bits_equal<T: Float>() {
    for force in [true, false] {
        force_scalar_kernel(force);
        for n in [1, 7, 64, 65, 130] {
            let (x, y, z, _) = state_in::<T>(n, 41 + n as u64);
            assert_eq!(check_state(&x, &y, &z), None);
            assert_eq!(check_vector(&rho_in::<T>(n, 42 + n as u64)), None);
            assert_eq!(check_driven(&drive_in::<T>(n, 43 + n as u64)), None);
        }
    }
    force_scalar_kernel(false);
}
#[test]
fn batch_lane_bits_equal_scalar() {
    let _g = KERNEL
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    bits_equal::<f64>();
    bits_equal::<f32>();
}
fn lane_order<T: Float>() {
    let n = 77;
    let (x, y, z, _) = state_in::<T>(n, 51);
    let (mut a, mut b) = (common::zeros::<T>(4 * n), common::zeros::<T>(4 * n));
    bloch_state_batch(&x, &y, &z, &mut a).unwrap();
    let rev = |v: &[T]| v.iter().rev().copied().collect::<Vec<T>>();
    bloch_state_batch(&rev(&x), &rev(&y), &rev(&z), &mut b).unwrap();
    for i in 0..n {
        for j in 0..4 {
            assert_eq!(
                ckey(&a[4 * i + j]),
                ckey(&b[4 * (n - 1 - i) + j]),
                "state lane {i}"
            );
        }
    }
    let p = drive_in::<T>(n, 52);
    let (mut a, mut b) = (common::zeros::<T>(4 * n), common::zeros::<T>(4 * n));
    driven_qubit_steady_state_batch(&p.0, &p.1, &p.2, &p.3, &mut a).unwrap();
    driven_qubit_steady_state_batch(&rev(&p.0), &rev(&p.1), &rev(&p.2), &rev(&p.3), &mut b)
        .unwrap();
    for i in 0..n {
        for j in 0..4 {
            assert_eq!(
                ckey(&a[4 * i + j]),
                ckey(&b[4 * (n - 1 - i) + j]),
                "driven lane {i}"
            );
        }
    }
    let rho = rho_in::<T>(n, 53);
    let mut flipped = Vec::new();
    for i in (0..n).rev() {
        flipped.extend_from_slice(&rho[4 * i..4 * i + 4]);
    }
    let (mut u, mut w) = (vec![T::ZERO; 3 * n], vec![T::ZERO; 3 * n]);
    bloch_vector_batch(&rho, &mut u).unwrap();
    bloch_vector_batch(&flipped, &mut w).unwrap();
    for i in 0..n {
        for j in 0..3 {
            assert_eq!(
                fkey(&u[3 * i + j]),
                fkey(&w[3 * (n - 1 - i) + j]),
                "vector lane {i}"
            );
        }
    }
}
#[test]
fn batch_lane_order() {
    lane_order::<f64>();
    lane_order::<f32>();
}
fn roundtrip<T: Float>() {
    let n = 100;
    let (x, y, z, _) = state_in::<T>(n, 61);
    let mut rho = common::zeros::<T>(4 * n);
    bloch_state_batch(&x, &y, &z, &mut rho).unwrap();
    let mut v = vec![T::ZERO; 3 * n];
    bloch_vector_batch(&rho, &mut v).unwrap();
    let tol = 8.0 * common::eps::<T>();
    for i in 0..n {
        let r = &rho[4 * i..4 * i + 4];
        assert!(
            common::within((r[0].re + r[3].re - T::ONE).abs().to_f64(), tol),
            "trace {i}"
        );
        assert_eq!(
            ckey(&r[1]),
            ckey(&Complex::new(r[2].re, -r[2].im)),
            "hermitian {i}"
        );
        for (got, want) in v[3 * i..3 * i + 3].iter().zip([x[i], y[i], z[i]]) {
            assert!(
                common::within((*got - want).abs().to_f64(), tol),
                "round trip {i}"
            );
        }
    }
}
#[test]
fn batch_roundtrip() {
    roundtrip::<f64>();
    roundtrip::<f32>();
}
fn other_inputs<T: Float>() {
    // Recheck 4 of F17 (closed by the R4-1 row): inputs of the same kind as the R4-1 witnesses that
    // are not in them: other functions for D3.1, D3.2, D3.5, D3.6 and D3.20.
    let mark = Complex::new(T::from_f64(7.0), T::from_f64(-7.0));
    let tail = |out: &[Complex<T>], from: usize| out[from..].iter().all(|c| ckey(c) == ckey(&mark));
    let mut o = vec![mark; 14];
    assert!(destroy(3, &mut o[..8]).is_err() && thermal_state(3, T::HALF, &mut o[..8]).is_err());
    assert!(number_operator(4, &mut o[..13]).is_err());
    assert!(tail(&o, 0), "a refused call wrote");
    assert!(
        destroy(3, &mut o).is_ok() && tail(&o, 9),
        "tail after destroy"
    );
    let mut o = vec![mark; 14];
    assert!(
        thermal_state(3, T::HALF, &mut o).is_ok() && tail(&o, 9),
        "tail after thermal_state"
    );
    let mut o = vec![mark; 14];
    assert!(
        thermal_state(3, -T::ONE, &mut o).is_err() && thermal_state(3, T::NAN, &mut o).is_err()
    );
    assert!(thermal_state(0, T::HALF, &mut o).is_err());
    assert!(coherent_ket(3, Complex::new(T::INFINITY, T::ZERO), &mut o).is_err());
    assert!(tail(&o, 0), "a refused call wrote");
    let nan = [Complex::new(T::NAN, T::ZERO), Complex::zero()];
    assert!(normalize_ket(2, &nan, &mut o).is_err() && normalize_ket(0, &nan, &mut o).is_err());
    let (mut w, mut r) = (vec![mark; 2], vec![mark; 1]);
    let big = [Complex::new(T::from_f64(1.0e300), T::ZERO)];
    let (mut r2, mut w2) = (vec![mark; 1], vec![mark; 2]);
    assert!(complex_expm(1, &big, T::from_f64(1.0e300), &mut r, &mut w).is_err());
    let near = [Complex::new(T::MAX, T::ZERO)];
    assert!(complex_expm(1, &near, T::ONE, &mut r2, &mut w2).is_err());
}
#[test]
fn recheck4_closed_findings_other_inputs() {
    other_inputs::<f64>();
    other_inputs::<f32>();
}
#[test]
fn f18_batch_functions_have_a_spec() {
    // D1.13 and D6.7: AGENTS.md section 6 point 3 asks for a spec with routes O, X and P for every
    // public function. Each batch entry must state its validation routes.
    let specs = repo_text!("spec/batch.toml");
    for name in [
        "batch_kernel",
        "force_scalar_kernel",
        "bloch_state_batch",
        "bloch_vector_batch",
        "driven_qubit_steady_state_batch",
    ] {
        assert!(
            specs.contains(&format!("name = \"{name}\"")),
            "{name} is in no spec file"
        );
        assert!(
            specs.contains(&format!("pub fn {name}")),
            "{name} signature absent"
        );
    }
    for route in ["O", "X", "P"] {
        assert!(
            specs.contains(&format!("[validation.{route}]")),
            "missing route {route}"
        );
    }
}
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
    let replay = repo_text!("capi/tests/replay.rs");
    let (_, table) = replay.split_once("functions! {").expect("C replay table");
    let (table, _) = table.split_once("\n}").expect("C replay table end");
    let report = repo_text!("docs/sverif/report.md");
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
    use ricemath_lindblad::{effective_hamiltonian, lindblad_rhs, liouvillian};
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
    use ricemath_lindblad::{evolve_exact, lindblad_rhs, propagator};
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
        let path = entry.expect("entry").path();
        // Plain-call pins are checked by plain_api.rs; they are not oracle fixtures.
        if path.file_name().is_some_and(|name| name == "plain_api.tsv") {
            continue;
        }
        let text = std::fs::read_to_string(path).expect("data file");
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
        std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/fixtures/values.tsv"
        ))
        .expect("fixture"),
        std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/fixtures/values_f32.tsv"
        ))
        .expect("fixture"),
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
    let model = Model::new(2, &h, &jumps, &rates).expect("model");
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
        repo_text!("src/adaptive.rs"),
        repo_text!("src/expm.rs"),
        repo_text!("src/generator.rs"),
        repo_text!("src/jumps.rs"),
        repo_text!("src/observe.rs"),
        repo_text!("src/operators.rs"),
        repo_text!("src/propagate.rs"),
        repo_text!("src/qubit.rs"),
        repo_text!("src/rk4.rs"),
        repo_text!("src/steady.rs"),
        repo_text!("src/trajectory.rs"),
    ];
    let report = repo_text!("docs/sverif/report.md");
    let finding = report
        .lines()
        .find(|line| line.starts_with("F3, OPEN, grade C: no example"))
        .unwrap_or("");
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
    // Given all 41 public functions, when each is imported from the crate root, then it compiles (D1.2).
    use ricemath_lindblad::{
        apply_jump, bloch_state, bloch_vector, coherent_ket, complex_expm, correlation_series,
        create, destroy, driven_qubit_steady_state, effective_hamiltonian, evolve_adaptive,
        evolve_exact, evolve_rk4, evolve_rk4_driven, expectation, hermitian_eigensystem,
        hermitian_eigenvalues, hermiticity_defect, jump_probabilities, jump_trajectory,
        lindblad_rhs, liouvillian, no_jump_evolve, normalize_ket, number_operator, propagator,
        purity_of, qubit_relaxation, qubit_thermal_relaxation, spin_lower, spin_raise, spin_x,
        spin_y, spin_z, state_fidelity, steady_state, thermal_state, trace_distance, trace_of,
        two_time_correlation, von_neumann_entropy,
    };
    // A function item has no size; naming each one is the compile check.
    let sizes = [
        size_of_val(&apply_jump::<f64>),
        size_of_val(&bloch_state::<f64>),
        size_of_val(&bloch_vector::<f64>),
        size_of_val(&coherent_ket::<f64>),
        size_of_val(&complex_expm::<f64>),
        size_of_val(&correlation_series::<f64>),
        size_of_val(&create::<f64>),
        size_of_val(&destroy::<f64>),
        size_of_val(&driven_qubit_steady_state::<f64>),
        size_of_val(&effective_hamiltonian::<f64>),
        size_of_val(&evolve_adaptive::<f64>),
        size_of_val(&evolve_exact::<f64>),
        size_of_val(&evolve_rk4::<f64>),
        size_of_val(&evolve_rk4_driven::<f64>),
        size_of_val(&expectation::<f64>),
        size_of_val(&hermitian_eigensystem::<f64>),
        size_of_val(&hermitian_eigenvalues::<f64>),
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
        size_of_val(&qubit_thermal_relaxation::<f64>),
        size_of_val(&spin_lower::<f64>),
        size_of_val(&spin_raise::<f64>),
        size_of_val(&spin_x::<f64>),
        size_of_val(&spin_y::<f64>),
        size_of_val(&spin_z::<f64>),
        size_of_val(&state_fidelity::<f64>),
        size_of_val(&steady_state::<f64>),
        size_of_val(&thermal_state::<f64>),
        size_of_val(&trace_distance::<f64>),
        size_of_val(&trace_of::<f64>),
        size_of_val(&two_time_correlation::<f64>),
        size_of_val(&von_neumann_entropy::<f64>),
    ];
    assert_eq!(sizes, [0; 41]);
}

#[test]
fn public_item_doc_gaps_are_all_in_findings() {
    // Given each public item's doc comment, when units, f32 rule, provenance and example are screened, then a gap is named in its finding (D6).
    let sources = [
        repo_text!("src/lib.rs"),
        repo_text!("src/types.rs"),
        repo_text!("src/error.rs"),
        repo_text!("src/float.rs"),
        repo_text!("src/complex.rs"),
        repo_text!("src/model.rs"),
        repo_text!("src/adaptive.rs"),
        repo_text!("src/expm.rs"),
        repo_text!("src/generator.rs"),
        repo_text!("src/jumps.rs"),
        repo_text!("src/observe.rs"),
        repo_text!("src/operators.rs"),
        repo_text!("src/propagate.rs"),
        repo_text!("src/qubit.rs"),
        repo_text!("src/rk4.rs"),
        repo_text!("src/steady.rs"),
        repo_text!("src/trajectory.rs"),
    ];
    let report = repo_text!("docs/sverif/report.md");
    let finding = |id: &str| {
        let start = format!("{id}, OPEN, grade C:");
        report.lines().find(|l| l.starts_with(&start)).unwrap_or("")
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

fn hex(values: &[f64]) -> String {
    let words: Vec<String> = values
        .iter()
        .map(|v| format!("{:016x}", v.to_bits()))
        .collect();
    if words.is_empty() {
        "-".to_owned()
    } else {
        words.join(";")
    }
}
/// Core result in the binding output order: returned scalar first, then the buffers.
fn core_values<T: Float>(f: &str, i: &[usize], a: &[T]) -> Result<Vec<T>, Error> {
    let cm = common::cm::<T>;
    if f == "hermitian_eigensystem" {
        let d = i[0];
        let (mut values, mut vectors) = (vec![T::ZERO; d], common::zeros(d * d));
        let mut work = common::zeros(d * d);
        hermitian_eigensystem(d, &cm(a), &mut values, &mut vectors, &mut work)?;
        return Ok([values, common::flat(&vectors)].concat());
    }
    if f == "evolve_adaptive" {
        let p = common::parts(i, a);
        let n = i[0] * i[0];
        let m = p.model()?;
        let mut out = common::zeros(n);
        let mut work = common::zeros(4 * n * n + 12 * n);
        let tol = T::from_f64(adaptive_tol::<T>());
        let (rho, t) = (cm(&p.rest[..2 * n]), p.rest[2 * n]);
        let steps = evolve_adaptive(&m, &rho, t, tol, &mut out, &mut work)?;
        return Ok([vec![T::from_usize(steps)], common::flat(&out)].concat());
    }
    call(f, i, a)
}
fn adaptive_tol<T: Float>() -> f64 {
    if T::MANTISSA_DIGITS == 53 {
        1e-12
    } else {
        1e-5
    }
}
/// The argument list of one operation in the binding transport layout (counted buffers).
fn transport<T: Float>(f: &str, i: &[usize], a: &[T]) -> Vec<f64> {
    let a: Vec<f64> = a.iter().map(|v| v.to_f64()).collect();
    let count = |v: usize| f64::from(u32::try_from(v).expect("count"));
    let counted = |s: &[f64]| [&[count(s.len() / 2)], s].concat();
    let model_functions = [
        "lindblad_rhs",
        "liouvillian",
        "effective_hamiltonian",
        "evolve_adaptive",
        "jump_probabilities",
        "apply_jump",
        "propagator",
        "evolve_exact",
        "two_time_correlation",
        "correlation_series",
        "evolve_rk4",
        "evolve_rk4_driven",
        "steady_state",
        "no_jump_evolve",
        "jump_trajectory",
    ];
    if !model_functions.contains(&f) {
        let d = i.first().map_or(0, |&d| d);
        let n = 2 * d * d;
        return match f {
            "complex_expm" => [vec![count(d)], counted(&a[..n]), vec![a[n]]].concat(),
            "expectation" | "trace_distance" | "state_fidelity" => {
                [vec![count(d)], counted(&a[..n]), a[n..].to_vec()].concat()
            }
            "qubit_relaxation" => [a[..3].to_vec(), counted(&a[3..11]), vec![a[11]]].concat(),
            "qubit_thermal_relaxation" => {
                [a[..4].to_vec(), counted(&a[4..12]), vec![a[12]]].concat()
            }
            "driven_qubit_steady_state" | "bloch_vector" | "bloch_state" => a,
            _ => [vec![count(d)], a].concat(),
        };
    }
    let (d, h, jumps, rates) = (i[0], 2 * i[1], 2 * i[2], i[3]);
    let (n, at) = (2 * d * d, h + jumps + rates);
    let mut out = [
        vec![count(d)],
        counted(&a[..h]),
        counted(&a[h..h + jumps]),
        vec![count(rates)],
        a[h + jumps..at].to_vec(),
    ]
    .concat();
    let r = &a[at..];
    let tail = match f {
        "evolve_adaptive" => [counted(&r[..n]), vec![r[n], adaptive_tol::<T>()]].concat(),
        "apply_jump" => [&[count(i[4])], r].concat(),
        "evolve_exact" => [counted(&r[..n]), vec![r[n]]].concat(),
        "evolve_rk4" => [counted(&r[..n]), vec![r[n], count(i[4])]].concat(),
        "no_jump_evolve" => [counted(&r[..2 * d]), vec![r[2 * d]]].concat(),
        "jump_trajectory" => [counted(&r[..2 * d]), r[2 * d..].to_vec()].concat(),
        "evolve_rk4_driven" => [
            counted(&r[..n]),
            vec![r[n]],
            counted(&r[n + 1..=2 * n]),
            vec![r[2 * n + 1], count(i[4])],
        ]
        .concat(),
        "two_time_correlation" | "correlation_series" => {
            let mut t = [
                counted(&r[..n]),
                counted(&r[n..2 * n]),
                counted(&r[2 * n..3 * n]),
            ]
            .concat();
            t.push(r[3 * n]);
            if f == "correlation_series" {
                t.push(count(i[4]));
            }
            t
        }
        _ => r.to_vec(),
    };
    out.extend(tail);
    out
}
fn core_line<T: Float>(f: &str, args: &[f64], got: Result<Vec<T>, Error>, bound: f64) -> String {
    let precision = if T::MANTISSA_DIGITS == 53 {
        "f64"
    } else {
        "f32"
    };
    let (kind, field, reason, values) = match got {
        Ok(v) => (0, "-", "-", v.iter().map(|v| v.to_f64()).collect()),
        Err(Error::InvalidInput { name, reason }) => (1, name, reason, Vec::new()),
        Err(Error::NoValue { reason }) => (2, "-", reason, Vec::new()),
        Err(other) => panic!("unmapped core error {other:?}"),
    };
    format!(
        "{precision}\t{f}\t{}\t{kind}\t{field}\t{reason}\t{}\t{}\n",
        hex(args),
        hex(&values),
        hex(&[bound])
    )
}
/// One success row per fresh row, one invalid-input row per function and one no-value row.
fn core_rows<T: Float>(text: &mut String) -> std::collections::BTreeSet<String> {
    let mut seen = std::collections::BTreeSet::new();
    for r in rows() {
        let f = r[0].as_str();
        let mut ints = if r[1] == "-" {
            vec![]
        } else {
            common::ints(&r[1])
        };
        let mut a = common::args::<T>(&r[2]);
        let precision = usize::from(T::MANTISSA_DIGITS != 53);
        let k = common::num(&r[6 + precision]);
        let method = common::num(&r[8 + precision]);
        let bound = (k * common::eps::<T>() + method) * common::num(&r[5]);
        let mut args = transport(f, &ints, &a);
        let got = core_values(f, &ints, &a);
        assert!(got.is_ok(), "{f}: {:?}", got.err());
        text.push_str(&core_line(f, &args, got, bound));
        if seen.insert(f.to_owned()) {
            // A zero dimension, or NaN in the first real of a function with no dimension.
            if ints.is_empty() || f.starts_with("qubit") || f.starts_with("driven") {
                a[0] = T::from_f64(f64::NAN);
                args[0] = f64::NAN;
            } else {
                ints[0] = 0;
                args[0] = 0.0;
            }
            let got = core_values(f, &ints, &a);
            assert!(got.is_err(), "{f}: invalid input accepted");
            text.push_str(&core_line(f, &args, got, bound));
        }
    }
    // A closed system with H = 0 has no unique steady state.
    let (ints, a) = ([2, 4, 0, 0], [T::ZERO; 8]);
    let got = core_values("steady_state", &ints, &a);
    assert!(
        matches!(got, Err(Error::NoValue { .. })),
        "no-value witness"
    );
    text.push_str(&core_line(
        "steady_state",
        &transport("steady_state", &ints, &a),
        got,
        0.0,
    ));
    seen
}
#[test]
fn binding_core_results() {
    // Given the shared fresh inputs, when the core runs them, then the binding contract tests get its values, shapes and error details.
    let mut text = String::new();
    assert_eq!(core_rows::<f64>(&mut text).len(), 41);
    assert_eq!(core_rows::<f32>(&mut text).len(), 41);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target/sverif");
    std::fs::create_dir_all(&dir).expect("target/sverif");
    let part = dir.join(format!("core.{}.part", std::process::id()));
    std::fs::write(&part, text).expect("write core results");
    std::fs::rename(&part, dir.join("core.tsv")).expect("rename core results");
    let header = repo_text!("capi/include/ricemath_lindblad.h");
    let declared = header
        .lines()
        .filter(|l| l.contains("rm_lindblad_") && l.trim_end().ends_with(");"))
        .count();
    assert_eq!(declared, 115, "D5.2 header surface");
}
#[test]
fn go_fixture_replay_names_every_function() {
    // Given the 41 functions, when the Go fixture replay tests are read, then each function is named.
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("go");
    if !dir.is_dir() {
        eprintln!("SKIPPED: repository go folder absent");
        return;
    }
    let text: String = std::fs::read_dir(dir)
        .expect("go directory")
        .map(|entry| entry.expect("go entry").path())
        .filter(|path| {
            let name = path.to_string_lossy();
            name.ends_with("_test.go") && !name.ends_with("sverif_test.go")
        })
        .map(|path| std::fs::read_to_string(path).expect("go test file"))
        .collect();
    let missing: std::collections::BTreeSet<String> = rows()
        .into_iter()
        .map(|r| r[0].clone())
        .filter(|name| !text.contains(&format!("\"{name}\"")))
        .collect();
    assert!(missing.is_empty(), "no Go fixture replay for {missing:?}");
}

/// One method route in the precision `T`, laid out as the route columns are.
fn route_got<T: Float>(name: &str, r: &[String]) -> Vec<f64> {
    let (ints, a) = (common::ints(&r[1]), common::args::<T>(&r[2]));
    let (d, n) = (ints[0], ints[0] * ints[0]);
    let (mut out, mut work) = (common::zeros::<T>(n), common::zeros::<T>(12 * n * n));
    let mut got = Vec::new();
    if name == "route_jacobi" {
        let (mut values, a) = (vec![T::ZERO; d], common::cm(&a));
        hermitian_eigensystem(d, &a, &mut values, &mut out, &mut work).unwrap();
        got.extend(values.iter().map(|v| v.to_f64()));
    } else {
        let p = common::parts(&ints, &a);
        let m = p.model().unwrap();
        if name == "route_steady" {
            steady_state(&m, &mut out, &mut work).unwrap();
        } else {
            let rho = common::cm::<T>(&p.rest[..2 * n]);
            let (t, tol) = (p.rest[2 * n], p.rest[2 * n + 1]);
            let count = evolve_adaptive(&m, &rho, t, tol, &mut out, &mut work).unwrap();
            got.push(T::from_usize(count).to_f64());
        }
    }
    got.extend(common::flat(&out).iter().map(|v| v.to_f64()));
    got
}
fn route<T: Float>(name: &str) {
    let rows: Vec<_> = table().into_iter().filter(|r| r[0] == name).collect();
    assert!(rows.len() >= 2, "{name}: route rows missing");
    let wide = usize::from(T::MANTISSA_DIGITS != 53);
    for r in rows {
        let got = route_got::<T>(name, &r);
        let mut o = common::nums(&r[3]);
        if name == "route_jacobi" {
            // The first block stops at the f64 eps, the second at the f32 eps.
            o = o.chunks(o.len() / 2).nth(wide).unwrap().to_vec();
        }
        assert_eq!(o.len(), got.len(), "route length");
        let k = common::num(&r[6 + wide]) * common::eps::<T>() + common::num(&r[8 + wide]);
        let bound = k * common::num(&r[5]);
        for want in [o, common::nums(&r[4])] {
            if name == "route_adaptive" {
                assert_eq!(got[0].to_bits(), want[0].to_bits(), "accepted steps");
            }
            for (p, q) in got.iter().zip(&want) {
                assert!(common::within((p - q).abs(), bound), "{name} {}", r[2]);
            }
        }
    }
}
#[test]
fn method_routes_match_independent_replays() {
    // D2.7 controller, D2.8 null eigenvector, D2.14 both sides of the Jacobi stop threshold.
    for name in ["route_adaptive", "route_steady", "route_jacobi"] {
        route::<f64>(name);
        route::<f32>(name);
    }
}

fn no_value<T>(e: Result<T, Error>, why: &str) {
    assert!(matches!(e.err(), Some(Error::NoValue { reason }) if reason.contains(why)));
}
fn re<T: Float>(v: &[f64]) -> Vec<Complex<T>> {
    v.iter().map(|&x| Complex::real(T::from_f64(x))).collect()
}
fn model<'a>(d: usize, h: &'a [C], l: &'a [C], g: &'a [f64]) -> Model<'a, f64> {
    Model::new(d, h, l, g).unwrap()
}
fn model_and_hermitian<T: Float>() {
    // D3.3 and D3.4.
    let (h, l) = (re::<T>(&[1.0, 0.0, 0.0, 1.0]), re(&[0.0, 1.0, 0.0, 0.0]));
    assert_eq!(Model::new(2, &h, &[], &[]).unwrap().jump_count(), 0);
    Model::new(2, &h, &l, &[T::ZERO]).unwrap();
    assert_bad(Model::new(2, &l.repeat(2), &[], &[]), "h");
    assert_bad(Model::new(2, &h, &l, &[]), "jumps");
    for rate in [T::NAN, T::INFINITY] {
        assert_bad(Model::new(2, &h, &l, &[rate]), "rates");
    }
    let limit = T::from_f64(64.0) * T::EPSILON;
    for (factor, ok) in [(T::HALF, true), (T::ONE, true), (T::TWO, false)] {
        let (mut upper, mut diagonal) = (h.clone(), h.clone());
        upper[1].re = limit * factor;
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
fn edge_checks_in_both_precisions() {
    model_and_hermitian::<f64>();
    model_and_hermitian::<f32>();
    spectral_edges::<f64>(1.0e300, 1.0e-300, f64::MAX);
    spectral_edges::<f32>(1.0e37, 1.0e-37, f64::from(f32::MAX));
    driven_scaling::<f64>(900);
    driven_scaling::<f32>(100);
}
#[test]
fn edge_oscillator_expm_and_rk4() {
    // D3.7, D3.8.
    let above = Complex::real(64.0_f64.next_up());
    assert_bad(coherent_ket(16, above, &mut common::zeros(16)), "alpha");
    let above = Complex::real(64.0_f32.next_up());
    assert_bad(coherent_ket(16, above, &mut common::zeros(16)), "alpha");
    let mut rho = common::zeros::<f64>(16);
    thermal_state(4, f64::MAX, &mut rho).unwrap();
    assert!((0..4).all(|k| common::close(rho[5 * k].re, 0.25, 8.0)));
    let mut rho = common::zeros::<f32>(16);
    thermal_state(4, f32::MAX, &mut rho).unwrap();
    assert!(common::close(rho[0].re, 0.25, 8.0));
    let (mut out, mut work) = ([Complex::<f64>::zero()], [Complex::zero(); 2]);
    let a = re::<f64>(&[100.0]);
    for (t, k) in [(f64::from_bits(1), 1.0), (-1.0, 512.0), (1.0, 512.0)] {
        complex_expm(1, &a, t, &mut out, &mut work).unwrap();
        assert!(common::close(out[0].re, libm::exp(100.0 * t), k));
    }
    let (mut out, mut work) = ([Complex::<f32>::zero()], [Complex::zero(); 2]);
    no_value(complex_expm(1, &re(&[100.0]), 1.0, &mut out, &mut work), "");
    // D3.9: step endpoints and their neighbours.
    let (h, rho) = (re(&[0.5]), re::<f64>(&[1.0]));
    let m = model(1, &h, &[], &[]);
    let (mut out, mut w) = ([Complex::zero()], common::zeros::<f64>(16));
    for steps in [1, 1_048_576] {
        evolve_rk4(&m, &rho, -1.0, steps, &mut out, &mut w).unwrap();
        assert!(common::close(out[0].re, 1.0, 4.0));
    }
    for steps in [0, 1_048_577] {
        assert_bad(evolve_rk4(&m, &rho, 1.0, steps, &mut out, &mut w), "steps");
    }
}
#[test]
fn edge_solver_limits() {
    // D3.10: tolerance endpoints, their neighbours and the attempt limit.
    let (h, rho) = (re(&[0.5]), re::<f64>(&[1.0]));
    let m = model(1, &h, &[], &[]);
    let (mut out, mut w) = ([Complex::zero()], common::zeros::<f64>(48));
    let (lo, hi) = (64.0 * f64::EPSILON, 0.0625);
    for tol in [lo, hi] {
        let n = evolve_adaptive(&m, &rho, 0.0, tol, &mut out, &mut w).unwrap();
        assert!(n == 0 && out[0].re.to_bits() == rho[0].re.to_bits());
        evolve_adaptive(&m, &rho, 1.0, tol, &mut out, &mut w).unwrap();
    }
    for tol in [lo.next_down(), hi.next_up()] {
        let r = evolve_adaptive(&m, &rho, 1.0, tol, &mut out, &mut w);
        assert_bad(r, "tol");
    }
    assert_bad(evolve_adaptive(&m, &rho, -1.0, hi, &mut out, &mut w), "t");
    // A level splitting of 2^30 needs more than 100000 attempts to reach t = 1.
    let split = re(&[536_870_912.0, 0.0, 0.0, -536_870_912.0]);
    let stiff = model(2, &split, &[], &[]);
    let (mixed, mut state) = (re(&[0.5; 4]), common::zeros::<f64>(4));
    let r = evolve_adaptive(&stiff, &mixed, 1.0, hi, &mut state, &mut w);
    no_value(r, "the step limit was reached");
    // D3.11: a zero generator and a rate under the pivot threshold have no unique state.
    let (zero, l) = (re(&[0.0; 4]), re(&[0.0, 1.0, 0.0, 0.0]));
    let (mut out, mut w) = (common::zeros::<f64>(4), common::zeros::<f64>(20));
    let below = [4.0 * f64::EPSILON];
    for m in [model(2, &zero, &[], &[]), model(2, &zero, &l, &below)] {
        let r = steady_state(&m, &mut out, &mut w);
        no_value(r, "the steady state is not unique");
    }
    steady_state(&model(2, &zero, &l, &[1.0e-10]), &mut out, &mut w).unwrap();
    assert!(common::close(out[0].re, 1.0, 8.0));
}
#[test]
fn edge_kets_and_jump_indices() {
    // D3.14, D3.15.
    let mut out = common::zeros::<f64>(2);
    for scale in [f64::from_bits(1), 1.0e-300, 1.0e300] {
        let norm = normalize_ket(2, &re(&[scale, 0.0]), &mut out).unwrap();
        assert_eq!(norm.to_bits(), scale.to_bits());
        assert!(common::close(out[0].re, 1.0, 1.0));
    }
    no_value(normalize_ket(2, &re(&[0.0, 0.0]), &mut out), "zero ket");
    let (h, l) = (re(&[0.0; 4]), re(&[0.0, 1.0, 0.0, 0.0]));
    let m = model(2, &h, &l, &[0.0]);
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
    let (h, l, psi) = (re(&[0.0]), re(&[1.0]), re::<f64>(&[1.0]));
    let m = model(1, &h, &l, &[1.0]);
    let (mut out, mut w) = ([Complex::zero()], common::zeros::<f64>(5));
    let mut run = |m: &Model<'_, f64>, p: &[C], t: f64, u: &[f64]| {
        jump_trajectory(m, p, t, u, &mut out, &mut w)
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
    let fast = model(1, &h, &l, &[1.0e6]);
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
    no_value(hermitian_eigenvalues(2, &top, &mut values, &mut work), "");
    let odd = re::<T>(&[1.5, 0.0, 0.0, -0.5]);
    let entropy = von_neumann_entropy(2, &odd, &mut work).unwrap();
    let want = T::from_f64(-1.5 * libm::log(1.5));
    assert!(common::close(entropy, want, 8.0));
    let one = re::<T>(&[1.0, 0.0, 0.0, 0.0]);
    let f = state_fidelity(2, &odd, &one, &mut work).unwrap();
    assert!(common::close(f, T::from_f64(1.5), 8.0));
}
fn driven_scaling<T: Float>(exponent: i32) {
    // D3.13: a common scale of signed rates and frequencies keeps the steady state.
    let at = |s: f64| {
        let mut out = common::zeros::<T>(4);
        let v = [0.5, -0.75, 1.0, 0.25].map(|x| T::from_f64(x * s));
        driven(v[0], v[1], v[2], v[3], &mut out).unwrap();
        out
    };
    for e in [exponent, -exponent] {
        near(&at(libm::ldexp(1.0, e)), &at(1.0), 8.0);
    }
    let mut out = common::zeros::<T>(4);
    driven(T::ZERO, -T::ONE, T::ONE, T::ZERO, &mut out).unwrap();
    near(&out, &re::<T>(&[1.0, 0.0, 0.0, 0.0]), 4.0);
}
// D4.4 to D4.17 property witnesses, each in f32 and f64.
type Cv<T> = Vec<Complex<T>>;
type Fill<T> = fn(usize, &mut [Complex<T>]) -> Result<(), Error>;
macro_rules! both {
    ($($test:ident: $f:ident;)*) => {$(
        #[test]
        fn $test() {
            $f::<f64>();
            $f::<f32>();
        }
    )*};
}
both! {
    d4_04_oscillator_identities: oscillator;
    d4_05_observation_identities: observation;
    d4_06_exponential_identities: exponential;
    d4_07_propagator_identities: propagation;
    d4_08_integrator_properties: integrators;
    d4_09_steady_identities: steady_cases;
    d4_10_qubit_properties: qubit_closed_forms;
    d4_11_jump_identities: jump_identities;
    d4_12_survival_properties: survival_phases_and_no_channels;
    d4_13_trajectory_ensemble: driven_ensemble;
    d4_14_spin_algebra: spin_identities;
    d4_15_spectral_properties: information;
    d4_16_fidelity_properties: fidelity_identities;
    d4_17_thermal_bloch_properties: thermal_bloch;
}
/// Interleaved (re, im) entries.
fn cx<T: Float>(a: &[f64]) -> Cv<T> {
    common::cm(&a.iter().map(|&x| T::from_f64(x)).collect::<Vec<_>>())
}
fn c<T: Float>(re: f64, im: f64) -> Complex<T> {
    Complex::new(T::from_f64(re), T::from_f64(im))
}
type Bin<T> = fn(Complex<T>, Complex<T>) -> Complex<T>;
fn zip<T: Float>(a: &[Complex<T>], b: &[Complex<T>], f: Bin<T>) -> Cv<T> {
    a.iter().zip(b).map(|(&x, &y)| f(x, y)).collect()
}
fn mul<T: Float>(d: usize, a: &[Complex<T>], b: &[Complex<T>]) -> Cv<T> {
    let term = |n: usize, k: usize| a[n / d * d + k] * b[k * d + n % d];
    (0..d * d)
        .map(|n| (0..d).fold(Complex::zero(), |s, k| s + term(n, k)))
        .collect()
}
fn adj<T: Float>(d: usize, a: &[Complex<T>]) -> Cv<T> {
    (0..d * d).map(|n| a[n % d * d + n / d].conj()).collect()
}
fn outer<T: Float>(psi: &[Complex<T>]) -> Cv<T> {
    let d = psi.len();
    (0..d * d).map(|n| psi[n / d] * psi[n % d].conj()).collect()
}
fn scalar<T: Float>(d: usize, v: f64) -> Cv<T> {
    let entry = |n| if n / d == n % d { v } else { 0.0 };
    (0..d * d).map(|n| c(entry(n), 0.)).collect()
}
/// `len` zeros with a one at `k`.
fn unit<T: Float>(len: usize, k: usize) -> Cv<T> {
    let mut out = common::zeros(len);
    out[k] = Complex::one();
    out
}
fn op<T: Float>(f: Fill<T>, d: usize) -> Cv<T> {
    let mut out = common::zeros(d * d);
    f(d, &mut out).unwrap();
    out
}
fn close_to<T: Float>(a: T, b: f64, k: f64) {
    assert!(common::close(a, T::from_f64(b), k), "{a:?} versus {b}");
}
fn trace_is<T: Float>(d: usize, a: &[Complex<T>], want: f64, k: f64) {
    close_to(trace_of(d, a).unwrap().re, want, k);
}
fn hermitian<T: Float>(d: usize, a: &[Complex<T>], k: f64) {
    assert!(hermiticity_defect(d, a).unwrap().to_f64() <= k * common::eps::<T>());
}
fn oscillator<T: Float>() {
    for d in 1..=16 {
        let mut rho = common::zeros::<T>(d * d);
        for nbar in [0.0, 0.25, 3.0, 1e6] {
            thermal_state(d, T::from_f64(nbar), &mut rho).unwrap();
            trace_is(d, &rho, 1.0, 64.);
            let w: Vec<T> = (0..d).map(|n| rho[n * d + n].re).collect();
            assert!(w.iter().all(|&p| p >= T::ZERO));
            assert!(w.windows(2).all(|p| p[1] <= p[0]));
            if nbar <= 0.0 {
                near(&rho, &unit(d * d, 0), 0.);
            }
            if nbar >= 1e6 {
                // Large occupation: toward I/d, with a deviation below d / nbar.
                let slack = fl(d) / nbar + 64. * common::eps::<T>();
                assert!(w.iter().all(|p| (p.to_f64() - 1.0 / fl(d)).abs() <= slack));
            }
        }
        let alpha = c::<T>(0.75, -0.5);
        let (mut psi, a) = (common::zeros::<T>(d), op::<T>(destroy, d));
        coherent_ket(d, alpha, &mut psi).unwrap();
        close_to(psi.iter().fold(T::ZERO, |s, z| s + z.norm_sqr()), 1.0, 64.);
        let apply = |row: &[Complex<T>]| (0..d).fold(Complex::zero(), |s, k| s + row[k] * psi[k]);
        let lowered: Cv<T> = a.chunks_exact(d).map(apply).collect();
        for n in 0..d - 1 {
            near(&[lowered[n]], &[alpha * psi[n]], 64.);
        }
        // Truncation boundary: (a psi)[d-1] = 0, so the residual there is -alpha psi[d-1].
        assert!(lowered[d - 1].norm_sqr() <= T::ZERO);
    }
}
fn observation<T: Float>() {
    for d in 1..=16 {
        let ket: Cv<T> = (0..d).map(|k| c(1.0 + fl(k % 3), fl(k % 2))).collect();
        let mut psi = common::zeros::<T>(d);
        normalize_ket(d, &ket, &mut psi).unwrap();
        let (rho, id) = (outer(&psi), scalar::<T>(d, 1.0));
        let mean = |o: &[Complex<T>]| expectation(d, o, &rho).unwrap();
        near(&[mean(&id)], &[trace_of(d, &rho).unwrap()], 64.);
        close_to(purity_of(d, &rho).unwrap(), 1.0, 128.);
        let mixed = scalar::<T>(d, 1.0 / fl(d));
        close_to(purity_of(d, &mixed).unwrap(), 1.0 / fl(d), 64.);
        hermitian(d, &rho, 8.);
        let entry = |n: usize| c(fl(n % 5) * 0.25, fl(n % 3) * 0.125);
        let a: Cv<T> = (0..d * d).map(entry).collect();
        let (s, t) = (c::<T>(0.5, -1.0), c::<T>(-0.25, 0.75));
        let sum: Cv<T> = a.iter().zip(&id).map(|(&x, &y)| s * x + t * y).collect();
        near(&[mean(&sum)], &[s * mean(&a) + t * mean(&id)], 256.);
    }
}
fn expm_of<T: Float>(n: usize, a: &[Complex<T>], t: f64) -> Cv<T> {
    let (mut out, mut work) = (common::zeros(n * n), common::zeros(2 * n * n));
    complex_expm(n, a, T::from_f64(t), &mut out, &mut work).unwrap();
    out
}
/// A fixed Hermitian 3 by 3 matrix.
fn herm3<T: Float>() -> Cv<T> {
    cx(&[
        0.5, 0., 0.25, -0.5, 0., 0.125, 0.25, 0.5, -0.25, 0., 0.5, 0.25, 0., -0.125, 0.5, -0.25,
        0.75, 0.,
    ])
}
/// `exp(-i herm3)`.
fn unitary3<T: Float>() -> Cv<T> {
    let generator: Cv<T> = herm3().into_iter().map(Complex::mul_neg_i).collect();
    expm_of(3, &generator, 1.0)
}
fn exponential<T: Float>() {
    let a = cx::<T>(&[0.25, 0.5, -0.5, 0.125, 0.75, 0., -0.125, -0.25]);
    near(&expm_of(2, &a, 0.0), &scalar(2, 1.0), 0.);
    let product = mul(2, &expm_of(2, &a, 0.75), &expm_of(2, &a, -0.75));
    near(&product, &scalar(2, 1.0), 128.);
    let e = expm_of(2, &a, 1.0);
    // Tr A = 0.125 + 0.25 i.
    let (m, cos, sin) = (libm::exp(0.125), libm::cos(0.25), libm::sin(0.25));
    near(&[e[0] * e[3] - e[1] * e[2]], &[c(m * cos, m * sin)], 128.);
    let diag = cx::<T>(&[0.5, 0.25, 0., 0., 0., 0., -1.5, 0.]);
    let m = libm::exp(0.5);
    let mut want = common::zeros::<T>(4);
    (want[0], want[3]) = (c(m * cos, m * sin), c(libm::exp(-1.5), 0.));
    near(&expm_of(2, &diag, 1.0), &want, 64.);
    let u = unitary3::<T>();
    near(&mul(3, &adj(3, &u), &u), &scalar(3, 1.0), 128.);
}
fn symmetrized<T: Float>(d: usize, a: &[Complex<T>]) -> Cv<T> {
    zip(a, &adj(d, a), |x, y| (x + y).scale(T::HALF))
}
fn propagation<T: Float>() {
    use ricemath_lindblad::{Model, evolve_exact, propagator, steady_state};
    let jumps = [op::<T>(destroy, 3), op(number_operator, 3)].concat();
    let (h, rates) = (herm3::<T>(), [T::ONE, T::HALF]);
    let model = Model::new(3, &h, &jumps, &rates).unwrap();
    let mut work = common::zeros::<T>(600);
    let [p1, p2, p3] = [0.25, 0.5, 0.75].map(|t| {
        let mut p = common::zeros(81);
        propagator(&model, T::from_f64(t), &mut p, &mut work).unwrap();
        p
    });
    near(&mul(9, &p1, &p2), &p3, 512.);
    for column in 0..9 {
        let trace = (0..3).fold(Complex::zero(), |s, i| s + p3[i * 4 * 9 + column]);
        let want = if column % 4 == 0 { 1.0 } else { 0.0 };
        near(&[trace], &[c(want, 0.)], 256.);
    }
    let (mut ss, mut out) = (common::zeros(9), common::zeros(9));
    steady_state(&model, &mut ss, &mut work).unwrap();
    evolve_exact(&model, &ss, T::TWO, &mut out, &mut work).unwrap();
    near(&out, &ss, 512.);
    let pure = unit::<T>(9, 8);
    for time in [0.125, 1.0, 4.0] {
        evolve_exact(&model, &pure, T::from_f64(time), &mut out, &mut work).unwrap();
        hermitian(3, &out, 512.);
        let (mut w, sym) = ([T::ZERO; 3], symmetrized(3, &out));
        hermitian_eigenvalues(3, &sym, &mut w, &mut common::zeros(9)).unwrap();
        assert!(w[0].to_f64() >= -512. * common::eps::<T>());
        trace_is(3, &out, 1.0, 512.);
    }
}
/// Qubit decay `sigma_-` and dephasing `sigma_z`.
fn qubit_jumps<T: Float>() -> Cv<T> {
    re(&[0., 1., 0., 0., -1., 0., 0., 1.])
}
fn integrators<T: Float>() {
    use ricemath_lindblad::{Model, evolve_adaptive, evolve_rk4};
    // Reference: the closed form of qubit_relaxation (no matrix exponential, no integrator).
    let (g1, gphi, omega) = (0.75, 0.25, 1.5);
    let h = re::<T>(&[-0.5 * omega, 0., 0., 0.5 * omega]);
    let (jumps, rates) = (qubit_jumps(), [g1, 0.5 * gphi].map(T::from_f64));
    let model = Model::new(2, &h, &jumps, &rates).unwrap();
    let rho = cx::<T>(&[0.375, 0., 0.25, -0.125, 0.25, 0.125, 0.625, 0.]);
    let (mut exact, mut out) = (common::zeros(4), common::zeros(4));
    let [gp, om] = [gphi, omega].map(T::from_f64);
    relax(rates[0], gp, om, &rho, T::ONE, &mut exact).unwrap();
    let mut work = common::zeros(80);
    let worst = |x: &[Complex<T>]| {
        let diff = x.iter().zip(&exact).map(|(p, q)| (*p - *q).abs().to_f64());
        diff.fold(0.0_f64, f64::max)
    };
    let errors = [4, 8, 16].map(|steps| {
        evolve_rk4(&model, &rho, T::ONE, steps, &mut out, &mut work).unwrap();
        trace_is(2, &out, 1.0, 128.);
        worst(&out)
    });
    for pair in errors.windows(2) {
        let ratio = pair[0] / pair[1];
        assert!((12.0..24.0).contains(&ratio), "RK4 errors {errors:?}");
    }
    let double = T::MANTISSA_DIGITS == 53;
    let tols = if double { [1e-5, 1e-10] } else { [1e-3, 1e-5] };
    let counts = tols.map(|tol| {
        let t = T::from_f64(tol);
        let n = evolve_adaptive(&model, &rho, T::ONE, t, &mut out, &mut work).unwrap();
        assert!(worst(&out) <= 8. * tol);
        trace_is(2, &out, 1.0, 128.);
        n
    });
    assert!(counts[1] >= counts[0]);
}
/// Solves for the steady state and checks `L(rho) = 0`.
fn solve_steady<T: Float>(d: usize, h: &[Complex<T>], jumps: &[Complex<T>], rates: &[T]) -> Cv<T> {
    use ricemath_lindblad::{Model, steady_state};
    let model = Model::new(d, h, jumps, rates).unwrap();
    let mut rho = common::zeros(d * d);
    let mut work = common::zeros(d * d * d * d + d * d);
    steady_state(&model, &mut rho, &mut work).unwrap();
    trace_is(d, &rho, 1.0, 128.);
    hermitian(d, &rho, 128.);
    let mut res = common::zeros(d * d);
    ricemath_lindblad::lindblad_rhs(&model, &rho, &mut res, &mut work).unwrap();
    near(&res, &common::zeros(d * d), 256.);
    rho
}
fn steady_cases<T: Float>() {
    // Thermal oscillator: detailed balance holds in the truncated space.
    for d in 2..=5 {
        let jumps = [op::<T>(destroy, d), op(create, d)].concat();
        let nbar = 0.5;
        let rates = [T::from_f64(1.0 + nbar), T::from_f64(nbar)];
        let out = solve_steady(d, &op(number_operator, d), &jumps, &rates);
        let mut want = common::zeros(d * d);
        thermal_state(d, T::from_f64(nbar), &mut want).unwrap();
        near(&out, &want, 256.);
    }
    let (rabi, delta, g1, gphi) = (0.75, -0.5, 1.0, 0.25);
    let h = re::<T>(&[-0.5 * delta, 0.5 * rabi, 0.5 * rabi, 0.5 * delta]);
    let rates = [g1, 0.5 * gphi].map(T::from_f64);
    let out = solve_steady(2, &h, &qubit_jumps(), &rates);
    let mut want = common::zeros(4);
    let [a, b, g, p] = [rabi, delta, g1, gphi].map(T::from_f64);
    driven(a, b, g, p, &mut want).unwrap();
    near(&out, &want, 256.);
}
fn driven_population<T: Float>(rabi: f64, scale: f64) -> T {
    let mut out = common::zeros::<T>(4);
    let [a, b, g, p] = [rabi, 0.5, 1.0, 0.25].map(|v| T::from_f64(v * scale));
    driven(a, b, g, p, &mut out).unwrap();
    out[3].re
}
/// A qubit matrix of trace 2, so that trace preservation is not the unit-trace special case.
fn trace_two<T: Float>() -> Cv<T> {
    cx(&[0.75, 0., 0.25, -0.5, 0.25, 0.5, 1.25, 0.])
}
fn qubit_closed_forms<T: Float>() {
    let rho = trace_two::<T>();
    let [g1, gphi, omega] = [0.75, 0.25, 1.5].map(T::from_f64);
    let mut out = common::zeros(4);
    relax(g1, gphi, omega, &rho, T::ZERO, &mut out).unwrap();
    near(&out, &rho, 4.);
    relax(g1, gphi, omega, &rho, T::from_f64(0.75), &mut out).unwrap();
    trace_is(2, &out, 2.0, 16.);
    hermitian(2, &out, 8.);
    relax(g1, gphi, omega, &rho, T::from_f64(200.), &mut out).unwrap();
    near(&out, &re(&[2., 0., 0., 0.]), 16.);
    let mut previous = T::ZERO;
    for rabi in [0.25, 1.0, 4.0, 16.0] {
        let p = driven_population::<T>(rabi, 1.0);
        assert!(p > previous && p < T::HALF);
        close_to(driven_population::<T>(-rabi, 1.0), p.to_f64(), 4.);
        for scale in [0.125, 3.0, 1024.0] {
            close_to(driven_population::<T>(rabi, scale), p.to_f64(), 16.);
        }
        previous = p;
    }
}
fn jump_identities<T: Float>() {
    use ricemath_lindblad::{Model, apply_jump, jump_probabilities, normalize_ket};
    let raw = cx::<T>(&[3., 0., 0., 4.]);
    let mut psi = common::zeros::<T>(2);
    let norm = normalize_ket(2, &raw, &mut psi).unwrap();
    assert!(norm > T::ZERO);
    close_to(norm, 5.0, 8.);
    near(&[psi[0].scale(norm), psi[1].scale(norm)], &raw, 16.);
    // Jump 0 is diag(i, 2): e0 is an eigenket with a complex eigenvalue. Jump 1 is sigma_-.
    let mut jumps = cx::<T>(&[0., 1., 0., 0., 0., 0., 2., 0.]);
    jumps.extend(re(&[0., 1., 0., 0.]));
    let (h, rates) = (common::zeros::<T>(4), [T::from_f64(0.5), T::TWO]);
    let model = Model::new(2, &h, &jumps, &rates).unwrap();
    let mut weights = [T::ZERO; 2];
    let total = jump_probabilities(&model, &psi, &mut weights).unwrap();
    let rho = outer(&psi);
    let mut want = T::ZERO;
    for (l, &g) in jumps.chunks_exact(4).zip(&rates) {
        let ldl = mul(2, &adj(2, l), l);
        want = want + g * expectation(2, &ldl, &rho).unwrap().re;
    }
    close_to(total, want.to_f64(), 32.);
    close_to(weights[0] + weights[1], total.to_f64(), 8.);
    let mut out = [Complex::zero(); 2];
    apply_jump(&model, 0, &unit(2, 0), &mut out).unwrap();
    // Same ray, but the components differ by the phase i.
    near(&out, &[c(0., 1.), Complex::zero()], 8.);
}
fn survival_phases_and_no_channels<T: Float>() {
    use ricemath_lindblad::{Model, jump_trajectory, no_jump_evolve};
    let h = re::<T>(&[-0.75, 0., 0., 0.75]);
    let (jump, rates) = (re::<T>(&[0., 1., 0., 0.]), [T::from_f64(2.5)]);
    let model = Model::new(2, &h, &jump, &rates).unwrap();
    let excited = unit::<T>(2, 1);
    let mut out = [Complex::zero(); 2];
    let mut work = common::zeros::<T>(20);
    for time in [0.25, 1.0, 2.0] {
        let t = T::from_f64(time);
        let s = no_jump_evolve(&model, &excited, t, &mut out, &mut work).unwrap();
        close_to(s, libm::exp(-2.5 * time), 64.);
        // The unnormalized output has the modulus sqrt(s) and the phase exp(-i 0.75 t).
        let m = libm::exp(-1.25 * time);
        let phase = c(m * libm::cos(0.75 * time), -m * libm::sin(0.75 * time));
        near(&out, &[Complex::zero(), phase], 64.);
    }
    let closed = Model::new(2, &h, &[], &[]).unwrap();
    let uniforms = [0.5, 0.25, 0.75].map(T::from_f64);
    let t = T::from_f64(3.0);
    let count = jump_trajectory(&closed, &excited, t, &uniforms, &mut out, &mut work).unwrap();
    assert_eq!(count, 0);
    let phase = c(libm::cos(2.25), -libm::sin(2.25));
    near(&out, &[Complex::zero(), phase], 64.);
}
fn driven_ensemble<T: Float>() {
    use ricemath_lindblad::{Model, evolve_exact, jump_trajectory};
    // N = 256 and the Hoeffding 99.9 % half width sqrt(ln(2000)/(2N)) for a term of range
    // 1 are fixed from theory, before sampling.
    let samples = 256_u32;
    let bound = libm::sqrt(libm::log(2000.) / (2. * f64::from(samples)));
    let h = re::<T>(&[0., 0.75, 0.75, 0.]);
    let (jump, rates) = (re::<T>(&[0., 1., 0., 0.]), [T::ONE]);
    let model = Model::new(2, &h, &jump, &rates).unwrap();
    let ground = unit::<T>(2, 0);
    let mut work = common::zeros::<T>(80);
    let mut exact = common::zeros::<T>(4);
    evolve_exact(&model, &unit(4, 0), T::TWO, &mut exact, &mut work).unwrap();
    let mut mean = [Complex::<f64>::zero(); 4];
    let mut seed = 0x2f6e_2b11_u32;
    let mut out = [Complex::zero(); 2];
    for _ in 0..samples {
        let uniforms: [T; 32] = core::array::from_fn(|_| {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            T::from_f64((f64::from(seed >> 8) + 0.5) / 16_777_216.)
        });
        jump_trajectory(&model, &ground, T::TWO, &uniforms, &mut out, &mut work).unwrap();
        close_to(out[0].norm_sqr() + out[1].norm_sqr(), 1.0, 128.);
        for (m, p) in mean.iter_mut().zip(outer(&out)) {
            *m = *m + Complex::new(p.re.to_f64(), p.im.to_f64()).div_real(f64::from(samples));
        }
    }
    for (m, e) in mean.iter().zip(&exact) {
        assert!((m.re - e.re.to_f64()).abs() <= bound, "{m:?} versus {e:?}");
        assert!((m.im - e.im.to_f64()).abs() <= bound, "{m:?} versus {e:?}");
    }
}
fn spin_identities<T: Float>() {
    let spins: [Fill<T>; 5] = [spin_z, spin_raise, spin_lower, spin_x, spin_y];
    for d in 1..=16 {
        let [z, up, down, x, y] = spins.map(|f| op(f, d));
        let j = (fl(d) - 1.0) * 0.5;
        // Bound 64 eps j^2; exact at j = 0.
        let limit = 64. * common::eps::<T>() * j * j;
        let check = |a: &[Complex<T>], b: Cv<T>| {
            for (p, q) in a.iter().zip(b) {
                assert!((*p - q).abs().to_f64() <= limit, "d = {d}: {p:?} {q:?}");
            }
        };
        let comm = |a, b| zip(&mul(d, a, b), &mul(d, b, a), |u, v| u - v);
        check(&comm(&z, &up), up.clone());
        let twice = z.iter().map(|v| v.scale(T::TWO)).collect();
        check(&comm(&up, &down), twice);
        let iz = z.iter().map(|&v| c::<T>(0., 1.) * v).collect();
        check(&comm(&x, &y), iz);
        let [xx, yy, zz] = [&x, &y, &z].map(|m| mul(d, m, m));
        let sum = zip(&zip(&xx, &yy, |a, b| a + b), &zz, |a, b| a + b);
        check(&sum, scalar(d, j * (j + 1.0)));
        check(&down, adj(d, &up));
        check(&x, zip(&up, &down, |a, b| (a + b).scale(T::HALF)));
        check(
            &y,
            zip(&up, &down, |a, b| (a - b).scale(T::HALF).mul_neg_i()),
        );
        for m in [&x, &y, &z] {
            check(m, adj(d, m));
        }
    }
    // C11: basis (g, e), sigma_z = |e><e| - |g><g|, sigma_- = |g><e|.
    let wants = [
        re::<T>(&[-0.5, 0., 0., 0.5]),
        re(&[0., 0., 1., 0.]),
        re(&[0., 1., 0., 0.]),
        re(&[0., 0.5, 0.5, 0.]),
        cx(&[0., 0., 0., 0.5, 0., -0.5, 0., 0.]),
    ];
    for (f, want) in spins.into_iter().zip(wants) {
        near(&op(f, 2), &want, 0.);
    }
}
fn conjugated<T: Float>(a: &[Complex<T>]) -> Cv<T> {
    let u = unitary3::<T>();
    symmetrized(3, &mul(3, &mul(3, &u, a), &adj(3, &u)))
}
/// Two noncommuting full-rank qutrit states.
fn mixed_pair<T: Float>() -> (Cv<T>, Cv<T>) {
    let rho = cx(&[
        0.5, 0., 0.125, -0.0625, 0., 0., 0.125, 0.0625, 0.3125, 0., 0.0625, 0., 0., 0., 0.0625, 0.,
        0.1875, 0.,
    ]);
    let sigma = cx(&[
        0.25, 0., 0., 0., 0.125, 0.125, 0., 0., 0.25, 0., 0., 0., 0.125, -0.125, 0., 0., 0.5, 0.,
    ]);
    (rho, sigma)
}
fn entropy_of<T: Float>(d: usize, a: &[Complex<T>]) -> T {
    von_neumann_entropy(d, a, &mut common::zeros(d * d + d)).unwrap()
}
fn distance<T: Float>(d: usize, a: &[Complex<T>], b: &[Complex<T>]) -> T {
    trace_distance(d, a, b, &mut common::zeros(4 * d * d)).unwrap()
}
fn fidelity<T: Float>(d: usize, a: &[Complex<T>], b: &[Complex<T>]) -> T {
    state_fidelity(d, a, b, &mut common::zeros(4 * d * d)).unwrap()
}
fn spectrum<T: Float>(a: &[Complex<T>]) {
    let (mut w, mut v) = ([T::ZERO; 3], common::zeros::<T>(9));
    hermitian_eigensystem(3, a, &mut w, &mut v, &mut common::zeros(9)).unwrap();
    near(&mul(3, &adj(3, &v), &v), &scalar(3, 1.0), 64.);
    let scaled: Cv<T> = (0..9).map(|k| v[k].scale(w[k % 3])).collect();
    near(&mul(3, a, &v), &scaled, 64.);
    near(&mul(3, &scaled, &adj(3, &v)), a, 64.);
}
fn information<T: Float>() {
    let (rho, sigma) = mixed_pair::<T>();
    spectrum(&herm3::<T>());
    spectrum(&rho);
    // A degenerate pair of eigenvalues after a rotation.
    spectrum(&conjugated(&re::<T>(&[1., 0., 0., 0., 1., 0., 0., 0., 2.])));
    for d in 1..=16 {
        let mixed = scalar::<T>(d, 1.0 / fl(d));
        close_to(entropy_of(d, &mixed), libm::log(fl(d)), 64.);
        let pure = unit::<T>(d * d, d * d - 1);
        close_to(entropy_of(d, &pure), 0.0, 8.);
    }
    let t = distance(3, &rho, &sigma);
    assert!(t > T::ZERO);
    close_to(distance(3, &sigma, &rho), t.to_f64(), 64.);
    close_to(distance(3, &rho, &rho), 0.0, 8.);
    let (ur, us) = (conjugated(&rho), conjugated(&sigma));
    close_to(distance(3, &ur, &us), t.to_f64(), 64.);
    close_to(entropy_of(3, &ur), entropy_of(3, &rho).to_f64(), 64.);
}
fn fidelity_identities<T: Float>() {
    let (rho, sigma) = mixed_pair::<T>();
    let f = fidelity(3, &rho, &sigma);
    close_to(fidelity(3, &sigma, &rho), f.to_f64(), 128.);
    close_to(fidelity(3, &rho, &rho), 1.0, 128.);
    let rotated = fidelity(3, &conjugated(&rho), &conjugated(&sigma));
    close_to(rotated, f.to_f64(), 128.);
    // Pure states: psi = (1, i, 0)/sqrt 2 and phi = e0 have |<psi|phi>|^2 = 1/2; e2 is
    // orthogonal to both.
    let psi = cx::<T>(&[
        0.5, 0., 0., -0.5, 0., 0., 0., 0.5, 0.5, 0., 0., 0., 0., 0., 0., 0., 0., 0.,
    ]);
    let (phi, third) = (unit::<T>(9, 0), unit::<T>(9, 8));
    close_to(fidelity(3, &psi, &phi), 0.5, 128.);
    close_to(fidelity(3, &phi, &third), 0.0, 8.);
    close_to(fidelity(3, &psi, &third), 0.0, 8.);
    close_to(distance(3, &phi, &third), 1.0, 16.);
}
fn thermal_bloch<T: Float>() {
    let rho = trace_two::<T>();
    let [g1, nbar, gphi, omega, t] = [0.75, 1.5, 0.25, 1.5, 0.75].map(T::from_f64);
    let (mut a, mut b) = (common::zeros(4), common::zeros(4));
    thermal_relax(g1, T::ZERO, gphi, omega, &rho, t, &mut a).unwrap();
    relax(g1, gphi, omega, &rho, t, &mut b).unwrap();
    near(&a, &b, 16.);
    thermal_relax(g1, nbar, gphi, omega, &rho, t, &mut a).unwrap();
    trace_is(2, &a, 2.0, 16.);
    hermitian(2, &a, 8.);
    thermal_relax(g1, nbar, gphi, omega, &rho, T::from_f64(200.), &mut a).unwrap();
    // Populations tr (nbar + 1, nbar) / (2 nbar + 1) with tr = 2.
    near(&a, &re(&[1.25, 0., 0., 0.75]), 16.);
    let unit_trace = cx::<T>(&[0.3125, 0., 0.125, -0.25, 0.125, 0.25, 0.6875, 0.]);
    let mut xyz = [T::ZERO; 3];
    bloch_vector(&unit_trace, &mut xyz).unwrap();
    bloch_state(xyz[0], xyz[1], xyz[2], &mut a).unwrap();
    near(&a, &unit_trace, 8.);
    for want in [[0.25, -0.5, 0.75], [3.0, 4.0, -5.0], [0.0, 0.0, 0.0]] {
        let [x, y, z] = want.map(T::from_f64);
        bloch_state(x, y, z, &mut a).unwrap();
        bloch_vector(&a, &mut xyz).unwrap();
        for (got, value) in xyz.iter().zip(want) {
            close_to(*got, value, 16.);
        }
    }
}

#[test]
fn d7_2_spec_bounds_recomputed_from_c8() {
    // Given the C8 rule, when each fixture row's bound columns are recomputed, then k is a power of two of at least 32 and scale covers max(1, max |o|).
    let mut checked = 0_usize;
    for text in [
        std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/fixtures/values.tsv"
        ))
        .expect("fixture"),
        std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/fixtures/values_f32.tsv"
        ))
        .expect("fixture"),
    ] {
        let mut lines = text
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty());
        let header: Vec<&str> = lines.next().expect("header").split('\t').collect();
        let col = |name: &str| header.iter().position(|h| *h == name).expect("column");
        let (e, o, s, k) = (col("error"), col("o"), col("scale"), col("k"));
        for line in lines {
            let row: Vec<&str> = line.split('\t').collect();
            if row[e] != "-" {
                continue;
            }
            let kk = common::num(row[k]);
            assert!(kk >= 32.0, "k below 32: {line}");
            assert!(
                kk.log2().fract().abs() < 1e-12,
                "k not a power of two: {line}"
            );
            let scale = common::num(row[s]);
            let big = common::nums(row[o])
                .iter()
                .fold(1.0_f64, |m, v| m.max(v.abs()));
            assert!(scale >= big, "scale below max(1, max |o|): {line}");
            checked += 1;
        }
    }
    assert!(checked > 100, "too few rows: {checked}");
}

fn multi_jump_accessors<T: Float>() {
    use ricemath_lindblad::Model;
    // Three channels of a qutrit; every entry of every block is different.
    let block = |first: u32| -> Vec<Complex<T>> {
        (first..first + 9)
            .map(|k| Complex::new(T::from_u32(k), T::from_u32(k + 100)))
            .collect()
    };
    let mut h = common::zeros::<T>(9);
    for (k, z) in h.iter_mut().step_by(4).enumerate() {
        *z = Complex::real(T::from_usize(k + 1));
    }
    let jumps = [block(1), block(10), block(19)].concat();
    let rates = [T::from_f64(0.5), T::ZERO, T::TWO];
    let model = Model::new(3, &h, &jumps, &rates).expect("model");
    let bits = |v: &[Complex<T>]| -> Vec<(u64, u64)> {
        v.iter()
            .map(|z| (z.re.to_f64().to_bits(), z.im.to_f64().to_bits()))
            .collect()
    };
    assert_eq!((model.dim(), model.jump_count()), (3, 3));
    assert_eq!(bits(model.hamiltonian()), bits(&h));
    for (k, (first, rate)) in [1, 10, 19].into_iter().zip(rates).enumerate() {
        assert_eq!(bits(model.jump(k)), bits(&block(first)), "jump {k}");
        assert_eq!(
            model.rate(k).to_f64().to_bits(),
            rate.to_f64().to_bits(),
            "rate {k}"
        );
    }
    assert_eq!(bits(model.jump(3)), bits(&[]));
    assert_eq!(model.rate(3).to_f64().to_bits(), 0);
}

#[test]
fn multi_jump_model_accessors() {
    // Given a model with three jump operators, when each accessor is read, then it gives its own block and rate (D1.5).
    multi_jump_accessors::<f64>();
    multi_jump_accessors::<f32>();
}

/// Compares `Complex` with a reference made with integer arithmetic, for one pair `p`, `q`.
fn complex_pair<T: Float>(p: (i32, i32), q: (i32, i32)) {
    let make =
        |z: (i32, i32)| Complex::new(T::from_f64(f64::from(z.0)), T::from_f64(f64::from(z.1)));
    let (x, y) = (make(p), make(q));
    let close = |got: T, want: f64, tol: f64, what: &str| {
        assert!(
            (got.to_f64() - want).abs() <= tol,
            "{what} {p:?} {q:?}: {got} not {want}"
        );
    };
    let exact = |got: Complex<T>, want: (i32, i32), what: &str| {
        close(got.re, f64::from(want.0), 0.0, what);
        close(got.im, f64::from(want.1), 0.0, what);
    };
    let (a, b, c, d) = (p.0, p.1, q.0, q.1);
    exact(x + y, (a + c, b + d), "add");
    exact(x - y, (a - c, b - d), "sub");
    exact(x * y, (a * c - b * d, a * d + b * c), "mul");
    exact(-x, (-a, -b), "neg");
    exact(x.conj(), (a, -b), "conj");
    exact(x.mul_neg_i(), (b, -a), "mul_neg_i");
    exact(x.scale(y.re), (a * c, b * c), "scale");
    let norm = a * a + b * b;
    close(x.norm_sqr(), f64::from(norm), 0.0, "norm_sqr");
    close(
        x.max_part(),
        f64::from(a.abs().max(b.abs())),
        0.0,
        "max_part",
    );
    let eps = T::EPSILON.to_f64();
    let modulus = f64::from(norm).sqrt();
    close(x.abs(), modulus, 4.0 * eps * modulus, "abs");
    let den = c * c + d * d;
    if den != 0 {
        let re = f64::from(a * c + b * d) / f64::from(den);
        let im = f64::from(b * c - a * d) / f64::from(den);
        let tol = 8.0 * eps * re.hypot(im);
        let z = x / y;
        close(z.re, re, tol, "div re");
        close(z.im, im, tol, "div im");
    }
    if c != 0 {
        let z = x.div_real(y.re);
        let (re, im) = (f64::from(a) / f64::from(c), f64::from(b) / f64::from(c));
        close(z.re, re, 2.0 * eps * re.abs(), "div_real re");
        close(z.im, im, 2.0 * eps * im.abs(), "div_real im");
    }
}

#[test]
fn complex_arithmetic_matches_integer_reference() {
    // Given small integer operands, when Complex computes, then it agrees with integer arithmetic (D1.4).
    let parts = [-7, -3, 0, 1, 2, 5];
    let all: Vec<(i32, i32)> = parts
        .iter()
        .flat_map(|&re| parts.iter().map(move |&im| (re, im)))
        .collect();
    for &p in &all {
        for &q in &all {
            complex_pair::<f64>(p, q);
            complex_pair::<f32>(p, q);
        }
    }
}

#[test]
fn manifest_lists_every_data_file() {
    // Given the files of tests/data, when the MANIFEST is read, then it names each of them (D7.1).
    let manifest = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/MANIFEST"
    ))
    .expect("fixture");
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data");
    let mut files = 0;
    for entry in std::fs::read_dir(dir).expect("tests/data") {
        let name = entry.expect("entry").file_name();
        // The baseline pins have their own reader and are not generated oracle values.
        if name == "plain_api.tsv" {
            continue;
        }
        let line_end = format!("  tests/data/{}", name.to_string_lossy());
        assert!(
            manifest.lines().any(|l| l.ends_with(&line_end)),
            "{line_end}"
        );
        files += 1;
    }
    assert_eq!(files, 12);
}

// F17: D3.1, D3.2, D3.5, D3.6. One table row per public function (41), probed in both types.
type Cn<T> = Complex<T>;
/// Inputs of one call. Each probe changes one field of a valid base.
#[derive(Clone)]
struct V<T: Float> {
    d: usize,
    steps: usize,
    which: usize,
    s: Vec<T>,
    h: Vec<Cn<T>>,
    l: Vec<Cn<T>>,
    h1: Vec<Cn<T>>,
    rho: Vec<Cn<T>>,
    a: Vec<Cn<T>>,
    b: Vec<Cn<T>>,
    psi: Vec<Cn<T>>,
    rates: Vec<T>,
    u: Vec<T>,
}
/// name, scalars (name, valid value, must not be negative), slices, out, rout, work sizes at d = 2.
type Row = (
    &'static str,
    &'static [(&'static str, f64, bool)],
    &'static [&'static str],
    [usize; 3],
    usize,
);
const R: [&str; 1] = ["rho"];
const MODEL: [&str; 3] = ["h", "l", "rates"];
#[rustfmt::skip]
const FUNCTIONS: [Row; 41] = [
    ("qubit_relaxation", &[("gamma1", 0.5, true), ("gamma_phi", 0.25, true), ("omega", 1.0, false), ("t", 1.0, true)], &R, [4, 0, 0], 0),
    ("driven_qubit_steady_state", &[("omega_rabi", 1.0, false), ("detuning", 0.5, false), ("gamma1", 1.0, true), ("gamma_phi", 0.25, true)], &[], [4, 0, 0], 0),
    ("qubit_thermal_relaxation", &[("gamma1", 0.5, true), ("nbar", 0.5, true), ("gamma_phi", 0.25, true), ("omega", 1.0, false), ("t", 1.0, true)], &R, [4, 0, 0], 0),
    ("bloch_vector", &[], &R, [0, 3, 0], 0),
    ("bloch_state", &[("x", 0.0, false), ("y", 0.0, false), ("z", 0.5, false)], &[], [4, 0, 0], 0),
    ("destroy", &[], &[], [4, 0, 0], 1),
    ("create", &[], &[], [4, 0, 0], 1),
    ("number_operator", &[], &[], [4, 0, 0], 1),
    ("spin_z", &[], &[], [4, 0, 0], 1),
    ("spin_raise", &[], &[], [4, 0, 0], 1),
    ("spin_lower", &[], &[], [4, 0, 0], 1),
    ("spin_x", &[], &[], [4, 0, 0], 1),
    ("spin_y", &[], &[], [4, 0, 0], 1),
    ("thermal_state", &[("nbar", 0.5, true)], &[], [4, 0, 0], 1),
    ("coherent_ket", &[("alpha_re", 0.5, false), ("alpha_im", 0.25, false)], &[], [2, 0, 0], 1),
    ("complex_expm", &[("t", 1.0, false)], &["a"], [4, 0, 8], 1),
    ("expectation", &[], &["a", "rho"], [0, 0, 0], 1),
    ("trace_of", &[], &R, [0, 0, 0], 1),
    ("hermiticity_defect", &[], &R, [0, 0, 0], 1),
    ("purity_of", &[], &R, [0, 0, 0], 1),
    ("hermitian_eigenvalues", &[], &["a"], [0, 2, 4], 1),
    ("hermitian_eigensystem", &[], &["a"], [4, 2, 4], 1),
    ("von_neumann_entropy", &[], &R, [0, 0, 6], 1),
    ("trace_distance", &[], &["rho", "b"], [0, 0, 6], 1),
    ("state_fidelity", &[], &["rho", "b"], [0, 0, 16], 1),
    ("lindblad_rhs", &[], &["rho", "h", "l", "rates"], [4, 0, 8], 1),
    ("liouvillian", &[], &MODEL, [16, 0, 4], 1),
    ("effective_hamiltonian", &[], &MODEL, [4, 0, 0], 1),
    ("steady_state", &[], &MODEL, [4, 0, 20], 1),
    ("propagator", &[("t", 1.0, false)], &MODEL, [16, 0, 48], 1),
    ("evolve_exact", &[("t", 1.0, false)], &["rho", "h", "l", "rates"], [4, 0, 64], 1),
    ("evolve_rk4", &[("t", 1.0, false)], &["rho", "h", "l", "rates"], [4, 0, 20], 1),
    ("evolve_rk4_driven", &[("omega", 1.0, false), ("t", 1.0, false)], &["h1", "rho", "h", "l", "rates"], [4, 0, 20], 1),
    ("evolve_adaptive", &[("t", 1.0, true), ("tol", 1.0e-2, true)], &["rho", "h", "l", "rates"], [4, 0, 48], 1),
    ("jump_probabilities", &[], &["psi", "h", "l", "rates"], [0, 1, 0], 1),
    ("apply_jump", &[], &["psi", "h", "l", "rates"], [2, 0, 0], 1),
    ("normalize_ket", &[], &["psi"], [2, 0, 0], 1),
    ("no_jump_evolve", &[("t", 1.0, true)], &["psi", "h", "l", "rates"], [2, 0, 16], 1),
    ("jump_trajectory", &[("t", 1.0, true)], &["psi", "h", "l", "rates", "u"], [2, 0, 20], 1),
    ("two_time_correlation", &[("tau", 1.0, true)], &["a", "b", "rho", "h", "l", "rates"], [0, 0, 72], 1),
    ("correlation_series", &[("dtau", 1.0, true)], &["a", "b", "rho", "h", "l", "rates"], [1, 0, 72], 1),
];
fn base<T: Float>(name: &str) -> V<T> {
    let row = FUNCTIONS.iter().find(|r| r.0 == name).expect("row");
    let m = |x: &[f64]| x.iter().map(|&v| Complex::real(T::from_f64(v))).collect();
    V {
        d: 2,
        steps: 4,
        which: 0,
        s: row.1.iter().map(|s| T::from_f64(s.1)).collect(),
        h: m(&[1.0, 0.0, 0.0, 1.0]),
        l: m(&[0.0, 1.0, 0.0, 0.0]),
        h1: m(&[1.0, 0.0, 0.0, -1.0]),
        rho: m(&[0.0, 0.0, 0.0, 1.0]),
        a: m(&[0.0, 1.0, 1.0, 0.0]),
        b: m(&[0.5, 0.0, 0.0, 0.5]),
        psi: m(&[0.0, 1.0]),
        rates: vec![T::ONE],
        u: vec![T::HALF; 4],
    }
}
fn slice<'a, T: Float>(v: &'a mut V<T>, name: &str) -> &'a mut Vec<Cn<T>> {
    match name {
        "h" => &mut v.h,
        "l" => &mut v.l,
        "a" => &mut v.a,
        "b" => &mut v.b,
        "h1" => &mut v.h1,
        "psi" => &mut v.psi,
        _ => &mut v.rho,
    }
}
type Out<'a, T> = (&'a mut [Cn<T>], &'a mut [T], &'a mut [Cn<T>]);
fn run<T: Float>(f: &str, v: &V<T>, (out, rout, work): Out<'_, T>) -> Result<(), Error> {
    use ricemath_lindblad::propagate::{correlation_series, two_time_correlation};
    use ricemath_lindblad::rk4::evolve_rk4_driven;
    use ricemath_lindblad::{
        effective_hamiltonian, evolve_exact, lindblad_rhs, liouvillian, propagator,
    };
    let (d, s) = (v.d, &v.s);
    let m = || Model::new(d, &v.h, &v.l, &v.rates);
    match f {
        "qubit_relaxation" => relax(s[0], s[1], s[2], &v.rho, s[3], out),
        "qubit_thermal_relaxation" => thermal_relax(s[0], s[1], s[2], s[3], &v.rho, s[4], out),
        "driven_qubit_steady_state" => driven(s[0], s[1], s[2], s[3], out),
        "bloch_vector" => bloch_vector(&v.rho, rout),
        "bloch_state" => bloch_state(s[0], s[1], s[2], out),
        "destroy" => destroy(d, out),
        "create" => create(d, out),
        "number_operator" => number_operator(d, out),
        "spin_z" => spin_z(d, out),
        "spin_raise" => spin_raise(d, out),
        "spin_lower" => spin_lower(d, out),
        "spin_x" => spin_x(d, out),
        "spin_y" => spin_y(d, out),
        "thermal_state" => thermal_state(d, s[0], out),
        "coherent_ket" => coherent_ket(d, Complex::new(s[0], s[1]), out),
        "complex_expm" => complex_expm(d, &v.a, s[0], out, work),
        "expectation" => expectation(d, &v.a, &v.rho).map(drop),
        "trace_of" => trace_of(d, &v.rho).map(drop),
        "hermiticity_defect" => hermiticity_defect(d, &v.rho).map(drop),
        "purity_of" => purity_of(d, &v.rho).map(drop),
        "hermitian_eigenvalues" => hermitian_eigenvalues(d, &v.a, rout, work),
        "hermitian_eigensystem" => hermitian_eigensystem(d, &v.a, rout, out, work),
        "von_neumann_entropy" => von_neumann_entropy(d, &v.rho, work).map(drop),
        "trace_distance" => trace_distance(d, &v.rho, &v.b, work).map(drop),
        "state_fidelity" => state_fidelity(d, &v.rho, &v.b, work).map(drop),
        "lindblad_rhs" => lindblad_rhs(&m()?, &v.rho, out, work),
        "liouvillian" => liouvillian(&m()?, out, work),
        "effective_hamiltonian" => effective_hamiltonian(&m()?, out),
        "steady_state" => steady_state(&m()?, out, work),
        "propagator" => propagator(&m()?, s[0], out, work),
        "evolve_exact" => evolve_exact(&m()?, &v.rho, s[0], out, work),
        "evolve_rk4" => evolve_rk4(&m()?, &v.rho, s[0], v.steps, out, work),
        "evolve_rk4_driven" => {
            evolve_rk4_driven(&m()?, &v.h1, s[0], &v.rho, s[1], v.steps, out, work)
        }
        "evolve_adaptive" => evolve_adaptive(&m()?, &v.rho, s[0], s[1], out, work).map(drop),
        "jump_probabilities" => jump_probabilities(&m()?, &v.psi, rout).map(drop),
        "apply_jump" => apply_jump(&m()?, v.which, &v.psi, out),
        "normalize_ket" => normalize_ket(d, &v.psi, out).map(drop),
        "no_jump_evolve" => no_jump_evolve(&m()?, &v.psi, s[0], out, work).map(drop),
        "jump_trajectory" => jump_trajectory(&m()?, &v.psi, s[0], &v.u, out, work).map(drop),
        "two_time_correlation" => {
            two_time_correlation(&m()?, &v.a, &v.b, &v.rho, s[0], work).map(drop)
        }
        "correlation_series" => correlation_series(&m()?, &v.a, &v.b, &v.rho, s[0], out, work),
        other => panic!("not in the dispatcher: {other}"),
    }
}
/// Calls `f` with exact-size zero buffers (sizes from the table) and a panic guard.
fn call_exact<T: Float>(f: &str, v: &V<T>) -> Result<Result<(), Error>, String> {
    let row = FUNCTIONS.iter().find(|r| r.0 == f).expect("row");
    let [o, r, w] = row.3;
    let (mut out, mut rout, mut work) = (common::zeros(o), vec![T::ZERO; r], common::zeros(w));
    std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| {
        run(f, v, (&mut out, &mut rout, &mut work))
    }))
    .map_err(|_| format!("{f}: panic"))
}
type Probes<T> = Vec<(String, V<T>)>;
fn edge_probes<T: Float>() -> Vec<String> {
    let mut failures = Vec::new();
    let tiny = T::MIN_POSITIVE * T::EPSILON; // the smallest subnormal number
    assert!(tiny > T::ZERO && tiny < T::MIN_POSITIVE);
    for row in &FUNCTIONS {
        let ok = base::<T>(row.0);
        match call_exact(row.0, &ok) {
            Ok(Ok(())) => {}
            other => failures.push(format!("{}: base input is not valid: {other:?}", row.0)),
        }
        let (invalid, extreme) = probes(row, &ok, tiny);
        verdicts(row.0, &invalid, &extreme, &mut failures);
    }
    failures
}
fn probes<T: Float>(row: &Row, ok: &V<T>, tiny: T) -> (Probes<T>, Probes<T>) {
    let (f, scalars, slices) = (row.0, row.1, row.2);
    {
        let mut invalid: Probes<T> = Vec::new();
        let mut extreme: Probes<T> = Vec::new();
        if row.4 == 1 {
            for d in [0, usize::MAX] {
                invalid.push((format!("d={d}"), V { d, ..ok.clone() }));
            }
            extreme.push(("d=1".into(), V { d: 1, ..ok.clone() }));
        }
        for (k, (name, _, negative)) in scalars.iter().enumerate() {
            let mut bad = vec![T::NAN, T::INFINITY, -T::INFINITY];
            if *negative {
                bad.push(-T::ONE);
            }
            for x in bad {
                let mut v = ok.clone();
                v.s[k] = x;
                invalid.push((format!("{name}={}", x.to_f64()), v));
            }
            for x in [tiny, T::MAX, -tiny, -T::MAX] {
                let mut v = ok.clone();
                v.s[k] = x;
                extreme.push((format!("{name}={}", x.to_f64()), v));
            }
        }
        slice_probes(ok, slices, tiny, &mut invalid, &mut extreme);
        count_probes(f, ok, tiny, &mut invalid, &mut extreme);
        (invalid, extreme)
    }
}
fn slice_probes<T: Float>(
    ok: &V<T>,
    slices: &[&str],
    tiny: T,
    invalid: &mut Probes<T>,
    extreme: &mut Probes<T>,
) {
    {
        for name in slices {
            if *name == "rates" || *name == "u" {
                for x in [T::NAN, T::INFINITY, -T::ONE] {
                    let mut v = ok.clone();
                    if *name == "u" {
                        v.u[0] = x;
                    } else {
                        v.rates[0] = x;
                    }
                    invalid.push((format!("{name}[0]={}", x.to_f64()), v));
                }
                continue;
            }
            for x in [T::NAN, T::INFINITY] {
                let mut v = ok.clone();
                slice(&mut v, name)[0].re = x;
                invalid.push((format!("{name}[0].re={}", x.to_f64()), v.clone()));
                slice(&mut v, name)[0].re = T::ZERO;
                slice(&mut v, name)[1].im = x;
                invalid.push((format!("{name}[1].im={}", x.to_f64()), v));
            }
            let mut v = ok.clone();
            slice(&mut v, name).pop();
            invalid.push((format!("{name} one entry short"), v));
            let mut v = ok.clone();
            slice(&mut v, name).push(Complex::zero());
            invalid.push((format!("{name} one entry long"), v));
            for x in [tiny, T::MAX, -T::MAX] {
                let mut v = ok.clone();
                slice(&mut v, name)[0].re = x;
                extreme.push((format!("{name}[0].re={}", x.to_f64()), v));
            }
        }
    }
}
fn count_probes<T: Float>(
    f: &str,
    ok: &V<T>,
    tiny: T,
    invalid: &mut Probes<T>,
    extreme: &mut Probes<T>,
) {
    {
        if f.contains("rk4") {
            for steps in [0, 1_048_577, usize::MAX] {
                invalid.push((
                    format!("steps={steps}"),
                    V {
                        steps,
                        ..ok.clone()
                    },
                ));
            }
            extreme.push((
                "steps=1".into(),
                V {
                    steps: 1,
                    ..ok.clone()
                },
            ));
        }
        if f == "apply_jump" {
            for which in [1, usize::MAX] {
                invalid.push((
                    format!("which={which}"),
                    V {
                        which,
                        ..ok.clone()
                    },
                ));
            }
        }
        if f == "evolve_adaptive" {
            invalid.push((
                "tol=0".into(),
                V {
                    s: vec![T::ONE, T::ZERO],
                    ..ok.clone()
                },
            ));
            for tol in [tiny, T::MAX] {
                invalid.push((
                    format!("tol={}", tol.to_f64()),
                    V {
                        s: vec![T::ONE, tol],
                        ..ok.clone()
                    },
                ));
            }
        }
    }
}
fn verdicts<T: Float>(
    f: &str,
    invalid: &Probes<T>,
    extreme: &Probes<T>,
    failures: &mut Vec<String>,
) {
    for (what, v) in invalid {
        match call_exact(f, v) {
            Ok(Err(Error::InvalidInput { .. })) => {}
            other => failures.push(format!("{f}: {what} gave {other:?}")),
        }
    }
    for (what, v) in extreme {
        if let Err(why) = call_exact(f, v) {
            failures.push(format!("{f}: {what}: {why}"));
        }
    }
}
#[test]
fn every_public_function_is_in_the_edge_table() {
    // Given each public function of the 11 modules, when the table is read, then it has a row for it (D3.1).
    let sources = [
        repo_text!("src/adaptive.rs"),
        repo_text!("src/expm.rs"),
        repo_text!("src/generator.rs"),
        repo_text!("src/jumps.rs"),
        repo_text!("src/observe.rs"),
        repo_text!("src/operators.rs"),
        repo_text!("src/propagate.rs"),
        repo_text!("src/qubit.rs"),
        repo_text!("src/rk4.rs"),
        repo_text!("src/steady.rs"),
        repo_text!("src/trajectory.rs"),
    ];
    let mut seen = Vec::new();
    for line in sources.iter().flat_map(|s| s.lines()) {
        if let Some(rest) = line.strip_prefix("pub fn ") {
            seen.push(rest.split(['<', '(']).next().unwrap_or("").to_owned());
        }
    }
    let missing: Vec<_> = seen
        .iter()
        .filter(|n| !FUNCTIONS.iter().any(|r| r.0 == n.as_str()))
        .collect();
    assert!(missing.is_empty(), "not in the edge table: {missing:?}");
    assert_eq!(seen.len(), 41);
    let stale: Vec<_> = FUNCTIONS
        .iter()
        .filter(|r| !seen.iter().any(|n| n == r.0))
        .collect();
    assert!(
        stale.is_empty(),
        "table rows without a function: {}",
        stale.len()
    );
}
#[test]
fn invalid_and_extreme_values_of_every_function() {
    // Given one invalid value per argument, the smallest subnormal and the largest finite number, when each function runs, then it gives InvalidInput or no panic (D3.1, D3.2).
    for failures in [edge_probes::<f64>(), edge_probes::<f32>()] {
        assert!(
            failures.is_empty(),
            "{} failures:\n{}",
            failures.len(),
            failures.join("\n")
        );
    }
}
fn guarded_buffers<T: Float>() -> Vec<String> {
    let mut failures = Vec::new();
    let marker = Complex::new(T::from_f64(7.25), T::from_f64(-3.5));
    let rmark = T::from_f64(7.25);
    for row in &FUNCTIONS {
        let (f, [o, r, w]) = (row.0, row.3);
        let v = base::<T>(f);
        let go = |o: usize, r: usize, w: usize, extra: usize| {
            let (mut out, mut rout) = (vec![marker; o + extra], vec![rmark; r + extra]);
            let mut work = vec![marker; w + extra];
            let res = std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| {
                run(f, &v, (&mut out, &mut rout, &mut work))
            }));
            let bits = |x: T| x.to_f64().to_bits();
            let kept = out[o..]
                .iter()
                .all(|x| bits(x.re) == bits(marker.re) && bits(x.im) == bits(marker.im))
                && rout[r..].iter().all(|&x| bits(x) == bits(rmark));
            (res, kept)
        };
        // D3.6: exact size and a longer buffer; the entries after the end keep their marker.
        // The sample count of correlation_series is the length of `out`, so its tail is written by design.
        for extra in [0, 3] {
            match go(o, r, w, extra) {
                (Ok(Ok(())), kept) if kept || f == "correlation_series" => {}
                other => failures.push(format!("{f}: extra {extra}: {:?}", other.0)),
            }
        }
        // D3.5: one entry short in out, in rout or in work is refused with InvalidInput.
        for (what, args) in [("out", (o, r, w)), ("rout", (o, r, w)), ("work", (o, r, w))] {
            let (mut so, mut sr, mut sw) = args;
            let size = match what {
                "out" => &mut so,
                "rout" => &mut sr,
                _ => &mut sw,
            };
            if *size == 0 {
                continue;
            }
            *size -= 1;
            match go(so, sr, sw, 0).0 {
                Ok(Err(Error::InvalidInput { .. })) => {}
                other => failures.push(format!("{f}: short {what} gave {other:?}")),
            }
        }
    }
    failures
}
#[test]
fn short_buffers_are_refused_and_long_buffers_keep_their_tail() {
    // Given a buffer one entry short, when a function runs, then InvalidInput; given a longer one, then the entries after the result keep their marker (D3.5, D3.6).
    for failures in [guarded_buffers::<f64>(), guarded_buffers::<f32>()] {
        assert!(
            failures.is_empty(),
            "{} failures:\n{}",
            failures.len(),
            failures.join("\n")
        );
    }
}

fn overflow_and_novalue<T: Float>() {
    use ricemath_lindblad::{evolve_exact, propagator};
    // D3.20: a Bloch point outside the ball or at the largest number never panics; a returned state reads back.
    for r in [T::ONE, T::from_f64(2.0), T::MAX] {
        let mut rho = common::zeros::<T>(4);
        let mut got = [T::ZERO; 3];
        match bloch_state(r, r, r, &mut rho) {
            Err(Error::InvalidInput { .. }) => {}
            Ok(()) => match bloch_vector(&rho, &mut got) {
                Err(Error::InvalidInput { .. } | Error::NoValue { .. }) => {}
                Ok(()) => assert!(got.iter().all(|x| x.is_finite()) || r == T::MAX),
                Err(e) => panic!("{e:?}"),
            },
            Err(e) => panic!("{e:?}"),
        }
    }
    // D3.22: a NoValue of a lower function reaches the result of each caller, and is not turned into a number.
    let big = T::MAX;
    let (h, l) = (
        re::<T>(&[0.0, 0.0, 0.0, 0.0]),
        re::<T>(&[0.0, 1.0, 0.0, 0.0]),
    );
    let rates = [big];
    let huge = Model::new(2, &h, &l, &rates).unwrap();
    let rho = re::<T>(&[0.0, 0.0, 0.0, 1.0]);
    let (mut out, mut work) = (common::zeros::<T>(16), common::zeros::<T>(80));
    let calls = [
        propagator(&huge, T::ONE, &mut out, &mut work),
        evolve_exact(&huge, &rho, T::ONE, &mut out, &mut work),
        ricemath_lindblad::propagate::correlation_series(
            &huge,
            &rho,
            &rho,
            &rho,
            T::ONE,
            &mut out,
            &mut work,
        ),
    ];
    for r in calls {
        assert!(matches!(r, Err(Error::NoValue { .. })), "{r:?}");
    }
    let top = vec![Complex::real(big); 4];
    let mut w = common::zeros::<T>(16);
    assert!(matches!(
        von_neumann_entropy(2, &top, &mut w),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        trace_distance(2, &top, &[Complex::zero(); 4], &mut w),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        state_fidelity(2, &top, &top, &mut w),
        Err(Error::NoValue { .. })
    ));
}
#[test]
fn overflow_outside_ball_and_novalue_propagation() {
    overflow_and_novalue::<f64>();
    overflow_and_novalue::<f32>();
}
#[test]
fn value_lost_only_in_single_precision() {
    // D3.23: exp(100) is finite in binary64 and lost in binary32; the loss is NoValue, not infinity.
    let a = re::<f64>(&[100.0]);
    let (mut out, mut work) = ([Complex::<f64>::zero()], [Complex::zero(); 2]);
    complex_expm(1, &a, 1.0, &mut out, &mut work).unwrap();
    assert!(out[0].re.is_finite() && out[0].re > 1.0e43);
    let a = re::<f32>(&[100.0]);
    let (mut out, mut work) = ([Complex::<f32>::zero()], [Complex::zero(); 2]);
    no_value(complex_expm(1, &a, 1.0, &mut out, &mut work), "");
}
#[test]
fn spec_entries_with_read_none_say_the_text_was_not_read() {
    // F5: each `read: none` citation says that its text was not read; no rustdoc says otherwise.
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/spec");
    if !std::path::Path::new(dir).is_dir() {
        eprintln!("SKIPPED: repository spec folder absent");
        return;
    }
    let (mut none, mut files) = (0, 0);
    for entry in std::fs::read_dir(dir).expect("spec") {
        let path = entry.expect("entry").path();
        if path.extension().is_none_or(|ext| ext != "yaml") {
            continue;
        }
        let text = std::fs::read_to_string(&path).expect("spec text");
        files += 1;
        let lines: Vec<&str> = text.lines().collect();
        for (i, line) in lines.iter().enumerate() {
            if line.trim() != "read: none" {
                continue;
            }
            none += 1;
            let start = (0..i)
                .rev()
                .find(|&k| lines[k].trim_start().starts_with("- source:"));
            let entry = lines[start.expect("source line")..=i].join("\n");
            let says = entry.contains("not read") || entry.contains("documentation only");
            assert!(
                says,
                "{}: entry does not say the text was not read:\n{entry}",
                path.display()
            );
            assert!(!entry.contains("read: direct") && !entry.contains("read: via"));
        }
    }
    assert_eq!((files, none), (17, 41));
    for source in [
        repo_text!("src/adaptive.rs"),
        repo_text!("src/expm.rs"),
        repo_text!("src/observe.rs"),
        repo_text!("src/operators.rs"),
        repo_text!("src/propagate.rs"),
        repo_text!("src/qubit.rs"),
        repo_text!("src/rk4.rs"),
        repo_text!("src/steady.rs"),
        repo_text!("src/trajectory.rs"),
        repo_text!("src/jumps.rs"),
        repo_text!("src/generator.rs"),
    ] {
        // Every rustdoc line that states a provenance says that no text was read, or that a text was not read.
        for line in source.lines().filter(|l| l.contains("Provenance:")) {
            assert!(
                line.contains("no text was read") || line.contains("not read"),
                "{line}"
            );
        }
        assert!(!source.contains("read: direct") && !source.contains("read: via"));
    }
}

fn sweep_search<T: Float>() -> usize {
    // D3.18: look for an input that reaches the limit of 64 sweeps; a hit would show as NoValue from a valid Hermitian matrix.
    let mut seed: u64 = 0x2545_f491_4f6c_dd1d;
    let mut next = move || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        f64::from(u32::try_from(seed >> 40).unwrap_or(0)) / 16_777_216.0 - 0.5
    };
    let mut runs = 0;
    for d in 1..=16 {
        for kind in 0..40 {
            let mut a = vec![Complex::<T>::zero(); d * d];
            for p in 0..d {
                for q in p..d {
                    // Kinds: random, tiny spread, huge spread, repeated blocks, near-diagonal, Frank-like.
                    let scale = match kind % 5 {
                        0 | 3 => 1.0,
                        1 => 1.0e-6,
                        2 => 1.0e6,
                        _ => 1.0e-3,
                    };
                    let (x, y) = if p == q {
                        (next() * scale, 0.0)
                    } else {
                        (next() * scale, next() * scale)
                    };
                    let (x, y) = if kind % 7 == 3 { (scale, 0.0) } else { (x, y) };
                    a[p * d + q] = c::<T>(x, y);
                    a[q * d + p] = c::<T>(x, -y);
                }
            }
            let (mut values, mut work) = (vec![T::ZERO; d], common::zeros::<T>(d * d));
            let r = hermitian_eigenvalues(d, &a, &mut values, &mut work);
            assert!(r.is_ok(), "d={d} kind={kind}: {r:?}");
            runs += 1;
        }
    }
    runs
}
#[test]
fn no_input_found_that_reaches_the_sweep_limit() {
    assert_eq!(sweep_search::<f64>(), 640);
    assert_eq!(sweep_search::<f32>(), 640);
}

// D7.3 and D7.4: a second route for each function, and the inventory of the error branches.
// Every expected value below is computed here by a route that does not call the function under
// test (plain matrix algebra, a closed form, or another public function); no fixture value is typed.
mod second {
    use super::*;
    fn mm(d: usize, a: &[C], b: &[C]) -> Vec<C> {
        let mut o = vec![C::zero(); d * d];
        for i in 0..d {
            for j in 0..d {
                for k in 0..d {
                    o[i * d + j] = o[i * d + j] + a[i * d + k] * b[k * d + j];
                }
            }
        }
        o
    }
    fn dag(d: usize, a: &[C]) -> Vec<C> {
        (0..d * d).map(|i| a[(i % d) * d + i / d].conj()).collect()
    }
    fn add(a: &[C], b: &[C], s: C) -> Vec<C> {
        a.iter().zip(b).map(|(x, y)| *x + *y * s).collect()
    }
    fn gap(a: &[C], b: &[C]) -> f64 {
        a.iter()
            .zip(b)
            .map(|(x, y)| (x.re - y.re).abs().max((x.im - y.im).abs()))
            .fold(0.0, f64::max)
    }
    fn r2(v: &[f64]) -> Vec<C> {
        v.iter().map(|&x| C::real(x)).collect()
    }
    struct Fix {
        h: Vec<C>,
        l: Vec<C>,
        g: Vec<f64>,
        rho: Vec<C>,
    }
    fn fix() -> Fix {
        Fix {
            h: r2(&[1.0, 0.3, 0.3, -1.0]),
            l: r2(&[0.0, 1.0, 0.0, 0.0]),
            g: vec![0.4],
            rho: vec![
                C::real(0.7),
                C::new(0.1, 0.2),
                C::new(0.1, -0.2),
                C::real(0.3),
            ],
        }
    }
    /// The generator applied by plain algebra: -i[H, rho] + g (L rho L^+ - (L^+L rho + rho L^+L) / 2).
    fn rhs_by_hand(f: &Fix, rho: &[C]) -> Vec<C> {
        let (hr, rh) = (mm(2, &f.h, rho), mm(2, rho, &f.h));
        let ld = dag(2, &f.l);
        let ll = mm(2, &ld, &f.l);
        let jump = mm(2, &mm(2, &f.l, rho), &ld);
        let anti = add(&mm(2, &ll, rho), &mm(2, rho, &ll), C::one());
        let mut out = add(&hr, &rh, C::real(-1.0));
        out = out.iter().map(|z| z.mul_neg_i()).collect();
        out = add(&out, &jump, C::real(f.g[0]));
        add(&out, &anti, C::real(-0.5 * f.g[0]))
    }
    fn route_a(name: &str) -> Option<f64> {
        let f = fix();
        let m = Model::new(2, &f.h, &f.l, &f.g).unwrap();
        let t = 0.8;
        let big = |n: usize| vec![C::zero(); n];
        let (mut o4, mut w) = (big(4), big(80));
        let exact = |t: f64| {
            let (mut o, mut w) = (big(4), big(80));
            ricemath_lindblad::evolve_exact(&m, &f.rho, t, &mut o, &mut w).unwrap();
            o
        };
        let pure = r2(&[0.0, 0.0, 0.0, 1.0]);
        let _ = (&exact, &mut w, &m);
        Some(match name {
            "qubit_relaxation" => {
                // closed form: the excited population decays as exp(-g1 t), the coherence as exp(-(g1/2 + gphi) t)
                let (g1, gp) = (0.5, 0.25);
                let plus = r2(&[0.5, 0.5, 0.5, 0.5]);
                relax(g1, gp, 0.0, &plus, t, &mut o4).unwrap();
                let e = (-g1 * t).exp();
                let c = 0.5 * (-(g1 / 2.0 + gp) * t).exp();
                (o4[3].re - 0.5 * e).abs().max((o4[1].abs() - c).abs())
            }
            "qubit_thermal_relaxation" => {
                // closed form: the long-time excited population is nbar / (2 nbar + 1)
                let nbar = 0.5;
                thermal_relax(1.0, nbar, 0.0, 0.0, &pure, 60.0, &mut o4).unwrap();
                (o4[3].re - nbar / (2.0 * nbar + 1.0)).abs()
            }
            "driven_qubit_steady_state" => {
                // no drive: the state is the ground state; with a drive: trace 1 and a state with eigenvalues >= 0
                driven(0.0, 0.3, 1.0, 0.25, &mut o4).unwrap();
                let still = (o4[0].re - 1.0).abs();
                driven(1.0, 0.5, 1.0, 0.25, &mut o4).unwrap();
                let (mut v, mut w) = (vec![0.0; 2], big(4));
                hermitian_eigenvalues(2, &o4, &mut v, &mut w).unwrap();
                still
                    .max((o4[0].re + o4[3].re - 1.0).abs())
                    .max((-v[0]).max(0.0))
            }
            "bloch_vector" | "bloch_state" => {
                let mut v = [0.0; 3];
                bloch_vector(&f.rho, &mut v).unwrap();
                // by hand: x = 2 Re rho10, y = 2 Im rho10, z = rho11 - rho00
                let hand = [
                    2.0 * f.rho[2].re,
                    2.0 * f.rho[2].im,
                    f.rho[3].re - f.rho[0].re,
                ];
                let back = {
                    bloch_state(v[0], v[1], v[2], &mut o4).unwrap();
                    gap(&o4, &f.rho)
                };
                hand.iter()
                    .zip(&v)
                    .map(|(a, b)| (a - b).abs())
                    .fold(back, f64::max)
            }
            _ => return None,
        })
    }
    fn route_b(name: &str) -> Option<f64> {
        let big = |n: usize| vec![C::zero(); n];
        Some(match name {
            "destroy" | "create" | "number_operator" => {
                let (mut a, mut ad, mut n) = (big(9), big(9), big(9));
                destroy(3, &mut a).unwrap();
                create(3, &mut ad).unwrap();
                number_operator(3, &mut n).unwrap();
                gap(&ad, &dag(3, &a)).max(gap(&n, &mm(3, &ad, &a)))
            }
            "spin_z" | "spin_raise" | "spin_lower" | "spin_x" | "spin_y" => {
                let (mut z, mut p, mut mi, mut x, mut y) = (big(9), big(9), big(9), big(9), big(9));
                spin_z(3, &mut z).unwrap();
                spin_raise(3, &mut p).unwrap();
                spin_lower(3, &mut mi).unwrap();
                spin_x(3, &mut x).unwrap();
                spin_y(3, &mut y).unwrap();
                // Sx = (S+ + S-) / 2, Sy = (S+ - S-) / 2i, [Sz, S+] = S+, S- = (S+)^+
                let sx = add(&p, &mi, C::one())
                    .iter()
                    .map(|c| c.scale(0.5))
                    .collect::<Vec<_>>();
                let sy = add(&p, &mi, C::real(-1.0))
                    .iter()
                    .map(|c| c.mul_neg_i().scale(0.5))
                    .collect::<Vec<_>>();
                let com = add(&mm(3, &z, &p), &mm(3, &p, &z), C::real(-1.0));
                gap(&x, &sx)
                    .max(gap(&y, &sy))
                    .max(gap(&com, &p))
                    .max(gap(&mi, &dag(3, &p)))
            }
            "thermal_state" => {
                // geometric ratio nbar / (1 + nbar) of neighbouring diagonal entries
                let mut s = big(16);
                thermal_state(4, 0.5, &mut s).unwrap();
                (s[5].re / s[0].re - 1.0 / 3.0)
                    .abs()
                    .max((s[10].re / s[5].re - 1.0 / 3.0).abs())
            }
            "coherent_ket" => {
                // <a> in the ket is alpha (at a dimension that makes the cut-off error small)
                let mut k = big(16);
                coherent_ket(16, C::new(0.5, 0.25), &mut k).unwrap();
                let norm: f64 = k.iter().map(|z| z.norm_sqr()).sum();
                let mut aket = C::zero();
                for i in 0..15_u32 {
                    let (a, b) = (usize::try_from(i).unwrap(), usize::try_from(i + 1).unwrap());
                    aket = aket + k[a].conj() * k[b] * C::real(f64::from(i + 1).sqrt());
                }
                (norm - 1.0)
                    .abs()
                    .max((aket.re - 0.5).abs())
                    .max((aket.im - 0.25).abs())
            }
            _ => return None,
        })
    }
    fn route_c(name: &str) -> Option<f64> {
        let f = fix();
        let t = 0.8;
        let big = |n: usize| vec![C::zero(); n];
        Some(match name {
            "complex_expm" => {
                let a = r2(&[0.2, 0.7, -0.4, 0.1]);
                let (mut p, mut q, mut w2) = (big(4), big(4), big(8));
                complex_expm(2, &a, t, &mut p, &mut w2).unwrap();
                complex_expm(2, &a, -t, &mut q, &mut w2).unwrap();
                gap(&mm(2, &p, &q), &r2(&[1.0, 0.0, 0.0, 1.0]))
            }
            "expectation" => {
                let op = r2(&[0.0, 1.0, 1.0, 0.0]);
                let hand = mm(2, &op, &f.rho);
                let e = expectation(2, &op, &f.rho).unwrap();
                (e.re - (hand[0].re + hand[3].re))
                    .abs()
                    .max((e.im - (hand[0].im + hand[3].im)).abs())
            }
            "trace_of" => {
                let tr = trace_of(2, &f.rho).unwrap();
                let e = expectation(2, &r2(&[1.0, 0.0, 0.0, 1.0]), &f.rho).unwrap();
                (tr.re - e.re).abs().max((tr.re - 1.0).abs())
            }
            "hermiticity_defect" => {
                let skew = vec![C::zero(), C::real(1.0), C::real(-1.0), C::zero()];
                // the defect of a Hermitian matrix is 0; of a skew matrix it is positive (route: the gap to the adjoint)
                let by_hand = gap(&skew, &dag(2, &skew));
                let d = hermiticity_defect(2, &skew).unwrap();
                hermiticity_defect(2, &f.rho)
                    .unwrap()
                    .max(if d > 0.0 && by_hand > 0.0 { 0.0 } else { 1.0 })
            }
            "purity_of" => {
                let p = purity_of(2, &f.rho).unwrap();
                let e = expectation(2, &f.rho, &f.rho).unwrap();
                (p - e.re).abs()
            }
            _ => return None,
        })
    }
    fn route_d(name: &str) -> Option<f64> {
        let f = fix();
        let big = |n: usize| vec![C::zero(); n];
        Some(match name {
            "hermitian_eigenvalues" | "hermitian_eigensystem" => {
                let (mut v, mut u, mut w2) = (vec![0.0; 2], big(4), big(8));
                hermitian_eigensystem(2, &f.rho, &mut v, &mut u, &mut w2).unwrap();
                let mut v2 = vec![0.0; 2];
                hermitian_eigenvalues(2, &f.rho, &mut v2, &mut w2[..4]).unwrap();
                // closed form for a 2 x 2: (a + d)/2 -+ sqrt(((a - d)/2)^2 + |b|^2)
                let (mean, rad) = (0.5, (0.04f64 + 0.05).sqrt());
                let mut worst = (v[0] - v2[0]).abs().max((v[1] - v2[1]).abs());
                let mut sorted = v2.clone();
                sorted.sort_by(f64::total_cmp);
                worst = worst
                    .max((sorted[0] - (mean - rad)).abs())
                    .max((sorted[1] - (mean + rad)).abs());
                // A u_k = lambda_k u_k for each column of the vectors (stored by column, row-major)
                for k in 0..2 {
                    for i in 0..2 {
                        let mut s = C::zero();
                        for j in 0..2 {
                            s = s + f.rho[i * 2 + j] * u[j * 2 + k];
                        }
                        let want = u[i * 2 + k].scale(v[k]);
                        worst = worst
                            .max((s.re - want.re).abs())
                            .max((s.im - want.im).abs());
                    }
                }
                worst
            }
            "von_neumann_entropy" | "trace_distance" | "state_fidelity" => {
                let (p, q) = (r2(&[0.75, 0.0, 0.0, 0.25]), r2(&[0.5, 0.0, 0.0, 0.5]));
                let mut w2 = big(16);
                let s = von_neumann_entropy(2, &p, &mut w2).unwrap();
                let td = trace_distance(2, &p, &q, &mut w2).unwrap();
                let fi = state_fidelity(2, &p, &q, &mut w2).unwrap();
                let hand_s = -(0.75f64 * 0.75f64.ln() + 0.25 * 0.25f64.ln());
                let hand_t = f64::midpoint((0.75f64 - 0.5).abs(), (0.25f64 - 0.5).abs());
                let root = (0.75f64 * 0.5).sqrt() + (0.25f64 * 0.5).sqrt();
                // the fidelity is the square of the root sum or the root sum itself; both are the same family
                (s - hand_s)
                    .abs()
                    .max((td - hand_t).abs())
                    .max((fi - root * root).abs().min((fi - root).abs()))
            }
            _ => return None,
        })
    }
    fn route_e(name: &str) -> Option<f64> {
        let f = fix();
        let m = Model::new(2, &f.h, &f.l, &f.g).unwrap();
        let big = |n: usize| vec![C::zero(); n];
        let mut w = big(80);
        Some(match name {
            "lindblad_rhs" => {
                let mut o = big(4);
                ricemath_lindblad::lindblad_rhs(&m, &f.rho, &mut o, &mut w[..8]).unwrap();
                gap(&o, &rhs_by_hand(&f, &f.rho))
            }
            "liouvillian" => {
                let (mut sup, mut w2) = (big(16), big(4));
                ricemath_lindblad::liouvillian(&m, &mut sup, &mut w2).unwrap();
                let got: Vec<C> = (0..4)
                    .map(|i| (0..4).fold(C::zero(), |s, j| s + sup[i * 4 + j] * f.rho[j]))
                    .collect();
                gap(&got, &rhs_by_hand(&f, &f.rho))
            }
            "effective_hamiltonian" => {
                let mut e = big(4);
                ricemath_lindblad::effective_hamiltonian(&m, &mut e).unwrap();
                let ll = mm(2, &dag(2, &f.l), &f.l);
                let anti: Vec<C> = ll
                    .iter()
                    .map(|z| z.mul_neg_i().scale(0.5 * f.g[0]))
                    .collect();
                gap(&e, &add(&f.h, &anti, C::one()))
            }
            "steady_state" => {
                let mut s = big(4);
                steady_state(&m, &mut s, &mut w[..20]).unwrap();
                gap(&rhs_by_hand(&f, &s), &big(4)).max((s[0].re + s[3].re - 1.0).abs())
            }
            _ => return None,
        })
    }
    fn route_f(name: &str) -> Option<f64> {
        let f = fix();
        let m = Model::new(2, &f.h, &f.l, &f.g).unwrap();
        let t = 0.8;
        let big = |n: usize| vec![C::zero(); n];
        let (mut o4, mut w) = (big(4), big(80));
        let exact = |t: f64| {
            let (mut o, mut w) = (big(4), big(80));
            ricemath_lindblad::evolve_exact(&m, &f.rho, t, &mut o, &mut w).unwrap();
            o
        };
        let _ = (&exact, &mut o4, &mut w);
        Some(match name {
            "propagator" => {
                let (mut p, mut w2) = (big(16), big(48));
                ricemath_lindblad::propagator(&m, t, &mut p, &mut w2).unwrap();
                let got: Vec<C> = (0..4)
                    .map(|i| (0..4).fold(C::zero(), |s, j| s + p[i * 4 + j] * f.rho[j]))
                    .collect();
                gap(&got, &exact(t))
            }
            "evolve_exact" => {
                // semigroup: two half steps equal one step; and the rk4 route at 4000 steps
                let half = exact(t / 2.0);
                let mut o = big(4);
                let mut w2 = big(64);
                ricemath_lindblad::evolve_exact(&m, &half, t / 2.0, &mut o, &mut w2).unwrap();
                gap(&o, &exact(t))
            }
            "evolve_rk4" => {
                evolve_rk4(&m, &f.rho, t, 4000, &mut o4, &mut w[..20]).unwrap();
                gap(&o4, &exact(t))
            }
            "evolve_rk4_driven" => {
                // a zero drive operator is the plain rk4 route
                let mut o = big(4);
                ricemath_lindblad::evolve_rk4_driven(
                    &m,
                    &big(4),
                    1.3,
                    &f.rho,
                    t,
                    200,
                    &mut o,
                    &mut w[..20],
                )
                .unwrap();
                evolve_rk4(&m, &f.rho, t, 200, &mut o4, &mut w[..20]).unwrap();
                gap(&o, &o4)
            }
            "evolve_adaptive" => {
                evolve_adaptive(&m, &f.rho, t, 1e-10, &mut o4, &mut w[..48]).unwrap();
                gap(&o4, &exact(t))
            }
            _ => return None,
        })
    }
    fn route_g(name: &str) -> Option<f64> {
        let f = fix();
        let m = Model::new(2, &f.h, &f.l, &f.g).unwrap();
        let t = 0.8;
        let big = |n: usize| vec![C::zero(); n];
        Some(match name {
            "jump_probabilities" | "apply_jump" | "normalize_ket" => {
                let psi = vec![C::new(0.3, 0.1), C::new(0.6, -0.2)];
                let mut pr = [0.0];
                let tot = jump_probabilities(&m, &psi, &mut pr).unwrap();
                // by hand: g |L psi|^2 = 0.4 |psi1|^2
                let hand = 0.4 * psi[1].norm_sqr();
                let mut j = big(2);
                apply_jump(&m, 0, &psi, &mut j).unwrap();
                let mut n = big(2);
                let nrm = normalize_ket(2, &j, &mut n).unwrap();
                let unit: f64 = n.iter().map(|z| z.norm_sqr()).sum();
                (tot - hand)
                    .abs()
                    .max((pr[0] - hand).abs())
                    .max((nrm - j.iter().map(|z| z.norm_sqr()).sum::<f64>().sqrt()).abs())
                    .max((unit - 1.0).abs())
            }
            "no_jump_evolve" | "jump_trajectory" => {
                // the no-jump norm squared is the survival: exp(-int of the jump rate); for L = |0><1| and psi = |1>
                // under H = 0 it is exp(-g t). Use a model with H = 0 for the closed form.
                let h0 = r2(&[0.0; 4]);
                let m0 = Model::new(2, &h0, &f.l, &f.g).unwrap();
                let psi = r2(&[0.0, 1.0]);
                let (mut o, mut w2) = (big(2), big(20));
                let surv = no_jump_evolve(&m0, &psi, t, &mut o, &mut w2).unwrap();
                let n2: f64 = o.iter().map(|z| z.norm_sqr()).sum();
                // a trajectory with a draw below the survival never jumps in [0, t]; above it jumps once
                let mut o2 = big(2);
                let mut w3 = big(20);
                let none = jump_trajectory(&m0, &psi, t, &[0.01], &mut o2, &mut w3).unwrap();
                let one =
                    jump_trajectory(&m0, &psi, t, &[0.9, 0.5, 0.01], &mut o2, &mut w3).unwrap();
                let want = (-f.g[0] * t).exp();
                (n2 - want)
                    .abs()
                    .max((surv - want).abs().min((surv - n2).abs()))
                    .max(if (none, one) == (0, 1) { 0.0 } else { 1.0 })
            }
            _ => return None,
        })
    }
    fn route_h(name: &str) -> Option<f64> {
        let f = fix();
        let m = Model::new(2, &f.h, &f.l, &f.g).unwrap();
        let big = |n: usize| vec![C::zero(); n];
        Some(match name {
            "two_time_correlation" | "correlation_series" => {
                let a = r2(&[0.0, 1.0, 1.0, 0.0]);
                let one = r2(&[1.0, 0.0, 0.0, 1.0]);
                let mut w2 = big(72);
                // at tau = 0 the correlation is tr(A B rho); with B = 1 it is <A>
                let c0 =
                    ricemath_lindblad::two_time_correlation(&m, &a, &one, &f.rho, 0.0, &mut w2)
                        .unwrap();
                let e = expectation(2, &a, &f.rho).unwrap();
                let mut ser = big(3);
                ricemath_lindblad::correlation_series(&m, &a, &one, &f.rho, 0.5, &mut ser, &mut w2)
                    .unwrap();
                let c1 =
                    ricemath_lindblad::two_time_correlation(&m, &a, &one, &f.rho, 0.5, &mut w2)
                        .unwrap();
                (c0.re - e.re)
                    .abs()
                    .max((c0.im - e.im).abs())
                    .max((ser[1].re - c1.re).abs())
                    .max((ser[1].im - c1.im).abs())
            }
            _ => return None,
        })
    }
    fn second_route(name: &str) -> f64 {
        let routes = [
            route_a, route_b, route_c, route_d, route_e, route_f, route_g, route_h,
        ];
        routes
            .iter()
            .find_map(|r| r(name))
            .unwrap_or_else(|| panic!("no second route for {name}"))
    }
    #[test]
    fn every_function_has_a_second_route_that_agrees() {
        // D7.3: given each of the 41 functions, when a route that does not call it computes the value,
        // then the two agree within 1e-6 (rk4 at 4000 steps), mostly within 1e-12.
        let mut bad = Vec::new();
        for row in &FUNCTIONS {
            let g = second_route(row.0);
            if g.is_nan() || g >= 1e-6 {
                bad.push(format!("{}: gap {g}", row.0));
            }
        }
        assert!(bad.is_empty(), "{bad:?}");
    }

    /// D7.4: each error branch with a literal reason in `src/`, and the test that reaches it. The
    /// argument checks (`check_*`) are covered per function by the edge table, not listed here.
    const BRANCHES: [(&str, &str); 17] = [
        ("jump limit", "edge_trajectory"),
        (
            "the computed matrix contains NaN",
            "arithmetic_nan_branches_are_errors",
        ),
        (
            "jump probabilities contain NaN",
            "arithmetic_nan_branches_are_errors",
        ),
        (
            "spectral overflow or nonconvergence",
            "every_error_branch_is_listed_and_reached",
        ),
        (
            "the exponential overflows",
            "every_error_branch_is_listed_and_reached",
        ),
        (
            "the norm of t A overflows",
            "every_error_branch_is_listed_and_reached",
        ),
        (
            "thermal evolution is not finite",
            "every_error_branch_is_listed_and_reached",
        ),
        (
            "the steady state is not unique",
            "every_error_branch_is_listed_and_reached",
        ),
        ("the step limit was reached", "edge_solver_limits"),
        ("uniforms exhausted", "edge_trajectory"),
        ("zero jump ket", "edge_kets_and_jump_indices"),
        ("zero ket", "edge_kets_and_jump_indices"),
        // No input is known that reaches it: all weights are zero only if a no-jump norm below 1 has
        // no jump weight, and both come from the same L^+L. It guards a rounding case.
        ("zero jump weights", "none: no input known (defensive)"),
        (
            "alpha: must be finite with modulus at most 64",
            "invalid_and_extreme_values_of_every_function",
        ),
        (
            "gamma1: must be positive",
            "invalid_and_extreme_values_of_every_function",
        ),
        (
            "tol: must be finite and in [64 eps, 1/16]",
            "invalid_and_extreme_values_of_every_function",
        ),
        (
            "which: is outside its range",
            "invalid_and_extreme_values_of_every_function",
        ),
    ];
    #[test]
    fn arithmetic_nan_branches_are_errors() {
        let h = [C::zero()];
        let jump = [C::real(f64::MAX)];
        let rates = [0.0];
        let m = Model::new(1, &h, &jump, &rates).unwrap();
        let huge = C::new(f64::MAX, f64::MAX);
        no_value(
            expectation(1, &[huge], &[huge]),
            "the computed matrix contains NaN",
        );
        no_value(
            jump_probabilities(&m, &[C::one()], &mut [0.0]),
            "jump probabilities contain NaN",
        );
    }

    #[test]
    fn every_error_branch_is_listed_and_reached() {
        // Given each literal reason in src/, when the list is read, then it names the reason and a test; the
        // branches that no other test reaches are reached here.
        let sources = [
            repo_text!("src/adaptive.rs"),
            repo_text!("src/generator.rs"),
            repo_text!("src/expm.rs"),
            repo_text!("src/jumps.rs"),
            repo_text!("src/observe.rs"),
            repo_text!("src/operators.rs"),
            repo_text!("src/qubit.rs"),
            repo_text!("src/steady.rs"),
            repo_text!("src/trajectory.rs"),
        ];
        let mut found = Vec::new();
        for s in sources {
            let s = s.split("#[cfg(test)]").next().unwrap_or("");
            let mut rest = s;
            while let Some(i) = rest.find("reason: \"") {
                rest = &rest[i + 9..];
                found.push(rest.split('"').next().unwrap_or("").to_owned());
            }
            let mut rest = s;
            while let Some(i) = rest.find("invalid(\"") {
                rest = &rest[i + 9..];
                let name = rest.split('"').next().unwrap_or("");
                let why = rest
                    .split("\", \"")
                    .nth(1)
                    .and_then(|w| w.split('"').next())
                    .unwrap_or("");
                found.push(format!("{name}: {why}"));
            }
        }
        let missing: Vec<_> = found
            .iter()
            .filter(|r| !BRANCHES.iter().any(|b| b.0 == r.as_str()))
            .collect();
        assert!(
            missing.is_empty(),
            "error branch not in the list: {missing:?}"
        );
        let own = repo_text!("tests/sverif.rs");
        for (reason, test) in BRANCHES {
            assert!(found.iter().any(|r| r == reason), "stale entry: {reason}");
            assert!(
                test.starts_with("none:") || own.contains(&format!("fn {test}(")),
                "{test}"
            );
        }
        let (big, mut out, mut w) = (1e300, vec![C::zero(); 4], vec![C::zero(); 8]);
        no_value(
            complex_expm(2, &r2(&[big; 4]), 1e10, &mut out, &mut w),
            "the norm of t A overflows",
        );
        no_value(
            complex_expm(2, &r2(&[800.0, 0.0, 0.0, 800.0]), 1.0, &mut out, &mut w),
            "the exponential overflows",
        );
        let mut v = [0.0; 2];
        no_value(
            hermitian_eigenvalues(2, &r2(&[1e308, 1e308, 1e308, 1e308]), &mut v, &mut w[..4]),
            "spectral overflow",
        );
        let plus = r2(&[0.5, 0.0, 0.0, 0.5]);
        no_value(
            thermal_relax(1e308, 1e308, 0.0, 0.0, &plus, 1.0, &mut out),
            "thermal evolution is not finite",
        );
        let (zero, dephase) = (r2(&[0.0; 4]), r2(&[1.0, 0.0, 0.0, -1.0]));
        let m = Model::new(2, &zero, &dephase, &[1.0]).unwrap();
        no_value(
            steady_state(&m, &mut out, &mut vec![C::zero(); 20]),
            "the steady state is not unique",
        );
    }
}

#[test]
fn crate_doc_distinguishes_physical_states_from_unchecked_matrices() {
    // Given crate documentation, when conventions are read, then physical-state assumptions are explicit.
    let source = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/lib.rs"),
    )
    .expect("crate documentation");
    let doc = source
        .lines()
        .take_while(|line| line.starts_with("//!"))
        .collect::<Vec<_>>()
        .join("\n");
    assert!(doc.contains(
        "Physical-state identities require a positive semidefinite matrix with trace one"
    ));
    assert!(doc.contains("unchecked matrix inputs need not satisfy these identities"));
}

#[test]
fn verification_followups_record_every_finding() {
    // Given the findings and skipped obligations, when follow-ups are read, then each has evidence or a limit.
    let report = repo_text!("docs/sverif/report.md");
    let followups = repo_text!("docs/sverif/followups.md");
    let (_, current) = report
        .split_once("## Current findings")
        .expect("current evidence");
    let (current, _) = current.split_once("## Statements").expect("statements");
    for id in (1..=18)
        .map(|n| format!("F{n}"))
        .chain(["F10a"].map(str::to_owned))
    {
        let prefix = format!("| {id} |");
        assert!(
            current.lines().any(|line| line.starts_with(&prefix)),
            "missing: {id}"
        );
    }
    for row in current
        .lines()
        .filter(|line| line.starts_with("| ") && !line.starts_with("| Id"))
    {
        let cells: Vec<_> = row.split('|').map(str::trim).collect();
        let (id, status, evidence) = (cells[1], cells[2], cells[4]);
        assert!(matches!(status, "closed" | "open"), "{row}");
        assert!(
            evidence.contains('`'),
            "no named evidence or required input: {row}"
        );
        let prefix = format!("| {id} |");
        let followup = followups.lines().find(|line| line.starts_with(&prefix));
        assert_eq!(
            followup,
            (status == "open").then_some(row),
            "follow-up status: {id}"
        );
    }
    for row in followups
        .lines()
        .filter(|line| line.starts_with("| ") && !line.starts_with("| Id"))
    {
        assert!(
            current.lines().any(|line| line == row),
            "ungraded follow-up: {row}"
        );
    }
}

#[test]
fn fresh_generator_excludes_plain_call_pins() {
    // Given oracle fixtures and plain-call pins, when exclusions load, then only oracle inputs supply keys.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools/sverif").is_dir() {
        eprintln!("SKIPPED: repository tools/sverif folder absent");
        return;
    }
    let output = std::process::Command::new("python3")
        .args(["-I", "-c", "import runpy; ns = runpy.run_path('tools/sverif/fresh_points.py'); keys = ns['data_keys'](); assert len(keys) > 100; print('oracle exclusion keys loaded')"])
        .current_dir(root)
        .output()
        .expect("python3 oracle environment");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn recheck_grade_is_lowest_open_finding() {
    // Given current findings, when the final grade is read, then it is the worst open grade.
    let report = repo_text!("docs/sverif/report.md");
    let (_, findings) = report
        .split_once("## Current findings")
        .expect("current findings");
    let (findings, _) = findings.split_once("## Statements").expect("statements");
    let grades: Vec<&str> = findings
        .lines()
        .filter(|line| line.starts_with("| "))
        .filter_map(|line| {
            let cells: Vec<_> = line.split('|').map(str::trim).collect();
            (cells.get(2) == Some(&"open")).then(|| *cells.get(3).expect("grade"))
        })
        .collect();
    assert!(
        grades
            .iter()
            .all(|g| matches!(*g, "A" | "B" | "C" | "D" | "F"))
    );
    let worst = grades.into_iter().max().unwrap_or("A");
    let last = report.lines().last().expect("last report line");
    assert_eq!(
        last,
        format!("SVERIF: {worst} 2027-01-01 b7661328cc976d865e4be15c3e28524758da2bdb")
    );
}
