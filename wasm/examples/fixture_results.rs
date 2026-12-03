//! Native fixture calls for bit comparisons in language bindings; no oracle formulas.
use core::error::Error as StdError;
use ricemath_lindblad::{Complex, Error, Float, Model, observe, operators, propagate, qubit, rk4};
use ricemath_lindblad_wasm::{FUNCTION_NAMES, Fault, call};
use std::io::{self, Write};

#[rustfmt::skip]
const FILES: [(&str, &str); 14] = [
    ("values", include_str!("../../tests/fixtures/values.tsv")),
    ("values_f32", include_str!("../../tests/fixtures/values_f32.tsv")),
    ("correlation", include_str!("../../tests/data/correlation.tsv")),
    ("correlation_f32", include_str!("../../tests/data/correlation_f32.tsv")),
    ("driven", include_str!("../../tests/data/driven.tsv")),
    ("driven_f32", include_str!("../../tests/data/driven_f32.tsv")),
    ("entropy", include_str!("../../tests/data/entropy.tsv")),
    ("entropy_f32", include_str!("../../tests/data/entropy_f32.tsv")),
    ("fidelity", include_str!("../../tests/data/fidelity.tsv")),
    ("fidelity_f32", include_str!("../../tests/data/fidelity_f32.tsv")),
    ("qubit_thermal", include_str!("../../tests/data/qubit_thermal.tsv")),
    ("qubit_thermal_f32", include_str!("../../tests/data/qubit_thermal_f32.tsv")),
    ("spin", include_str!("../../tests/data/spin.tsv")),
    ("spin_f32", include_str!("../../tests/data/spin_f32.tsv")),
];

#[rustfmt::skip]
fn numbers(s: &str) -> Result<Vec<f64>, core::num::ParseFloatError> {
    if s == "-" { Ok(vec![]) } else { s.split(';').map(str::parse).collect() }
}
#[rustfmt::skip]
fn integer(i: &[usize], n: usize) -> usize { i.get(n).copied().unwrap_or(0) }
#[rustfmt::skip]
fn num(n: usize) -> f64 { f64::from(u32::try_from(n).unwrap_or(u32::MAX)) }
fn prefix(a: &mut &[f64], n: usize) -> Vec<f64> {
    let (head, tail) = a.split_at(n.min(a.len()));
    *a = tail;
    head.to_vec()
}
#[rustfmt::skip]
fn counted(out: &mut Vec<f64>, a: &[f64]) { out.push(num(a.len() / 2)); out.extend(a.iter().take(a.len() / 2 * 2)); }

// Translate fixture closure arguments to the numbered ABI, retaining malformed input slices.
#[rustfmt::skip]
fn pack(f: usize, i: &[usize], mut a: &[f64]) -> Vec<f64> {
    let d = integer(i, 0);
    let mut o = vec![];
    if matches!(f, 1..=4 | 6..=7 | 27..=35) {
        o.push(num(d));
        for k in [1, 2] { let v = prefix(&mut a, 2 * integer(i, k)); counted(&mut o, &v); }
        let rates = prefix(&mut a, integer(i, 3)); o.push(num(rates.len())); o.extend(rates);
    }
    match f {
        0 => { o.push(num(d)); let v = prefix(&mut a, 2 * d * d); counted(&mut o, &v); o.push(a.first().copied().unwrap_or(0.0)); }
        4 => { let n = a.len().saturating_sub(2); let v = prefix(&mut a, n); counted(&mut o, &v); o.extend(a); }
        5 | 9..=11 | 17..=26 => { o.push(num(d)); o.extend(a); }
        12 | 13 | 15 => { o.push(num(d)); o.extend(prefix(&mut a, 2 * integer(i, 1))); }
        7 => { o.push(num(integer(i, 4))); o.extend(a); }
        8 | 14 | 16 => {
            o.push(num(d)); let n = if f == 8 { d * d } else { integer(i, 1) };
            let v = prefix(&mut a, 2 * n); counted(&mut o, &v);
            if f == 8 { o.extend(a); } else { o.extend(prefix(&mut a, 2 * integer(i, 2))); }
        }
        28 | 31 => { let n = a.len().saturating_sub(1); let v = prefix(&mut a, n); counted(&mut o, &v); o.push(a.first().copied().unwrap_or(0.0)); if f == 31 { o.push(num(integer(i, 4))); } }
        29 | 30 => { for _ in 0..3 { let v = prefix(&mut a, 2 * d * d); counted(&mut o, &v); } o.extend(a); if f == 30 { o.push(num(integer(i, 4).max(1))); } }
        32 => {
            let h = prefix(&mut a, 2 * integer(i, 5)); counted(&mut o, &h);
            o.extend(prefix(&mut a, 1)); let rho = prefix(&mut a, 2 * integer(i, 6)); counted(&mut o, &rho);
            o.extend(a); o.push(num(integer(i, 4)));
        }
        34 | 35 => { let n = if f == 35 { 2 * d } else { a.len().saturating_sub(1) }; let v = prefix(&mut a, n); counted(&mut o, &v); o.extend(prefix(&mut a, 1).first().copied().or(Some(0.0))); if f == 35 { o.extend(a); } }
        36 | 38 => { o.extend(prefix(&mut a, if f == 36 { 3 } else { 4 })); let rho = prefix(&mut a, if f == 36 { 8 } else { 2 * d }); counted(&mut o, &rho); o.extend(a); }
        _ => o.extend(a),
    }
    o
}

#[rustfmt::skip]
fn complex<T: Float>(a: &[f64]) -> Vec<Complex<T>> {
    a.chunks_exact(2).filter_map(|p| match *p {
        [r, i] => Some(Complex::new(T::from_f64(r), T::from_f64(i))), _ => None,
    }).collect()
}
// Buffer errors cannot be expressed by the ABI. Check them natively with the fixture sizes.
#[rustfmt::skip]
fn native_buffer<T: Float>(f: usize, i: &[usize], a: &[f64]) -> Result<(), Error> {
    let d = integer(i, 0);
    let z = |n| vec![Complex::<T>::zero(); n];
    let v = |n| vec![T::ZERO; n];
    let (an, bn) = (integer(i, 1), integer(i, 2));
    let rho = complex::<T>(a.get(..2 * an).unwrap_or(a));
    let sigma = complex::<T>(a.get(2 * an..2 * (an + bn)).unwrap_or(&[]));
    match f {
        12 => observe::hermitian_eigenvalues(d, &rho, &mut v(integer(i, 3)), &mut z(integer(i, 4))),
        13 => observe::von_neumann_entropy(d, &rho, &mut z(integer(i, 4))).map(|_| ()),
        14 => observe::trace_distance(d, &rho, &sigma, &mut z(integer(i, 4))).map(|_| ()),
        15 => observe::hermitian_eigensystem(d, &rho, &mut v(integer(i, 3)), &mut z(integer(i, 4)), &mut z(integer(i, 5))),
        16 => observe::state_fidelity(d, &rho, &sigma, &mut z(integer(i, 5))).map(|_| ()),
        22..=26 => {
            let ops = [operators::spin_z, operators::spin_raise, operators::spin_lower, operators::spin_x, operators::spin_y];
            ops.get(f - 22).map_or(Ok(()), |op| op(d, &mut z(an)))
        }
        38 => qubit::qubit_thermal_relaxation(T::from_f64(a.first().copied().unwrap_or(0.0)), T::from_f64(a.get(1).copied().unwrap_or(0.0)), T::from_f64(a.get(2).copied().unwrap_or(0.0)), T::from_f64(a.get(3).copied().unwrap_or(0.0)), &complex(a.get(4..12).unwrap_or(&[])), T::from_f64(a.get(12).copied().unwrap_or(0.0)), &mut z(an)),
        _ => {
            let mut rest = a;
            let h = complex::<T>(&prefix(&mut rest, 2 * an));
            let j = complex::<T>(&prefix(&mut rest, 2 * bn));
            let rates: Vec<T> = prefix(&mut rest, integer(i, 3)).into_iter().map(T::from_f64).collect();
            let m = Model::new(d, &h, &j, &rates)?;
            if f == 32 {
                let h1 = complex::<T>(&prefix(&mut rest, 2 * integer(i, 5)));
                let omega = T::from_f64(prefix(&mut rest, 1).first().copied().unwrap_or(0.0));
                let rho = complex::<T>(&prefix(&mut rest, 2 * integer(i, 6)));
                rk4::evolve_rk4_driven(&m, &h1, omega, &rho, T::from_f64(rest.first().copied().unwrap_or(0.0)), integer(i, 4), &mut z(integer(i, 7)), &mut z(integer(i, 8)))
            } else {
                let aa = complex::<T>(&prefix(&mut rest, 2 * d * d));
                let bb = complex::<T>(&prefix(&mut rest, 2 * d * d));
                let rho = complex::<T>(&prefix(&mut rest, 2 * d * d));
                let t = T::from_f64(rest.first().copied().unwrap_or(0.0));
                if f == 29 { propagate::two_time_correlation(&m, &aa, &bb, &rho, t, &mut z(integer(i, 5))).map(|_| ()) }
                else { propagate::correlation_series(&m, &aa, &bb, &rho, t, &mut z(integer(i, 4)), &mut z(integer(i, 5))) }
            }
        }
    }
}
#[rustfmt::skip]
fn bits(a: &[f64]) -> String {
    if a.is_empty() { return "-".into(); }
    a.iter().map(|x| format!("{:016x}", x.to_bits())).collect::<Vec<_>>().join(";")
}

#[rustfmt::skip]
fn run<T: Float>(file: &str, text: &str, w: &mut impl Write) -> Result<(usize, usize), Box<dyn StdError>> {
    let mut lines = text.lines().filter(|l| !l.starts_with('#') && !l.is_empty());
    let header: Vec<_> = lines.next().ok_or("missing header")?.split('\t').collect();
    let (mut count, mut native) = (0, 0);
    for (row, line) in lines.enumerate() {
        let cells: Vec<_> = line.split('\t').collect();
        let field = |key| header.iter().position(|h| *h == key).and_then(|n| cells.get(n)).copied().unwrap_or("-");
        let f = FUNCTION_NAMES.iter().position(|n| n.to_bytes() == field("function").as_bytes()).ok_or("unknown fixture function")?;
        let i: Vec<usize> = if field("ints") == "-" { vec![] } else { field("ints").split(';').map(str::parse).collect::<Result<_, _>>()? };
        let a = numbers(field("args"))?;
        let args = pack(f, &i, &a);
        let expected = field("error");
        let buffer = matches!(expected, "InvalidInput:out" | "InvalidInput:work" | "InvalidInput:values" | "InvalidInput:vectors");
        let id = format!("{file}:{}:{}:{}", row + 1, field("function"), field("case"));
        if buffer {
            let got = native_buffer::<T>(f, &i, &a);
            if !matches!(got, Err(Error::InvalidInput { name, .. }) if Some(name) == expected.strip_prefix("InvalidInput:")) { return Err(format!("{id}: native buffer error {got:?}").into()); }
            native += 1;
        }
        let mut out = vec![];
        let result = call::<T>(u32::try_from(f)?, &args, &mut out);
        let (status, detail) = match result {
            Ok(()) if expected == "-" || buffer => (0, "-".to_string()),
            Err(Fault::Core(fault)) => {
                let detail = fault.detail();
                let name: String = detail.field.iter().take_while(|b| **b != 0).map(|b| char::from(b.to_ne_bytes()[0])).collect();
                if buffer || !(expected == "NoValue" && detail.code & 255 == 2 || expected.strip_prefix("InvalidInput:") == Some(name.as_str()) && detail.code & 255 == 1) { return Err(format!("{id}: expected {expected}, got {detail:?}").into()); }
                (detail.code, if name.is_empty() { "-".to_string() } else { name })
            }
            other => return Err(format!("{id}: expected {expected}, got {other:?}").into()),
        };
        writeln!(w, "R\t{}\t{f}\t{id}\t{}\t{}\t{status}\t{detail}", if T::MANTISSA_DIGITS == 53 { "f64" } else { "f32" }, bits(&args), bits(&out))?;
        count += 1;
    }
    Ok((count, native))
}
#[rustfmt::skip]
fn main() -> Result<(), Box<dyn StdError>> {
    let mut w = io::BufWriter::new(io::stdout().lock());
    let (mut count, mut native) = (0, 0);
    for (file, text) in FILES {
        let (n, b) = if file.ends_with("_f32") { run::<f32>(file, text, &mut w)? }
        else { run::<f64>(file, text, &mut w)? };
        count += n;
        native += b;
    }
    if native != 36 { return Err(format!("expected 36 native buffer error rows, got {native}").into()); }
    writeln!(w, "END {count}")?;
    Ok(())
}
