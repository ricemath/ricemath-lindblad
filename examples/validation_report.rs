//! The validation report of release 0.1: replays every fixture row of the 25 functions for
//! `f64` and `f32` through the root re-exports and prints one JSON object with sorted keys.
//!
//! `cargo run --offline --example validation_report > docs/validation-report.json`
//!
//! Each function and type gives the rows, the error rows, the largest route O error in units
//! of `eps * scale`, the largest bound `k` and the x rows. A value that misses its bound, or
//! an error row with another result, prints the failed rows to stderr and exits with code 1.

#[cfg(test)]
#[path = "../tests/common/mod.rs"]
mod common;

use std::collections::BTreeMap;
use std::io::Write;
use std::process::ExitCode;

use ricemath_lindblad as lb;
use ricemath_lindblad::{Complex, Error, Float};

/// The functions of the report, in sorted order (the order of the JSON keys).
const FUNCTIONS: [&str; 25] = [
    "apply_jump",
    "coherent_ket",
    "complex_expm",
    "create",
    "destroy",
    "driven_qubit_steady_state",
    "effective_hamiltonian",
    "evolve_adaptive",
    "evolve_exact",
    "evolve_rk4",
    "expectation",
    "hermiticity_defect",
    "jump_probabilities",
    "jump_trajectory",
    "lindblad_rhs",
    "liouvillian",
    "no_jump_evolve",
    "normalize_ket",
    "number_operator",
    "propagator",
    "purity_of",
    "qubit_relaxation",
    "steady_state",
    "thermal_state",
    "trace_of",
];

/// A float argument (zero past the end of a short row).
fn val<T: Float>(a: &[T], n: usize) -> T {
    a.get(n).copied().unwrap_or(T::ZERO)
}

/// An integer argument (zero past the end of a short row).
fn int(i: &[usize], n: usize) -> usize {
    i.get(n).copied().unwrap_or(0)
}

/// The functions without a model argument.
fn plain<T: Float>(name: &str, i: &[usize], a: &[T]) -> Result<Vec<T>, Error> {
    let d = int(i, 0);
    match name {
        "destroy" | "create" | "number_operator" | "thermal_state" => {
            let mut out = zeros(d * d);
            match name {
                "destroy" => lb::destroy(d, &mut out)?,
                "create" => lb::create(d, &mut out)?,
                "number_operator" => lb::number_operator(d, &mut out)?,
                _ => lb::thermal_state(d, val(a, 0), &mut out)?,
            }
            Ok(flat(&out))
        }
        "coherent_ket" => {
            let mut out = zeros(d);
            lb::coherent_ket(d, Complex::new(val(a, 0), val(a, 1)), &mut out)?;
            Ok(flat(&out))
        }
        "expectation" => {
            let (op, rho) = split(a, 2 * d * d);
            let z = lb::expectation(d, &cm(op), &cm(rho))?;
            Ok(vec![z.re, z.im])
        }
        "trace_of" => Ok(flat(&[lb::trace_of(d, &cm(a))?])),
        "hermiticity_defect" => Ok(vec![lb::hermiticity_defect(d, &cm(a))?]),
        "purity_of" => Ok(vec![lb::purity_of(d, &cm(a))?]),
        "complex_expm" => {
            let (mat, tail) = split(a, 2 * d * d);
            let mut out = zeros(d * d);
            let mut work = zeros(2 * d * d);
            lb::complex_expm(d, &cm(mat), val(tail, 0), &mut out, &mut work)?;
            Ok(flat(&out))
        }
        "normalize_ket" => {
            let mut out = zeros(d);
            let norm = lb::normalize_ket(d, &cm(a), &mut out)?;
            let mut result = vec![norm];
            result.extend(flat(&out));
            Ok(result)
        }
        "qubit_relaxation" => {
            let (head, tail) = split(a, 11);
            let rho0 = cm(split(head, 3).1);
            let mut out = zeros(4);
            let (g1, gp, omega) = (val(a, 0), val(a, 1), val(a, 2));
            lb::qubit_relaxation(g1, gp, omega, &rho0, val(tail, 0), &mut out)?;
            Ok(flat(&out))
        }
        _ => {
            let mut out = zeros(4);
            let (drive, detuning) = (val(a, 0), val(a, 1));
            lb::driven_qubit_steady_state(drive, detuning, val(a, 2), val(a, 3), &mut out)?;
            Ok(flat(&out))
        }
    }
}

/// The functions of a model that give a matrix or a state.
fn evolution<T: Float>(name: &str, i: &[usize], a: &[T]) -> Result<Vec<T>, Error> {
    let p = parts(i, a);
    let m = p.model()?;
    let d = int(i, 0);
    let dd = d * d;
    let len = match name {
        "liouvillian" | "propagator" => dd * dd,
        _ => dd,
    };
    let mut out = zeros(len);
    match name {
        "lindblad_rhs" => {
            lb::lindblad_rhs(&m, &cm(&p.rest), &mut out, &mut zeros(2 * dd))?;
        }
        "liouvillian" => lb::liouvillian(&m, &mut out, &mut zeros(dd))?,
        "effective_hamiltonian" => lb::effective_hamiltonian(&m, &mut out)?,
        "steady_state" => lb::steady_state(&m, &mut out, &mut zeros(dd * dd + dd))?,
        "propagator" => {
            lb::propagator(&m, val(&p.rest, 0), &mut out, &mut zeros(3 * dd * dd))?;
        }
        "evolve_exact" => {
            let (rho, tail) = split(&p.rest, 2 * dd);
            let mut work = zeros(4 * dd * dd);
            lb::evolve_exact(&m, &cm(rho), val(tail, 0), &mut out, &mut work)?;
        }
        "evolve_rk4" => {
            let (rho, tail) = split(&p.rest, 2 * dd);
            let (rho, t, steps) = (cm(rho), val(tail, 0), int(i, 4));
            lb::evolve_rk4(&m, &rho, t, steps, &mut out, &mut zeros(5 * dd))?;
        }
        _ => {
            let (rho, tail) = split_tail(&p.rest, 2);
            let (rho, t, tol) = (cm(rho), val(tail, 0), val(tail, 1));
            lb::evolve_adaptive(&m, &rho, t, tol, &mut out, &mut zeros(12 * dd))?;
        }
    }
    Ok(flat(&out))
}

/// The functions of a model that act on a ket.
fn kets<T: Float>(name: &str, i: &[usize], a: &[T]) -> Result<Vec<T>, Error> {
    let p = parts(i, a);
    let m = p.model()?;
    let d = int(i, 0);
    let mut out = zeros(d);
    let first = match name {
        "jump_probabilities" => {
            let mut rates = vec![T::ZERO; m.jump_count()];
            let total = lb::jump_probabilities(&m, &cm(&p.rest), &mut rates)?;
            let mut result = vec![total];
            result.extend(rates);
            return Ok(result);
        }
        "apply_jump" => {
            lb::apply_jump(&m, int(i, 4), &cm(&p.rest), &mut out)?;
            None
        }
        "no_jump_evolve" => {
            let (ket, tail) = split_tail(&p.rest, 1);
            let mut work = zeros(4 * d * d);
            Some(lb::no_jump_evolve(
                &m,
                &cm(ket),
                val(tail, 0),
                &mut out,
                &mut work,
            )?)
        }
        _ => {
            let (ket, tail) = split(&p.rest, 2 * d);
            let (t, uniforms) = (val(tail, 0), split(tail, 1).1);
            let mut work = zeros(5 * d * d);
            let count = lb::jump_trajectory(&m, &cm(ket), t, uniforms, &mut out, &mut work)?;
            Some(T::from_usize(count))
        }
    };
    let mut result: Vec<T> = first.into_iter().collect();
    result.extend(flat(&out));
    Ok(result)
}

/// Calls `name` with the argument layout of the fixture header.
fn call<T: Float>(name: &str, i: &[usize], a: &[T]) -> Result<Vec<T>, Error> {
    match name {
        "lindblad_rhs"
        | "liouvillian"
        | "effective_hamiltonian"
        | "steady_state"
        | "propagator"
        | "evolve_exact"
        | "evolve_rk4"
        | "evolve_adaptive" => evolution(name, i, a),
        "jump_probabilities" | "apply_jump" | "no_jump_evolve" | "jump_trajectory" => {
            kets(name, i, a)
        }
        _ => plain(name, i, a),
    }
}

/// The JSON object of one function and type. The replay panics on a failed row.
fn entry<T: Float>(name: &str) -> String {
    let r = common::replay::<T, _>(name, |_, i, a| call(name, i, a));
    let t = common::Table::read::<T>();
    let (cf, ce, ck) = (t.col("function"), t.col("error"), t.col("k"));
    let k = t
        .rows
        .iter()
        .filter(|row| row.get(cf).is_some_and(|f| f == name))
        .filter(|row| row.get(ce).is_some_and(|e| e == "-"))
        .filter_map(|row| row.get(ck))
        .fold(0.0_f64, |m, field| m.max(common::num(field)));
    format!(
        "{{\"error_rows\": {}, \"k\": {k:.3}, \"rows\": {}, \"worst_error\": {:.3}, \"x_rows\": {}}}",
        r.error_rows, r.rows, r.worst, r.x_rows
    )
}

/// The whole report as JSON text.
fn report() -> String {
    let entries: BTreeMap<&str, (String, String)> = FUNCTIONS
        .iter()
        .map(|&name| (name, (entry::<f32>(name), entry::<f64>(name))))
        .collect();
    let body: Vec<String> = entries
        .iter()
        .map(|(name, (single, double))| {
            format!("\"{name}\": {{\"f32\": {single}, \"f64\": {double}}}")
        })
        .collect();
    format!("{{\n{}\n}}\n", body.join(",\n"))
}

fn main() -> ExitCode {
    // The panic hook has already printed the failed rows to stderr.
    let Ok(text) = std::panic::catch_unwind(report) else {
        return ExitCode::FAILURE;
    };
    match std::io::stdout().write_all(text.as_bytes()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(_) => ExitCode::FAILURE,
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn report_matches_committed_json() {
        assert_eq!(super::report().unwrap(), include_str!("../docs/validation-report.json"));
    }

    #[test]
    fn malformed_table_returns_error() {
        assert!(super::Table::parse("bad", "").is_err());
        assert!(super::Table::parse("bad", "function\terror\ntrace_of\n").is_err());
        let table = super::Table::parse("bad", "function\ntrace_of\n").unwrap();
        assert!(table.col("error").is_err());
    }

    #[test]
    fn replay_returns_error_for_wrong_values_and_errors() {
        assert!(super::replay::<f64, _>("trace_of", |_, _| Ok(vec![0.0])).is_err());
        assert!(super::replay::<f32, _>("trace_of", |_, _| Ok(vec![f32::NAN])).is_err());
        assert!(super::replay::<f64, _>("trace_of", |_, _| Ok(Vec::new())).is_err());
        assert!(super::replay::<f64, _>("missing_function", |_, _| Ok(Vec::new())).is_err());
    }
}
