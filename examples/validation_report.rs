//! The validation report: replays every fixture row of the 25 functions of release 0.1 (in
//! `tests/fixtures/values*.tsv`) and of the 16 later functions (in `tests/data/*.tsv`) for
//! `f64` and `f32` and prints one JSON object with sorted keys.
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
use std::io::{self, Write};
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

/// The later functions, each with the reference file of its test in `tests/data/`.
const DATA_FUNCTIONS: [(&str, &str); 16] = [
    ("bloch_state", "qubit_thermal"),
    ("bloch_vector", "qubit_thermal"),
    ("correlation_series", "correlation"),
    ("evolve_rk4_driven", "driven"),
    ("hermitian_eigensystem", "fidelity"),
    ("hermitian_eigenvalues", "entropy"),
    ("qubit_thermal_relaxation", "qubit_thermal"),
    ("spin_lower", "spin"),
    ("spin_raise", "spin"),
    ("spin_x", "spin"),
    ("spin_y", "spin"),
    ("spin_z", "spin"),
    ("state_fidelity", "fidelity"),
    ("trace_distance", "entropy"),
    ("two_time_correlation", "correlation"),
    ("von_neumann_entropy", "entropy"),
];

/// The reference file stem of a later function, or `None` for a function of release 0.1.
fn data_stem(function: &str) -> Option<&'static str> {
    DATA_FUNCTIONS
        .iter()
        .find(|(name, _)| *name == function)
        .map(|(_, stem)| *stem)
}

/// A float argument (zero past the end of a short row).
fn val<T: Float>(a: &[T], n: usize) -> T {
    a.get(n).copied().unwrap_or(T::ZERO)
}

/// An integer argument (zero past the end of a short row).
fn int(i: &[usize], n: usize) -> usize {
    i.get(n).copied().unwrap_or(0)
}

/// Complex entries from pairs; an odd trailing value is dropped.
fn cm<T: Float>(a: &[T]) -> Vec<Complex<T>> {
    a.chunks_exact(2)
        .filter_map(|p| Some(Complex::new(*p.first()?, *p.get(1)?)))
        .collect()
}

/// Real and imaginary parts in row-major order.
fn flat<T: Float>(z: &[Complex<T>]) -> Vec<T> {
    z.iter().flat_map(|c| [c.re, c.im]).collect()
}

/// Splits at the requested length, cut to the available length.
fn split<T>(a: &[T], n: usize) -> (&[T], &[T]) {
    a.split_at(n.min(a.len()))
}

/// Splits off the requested tail, cut to the available length.
fn split_tail<T>(a: &[T], n: usize) -> (&[T], &[T]) {
    a.split_at(a.len() - n.min(a.len()))
}

/// Caller-owned output or work storage.
fn zeros<T: Float>(n: usize) -> Vec<Complex<T>> {
    vec![Complex::zero(); n]
}

/// The model arguments and remaining arguments of a fixture row.
struct Parts<T> {
    d: usize,
    h: Vec<Complex<T>>,
    jumps: Vec<Complex<T>>,
    rates: Vec<T>,
    rest: Vec<T>,
}

impl<T: Float> Parts<T> {
    /// Checks the model arguments with the public constructor.
    fn model(&self) -> Result<lb::Model<'_, T>, Error> {
        lb::Model::new(self.d, &self.h, &self.jumps, &self.rates)
    }
}

/// Splits model arguments, rejecting a missing integer field.
fn parts<T: Float>(i: &[usize], a: &[T]) -> Result<Parts<T>, Error> {
    let [d, hn, jn, rn, ..] = i else {
        return Err(Error::InvalidInput {
            name: "ints",
            reason: "missing model lengths",
        });
    };
    let (h, a) = split(a, 2 * hn);
    let (j, a) = split(a, 2 * jn);
    let (r, rest) = split(a, *rn);
    Ok(Parts {
        d: *d,
        h: cm(h),
        jumps: cm(j),
        rates: r.to_vec(),
        rest: rest.to_vec(),
    })
}

/// Checked fixture columns and rows; production failures return errors rather than panic.
struct Table {
    name: String,
    columns: Vec<String>,
    rows: Vec<Vec<String>>,
}

impl Table {
    /// Reads the fixture of `function` for the selected precision.
    fn read<T: Float>(function: &str) -> io::Result<Self> {
        let single = T::MANTISSA_DIGITS != 53;
        let (dir, name) = match (data_stem(function), single) {
            (Some(stem), false) => ("tests/data", format!("{stem}.tsv")),
            (Some(stem), true) => ("tests/data", format!("{stem}_f32.tsv")),
            (None, false) => ("tests/fixtures", "values.tsv".to_string()),
            (None, true) => ("tests/fixtures", "values_f32.tsv".to_string()),
        };
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join(dir)
            .join(&name);
        Self::parse(&name, &std::fs::read_to_string(path)?)
    }

    /// Checks the table shape before reading any fields.
    fn parse(name: &str, text: &str) -> io::Result<Self> {
        let mut lines = text.lines().filter(|l| !l.starts_with('#'));
        let header = lines
            .next()
            .ok_or_else(|| io::Error::other("no column line"))?;
        let columns: Vec<String> = header.split('\t').map(str::to_string).collect();
        let rows = lines
            .map(|line| {
                let fields: Vec<String> = line.split('\t').map(str::to_string).collect();
                if fields.len() != columns.len() {
                    return Err(io::Error::other(format!("{name}: bad row {line:?}")));
                }
                Ok(fields)
            })
            .collect::<io::Result<_>>()?;
        Ok(Self {
            name: name.to_string(),
            columns,
            rows,
        })
    }

    /// Finds a required column.
    fn col(&self, column: &str) -> io::Result<usize> {
        self.columns
            .iter()
            .position(|c| c == column)
            .ok_or_else(|| io::Error::other(format!("{}: no column {column}", self.name)))
    }
}

/// Reads a required field with a checked index.
fn field(row: &[String], column: usize) -> io::Result<&str> {
    row.get(column)
        .map(String::as_str)
        .ok_or_else(|| io::Error::other("missing field"))
}

/// Parses one number without a panic on malformed data.
fn num(field: &str) -> io::Result<f64> {
    field.parse().map_err(io::Error::other)
}

/// Parses a semicolon-separated field; a dash represents no values.
fn numbers<T: core::str::FromStr>(field: &str) -> io::Result<Vec<T>>
where
    T::Err: core::fmt::Display,
{
    if field == "-" {
        return Ok(Vec::new());
    }
    field
        .split(';')
        .map(|v| {
            v.parse()
                .map_err(|e: T::Err| io::Error::other(e.to_string()))
        })
        .collect()
}

/// Largest absolute difference, preserving NaNs and rejecting mismatched lengths.
fn max_diff(a: &[f64], b: &[f64]) -> f64 {
    if a.len() != b.len() {
        return f64::INFINITY;
    }
    a.iter().zip(b).fold(0.0, |m: f64, (x, y)| {
        let e = (x - y).abs();
        if e.is_nan() || e > m { e } else { m }
    })
}

/// Replay totals in the JSON report.
#[derive(Debug, Default)]
struct Report {
    rows: usize,
    error_rows: usize,
    x_rows: usize,
    worst: f64,
}

/// Replays the same route O and X bounds as the shared test helper.
fn replay<T: Float, F: Fn(&[usize], &[T]) -> Result<Vec<T>, Error>>(
    function: &str,
    f: F,
) -> io::Result<(Report, f64)> {
    let t = Table::read::<T>(function)?;
    let (cf, cv, cc, ci, ca) = (
        t.col("function")?,
        t.col("variant")?,
        t.col("case")?,
        t.col("ints")?,
        t.col("args")?,
    );
    let (ce, ck) = (t.col("error")?, t.col("k")?);
    let mut report = Report::default();
    let mut failures = Vec::new();
    let mut k = 0.0_f64;
    for row in &t.rows {
        if field(row, cf)? != function {
            continue;
        }
        report.rows += 1;
        let a: Vec<T> = numbers::<f64>(field(row, ca)?)?
            .into_iter()
            .map(T::from_f64)
            .collect();
        let at = format!(
            "{} {function} variant={} case={} ints={}",
            t.name,
            field(row, cv)?,
            field(row, cc)?,
            field(row, ci)?
        );
        let got = f(&numbers::<usize>(field(row, ci)?)?, &a);
        let error = field(row, ce)?;
        if error != "-" {
            report.error_rows += 1;
            let ok = match error.strip_prefix("InvalidInput:") {
                Some(want) => matches!(got, Err(Error::InvalidInput { name, .. }) if name == want),
                None => matches!(got, Err(Error::NoValue { .. })),
            };
            if !ok {
                failures.push(format!("{at}: expected {error}, got {got:?}"));
            }
            continue;
        }
        k = k.max(num(field(row, ck)?)?);
        check_values::<T>(row, &t, got, &at, &mut report, &mut failures)?;
    }

    if report.rows == 0 {
        return Err(io::Error::other(format!(
            "{}: no rows of {function}",
            t.name
        )));
    }
    if !failures.is_empty() {
        return Err(io::Error::other(format!(
            "{}: {} failed rows:\n{}",
            t.name,
            failures.len(),
            failures.join("\n")
        )));
    }
    writeln!(io::stderr(), "{} {function}: {report:?}", t.name)?;
    Ok((report, k))
}

/// The bound comparison also rejects NaNs.
fn within(error: f64, bound: f64) -> bool {
    error <= bound
}

/// Checks route O and route X without changing their arithmetic order.
fn check_values<T: Float>(
    row: &[String],
    t: &Table,
    got: Result<Vec<T>, Error>,
    at: &str,
    report: &mut Report,
    failures: &mut Vec<String>,
) -> io::Result<()> {
    let (co, cs, ck, cx) = (t.col("o")?, t.col("scale")?, t.col("k")?, t.col("x")?);
    let o = numbers::<f64>(field(row, co)?)?;
    let y: Vec<f64> = match got {
        Ok(y) => y.iter().map(|v| v.to_f64()).collect(),
        Err(err) => {
            failures.push(format!("{at}: expected a value, got the error {err:?}"));
            return Ok(());
        }
    };
    let unit = T::EPSILON.to_f64() * num(field(row, cs)?)?;
    let bound = num(field(row, ck)?)? * unit;
    let err = max_diff(&y, &o);
    report.worst = report.worst.max(err / unit);
    if !within(err, bound) {
        failures.push(format!(
            "{at}: route O: error {err:e}, bound {bound:e} ({} values, oracle {})",
            y.len(),
            o.len()
        ));
    }
    if field(row, cx)? != "-" {
        let x = numbers::<f64>(field(row, cx)?)?;
        report.x_rows += 1;
        if !within(max_diff(&y, &x), bound + max_diff(&x, &o)) {
            failures.push(format!("{at}: route X: error {:e}", max_diff(&y, &x)));
        }
    }
    Ok(())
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
    let p = parts(i, a)?;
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
    let p = parts(i, a)?;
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

/// The observables: eigenvalues, eigenvectors, entropy, distance and fidelity.
fn observables<T: Float>(name: &str, i: &[usize], a: &[T]) -> Result<Vec<T>, Error> {
    let d = int(i, 0);
    let (rho, rest) = split(a, 2 * int(i, 1));
    let rho = cm(rho);
    let sigma = cm(split(rest, 2 * int(i, 2)).0);
    let mut out = vec![T::ZERO; int(i, 3)];
    match name {
        "hermitian_eigenvalues" => {
            lb::observe::hermitian_eigenvalues(d, &rho, &mut out, &mut zeros(int(i, 4)))?;
            out.truncate(d);
            Ok(out)
        }
        "von_neumann_entropy" => Ok(vec![lb::observe::von_neumann_entropy(
            d,
            &rho,
            &mut zeros(int(i, 4)),
        )?]),
        "trace_distance" => Ok(vec![lb::observe::trace_distance(
            d,
            &rho,
            &sigma,
            &mut zeros(int(i, 4)),
        )?]),
        "hermitian_eigensystem" => {
            let mut vectors = zeros(int(i, 4));
            let mut work = zeros(int(i, 5));
            lb::observe::hermitian_eigensystem(d, &rho, &mut out, &mut vectors, &mut work)?;
            out.truncate(d);
            Ok(out)
        }
        _ => Ok(vec![lb::observe::state_fidelity(
            d,
            &rho,
            &sigma,
            &mut zeros(int(i, 5)),
        )?]),
    }
}

/// The spin operators; the output is the first `d * d` entries.
fn spin<T: Float>(name: &str, i: &[usize]) -> Result<Vec<T>, Error> {
    let d = int(i, 0);
    let mut out = zeros(int(i, 1));
    match name {
        "spin_z" => lb::operators::spin_z(d, &mut out)?,
        "spin_raise" => lb::operators::spin_raise(d, &mut out)?,
        "spin_lower" => lb::operators::spin_lower(d, &mut out)?,
        "spin_x" => lb::operators::spin_x(d, &mut out)?,
        _ => lb::operators::spin_y(d, &mut out)?,
    }
    out.truncate(d * d);
    Ok(flat(&out))
}

/// The correlations and the driven RK4 step, which take a model and extra operators.
fn dynamics<T: Float>(name: &str, i: &[usize], a: &[T]) -> Result<Vec<T>, Error> {
    let p = parts(i, a)?;
    let m = p.model()?;
    let nn = int(i, 0) * int(i, 0);
    let mut work = zeros(int(i, if name == "evolve_rk4_driven" { 8 } else { 5 }));
    if name == "evolve_rk4_driven" {
        let (drive, tail) = split(&p.rest, 2 * int(i, 5));
        let (omega, tail) = split(tail, 1);
        let (rho, tail) = split(tail, 2 * int(i, 6));
        let t = tail.last().copied().unwrap_or(T::ZERO);
        let mut out = zeros(int(i, 7));
        let (drive, rho) = (cm(drive), cm(rho));
        lb::rk4::evolve_rk4_driven(
            &m,
            &drive,
            val(omega, 0),
            &rho,
            t,
            int(i, 4),
            &mut out,
            &mut work,
        )?;
        return Ok(flat(&out));
    }
    let (ab, tail) = split(&p.rest, 4 * nn);
    let (a_op, b_op) = split(ab, 2 * nn);
    let (rho, tail) = split(tail, 2 * nn);
    let (a_op, b_op, rho) = (cm(a_op), cm(b_op), cm(rho));
    let delay = val(tail, 0);
    if name == "two_time_correlation" {
        let z = lb::propagate::two_time_correlation(&m, &a_op, &b_op, &rho, delay, &mut work)?;
        return Ok(flat(&[z]));
    }
    let mut out = zeros(int(i, 4));
    lb::propagate::correlation_series(&m, &a_op, &b_op, &rho, delay, &mut out, &mut work)?;
    Ok(flat(&out))
}

/// The one-qubit functions of the thermal reference file.
fn bloch<T: Float>(name: &str, i: &[usize], a: &[T]) -> Result<Vec<T>, Error> {
    let len = int(i, 1);
    match name {
        "bloch_vector" => {
            let mut v = vec![T::ZERO; len];
            lb::qubit::bloch_vector(&cm(split(a, 2 * int(i, 0)).0), &mut v)?;
            v.truncate(3);
            Ok(v)
        }
        _ => {
            let mut out = zeros(len);
            if name == "bloch_state" {
                lb::qubit::bloch_state(val(a, 0), val(a, 1), val(a, 2), &mut out)?;
            } else {
                let rho = cm(split(split(a, 4).1, 2 * int(i, 0)).0);
                let (g, n, w, d) = (val(a, 0), val(a, 1), val(a, 2), val(a, 3));
                lb::qubit::qubit_thermal_relaxation(g, n, w, d, &rho, val(a, 12), &mut out)?;
            }
            out.truncate(4);
            Ok(flat(&out))
        }
    }
}

/// Calls `name` with the argument layout of the fixture header.
fn call<T: Float>(name: &str, i: &[usize], a: &[T]) -> Result<Vec<T>, Error> {
    match name {
        "hermitian_eigenvalues"
        | "hermitian_eigensystem"
        | "von_neumann_entropy"
        | "trace_distance"
        | "state_fidelity" => observables(name, i, a),
        "spin_z" | "spin_raise" | "spin_lower" | "spin_x" | "spin_y" => spin(name, i),
        "two_time_correlation" | "correlation_series" | "evolve_rk4_driven" => {
            dynamics(name, i, a)
        }
        "bloch_state" | "bloch_vector" | "qubit_thermal_relaxation" => bloch(name, i, a),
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

/// The JSON object of one function and type.
fn entry<T: Float>(name: &str) -> io::Result<String> {
    let (r, k) = replay::<T, _>(name, |i, a| call(name, i, a))?;
    Ok(format!(
        "{{\"error_rows\": {}, \"k\": {k:.3}, \"rows\": {}, \"worst_error\": {:.3}, \"x_rows\": {}}}",
        r.error_rows, r.rows, r.worst, r.x_rows
    ))
}

/// The whole report as JSON text.
fn report() -> io::Result<String> {
    let entries: BTreeMap<&str, (String, String)> = FUNCTIONS
        .iter()
        .copied()
        .chain(DATA_FUNCTIONS.iter().map(|(name, _)| *name))
        .map(|name| Ok((name, (entry::<f32>(name)?, entry::<f64>(name)?))))
        .collect::<io::Result<_>>()?;
    let body: Vec<String> = entries
        .iter()
        .map(|(name, (single, double))| {
            format!("\"{name}\": {{\"f32\": {single}, \"f64\": {double}}}")
        })
        .collect();
    Ok(format!("{{\n{}\n}}\n", body.join(",\n")))
}

fn main() -> ExitCode {
    let result = report().and_then(|text| io::stdout().write_all(text.as_bytes()));
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            let _ = writeln!(io::stderr(), "{error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    /// Checks every unrounded replay statistic against the unchanged test helper.
    fn compare_replays<T: super::Float>() {
        for name in super::FUNCTIONS {
            let expected = super::common::replay::<T, _>(name, |_, i, a| super::call(name, i, a));
            let (actual, _) = super::replay::<T, _>(name, |i, a| super::call(name, i, a)).unwrap();
            assert_eq!(actual.rows, expected.rows);
            assert_eq!(actual.error_rows, expected.error_rows);
            assert_eq!(actual.x_rows, expected.x_rows);
            assert_eq!(actual.worst.to_bits(), expected.worst.to_bits());
        }
    }

    #[test]
    fn replay_statistics_are_bit_identical_f32() {
        compare_replays::<f32>();
    }

    #[test]
    fn replay_statistics_are_bit_identical_f64() {
        compare_replays::<f64>();
    }

    #[test]
    fn report_matches_committed_json() {
        assert_eq!(
            super::report().unwrap(),
            include_str!("../docs/validation-report.json")
        );
    }

    #[test]
    fn malformed_table_returns_error() {
        assert!(super::Table::parse("bad", "").is_err());
        assert!(super::Table::parse("bad", "function\terror\ntrace_of\n").is_err());
        let table = super::Table::parse("bad", "function\ntrace_of\n").unwrap();
        assert!(table.col("error").is_err());
        assert!(super::field(&[], 0).is_err());
        assert!(super::numbers::<usize>("invalid").is_err());
        assert!(super::num("invalid").is_err());
        assert!(super::parts::<f64>(&[2], &[]).is_err());
    }

    #[test]
    fn replay_returns_error_for_wrong_values_and_errors() {
        assert!(super::replay::<f64, _>("trace_of", |_, _| Ok(vec![0.0])).is_err());
        assert!(super::replay::<f32, _>("trace_of", |_, _| Ok(vec![f32::NAN])).is_err());
        assert!(super::replay::<f64, _>("trace_of", |_, _| Ok(Vec::new())).is_err());
        assert!(super::replay::<f64, _>("missing_function", |_, _| Ok(Vec::new())).is_err());
    }

    #[test]
    fn value_checks_reject_nan_and_wrong_length() {
        let table = super::Table::read::<f64>("trace_of").unwrap();
        let function = table.col("function").unwrap();
        let error = table.col("error").unwrap();
        let row = table
            .rows
            .iter()
            .find(|row| {
                super::field(row, function).unwrap() == "trace_of"
                    && super::field(row, error).unwrap() == "-"
            })
            .unwrap();
        for value in [vec![f64::NAN], Vec::new()] {
            let mut failures = Vec::new();
            super::check_values(
                row,
                &table,
                Ok(value),
                "trace",
                &mut super::Report::default(),
                &mut failures,
            )
            .unwrap();
            assert!(failures.iter().any(|failure| failure.contains("route O")));
        }
    }
}
