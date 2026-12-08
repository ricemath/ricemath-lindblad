//! The public functions of `pyrmathlindblad._native_pyo3`, with the names, parameter names and
//! f64 / `_f32` forms of the ctypes package (`python/pyrmathlindblad/_native.py`).
//!
//! A slice input is read through the buffer protocol (`memoryview(x).tolist()`), else as a
//! sequence, and each item is converted as the ctypes layer converts it (`complex(item)` or
//! `float(item)`). An output buffer gets `out[:] = values` after success, as in the ctypes
//! layer, so the same objects are accepted and the same errors are raised. The math runs with
//! the GIL released (`Python::detach`). Each body keeps the buffer capacities and write counts
//! of the C layer (`capi/src/lib.rs`), so that results and errors equal the ctypes route.

use pyo3::prelude::*;
use pyo3::types::{PyComplex, PyInt, PyMemoryView};
use ricemath_lindblad::{self as rl, Complex, Error, Float, Model};

/// The value a function returns to Python.
enum Ret {
    /// No value.
    Nothing,
    /// A real value.
    Real(f64),
    /// A complex value `(re, im)`.
    Cplx(f64, f64),
    /// A count.
    Count(usize),
}

/// The call context: the module (for the exception classes) and the C declaration row.
struct Ctx<'a, 'py> {
    /// The module `pyrmathlindblad._native_pyo3`.
    module: &'a Bound<'py, PyModule>,
    /// The declaration row of `_native.py`, for the argument position of an error.
    row: &'static str,
}

/// The model fields, read before the GIL is released.
struct Mv<T> {
    /// Dimension.
    d: usize,
    /// Hamiltonian.
    h: Vec<Complex<T>>,
    /// Jump matrices.
    j: Vec<Complex<T>>,
    /// Rates.
    r: Vec<T>,
}

impl<T: Float> Mv<T> {
    /// The core model, after the capacity checks of the C layer (`with_model`).
    fn get(&self) -> Result<Model<'_, T>, Error> {
        cap(self.h.len(), 256, "h")?;
        cap(self.j.len(), 4096, "jumps")?;
        cap(self.r.len(), 4096, "rates")?;
        Model::new(self.d, &self.h, &self.j, &self.r)
    }
}

/// The C layer check of an input length against its stack capacity.
fn cap(len: usize, limit: usize, name: &'static str) -> Result<(), Error> {
    if len > limit {
        return Err(Error::InvalidInput {
            name,
            reason: "is too long",
        });
    }
    Ok(())
}

/// A zeroed complex buffer of `min(len, limit)` entries, as the C layer stages it.
fn zc<T: Float>(len: usize, limit: usize) -> Vec<Complex<T>> {
    vec![Complex::zero(); len.min(limit)]
}

/// A zeroed real buffer of `min(len, limit)` entries.
fn zr<T: Float>(len: usize, limit: usize) -> Vec<T> {
    vec![T::ZERO; len.min(limit)]
}

/// The C staging capacities `(out, work)` of the propagation functions (`stage!`).
fn staged(d: usize, out_len: usize) -> (usize, usize) {
    if d <= 4 && out_len <= 256 {
        (256, 1056)
    } else {
        (65536, 262_656)
    }
}

/// Write `obj[i] = entry` for each entry: a list, `array.array` or writable buffer keeps its type.
fn put_each<'py, V: IntoPyObject<'py>>(
    obj: &Bound<'py, PyAny>,
    entries: impl Iterator<Item = V>,
) -> PyResult<()> {
    for (i, entry) in entries.enumerate() {
        obj.set_item(i, entry)?;
    }
    Ok(())
}

/// The items of a slice argument: the buffer protocol first, else iteration.
fn items<'py>(obj: &Bound<'py, PyAny>) -> PyResult<Vec<Bound<'py, PyAny>>> {
    let listed = PyMemoryView::from(obj)
        .and_then(|view| view.call_method0("tolist"))
        .unwrap_or_else(|_| obj.clone());
    listed.try_iter()?.collect()
}

impl<'py> Ctx<'_, 'py> {
    /// The Python token.
    fn py(&self) -> Python<'py> {
        self.module.py()
    }

    /// A size argument: the ctypes layer requires a nonnegative `int`.
    fn size(&self, obj: &Bound<'py, PyAny>, key: &str) -> PyResult<usize> {
        let fail = || pyo3::exceptions::PyValueError::new_err(format!("{key} must be a nonnegative integer"));
        if !obj.is_instance_of::<PyInt>() {
            return Err(fail());
        }
        obj.extract::<usize>().map_err(|_| fail())
    }

    /// A real scalar argument.
    fn real<T: Float>(&self, obj: &Bound<'py, PyAny>) -> PyResult<T> {
        Ok(T::from_f64(obj.extract::<f64>()?))
    }

    /// One complex value, through `complex(obj)`.
    fn one<T: Float>(&self, obj: &Bound<'py, PyAny>) -> PyResult<Complex<T>> {
        let z = self.py().get_type::<PyComplex>().call1((obj,))?;
        let re = z.getattr("real")?.extract::<f64>()?;
        let im = z.getattr("imag")?.extract::<f64>()?;
        Ok(Complex::new(T::from_f64(re), T::from_f64(im)))
    }

    /// A complex slice argument.
    fn cin<T: Float>(&self, obj: &Bound<'py, PyAny>) -> PyResult<Vec<Complex<T>>> {
        items(obj)?.iter().map(|v| self.one::<T>(v)).collect()
    }

    /// A real slice argument.
    fn rin<T: Float>(&self, obj: &Bound<'py, PyAny>) -> PyResult<Vec<T>> {
        items(obj)?
            .iter()
            .map(|v| Ok(T::from_f64(v.extract::<f64>()?)))
            .collect()
    }

    /// The model fields `d`, `h`, `jumps` and `rates`.
    fn model<T: Float>(&self, obj: &Bound<'py, PyAny>) -> PyResult<Mv<T>> {
        Ok(Mv {
            d: self.size(&obj.getattr("d")?, "d")?,
            h: self.cin(&obj.getattr("h")?)?,
            j: self.cin(&obj.getattr("jumps")?)?,
            r: self.rin(&obj.getattr("rates")?)?,
        })
    }

    /// Run the math with the GIL released and map a core error to its exception.
    fn run<R: Send>(&self, f: impl FnOnce() -> Result<R, Error> + Send) -> PyResult<R> {
        self.py().detach(f).map_err(|e| {
            let position = match e {
                Error::InvalidInput { name, .. } => position(self.row, name),
                _ => None,
            };
            crate::core_error(self.module, &e, position)
        })
    }

    /// Write `out[:]`: the first `count` entries of `values`, then the old entries.
    fn put_c<T: Float>(
        &self,
        obj: &Bound<'py, PyAny>,
        old: &[Complex<T>],
        values: &[Complex<T>],
        count: usize,
    ) -> PyResult<()> {
        let py = self.py();
        let fresh = values.iter().take(count);
        let merged = fresh.chain(old.iter().skip(count.min(values.len())));
        let entries = merged
            .take(old.len())
            .map(|z| PyComplex::from_doubles(py, z.re.to_f64(), z.im.to_f64()));
        put_each(obj, entries)
    }

    /// Write `out[:]` of a real buffer.
    fn put_r<T: Float>(
        &self,
        obj: &Bound<'py, PyAny>,
        old: &[T],
        values: &[T],
        count: usize,
    ) -> PyResult<()> {
        let fresh = values.iter().take(count);
        let merged = fresh.chain(old.iter().skip(count.min(values.len())));
        let entries = merged.take(old.len()).map(|v| v.to_f64());
        put_each(obj, entries)
    }

    /// Write back a buffer that the C layer does not change.
    fn keep<T: Float>(&self, obj: &Bound<'py, PyAny>, old: &[Complex<T>]) -> PyResult<()> {
        self.put_c(obj, old, &[], 0)
    }

    /// The Python value of a result.
    fn ret(&self, value: Ret) -> PyResult<Py<PyAny>> {
        let py = self.py();
        Ok(match value {
            Ret::Nothing => py.None(),
            Ret::Real(v) => v.into_pyobject(py)?.into_any().unbind(),
            Ret::Cplx(re, im) => PyComplex::from_doubles(py, re, im).into_any().unbind(),
            Ret::Count(n) => n.into_pyobject(py)?.into_any().unbind(),
        })
    }
}

/// The index of the C parameter `name` in the expanded declaration row (`_native.fields`).
fn position(row: &str, name: &str) -> Option<usize> {
    let mut params: Vec<String> = Vec::new();
    for word in row.split_whitespace().skip(1) {
        let (key, kind) = word.split_once(':').unwrap_or((word, ""));
        match kind {
            "M" => {
                for (k, len) in [("d", false), ("h", true), ("jumps", true), ("rates", true)] {
                    params.push(k.to_owned());
                    if len {
                        params.push(format!("{k}_len"));
                    }
                }
            }
            "I" | "O" | "V" => {
                params.push(key.to_owned());
                params.push(format!("{key}_len"));
            }
            _ => params.push(key.to_owned()),
        }
    }
    params.iter().position(|p| p == name)
}

/// A complex result as a [`Ret`].
fn cret<T: Float>(z: Complex<T>) -> Ret {
    Ret::Cplx(z.re.to_f64(), z.im.to_f64())
}

/// Declare the f64 and `_f32` Python functions of one generic body.
macro_rules! export {
    ($f:ident, $g:ident, $body:ident, $row:literal, ($($p:ident),*)) => {
        #[doc = concat!("`", $row, "` (f64).")]
        #[pyfunction]
        #[pyo3(pass_module, signature = ($($p),*))]
        pub(crate) fn $f<'py>(module: &Bound<'py, PyModule>, $($p: &Bound<'py, PyAny>),*) -> PyResult<Py<PyAny>> {
            let c = Ctx { module, row: $row };
            let value = $body::<f64>(&c, $($p),*)?;
            c.ret(value)
        }
        #[doc = concat!("`", $row, "` (f32).")]
        #[pyfunction]
        #[pyo3(pass_module, signature = ($($p),*))]
        pub(crate) fn $g<'py>(module: &Bound<'py, PyModule>, $($p: &Bound<'py, PyAny>),*) -> PyResult<Py<PyAny>> {
            let c = Ctx { module, row: $row };
            let value = $body::<f32>(&c, $($p),*)?;
            c.ret(value)
        }
    };
}

/// The bound type of a body argument.
type A<'a, 'py> = &'a Bound<'py, PyAny>;

// ---- expm ----

/// `complex_expm`, with the argument checks of the C layer.
fn b_complex_expm<T: Float + Send>(c: &Ctx<'_, '_>, n: A<'_, '_>, a: A<'_, '_>, t: A<'_, '_>, out: A<'_, '_>, work: A<'_, '_>) -> PyResult<Ret> {
    let (n_v, a_v, t_v) = (c.size(n, "n")?, c.cin::<T>(a)?, c.real::<T>(t)?);
    let (oo, wo) = (c.cin::<T>(out)?, c.cin::<T>(work)?);
    let (ol, wl) = (oo.len(), wo.len());
    let (o, w, nn) = c.run(move || {
        let invalid = |name, reason| Error::InvalidInput { name, reason };
        if !(1..=rl::MAX_SUPER).contains(&n_v) {
            return Err(invalid("n", "is outside its range"));
        }
        let nn = n_v * n_v;
        if a_v.len() != nn {
            return Err(invalid("a", "has the wrong length"));
        }
        if a_v.iter().any(|z| !z.re.is_finite() || !z.im.is_finite()) {
            return Err(invalid("a", "each entry must be finite"));
        }
        if !t_v.is_finite() {
            return Err(invalid("t", "must be finite"));
        }
        if ol < nn {
            return Err(invalid("out", "is too short"));
        }
        if wl < 2 * nn {
            return Err(invalid("work", "is too short"));
        }
        let (mut o, mut w) = (zc::<T>(nn, nn), zc::<T>(2 * nn, 2 * nn));
        rl::complex_expm(n_v, &a_v, t_v, &mut o, &mut w)?;
        Ok((o, w, nn))
    })?;
    c.put_c(out, &oo, &o, nn)?;
    c.put_c(work, &wo, &w, 2 * nn)?;
    Ok(Ret::Nothing)
}
export!(complex_expm, complex_expm_f32, b_complex_expm, "complex_expm n:s a:I t:r out:O work:O", (n, a, t, out, work));

// ---- generator ----

/// `lindblad_rhs`.
fn b_lindblad_rhs<T: Float + Send>(c: &Ctx<'_, '_>, model: A<'_, '_>, rho: A<'_, '_>, out: A<'_, '_>, work: A<'_, '_>) -> PyResult<Ret> {
    let (m, r) = (c.model::<T>(model)?, c.cin::<T>(rho)?);
    let (oo, wo) = (c.cin::<T>(out)?, c.cin::<T>(work)?);
    let (ol, wl) = (oo.len(), wo.len());
    let (o, k) = c.run(move || {
        let md = m.get()?;
        cap(r.len(), 256, "rho")?;
        let (mut o, mut w) = (zc::<T>(ol, 256), zc::<T>(wl, 512));
        rl::lindblad_rhs(&md, &r, &mut o, &mut w)?;
        Ok((o, md.dim() * md.dim()))
    })?;
    c.put_c(out, &oo, &o, k)?;
    c.keep(work, &wo)?;
    Ok(Ret::Nothing)
}
export!(lindblad_rhs, lindblad_rhs_f32, b_lindblad_rhs, "lindblad_rhs model:M rho:I out:O work:O", (model, rho, out, work));

/// `liouvillian`.
fn b_liouvillian<T: Float + Send>(c: &Ctx<'_, '_>, model: A<'_, '_>, out: A<'_, '_>, work: A<'_, '_>) -> PyResult<Ret> {
    let m = c.model::<T>(model)?;
    let (oo, wo) = (c.cin::<T>(out)?, c.cin::<T>(work)?);
    let (ol, wl) = (oo.len(), wo.len());
    let (o, k) = c.run(move || {
        let md = m.get()?;
        let limit = if md.dim() <= 4 { 256 } else { 65536 };
        let (mut o, mut w) = (zc::<T>(ol, limit), zc::<T>(wl, 256));
        rl::liouvillian(&md, &mut o, &mut w)?;
        Ok((o, md.dim().pow(4)))
    })?;
    c.put_c(out, &oo, &o, k)?;
    c.keep(work, &wo)?;
    Ok(Ret::Nothing)
}
export!(liouvillian, liouvillian_f32, b_liouvillian, "liouvillian model:M out:O work:O", (model, out, work));

/// `effective_hamiltonian`.
fn b_effective_hamiltonian<T: Float + Send>(c: &Ctx<'_, '_>, model: A<'_, '_>, out: A<'_, '_>) -> PyResult<Ret> {
    let m = c.model::<T>(model)?;
    let oo = c.cin::<T>(out)?;
    let ol = oo.len();
    let (o, k) = c.run(move || {
        let md = m.get()?;
        let mut o = zc::<T>(ol, 256);
        rl::effective_hamiltonian(&md, &mut o)?;
        Ok((o, md.dim() * md.dim()))
    })?;
    c.put_c(out, &oo, &o, k)?;
    Ok(Ret::Nothing)
}
export!(effective_hamiltonian, effective_hamiltonian_f32, b_effective_hamiltonian, "effective_hamiltonian model:M out:O", (model, out));

// ---- adaptive ----

/// `evolve_adaptive`.
fn b_evolve_adaptive<T: Float + Send>(c: &Ctx<'_, '_>, model: A<'_, '_>, rho0: A<'_, '_>, t: A<'_, '_>, tol: A<'_, '_>, out: A<'_, '_>, work: A<'_, '_>) -> PyResult<Ret> {
    let (m, r) = (c.model::<T>(model)?, c.cin::<T>(rho0)?);
    let (t_v, tol_v) = (c.real::<T>(t)?, c.real::<T>(tol)?);
    let (oo, wo) = (c.cin::<T>(out)?, c.cin::<T>(work)?);
    let (ol, wl) = (oo.len(), wo.len());
    let (o, k, n) = c.run(move || {
        let md = m.get()?;
        cap(r.len(), 256, "rho0")?;
        let (mut o, mut w) = (zc::<T>(ol, 256), zc::<T>(wl, 3072));
        let n = rl::evolve_adaptive(&md, &r, t_v, tol_v, &mut o, &mut w)?;
        Ok((o, md.dim() * md.dim(), n))
    })?;
    c.put_c(out, &oo, &o, k)?;
    c.keep(work, &wo)?;
    Ok(Ret::Count(n))
}
export!(evolve_adaptive, evolve_adaptive_f32, b_evolve_adaptive, "evolve_adaptive model:M rho0:I t:r tol:r out:O work:O steps:u", (model, rho0, t, tol, out, work));

// ---- jumps ----

/// `normalize_ket`.
fn b_normalize_ket<T: Float + Send>(c: &Ctx<'_, '_>, d: A<'_, '_>, psi: A<'_, '_>, out: A<'_, '_>) -> PyResult<Ret> {
    let (d_v, p) = (c.size(d, "d")?, c.cin::<T>(psi)?);
    let oo = c.cin::<T>(out)?;
    let ol = oo.len();
    let (o, n) = c.run(move || {
        cap(p.len(), 16, "psi")?;
        let mut o = zc::<T>(ol, 16);
        let n = rl::normalize_ket(d_v, &p, &mut o)?;
        Ok((o, n))
    })?;
    c.put_c(out, &oo, &o, d_v)?;
    Ok(Ret::Real(n.to_f64()))
}
export!(normalize_ket, normalize_ket_f32, b_normalize_ket, "normalize_ket d:s psi:I out:O norm:v", (d, psi, out));

/// `jump_probabilities`.
fn b_jump_probabilities<T: Float + Send>(c: &Ctx<'_, '_>, model: A<'_, '_>, psi: A<'_, '_>, out: A<'_, '_>) -> PyResult<Ret> {
    let (m, p) = (c.model::<T>(model)?, c.cin::<T>(psi)?);
    let oo = c.rin::<T>(out)?;
    let ol = oo.len();
    let (o, k, s) = c.run(move || {
        let md = m.get()?;
        cap(p.len(), 16, "psi")?;
        let mut o = zr::<T>(ol, 4096);
        let s = rl::jump_probabilities(&md, &p, &mut o)?;
        Ok((o, md.jump_count(), s))
    })?;
    c.put_r(out, &oo, &o, k)?;
    Ok(Ret::Real(s.to_f64()))
}
export!(jump_probabilities, jump_probabilities_f32, b_jump_probabilities, "jump_probabilities model:M psi:I out:V total:v", (model, psi, out));

/// `apply_jump`.
fn b_apply_jump<T: Float + Send>(c: &Ctx<'_, '_>, model: A<'_, '_>, which: A<'_, '_>, psi: A<'_, '_>, out: A<'_, '_>) -> PyResult<Ret> {
    let (m, wh, p) = (c.model::<T>(model)?, c.size(which, "which")?, c.cin::<T>(psi)?);
    let oo = c.cin::<T>(out)?;
    let ol = oo.len();
    let (o, k) = c.run(move || {
        let md = m.get()?;
        cap(p.len(), 16, "psi")?;
        let mut o = zc::<T>(ol, 16);
        rl::apply_jump(&md, wh, &p, &mut o)?;
        Ok((o, md.dim()))
    })?;
    c.put_c(out, &oo, &o, k)?;
    Ok(Ret::Nothing)
}
export!(apply_jump, apply_jump_f32, b_apply_jump, "apply_jump model:M which:s psi:I out:O", (model, which, psi, out));

// ---- observe ----

/// `expectation`.
fn b_expectation<T: Float + Send>(c: &Ctx<'_, '_>, d: A<'_, '_>, op: A<'_, '_>, rho: A<'_, '_>) -> PyResult<Ret> {
    let (d_v, a, r) = (c.size(d, "d")?, c.cin::<T>(op)?, c.cin::<T>(rho)?);
    let z = c.run(move || {
        cap(a.len(), 256, "op")?;
        cap(r.len(), 256, "rho")?;
        rl::expectation(d_v, &a, &r)
    })?;
    Ok(cret(z))
}
export!(expectation, expectation_f32, b_expectation, "expectation d:s op:I rho:I out:o", (d, op, rho));

/// `trace_of`.
fn b_trace_of<T: Float + Send>(c: &Ctx<'_, '_>, d: A<'_, '_>, a: A<'_, '_>) -> PyResult<Ret> {
    let (d_v, m) = (c.size(d, "d")?, c.cin::<T>(a)?);
    let z = c.run(move || {
        cap(m.len(), 256, "a")?;
        rl::trace_of(d_v, &m)
    })?;
    Ok(cret(z))
}
export!(trace_of, trace_of_f32, b_trace_of, "trace_of d:s a:I out:o", (d, a));

/// `hermiticity_defect`.
fn b_hermiticity_defect<T: Float + Send>(c: &Ctx<'_, '_>, d: A<'_, '_>, a: A<'_, '_>) -> PyResult<Ret> {
    let (d_v, m) = (c.size(d, "d")?, c.cin::<T>(a)?);
    let v = c.run(move || {
        cap(m.len(), 256, "a")?;
        rl::hermiticity_defect(d_v, &m)
    })?;
    Ok(Ret::Real(v.to_f64()))
}
export!(hermiticity_defect, hermiticity_defect_f32, b_hermiticity_defect, "hermiticity_defect d:s a:I out:v", (d, a));

/// `purity_of`.
fn b_purity_of<T: Float + Send>(c: &Ctx<'_, '_>, d: A<'_, '_>, rho: A<'_, '_>) -> PyResult<Ret> {
    let (d_v, m) = (c.size(d, "d")?, c.cin::<T>(rho)?);
    let v = c.run(move || {
        cap(m.len(), 256, "rho")?;
        rl::purity_of(d_v, &m)
    })?;
    Ok(Ret::Real(v.to_f64()))
}
export!(purity_of, purity_of_f32, b_purity_of, "purity_of d:s rho:I out:v", (d, rho));

/// `hermitian_eigenvalues`.
fn b_hermitian_eigenvalues<T: Float + Send>(c: &Ctx<'_, '_>, d: A<'_, '_>, a: A<'_, '_>, out: A<'_, '_>, work: A<'_, '_>) -> PyResult<Ret> {
    let (d_v, m) = (c.size(d, "d")?, c.cin::<T>(a)?);
    let (oo, wo) = (c.rin::<T>(out)?, c.cin::<T>(work)?);
    let (ol, wl) = (oo.len(), wo.len());
    let o = c.run(move || {
        cap(m.len(), 256, "a")?;
        let (mut o, mut w) = (zr::<T>(ol, 16), zc::<T>(wl, 1024));
        rl::observe::hermitian_eigenvalues(d_v, &m, &mut o, &mut w)?;
        Ok(o)
    })?;
    c.put_r(out, &oo, &o, d_v)?;
    c.keep(work, &wo)?;
    Ok(Ret::Nothing)
}
export!(hermitian_eigenvalues, hermitian_eigenvalues_f32, b_hermitian_eigenvalues, "hermitian_eigenvalues d:s a:I out:V work:O", (d, a, out, work));

/// `von_neumann_entropy`.
fn b_von_neumann_entropy<T: Float + Send>(c: &Ctx<'_, '_>, d: A<'_, '_>, rho: A<'_, '_>, work: A<'_, '_>) -> PyResult<Ret> {
    let (d_v, m, wo) = (c.size(d, "d")?, c.cin::<T>(rho)?, c.cin::<T>(work)?);
    let wl = wo.len();
    let v = c.run(move || {
        cap(m.len(), 256, "rho")?;
        let mut w = zc::<T>(wl, 1024);
        rl::observe::von_neumann_entropy(d_v, &m, &mut w)
    })?;
    c.keep(work, &wo)?;
    Ok(Ret::Real(v.to_f64()))
}
export!(von_neumann_entropy, von_neumann_entropy_f32, b_von_neumann_entropy, "von_neumann_entropy d:s rho:I work:O out:v", (d, rho, work));

/// `trace_distance`.
fn b_trace_distance<T: Float + Send>(c: &Ctx<'_, '_>, d: A<'_, '_>, rho: A<'_, '_>, sigma: A<'_, '_>, work: A<'_, '_>) -> PyResult<Ret> {
    let (d_v, a, b) = (c.size(d, "d")?, c.cin::<T>(rho)?, c.cin::<T>(sigma)?);
    let wo = c.cin::<T>(work)?;
    let wl = wo.len();
    let v = c.run(move || {
        cap(a.len(), 256, "rho")?;
        cap(b.len(), 256, "sigma")?;
        let mut w = zc::<T>(wl, 1024);
        rl::observe::trace_distance(d_v, &a, &b, &mut w)
    })?;
    c.keep(work, &wo)?;
    Ok(Ret::Real(v.to_f64()))
}
export!(trace_distance, trace_distance_f32, b_trace_distance, "trace_distance d:s rho:I sigma:I work:O out:v", (d, rho, sigma, work));

/// `hermitian_eigensystem`; the C order is `d a work values vectors`.
fn b_hermitian_eigensystem<T: Float + Send>(c: &Ctx<'_, '_>, d: A<'_, '_>, a: A<'_, '_>, values: A<'_, '_>, vectors: A<'_, '_>, work: A<'_, '_>) -> PyResult<Ret> {
    let (d_v, m) = (c.size(d, "d")?, c.cin::<T>(a)?);
    let wo = c.cin::<T>(work)?;
    let (vo, xo) = (c.rin::<T>(values)?, c.cin::<T>(vectors)?);
    let (wl, vl, xl) = (wo.len(), vo.len(), xo.len());
    let (v, x) = c.run(move || {
        cap(m.len(), 256, "a")?;
        let (mut v, mut x, mut w) = (zr::<T>(vl, 16), zc::<T>(xl, 256), zc::<T>(wl, 1024));
        rl::observe::hermitian_eigensystem(d_v, &m, &mut v, &mut x, &mut w)?;
        Ok((v, x))
    })?;
    c.keep(work, &wo)?;
    c.put_r(values, &vo, &v, d_v)?;
    c.put_c(vectors, &xo, &x, d_v * d_v)?;
    Ok(Ret::Nothing)
}
export!(hermitian_eigensystem, hermitian_eigensystem_f32, b_hermitian_eigensystem, "hermitian_eigensystem d:s a:I work:O values:V vectors:O", (d, a, values, vectors, work));

/// `state_fidelity`.
fn b_state_fidelity<T: Float + Send>(c: &Ctx<'_, '_>, d: A<'_, '_>, rho: A<'_, '_>, sigma: A<'_, '_>, work: A<'_, '_>) -> PyResult<Ret> {
    let (d_v, a, b) = (c.size(d, "d")?, c.cin::<T>(rho)?, c.cin::<T>(sigma)?);
    let wo = c.cin::<T>(work)?;
    let wl = wo.len();
    let v = c.run(move || {
        cap(a.len(), 256, "rho")?;
        cap(b.len(), 256, "sigma")?;
        let mut w = zc::<T>(wl, 1024);
        rl::observe::state_fidelity(d_v, &a, &b, &mut w)
    })?;
    c.keep(work, &wo)?;
    Ok(Ret::Real(v.to_f64()))
}
export!(state_fidelity, state_fidelity_f32, b_state_fidelity, "state_fidelity d:s rho:I sigma:I work:O out:v", (d, rho, sigma, work));

// ---- operators ----

/// An operator `f(d, out)` with `d * d` entries written.
fn op_body<T: Float + Send>(c: &Ctx<'_, '_>, d: A<'_, '_>, out: A<'_, '_>, f: fn(usize, &mut [Complex<T>]) -> Result<(), Error>) -> PyResult<Ret> {
    let d_v = c.size(d, "d")?;
    let oo = c.cin::<T>(out)?;
    let ol = oo.len();
    let o = c.run(move || {
        let mut o = zc::<T>(ol, 256);
        f(d_v, &mut o)?;
        Ok(o)
    })?;
    c.put_c(out, &oo, &o, d_v * d_v)?;
    Ok(Ret::Nothing)
}

/// `destroy`.
fn b_destroy<T: Float + Send>(c: &Ctx<'_, '_>, d: A<'_, '_>, out: A<'_, '_>) -> PyResult<Ret> {
    op_body::<T>(c, d, out, rl::operators::destroy::<T>)
}
export!(destroy, destroy_f32, b_destroy, "destroy d:s out:O", (d, out));
/// `create`.
fn b_create<T: Float + Send>(c: &Ctx<'_, '_>, d: A<'_, '_>, out: A<'_, '_>) -> PyResult<Ret> {
    op_body::<T>(c, d, out, rl::operators::create::<T>)
}
export!(create, create_f32, b_create, "create d:s out:O", (d, out));
/// `number_operator`.
fn b_number_operator<T: Float + Send>(c: &Ctx<'_, '_>, d: A<'_, '_>, out: A<'_, '_>) -> PyResult<Ret> {
    op_body::<T>(c, d, out, rl::operators::number_operator::<T>)
}
export!(number_operator, number_operator_f32, b_number_operator, "number_operator d:s out:O", (d, out));
/// `spin_z`.
fn b_spin_z<T: Float + Send>(c: &Ctx<'_, '_>, d: A<'_, '_>, out: A<'_, '_>) -> PyResult<Ret> {
    op_body::<T>(c, d, out, rl::operators::spin_z::<T>)
}
export!(spin_z, spin_z_f32, b_spin_z, "spin_z d:s out:O", (d, out));
/// `spin_raise`.
fn b_spin_raise<T: Float + Send>(c: &Ctx<'_, '_>, d: A<'_, '_>, out: A<'_, '_>) -> PyResult<Ret> {
    op_body::<T>(c, d, out, rl::operators::spin_raise::<T>)
}
export!(spin_raise, spin_raise_f32, b_spin_raise, "spin_raise d:s out:O", (d, out));
/// `spin_lower`.
fn b_spin_lower<T: Float + Send>(c: &Ctx<'_, '_>, d: A<'_, '_>, out: A<'_, '_>) -> PyResult<Ret> {
    op_body::<T>(c, d, out, rl::operators::spin_lower::<T>)
}
export!(spin_lower, spin_lower_f32, b_spin_lower, "spin_lower d:s out:O", (d, out));
/// `spin_x`.
fn b_spin_x<T: Float + Send>(c: &Ctx<'_, '_>, d: A<'_, '_>, out: A<'_, '_>) -> PyResult<Ret> {
    op_body::<T>(c, d, out, rl::operators::spin_x::<T>)
}
export!(spin_x, spin_x_f32, b_spin_x, "spin_x d:s out:O", (d, out));
/// `spin_y`.
fn b_spin_y<T: Float + Send>(c: &Ctx<'_, '_>, d: A<'_, '_>, out: A<'_, '_>) -> PyResult<Ret> {
    op_body::<T>(c, d, out, rl::operators::spin_y::<T>)
}
export!(spin_y, spin_y_f32, b_spin_y, "spin_y d:s out:O", (d, out));

/// `thermal_state`.
fn b_thermal_state<T: Float + Send>(c: &Ctx<'_, '_>, d: A<'_, '_>, nbar: A<'_, '_>, out: A<'_, '_>) -> PyResult<Ret> {
    let (d_v, nb) = (c.size(d, "d")?, c.real::<T>(nbar)?);
    let oo = c.cin::<T>(out)?;
    let ol = oo.len();
    let o = c.run(move || {
        let mut o = zc::<T>(ol, 256);
        rl::operators::thermal_state(d_v, nb, &mut o)?;
        Ok(o)
    })?;
    c.put_c(out, &oo, &o, d_v * d_v)?;
    Ok(Ret::Nothing)
}
export!(thermal_state, thermal_state_f32, b_thermal_state, "thermal_state d:s nbar:r out:O", (d, nbar, out));

/// `coherent_ket`.
fn b_coherent_ket<T: Float + Send>(c: &Ctx<'_, '_>, d: A<'_, '_>, alpha: A<'_, '_>, out: A<'_, '_>) -> PyResult<Ret> {
    let (d_v, al) = (c.size(d, "d")?, c.one::<T>(alpha)?);
    let oo = c.cin::<T>(out)?;
    let ol = oo.len();
    let o = c.run(move || {
        let mut o = zc::<T>(ol, 16);
        rl::operators::coherent_ket(d_v, al, &mut o)?;
        Ok(o)
    })?;
    c.put_c(out, &oo, &o, d_v)?;
    Ok(Ret::Nothing)
}
export!(coherent_ket, coherent_ket_f32, b_coherent_ket, "coherent_ket d:s alpha:z out:O", (d, alpha, out));

// ---- propagate ----

/// `propagator`.
fn b_propagator<T: Float + Send>(c: &Ctx<'_, '_>, model: A<'_, '_>, t: A<'_, '_>, out: A<'_, '_>, work: A<'_, '_>) -> PyResult<Ret> {
    let (m, t_v) = (c.model::<T>(model)?, c.real::<T>(t)?);
    let (oo, wo) = (c.cin::<T>(out)?, c.cin::<T>(work)?);
    let (ol, wl) = (oo.len(), wo.len());
    let (o, k) = c.run(move || {
        let md = m.get()?;
        let (on, wn) = staged(md.dim(), ol);
        let (mut o, mut w) = (zc::<T>(ol, on), zc::<T>(wl, wn));
        rl::propagate::propagator(&md, t_v, &mut o, &mut w)?;
        Ok((o, md.dim().pow(4)))
    })?;
    c.put_c(out, &oo, &o, k)?;
    c.keep(work, &wo)?;
    Ok(Ret::Nothing)
}
export!(propagator, propagator_f32, b_propagator, "propagator model:M t:r out:O work:O", (model, t, out, work));

/// `evolve_exact`.
fn b_evolve_exact<T: Float + Send>(c: &Ctx<'_, '_>, model: A<'_, '_>, rho0: A<'_, '_>, t: A<'_, '_>, out: A<'_, '_>, work: A<'_, '_>) -> PyResult<Ret> {
    let (m, r, t_v) = (c.model::<T>(model)?, c.cin::<T>(rho0)?, c.real::<T>(t)?);
    let (oo, wo) = (c.cin::<T>(out)?, c.cin::<T>(work)?);
    let (ol, wl) = (oo.len(), wo.len());
    let (o, k) = c.run(move || {
        let md = m.get()?;
        cap(r.len(), 256, "rho0")?;
        let (on, wn) = staged(md.dim(), ol);
        let (mut o, mut w) = (zc::<T>(ol, on), zc::<T>(wl, wn));
        rl::propagate::evolve_exact(&md, &r, t_v, &mut o, &mut w)?;
        Ok((o, md.dim().pow(2)))
    })?;
    c.put_c(out, &oo, &o, k)?;
    c.keep(work, &wo)?;
    Ok(Ret::Nothing)
}
export!(evolve_exact, evolve_exact_f32, b_evolve_exact, "evolve_exact model:M rho0:I t:r out:O work:O", (model, rho0, t, out, work));

/// `two_time_correlation`.
fn b_two_time_correlation<T: Float + Send>(c: &Ctx<'_, '_>, model: A<'_, '_>, a: A<'_, '_>, b: A<'_, '_>, rho: A<'_, '_>, tau: A<'_, '_>, work: A<'_, '_>) -> PyResult<Ret> {
    let (m, av, bv, r) = (c.model::<T>(model)?, c.cin::<T>(a)?, c.cin::<T>(b)?, c.cin::<T>(rho)?);
    let (tau_v, wo) = (c.real::<T>(tau)?, c.cin::<T>(work)?);
    let wl = wo.len();
    let z = c.run(move || {
        let md = m.get()?;
        cap(av.len(), 256, "a")?;
        cap(bv.len(), 256, "b")?;
        cap(r.len(), 256, "rho")?;
        let (_, wn) = staged(md.dim(), 1);
        let mut w = zc::<T>(wl, wn);
        rl::propagate::two_time_correlation(&md, &av, &bv, &r, tau_v, &mut w)
    })?;
    c.keep(work, &wo)?;
    Ok(cret(z))
}
export!(two_time_correlation, two_time_correlation_f32, b_two_time_correlation, "two_time_correlation model:M a:I b:I rho:I tau:r work:O out:o", (model, a, b, rho, tau, work));

/// `correlation_series`.
fn b_correlation_series<T: Float + Send>(c: &Ctx<'_, '_>, model: A<'_, '_>, a: A<'_, '_>, b: A<'_, '_>, rho: A<'_, '_>, dtau: A<'_, '_>, out: A<'_, '_>, work: A<'_, '_>) -> PyResult<Ret> {
    let (m, av, bv, r) = (c.model::<T>(model)?, c.cin::<T>(a)?, c.cin::<T>(b)?, c.cin::<T>(rho)?);
    let dt = c.real::<T>(dtau)?;
    let (oo, wo) = (c.cin::<T>(out)?, c.cin::<T>(work)?);
    let (ol, wl) = (oo.len(), wo.len());
    let o = c.run(move || {
        let md = m.get()?;
        cap(av.len(), 256, "a")?;
        cap(bv.len(), 256, "b")?;
        cap(r.len(), 256, "rho")?;
        let (on, wn) = staged(md.dim(), ol);
        let (mut o, mut w) = (zc::<T>(ol, on), zc::<T>(wl, wn));
        rl::propagate::correlation_series(&md, &av, &bv, &r, dt, &mut o, &mut w)?;
        cap(ol, o.len(), "out")?;
        Ok(o)
    })?;
    c.put_c(out, &oo, &o, ol)?;
    c.keep(work, &wo)?;
    Ok(Ret::Nothing)
}
export!(correlation_series, correlation_series_f32, b_correlation_series, "correlation_series model:M a:I b:I rho:I dtau:r out:O work:O", (model, a, b, rho, dtau, out, work));

// ---- rk4 ----

/// `evolve_rk4`.
fn b_evolve_rk4<T: Float + Send>(c: &Ctx<'_, '_>, model: A<'_, '_>, rho0: A<'_, '_>, t: A<'_, '_>, steps: A<'_, '_>, out: A<'_, '_>, work: A<'_, '_>) -> PyResult<Ret> {
    let (m, r, t_v) = (c.model::<T>(model)?, c.cin::<T>(rho0)?, c.real::<T>(t)?);
    let st = c.size(steps, "steps")?;
    let (oo, wo) = (c.cin::<T>(out)?, c.cin::<T>(work)?);
    let (ol, wl) = (oo.len(), wo.len());
    let (o, k) = c.run(move || {
        let md = m.get()?;
        cap(r.len(), 256, "rho0")?;
        let (on, wn) = staged(md.dim(), ol);
        let (mut o, mut w) = (zc::<T>(ol, on), zc::<T>(wl, wn));
        rl::rk4::evolve_rk4(&md, &r, t_v, st, &mut o, &mut w)?;
        Ok((o, md.dim().pow(2)))
    })?;
    c.put_c(out, &oo, &o, k)?;
    c.keep(work, &wo)?;
    Ok(Ret::Nothing)
}
export!(evolve_rk4, evolve_rk4_f32, b_evolve_rk4, "evolve_rk4 model:M rho0:I t:r steps:s out:O work:O", (model, rho0, t, steps, out, work));

/// `evolve_rk4_driven`.
fn b_evolve_rk4_driven<T: Float + Send>(c: &Ctx<'_, '_>, model: A<'_, '_>, h1: A<'_, '_>, omega: A<'_, '_>, rho0: A<'_, '_>, t: A<'_, '_>, steps: A<'_, '_>, out: A<'_, '_>, work: A<'_, '_>) -> PyResult<Ret> {
    let (m, drive, om) = (c.model::<T>(model)?, c.cin::<T>(h1)?, c.real::<T>(omega)?);
    let (r, t_v, st) = (c.cin::<T>(rho0)?, c.real::<T>(t)?, c.size(steps, "steps")?);
    let (oo, wo) = (c.cin::<T>(out)?, c.cin::<T>(work)?);
    let (ol, wl) = (oo.len(), wo.len());
    let (o, k) = c.run(move || {
        let md = m.get()?;
        cap(drive.len(), 256, "h1")?;
        cap(r.len(), 256, "rho0")?;
        let (on, wn) = staged(md.dim(), ol);
        let (mut o, mut w) = (zc::<T>(ol, on), zc::<T>(wl, wn));
        rl::rk4::evolve_rk4_driven(&md, &drive, om, &r, t_v, st, &mut o, &mut w)?;
        Ok((o, md.dim().pow(2)))
    })?;
    c.put_c(out, &oo, &o, k)?;
    c.keep(work, &wo)?;
    Ok(Ret::Nothing)
}
export!(evolve_rk4_driven, evolve_rk4_driven_f32, b_evolve_rk4_driven, "evolve_rk4_driven model:M h1:I omega:r rho0:I t:r steps:s out:O work:O", (model, h1, omega, rho0, t, steps, out, work));

// ---- steady ----

/// `steady_state`.
fn b_steady_state<T: Float + Send>(c: &Ctx<'_, '_>, model: A<'_, '_>, out: A<'_, '_>, work: A<'_, '_>) -> PyResult<Ret> {
    let m = c.model::<T>(model)?;
    let (oo, wo) = (c.cin::<T>(out)?, c.cin::<T>(work)?);
    let (ol, wl) = (oo.len(), wo.len());
    let (o, k) = c.run(move || {
        let md = m.get()?;
        let (on, wn) = staged(md.dim(), ol);
        let (mut o, mut w) = (zc::<T>(ol, on), zc::<T>(wl, wn));
        rl::steady::steady_state(&md, &mut o, &mut w)?;
        Ok((o, md.dim().pow(2)))
    })?;
    c.put_c(out, &oo, &o, k)?;
    c.keep(work, &wo)?;
    Ok(Ret::Nothing)
}
export!(steady_state, steady_state_f32, b_steady_state, "steady_state model:M out:O work:O", (model, out, work));

// ---- trajectory ----

/// `no_jump_evolve`.
fn b_no_jump_evolve<T: Float + Send>(c: &Ctx<'_, '_>, model: A<'_, '_>, psi: A<'_, '_>, t: A<'_, '_>, out: A<'_, '_>, work: A<'_, '_>) -> PyResult<Ret> {
    let (m, p, t_v) = (c.model::<T>(model)?, c.cin::<T>(psi)?, c.real::<T>(t)?);
    let (oo, wo) = (c.cin::<T>(out)?, c.cin::<T>(work)?);
    let (ol, wl) = (oo.len(), wo.len());
    let (o, k, s) = c.run(move || {
        let md = m.get()?;
        cap(p.len(), 16, "psi")?;
        let (on, wn) = staged(md.dim(), ol);
        let (mut o, mut w) = (zc::<T>(ol, on), zc::<T>(wl, wn));
        let s = rl::trajectory::no_jump_evolve(&md, &p, t_v, &mut o, &mut w)?;
        Ok((o, md.dim(), s))
    })?;
    c.put_c(out, &oo, &o, k)?;
    c.keep(work, &wo)?;
    Ok(Ret::Real(s.to_f64()))
}
export!(no_jump_evolve, no_jump_evolve_f32, b_no_jump_evolve, "no_jump_evolve model:M psi:I t:r out:O work:O survival:v", (model, psi, t, out, work));

/// `jump_trajectory`.
fn b_jump_trajectory<T: Float + Send>(c: &Ctx<'_, '_>, model: A<'_, '_>, psi0: A<'_, '_>, t: A<'_, '_>, uniforms: A<'_, '_>, out: A<'_, '_>, work: A<'_, '_>) -> PyResult<Ret> {
    let (m, p, t_v) = (c.model::<T>(model)?, c.cin::<T>(psi0)?, c.real::<T>(t)?);
    let u = c.rin::<T>(uniforms)?;
    let (oo, wo) = (c.cin::<T>(out)?, c.cin::<T>(work)?);
    let (ol, wl) = (oo.len(), wo.len());
    let (o, k, n) = c.run(move || {
        let md = m.get()?;
        cap(p.len(), 16, "psi0")?;
        let (on, wn) = staged(md.dim(), ol);
        let (mut o, mut w) = (zc::<T>(ol, on), zc::<T>(wl, wn));
        let n = rl::trajectory::jump_trajectory(&md, &p, t_v, &u, &mut o, &mut w)?;
        Ok((o, md.dim(), n))
    })?;
    c.put_c(out, &oo, &o, k)?;
    c.keep(work, &wo)?;
    Ok(Ret::Count(n))
}
export!(jump_trajectory, jump_trajectory_f32, b_jump_trajectory, "jump_trajectory model:M psi0:I t:r uniforms:V out:O work:O count:u", (model, psi0, t, uniforms, out, work));

// ---- qubit ----

/// `qubit_relaxation`.
fn b_qubit_relaxation<T: Float + Send>(c: &Ctx<'_, '_>, gamma1: A<'_, '_>, gamma_phi: A<'_, '_>, omega: A<'_, '_>, rho0: A<'_, '_>, t: A<'_, '_>, out: A<'_, '_>) -> PyResult<Ret> {
    let (g1, gp, om) = (c.real::<T>(gamma1)?, c.real::<T>(gamma_phi)?, c.real::<T>(omega)?);
    let (r, t_v, oo) = (c.cin::<T>(rho0)?, c.real::<T>(t)?, c.cin::<T>(out)?);
    let ol = oo.len();
    let o = c.run(move || {
        cap(r.len(), 4, "rho0")?;
        let mut o = zc::<T>(ol, 4);
        rl::qubit::qubit_relaxation(g1, gp, om, &r, t_v, &mut o)?;
        Ok(o)
    })?;
    c.put_c(out, &oo, &o, 4)?;
    Ok(Ret::Nothing)
}
export!(qubit_relaxation, qubit_relaxation_f32, b_qubit_relaxation, "qubit_relaxation gamma1:r gamma_phi:r omega:r rho0:I t:r out:O", (gamma1, gamma_phi, omega, rho0, t, out));

/// `driven_qubit_steady_state`.
fn b_driven_qubit_steady_state<T: Float + Send>(c: &Ctx<'_, '_>, omega_rabi: A<'_, '_>, detuning: A<'_, '_>, gamma1: A<'_, '_>, gamma_phi: A<'_, '_>, out: A<'_, '_>) -> PyResult<Ret> {
    let (orb, det) = (c.real::<T>(omega_rabi)?, c.real::<T>(detuning)?);
    let (g1, gp, oo) = (c.real::<T>(gamma1)?, c.real::<T>(gamma_phi)?, c.cin::<T>(out)?);
    let ol = oo.len();
    let o = c.run(move || {
        let mut o = zc::<T>(ol, 4);
        rl::qubit::driven_qubit_steady_state(orb, det, g1, gp, &mut o)?;
        Ok(o)
    })?;
    c.put_c(out, &oo, &o, 4)?;
    Ok(Ret::Nothing)
}
export!(driven_qubit_steady_state, driven_qubit_steady_state_f32, b_driven_qubit_steady_state, "driven_qubit_steady_state omega_rabi:r detuning:r gamma1:r gamma_phi:r out:O", (omega_rabi, detuning, gamma1, gamma_phi, out));

/// `qubit_thermal_relaxation`.
fn b_qubit_thermal_relaxation<T: Float + Send>(c: &Ctx<'_, '_>, gamma1: A<'_, '_>, nbar: A<'_, '_>, gamma_phi: A<'_, '_>, omega: A<'_, '_>, rho0: A<'_, '_>, t: A<'_, '_>, out: A<'_, '_>) -> PyResult<Ret> {
    let (g1, nb, gp) = (c.real::<T>(gamma1)?, c.real::<T>(nbar)?, c.real::<T>(gamma_phi)?);
    let (om, r, t_v) = (c.real::<T>(omega)?, c.cin::<T>(rho0)?, c.real::<T>(t)?);
    let oo = c.cin::<T>(out)?;
    let ol = oo.len();
    let o = c.run(move || {
        cap(r.len(), 4, "rho0")?;
        let mut o = zc::<T>(ol, 4);
        rl::qubit::qubit_thermal_relaxation(g1, nb, gp, om, &r, t_v, &mut o)?;
        Ok(o)
    })?;
    c.put_c(out, &oo, &o, 4)?;
    Ok(Ret::Nothing)
}
export!(qubit_thermal_relaxation, qubit_thermal_relaxation_f32, b_qubit_thermal_relaxation, "qubit_thermal_relaxation gamma1:r nbar:r gamma_phi:r omega:r rho0:I t:r out:O", (gamma1, nbar, gamma_phi, omega, rho0, t, out));

/// `bloch_vector`.
fn b_bloch_vector<T: Float + Send>(c: &Ctx<'_, '_>, rho: A<'_, '_>, out: A<'_, '_>) -> PyResult<Ret> {
    let (r, oo) = (c.cin::<T>(rho)?, c.rin::<T>(out)?);
    let ol = oo.len();
    let o = c.run(move || {
        cap(r.len(), 4, "rho")?;
        let mut o = zr::<T>(ol, 3);
        rl::qubit::bloch_vector(&r, &mut o)?;
        Ok(o)
    })?;
    c.put_r(out, &oo, &o, 3)?;
    Ok(Ret::Nothing)
}
export!(bloch_vector, bloch_vector_f32, b_bloch_vector, "bloch_vector rho:I out:V", (rho, out));

/// `bloch_state`.
fn b_bloch_state<T: Float + Send>(c: &Ctx<'_, '_>, x: A<'_, '_>, y: A<'_, '_>, z: A<'_, '_>, out: A<'_, '_>) -> PyResult<Ret> {
    let (xv, yv, zv) = (c.real::<T>(x)?, c.real::<T>(y)?, c.real::<T>(z)?);
    let oo = c.cin::<T>(out)?;
    let ol = oo.len();
    let o = c.run(move || {
        let mut o = zc::<T>(ol, 4);
        rl::qubit::bloch_state(xv, yv, zv, &mut o)?;
        Ok(o)
    })?;
    c.put_c(out, &oo, &o, 4)?;
    Ok(Ret::Nothing)
}
export!(bloch_state, bloch_state_f32, b_bloch_state, "bloch_state x:r y:r z:r out:O", (x, y, z, out));

/// Add every public function, f64 and `_f32`, to the module.
pub(crate) fn add_all(module: &Bound<'_, PyModule>) -> PyResult<()> {
    macro_rules! add {
        ($($f:ident),* $(,)?) => { $( module.add_function(wrap_pyfunction!($f, module)?)?; )* };
    }
    add!(
        complex_expm, complex_expm_f32, lindblad_rhs, lindblad_rhs_f32, liouvillian, liouvillian_f32,
        effective_hamiltonian, effective_hamiltonian_f32, evolve_adaptive, evolve_adaptive_f32,
        normalize_ket, normalize_ket_f32, jump_probabilities, jump_probabilities_f32, apply_jump,
        apply_jump_f32, expectation, expectation_f32, trace_of, trace_of_f32, hermiticity_defect,
        hermiticity_defect_f32, purity_of, purity_of_f32, hermitian_eigenvalues,
        hermitian_eigenvalues_f32, von_neumann_entropy, von_neumann_entropy_f32, trace_distance,
        trace_distance_f32, hermitian_eigensystem, hermitian_eigensystem_f32, state_fidelity,
        state_fidelity_f32, destroy, destroy_f32, create, create_f32, number_operator,
        number_operator_f32, thermal_state, thermal_state_f32, coherent_ket, coherent_ket_f32,
        spin_z, spin_z_f32, spin_raise, spin_raise_f32, spin_lower, spin_lower_f32, spin_x,
        spin_x_f32, spin_y, spin_y_f32, propagator, propagator_f32, evolve_exact, evolve_exact_f32,
        two_time_correlation, two_time_correlation_f32, correlation_series, correlation_series_f32,
        evolve_rk4, evolve_rk4_f32, evolve_rk4_driven, evolve_rk4_driven_f32, steady_state,
        steady_state_f32, no_jump_evolve, no_jump_evolve_f32, jump_trajectory, jump_trajectory_f32,
        qubit_relaxation, qubit_relaxation_f32, driven_qubit_steady_state,
        driven_qubit_steady_state_f32, qubit_thermal_relaxation, qubit_thermal_relaxation_f32,
        bloch_vector, bloch_vector_f32, bloch_state, bloch_state_f32,
    );
    Ok(())
}
