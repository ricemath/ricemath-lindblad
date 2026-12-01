//! The fixture reader and the replay helper, shared by every test file (`mod common;`).
//!
//! [`replay`] runs one function over all its rows of `tests/fixtures/values.tsv` (f64) or
//! `values_f32.tsv` (f32). The rules of the routes O and X are written in the header of each
//! fixture file and in the doc of [`replay`]. The helper collects every failed check and
//! panics at the end with the text `failed rows` and the list. `tests/replay_guard.rs` proves
//! that the helper rejects wrong results.
//!
//! A function under test is given as a closure `|variant, ints, args|` that returns the
//! result as a vector of reals (a complex matrix or ket as re, im pairs in row-major order,
//! by [`flat`]): `ints` are the integer arguments and `args` the float arguments of the row.
//! A model function has `ints = [d, hn, jn, rn, ...]` and its `args` start with the model:
//! [`parts`] splits them into a [`Parts`] whose `model()` is `Model::new` of the row (its
//! error is the error of the row) and whose `rest` holds the other float arguments. Helpers
//! turn the rest into arguments: [`cm`] (re, im pairs to complex entries), [`split`] (the
//! first `n` values and the rest), [`split_tail`] (all but the last `n` values, and those),
//! [`zeros`] (an output or work slice). Examples:
//! `|_, i, a| { let p = common::parts(i, a); let m = p.model()?; let mut out =
//! common::zeros(i[0] * i[0]); let mut w = common::zeros(2 * i[0] * i[0]);
//! lindblad_rhs(&m, &common::cm(&p.rest), &mut out, &mut w)?; Ok(common::flat(&out)) }`;
//! for `evolve_rk4` the rest is `rho0` and `t`: `let (rho0, t) = common::split_tail(&p.rest,
//! 1);`.
//!
//! Each test file includes this module with `#[cfg(test)] mod common;`. The test
//! `common_helpers_are_used` below names every helper, so no helper is dead code in a test
//! file that uses only some of them.

use std::fs;
use std::path::PathBuf;

use ricemath_lindblad::{Complex, Error, Float, Model};

/// One fixture file: the column names and the data rows (the header lines `#` are skipped).
pub(crate) struct Table {
    pub(crate) name: String,
    pub(crate) columns: Vec<String>,
    pub(crate) rows: Vec<Vec<String>>,
}

impl Table {
    /// Reads `tests/fixtures/values.tsv` (f64) or `values_f32.tsv` (f32).
    pub(crate) fn read<T: Float>() -> Self {
        if T::MANTISSA_DIGITS == 53 {
            Self::read_file("values.tsv")
        } else {
            Self::read_file("values_f32.tsv")
        }
    }

    /// Reads `tests/fixtures/<name>`.
    pub(crate) fn read_file(name: &str) -> Self {
        let path: PathBuf = [env!("CARGO_MANIFEST_DIR"), "tests", "fixtures", name]
            .iter()
            .collect();
        let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        let mut lines = text.lines().filter(|l| !l.starts_with('#'));
        let columns: Vec<String> = lines
            .next()
            .unwrap_or_else(|| panic!("{name}: no column line"))
            .split('\t')
            .map(str::to_string)
            .collect();
        let rows: Vec<Vec<String>> = lines
            .map(|l| {
                let f: Vec<String> = l.split('\t').map(str::to_string).collect();
                assert_eq!(f.len(), columns.len(), "{name}: bad row {l:?}");
                f
            })
            .collect();
        Self {
            name: name.to_string(),
            columns,
            rows,
        }
    }

    /// The index of a column.
    pub(crate) fn col(&self, column: &str) -> usize {
        self.columns
            .iter()
            .position(|c| c == column)
            .unwrap_or_else(|| panic!("{}: no column {column}", self.name))
    }
}

/// A number field (`nan`, `inf`, `-inf` and shortest round-trip decimal text).
pub(crate) fn num(field: &str) -> f64 {
    field
        .parse()
        .unwrap_or_else(|e| panic!("bad number {field:?}: {e}"))
}

/// The numbers of a field with `;` between them (`-` is none).
pub(crate) fn nums(field: &str) -> Vec<f64> {
    if field == "-" {
        return Vec::new();
    }
    field.split(';').map(num).collect()
}

/// The integer arguments of the field `ints` (`-` is none).
pub(crate) fn ints(field: &str) -> Vec<usize> {
    if field == "-" {
        return Vec::new();
    }
    field
        .split(';')
        .map(|v| {
            v.parse()
                .unwrap_or_else(|e| panic!("bad integer {v:?}: {e}"))
        })
        .collect()
}

/// The float arguments of the field `args`, rounded to `T` (exact: every argument is an f32
/// value).
pub(crate) fn args<T: Float>(field: &str) -> Vec<T> {
    nums(field).into_iter().map(T::from_f64).collect()
}

/// `err <= bound` (false for NaN): the form of every bound check of the helper.
pub(crate) fn within(err: f64, bound: f64) -> bool {
    err <= bound
}

/// The machine epsilon of `T` as `f64`.
pub(crate) fn eps<T: Float>() -> f64 {
    T::EPSILON.to_f64()
}

/// Complex entries from re, im pairs (a last odd value is dropped).
pub(crate) fn cm<T: Float>(a: &[T]) -> Vec<Complex<T>> {
    a.chunks_exact(2)
        .map(|p| Complex::new(p[0], p[1]))
        .collect()
}

/// Re, im pairs of complex entries.
pub(crate) fn flat<T: Float>(z: &[Complex<T>]) -> Vec<T> {
    z.iter().flat_map(|c| [c.re, c.im]).collect()
}

/// The first `n` values and the rest (`n` is cut to the length).
pub(crate) fn split<T>(a: &[T], n: usize) -> (&[T], &[T]) {
    a.split_at(n.min(a.len()))
}

/// `n` complex zeros (an output or work slice).
pub(crate) fn zeros<T: Float>(n: usize) -> Vec<Complex<T>> {
    vec![Complex::zero(); n]
}

/// The parts of a model row: `ints = [d, hn, jn, rn, ...]`, `args` = `h` (`hn` complex
/// entries), `jumps` (`jn` complex entries), `rates` (`rn` values) and the rest. A short row
/// gives short parts (the model check then names the argument).
pub(crate) struct Parts<T> {
    pub(crate) d: usize,
    pub(crate) h: Vec<Complex<T>>,
    pub(crate) jumps: Vec<Complex<T>>,
    pub(crate) rates: Vec<T>,
    pub(crate) rest: Vec<T>,
}

impl<T: Float> Parts<T> {
    /// `Model::new` of the row.
    pub(crate) fn model(&self) -> Result<Model<'_, T>, Error> {
        Model::new(self.d, &self.h, &self.jumps, &self.rates)
    }
}

/// Splits a model row (see [`Parts`]).
pub(crate) fn parts<T: Float>(i: &[usize], a: &[T]) -> Parts<T> {
    let (h, a) = split(a, 2 * i[1]);
    let (j, a) = split(a, 2 * i[2]);
    let (r, rest) = split(a, i[3]);
    Parts {
        d: i[0],
        h: cm(h),
        jumps: cm(j),
        rates: r.to_vec(),
        rest: rest.to_vec(),
    }
}

/// All but the last `n` values, and the last `n` values (`n` is cut to the length).
pub(crate) fn split_tail<T>(a: &[T], n: usize) -> (&[T], &[T]) {
    a.split_at(a.len() - n.min(a.len()))
}

/// Panics with the list of failures, if there is one.
pub(crate) fn finish(file: &str, failures: &[String]) {
    assert!(
        failures.is_empty(),
        "{file}: {} failed rows:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

/// What a replay did. A test compares the counts with the numbers of the fixture.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Report {
    /// The rows of the function.
    pub(crate) rows: usize,
    /// The rows that must give an error (`NoValue` or `InvalidInput`).
    pub(crate) error_rows: usize,
    /// The rows with a route X value.
    pub(crate) x_rows: usize,
    /// The largest error of route O, in units of `eps * scale` of its row (the bound is `k`).
    pub(crate) worst: f64,
}

/// The largest `|a_i - b_i|` (infinite for different lengths; NaN when a difference is NaN,
/// so that a NaN result fails every bound: `f64::max` would drop it).
fn max_diff(a: &[f64], b: &[f64]) -> f64 {
    if a.len() != b.len() {
        return f64::INFINITY;
    }
    a.iter().zip(b).fold(0.0, |m: f64, (x, y)| {
        let e = (x - y).abs();
        if e.is_nan() || e > m { e } else { m }
    })
}

/// Replays every row of `function` through `f(variant, ints, args)`.
///
/// - Column `error`: `NoValue` must give `Error::NoValue`; `InvalidInput:<name>` must give
///   `Error::InvalidInput` with that name.
/// - Route O, other rows: the result has as many values as `o`, and
///   `max_i |y_i - o_i| <= k * eps * scale`.
/// - Route X: `max_i |y_i - x_i| <= k * eps * scale + max_i |x_i - o_i|` where the row has `x`.
pub(crate) fn replay<T: Float, F: Fn(&str, &[usize], &[T]) -> Result<Vec<T>, Error>>(
    function: &str,
    f: F,
) -> Report {
    let t = Table::read::<T>();
    let (cf, cv, cc, ci, ca) = (
        t.col("function"),
        t.col("variant"),
        t.col("case"),
        t.col("ints"),
        t.col("args"),
    );
    let (ce, co, cs, ck, cx) = (
        t.col("error"),
        t.col("o"),
        t.col("scale"),
        t.col("k"),
        t.col("x"),
    );
    let mut report = Report::default();
    let mut failures = Vec::new();
    for r in t.rows.iter().filter(|r| r[cf] == function) {
        report.rows += 1;
        let a = args::<T>(&r[ca]);
        let at = format!(
            "{} {function} variant={} case={} ints={}",
            t.name, r[cv], r[cc], r[ci]
        );
        let got = f(&r[cv], &ints(&r[ci]), &a);
        let error = r[ce].as_str();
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
        let o = nums(&r[co]);
        let y: Vec<f64> = match got {
            Ok(y) => y.iter().map(|v| v.to_f64()).collect(),
            Err(err) => {
                failures.push(format!("{at}: expected a value, got the error {err:?}"));
                continue;
            }
        };
        let unit = eps::<T>() * num(&r[cs]);
        let bound = num(&r[ck]) * unit;
        let err = max_diff(&y, &o);
        report.worst = report.worst.max(err / unit);
        if !within(err, bound) {
            failures.push(format!(
                "{at}: route O: error {err:e}, bound {bound:e} ({} values, oracle {})",
                y.len(),
                o.len()
            ));
        }
        if r[cx] != "-" {
            let x = nums(&r[cx]);
            report.x_rows += 1;
            if !within(max_diff(&y, &x), bound + max_diff(&x, &o)) {
                failures.push(format!("{at}: route X: error {:e}", max_diff(&y, &x)));
            }
        }
    }
    assert!(report.rows > 0, "{}: no rows of {function}", t.name);
    finish(&t.name, &failures);
    eprintln!("{} {function}: {report:?}", t.name);
    report
}

/// `|a - b| <= k * eps * max(1, |b|)` in the type `T` (a helper for the route P tests).
pub(crate) fn close<T: Float>(a: T, b: T, k: f64) -> bool {
    within(
        (a.to_f64() - b.to_f64()).abs(),
        k * eps::<T>() * b.to_f64().abs().max(1.0),
    )
}

/// Names every helper, so that none is dead code in a test file that uses only some.
#[test]
fn common_helpers_are_used() {
    let t = Table::read::<f64>();
    assert!(t.rows.len() > 300);
    assert!(Table::read::<f32>().rows.len() > 300);
    assert!(within(num("1.5"), 2.0) && eps::<f32>() > eps::<f64>());
    assert_eq!(nums("-").len() + ints("-").len(), 0);
    assert_eq!(ints("2;3"), vec![2, 3]);
    assert_eq!(args::<f64>("1;2.5").len(), 2);
    let z = cm(&[1.0_f64, 2.0, 3.0, 4.0, 5.0]);
    assert_eq!(z.len(), 2);
    assert_eq!(flat(&z), vec![1.0, 2.0, 3.0, 4.0]);
    assert_eq!(split(&[1, 2, 3], 5).0.len(), 3);
    assert_eq!(zeros::<f32>(3).len(), 3);
    assert_eq!(split_tail(&[1, 2, 3], 1), (&[1, 2][..], &[3][..]));
    assert_eq!(split_tail(&[1], 5).1.len(), 1);
    // A closed qubit: h = diag(1, -1), no jumps; the rest is one value.
    let p = parts::<f64>(
        &[2, 4, 0, 0],
        &[1.0, 0.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 0.5],
    );
    assert_eq!((p.d, p.h.len(), p.jumps.len(), p.rates.len()), (2, 4, 0, 0));
    assert_eq!(p.model().map(|m| m.jump_count()), Ok(0));
    assert!(close(p.rest[0], 0.5, 0.0));
}

/// Names the replay helpers (split from `common_helpers_are_used` for its size).
#[test]
fn common_replay_helpers_are_used() {
    finish("none", &[]);
    let r = replay::<f64, _>("effective_hamiltonian", |_, i, a| {
        let p = parts(i, a);
        let m = p.model()?;
        let mut out = zeros(i[0] * i[0]);
        ricemath_lindblad::effective_hamiltonian(&m, &mut out)?;
        Ok(flat(&out))
    });
    assert!(r.rows > 0);
    assert_eq!(Report::default().rows, 0);
    assert!(max_diff(&[1.0], &[]).is_infinite());
    assert!(max_diff(&[f64::NAN, 1.0], &[0.0, 1.0]).is_nan());
    assert!(!within(max_diff(&[1.0, f64::NAN], &[1.0, 0.0]), 1.0));
}
