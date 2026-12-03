//! WebAssembly module with a plain C ABI: numbered calls with f64 lists (see `docs/wasm.md`).
use core::cell::RefCell;
use core::ffi::{CStr, c_char};
use ricemath_lindblad::observe::{
    hermitian_eigensystem, hermitian_eigenvalues, state_fidelity, trace_distance,
    von_neumann_entropy,
};
use ricemath_lindblad::{
    Complex, Error, Float, MAX_DIM, MAX_SUPER, Model, apply_jump, complex_expm,
    effective_hamiltonian, evolve_adaptive, expectation, hermiticity_defect, jump_probabilities,
    lindblad_rhs, liouvillian, normalize_ket, purity_of, trace_of,
};
use ricemath_lindblad::{operators, propagate, qubit, rk4, steady, trajectory};
use ricemath_lindblad_capi::{self as capi, RmLindbladErrorDetail};

/// Status of a call with a wrong count, an unknown function number or a list that is too long.
pub const RM_LINDBLAD_WASM_BAD_CALL: i32 = 100;
const MAX_VALUES: usize = 16_777_216;
/// Names of the functions; the index is the function number (the order of the C export lines).
#[rustfmt::skip]
pub const FUNCTION_NAMES: [&CStr; 41] = [
    c"complex_expm", c"lindblad_rhs", c"liouvillian", c"effective_hamiltonian", c"evolve_adaptive",
    c"normalize_ket", c"jump_probabilities", c"apply_jump", c"expectation", c"trace_of",
    c"hermiticity_defect", c"purity_of", c"hermitian_eigenvalues", c"von_neumann_entropy",
    c"trace_distance", c"hermitian_eigensystem", c"state_fidelity", c"destroy", c"create",
    c"number_operator", c"thermal_state", c"coherent_ket", c"spin_z", c"spin_raise", c"spin_lower",
    c"spin_x", c"spin_y", c"propagator", c"evolve_exact", c"two_time_correlation",
    c"correlation_series", c"evolve_rk4", c"evolve_rk4_driven", c"steady_state", c"no_jump_evolve",
    c"jump_trajectory", c"qubit_relaxation", c"driven_qubit_steady_state",
    c"qubit_thermal_relaxation", c"bloch_vector", c"bloch_state",
];

/// Why a call failed.
#[derive(Debug)]
pub enum Fault {
    /// The call itself is wrong: count, function number or length.
    BadCall(&'static str),
    /// The core function gave an error; the C library maps it to a code and a detail.
    Core(capi::Fault),
}
type Res<V = ()> = Result<V, Fault>;
#[rustfmt::skip]
fn bad<V>(why: &'static str) -> Res<V> { Err(Fault::BadCall(why)) }
// Parameter names of the C functions: the position of a name gives the position in the C code.
const MODEL: &[&str] = &[
    "d",
    "h",
    "h_len",
    "jumps",
    "jumps_len",
    "rates",
    "rates_len",
];
#[rustfmt::skip]
fn cx<V>(r: Result<V, Error>, names: &[&[&str]]) -> Res<V> {
    r.map_err(|e| {
        let all: Vec<&str> = names.concat();
        let params: Vec<&[&str]> = all.iter().map(core::slice::from_ref).collect();
        Fault::Core(capi::fault_of(&e, &params))
    })
}

struct Reader<'a> {
    rest: &'a [f64],
}
struct ModelData<T> {
    d: usize,
    h: Vec<Complex<T>>,
    j: Vec<Complex<T>>,
    r: Vec<T>,
}
#[rustfmt::skip]
impl<T: Float> ModelData<T> {
    fn build(&self) -> Result<Model<'_, T>, Error> { Model::new(self.d, &self.h, &self.j, &self.r) }
}
#[rustfmt::skip]
impl<'a> Reader<'a> {
    fn take(&mut self) -> Res<f64> {
        let (v, rest) = self.rest.split_first().map_or_else(|| bad("too few values"), Ok)?;
        self.rest = rest;
        Ok(*v)
    }
    fn size(&mut self) -> Res<usize> {
        let v = self.take()?;
        if v.is_finite() && v >= 0.0 && v.trunc().to_bits() == v.to_bits() && v <= 16_777_216.0 {
            // v is an integer from 0 to 2^24: read its binary digits, no cast.
            let (mut rest, mut n) = (v, 0_usize);
            for bit in (0..25_u32).rev() {
                let step = f64::from(1_u32 << bit);
                if rest >= step {
                    rest -= step;
                    n += 1_usize << bit;
                }
            }
            return Ok(n);
        }
        bad("a count or index is not an integer from 0 to 16777216")
    }
    fn real<T: Float>(&mut self) -> Res<T> { Ok(T::from_f64(self.take()?)) }
    fn block(&mut self, n: usize) -> Res<&'a [f64]> {
        let (a, b) = self.rest.split_at_checked(n).map_or_else(|| bad("too few values"), Ok)?;
        self.rest = b;
        Ok(a)
    }
    fn cvec<T: Float>(&mut self, n: usize) -> Res<Vec<Complex<T>>> {
        Ok(pairs(self.block(n.saturating_mul(2))?))
    }
    fn counted<T: Float>(&mut self) -> Res<Vec<Complex<T>>> { let n = self.size()?; self.cvec(n) }
    fn rest_c<T: Float>(&mut self) -> Res<Vec<Complex<T>>> {
        if self.rest.len() % 2 == 1 { return bad("a complex list has an odd count"); }
        self.cvec(self.rest.len() / 2)
    }
    fn model<T: Float>(&mut self) -> Res<ModelData<T>> {
        let d = self.size()?;
        let h = self.counted()?;
        let j = self.counted()?;
        let n = self.size()?;
        let r = self.block(n)?.iter().map(|v| T::from_f64(*v)).collect();
        Ok(ModelData { d, h, j, r })
    }
    fn done(&self) -> Res { if self.rest.is_empty() { Ok(()) } else { bad("too many values") } }
}
#[rustfmt::skip]
fn pairs<T: Float>(b: &[f64]) -> Vec<Complex<T>> {
    b.chunks_exact(2).filter_map(|p| match *p {
        [re, im] => Some(Complex::new(T::from_f64(re), T::from_f64(im))), _ => None }).collect()
}
// Buffer sizes come from d alone; an invalid d gives no room and the core reports it.
#[rustfmt::skip]
fn dd(d: usize) -> usize { if (1..=MAX_DIM).contains(&d) { d * d } else { 0 } }
#[rustfmt::skip]
fn zc<T: Float>(n: usize) -> Vec<Complex<T>> { vec![Complex::zero(); n] }
#[rustfmt::skip]
fn num(n: usize) -> f64 { f64::from(u32::try_from(n).unwrap_or(u32::MAX)) }
#[rustfmt::skip]
fn put_c<T: Float>(o: &mut Vec<f64>, v: &[Complex<T>]) { o.extend(v.iter().flat_map(|z| [z.re.to_f64(), z.im.to_f64()])); }
#[rustfmt::skip]
fn put_r<T: Float>(o: &mut Vec<f64>, v: &[T]) { o.extend(v.iter().map(|x| x.to_f64())); }

#[rustfmt::skip]
fn c_expm<T: Float>(r: &mut Reader<'_>, o: &mut Vec<f64>) -> Res {
    let (n, a, t) = (r.size()?, r.counted::<T>()?, r.real::<T>()?);
    r.done()?;
    let nn = if (1..=MAX_SUPER).contains(&n) { n * n } else { 0 };
    let (mut out, mut work) = (zc::<T>(nn), zc::<T>(2 * nn));
    cx(complex_expm(n, &a, t, &mut out, &mut work), &[&["n", "a", "a_len", "t", "out", "out_len", "work", "work_len"]])?;
    put_c(o, &out);
    Ok(())
}
#[rustfmt::skip]
fn c_rhs<T: Float>(r: &mut Reader<'_>, o: &mut Vec<f64>) -> Res {
    let (m, rho) = (r.model::<T>()?, r.rest_c::<T>()?);
    let n = dd(m.d);
    let (mut out, mut work) = (zc::<T>(n), zc::<T>(2 * n));
    cx(m.build().and_then(|k| lindblad_rhs(&k, &rho, &mut out, &mut work)), &[MODEL, &["rho", "rho_len", "out", "out_len", "work", "work_len"]])?;
    put_c(o, &out);
    Ok(())
}
#[rustfmt::skip]
fn c_liouvillian<T: Float>(r: &mut Reader<'_>, o: &mut Vec<f64>) -> Res {
    let m = r.model::<T>()?;
    r.done()?;
    let n = dd(m.d);
    let (mut out, mut work) = (zc::<T>(n * n), zc::<T>(n));
    cx(m.build().and_then(|k| liouvillian(&k, &mut out, &mut work)), &[MODEL, &["out", "out_len", "work", "work_len"]])?;
    put_c(o, &out);
    Ok(())
}
#[rustfmt::skip]
fn c_heff<T: Float>(r: &mut Reader<'_>, o: &mut Vec<f64>) -> Res {
    let m = r.model::<T>()?;
    r.done()?;
    let mut out = zc::<T>(dd(m.d));
    cx(m.build().and_then(|k| effective_hamiltonian(&k, &mut out)), &[MODEL, &["out", "out_len"]])?;
    put_c(o, &out);
    Ok(())
}
#[rustfmt::skip]
fn c_adaptive<T: Float>(r: &mut Reader<'_>, o: &mut Vec<f64>) -> Res {
    let (m, rho0) = (r.model::<T>()?, r.counted::<T>()?);
    let (t, tol) = (r.real::<T>()?, r.real::<T>()?);
    r.done()?;
    let n = dd(m.d);
    let (mut out, mut work) = (zc::<T>(n), zc::<T>(12 * n));
    let steps = cx(m.build().and_then(|k| evolve_adaptive(&k, &rho0, t, tol, &mut out, &mut work)),
        &[MODEL, &["rho0", "rho0_len", "t", "tol", "out", "out_len", "work", "work_len", "steps"]])?;
    o.push(num(steps));
    put_c(o, &out);
    Ok(())
}
#[rustfmt::skip]
fn c_normalize<T: Float>(r: &mut Reader<'_>, o: &mut Vec<f64>) -> Res {
    let (d, psi) = (r.size()?, r.rest_c::<T>()?);
    let mut out = zc::<T>(dd(d).min(d));
    let norm = cx(normalize_ket(d, &psi, &mut out), &[&["d", "psi", "psi_len", "out", "out_len", "norm"]])?;
    o.push(norm.to_f64());
    put_c(o, &out);
    Ok(())
}
#[rustfmt::skip]
fn c_jump_probabilities<T: Float>(r: &mut Reader<'_>, o: &mut Vec<f64>) -> Res {
    let (m, psi) = (r.model::<T>()?, r.rest_c::<T>()?);
    let mut out = vec![T::ZERO; m.r.len()];
    let total = cx(m.build().and_then(|k| jump_probabilities(&k, &psi, &mut out)), &[MODEL, &["psi", "psi_len", "out", "out_len", "total"]])?;
    o.push(total.to_f64());
    put_r(o, &out);
    Ok(())
}
#[rustfmt::skip]
fn c_apply_jump<T: Float>(r: &mut Reader<'_>, o: &mut Vec<f64>) -> Res {
    let (m, which, psi) = (r.model::<T>()?, r.size()?, r.rest_c::<T>()?);
    let mut out = zc::<T>(dd(m.d).min(m.d));
    cx(m.build().and_then(|k| apply_jump(&k, which, &psi, &mut out)), &[MODEL, &["which", "psi", "psi_len", "out", "out_len"]])?;
    put_c(o, &out);
    Ok(())
}
#[rustfmt::skip]
fn c_expectation<T: Float>(r: &mut Reader<'_>, o: &mut Vec<f64>) -> Res {
    let (d, op, rho) = (r.size()?, r.counted::<T>()?, r.rest_c::<T>()?);
    let z = cx(expectation(d, &op, &rho), &[&["d", "op", "op_len", "rho", "rho_len", "out"]])?;
    put_c(o, &[z]);
    Ok(())
}
// One matrix: `trace_of`, `hermiticity_defect`, `purity_of`, `hermitian_eigenvalues`, `von_neumann_entropy`, `hermitian_eigensystem`.
#[rustfmt::skip]
fn c_matrix<T: Float>(f: u32, r: &mut Reader<'_>, o: &mut Vec<f64>) -> Res {
    let (d, a) = (r.size()?, r.rest_c::<T>()?);
    let n = dd(d);
    let (mut work, mut vals, mut vecs) = (zc::<T>(12 * n + 4 * d), vec![T::ZERO; n.min(d)], zc::<T>(n));
    match f {
        9 => put_c(o, &[cx(trace_of(d, &a), &[&["d", "a", "a_len", "out"]])?]),
        10 => o.push(cx(hermiticity_defect(d, &a), &[&["d", "a", "a_len", "out"]])?.to_f64()),
        11 => o.push(cx(purity_of(d, &a), &[&["d", "rho", "rho_len", "out"]])?.to_f64()),
        12 => { cx(hermitian_eigenvalues(d, &a, &mut vals, &mut work), &[&["d", "a", "a_len", "out", "out_len", "work", "work_len"]])?; put_r(o, &vals); }
        13 => o.push(cx(von_neumann_entropy(d, &a, &mut work), &[&["d", "rho", "rho_len", "work", "work_len", "out"]])?.to_f64()),
        _ => {
            cx(hermitian_eigensystem(d, &a, &mut vals, &mut vecs, &mut work), &[&["d", "a", "a_len", "work", "work_len", "values", "values_len", "vectors", "vectors_len"]])?;
            put_r(o, &vals);
            put_c(o, &vecs);
        }
    }
    Ok(())
}
// Two states: `trace_distance` (14) and `state_fidelity` (16).
#[rustfmt::skip]
fn c_pair<T: Float>(f: u32, r: &mut Reader<'_>, o: &mut Vec<f64>) -> Res {
    let (d, rho, sigma) = (r.size()?, r.counted::<T>()?, r.rest_c::<T>()?);
    let mut work = zc::<T>(12 * dd(d) + 4 * d);
    let names: &[&[&str]] = &[&["d", "rho", "rho_len", "sigma", "sigma_len", "work", "work_len", "out"]];
    let v = if f == 14 { trace_distance(d, &rho, &sigma, &mut work) } else { state_fidelity(d, &rho, &sigma, &mut work) };
    o.push(cx(v, names)?.to_f64());
    Ok(())
}

// Operators have only scalar inputs and a dimension-sized output.
#[rustfmt::skip]
fn c_operator<T: Float>(f: u32, r: &mut Reader<'_>, o: &mut Vec<f64>) -> Res {
    let d = r.size()?;
    let mut out = zc::<T>(if f == 21 { dd(d).min(d) } else { dd(d) });
    let names: &[&[&str]] = match f {
        20 => &[&["d", "nbar", "out", "out_len"]],
        21 => &[&["d", "alpha", "out", "out_len"]],
        _ => &[&["d", "out", "out_len"]],
    };
    let scalar = if f == 20 || f == 21 { r.real::<T>()? } else { T::ZERO };
    let imag = if f == 21 { r.real::<T>()? } else { T::ZERO };
    r.done()?;
    let result = match f {
        17 => operators::destroy(d, &mut out), 18 => operators::create(d, &mut out),
        19 => operators::number_operator(d, &mut out), 20 => operators::thermal_state(d, scalar, &mut out),
        21 => operators::coherent_ket(d, Complex::new(scalar, imag), &mut out),
        22 => operators::spin_z(d, &mut out), 23 => operators::spin_raise(d, &mut out),
        24 => operators::spin_lower(d, &mut out), 25 => operators::spin_x(d, &mut out),
        _ => operators::spin_y(d, &mut out),
    };
    cx(result, names)?;
    put_c(o, &out);
    Ok(())
}
#[rustfmt::skip]
fn c_propagate<T: Float>(f: u32, r: &mut Reader<'_>, o: &mut Vec<f64>) -> Res {
    let m = r.model::<T>()?;
    let n = dd(m.d);
    if f >= 29 {
        let (a, b, rho, t) = (r.counted::<T>()?, r.counted::<T>()?, r.counted::<T>()?, r.real::<T>()?);
        let count = if f == 30 { r.size()? } else { 1 };
        r.done()?;
        let (mut out, mut work) = (zc::<T>(count), zc::<T>(4 * n * n + 2 * n));
        if f == 29 {
            let z = cx(m.build().and_then(|k| propagate::two_time_correlation(&k, &a, &b, &rho, t, &mut work)),
                &[MODEL, &["a", "a_len", "b", "b_len", "rho", "rho_len", "tau", "work", "work_len", "out"]])?;
            put_c(o, &[z]);
        } else {
            cx(m.build().and_then(|k| propagate::correlation_series(&k, &a, &b, &rho, t, &mut out, &mut work)),
                &[MODEL, &["a", "a_len", "b", "b_len", "rho", "rho_len", "dtau", "out", "out_len", "work", "work_len"]])?;
            put_c(o, &out);
        }
    } else {
        let rho = if f == 28 { r.counted::<T>()? } else { vec![] };
        let t = r.real::<T>()?;
        r.done()?;
        let (mut out, mut work) = (zc::<T>(if f == 27 { n * n } else { n }), zc::<T>(4 * n * n));
        if f == 27 {
            cx(m.build().and_then(|k| propagate::propagator(&k, t, &mut out, &mut work)), &[MODEL, &["t", "out", "out_len", "work", "work_len"]])?;
        } else {
            cx(m.build().and_then(|k| propagate::evolve_exact(&k, &rho, t, &mut out, &mut work)), &[MODEL, &["rho0", "rho0_len", "t", "out", "out_len", "work", "work_len"]])?;
        }
        put_c(o, &out);
    }
    Ok(())
}
#[rustfmt::skip]
fn c_rk4<T: Float>(f: u32, r: &mut Reader<'_>, o: &mut Vec<f64>) -> Res {
    let m = r.model::<T>()?;
    let h1 = if f == 32 { r.counted::<T>()? } else { vec![] };
    let omega = if f == 32 { r.real::<T>()? } else { T::ZERO };
    let (rho, t, steps) = (r.counted::<T>()?, r.real::<T>()?, r.size()?);
    r.done()?;
    let (mut out, mut work) = (zc::<T>(dd(m.d)), zc::<T>(5 * dd(m.d)));
    if f == 31 {
        cx(m.build().and_then(|k| rk4::evolve_rk4(&k, &rho, t, steps, &mut out, &mut work)),
            &[MODEL, &["rho0", "rho0_len", "t", "steps", "out", "out_len", "work", "work_len"]])?;
    } else {
        cx(m.build().and_then(|k| rk4::evolve_rk4_driven(&k, &h1, omega, &rho, t, steps, &mut out, &mut work)),
            &[MODEL, &["h1", "h1_len", "omega", "rho0", "rho0_len", "t", "steps", "out", "out_len", "work", "work_len"]])?;
    }
    put_c(o, &out);
    Ok(())
}
#[rustfmt::skip]
fn c_steady<T: Float>(r: &mut Reader<'_>, o: &mut Vec<f64>) -> Res {
    let m = r.model::<T>()?;
    r.done()?;
    let n = dd(m.d);
    let (mut out, mut work) = (zc::<T>(n), zc::<T>(n * n + n));
    cx(m.build().and_then(|k| steady::steady_state(&k, &mut out, &mut work)), &[MODEL, &["out", "out_len", "work", "work_len"]])?;
    put_c(o, &out);
    Ok(())
}
#[rustfmt::skip]
fn c_trajectory<T: Float>(f: u32, r: &mut Reader<'_>, o: &mut Vec<f64>) -> Res {
    let (m, psi, t) = (r.model::<T>()?, r.counted::<T>()?, r.real::<T>()?);
    let uniforms: Vec<T> = if f == 35 { let n = r.rest.len(); r.block(n)?.iter().map(|x| T::from_f64(*x)).collect() } else { vec![] };
    r.done()?;
    let (mut out, mut work) = (zc::<T>(dd(m.d).min(m.d)), zc::<T>(5 * dd(m.d)));
    if f == 34 {
        o.push(cx(m.build().and_then(|k| trajectory::no_jump_evolve(&k, &psi, t, &mut out, &mut work)),
            &[MODEL, &["psi", "psi_len", "t", "out", "out_len", "work", "work_len", "survival"]])?.to_f64());
    } else {
        o.push(num(cx(m.build().and_then(|k| trajectory::jump_trajectory(&k, &psi, t, &uniforms, &mut out, &mut work)),
            &[MODEL, &["psi0", "psi0_len", "t", "uniforms", "uniforms_len", "out", "out_len", "work", "work_len", "count"]])?));
    }
    put_c(o, &out);
    Ok(())
}
#[rustfmt::skip]
fn c_qubit<T: Float>(f: u32, r: &mut Reader<'_>, o: &mut Vec<f64>) -> Res {
    let mut out = zc::<T>(4);
    match f {
        36 | 38 => {
            let gamma1 = r.real::<T>()?;
            let nbar = if f == 38 { r.real::<T>()? } else { T::ZERO };
            let (gamma_phi, omega, rho, t) = (r.real::<T>()?, r.real::<T>()?, r.counted::<T>()?, r.real::<T>()?);
            r.done()?;
            if f == 36 {
                cx(qubit::qubit_relaxation(gamma1, gamma_phi, omega, &rho, t, &mut out),
                    &[&["gamma1", "gamma_phi", "omega", "rho0", "rho0_len", "t", "out", "out_len"]])?;
            } else {
                cx(qubit::qubit_thermal_relaxation(gamma1, nbar, gamma_phi, omega, &rho, t, &mut out),
                    &[&["gamma1", "nbar", "gamma_phi", "omega", "rho0", "rho0_len", "t", "out", "out_len"]])?;
            }
        }
        37 => {
            let (omega, detuning, gamma1, gamma_phi) = (r.real::<T>()?, r.real::<T>()?, r.real::<T>()?, r.real::<T>()?);
            r.done()?;
            cx(qubit::driven_qubit_steady_state(omega, detuning, gamma1, gamma_phi, &mut out), &[&["omega_rabi", "detuning", "gamma1", "gamma_phi", "out", "out_len"]])?;
        }
        39 => {
            let rho = r.rest_c::<T>()?;
            let mut v = vec![T::ZERO; 3];
            cx(qubit::bloch_vector(&rho, &mut v), &[&["rho", "rho_len", "out", "out_len"]])?;
            put_r(o, &v);
            return Ok(());
        }
        _ => {
            let (x, y, z) = (r.real::<T>()?, r.real::<T>()?, r.real::<T>()?);
            r.done()?;
            cx(qubit::bloch_state(x, y, z, &mut out), &[&["x", "y", "z", "out", "out_len"]])?;
        }
    }
    put_c(o, &out);
    Ok(())
}

/// Call function number `function` with the list `args` (every float argument rounded to `T`);
/// `out` gets the result list and is empty after an error. No formula of its own.
///
/// # Errors
/// [`Fault::BadCall`] for a wrong count, an unknown number or more than 16777216 values;
/// [`Fault::Core`] for an error of the core function.
#[rustfmt::skip]
pub fn call<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    out.clear();
    let mut r = Reader { rest: args };
    let res = if args.len() > MAX_VALUES { bad("more than 16777216 values") } else {
        match function {
            0 => c_expm::<T>(&mut r, out), 1 => c_rhs::<T>(&mut r, out), 2 => c_liouvillian::<T>(&mut r, out),
            3 => c_heff::<T>(&mut r, out), 4 => c_adaptive::<T>(&mut r, out), 5 => c_normalize::<T>(&mut r, out),
            6 => c_jump_probabilities::<T>(&mut r, out), 7 => c_apply_jump::<T>(&mut r, out),
            8 => c_expectation::<T>(&mut r, out), 9..=13 | 15 => c_matrix::<T>(function, &mut r, out),
            14 | 16 => c_pair::<T>(function, &mut r, out),
            17..=26 => c_operator::<T>(function, &mut r, out), 27..=30 => c_propagate::<T>(function, &mut r, out),
            31 | 32 => c_rk4::<T>(function, &mut r, out), 33 => c_steady::<T>(&mut r, out),
            34 | 35 => c_trajectory::<T>(function, &mut r, out), 36..=40 => c_qubit::<T>(function, &mut r, out),
            _ => bad("unknown function number"),
        }
    };
    if res.is_err() { out.clear(); }
    res
}

struct State {
    args: Vec<f64>,
    result: Vec<f64>,
    detail: RmLindbladErrorDetail,
}
#[rustfmt::skip]
const BLANK: RmLindbladErrorDetail = RmLindbladErrorDetail { code: 0, set: 0, expected: 0, found: 0, index: 0,
    expected_value: 0.0, found_value: 0.0, field: [0; 32], reason: [0; 128] };
std::thread_local! {
    static STATE: RefCell<State> = const { RefCell::new(State { args: Vec::new(), result: Vec::new(), detail: BLANK }) };
}
#[rustfmt::skip]
fn fill<const N: usize>(s: &str) -> [c_char; N] {
    let mut v = [0; N];
    for (d, b) in v.iter_mut().take(N.saturating_sub(1)).zip(s.bytes()) { *d = c_char::from_ne_bytes([b]); }
    v
}
#[rustfmt::skip]
fn run<T: Float>(function: u32) -> i32 {
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        let st = &mut *s;
        match call::<T>(function, &st.args, &mut st.result) {
            Ok(()) => { st.detail = BLANK; 0 }
            Err(Fault::BadCall(why)) => {
                st.detail = RmLindbladErrorDetail { code: RM_LINDBLAD_WASM_BAD_CALL, reason: fill(why), ..BLANK };
                RM_LINDBLAD_WASM_BAD_CALL
            }
            Err(Fault::Core(f)) => { let d = f.detail(); let code = d.code; st.detail = d; code }
        }
    })
}
#[rustfmt::skip]
fn addr<P>(p: *const P) -> u32 {
    // A WebAssembly address has 32 bits; on a wider native target the high bits are not an address.
    u32::try_from(p.addr() & 0xFFFF_FFFF).unwrap_or(0)
}
/// Set the argument list to `count` zeros and return its address (0 if `count` is above 16777216).
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub extern "C" fn rm_lindblad_wasm_args(count: u32) -> u32 {
    let Ok(n) = usize::try_from(count) else { return 0 };
    if n > MAX_VALUES { return 0; }
    STATE.with(|s| { let mut s = s.borrow_mut(); s.args.clear(); s.args.resize(n, 0.0); addr(s.args.as_ptr()) })
}
/// Run function `function` on the argument list with f64; return the status.
#[unsafe(no_mangle)]
pub extern "C" fn rm_lindblad_wasm_call(function: u32) -> i32 {
    run::<f64>(function)
}
/// Run function `function` with each float argument rounded to f32; return the status.
#[unsafe(no_mangle)]
pub extern "C" fn rm_lindblad_wasm_call_f32(function: u32) -> i32 {
    run::<f32>(function)
}
/// Address of the result list.
#[unsafe(no_mangle)]
pub extern "C" fn rm_lindblad_wasm_result_ptr() -> u32 {
    STATE.with(|s| addr(s.borrow().result.as_ptr()))
}
/// Number of f64 values of the result list.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub extern "C" fn rm_lindblad_wasm_result_len() -> u32 { STATE.with(|s| u32::try_from(s.borrow().result.len()).unwrap_or(u32::MAX)) }
/// Address of the detail record of the last call (the layout of the C library).
#[unsafe(no_mangle)]
pub extern "C" fn rm_lindblad_wasm_error_ptr() -> u32 {
    STATE.with(|s| addr(&raw const s.borrow().detail))
}
/// Number of function numbers.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub extern "C" fn rm_lindblad_wasm_function_count() -> u32 { u32::try_from(FUNCTION_NAMES.len()).unwrap_or(0) }
/// Address of the null-terminated name of a function (0 for an unknown number).
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub extern "C" fn rm_lindblad_wasm_function_name(function: u32) -> u32 {
    usize::try_from(function).ok().and_then(|i| FUNCTION_NAMES.get(i)).map_or(0, |n| addr(n.as_ptr()))
}
/// Address of the null-terminated name of a status (`bad_call` for 100).
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub extern "C" fn rm_lindblad_wasm_status_name(status: i32) -> u32 {
    if status == RM_LINDBLAD_WASM_BAD_CALL { addr(c"bad_call".as_ptr()) } else { addr(capi::rm_lindblad_error_kind_name(status)) }
}
/// Address of the null-terminated version text.
#[unsafe(no_mangle)]
pub extern "C" fn rm_lindblad_wasm_version() -> u32 {
    addr(capi::rm_lindblad_version())
}

#[cfg(test)]
#[rustfmt::skip]
mod tests {
    use super::*;
    const H: [f64; 8] = [0.5, 0.0, 0.1, 0.2, 0.1, -0.2, -0.5, 0.0];
    const J: [f64; 8] = [0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0];
    const RHO: [f64; 8] = [0.75, 0.0, 0.1, 0.05, 0.1, -0.05, 0.25, 0.0];
    const SIG: [f64; 8] = [0.5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.5, 0.0];
    const PSI: [f64; 4] = [0.6, 0.0, 0.8, 0.1];
    fn model() -> Vec<f64> { [&[2.0, 4.0][..], &H, &[4.0], &J, &[1.0, 0.3]].concat() }
    fn args(f: u32) -> Vec<f64> {
        match f {
            0 => [&[2.0, 4.0][..], &H, &[0.7]].concat(),
            1 | 4 => [model(), if f == 1 { RHO.to_vec() } else { [&[4.0][..], &RHO, &[0.5, 1e-4]].concat() }].concat(),
            2 | 3 | 33 => model(),
            5 => [&[2.0][..], &PSI].concat(),
            6 => [model(), PSI.to_vec()].concat(),
            7 => [model(), vec![0.0], PSI.to_vec()].concat(),
            8 => [&[2.0, 4.0][..], &H, &RHO].concat(),
            14 | 16 => [&[2.0, 4.0][..], &RHO, &SIG].concat(),
            17..=19 | 22..=26 => vec![3.0],
            20 => vec![3.0, 0.7], 21 => vec![3.0, 0.6, -0.2],
            27 => [model(), vec![0.5]].concat(),
            28 | 31 => [model(), vec![4.0], RHO.to_vec(), if f == 28 { vec![0.5] } else { vec![0.5, 8.0] }].concat(),
            29 | 30 => [model(), vec![4.0], H.to_vec(), vec![4.0], SIG.to_vec(), vec![4.0], RHO.to_vec(), if f == 29 { vec![0.5] } else { vec![0.5, 3.0] }].concat(),
            32 => [model(), vec![4.0], H.to_vec(), vec![0.7, 4.0], RHO.to_vec(), vec![0.5, 8.0]].concat(),
            34 | 35 => [model(), vec![2.0], PSI.to_vec(), if f == 34 { vec![0.5] } else { vec![0.5, 0.1, 0.2, 0.3] }].concat(),
            36 | 38 => [if f == 36 { vec![0.3, 0.2, 0.7, 4.0] } else { vec![0.3, 0.4, 0.2, 0.7, 4.0] }, RHO.to_vec(), vec![0.5]].concat(),
            37 => vec![0.7, 0.4, 0.3, 0.2], 39 => RHO.to_vec(), 40 => vec![0.2, -0.1, 0.3],
            _ => [&[2.0][..], &RHO].concat(),
        }
    }
    fn cv<T: Float>(v: &[f64]) -> Vec<Complex<T>> { pairs(v) }
    // The core called directly with the same values, as the f64 list of the result.
    fn direct<T: Float>(f: u32) -> Vec<f64> {
        let rv = |v: &[f64]| v.iter().map(|x| T::from_f64(*x)).collect::<Vec<T>>();
        let (h, j, g) = (cv::<T>(&H), cv::<T>(&J), rv(&[0.3]));
        let (rho, sig, psi) = (cv::<T>(&RHO), cv::<T>(&SIG), cv::<T>(&PSI));
        let Ok(m) = Model::new(2, &h, &j, &g) else { return vec![] };
        let (mut w, mut o, mut v, mut x) = (zc::<T>(72), zc::<T>(16), vec![T::ZERO; 4], vec![T::ZERO; 1]);
        let mut r = vec![];
        let ok = match f {
            0 => complex_expm(2, &h, T::from_f64(0.7), &mut o, &mut w).map(|()| put_c(&mut r, &o[..4])),
            1 => lindblad_rhs(&m, &rho, &mut o, &mut w).map(|()| put_c(&mut r, &o[..4])),
            2 => liouvillian(&m, &mut o, &mut w).map(|()| put_c(&mut r, &o)),
            3 => effective_hamiltonian(&m, &mut o).map(|()| put_c(&mut r, &o[..4])),
            4 => evolve_adaptive(&m, &rho, T::from_f64(0.5), T::from_f64(1e-4), &mut o, &mut w).map(|n| { r.push(num(n)); put_c(&mut r, &o[..4]) }),
            5 => normalize_ket(2, &psi, &mut o).map(|n| { r.push(n.to_f64()); put_c(&mut r, &o[..2]) }),
            6 => jump_probabilities(&m, &psi, &mut x).map(|s| { r.push(s.to_f64()); put_r(&mut r, &x) }),
            7 => apply_jump(&m, 0, &psi, &mut o).map(|()| put_c(&mut r, &o[..2])),
            8 => expectation(2, &h, &rho).map(|z| put_c(&mut r, &[z])),
            9 => trace_of(2, &rho).map(|z| put_c(&mut r, &[z])),
            10 => hermiticity_defect(2, &rho).map(|s| r.push(s.to_f64())),
            11 => purity_of(2, &rho).map(|s| r.push(s.to_f64())),
            12 => hermitian_eigenvalues(2, &rho, &mut v[..2], &mut w).map(|()| put_r(&mut r, &v[..2])),
            13 => von_neumann_entropy(2, &rho, &mut w).map(|s| r.push(s.to_f64())),
            14 => trace_distance(2, &rho, &sig, &mut w).map(|s| r.push(s.to_f64())),
            15 => hermitian_eigensystem(2, &rho, &mut v[..2], &mut o[..4], &mut w).map(|()| { put_r(&mut r, &v[..2]); put_c(&mut r, &o[..4]) }),
            16 => state_fidelity(2, &rho, &sig, &mut w).map(|s| r.push(s.to_f64())),
            17 => operators::destroy(3, &mut o[..9]).map(|()| put_c(&mut r, &o[..9])),
            18 => operators::create(3, &mut o[..9]).map(|()| put_c(&mut r, &o[..9])),
            19 => operators::number_operator(3, &mut o[..9]).map(|()| put_c(&mut r, &o[..9])),
            20 => operators::thermal_state(3, T::from_f64(0.7), &mut o[..9]).map(|()| put_c(&mut r, &o[..9])),
            21 => operators::coherent_ket(3, Complex::new(T::from_f64(0.6), T::from_f64(-0.2)), &mut o[..3]).map(|()| put_c(&mut r, &o[..3])),
            22 => operators::spin_z(3, &mut o[..9]).map(|()| put_c(&mut r, &o[..9])),
            23 => operators::spin_raise(3, &mut o[..9]).map(|()| put_c(&mut r, &o[..9])),
            24 => operators::spin_lower(3, &mut o[..9]).map(|()| put_c(&mut r, &o[..9])),
            25 => operators::spin_x(3, &mut o[..9]).map(|()| put_c(&mut r, &o[..9])),
            26 => operators::spin_y(3, &mut o[..9]).map(|()| put_c(&mut r, &o[..9])),
            27 => propagate::propagator(&m, T::from_f64(0.5), &mut o, &mut w).map(|()| put_c(&mut r, &o)),
            28 => propagate::evolve_exact(&m, &rho, T::from_f64(0.5), &mut o, &mut w).map(|()| put_c(&mut r, &o[..4])),
            29 => propagate::two_time_correlation(&m, &h, &sig, &rho, T::from_f64(0.5), &mut w).map(|z| put_c(&mut r, &[z])),
            30 => propagate::correlation_series(&m, &h, &sig, &rho, T::from_f64(0.5), &mut o[..3], &mut w).map(|()| put_c(&mut r, &o[..3])),
            31 => rk4::evolve_rk4(&m, &rho, T::from_f64(0.5), 8, &mut o, &mut w).map(|()| put_c(&mut r, &o[..4])),
            32 => rk4::evolve_rk4_driven(&m, &h, T::from_f64(0.7), &rho, T::from_f64(0.5), 8, &mut o, &mut w).map(|()| put_c(&mut r, &o[..4])),
            33 => steady::steady_state(&m, &mut o, &mut w).map(|()| put_c(&mut r, &o[..4])),
            34 => trajectory::no_jump_evolve(&m, &psi, T::from_f64(0.5), &mut o, &mut w).map(|s| { r.push(s.to_f64()); put_c(&mut r, &o[..2]) }),
            35 => trajectory::jump_trajectory(&m, &psi, T::from_f64(0.5), &rv(&[0.1, 0.2, 0.3]), &mut o, &mut w).map(|s| { r.push(num(s)); put_c(&mut r, &o[..2]) }),
            36 => qubit::qubit_relaxation(T::from_f64(0.3), T::from_f64(0.2), T::from_f64(0.7), &rho, T::from_f64(0.5), &mut o).map(|()| put_c(&mut r, &o[..4])),
            37 => qubit::driven_qubit_steady_state(T::from_f64(0.7), T::from_f64(0.4), T::from_f64(0.3), T::from_f64(0.2), &mut o).map(|()| put_c(&mut r, &o[..4])),
            38 => qubit::qubit_thermal_relaxation(T::from_f64(0.3), T::from_f64(0.4), T::from_f64(0.2), T::from_f64(0.7), &rho, T::from_f64(0.5), &mut o).map(|()| put_c(&mut r, &o[..4])),
            39 => qubit::bloch_vector(&rho, &mut v[..3]).map(|()| put_r(&mut r, &v[..3])),
            _ => qubit::bloch_state(T::from_f64(0.2), T::from_f64(-0.1), T::from_f64(0.3), &mut o).map(|()| put_c(&mut r, &o[..4])),
        };
        assert!(ok.is_ok(), "core call {f}");
        r
    }
    fn bits(v: &[f64]) -> Vec<u64> { v.iter().map(|x| x.to_bits()).collect() }
    #[test]
    fn every_function_gives_the_core_bits() {
        for f in 0..41 {
            let (mut a, mut b) = (vec![], vec![]);
            assert!(call::<f64>(f, &args(f), &mut a).is_ok(), "f64 function {f}");
            assert!(call::<f32>(f, &args(f), &mut b).is_ok(), "f32 function {f}");
            assert_eq!(bits(&a), bits(&direct::<f64>(f)), "f64 function {f}");
            assert_eq!(bits(&b), bits(&direct::<f32>(f)), "f32 function {f}");
            assert_ne!(a.len(), 0);
        }
    }
    #[test]
    fn state_and_exports_follow_the_call() {
        assert_eq!(rm_lindblad_wasm_function_count(), 41);
        let a = args(9);
        let n = u32::try_from(a.len()).unwrap_or(0);
        rm_lindblad_wasm_args(n);
        STATE.with(|s| s.borrow_mut().args.copy_from_slice(&a));
        assert_eq!((rm_lindblad_wasm_call(9), rm_lindblad_wasm_result_len()), (0, 2));
        assert_eq!((rm_lindblad_wasm_call_f32(9), rm_lindblad_wasm_result_len()), (0, 2));
        assert_eq!(rm_lindblad_wasm_args(0x0200_0000), 0);
    }
    fn code_of<T: Float>(f: u32, a: &[f64]) -> (i32, u64) {
        let mut out = vec![1.0];
        let e = call::<T>(f, a, &mut out);
        assert_eq!(out.len(), 0);
        match e { Err(Fault::Core(c)) => { let d = c.detail(); (d.code, u64::from(u8::try_from(d.field[0]).unwrap_or(0))) } _ => (-1, 0) }
    }
    #[test]
    fn core_errors_give_the_c_code_and_the_field() {
        let mut bad_model = model();
        bad_model[0] = 0.0; // d = 0: the first parameter
        assert_eq!(code_of::<f64>(1, &[bad_model, RHO.to_vec()].concat()), (257, u64::from(b'd')));
        let mut e = args(0);
        e[0] = 3.0; // n = 3 with 4 entries: `a` has the wrong length
        assert_eq!(code_of::<f64>(0, &e), (513, u64::from(b'a')));
        let mut f = args(9);
        f[0] = 17.0; // d out of range
        assert_eq!(code_of::<f64>(9, &f), (257, u64::from(b'd')));
        assert_eq!(code_of::<f64>(5, &[2.0, 0.0, 0.0, 0.0, 0.0]), (2, 0));
        let mut g = args(11);
        g[0] = 3.0; // d = 3 with 4 entries
        assert_eq!(code_of::<f64>(11, &g).0 & 255, 1);
        assert_eq!(code_of::<f64>(14, &[2.0, 4.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]).0 & 255, 1);
    }
    #[test]
    fn remaining_modules_map_core_errors() {
        let mut propagation = args(27);
        *propagation.last_mut().unwrap() = f64::NAN;
        let mut integration = args(31);
        *integration.last_mut().unwrap() = 0.0;
        let mut relaxation = args(36);
        relaxation[0] = -1.0;
        let singular = [&[2.0, 4.0][..], &[0.0; 8], &[0.0, 0.0]].concat();
        let invalid_psi = [model(), vec![0.0, 0.5]].concat();
        for (f, a, code, field) in [(17, vec![0.0], 257, "d"), (27, propagation, 2049, "t"),
            (31, integration, 2817, "steps"), (33, singular, 2, ""),
            (34, invalid_psi, 2049, "psi"), (36, relaxation, 257, "gamma1")] {
            STATE.with(|s| s.borrow_mut().args = a);
            for single in [false, true] {
                let status = if single { run::<f32>(f) } else { run::<f64>(f) };
                assert_eq!(status, code, "function {f}");
                STATE.with(|s| { let s = s.borrow(); assert_eq!(s.detail.code, code); assert_eq!(s.detail.field, fill::<32>(field)); assert_eq!(s.result.len(), 0); });
            }
        }
    }
    #[test]
    fn remaining_wrong_counts_clear_run_results() {
        for f in 17..41 {
            let mut a = args(f);
            if f == 35 { a = vec![]; } else { a.pop(); }
            STATE.with(|s| { let mut s = s.borrow_mut(); s.args = a; s.result = vec![1.0]; });
            assert_eq!((run::<f64>(f), rm_lindblad_wasm_result_len()), (100, 0), "function {f}");
            assert_eq!((run::<f32>(f), rm_lindblad_wasm_result_len()), (100, 0), "function {f}");
        }
        STATE.with(|s| s.borrow_mut().args = vec![]);
        assert_eq!((run::<f64>(99), rm_lindblad_wasm_result_len()), (100, 0));
        assert_eq!((run::<f32>(99), rm_lindblad_wasm_result_len()), (100, 0));
    }
    #[test]
    fn a_wrong_call_gives_100_and_no_result() {
        for (f, a) in [(0, vec![]), (9, [args(9), vec![1.0]].concat()), (9, vec![2.0, 1.0]), (17, vec![]), (99, vec![1.0]), (9, vec![f64::NAN]), (9, vec![-1.0]), (9, vec![1.5])] {
            let mut out = vec![1.0];
            assert!(matches!(call::<f64>(f, &a, &mut out), Err(Fault::BadCall(_))), "function {f}");
            assert_eq!(out.len(), 0);
        }
        let long = vec![0.0; MAX_VALUES + 1];
        assert!(matches!(call::<f64>(9, &long, &mut vec![]), Err(Fault::BadCall(_))));
        STATE.with(|s| s.borrow_mut().args = vec![]);
        assert_eq!((rm_lindblad_wasm_call(0), rm_lindblad_wasm_result_len()), (100, 0));
        assert_eq!(STATE.with(|s| s.borrow().detail.code), 100);
    }
    #[test]
    fn names_cover_the_c_exports() {
        let capi_src = include_str!("../../capi/src/lib.rs");
        let lines = capi_src.lines().filter(|l| l.starts_with("export!(")).count();
        assert_eq!(FUNCTION_NAMES.len(), lines); // every core function has a C export line
        let mut at = 0;
        for n in FUNCTION_NAMES {
            let want = format!("rm_lindblad_{}, ", n.to_string_lossy());
            let found = capi_src.get(at..).and_then(|s| s.find(&want));
            assert!(found.is_some(), "{want} is missing or out of order");
            at += found.unwrap_or(0) + want.len();
        }
    }
}
