//! Fixture rows replayed through the exported C functions, compared with the core bits and errors, and a thread test.
#![cfg(test)]
#[rustfmt::skip]
mod replay {
use ricemath_lindblad::observe::{hermitian_eigensystem, hermitian_eigenvalues, state_fidelity, trace_distance, von_neumann_entropy};
use ricemath_lindblad::operators::{self, coherent_ket, create, destroy, number_operator, thermal_state};
use ricemath_lindblad::{apply_jump, complex_expm, evolve_adaptive, hermiticity_defect, jump_probabilities, normalize_ket};
use ricemath_lindblad::{qubit, rk4, steady, trajectory};
use ricemath_lindblad::propagate::{self, evolve_exact, two_time_correlation};
use ricemath_lindblad::{Complex, Error, Float, Model};
use ricemath_lindblad::{effective_hamiltonian, expectation, lindblad_rhs, liouvillian, purity_of, trace_of};
use ricemath_lindblad_capi::*;
type Cx<T> = RmLindbladComplex<T>;
type Det = RmLindbladErrorDetail;
const VALUES: [&str; 2] = [include_str!("../../tests/fixtures/values.tsv"), include_str!("../../tests/fixtures/values_f32.tsv")];
const CORRELATION: [&str; 2] = [include_str!("../../tests/data/correlation.tsv"), include_str!("../../tests/data/correlation_f32.tsv")];
const ENTROPY: [&str; 2] = [include_str!("../../tests/data/entropy.tsv"), include_str!("../../tests/data/entropy_f32.tsv")];
const FIDELITY: [&str; 2] = [include_str!("../../tests/data/fidelity.tsv"), include_str!("../../tests/data/fidelity_f32.tsv")];
const DRIVEN: [&str; 2] = [include_str!("../../tests/data/driven.tsv"), include_str!("../../tests/data/driven_f32.tsv")];
const QUBIT: [&str; 2] = [include_str!("../../tests/data/qubit_thermal.tsv"), include_str!("../../tests/data/qubit_thermal_f32.tsv")];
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
    "complex_expm" "n a a_len t out out_len work work_len" core_expm c_expm rm_lindblad_complex_expm rm_lindblad_complex_expm_f32;
    "evolve_adaptive" "d h h_len jumps jumps_len rates rates_len rho0 rho0_len t tol out out_len work work_len steps" core_adaptive c_adaptive rm_lindblad_evolve_adaptive rm_lindblad_evolve_adaptive_f32;
    "normalize_ket" "d psi psi_len out out_len norm" core_normalize c_normalize rm_lindblad_normalize_ket rm_lindblad_normalize_ket_f32;
    "jump_probabilities" "d h h_len jumps jumps_len rates rates_len psi psi_len out out_len total" core_jprob c_jprob rm_lindblad_jump_probabilities rm_lindblad_jump_probabilities_f32;
    "apply_jump" "d h h_len jumps jumps_len rates rates_len which psi psi_len out out_len" core_apply c_apply rm_lindblad_apply_jump rm_lindblad_apply_jump_f32;
    "hermiticity_defect" "d a a_len out" core_defect c_defect rm_lindblad_hermiticity_defect rm_lindblad_hermiticity_defect_f32;
    "hermitian_eigenvalues" "d a a_len out out_len work work_len" core_eigvals c_eigvals rm_lindblad_hermitian_eigenvalues rm_lindblad_hermitian_eigenvalues_f32;
    "von_neumann_entropy" "d rho rho_len work work_len out" core_entropy c_entropy rm_lindblad_von_neumann_entropy rm_lindblad_von_neumann_entropy_f32;
    "trace_distance" "d rho rho_len sigma sigma_len work work_len out" core_tdist c_tdist rm_lindblad_trace_distance rm_lindblad_trace_distance_f32;
    "hermitian_eigensystem" "d a a_len work work_len values values_len vectors vectors_len" core_eigsys c_eigsys rm_lindblad_hermitian_eigensystem rm_lindblad_hermitian_eigensystem_f32;
    "state_fidelity" "d rho rho_len sigma sigma_len work work_len out" core_fid c_fid rm_lindblad_state_fidelity rm_lindblad_state_fidelity_f32;
    "coherent_ket" "d alpha out out_len" core_coherent c_coherent rm_lindblad_coherent_ket rm_lindblad_coherent_ket_f32;
    "propagator" "d h h_len jumps jumps_len rates rates_len t out out_len work work_len" core_propagator c_propagator rm_lindblad_propagator rm_lindblad_propagator_f32;
    "correlation_series" "d h h_len jumps jumps_len rates rates_len a a_len b b_len rho rho_len dtau out out_len work work_len" core_series c_series rm_lindblad_correlation_series rm_lindblad_correlation_series_f32;
    "evolve_rk4" "d h h_len jumps jumps_len rates rates_len rho0 rho0_len t steps out out_len work work_len" core_rk4 c_rk4 rm_lindblad_evolve_rk4 rm_lindblad_evolve_rk4_f32;
    "evolve_rk4_driven" "d h h_len jumps jumps_len rates rates_len h1 h1_len omega rho0 rho0_len t steps out out_len work work_len" core_driven c_driven rm_lindblad_evolve_rk4_driven rm_lindblad_evolve_rk4_driven_f32;
    "steady_state" "d h h_len jumps jumps_len rates rates_len out out_len work work_len" core_steady c_steady rm_lindblad_steady_state rm_lindblad_steady_state_f32;
    "no_jump_evolve" "d h h_len jumps jumps_len rates rates_len psi psi_len t out out_len work work_len survival" core_nojump c_nojump rm_lindblad_no_jump_evolve rm_lindblad_no_jump_evolve_f32;
    "jump_trajectory" "d h h_len jumps jumps_len rates rates_len psi0 psi0_len t uniforms uniforms_len out out_len work work_len count" core_trajectory c_trajectory rm_lindblad_jump_trajectory rm_lindblad_jump_trajectory_f32;
    "qubit_relaxation" "gamma1 gamma_phi omega rho0 rho0_len t out out_len" core_qrelax c_qrelax rm_lindblad_qubit_relaxation rm_lindblad_qubit_relaxation_f32;
    "driven_qubit_steady_state" "omega_rabi detuning gamma1 gamma_phi out out_len" core_qdriven c_qdriven rm_lindblad_driven_qubit_steady_state rm_lindblad_driven_qubit_steady_state_f32;
    "qubit_thermal_relaxation" "gamma1 nbar gamma_phi omega rho0 rho0_len t out out_len" core_qthermal c_qthermal rm_lindblad_qubit_thermal_relaxation rm_lindblad_qubit_thermal_relaxation_f32;
    "bloch_vector" "rho rho_len out out_len" core_bvec c_bvec rm_lindblad_bloch_vector rm_lindblad_bloch_vector_f32;
    "bloch_state" "x y z out out_len" core_bstate c_bstate rm_lindblad_bloch_state rm_lindblad_bloch_state_f32;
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
type CorrArgs<T> = (Vec<Complex<T>>, Vec<Complex<T>>, Vec<Complex<T>>, T);
fn corr_args<T: Float>(p: &Parts<T>) -> CorrArgs<T> {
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
/// A usize count as bits: the sentinel stays the sentinel of a real so an unwritten count reads as untouched.
const NSENT: usize = 1_234_567;
fn nb(n: usize) -> u64 {
    if n == NSENT { (-1234.5f64).to_bits() } else { f64::from(u32::try_from(n).unwrap()).to_bits() }
}
fn nt<T: Float>(n: usize) -> T {
    T::from_f64(f64::from(u32::try_from(n).unwrap()))
}
fn ia<T>(row: &Row<T>, i: usize, default: usize) -> usize {
    row.ints.get(i).copied().unwrap_or(default)
}
fn core_expm<T: Float>(row: &Row<T>) -> Result<Vec<T>, Error> {
    let n = row.ints[0];
    let (a, t) = cut(&row.args, 2 * n * n);
    let (mut out, mut work) = (cs(n * n), cs(2 * n * n));
    complex_expm(n, &cm(a), t.first().copied().unwrap_or(T::ZERO), &mut out, &mut work)?;
    Ok(flat(&out))
}
fn core_adaptive<T: Float>(row: &Row<T>) -> Result<Vec<T>, Error> {
    let p = parts(row);
    let (m, dd) = (model(&p)?, p.d * p.d);
    let (rho, tt) = cut(&p.rest, 2 * dd);
    let (mut out, mut work) = (cs(dd), cs(12 * dd));
    let n = evolve_adaptive(&m, &cm(rho), tt.first().copied().unwrap_or(T::ZERO), tt.get(1).copied().unwrap_or(T::ZERO), &mut out, &mut work)?;
    Ok([flat(&out), vec![nt(n)]].concat())
}
fn core_normalize<T: Float>(row: &Row<T>) -> Result<Vec<T>, Error> {
    let d = row.ints[0];
    let mut out = cs(d);
    let n = normalize_ket(d, &cm(&row.args), &mut out)?;
    Ok([flat(&out), vec![n]].concat())
}
fn core_jprob<T: Float>(row: &Row<T>) -> Result<Vec<T>, Error> {
    let p = parts(row);
    let m = model(&p)?;
    let mut out = vec![sent::<T>(); p.r.len()];
    let s = jump_probabilities(&m, &cm(&p.rest), &mut out)?;
    Ok([out, vec![s]].concat())
}
fn core_apply<T: Float>(row: &Row<T>) -> Result<Vec<T>, Error> {
    let p = parts(row);
    let m = model(&p)?;
    let mut out = cs(p.d);
    apply_jump(&m, ia(row, 4, 0), &cm(&p.rest), &mut out)?;
    Ok(flat(&out))
}
fn core_defect<T: Float>(row: &Row<T>) -> Result<Vec<T>, Error> {
    hermiticity_defect(row.ints[0], &cm(&row.args)).map(|v| vec![v])
}
fn core_eigvals<T: Float>(row: &Row<T>) -> Result<Vec<T>, Error> {
    let (mut out, mut work) = (vec![sent::<T>(); ia(row, 3, 0)], cs(ia(row, 4, 0)));
    hermitian_eigenvalues(row.ints[0], &cm(&row.args), &mut out, &mut work)?;
    Ok(out)
}
fn core_entropy<T: Float>(row: &Row<T>) -> Result<Vec<T>, Error> {
    let mut work = cs(ia(row, 4, 0));
    von_neumann_entropy(row.ints[0], &cm(&row.args), &mut work).map(|v| vec![v])
}
fn pair_args<T: Float>(row: &Row<T>) -> (Vec<Complex<T>>, Vec<Complex<T>>) {
    let (r, s) = cut(&row.args, 2 * ia(row, 1, 0));
    (cm(r), cm(s))
}
fn core_tdist<T: Float>(row: &Row<T>) -> Result<Vec<T>, Error> {
    let (r, s) = pair_args(row);
    let mut work = cs(ia(row, 4, 0));
    trace_distance(row.ints[0], &r, &s, &mut work).map(|v| vec![v])
}
fn core_fid<T: Float>(row: &Row<T>) -> Result<Vec<T>, Error> {
    let (r, s) = pair_args(row);
    let mut work = cs(ia(row, 5, 0));
    state_fidelity(row.ints[0], &r, &s, &mut work).map(|v| vec![v])
}
fn core_eigsys<T: Float>(row: &Row<T>) -> Result<Vec<T>, Error> {
    let (mut values, mut vectors, mut work) = (vec![sent::<T>(); ia(row, 3, 0)], cs(ia(row, 4, 0)), cs(ia(row, 5, 0)));
    hermitian_eigensystem(row.ints[0], &cm(&row.args), &mut values, &mut vectors, &mut work)?;
    Ok([values, flat(&vectors)].concat())
}
fn core_coherent<T: Float>(row: &Row<T>) -> Result<Vec<T>, Error> {
    let d = row.ints[0];
    let mut out = cs(d);
    coherent_ket(d, Complex::new(row.args[0], row.args[1]), &mut out)?;
    Ok(flat(&out))
}
fn core_propagator<T: Float>(row: &Row<T>) -> Result<Vec<T>, Error> {
    let p = parts(row);
    let (m, dd) = (model(&p)?, p.d * p.d);
    let (mut out, mut work) = (cs(dd * dd), cs(4 * dd * dd + 2 * dd));
    propagate::propagator(&m, p.rest.first().copied().unwrap_or(T::ZERO), &mut out, &mut work)?;
    Ok(flat(&out))
}
fn core_series<T: Float>(row: &Row<T>) -> Result<Vec<T>, Error> {
    let p = parts(row);
    let m = model(&p)?;
    let (a, b, rho, tau) = corr_args(&p);
    let (mut out, mut work) = (cs(ia(row, 4, 0)), cs(ia(row, 5, 0)));
    propagate::correlation_series(&m, &a, &b, &rho, tau, &mut out, &mut work)?;
    Ok(flat(&out))
}
fn core_rk4<T: Float>(row: &Row<T>) -> Result<Vec<T>, Error> {
    let p = parts(row);
    let (m, dd) = (model(&p)?, p.d * p.d);
    let (rho, t) = evo_args(&p);
    let (mut out, mut work) = (cs(dd), cs(5 * dd));
    rk4::evolve_rk4(&m, &rho, t, ia(row, 4, 0), &mut out, &mut work)?;
    Ok(flat(&out))
}
/// The driven row: `ints = [d, hn, jn, rn, steps, h1 len, rho len, out len, work len]`; args after the model: h1, omega, rho, t.
type Driven<T> = (Vec<Complex<T>>, T, Vec<Complex<T>>, T);
fn driven_args<T: Float>(row: &Row<T>, p: &Parts<T>) -> Driven<T> {
    let (h1, rest) = cut(&p.rest, 2 * ia(row, 5, 0));
    let (omega, rest) = cut(rest, 1);
    let (rho, t) = cut(rest, 2 * ia(row, 6, 0));
    (cm(h1), omega.first().copied().unwrap_or(T::ZERO), cm(rho), t.first().copied().unwrap_or(T::ZERO))
}
fn core_driven<T: Float>(row: &Row<T>) -> Result<Vec<T>, Error> {
    let p = parts(row);
    let m = model(&p)?;
    let (h1, omega, rho, t) = driven_args(row, &p);
    let (mut out, mut work) = (cs(ia(row, 7, 0)), cs(ia(row, 8, 0)));
    rk4::evolve_rk4_driven(&m, &h1, omega, &rho, t, ia(row, 4, 0), &mut out, &mut work)?;
    Ok(flat(&out))
}
fn core_steady<T: Float>(row: &Row<T>) -> Result<Vec<T>, Error> {
    let p = parts(row);
    let (m, dd) = (model(&p)?, p.d * p.d);
    let (mut out, mut work) = (cs(dd), cs(dd * dd + dd));
    steady::steady_state(&m, &mut out, &mut work)?;
    Ok(flat(&out))
}
fn psi_t<T: Float>(p: &Parts<T>) -> (Vec<Complex<T>>, T, Vec<T>) {
    let (psi, rest) = cut(&p.rest, 2 * p.d);
    (cm(psi), rest.first().copied().unwrap_or(T::ZERO), rest.iter().skip(1).copied().collect())
}
fn core_nojump<T: Float>(row: &Row<T>) -> Result<Vec<T>, Error> {
    let p = parts(row);
    let (m, dd) = (model(&p)?, p.d * p.d);
    let (psi, t, _) = psi_t(&p);
    let (mut out, mut work) = (cs(p.d), cs(5 * dd));
    let s = trajectory::no_jump_evolve(&m, &psi, t, &mut out, &mut work)?;
    Ok([flat(&out), vec![s]].concat())
}
fn core_trajectory<T: Float>(row: &Row<T>) -> Result<Vec<T>, Error> {
    let p = parts(row);
    let (m, dd) = (model(&p)?, p.d * p.d);
    let (psi, t, u) = psi_t(&p);
    let (mut out, mut work) = (cs(p.d), cs(5 * dd));
    let n = trajectory::jump_trajectory(&m, &psi, t, &u, &mut out, &mut work)?;
    Ok([flat(&out), vec![nt(n)]].concat())
}
fn core_qrelax<T: Float>(row: &Row<T>) -> Result<Vec<T>, Error> {
    let a = &row.args;
    let mut out = cs(4);
    qubit::qubit_relaxation(a[0], a[1], a[2], &cm(&a[3..11]), a[11], &mut out)?;
    Ok(flat(&out))
}
fn core_qdriven<T: Float>(row: &Row<T>) -> Result<Vec<T>, Error> {
    let a = &row.args;
    let mut out = cs(4);
    qubit::driven_qubit_steady_state(a[0], a[1], a[2], a[3], &mut out)?;
    Ok(flat(&out))
}
fn core_qthermal<T: Float>(row: &Row<T>) -> Result<Vec<T>, Error> {
    let a = &row.args;
    let mut out = cs(ia(row, 1, 4));
    qubit::qubit_thermal_relaxation(a[0], a[1], a[2], a[3], &cm(&a[4..12]), a[12], &mut out)?;
    Ok(flat(&out))
}
fn core_bvec<T: Float>(row: &Row<T>) -> Result<Vec<T>, Error> {
    let mut out = vec![sent::<T>(); ia(row, 1, 3)];
    qubit::bloch_vector(&cm(&row.args), &mut out)?;
    Ok(out)
}
fn core_bstate<T: Float>(row: &Row<T>) -> Result<Vec<T>, Error> {
    let mut out = cs(ia(row, 1, 4));
    qubit::bloch_state(row.args[0], row.args[1], row.args[2], &mut out)?;
    Ok(flat(&out))
}
/// The model arguments of a C call: h, jumps and rates.
struct Mc<T> {
    d: usize,
    h: Vec<Cx<T>>,
    j: Vec<Cx<T>>,
    r: Vec<T>,
}
fn mc<T: Float>(p: &Parts<T>) -> Mc<T> {
    Mc { d: p.d, h: cx(&p.h), j: cx(&p.j), r: p.r.clone() }
}
type ExpmFn<T> = unsafe extern "C" fn(usize, *const Cx<T>, usize, T, *mut Cx<T>, usize, *mut Cx<T>, usize, *mut Det) -> i32;
fn c_expm<T: Float>(f: ExpmFn<T>, row: &Row<T>) -> Out {
    let n = row.ints[0];
    let (a, t) = cut(&row.args, 2 * n * n);
    let a = cx(&cm(a));
    let (mut out, mut work, mut det) = (cbuf::<T>(n * n), cbuf::<T>(2 * n * n), blank());
    // SAFETY: every pointer is live and valid for its length; the buffers are disjoint.
    let code = unsafe { f(n, a.as_ptr(), a.len(), t.first().copied().unwrap_or(T::ZERO), out.as_mut_ptr(), out.len(), work.as_mut_ptr(), work.len(), &raw mut det) };
    out_of(code, &det, &cflat(&out))
}
type AdaptFn<T> = unsafe extern "C" fn(usize, *const Cx<T>, usize, *const Cx<T>, usize, *const T, usize, *const Cx<T>, usize, T, T, *mut Cx<T>, usize, *mut Cx<T>, usize, *mut usize, *mut Det) -> i32;
fn c_adaptive<T: Float>(f: AdaptFn<T>, row: &Row<T>) -> Out {
    let p = parts(row);
    let (m, dd) = (mc(&p), p.d * p.d);
    let (rho, tt) = cut(&p.rest, 2 * dd);
    let rho = cx(&cm(rho));
    let (mut out, mut work, mut det, mut steps) = (cbuf::<T>(dd), cbuf::<T>(12 * dd), blank(), NSENT);
    // SAFETY: every pointer is live and valid for its length; the buffers are disjoint.
    let code = unsafe { f(m.d, m.h.as_ptr(), m.h.len(), m.j.as_ptr(), m.j.len(), m.r.as_ptr(), m.r.len(), rho.as_ptr(), rho.len(), tt.first().copied().unwrap_or(T::ZERO), tt.get(1).copied().unwrap_or(T::ZERO), out.as_mut_ptr(), dd, work.as_mut_ptr(), 12 * dd, &raw mut steps, &raw mut det) };
    let mut o = out_of(code, &det, &cflat(&out));
    o.bits.push(nb(steps));
    o
}
type NormFn<T> = unsafe extern "C" fn(usize, *const Cx<T>, usize, *mut Cx<T>, usize, *mut T, *mut Det) -> i32;
fn c_normalize<T: Float>(f: NormFn<T>, row: &Row<T>) -> Out {
    let d = row.ints[0];
    let psi = cx(&cm(&row.args));
    let (mut out, mut norm, mut det) = (cbuf::<T>(d), sent::<T>(), blank());
    // SAFETY: every pointer is live and valid for its length; the buffers are disjoint.
    let code = unsafe { f(d, psi.as_ptr(), psi.len(), out.as_mut_ptr(), d, &raw mut norm, &raw mut det) };
    out_of(code, &det, &[cflat(&out), vec![norm]].concat())
}
type JProbFn<T> = unsafe extern "C" fn(usize, *const Cx<T>, usize, *const Cx<T>, usize, *const T, usize, *const Cx<T>, usize, *mut T, usize, *mut T, *mut Det) -> i32;
fn c_jprob<T: Float>(f: JProbFn<T>, row: &Row<T>) -> Out {
    let p = parts(row);
    let m = mc(&p);
    let psi = cx(&cm(&p.rest));
    let (mut out, mut total, mut det) = (vec![sent::<T>(); p.r.len()], sent::<T>(), blank());
    // SAFETY: every pointer is live and valid for its length; the buffers are disjoint.
    let code = unsafe { f(m.d, m.h.as_ptr(), m.h.len(), m.j.as_ptr(), m.j.len(), m.r.as_ptr(), m.r.len(), psi.as_ptr(), psi.len(), out.as_mut_ptr(), out.len(), &raw mut total, &raw mut det) };
    out_of(code, &det, &[out, vec![total]].concat())
}
type ApplyFn<T> = unsafe extern "C" fn(usize, *const Cx<T>, usize, *const Cx<T>, usize, *const T, usize, usize, *const Cx<T>, usize, *mut Cx<T>, usize, *mut Det) -> i32;
fn c_apply<T: Float>(f: ApplyFn<T>, row: &Row<T>) -> Out {
    let p = parts(row);
    let m = mc(&p);
    let psi = cx(&cm(&p.rest));
    let (mut out, mut det) = (cbuf::<T>(p.d), blank());
    // SAFETY: every pointer is live and valid for its length; the buffers are disjoint.
    let code = unsafe { f(m.d, m.h.as_ptr(), m.h.len(), m.j.as_ptr(), m.j.len(), m.r.as_ptr(), m.r.len(), ia(row, 4, 0), psi.as_ptr(), psi.len(), out.as_mut_ptr(), out.len(), &raw mut det) };
    out_of(code, &det, &cflat(&out))
}
type DefectFn<T> = unsafe extern "C" fn(usize, *const Cx<T>, usize, *mut T, *mut Det) -> i32;
fn c_defect<T: Float>(f: DefectFn<T>, row: &Row<T>) -> Out {
    let a = cx(&cm(&row.args));
    let (mut out, mut det) = ([sent::<T>()], blank());
    // SAFETY: every pointer is live and valid for its length.
    let code = unsafe { f(row.ints[0], a.as_ptr(), a.len(), out.as_mut_ptr(), &raw mut det) };
    out_of(code, &det, &out)
}
type EigvalFn<T> = unsafe extern "C" fn(usize, *const Cx<T>, usize, *mut T, usize, *mut Cx<T>, usize, *mut Det) -> i32;
fn c_eigvals<T: Float>(f: EigvalFn<T>, row: &Row<T>) -> Out {
    let a = cx(&cm(&row.args));
    let (mut out, mut work, mut det) = (vec![sent::<T>(); ia(row, 3, 0)], cbuf::<T>(ia(row, 4, 0)), blank());
    // SAFETY: every pointer is live and valid for its length; the buffers are disjoint.
    let code = unsafe { f(row.ints[0], a.as_ptr(), a.len(), out.as_mut_ptr(), out.len(), work.as_mut_ptr(), work.len(), &raw mut det) };
    out_of(code, &det, &out)
}
type EntropyFn<T> = unsafe extern "C" fn(usize, *const Cx<T>, usize, *mut Cx<T>, usize, *mut T, *mut Det) -> i32;
fn c_entropy<T: Float>(f: EntropyFn<T>, row: &Row<T>) -> Out {
    let a = cx(&cm(&row.args));
    let (mut out, mut work, mut det) = ([sent::<T>()], cbuf::<T>(ia(row, 4, 0)), blank());
    // SAFETY: every pointer is live and valid for its length; the buffers are disjoint.
    let code = unsafe { f(row.ints[0], a.as_ptr(), a.len(), work.as_mut_ptr(), work.len(), out.as_mut_ptr(), &raw mut det) };
    out_of(code, &det, &out)
}
type PairFn<T> = unsafe extern "C" fn(usize, *const Cx<T>, usize, *const Cx<T>, usize, *mut Cx<T>, usize, *mut T, *mut Det) -> i32;
/// Trace distance and fidelity: the work length is ints[work].
fn c_pair<T: Float>(f: PairFn<T>, row: &Row<T>, work: usize) -> Out {
    let (r, s) = pair_args(row);
    let (r, s) = (cx(&r), cx(&s));
    let (mut out, mut w, mut det) = ([sent::<T>()], cbuf::<T>(ia(row, work, 0)), blank());
    // SAFETY: every pointer is live and valid for its length; the buffers are disjoint.
    let code = unsafe { f(row.ints[0], r.as_ptr(), r.len(), s.as_ptr(), s.len(), w.as_mut_ptr(), w.len(), out.as_mut_ptr(), &raw mut det) };
    out_of(code, &det, &out)
}
fn c_tdist<T: Float>(f: PairFn<T>, row: &Row<T>) -> Out {
    c_pair(f, row, 4)
}
fn c_fid<T: Float>(f: PairFn<T>, row: &Row<T>) -> Out {
    c_pair(f, row, 5)
}
type EigsysFn<T> = unsafe extern "C" fn(usize, *const Cx<T>, usize, *mut Cx<T>, usize, *mut T, usize, *mut Cx<T>, usize, *mut Det) -> i32;
fn c_eigsys<T: Float>(f: EigsysFn<T>, row: &Row<T>) -> Out {
    let a = cx(&cm(&row.args));
    let (mut values, mut vectors, mut work, mut det) = (vec![sent::<T>(); ia(row, 3, 0)], cbuf::<T>(ia(row, 4, 0)), cbuf::<T>(ia(row, 5, 0)), blank());
    // SAFETY: every pointer is live and valid for its length; the buffers are disjoint.
    let code = unsafe { f(row.ints[0], a.as_ptr(), a.len(), work.as_mut_ptr(), work.len(), values.as_mut_ptr(), values.len(), vectors.as_mut_ptr(), vectors.len(), &raw mut det) };
    out_of(code, &det, &[values, cflat(&vectors)].concat())
}
type CoherentFn<T> = unsafe extern "C" fn(usize, Cx<T>, *mut Cx<T>, usize, *mut Det) -> i32;
fn c_coherent<T: Float>(f: CoherentFn<T>, row: &Row<T>) -> Out {
    let d = row.ints[0];
    let (mut out, mut det) = (cbuf::<T>(d), blank());
    // SAFETY: the output is live and valid for d entries.
    let code = unsafe { f(d, Cx { re: row.args[0], im: row.args[1] }, out.as_mut_ptr(), d, &raw mut det) };
    out_of(code, &det, &cflat(&out))
}
type PropFn<T> = unsafe extern "C" fn(usize, *const Cx<T>, usize, *const Cx<T>, usize, *const T, usize, T, *mut Cx<T>, usize, *mut Cx<T>, usize, *mut Det) -> i32;
fn c_propagator<T: Float>(f: PropFn<T>, row: &Row<T>) -> Out {
    let p = parts(row);
    let (m, dd) = (mc(&p), p.d * p.d);
    let (mut out, mut work, mut det) = (cbuf::<T>(dd * dd), cbuf::<T>(4 * dd * dd + 2 * dd), blank());
    // SAFETY: every pointer is live and valid for its length; the buffers are disjoint.
    let code = unsafe { f(m.d, m.h.as_ptr(), m.h.len(), m.j.as_ptr(), m.j.len(), m.r.as_ptr(), m.r.len(), p.rest.first().copied().unwrap_or(T::ZERO), out.as_mut_ptr(), out.len(), work.as_mut_ptr(), work.len(), &raw mut det) };
    out_of(code, &det, &cflat(&out))
}
type SeriesFn<T> = unsafe extern "C" fn(usize, *const Cx<T>, usize, *const Cx<T>, usize, *const T, usize, *const Cx<T>, usize, *const Cx<T>, usize, *const Cx<T>, usize, T, *mut Cx<T>, usize, *mut Cx<T>, usize, *mut Det) -> i32;
fn c_series<T: Float>(f: SeriesFn<T>, row: &Row<T>) -> Out {
    let p = parts(row);
    let m = mc(&p);
    let (a, b, rho, tau) = corr_args(&p);
    let (a, b, rho) = (cx(&a), cx(&b), cx(&rho));
    let (mut out, mut work, mut det) = (cbuf::<T>(ia(row, 4, 0)), cbuf::<T>(ia(row, 5, 0)), blank());
    // SAFETY: every pointer is live and valid for its length; the buffers are disjoint.
    let code = unsafe { f(m.d, m.h.as_ptr(), m.h.len(), m.j.as_ptr(), m.j.len(), m.r.as_ptr(), m.r.len(), a.as_ptr(), a.len(), b.as_ptr(), b.len(), rho.as_ptr(), rho.len(), tau, out.as_mut_ptr(), out.len(), work.as_mut_ptr(), work.len(), &raw mut det) };
    out_of(code, &det, &cflat(&out))
}
type Rk4Fn<T> = unsafe extern "C" fn(usize, *const Cx<T>, usize, *const Cx<T>, usize, *const T, usize, *const Cx<T>, usize, T, usize, *mut Cx<T>, usize, *mut Cx<T>, usize, *mut Det) -> i32;
fn c_rk4<T: Float>(f: Rk4Fn<T>, row: &Row<T>) -> Out {
    let p = parts(row);
    let (m, dd) = (mc(&p), p.d * p.d);
    let (rho, t) = evo_args(&p);
    let rho = cx(&rho);
    let (mut out, mut work, mut det) = (cbuf::<T>(dd), cbuf::<T>(5 * dd), blank());
    // SAFETY: every pointer is live and valid for its length; the buffers are disjoint.
    let code = unsafe { f(m.d, m.h.as_ptr(), m.h.len(), m.j.as_ptr(), m.j.len(), m.r.as_ptr(), m.r.len(), rho.as_ptr(), rho.len(), t, ia(row, 4, 0), out.as_mut_ptr(), dd, work.as_mut_ptr(), 5 * dd, &raw mut det) };
    out_of(code, &det, &cflat(&out))
}
type DrivenFn<T> = unsafe extern "C" fn(usize, *const Cx<T>, usize, *const Cx<T>, usize, *const T, usize, *const Cx<T>, usize, T, *const Cx<T>, usize, T, usize, *mut Cx<T>, usize, *mut Cx<T>, usize, *mut Det) -> i32;
fn c_driven<T: Float>(f: DrivenFn<T>, row: &Row<T>) -> Out {
    let p = parts(row);
    let m = mc(&p);
    let (h1, omega, rho, t) = driven_args(row, &p);
    let (h1, rho) = (cx(&h1), cx(&rho));
    let (mut out, mut work, mut det) = (cbuf::<T>(ia(row, 7, 0)), cbuf::<T>(ia(row, 8, 0)), blank());
    // SAFETY: every pointer is live and valid for its length; the buffers are disjoint.
    let code = unsafe { f(m.d, m.h.as_ptr(), m.h.len(), m.j.as_ptr(), m.j.len(), m.r.as_ptr(), m.r.len(), h1.as_ptr(), h1.len(), omega, rho.as_ptr(), rho.len(), t, ia(row, 4, 0), out.as_mut_ptr(), out.len(), work.as_mut_ptr(), work.len(), &raw mut det) };
    out_of(code, &det, &cflat(&out))
}
type SteadyFn<T> = unsafe extern "C" fn(usize, *const Cx<T>, usize, *const Cx<T>, usize, *const T, usize, *mut Cx<T>, usize, *mut Cx<T>, usize, *mut Det) -> i32;
fn c_steady<T: Float>(f: SteadyFn<T>, row: &Row<T>) -> Out {
    let p = parts(row);
    let (m, dd) = (mc(&p), p.d * p.d);
    let (mut out, mut work, mut det) = (cbuf::<T>(dd), cbuf::<T>(dd * dd + dd), blank());
    // SAFETY: every pointer is live and valid for its length; the buffers are disjoint.
    let code = unsafe { f(m.d, m.h.as_ptr(), m.h.len(), m.j.as_ptr(), m.j.len(), m.r.as_ptr(), m.r.len(), out.as_mut_ptr(), dd, work.as_mut_ptr(), work.len(), &raw mut det) };
    out_of(code, &det, &cflat(&out))
}
type NoJumpFn<T> = unsafe extern "C" fn(usize, *const Cx<T>, usize, *const Cx<T>, usize, *const T, usize, *const Cx<T>, usize, T, *mut Cx<T>, usize, *mut Cx<T>, usize, *mut T, *mut Det) -> i32;
fn c_nojump<T: Float>(f: NoJumpFn<T>, row: &Row<T>) -> Out {
    let p = parts(row);
    let (m, dd) = (mc(&p), p.d * p.d);
    let (psi, t, _) = psi_t(&p);
    let psi = cx(&psi);
    let (mut out, mut work, mut s, mut det) = (cbuf::<T>(p.d), cbuf::<T>(5 * dd), sent::<T>(), blank());
    // SAFETY: every pointer is live and valid for its length; the buffers are disjoint.
    let code = unsafe { f(m.d, m.h.as_ptr(), m.h.len(), m.j.as_ptr(), m.j.len(), m.r.as_ptr(), m.r.len(), psi.as_ptr(), psi.len(), t, out.as_mut_ptr(), out.len(), work.as_mut_ptr(), work.len(), &raw mut s, &raw mut det) };
    out_of(code, &det, &[cflat(&out), vec![s]].concat())
}
type TrajFn<T> = unsafe extern "C" fn(usize, *const Cx<T>, usize, *const Cx<T>, usize, *const T, usize, *const Cx<T>, usize, T, *const T, usize, *mut Cx<T>, usize, *mut Cx<T>, usize, *mut usize, *mut Det) -> i32;
fn c_trajectory<T: Float>(f: TrajFn<T>, row: &Row<T>) -> Out {
    let p = parts(row);
    let (m, dd) = (mc(&p), p.d * p.d);
    let (psi, t, u) = psi_t(&p);
    let psi = cx(&psi);
    let (mut out, mut work, mut count, mut det) = (cbuf::<T>(p.d), cbuf::<T>(5 * dd), NSENT, blank());
    // SAFETY: every pointer is live and valid for its length; the buffers are disjoint.
    let code = unsafe { f(m.d, m.h.as_ptr(), m.h.len(), m.j.as_ptr(), m.j.len(), m.r.as_ptr(), m.r.len(), psi.as_ptr(), psi.len(), t, u.as_ptr(), u.len(), out.as_mut_ptr(), out.len(), work.as_mut_ptr(), work.len(), &raw mut count, &raw mut det) };
    let mut o = out_of(code, &det, &cflat(&out));
    o.bits.push(nb(count));
    o
}
type QRelaxFn<T> = unsafe extern "C" fn(T, T, T, *const Cx<T>, usize, T, *mut Cx<T>, usize, *mut Det) -> i32;
fn c_qrelax<T: Float>(f: QRelaxFn<T>, row: &Row<T>) -> Out {
    let a = &row.args;
    let rho = cx(&cm(&a[3..11]));
    let (mut out, mut det) = (cbuf::<T>(4), blank());
    // SAFETY: every pointer is live and valid for its length; the buffers are disjoint.
    let code = unsafe { f(a[0], a[1], a[2], rho.as_ptr(), rho.len(), a[11], out.as_mut_ptr(), out.len(), &raw mut det) };
    out_of(code, &det, &cflat(&out))
}
type QDrivenFn<T> = unsafe extern "C" fn(T, T, T, T, *mut Cx<T>, usize, *mut Det) -> i32;
fn c_qdriven<T: Float>(f: QDrivenFn<T>, row: &Row<T>) -> Out {
    let a = &row.args;
    let (mut out, mut det) = (cbuf::<T>(4), blank());
    // SAFETY: the output is live and valid for its length.
    let code = unsafe { f(a[0], a[1], a[2], a[3], out.as_mut_ptr(), out.len(), &raw mut det) };
    out_of(code, &det, &cflat(&out))
}
type QThermalFn<T> = unsafe extern "C" fn(T, T, T, T, *const Cx<T>, usize, T, *mut Cx<T>, usize, *mut Det) -> i32;
fn c_qthermal<T: Float>(f: QThermalFn<T>, row: &Row<T>) -> Out {
    let a = &row.args;
    let rho = cx(&cm(&a[4..12]));
    let (mut out, mut det) = (cbuf::<T>(ia(row, 1, 4)), blank());
    // SAFETY: every pointer is live and valid for its length; the buffers are disjoint.
    let code = unsafe { f(a[0], a[1], a[2], a[3], rho.as_ptr(), rho.len(), a[12], out.as_mut_ptr(), out.len(), &raw mut det) };
    out_of(code, &det, &cflat(&out))
}
type BVecFn<T> = unsafe extern "C" fn(*const Cx<T>, usize, *mut T, usize, *mut Det) -> i32;
fn c_bvec<T: Float>(f: BVecFn<T>, row: &Row<T>) -> Out {
    let rho = cx(&cm(&row.args));
    let (mut out, mut det) = (vec![sent::<T>(); ia(row, 1, 3)], blank());
    // SAFETY: every pointer is live and valid for its length; the buffers are disjoint.
    let code = unsafe { f(rho.as_ptr(), rho.len(), out.as_mut_ptr(), out.len(), &raw mut det) };
    out_of(code, &det, &out)
}
type BStateFn<T> = unsafe extern "C" fn(T, T, T, *mut Cx<T>, usize, *mut Det) -> i32;
fn c_bstate<T: Float>(f: BStateFn<T>, row: &Row<T>) -> Out {
    let (mut out, mut det) = (cbuf::<T>(ia(row, 1, 4)), blank());
    // SAFETY: the output is live and valid for its length.
    let code = unsafe { f(row.args[0], row.args[1], row.args[2], out.as_mut_ptr(), out.len(), &raw mut det) };
    out_of(code, &det, &cflat(&out))
}
fn list(s: &str) -> Vec<&str> {
    if s == "-" { vec![] } else { s.split(';').collect() }
}
fn rows<T: Float>(text: &str) -> Vec<(String, Row<T>)> {
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    let cols: Vec<&str> = lines.next().unwrap().split('\t').collect();
    let at = |n: &str| cols.iter().position(|c| *c == n).unwrap();
    let (f, i, a) = (at("function"), at("ints"), at("args"));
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
/// The C functions stage large matrices on the stack; the documented minimum is 16 MiB.
fn big_stack(f: fn()) {
    std::thread::Builder::new().stack_size(64 * 1024 * 1024).spawn(f).unwrap().join().unwrap();
}
#[test]
fn replay_f64() {
    big_stack(|| finish(&replay(&table64(), &[VALUES[0], CORRELATION[0], SPIN[0], ENTROPY[0], FIDELITY[0], DRIVEN[0], QUBIT[0]])));
}
#[test]
fn replay_f32() {
    big_stack(|| finish(&replay(&table32(), &[VALUES[1], CORRELATION[1], SPIN[1], ENTROPY[1], FIDELITY[1], DRIVEN[1], QUBIT[1]])));
}
#[test]
fn wrong_core_binding_is_named() {
    big_stack(wrong_binding);
}
fn wrong_binding() {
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
}
