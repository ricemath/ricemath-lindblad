//! Fixture rows replayed through the exported C functions, compared with the core bits and errors, and a thread test.
#![cfg(test)]
use ricemath_lindblad::operators::{self, create, destroy, number_operator, thermal_state};
use ricemath_lindblad::propagate::{evolve_exact, two_time_correlation};
use ricemath_lindblad::{Complex, Error, Float, Model};
use ricemath_lindblad::{effective_hamiltonian, expectation, lindblad_rhs, liouvillian, purity_of, trace_of};
use ricemath_lindblad_capi::*;

type Cx<T> = RmLindbladComplex<T>;
type Det = RmLindbladErrorDetail;
const VALUES: [&str; 2] = [include_str!("../../tests/fixtures/values.tsv"), include_str!("../../tests/fixtures/values_f32.tsv")];
const CORRELATION: [&str; 2] = [include_str!("../../tests/data/correlation.tsv"), include_str!("../../tests/data/correlation_f32.tsv")];
const SPIN: [&str; 2] = [include_str!("../../tests/data/spin.tsv"), include_str!("../../tests/data/spin_f32.tsv")];

/// One fixture row: the integer and the float arguments.
struct Row<T> {
    ints: Vec<usize>,
    args: Vec<T>,
}
/// What one call gave: the code, the detail field and the bits of every output value.
#[derive(Debug, PartialEq)]
struct Out {
    code: i32,
    field: String,
    bits: Vec<u64>,
}
/// A function: its fixture name, the C parameter names in order (the code table), the core call and the C call.
struct Entry<T> {
    name: &'static str,
    order: &'static str,
    core: fn(&Row<T>) -> Result<Vec<T>, Error>,
    c: fn(&Row<T>) -> Out,
}
/// The one table: the core function and the C names of each function, written once.
macro_rules! functions {
    ($($name:literal $order:literal $core:ident $shape:ident $c64:ident $c32:ident;)*) => {
        fn table64() -> Vec<Entry<f64>> {
            vec![$(Entry { name: $name, order: $order, core: $core::<f64>, c: |r| $shape($c64, r) }),*]
        }
        fn table32() -> Vec<Entry<f32>> {
            vec![$(Entry { name: $name, order: $order, core: $core::<f32>, c: |r| $shape($c32, r) }),*]
        }
    };
}
functions! {
    "lindblad_rhs" "d h h_len jumps jumps_len rates rates_len rho rho_len out out_len work work_len" core_rhs c_rhs rm_lindblad_lindblad_rhs rm_lindblad_lindblad_rhs_f32;
    "liouvillian" "d h h_len jumps jumps_len rates rates_len out out_len work work_len" core_liou c_liou rm_lindblad_liouvillian rm_lindblad_liouvillian_f32;
    "effective_hamiltonian" "d h h_len jumps jumps_len rates rates_len out out_len" core_eff c_eff rm_lindblad_effective_hamiltonian rm_lindblad_effective_hamiltonian_f32;
    "evolve_exact" "d h h_len jumps jumps_len rates rates_len rho0 rho0_len t out out_len work work_len" core_evolve c_evolve rm_lindblad_evolve_exact rm_lindblad_evolve_exact_f32;
    "two_time_correlation" "d h h_len jumps jumps_len rates rates_len a a_len b b_len rho rho_len tau work work_len out" core_corr c_corr rm_lindblad_two_time_correlation rm_lindblad_two_time_correlation_f32;
    "trace_of" "d a a_len out" core_trace c_trace rm_lindblad_trace_of rm_lindblad_trace_of_f32;
    "purity_of" "d rho rho_len out" core_purity c_purity rm_lindblad_purity_of rm_lindblad_purity_of_f32;
    "expectation" "d op op_len rho rho_len out" core_expect c_expect rm_lindblad_expectation rm_lindblad_expectation_f32;
    "create" "d out out_len" core_create c_op rm_lindblad_create rm_lindblad_create_f32;
    "destroy" "d out out_len" core_destroy c_op rm_lindblad_destroy rm_lindblad_destroy_f32;
    "number_operator" "d out out_len" core_number c_op rm_lindblad_number_operator rm_lindblad_number_operator_f32;
    "spin_z" "d out out_len" core_spin_z c_op rm_lindblad_spin_z rm_lindblad_spin_z_f32;
    "spin_raise" "d out out_len" core_spin_raise c_op rm_lindblad_spin_raise rm_lindblad_spin_raise_f32;
    "spin_lower" "d out out_len" core_spin_lower c_op rm_lindblad_spin_lower rm_lindblad_spin_lower_f32;
    "spin_x" "d out out_len" core_spin_x c_op rm_lindblad_spin_x rm_lindblad_spin_x_f32;
    "spin_y" "d out out_len" core_spin_y c_op rm_lindblad_spin_y rm_lindblad_spin_y_f32;
    "thermal_state" "d nbar out out_len" core_thermal c_thermal rm_lindblad_thermal_state rm_lindblad_thermal_state_f32;
}

fn sent<T: Float>() -> T {
    T::from_f64(-1234.5)
}
fn cs<T: Float>(n: usize) -> Vec<Complex<T>> {
    vec![Complex::new(sent(), sent()); n]
}
fn cbuf<T: Float>(n: usize) -> Vec<Cx<T>> {
    vec![Cx { re: sent(), im: sent() }; n]
}
fn cx<T: Float>(z: &[Complex<T>]) -> Vec<Cx<T>> {
    z.iter().map(|c| Cx { re: c.re, im: c.im }).collect()
}
fn cm<T: Float>(a: &[T]) -> Vec<Complex<T>> {
    a.chunks_exact(2).map(|p| Complex::new(p[0], p[1])).collect()
}
fn flat<T: Float>(z: &[Complex<T>]) -> Vec<T> {
    z.iter().flat_map(|c| [c.re, c.im]).collect()
}
fn cflat<T: Float>(z: &[Cx<T>]) -> Vec<T> {
    z.iter().flat_map(|c| [c.re, c.im]).collect()
}
fn cut<T>(a: &[T], n: usize) -> (&[T], &[T]) {
    a.split_at(n.min(a.len()))
}
fn blank() -> Det {
    Det { code: 0, set: 0, expected: 0, found: 0, index: 0, expected_value: 0.0, found_value: 0.0, field: [0; 32], reason: [0; 128] }
}
fn out_of<T: Float>(code: i32, det: &Det, values: &[T]) -> Out {
    let field = det.field.iter().take_while(|c| **c != 0).map(|c| char::from(c.to_ne_bytes()[0])).collect();
    Out { code, field, bits: values.iter().map(|v| v.to_f64().to_bits()).collect() }
}

/// The model parts of a row: `ints = [d, hn, jn, rn, ..]`, `args` = h, jumps, rates, rest.
struct Parts<T> {
    d: usize,
    h: Vec<Complex<T>>,
    j: Vec<Complex<T>>,
    r: Vec<T>,
    rest: Vec<T>,
}
fn parts<T: Float>(row: &Row<T>) -> Parts<T> {
    let i = &row.ints;
    let (h, a) = cut(&row.args, 2 * i[1]);
    let (j, a) = cut(a, 2 * i[2]);
    let (r, rest) = cut(a, i[3]);
    Parts { d: i[0], h: cm(h), j: cm(j), r: r.to_vec(), rest: rest.to_vec() }
}
fn model<T: Float>(p: &Parts<T>) -> Result<Model<'_, T>, Error> {
    Model::new(p.d, &p.h, &p.j, &p.r)
}
/// The state and the time of an `evolve_exact` row.
fn evo_args<T: Float>(p: &Parts<T>) -> (Vec<Complex<T>>, T) {
    let (rho, t) = cut(&p.rest, 2 * p.d * p.d);
    (cm(rho), t.first().copied().unwrap_or(T::ZERO))
}
/// The matrices a, b, the state and the delay of a correlation row.
fn corr_args<T: Float>(p: &Parts<T>) -> (Vec<Complex<T>>, Vec<Complex<T>>, Vec<Complex<T>>, T) {
    let n = 2 * p.d * p.d;
    let (a, rest) = cut(&p.rest, n);
    let (b, rest) = cut(rest, n);
    let (rho, tau) = cut(rest, n);
    (cm(a), cm(b), cm(rho), tau.first().copied().unwrap_or(T::ZERO))
}
fn op_len<T>(row: &Row<T>) -> usize {
    row.ints.get(1).copied().unwrap_or(row.ints[0] * row.ints[0])
}

fn core_rhs<T: Float>(row: &Row<T>) -> Result<Vec<T>, Error> {
    let p = parts(row);
    let (m, n) = (model(&p)?, p.d * p.d);
    let (mut out, mut work) = (cs(n), cs(2 * n));
    lindblad_rhs(&m, &cm(&p.rest), &mut out, &mut work)?;
    Ok(flat(&out))
}
fn core_liou<T: Float>(row: &Row<T>) -> Result<Vec<T>, Error> {
    let p = parts(row);
    let (m, n) = (model(&p)?, p.d * p.d);
    let (mut out, mut work) = (cs(n * n), cs(n));
    liouvillian(&m, &mut out, &mut work)?;
    Ok(flat(&out))
}
fn core_eff<T: Float>(row: &Row<T>) -> Result<Vec<T>, Error> {
    let p = parts(row);
    let m = model(&p)?;
    let mut out = cs(p.d * p.d);
    effective_hamiltonian(&m, &mut out)?;
    Ok(flat(&out))
}
fn core_evolve<T: Float>(row: &Row<T>) -> Result<Vec<T>, Error> {
    let p = parts(row);
    let (m, n) = (model(&p)?, p.d * p.d);
    let (rho, t) = evo_args(&p);
    let (mut out, mut work) = (cs(n), cs(4 * n * n));
    evolve_exact(&m, &rho, t, &mut out, &mut work)?;
    Ok(flat(&out))
}
fn core_corr<T: Float>(row: &Row<T>) -> Result<Vec<T>, Error> {
    let p = parts(row);
    let m = model(&p)?;
    let (a, b, rho, tau) = corr_args(&p);
    let mut work = cs(row.ints[5]);
    let z = two_time_correlation(&m, &a, &b, &rho, tau, &mut work)?;
    Ok(vec![z.re, z.im])
}
fn core_trace<T: Float>(row: &Row<T>) -> Result<Vec<T>, Error> {
    trace_of(row.ints[0], &cm(&row.args)).map(|z| vec![z.re, z.im])
}
fn core_purity<T: Float>(row: &Row<T>) -> Result<Vec<T>, Error> {
    purity_of(row.ints[0], &cm(&row.args)).map(|v| vec![v])
}
fn core_expect<T: Float>(row: &Row<T>) -> Result<Vec<T>, Error> {
    let (op, rho) = cut(&row.args, 2 * row.ints[0] * row.ints[0]);
    expectation(row.ints[0], &cm(op), &cm(rho)).map(|z| vec![z.re, z.im])
}
type OpFn<T> = fn(usize, &mut [Complex<T>]) -> Result<(), Error>;
fn core_op<T: Float>(row: &Row<T>, f: OpFn<T>) -> Result<Vec<T>, Error> {
    let mut out = cs(op_len(row));
    f(row.ints[0], &mut out)?;
    Ok(flat(&out))
}
macro_rules! core_ops {
    ($($name:ident $path:path;)*) => { $(fn $name<T: Float>(row: &Row<T>) -> Result<Vec<T>, Error> { core_op(row, $path) })* };
}
core_ops! { core_create create; core_destroy destroy; core_number number_operator; core_spin_z operators::spin_z;
    core_spin_raise operators::spin_raise; core_spin_lower operators::spin_lower; core_spin_x operators::spin_x; core_spin_y operators::spin_y; }
fn core_thermal<T: Float>(row: &Row<T>) -> Result<Vec<T>, Error> {
    let mut out = cs(op_len(row));
    thermal_state(row.ints[0], row.args.first().copied().unwrap_or(T::ZERO), &mut out)?;
    Ok(flat(&out))
}

type RhsFn<T> = unsafe extern "C" fn(usize, *const Cx<T>, usize, *const Cx<T>, usize, *const T, usize, *const Cx<T>, usize, *mut Cx<T>, usize, *mut Cx<T>, usize, *mut Det) -> i32;
fn c_rhs<T: Float>(f: RhsFn<T>, row: &Row<T>) -> Out {
    let p = parts(row);
    let (h, j, rho, n) = (cx(&p.h), cx(&p.j), cx(&cm(&p.rest)), p.d * p.d);
    let (mut out, mut work, mut det) = (cbuf::<T>(n), cbuf::<T>(2 * n), blank());
    // SAFETY: every pointer is live and valid for its length; the buffers are disjoint.
    let code = unsafe { f(p.d, h.as_ptr(), h.len(), j.as_ptr(), j.len(), p.r.as_ptr(), p.r.len(),rho.as_ptr(), rho.len(), out.as_mut_ptr(), n, work.as_mut_ptr(), 2 * n, &raw mut det) };
    out_of(code, &det, &cflat(&out))
}
type LiouFn<T> = unsafe extern "C" fn(usize, *const Cx<T>, usize, *const Cx<T>, usize, *const T, usize, *mut Cx<T>, usize, *mut Cx<T>, usize, *mut Det) -> i32;
fn c_liou<T: Float>(f: LiouFn<T>, row: &Row<T>) -> Out {
    let p = parts(row);
    let (h, j, n) = (cx(&p.h), cx(&p.j), p.d * p.d);
    let (mut out, mut work, mut det) = (cbuf::<T>(n * n), cbuf::<T>(n), blank());
    // SAFETY: every pointer is live and valid for its length; the buffers are disjoint.
    let code = unsafe { f(p.d, h.as_ptr(), h.len(), j.as_ptr(), j.len(), p.r.as_ptr(), p.r.len(),out.as_mut_ptr(), n * n, work.as_mut_ptr(), n, &raw mut det) };
    out_of(code, &det, &cflat(&out))
}
type EffFn<T> = unsafe extern "C" fn(usize, *const Cx<T>, usize, *const Cx<T>, usize, *const T, usize, *mut Cx<T>, usize, *mut Det) -> i32;
fn c_eff<T: Float>(f: EffFn<T>, row: &Row<T>) -> Out {
    let p = parts(row);
    let (h, j, n) = (cx(&p.h), cx(&p.j), p.d * p.d);
    let (mut out, mut det) = (cbuf::<T>(n), blank());
    // SAFETY: every pointer is live and valid for its length; the buffers are disjoint.
    let code = unsafe { f(p.d, h.as_ptr(), h.len(), j.as_ptr(), j.len(), p.r.as_ptr(), p.r.len(),out.as_mut_ptr(), n, &raw mut det) };
    out_of(code, &det, &cflat(&out))
}
type EvoFn<T> = unsafe extern "C" fn(usize, *const Cx<T>, usize, *const Cx<T>, usize, *const T, usize, *const Cx<T>, usize, T, *mut Cx<T>, usize, *mut Cx<T>, usize, *mut Det) -> i32;
fn c_evolve<T: Float>(f: EvoFn<T>, row: &Row<T>) -> Out {
    let p = parts(row);
    let (h, j, n) = (cx(&p.h), cx(&p.j), p.d * p.d);
    let (rho, t) = evo_args(&p);
    let rho = cx(&rho);
    let (mut out, mut work, mut det) = (cbuf::<T>(n), cbuf::<T>(4 * n * n), blank());
    // SAFETY: every pointer is live and valid for its length; the buffers are disjoint.
    let code = unsafe { f(p.d, h.as_ptr(), h.len(), j.as_ptr(), j.len(), p.r.as_ptr(), p.r.len(),rho.as_ptr(), rho.len(), t, out.as_mut_ptr(), n, work.as_mut_ptr(), 4 * n * n, &raw mut det) };
    out_of(code, &det, &cflat(&out))
}
type CorrFn<T> = unsafe extern "C" fn(usize, *const Cx<T>, usize, *const Cx<T>, usize, *const T, usize, *const Cx<T>, usize, *const Cx<T>, usize, *const Cx<T>, usize, T, *mut Cx<T>, usize, *mut Cx<T>, *mut Det) -> i32;
fn c_corr<T: Float>(f: CorrFn<T>, row: &Row<T>) -> Out {
    let p = parts(row);
    let (h, j) = (cx(&p.h), cx(&p.j));
    let (a, b, rho, tau) = corr_args(&p);
    let (a, b, rho) = (cx(&a), cx(&b), cx(&rho));
    let (mut out, mut work, mut det) = (cbuf::<T>(1), cbuf::<T>(row.ints[5]), blank());
    // SAFETY: every pointer is live and valid for its length; the buffers are disjoint.
    let code = unsafe { f(p.d, h.as_ptr(), h.len(), j.as_ptr(), j.len(), p.r.as_ptr(), p.r.len(),a.as_ptr(), a.len(), b.as_ptr(), b.len(), rho.as_ptr(), rho.len(), tau, work.as_mut_ptr(), work.len(), out.as_mut_ptr(), &raw mut det) };
    out_of(code, &det, &cflat(&out))
}
type TraceFn<T> = unsafe extern "C" fn(usize, *const Cx<T>, usize, *mut Cx<T>, *mut Det) -> i32;
fn c_trace<T: Float>(f: TraceFn<T>, row: &Row<T>) -> Out {
    let a = cx(&cm(&row.args));
    let (mut out, mut det) = (cbuf::<T>(1), blank());
    // SAFETY: every pointer is live and valid for its length.
    let code = unsafe { f(row.ints[0], a.as_ptr(), a.len(), out.as_mut_ptr(), &raw mut det) };
    out_of(code, &det, &cflat(&out))
}
type PurityFn<T> = unsafe extern "C" fn(usize, *const Cx<T>, usize, *mut T, *mut Det) -> i32;
fn c_purity<T: Float>(f: PurityFn<T>, row: &Row<T>) -> Out {
    let a = cx(&cm(&row.args));
    let (mut out, mut det) = ([sent::<T>()], blank());
    // SAFETY: every pointer is live and valid for its length.
    let code = unsafe { f(row.ints[0], a.as_ptr(), a.len(), out.as_mut_ptr(), &raw mut det) };
    out_of(code, &det, &out)
}
type ExpectFn<T> = unsafe extern "C" fn(usize, *const Cx<T>, usize, *const Cx<T>, usize, *mut Cx<T>, *mut Det) -> i32;
fn c_expect<T: Float>(f: ExpectFn<T>, row: &Row<T>) -> Out {
    let (op, rho) = cut(&row.args, 2 * row.ints[0] * row.ints[0]);
    let (op, rho) = (cx(&cm(op)), cx(&cm(rho)));
    let (mut out, mut det) = (cbuf::<T>(1), blank());
    // SAFETY: every pointer is live and valid for its length; the buffers are disjoint.
    let code = unsafe { f(row.ints[0], op.as_ptr(), op.len(), rho.as_ptr(), rho.len(), out.as_mut_ptr(), &raw mut det) };
    out_of(code, &det, &cflat(&out))
}
type OpCFn<T> = unsafe extern "C" fn(usize, *mut Cx<T>, usize, *mut Det) -> i32;
fn c_op<T: Float>(f: OpCFn<T>, row: &Row<T>) -> Out {
    let n = op_len(row);
    let (mut out, mut det) = (cbuf::<T>(n), blank());
    // SAFETY: the output is live and valid for n entries.
    let code = unsafe { f(row.ints[0], out.as_mut_ptr(), n, &raw mut det) };
    out_of(code, &det, &cflat(&out))
}
type ThermalFn<T> = unsafe extern "C" fn(usize, T, *mut Cx<T>, usize, *mut Det) -> i32;
fn c_thermal<T: Float>(f: ThermalFn<T>, row: &Row<T>) -> Out {
    let n = op_len(row);
    let (mut out, mut det) = (cbuf::<T>(n), blank());
    // SAFETY: the output is live and valid for n entries.
    let code = unsafe { f(row.ints[0], row.args.first().copied().unwrap_or(T::ZERO), out.as_mut_ptr(), n, &raw mut det) };
    out_of(code, &det, &cflat(&out))
}

fn rows<T: Float>(text: &str) -> Vec<(String, Row<T>)> {
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    let cols: Vec<&str> = lines.next().unwrap().split('\t').collect();
    let at = |n: &str| cols.iter().position(|c| *c == n).unwrap();
    let (f, i, a) = (at("function"), at("ints"), at("args"));
    fn list(s: &str) -> Vec<&str> {
        if s == "-" { vec![] } else { s.split(';').collect() }
    }
    lines
        .map(|l| {
            let v: Vec<&str> = l.split('\t').collect();
            let ints = list(v[i]).iter().map(|x| x.parse().unwrap()).collect();
            let args = list(v[a]).iter().map(|x| T::from_f64(x.parse().unwrap())).collect();
            (v[f].to_string(), Row { ints, args })
        })
        .collect()
}

/// The difference between the core and the C result of one row, if any.
fn check<T: Float>(e: &Entry<T>, row: &Row<T>) -> Option<String> {
    let c = (e.c)(row);
    let bits = |v: &[T]| v.iter().map(|x| x.to_f64().to_bits()).collect::<Vec<u64>>();
    let fail = |s: String| Some(format!("{}: {s}", e.name));
    match (e.core)(row) {
        Ok(v) if c.code != 0 => fail(format!("code {} but the core gave a value ({} values)", c.code, v.len())),
        Ok(v) if bits(&v) != c.bits => fail(format!("bits differ: core {:?}, C {:?}", bits(&v), c.bits)),
        Ok(_) => None,
        Err(Error::InvalidInput { name, .. }) => {
            let Some(pos) = e.order.split(' ').position(|p| p == name) else {
                return fail(format!("core error name {name} is not in the code table"));
            };
            let want = i32::try_from((pos + 1) * 256 + 1).unwrap();
            let sentinel = vec![sent::<T>().to_f64().to_bits(); c.bits.len()];
            if c.code != want {
                fail(format!("code {} want {want} for {name}", c.code))
            } else if c.field != name {
                fail(format!("detail field {:?} want {name}", c.field))
            } else if c.bits != sentinel {
                fail(format!("an output was written on error {name}"))
            } else {
                None
            }
        }
        Err(Error::NoValue { .. }) if c.code == 2 => None,
        Err(err) => fail(format!("core {err:?}, C code {}", c.code)),
    }
}

/// Replays all rows of the groups; returns the failures and prints the counts.
fn replay<T: Float>(table: &[Entry<T>], texts: &[&str]) -> Vec<String> {
    let (mut failures, mut used, mut skipped) = (vec![], 0, 0);
    for text in texts {
        for (n, (name, row)) in rows::<T>(text).iter().enumerate() {
            match table.iter().find(|e| e.name == name) {
                Some(e) => {
                    used += 1;
                    failures.extend(check(e, row).map(|s| format!("row {n} {s}")));
                }
                None => skipped += 1,
            }
        }
    }
    println!("replay: {used} rows checked, {skipped} skipped, {} failed", failures.len());
    failures
}
fn finish(failures: &[String]) {
    assert!(failures.is_empty(), "{} failed rows:\n{}", failures.len(), failures.iter().take(20).cloned().collect::<Vec<_>>().join("\n"));
}

#[test]
fn replay_f64() {
    finish(&replay(&table64(), &[VALUES[0], CORRELATION[0], SPIN[0]]));
}
#[test]
fn replay_f32() {
    finish(&replay(&table32(), &[VALUES[1], CORRELATION[1], SPIN[1]]));
}
#[test]
fn wrong_core_binding_is_named() {
    let mut table = table64();
    let destroy_c = table.iter().find(|e| e.name == "destroy").unwrap().c;
    table.iter_mut().find(|e| e.name == "create").unwrap().c = destroy_c;
    let failures = replay(&table, &[VALUES[0]]);
    assert!(!failures.is_empty() && failures.iter().all(|f| f.contains("create")), "{failures:?}");
}
#[test]
fn threads_repeat_the_serial_run() {
    let table = table64();
    let names = ["lindblad_rhs", "trace_of", "create", "evolve_exact"];
    let calls: Vec<(usize, Row<f64>)> = rows::<f64>(VALUES[0])
        .into_iter()
        .filter_map(|(n, r)| names.iter().position(|x| *x == n).and_then(|k| table.iter().position(|e| e.name == names[k])).map(|k| (k, r)))
        .collect();
    assert!(calls.len() >= 20);
    let serial: Vec<Out> = calls.iter().map(|(k, r)| (table[*k].c)(r)).collect();
    assert!(serial.iter().any(|o| o.code == 0) && serial.iter().any(|o| o.code != 0));
    std::thread::scope(|s| {
        let handles: Vec<_> = (0..4)
            .map(|t| {
                let (table, calls, serial) = (&table, &calls, &serial);
                s.spawn(move || {
                    let mut bad = 0;
                    for _ in 0..3 {
                        for step in 0..calls.len() {
                            let i = (step + t * calls.len() / 4) % calls.len();
                            bad += usize::from((table[calls[i].0].c)(&calls[i].1) != serial[i]);
                        }
                    }
                    bad
                })
            })
            .collect();
        for h in handles {
            assert_eq!(h.join().unwrap(), 0);
        }
    });
}
