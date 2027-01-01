//! Stateless C boundary for the Lindblad library.
#![cfg_attr(not(feature = "std"), no_std)]
use core::ffi::c_char;
mod number_forms;
pub use number_forms::*;
/// An exact signed C ratio; a zero denominator is rejected.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
#[rustfmt::skip]
pub struct RmRatio {
    #[doc = "Numerator."] pub num: i64,
    #[doc = "Denominator."] pub den: i64,
}
fn ratio_real(value: RmRatio) -> Option<f64> {
    use ricemath_lindblad::{ExactNumber, Fraction};
    let fraction = Fraction::new(i128::from(value.num), i128::from(value.den))?;
    if fraction.denom() == 1 {
        if let Ok(integer) = i64::try_from(fraction.numer()) {
            integer.to_f64()
        } else {
            u64::try_from(fraction.numer()).ok()?.to_f64()
        }
    } else {
        fraction.to_f64()
    }
}
use ricemath_lindblad::operators;
use ricemath_lindblad::{propagate, qubit, rk4, steady, trajectory};
#[rustfmt::skip]
use ricemath_lindblad::observe::{hermitian_eigensystem, hermitian_eigenvalues, state_fidelity, trace_distance, von_neumann_entropy};
#[rustfmt::skip]
use ricemath_lindblad::{Complex, Error, Float, MAX_SUPER, Model, apply_jump, complex_expm, effective_hamiltonian, evolve_adaptive, expectation, hermiticity_defect, jump_probabilities, lindblad_rhs, liouvillian, normalize_ket, purity_of, trace_of};
#[cfg(all(not(feature = "std"), target_os = "none"))]
#[panic_handler]
#[rustfmt::skip]
fn panic_handler(_: &core::panic::PanicInfo<'_>) -> ! { loop { core::hint::spin_loop(); } }
/// Successful call.
pub const RM_LINDBLAD_OK: i32 = 0;
/// Core `Error::InvalidInput`.
pub const RM_LINDBLAD_INVALID_INPUT: i32 = 1;
/// Core `Error::NoValue`.
pub const RM_LINDBLAD_NO_VALUE: i32 = 2;
/// A required pointer is null.
pub const RM_LINDBLAD_NULL_POINTER: i32 = 3;
/// An internal panic was caught.
pub const RM_LINDBLAD_PANIC: i32 = 4;
/// An unrecognized core error.
pub const RM_LINDBLAD_UNKNOWN_ERROR: i32 = 5;
/// Expected integer is present.
pub const RM_LINDBLAD_DETAIL_EXPECTED: u32 = 1;
/// Found integer is present.
pub const RM_LINDBLAD_DETAIL_FOUND: u32 = 2;
/// Index is present.
pub const RM_LINDBLAD_DETAIL_INDEX: u32 = 4;
/// Expected real value is present.
pub const RM_LINDBLAD_DETAIL_EXPECTED_VALUE: u32 = 8;
/// Found real value is present.
pub const RM_LINDBLAD_DETAIL_FOUND_VALUE: u32 = 16;
/// C complex value; unlike the core type, its field order is an ABI guarantee.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
#[rustfmt::skip]
pub struct RmLindbladComplex<T> {
    #[doc = "Real part."] pub re: T,
    #[doc = "Imaginary part."] pub im: T,
}
/// Caller-owned details; `set` identifies numeric fields present in the core error.
#[repr(C)]
#[derive(Debug)]
#[rustfmt::skip]
pub struct RmLindbladErrorDetail {
    #[doc = "Full return code."] pub code: i32,
    #[doc = "Presence flags."] pub set: u32,
    #[doc = "Expected count."] pub expected: u64,
    #[doc = "Found count."] pub found: u64,
    #[doc = "Entry index."] pub index: u64,
    #[doc = "Expected real value."] pub expected_value: f64,
    #[doc = "Found real value."] pub found_value: f64,
    #[doc = "Core field, or C argument name for a null pointer."] pub field: [c_char; 32],
    #[doc = "Null-terminated explanation."] pub reason: [c_char; 128],
}
#[rustfmt::skip]
const EMPTY: RmLindbladErrorDetail = RmLindbladErrorDetail { code: 0, set: 0, expected: 0,
    found: 0, index: 0, expected_value: 0.0, found_value: 0.0, field: [0; 32], reason: [0; 128] };
/// Stateless description of one failed call.
#[derive(Debug)]
#[rustfmt::skip]
pub struct Fault { code: i32, field: &'static str, reason: &'static str }
#[rustfmt::skip]
impl Fault {
    /// Materialize the caller-owned detail, with absent numeric fields zeroed.
    #[must_use]
    pub fn detail(&self) -> RmLindbladErrorDetail {
        RmLindbladErrorDetail { code: self.code, field: text(self.field), reason: text(self.reason),
            ..EMPTY }
    }
}
#[rustfmt::skip]
fn text<const N: usize>(s: &str) -> [c_char; N] {
    let mut result = [0; N];
    let mut end = s.len().min(N.saturating_sub(1));
    while !s.is_char_boundary(end) { end -= 1; }
    for (dst, b) in result.iter_mut().zip(s.bytes().take(end)) { *dst = c_char::from_ne_bytes([b]); }
    result
}
/// Encode an error using the first parameter whose aliases include its core name.
#[must_use]
#[rustfmt::skip]
pub fn error_code(e: &Error, params: &[&[&str]]) -> i32 { fault_of(e, params).code }
/// Preserve the core field and reason while mapping its argument position.
#[must_use]
#[rustfmt::skip]
pub fn fault_of(e: &Error, params: &[&[&str]]) -> Fault {
    match *e {
        Error::InvalidInput { name, reason } => Fault {
            code: positioned(1, params.iter().position(|p| p.contains(&name))), field: name, reason },
        Error::NoValue { reason } => Fault { code: 2, field: "", reason },
        _ => Fault { code: 5, field: "", reason: "unknown core error" },
    }
}
#[rustfmt::skip]
fn positioned(kind: i32, pos: Option<usize>) -> i32 {
    pos.and_then(|p| i32::try_from(p).ok()).and_then(|p| p.checked_add(1))
        .and_then(|p| p.checked_mul(256)).and_then(|p| p.checked_add(kind)).unwrap_or(kind)
}
#[rustfmt::skip]
fn run(checks: &[(bool, &'static str)], call: impl FnOnce() -> Result<(), Fault>) -> Result<(), Fault> {
    if let Some((p, (_, name))) = checks.iter().enumerate().find(|(_, (bad, _))| *bad) {
        return Err(Fault { code: positioned(3, Some(p)), field: name, reason: "the pointer is null" });
    }
    #[cfg(feature = "std")]
    { std::panic::catch_unwind(core::panic::AssertUnwindSafe(call)).unwrap_or(Err(Fault {
        code: 4, field: "", reason: "the library had an internal error" })) }
    #[cfg(not(feature = "std"))]
    { call() }
}
#[rustfmt::skip]
unsafe fn put<T>(out: *mut T, value: T) {
    // SAFETY: the boundary contract provides a live, aligned writable output.
    unsafe { out.write(value); }
}
#[rustfmt::skip]
unsafe fn finish(result: Result<(), Fault>, detail: *mut RmLindbladErrorDetail) -> i32 {
    let d = result.map_or_else(|e| e.detail(), |()| EMPTY);
    let code = d.code;
    if !detail.is_null() {
        // SAFETY: non-null detail is a separate aligned writable struct by the contract.
        unsafe { put(detail, d); }
    }
    code
}
/// Argument rules of every C function. `f64` is `double`; the generic float type gives an f64 function and an `_f32` twin with `float`; integers keep their width (`u64` is `uint64_t`, `i64` `int64_t`, `usize` `size_t`, `u32` `uint32_t`); `bool` is `int32_t` 0 or 1; a slice is a pointer and a `size_t` length (an empty slice is a pointer that is not null with length 0); a result struct is a `#[repr(C)]` mirror with a `From` of the core struct; an `Option` result is the value and an `int32_t` flag; a `Vec` result is a caller buffer, its capacity and a written count; a callback is a C function pointer with a `void *ctx`; an enum without data is an `int32_t` code.
/// Kinds here: `size`, `real`, `complex` (by value), `input`/`output` (complex), `rin`/`rout` (real pointer; a scalar result is a `rout` of one value) and `sout` (a `size_t` result).
#[rustfmt::skip]
macro_rules! abi {
    (complex, $t:ty) => { RmLindbladComplex<$t> };
    (size, $t:ty) => { usize }; (real, $t:ty) => { $t }; (input, $t:ty) => { *const RmLindbladComplex<$t> }; (output, $t:ty) => { *mut RmLindbladComplex<$t> };
    (rin, $t:ty) => { *const $t }; (rout, $t:ty) => { *mut $t }; (sout, $t:ty) => { *mut usize };
}
#[rustfmt::skip]
macro_rules! null {
    ($p:ident, complex) => { false };
    ($p:ident, size) => { false }; ($p:ident, real) => { false }; ($p:ident, input) => { $p.is_null() }; ($p:ident, output) => { $p.is_null() };
    ($p:ident, rin) => { $p.is_null() }; ($p:ident, rout) => { $p.is_null() }; ($p:ident, sout) => { $p.is_null() };
}
#[rustfmt::skip]
macro_rules! names { ($p:ident) => { &[stringify!($p)] }; }
fn invoke(f: impl FnOnce() -> Result<(), Error>) -> Result<(), Error> {
    f()
}
macro_rules! export {
    ($doc:literal, $f:ident, $g:ident, ($($p:ident: $kind:ident),*), $body:expr) => {
        #[doc = concat!($doc, "\n\n# Safety\nNon-null pointers must be aligned and valid for their stated counts; inputs must be initialized. Buffers and detail must be disjoint. Null detail is allowed. Large matrices require at least 16 MiB of stack.")]
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f($($p: abi!($kind, f64)),*, detail: *mut RmLindbladErrorDetail) -> i32 {
            let result = run(&[$((null!($p, $kind), stringify!($p))),*], || {
                let params: &[&[&str]] = &[$(names!($p)),*];
                invoke(|| $body).map_err(|e| fault_of(&e, params))
            });
            // SAFETY: detail is null or satisfies the documented boundary contract.
            unsafe { finish(result, detail) }
        }
        #[doc = concat!($doc, "\n\n# Safety\nNon-null pointers must be aligned and valid for their stated counts; inputs must be initialized. Buffers and detail must be disjoint. Null detail is allowed. Large matrices require at least 16 MiB of stack.")]
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $g($($p: abi!($kind, f32)),*, detail: *mut RmLindbladErrorDetail) -> i32 {
            let result = run(&[$((null!($p, $kind), stringify!($p))),*], || {
                let params: &[&[&str]] = &[$(names!($p)),*];
                invoke(|| $body).map_err(|e| fault_of(&e, params))
            });
            // SAFETY: detail is null or satisfies the documented boundary contract.
            unsafe { finish(result, detail) }
        }
    };
}
/// Return the low-byte error kind.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub extern "C" fn rm_lindblad_error_kind(code: i32) -> i32 { code & 255 }
/// Return a static null-terminated kind name.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub extern "C" fn rm_lindblad_error_kind_name(code: i32) -> *const c_char {
    match rm_lindblad_error_kind(code) {
        0 => c"ok", 1 => c"invalid_input", 2 => c"no_value", 3 => c"null_pointer",
        4 => c"panic", 5 => c"unknown_error", _ => c"unknown",
    }.as_ptr()
}
static VERSION: [c_char; ricemath_lindblad::VERSION.len() + 1] = text_version();
#[rustfmt::skip]
const fn text_version() -> [c_char; ricemath_lindblad::VERSION.len() + 1] {
    let mut v = [0; ricemath_lindblad::VERSION.len() + 1];
    let mut dst: &mut [c_char] = &mut v;
    let mut src = ricemath_lindblad::VERSION.as_bytes();
    while let (Some((d, dt)), Some((s, st))) = (dst.split_first_mut(), src.split_first()) {
        *d = c_char::from_ne_bytes([*s]); dst = dt; src = st;
    }
    v
}
/// Return the static null-terminated core version.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub extern "C" fn rm_lindblad_version() -> *const c_char { VERSION.as_ptr() }
#[derive(Clone, Copy)]
#[rustfmt::skip]
struct Expm<T> { n: usize, a: *const RmLindbladComplex<T>, t: T,
    out: *mut RmLindbladComplex<T>, work: *mut RmLindbladComplex<T> }
// Distinct non-inlined capacities avoid a maximum-size stack frame for small inputs.
#[inline(never)]
#[rustfmt::skip]
unsafe fn expm_buffer<T: Float, const N: usize, const W: usize>(c: &Expm<T>) -> Result<(), Error> {
    let mut a = [Complex::zero(); N];
    let mut out = [Complex::zero(); N];
    let mut work = [Complex::zero(); W];
    let nn = c.n * c.n;
    for (i, z) in a.iter_mut().take(nn).enumerate() {
        // SAFETY: p is within the validated input buffer.
        let v = unsafe { c.a.wrapping_add(i).read() };
        *z = Complex::new(v.re, v.im);
    }
    complex_expm(c.n, a.get(..nn).unwrap_or(&[]), c.t, &mut out, &mut work)?;
    for (ptr, values, count) in [(c.out, out.as_slice(), nn), (c.work, work.as_slice(), 2 * nn)] {
        for (i, z) in values.iter().take(count).enumerate() {
            // SAFETY: every output entry is in its validated disjoint buffer, after success.
            unsafe { put(ptr.wrapping_add(i), RmLindbladComplex { re: z.re, im: z.im }); }
        }
    }
    Ok(())
}
#[rustfmt::skip]
unsafe fn expm<T: Float>(c: Expm<T>, a_len: usize, out_len: usize, work_len: usize) -> Result<(), Error> {
    let invalid = |name, reason| Error::InvalidInput { name, reason };
    if !(1..=MAX_SUPER).contains(&c.n) { return Err(invalid("n", "is outside its range")); }
    let nn = c.n * c.n;
    if a_len != nn { return Err(invalid("a", "has the wrong length")); }
    // SAFETY: a is non-null and valid for a_len entries by the boundary contract.
    let a = unsafe { core::slice::from_raw_parts(c.a, a_len) };
    if a.iter().any(|z| !z.re.is_finite() || !z.im.is_finite()) { return Err(invalid("a", "each entry must be finite")); }
    if !c.t.is_finite() { return Err(invalid("t", "must be finite")); }
    if out_len < nn { return Err(invalid("out", "is too short")); }
    if work_len < 2 * nn { return Err(invalid("work", "is too short")); }
    let f = match nn {
        1..=16 => expm_buffer::<T, 16, 32>, 17..=256 => expm_buffer::<T, 256, 512>,
        257..=4096 => expm_buffer::<T, 4096, 8192>, _ => expm_buffer::<T, 65536, 131_072>,
    };
    // SAFETY: all dimensions and lengths are checked; the caller supplies valid buffers.
    unsafe { f(&c) }
}
export!("Compute exp(t A); t has the inverse unit of A.", rm_lindblad_complex_expm, rm_lindblad_complex_expm_f32, (n: size, a: input, a_len: size, t: real, out: output, out_len: size, work: output, work_len: size), {
    // SAFETY: run has checked null pointers; remaining obligations are the C contract.
    unsafe { expm(Expm { n, a, t, out, work }, a_len, out_len, work_len) }
});
// Core complex numbers have no fixed layout, so each call copies through bounded stack buffers.
#[rustfmt::skip]
struct Buf<T, const N: usize> { v: [Complex<T>; N], n: usize }
#[rustfmt::skip]
impl<T: Float, const N: usize> Buf<T, N> {
    fn blank(len: usize) -> Self { Self { v: [Complex::zero(); N], n: len.min(N) } }
    fn s(&self) -> &[Complex<T>] { self.v.get(..self.n).unwrap_or(&[]) }
    fn m(&mut self) -> &mut [Complex<T>] { self.v.get_mut(..self.n).unwrap_or(&mut []) }
}
#[rustfmt::skip]
fn zeros<T: Float, const N: usize>() -> [T; N] { [T::ZERO; N] }
#[rustfmt::skip]
unsafe fn load<T: Float, const N: usize>(p: *const RmLindbladComplex<T>, len: usize, name: &'static str) -> Result<Buf<T, N>, Error> {
    if len > N { return Err(Error::InvalidInput { name, reason: "is too long" }); }
    let mut b = Buf::<T, N>::blank(len);
    for (i, z) in b.v.iter_mut().take(len).enumerate() {
        // SAFETY: the boundary contract gives len readable entries at p.
        let v = unsafe { p.wrapping_add(i).read() };
        *z = Complex::new(v.re, v.im);
    }
    Ok(b)
}
#[rustfmt::skip]
unsafe fn store<T: Float>(p: *mut RmLindbladComplex<T>, b: &[Complex<T>], count: usize) {
    for (i, z) in b.iter().take(count).enumerate() {
        // SAFETY: after success, each of the first count entries is in the caller buffer.
        unsafe { put(p.wrapping_add(i), RmLindbladComplex { re: z.re, im: z.im }); }
    }
}
#[rustfmt::skip]
unsafe fn rload<T: Float, const N: usize>(p: *const T, len: usize, name: &'static str) -> Result<[T; N], Error> {
    if len > N { return Err(Error::InvalidInput { name, reason: "is too long" }); }
    let mut b = zeros::<T, N>();
    for (i, z) in b.iter_mut().take(len).enumerate() {
        // SAFETY: the boundary contract gives len readable entries at p.
        *z = unsafe { p.wrapping_add(i).read() };
    }
    Ok(b)
}
#[rustfmt::skip]
unsafe fn rstore<T: Copy>(p: *mut T, b: &[T], count: usize) {
    for (i, z) in b.iter().take(count).enumerate() {
        // SAFETY: after success, each of the first count entries is in the caller buffer.
        unsafe { put(p.wrapping_add(i), *z); }
    }
}
#[rustfmt::skip]
macro_rules! ld { ($p:ident, $l:ident, $n:literal) => {
    // SAFETY: the pointer is non-null (checked by run) and valid for its length (C contract).
    unsafe { load::<_, $n>($p, $l, stringify!($p)) }? }; }
#[rustfmt::skip]
macro_rules! st { ($p:ident, $b:expr, $c:expr) => {
    // SAFETY: the pointer is non-null and valid for the written count (C contract).
    unsafe { store($p, $b, $c) } }; }
#[rustfmt::skip]
macro_rules! rst { ($p:ident, $b:expr, $c:expr) => {
    // SAFETY: the pointer is non-null and valid for the written count (C contract).
    unsafe { rstore($p, $b, $c) } }; }
#[rustfmt::skip]
macro_rules! pt { ($p:ident, $v:expr) => {
    // SAFETY: the result pointer is non-null and valid for one value (C contract).
    unsafe { put($p, $v) } }; }
#[rustfmt::skip]
macro_rules! mdl { ($d:ident, $h:ident, $hl:ident, $j:ident, $jl:ident, $r:ident, $rl:ident) => { Mdl { d: $d, h: $h, hl: $hl, j: $j, jl: $jl, r: $r, rl: $rl } }; }
#[derive(Clone, Copy)]
#[rustfmt::skip]
struct Mdl<T> { d: usize, h: *const RmLindbladComplex<T>, hl: usize, j: *const RmLindbladComplex<T>,
    jl: usize, r: *const T, rl: usize }
// A model holds at most 256 Hamiltonian entries and 4096 jump entries or rates.
#[rustfmt::skip]
fn with_model<T: Float, R>(c: Mdl<T>, f: impl FnOnce(&Model<'_, T>) -> Result<R, Error>) -> Result<R, Error> {
    // SAFETY: run has checked null pointers; each length is the C contract.
    let h = unsafe { load::<T, 256>(c.h, c.hl, "h") }?;
    // SAFETY: as above.
    let j = unsafe { load::<T, 4096>(c.j, c.jl, "jumps") }?;
    // SAFETY: as above.
    let r = unsafe { rload::<T, 4096>(c.r, c.rl, "rates") }?;
    f(&Model::new(c.d, h.s(), j.s(), r.get(..c.rl).unwrap_or(&[]))?)
}
#[inline(never)]
#[rustfmt::skip]
fn liou<T: Float, const N: usize>(m: &Model<'_, T>, out: *mut RmLindbladComplex<T>, ol: usize, wl: usize) -> Result<(), Error> {
    let (mut o, mut w) = (Buf::<T, N>::blank(ol), Buf::<T, 256>::blank(wl));
    liouvillian(m, o.m(), w.m())?; st!(out, o.s(), m.dim().pow(4)); Ok(())
}
export!("Evaluate the Lindblad right-hand side for the model and state rho.", rm_lindblad_lindblad_rhs, rm_lindblad_lindblad_rhs_f32,
    (d: size, h: input, h_len: size, jumps: input, jumps_len: size, rates: rin, rates_len: size, rho: input, rho_len: size, out: output, out_len: size, work: output, work_len: size), {
    with_model(mdl!(d, h, h_len, jumps, jumps_len, rates, rates_len), |m| {
        let (r, mut o, mut w) = (ld!(rho, rho_len, 256), Buf::<_, 256>::blank(out_len), Buf::<_, 512>::blank(work_len));
        lindblad_rhs(m, r.s(), o.m(), w.m())?; st!(out, o.s(), m.dim() * m.dim()); Ok(())
    })
});
export!("Write the Liouvillian of the model; out has d^4 entries.", rm_lindblad_liouvillian, rm_lindblad_liouvillian_f32,
    (d: size, h: input, h_len: size, jumps: input, jumps_len: size, rates: rin, rates_len: size, out: output, out_len: size, work: output, work_len: size), {
    with_model(mdl!(d, h, h_len, jumps, jumps_len, rates, rates_len), |m| {
        if m.dim() <= 4 { liou::<_, 256>(m, out, out_len, work_len) } else { liou::<_, 65536>(m, out, out_len, work_len) }
    })
});
export!("Write the effective non-Hermitian Hamiltonian of the model.", rm_lindblad_effective_hamiltonian, rm_lindblad_effective_hamiltonian_f32,
    (d: size, h: input, h_len: size, jumps: input, jumps_len: size, rates: rin, rates_len: size, out: output, out_len: size), {
    with_model(mdl!(d, h, h_len, jumps, jumps_len, rates, rates_len), |m| {
        let mut o = Buf::<_, 256>::blank(out_len);
        effective_hamiltonian(m, o.m())?; st!(out, o.s(), m.dim() * m.dim()); Ok(())
    })
});
export!("Integrate rho0 to time t with step control; steps gets the accepted step count.", rm_lindblad_evolve_adaptive, rm_lindblad_evolve_adaptive_f32,
    (d: size, h: input, h_len: size, jumps: input, jumps_len: size, rates: rin, rates_len: size, rho0: input, rho0_len: size, t: real, tol: real, out: output, out_len: size, work: output, work_len: size, steps: sout), {
    with_model(mdl!(d, h, h_len, jumps, jumps_len, rates, rates_len), |m| {
        let (r, mut o, mut w) = (ld!(rho0, rho0_len, 256), Buf::<_, 256>::blank(out_len), Buf::<_, 3072>::blank(work_len));
        let n = evolve_adaptive(m, r.s(), t, tol, o.m(), w.m())?;
        st!(out, o.s(), m.dim() * m.dim()); pt!(steps, n); Ok(())
    })
});
export!("Write psi / |psi| and its norm.", rm_lindblad_normalize_ket, rm_lindblad_normalize_ket_f32,
    (d: size, psi: input, psi_len: size, out: output, out_len: size, norm: rout), {
    let (p, mut o) = (ld!(psi, psi_len, 16), Buf::<_, 16>::blank(out_len));
    let n = normalize_ket(d, p.s(), o.m())?; st!(out, o.s(), d); pt!(norm, n); Ok(())
});
export!("Write the jump rates (one per operator) and their sum.", rm_lindblad_jump_probabilities, rm_lindblad_jump_probabilities_f32,
    (d: size, h: input, h_len: size, jumps: input, jumps_len: size, rates: rin, rates_len: size, psi: input, psi_len: size, out: rout, out_len: size, total: rout), {
    with_model(mdl!(d, h, h_len, jumps, jumps_len, rates, rates_len), |m| {
        let (p, mut o) = (ld!(psi, psi_len, 16), zeros::<_, 4096>());
        let s = jump_probabilities(m, p.s(), o.get_mut(..out_len.min(4096)).unwrap_or(&mut []))?;
        rst!(out, &o, m.jump_count()); pt!(total, s); Ok(())
    })
});
export!("Write the normalized state after jump `which`.", rm_lindblad_apply_jump, rm_lindblad_apply_jump_f32,
    (d: size, h: input, h_len: size, jumps: input, jumps_len: size, rates: rin, rates_len: size, which: size, psi: input, psi_len: size, out: output, out_len: size), {
    with_model(mdl!(d, h, h_len, jumps, jumps_len, rates, rates_len), |m| {
        let (p, mut o) = (ld!(psi, psi_len, 16), Buf::<_, 16>::blank(out_len));
        apply_jump(m, which, p.s(), o.m())?; st!(out, o.s(), m.dim()); Ok(())
    })
});
export!("Write Tr(op rho).", rm_lindblad_expectation, rm_lindblad_expectation_f32,
    (d: size, op: input, op_len: size, rho: input, rho_len: size, out: output), {
    let (a, r) = (ld!(op, op_len, 256), ld!(rho, rho_len, 256));
    st!(out, &[expectation(d, a.s(), r.s())?], 1); Ok(())
});
export!("Write the trace of a.", rm_lindblad_trace_of, rm_lindblad_trace_of_f32, (d: size, a: input, a_len: size, out: output), {
    let m = ld!(a, a_len, 256); st!(out, &[trace_of(d, m.s())?], 1); Ok(())
});
export!("Write the largest entry of |a - a^H|.", rm_lindblad_hermiticity_defect, rm_lindblad_hermiticity_defect_f32, (d: size, a: input, a_len: size, out: rout), {
    let m = ld!(a, a_len, 256); pt!(out, hermiticity_defect(d, m.s())?); Ok(())
});
export!("Write the purity Re Tr(rho rho).", rm_lindblad_purity_of, rm_lindblad_purity_of_f32, (d: size, rho: input, rho_len: size, out: rout), {
    let m = ld!(rho, rho_len, 256); pt!(out, purity_of(d, m.s())?); Ok(())
});
export!("Write the d ascending eigenvalues of a Hermitian matrix.", rm_lindblad_hermitian_eigenvalues, rm_lindblad_hermitian_eigenvalues_f32,
    (d: size, a: input, a_len: size, out: rout, out_len: size, work: output, work_len: size), {
    let (m, mut v, mut w) = (ld!(a, a_len, 256), zeros::<_, 16>(), Buf::<_, 1024>::blank(work_len));
    hermitian_eigenvalues(d, m.s(), v.get_mut(..out_len.min(16)).unwrap_or(&mut []), w.m())?; rst!(out, &v, d); Ok(())
});
export!("Write the von Neumann entropy of rho.", rm_lindblad_von_neumann_entropy, rm_lindblad_von_neumann_entropy_f32,
    (d: size, rho: input, rho_len: size, work: output, work_len: size, out: rout), {
    let (m, mut w) = (ld!(rho, rho_len, 256), Buf::<_, 1024>::blank(work_len));
    pt!(out, von_neumann_entropy(d, m.s(), w.m())?); Ok(())
});
export!("Write the trace distance of two states.", rm_lindblad_trace_distance, rm_lindblad_trace_distance_f32,
    (d: size, rho: input, rho_len: size, sigma: input, sigma_len: size, work: output, work_len: size, out: rout), {
    let (a, b, mut w) = (ld!(rho, rho_len, 256), ld!(sigma, sigma_len, 256), Buf::<_, 1024>::blank(work_len));
    pt!(out, trace_distance(d, a.s(), b.s(), w.m())?); Ok(())
});
export!("Write the eigenvalues and eigenvectors (columns) of a Hermitian matrix.", rm_lindblad_hermitian_eigensystem, rm_lindblad_hermitian_eigensystem_f32,
    (d: size, a: input, a_len: size, work: output, work_len: size, values: rout, values_len: size, vectors: output, vectors_len: size), {
    let (m, mut v, mut x, mut w) = (ld!(a, a_len, 256), zeros::<_, 16>(), Buf::<_, 256>::blank(vectors_len), Buf::<_, 1024>::blank(work_len));
    hermitian_eigensystem(d, m.s(), v.get_mut(..values_len.min(16)).unwrap_or(&mut []), x.m(), w.m())?;
    rst!(values, &v, d); st!(vectors, x.s(), d * d); Ok(())
});
export!("Write the fidelity of two states.", rm_lindblad_state_fidelity, rm_lindblad_state_fidelity_f32,
    (d: size, rho: input, rho_len: size, sigma: input, sigma_len: size, work: output, work_len: size, out: rout), {
    let (a, b, mut w) = (ld!(rho, rho_len, 256), ld!(sigma, sigma_len, 256), Buf::<_, 1024>::blank(work_len));
    pt!(out, state_fidelity(d, a.s(), b.s(), w.m())?); Ok(())
});
export!("Write the oscillator annihilation operator.", rm_lindblad_destroy, rm_lindblad_destroy_f32,
    (d: size, out: output, out_len: size), {
    let mut o = Buf::<_, 256>::blank(out_len);
    operators::destroy(d, o.m())?; st!(out, o.s(), d * d); Ok(())
});
export!("Write the oscillator creation operator.", rm_lindblad_create, rm_lindblad_create_f32,
    (d: size, out: output, out_len: size), {
    let mut o = Buf::<_, 256>::blank(out_len);
    operators::create(d, o.m())?; st!(out, o.s(), d * d); Ok(())
});
export!("Write the oscillator number operator.", rm_lindblad_number_operator, rm_lindblad_number_operator_f32,
    (d: size, out: output, out_len: size), {
    let mut o = Buf::<_, 256>::blank(out_len);
    operators::number_operator(d, o.m())?; st!(out, o.s(), d * d); Ok(())
});
export!("Write a normalized truncated thermal state.", rm_lindblad_thermal_state, rm_lindblad_thermal_state_f32,
    (d: size, nbar: real, out: output, out_len: size), {
    let mut o = Buf::<_, 256>::blank(out_len);
    operators::thermal_state(d, nbar, o.m())?; st!(out, o.s(), d * d); Ok(())
});
export!("Write a normalized truncated coherent ket.", rm_lindblad_coherent_ket, rm_lindblad_coherent_ket_f32,
    (d: size, alpha: complex, out: output, out_len: size), {
    let mut o = Buf::<_, 16>::blank(out_len);
    operators::coherent_ket(d, Complex::new(alpha.re, alpha.im), o.m())?; st!(out, o.s(), d); Ok(())
});
export!("Write J_z in ascending magnetic order.", rm_lindblad_spin_z, rm_lindblad_spin_z_f32,
    (d: size, out: output, out_len: size), {
    let mut o = Buf::<_, 256>::blank(out_len);
    operators::spin_z(d, o.m())?; st!(out, o.s(), d * d); Ok(())
});
export!("Write J_+ in ascending magnetic order.", rm_lindblad_spin_raise, rm_lindblad_spin_raise_f32,
    (d: size, out: output, out_len: size), {
    let mut o = Buf::<_, 256>::blank(out_len);
    operators::spin_raise(d, o.m())?; st!(out, o.s(), d * d); Ok(())
});
export!("Write J_- in ascending magnetic order.", rm_lindblad_spin_lower, rm_lindblad_spin_lower_f32,
    (d: size, out: output, out_len: size), {
    let mut o = Buf::<_, 256>::blank(out_len);
    operators::spin_lower(d, o.m())?; st!(out, o.s(), d * d); Ok(())
});
export!("Write J_x in ascending magnetic order.", rm_lindblad_spin_x, rm_lindblad_spin_x_f32,
    (d: size, out: output, out_len: size), {
    let mut o = Buf::<_, 256>::blank(out_len);
    operators::spin_x(d, o.m())?; st!(out, o.s(), d * d); Ok(())
});
export!("Write J_y in ascending magnetic order.", rm_lindblad_spin_y, rm_lindblad_spin_y_f32,
    (d: size, out: output, out_len: size), {
    let mut o = Buf::<_, 256>::blank(out_len);
    operators::spin_y(d, o.m())?; st!(out, o.s(), d * d); Ok(())
});
#[cfg(all(test, not(feature = "std")))]
extern crate std;
// Keep large propagation buffers out of the stack frames used for small models.
#[inline(never)]
#[rustfmt::skip]
fn staged<T: Float, const N: usize, const W: usize>(ol: usize, wl: usize,
    f: impl FnOnce(&mut [Complex<T>], &mut [Complex<T>]) -> Result<(), Error>) -> Result<(), Error> {
    let mut o = [Complex::zero(); N];
    let mut w = [Complex::zero(); W];
    f(o.get_mut(..ol.min(N)).unwrap_or(&mut []), w.get_mut(..wl.min(W)).unwrap_or(&mut []))
}
#[rustfmt::skip]
macro_rules! stage {
    ($d:expr, $ol:expr, $wl:expr, $f:expr) => {
        if $d <= 4 && $ol <= 256 { staged::<_, 256, 1056>($ol, $wl, $f) }
        else { staged::<_, 65536, 262656>($ol, $wl, $f) }
    };
}
export!("Call core propagator; scratch is caller-owned and outputs are written on success.", rm_lindblad_propagator, rm_lindblad_propagator_f32,
    (d: size, h: input, h_len: size, jumps: input, jumps_len: size, rates: rin, rates_len: size, t: real, out: output, out_len: size, work: output, work_len: size), {
    with_model(mdl!(d, h, h_len, jumps, jumps_len, rates, rates_len), |m| {
        stage!(m.dim(), out_len, work_len, |o, w| { propagate::propagator(m, t, o, w)?; st!(out, o, m.dim().pow(4)); Ok(()) })
    })
});
export!("Call core evolve_exact; scratch is caller-owned and outputs are written on success.", rm_lindblad_evolve_exact, rm_lindblad_evolve_exact_f32,
    (d: size, h: input, h_len: size, jumps: input, jumps_len: size, rates: rin, rates_len: size, rho0: input, rho0_len: size, t: real, out: output, out_len: size, work: output, work_len: size), {
    with_model(mdl!(d, h, h_len, jumps, jumps_len, rates, rates_len), |m| {
        let r = ld!(rho0, rho0_len, 256);
        stage!(m.dim(), out_len, work_len, |o, w| { propagate::evolve_exact(m, r.s(), t, o, w)?; st!(out, o, m.dim().pow(2)); Ok(()) })
    })
});
export!("Call core two_time_correlation; scratch is caller-owned and outputs are written on success.", rm_lindblad_two_time_correlation, rm_lindblad_two_time_correlation_f32,
    (d: size, h: input, h_len: size, jumps: input, jumps_len: size, rates: rin, rates_len: size, a: input, a_len: size, b: input, b_len: size, rho: input, rho_len: size, tau: real, work: output, work_len: size, out: output), {
    with_model(mdl!(d, h, h_len, jumps, jumps_len, rates, rates_len), |m| {
        let (a, b, r) = (ld!(a, a_len, 256), ld!(b, b_len, 256), ld!(rho, rho_len, 256));
        stage!(m.dim(), 1, work_len, |_, w| { let value = propagate::two_time_correlation(m, a.s(), b.s(), r.s(), tau, w)?; st!(out, &[value], 1); Ok(()) })
    })
});
export!("Call core correlation_series; scratch is caller-owned and outputs are written on success. At most 65536 samples are supported.", rm_lindblad_correlation_series, rm_lindblad_correlation_series_f32,
    (d: size, h: input, h_len: size, jumps: input, jumps_len: size, rates: rin, rates_len: size, a: input, a_len: size, b: input, b_len: size, rho: input, rho_len: size, dtau: real, out: output, out_len: size, work: output, work_len: size), {
    with_model(mdl!(d, h, h_len, jumps, jumps_len, rates, rates_len), |m| {
        let (a, b, r) = (ld!(a, a_len, 256), ld!(b, b_len, 256), ld!(rho, rho_len, 256));
        stage!(m.dim(), out_len, work_len, |o, w| { propagate::correlation_series(m, a.s(), b.s(), r.s(), dtau, o, w)?; if out_len > o.len() { return Err(Error::InvalidInput { name: "out", reason: "is too long" }); } st!(out, o, out_len); Ok(()) })
    })
});
export!("Call core evolve_rk4; scratch is caller-owned and outputs are written on success.", rm_lindblad_evolve_rk4, rm_lindblad_evolve_rk4_f32,
    (d: size, h: input, h_len: size, jumps: input, jumps_len: size, rates: rin, rates_len: size, rho0: input, rho0_len: size, t: real, steps: size, out: output, out_len: size, work: output, work_len: size), {
    with_model(mdl!(d, h, h_len, jumps, jumps_len, rates, rates_len), |m| {
        let r = ld!(rho0, rho0_len, 256);
        stage!(m.dim(), out_len, work_len, |o, w| { rk4::evolve_rk4(m, r.s(), t, steps, o, w)?; st!(out, o, m.dim().pow(2)); Ok(()) })
    })
});
export!("Call core evolve_rk4_driven; scratch is caller-owned and outputs are written on success.", rm_lindblad_evolve_rk4_driven, rm_lindblad_evolve_rk4_driven_f32,
    (d: size, h: input, h_len: size, jumps: input, jumps_len: size, rates: rin, rates_len: size, h1: input, h1_len: size, omega: real, rho0: input, rho0_len: size, t: real, steps: size, out: output, out_len: size, work: output, work_len: size), {
    with_model(mdl!(d, h, h_len, jumps, jumps_len, rates, rates_len), |m| {
        let (drive, r) = (ld!(h1, h1_len, 256), ld!(rho0, rho0_len, 256));
        stage!(m.dim(), out_len, work_len, |o, w| { rk4::evolve_rk4_driven(m, drive.s(), omega, r.s(), t, steps, o, w)?; st!(out, o, m.dim().pow(2)); Ok(()) })
    })
});
export!("Call core steady_state; scratch is caller-owned and outputs are written on success.", rm_lindblad_steady_state, rm_lindblad_steady_state_f32,
    (d: size, h: input, h_len: size, jumps: input, jumps_len: size, rates: rin, rates_len: size, out: output, out_len: size, work: output, work_len: size), {
    with_model(mdl!(d, h, h_len, jumps, jumps_len, rates, rates_len), |m| {
        stage!(m.dim(), out_len, work_len, |o, w| { steady::steady_state(m, o, w)?; st!(out, o, m.dim().pow(2)); Ok(()) })
    })
});
export!("Call core no_jump_evolve; scratch is caller-owned and outputs are written on success.", rm_lindblad_no_jump_evolve, rm_lindblad_no_jump_evolve_f32,
    (d: size, h: input, h_len: size, jumps: input, jumps_len: size, rates: rin, rates_len: size, psi: input, psi_len: size, t: real, out: output, out_len: size, work: output, work_len: size, survival: rout), {
    with_model(mdl!(d, h, h_len, jumps, jumps_len, rates, rates_len), |m| {
        let p = ld!(psi, psi_len, 16);
        stage!(m.dim(), out_len, work_len, |o, w| { let value = trajectory::no_jump_evolve(m, p.s(), t, o, w)?; st!(out, o, m.dim()); pt!(survival, value); Ok(()) })
    })
});
export!("Call core jump_trajectory; scratch is caller-owned and outputs are written on success.", rm_lindblad_jump_trajectory, rm_lindblad_jump_trajectory_f32,
    (d: size, h: input, h_len: size, jumps: input, jumps_len: size, rates: rin, rates_len: size, psi0: input, psi0_len: size, t: real, uniforms: rin, uniforms_len: size, out: output, out_len: size, work: output, work_len: size, count: sout), {
    with_model(mdl!(d, h, h_len, jumps, jumps_len, rates, rates_len), |m| {
        let p = ld!(psi0, psi0_len, 16);
        // SAFETY: run checked uniforms and the caller supplies uniforms_len readable real values.
        let u = unsafe { core::slice::from_raw_parts(uniforms, uniforms_len) };
        stage!(m.dim(), out_len, work_len, |o, w| { let value = trajectory::jump_trajectory(m, p.s(), t, u, o, w)?; st!(out, o, m.dim()); pt!(count, value); Ok(()) })
    })
});
export!("Call core qubit_relaxation; output tails are untouched.", rm_lindblad_qubit_relaxation, rm_lindblad_qubit_relaxation_f32,
    (gamma1: real, gamma_phi: real, omega: real, rho0: input, rho0_len: size, t: real, out: output, out_len: size), {
    let r = ld!(rho0, rho0_len, 4); let mut o = Buf::<_, 4>::blank(out_len);
    qubit::qubit_relaxation(gamma1, gamma_phi, omega, r.s(), t, o.m())?; st!(out, o.s(), 4); Ok(())
});
export!("Call core driven_qubit_steady_state; output tails are untouched.", rm_lindblad_driven_qubit_steady_state, rm_lindblad_driven_qubit_steady_state_f32,
    (omega_rabi: real, detuning: real, gamma1: real, gamma_phi: real, out: output, out_len: size), {
    let mut o = Buf::<_, 4>::blank(out_len);
    qubit::driven_qubit_steady_state(omega_rabi, detuning, gamma1, gamma_phi, o.m())?; st!(out, o.s(), 4); Ok(())
});
export!("Call core qubit_thermal_relaxation; output tails are untouched.", rm_lindblad_qubit_thermal_relaxation, rm_lindblad_qubit_thermal_relaxation_f32,
    (gamma1: real, nbar: real, gamma_phi: real, omega: real, rho0: input, rho0_len: size, t: real, out: output, out_len: size), {
    let r = ld!(rho0, rho0_len, 4); let mut o = Buf::<_, 4>::blank(out_len);
    qubit::qubit_thermal_relaxation(gamma1, nbar, gamma_phi, omega, r.s(), t, o.m())?; st!(out, o.s(), 4); Ok(())
});
export!("Call core bloch_vector; output tails are untouched.", rm_lindblad_bloch_vector, rm_lindblad_bloch_vector_f32,
    (rho: input, rho_len: size, out: rout, out_len: size), {
    let r = ld!(rho, rho_len, 4); let mut o = zeros::<_, 3>();
    qubit::bloch_vector(r.s(), o.get_mut(..out_len.min(3)).unwrap_or(&mut []))?; rst!(out, &o, 3); Ok(())
});
export!("Call core bloch_state; output tails are untouched.", rm_lindblad_bloch_state, rm_lindblad_bloch_state_f32,
    (x: real, y: real, z: real, out: output, out_len: size), {
    let mut o = Buf::<_, 4>::blank(out_len);
    qubit::bloch_state(x, y, z, o.m())?; st!(out, o.s(), 4); Ok(())
});
#[cfg(test)]
#[rustfmt::skip]
mod tests {
    use super::*;
    use core::mem::{offset_of, size_of};
    use core::ptr::{null, null_mut};

    #[test]
    fn zeros_match_default_by_bits_for_every_float_type() {
        // Given either sealed Float type, when staging arrays are made, then every entry is positive zero.
        fn check<const N: usize>() {
            let single = zeros::<f32, N>();
            let double = zeros::<f64, N>();
            assert_eq!((single.len(), double.len()), (N, N));
            for value in single {
                assert_eq!(value.to_bits(), 0.0_f32.to_bits());
                assert_eq!(value.to_bits(), <f32 as Float>::ZERO.to_bits());
                assert_eq!(value.to_bits(), f32::default().to_bits());
            }
            for value in double {
                assert_eq!(value.to_bits(), 0.0_f64.to_bits());
                assert_eq!(value.to_bits(), <f64 as Float>::ZERO.to_bits());
                assert_eq!(value.to_bits(), f64::default().to_bits());
            }
        }
        check::<0>();
        check::<1>();
        check::<3>();
        check::<16>();
        check::<4096>();
    }

    #[test]
    fn text_truncates_at_utf8_boundaries_and_keeps_the_final_nul() {
        // Given a private copier, exact capacities cover empty, ASCII and split UTF-8 input.
        fn bytes<const N: usize>(s: &str) -> [u8; N] {
            text::<N>(s).map(|c| c.to_ne_bytes()[0])
        }
        assert_eq!(bytes::<0>("abc"), []);
        assert_eq!(bytes::<1>("abc"), [0]);
        assert_eq!(bytes::<4>("abcd"), *b"abc\0");
        assert_eq!(bytes::<4>("abc"), *b"abc\0");
        assert_eq!(bytes::<4>(""), [0; 4]);
        assert_eq!(bytes::<2>("é"), [0; 2]);
        assert_eq!(bytes::<3>("é"), [0xc3, 0xa9, 0]);
        assert_eq!(bytes::<4>("a€"), *b"a\0\0\0");
        assert_eq!(bytes::<5>("a€"), [b'a', 0xe2, 0x82, 0xac, 0]);
        assert_eq!(bytes::<5>("a😀"), *b"a\0\0\0\0");
        assert_eq!(bytes::<6>("a😀"), [b'a', 0xf0, 0x9f, 0x98, 0x80, 0]);
    }
    macro_rules! check_expm {
        ($test:ident, $t:ty, $call:ident) => {
            #[test]
            fn $test() {
                let row = include_str!("../../tests/fixtures/values.tsv").lines()
                    .find(|s| s.starts_with("complex_expm\t-\tgeneric\t1\t")).unwrap();
                let args: std::vec::Vec<$t> = row.split('\t').nth(4).unwrap()
                    .split(';').map(|s| s.parse().unwrap()).collect();
                let a = RmLindbladComplex { re: args[0], im: args[1] };
                let mut out = RmLindbladComplex { re: 7.0, im: 9.0 };
                let mut work = [a; 2];
                let mut detail = EMPTY;
                let mut expected = [Complex::zero(); 1];
                complex_expm(1, &[Complex::new(a.re, a.im)], args[2], &mut expected,
                    &mut [Complex::zero(); 2]).unwrap();
                // SAFETY: separate live buffers have the stated lengths.
                let code = unsafe { $call(1, &a, 1, args[2], &mut out, 1, work.as_mut_ptr(), 2, &mut detail) };
                assert_eq!(code, 0);
                assert_eq!((detail.code, detail.field, detail.reason), (0, [0; 32], [0; 128]));
                assert_eq!((out.re.to_bits(), out.im.to_bits()), (expected[0].re.to_bits(), expected[0].im.to_bits()));
                let saved = out;
                for (n, al, t, ol, wl, code, field, reason) in [
                    (0, 1, args[2], 1, 2, 257, "n", "is outside its range"),
                    (1, 0, args[2], 1, 2, 513, "a", "has the wrong length"),
                    (1, 1, <$t>::NAN, 1, 2, 1025, "t", "must be finite"),
                    (1, 1, args[2], 0, 2, 1281, "out", "is too short"),
                    (1, 1, args[2], 1, 0, 1793, "work", "is too short"),
                ] {
                    // SAFETY: valid buffers, including when a declared length is shorter.
                    assert_eq!(unsafe { $call(n, &a, al, t, &mut out, ol, work.as_mut_ptr(), wl, &mut detail) }, code);
                    assert_eq!(detail.code, code);
                    assert_eq!((detail.field, detail.reason), (text(field), text(reason)));
                    assert_eq!((out.re.to_bits(), out.im.to_bits()), (saved.re.to_bits(), saved.im.to_bits()));
                }
                // SAFETY: null out is detected before all other checks.
                let code = unsafe { $call(0, &a, 1, args[2], null_mut(), 1, work.as_mut_ptr(), 2, &mut detail) };
                assert_eq!(code, 1283);
                assert_eq!((detail.field, detail.reason), (text("out"), text("the pointer is null")));
                // SAFETY: null detail is allowed, and null out is checked.
                assert_eq!(unsafe { $call(0, &a, 1, args[2], null_mut(), 1, work.as_mut_ptr(), 2, null_mut()) }, code);
                // SAFETY: both null pointers are checked in parameter order.
                assert_eq!(unsafe { $call(1, null(), 1, args[2], null_mut(), 1, work.as_mut_ptr(), 2, &mut detail) }, 515);
                assert_eq!(detail.field, text("a"));
                let large = RmLindbladComplex { re: <$t>::MAX, im: 0.0 };
                for (t, reason) in [(<$t>::MAX, "the norm of t A overflows"), (1.0, "the exponential overflows")] {
                    // SAFETY: live disjoint buffers; core may write staged outputs before failing.
                    assert_eq!(unsafe { $call(1, &large, 1, t, &mut out, 1, work.as_mut_ptr(), 2, &mut detail) }, 2);
                    assert_eq!(detail.reason, text(reason));
                    assert_eq!((out.re.to_bits(), out.im.to_bits()), (saved.re.to_bits(), saved.im.to_bits()));
                }
                // SAFETY: live buffers and optional null detail.
                assert_eq!(unsafe { $call(1, &a, 1, args[2], &mut out, 1, work.as_mut_ptr(), 2, null_mut()) }, 0);
            }
        };
    }
    // Success has the bits of the core; an error and a null out give the code and leave every sentinel (7.0) alone.
    fn check(call: impl Fn(bool, bool, *mut RmLindbladErrorDetail) -> (i32, Vec<u64>),
        core: impl Fn(bool) -> Result<Vec<u64>, Error>, pos: i32, name: &str) {
        let (mut det, s) = (EMPTY, 7.0f64.to_bits());
        det.code = -1;
        let (c, o) = call(false, false, &raw mut det);
        assert_eq!((c, det.code, det.field, det.reason), (0, 0, [0; 32], [0; 128]));
        assert_eq!(o, core(false).unwrap());
        let Err(Error::InvalidInput { name: f, reason }) = core(true) else { panic!("no error") };
        let (c, o) = call(true, false, &raw mut det);
        assert_eq!((c, det.code, det.field, det.reason), (257, 257, text(f), text(reason)));
        assert!(o.iter().all(|x| *x == s));
        let (c, o) = call(false, true, &raw mut det);
        assert_eq!((c, det.code, det.field, det.reason), (pos, pos, text(name), text("the pointer is null")));
        assert!(o.iter().all(|x| *x == s));
        assert_eq!(call(false, true, null_mut()).0, pos);
        let (c, o) = call(true, false, null_mut());
        assert_eq!(c, 257);
        assert!(o.iter().all(|x| *x == s));
        assert_eq!(call(false, false, null_mut()).0, 0);
    }
    // A core failure may follow scratch/output writes; the C boundary must keep caller buffers intact.
    fn failure(call: impl Fn(*mut RmLindbladErrorDetail) -> (i32, Vec<u64>), error: Error, code: i32) {
        let mut detail = RmLindbladErrorDetail { code: -1, set: u32::MAX, expected: u64::MAX, ..EMPTY };
        let expected = fault_of(&error, &[]).detail();
        let (actual, values) = call(&raw mut detail);
        assert_eq!((actual, detail.code, detail.field, detail.reason), (code, code, expected.field, expected.reason));
        assert_eq!((detail.set, detail.expected, detail.found, detail.index), (0, 0, 0, 0));
        assert_eq!((detail.expected_value.to_bits(), detail.found_value.to_bits()), (0, 0));
        assert!(values.iter().all(|v| *v == 7.0f64.to_bits()));
        let (actual, values) = call(null_mut());
        assert_eq!(actual, code);
        assert!(values.iter().all(|v| *v == 7.0f64.to_bits()));
    }
    macro_rules! operators_suite {
        ($m:ident, $t:ty, $file:literal, $spin:literal, $destroy:ident, $create:ident, $number:ident,
         $thermal:ident, $coherent:ident, $z:ident, $raise:ident, $lower:ident, $x:ident, $y:ident) => {
            mod $m {
                use super::*;
                type F = $t;
                type Z = RmLindbladComplex<F>;
                fn bits(v: &[Z]) -> Vec<u64> {
                    v.iter().flat_map(|z| [f64::from(z.re).to_bits(), f64::from(z.im).to_bits()]).collect()
                }
                fn verify(d: usize, n: usize, pos: i32,
                    call: impl Fn(usize, *mut Z, usize, *mut RmLindbladErrorDetail) -> i32,
                    core: impl Fn(&mut [Complex<F>]) -> Result<(), Error>) {
                    let sentinel = Z { re: 7.0, im: 9.0 };
                    let mut out = vec![sentinel; n + 1];
                    let saved = bits(&out);
                    let mut detail = EMPTY;
                    let mut expected = vec![Complex::new(7.0, 9.0); n + 1];
                    core(&mut expected).unwrap();
                    assert_eq!(call(d, out.as_mut_ptr(), n + 1, &raw mut detail), 0);
                    let want: Vec<u64> = expected.iter().flat_map(|z|
                        [f64::from(z.re).to_bits(), f64::from(z.im).to_bits()]).collect();
                    assert_eq!(bits(&out), want);
                    assert_eq!((detail.code, detail.set, detail.field, detail.reason), (0, 0, text(""), text("")));
                    assert_eq!((detail.expected, detail.found, detail.index), (0, 0, 0));
                    assert_eq!((detail.expected_value.to_bits(), detail.found_value.to_bits()), (0, 0));
                    assert_eq!(call(d, out.as_mut_ptr(), n, null_mut()), 0);
                    for (dim, len, code, field, reason) in [
                        (0, n, 257, "d", "is outside its range"),
                        (17, n, 257, "d", "is outside its range"),
                        (usize::MAX, n, 257, "d", "is outside its range"),
                        (d, 0, pos - 2, "out", "is too short"),
                        (d, n - 1, pos - 2, "out", "is too short"),
                    ] {
                        out.fill(sentinel);
                        assert_eq!(call(dim, out.as_mut_ptr(), len, &raw mut detail), code);
                        assert_eq!((detail.code, detail.field, detail.reason), (code, text(field), text(reason)));
                        assert_eq!(detail.set, 0);
                        assert_eq!(bits(&out), saved);
                        assert_eq!(call(dim, out.as_mut_ptr(), len, null_mut()), code);
                        assert_eq!(bits(&out), saved);
                    }
                    assert_eq!(call(d, null_mut(), n, &raw mut detail), pos);
                    assert_eq!((detail.code, detail.field, detail.reason),
                        (pos, text("out"), text("the pointer is null")));
                    assert_eq!(call(d, null_mut(), n, null_mut()), pos);
                    assert_eq!(bits(&out), saved);
                }
                macro_rules! case {
                    ($name:ident, $c:ident, $source:expr, $ket:expr, $pos:expr, $mode:ident) => {
                        #[test] fn $name() {
                            let mut checked = 0;
                            for row in $source.lines().filter(|s| s.starts_with(concat!(stringify!($name), "\t"))) {
                                let cols: Vec<&str> = row.split('\t').collect();
                                if cols.get(5) != Some(&"-") { continue; }
                                let d: usize = cols.get(3).unwrap().split(';').next().unwrap().parse().unwrap();
                                let args: Vec<F> = cols.get(4).unwrap().split(';').filter(|s| *s != "-")
                                    .map(|s| s.parse().unwrap()).collect();
                                let n = if $ket { d } else { d * d };
                                let call = |dim, out, len, detail| {
                                    // SAFETY: verify supplies disjoint live buffers or null out for rejection.
                                    unsafe { case!(@call $mode, $c, dim, args, out, len, detail) }
                                };
                                verify(d, n, $pos, call, |out| case!(@core $mode, $name, d, args, out));
                                checked += 1;
                            }
                            assert!(checked > 0);
                        }
                    };
                    (@call matrix, $c:ident, $d:ident, $a:ident, $o:ident, $n:ident, $e:ident) => { $c($d, $o, $n, $e) };
                    (@call thermal, $c:ident, $d:ident, $a:ident, $o:ident, $n:ident, $e:ident) => { $c($d, *$a.first().unwrap(), $o, $n, $e) };
                    (@call coherent, $c:ident, $d:ident, $a:ident, $o:ident, $n:ident, $e:ident) => {
                        $c($d, Z { re: *$a.first().unwrap(), im: *$a.get(1).unwrap() }, $o, $n, $e)
                    };
                    (@core matrix, $f:ident, $d:ident, $a:ident, $o:ident) => { { assert!($a.is_empty()); operators::$f($d, $o) } };
                    (@core thermal, $f:ident, $d:ident, $a:ident, $o:ident) => { operators::$f($d, *$a.first().unwrap(), $o) };
                    (@core coherent, $f:ident, $d:ident, $a:ident, $o:ident) => {
                        operators::$f($d, Complex::new(*$a.first().unwrap(), *$a.get(1).unwrap()), $o)
                    };
                }
                #[test] fn invalid_state_arguments() {
                    let sentinel = Z { re: 7.0, im: 9.0 };
                    let mut out = [sentinel; 16];
                    let saved = bits(&out);
                    let mut detail = EMPTY;
                    for (nbar, reason) in [(-1.0, "must not be negative"),
                        (F::NAN, "must be finite"), (F::INFINITY, "must be finite")] {
                        // SAFETY: output and detail are live disjoint buffers.
                        assert_eq!(unsafe { $thermal(4, nbar, out.as_mut_ptr(), out.len(), &raw mut detail) }, 513);
                        assert_eq!((detail.code, detail.field, detail.reason), (513, text("nbar"), text(reason)));
                        assert_eq!(bits(&out), saved);
                        // SAFETY: the same live output with optional null detail.
                        assert_eq!(unsafe { $thermal(4, nbar, out.as_mut_ptr(), out.len(), null_mut()) }, 513);
                        assert_eq!(bits(&out), saved);
                    }
                    for alpha in [Z { re: F::NAN, im: 0.0 }, Z { re: 65.0, im: 0.0 },
                        Z { re: 0.0, im: F::INFINITY }] {
                        let mut core_out = [Complex::zero(); 4];
                        let Err(Error::InvalidInput { name, reason }) =
                            operators::coherent_ket(4, Complex::new(alpha.re, alpha.im), &mut core_out)
                            else { panic!("expected invalid alpha") };
                        // SAFETY: output and detail are live disjoint buffers.
                        assert_eq!(unsafe { $coherent(4, alpha, out.as_mut_ptr(), out.len(), &raw mut detail) }, 513);
                        assert_eq!((detail.code, detail.field, detail.reason), (513, text(name), text(reason)));
                        assert_eq!(bits(&out), saved);
                        // SAFETY: the same live output with optional null detail.
                        assert_eq!(unsafe { $coherent(4, alpha, out.as_mut_ptr(), out.len(), null_mut()) }, 513);
                        assert_eq!(bits(&out), saved);
                    }
                }
                case!(destroy, $destroy, include_str!($file), false, 515, matrix);
                case!(create, $create, include_str!($file), false, 515, matrix);
                case!(number_operator, $number, include_str!($file), false, 515, matrix);
                case!(thermal_state, $thermal, include_str!($file), false, 771, thermal);
                case!(coherent_ket, $coherent, include_str!($file), true, 771, coherent);
                case!(spin_z, $z, include_str!($spin), false, 515, matrix);
                case!(spin_raise, $raise, include_str!($spin), false, 515, matrix);
                case!(spin_lower, $lower, include_str!($spin), false, 515, matrix);
                case!(spin_x, $x, include_str!($spin), false, 515, matrix);
                case!(spin_y, $y, include_str!($spin), false, 515, matrix);
            }
        };
    }
    operators_suite!(operators64, f64, "../../tests/fixtures/values.tsv", "../../tests/data/spin.tsv",
        rm_lindblad_destroy, rm_lindblad_create, rm_lindblad_number_operator, rm_lindblad_thermal_state,
        rm_lindblad_coherent_ket, rm_lindblad_spin_z, rm_lindblad_spin_raise, rm_lindblad_spin_lower,
        rm_lindblad_spin_x, rm_lindblad_spin_y);
    operators_suite!(operators32, f32, "../../tests/fixtures/values_f32.tsv", "../../tests/data/spin_f32.tsv",
        rm_lindblad_destroy_f32, rm_lindblad_create_f32, rm_lindblad_number_operator_f32, rm_lindblad_thermal_state_f32,
        rm_lindblad_coherent_ket_f32, rm_lindblad_spin_z_f32, rm_lindblad_spin_raise_f32, rm_lindblad_spin_lower_f32,
        rm_lindblad_spin_x_f32, rm_lindblad_spin_y_f32);
    macro_rules! suite {
        ($m:ident, $t:ty, $file:literal, $obs:literal, $fid:literal, $rhs:ident, $liou:ident, $heff:ident, $adapt:ident, $norm:ident, $jp:ident, $aj:ident,
         $ex:ident, $tr:ident, $hd:ident, $pu:ident, $ev:ident, $vn:ident, $td:ident, $es:ident, $sf:ident, $p0:ident, $p1:ident, $p2:ident, $p3:ident, $p4:ident, $p5:ident, $p6:ident, $p7:ident, $p8:ident, $p9:ident, $p10:ident, $p11:ident, $p12:ident, $p13:ident) => {
            mod $m {
                use super::*;
                use std::vec::Vec;
                type F = $t;
                type Z = RmLindbladComplex<F>;
                fn z(f: &[F]) -> Vec<Z> { f.chunks(2).map(|c| Z { re: c[0], im: c[1] }).collect() }
                fn zc(f: &[F]) -> Vec<Complex<F>> { f.chunks(2).map(|c| Complex::new(c[0], c[1])).collect() }
                fn b(x: F) -> u64 { f64::from(x).to_bits() }
                fn zb(v: &[Z]) -> Vec<u64> { v.iter().flat_map(|z| [b(z.re), b(z.im)]).collect() }
                fn cb(v: &[Complex<F>]) -> Vec<u64> { v.iter().flat_map(|z| [b(z.re), b(z.im)]).collect() }
                fn rb(v: &[F]) -> Vec<u64> { v.iter().map(|x| b(*x)).collect() }
                fn nb(n: usize) -> u64 { if n == 7 { b(7.0) } else { u64::try_from(n).unwrap() } }
                fn sz() -> Z { Z { re: 7.0, im: 7.0 } }
                fn cz() -> Complex<F> { Complex::zero() }
                fn fx(name: &str) -> (Vec<usize>, Vec<F>) { [include_str!($file), include_str!("../../tests/data/correlation.tsv"), include_str!("../../tests/data/qubit_thermal.tsv"), include_str!("../../tests/data/driven.tsv")].iter().find_map(|t| rows(t, name, false)).unwrap() }
                fn fo(name: &str, pair: bool) -> (Vec<usize>, Vec<F>) { [include_str!($obs), include_str!($fid)].iter().find_map(|t| rows(t, name, pair)).unwrap() }
                fn rows(text: &str, name: &str, pair: bool) -> Option<(Vec<usize>, Vec<F>)> {
                    let row = text.lines().find(|s| {
                        let c: Vec<&str> = s.split('\t').collect();
                        c.first() == Some(&name) && c.get(2) != Some(&"error") && c.get(5).is_none_or(|e| *e == "-")
                            && (!pair || c.get(3).is_some_and(|d| d.split(';').nth(2).is_some_and(|n| n != "0")))
                    })?;
                    let c: Vec<&str> = row.split('\t').collect();
                    Some((c[3].split(';').filter(|s| *s != "-").map(|s| s.parse().unwrap()).collect(), c[4].split(';').map(|s| s.parse().unwrap()).collect()))
                }
                struct Md { d: usize, which: usize, h: Vec<Z>, j: Vec<Z>, r: Vec<F>, rest: Vec<F>, hc: Vec<Complex<F>>, jc: Vec<Complex<F>> }
                impl Md {
                    fn get(name: &str) -> Self {
                        let (dims, v) = fx(name);
                        let (d, m) = (dims[0], dims[3]);
                        let (k, h, j) = (2 * d * d * (m + 1), v[..2 * d * d].to_vec(), v[2 * d * d..2 * d * d * (m + 1)].to_vec());
                        Self { d, which: dims.get(4).copied().unwrap_or(0), h: z(&h), j: z(&j), r: v[k..k + m].to_vec(), rest: v[k + m..].to_vec(), hc: zc(&h), jc: zc(&j) }
                    }
                    fn model(&self, bad: bool) -> Result<Model<'_, F>, Error> { Model::new(if bad { 0 } else { self.d }, &self.hc, &self.jc, &self.r) }
                }
                // Given fixture input, when both interfaces run, then bits and failure details agree.
                #[test] fn part4_propagator() {
                    let m = Md::get("propagator"); let dd = m.d * m.d; let t = m.rest[0]; let (nn, wl) = (dd * dd, 4 * dd * dd + 2 * dd);
                    check(|bad, nul, det| {
                        let (mut o, mut w) = (vec![sz(); nn], vec![sz(); wl]);
                        let op = if nul { null_mut() } else { o.as_mut_ptr() };
                        // SAFETY: disjoint live buffers have the stated lengths; null out is checked.
                        let c = unsafe { $p0(if bad { 0 } else { m.d }, m.h.as_ptr(), m.h.len(), m.j.as_ptr(), m.j.len(), m.r.as_ptr(), m.r.len(), t, op, o.len(), w.as_mut_ptr(), w.len(), det) };
                        (c, [zb(&o)].concat())
                    }, |bad| { let (mut o, mut w) = (vec![cz(); nn], vec![cz(); wl]); propagate::propagator(&m.model(bad)?, t, &mut o, &mut w)?; Ok([cb(&o)].concat()) }, 2307, "out");
                }
                // Given fixture input, when both interfaces run, then bits and failure details agree.
                #[test] fn part4_evolve_exact() {
                    let m = Md::get("evolve_exact"); let dd = m.d * m.d; let v = z(&m.rest[..2 * dd]); let t = m.rest[2 * dd]; let (nn, wl) = (dd, 4 * dd * dd + 2 * dd);
                    check(|bad, nul, det| {
                        let (mut o, mut w) = (vec![sz(); nn], vec![sz(); wl]);
                        let op = if nul { null_mut() } else { o.as_mut_ptr() };
                        // SAFETY: disjoint live buffers have the stated lengths; null out is checked.
                        let c = unsafe { $p1(if bad { 0 } else { m.d }, m.h.as_ptr(), m.h.len(), m.j.as_ptr(), m.j.len(), m.r.as_ptr(), m.r.len(), v.as_ptr(), v.len(), t, op, o.len(), w.as_mut_ptr(), w.len(), det) };
                        (c, [zb(&o)].concat())
                    }, |bad| { let (mut o, mut w) = (vec![cz(); nn], vec![cz(); wl]); propagate::evolve_exact(&m.model(bad)?, &zc(&m.rest[..2 * dd]), t, &mut o, &mut w)?; Ok([cb(&o)].concat()) }, 2819, "out");
                }
                // Given fixture input, when both interfaces run, then bits and failure details agree.
                #[test] fn part4_two_time_correlation() {
                    let m = Md::get("two_time_correlation"); let dd = m.d * m.d; let a = z(&m.rest[..2 * dd]); let q = z(&m.rest[2 * dd..4 * dd]); let r = z(&m.rest[4 * dd..6 * dd]); let t = m.rest[6 * dd]; let (nn, wl) = (1, 4 * dd * dd + 2 * dd);
                    check(|bad, nul, det| {
                        let (mut o, mut w) = (vec![sz(); nn], vec![sz(); wl]);
                        let op = if nul { null_mut() } else { o.as_mut_ptr() };
                        // SAFETY: disjoint live buffers have the stated lengths; null out is checked.
                        let c = unsafe { $p2(if bad { 0 } else { m.d }, m.h.as_ptr(), m.h.len(), m.j.as_ptr(), m.j.len(), m.r.as_ptr(), m.r.len(), a.as_ptr(), a.len(), q.as_ptr(), q.len(), r.as_ptr(), r.len(), t, w.as_mut_ptr(), w.len(), op, det) };
                        (c, [zb(&o)].concat())
                    }, |bad| { let (mut o, mut w) = (vec![cz(); nn], vec![cz(); wl]); o[0] = propagate::two_time_correlation(&m.model(bad)?, &zc(&m.rest[..2 * dd]), &zc(&m.rest[2 * dd..4 * dd]), &zc(&m.rest[4 * dd..6 * dd]), t, &mut w)?; Ok([cb(&o)].concat()) }, 4355, "out");
                }
                // Given fixture input, when both interfaces run, then bits and failure details agree.
                #[test] fn part4_correlation_series() {
                    let m = Md::get("correlation_series"); let dd = m.d * m.d; let a = z(&m.rest[..2 * dd]); let q = z(&m.rest[2 * dd..4 * dd]); let r = z(&m.rest[4 * dd..6 * dd]); let t = m.rest[6 * dd]; let (nn, wl) = (8, 4 * dd * dd + 2 * dd);
                    check(|bad, nul, det| {
                        let (mut o, mut w) = (vec![sz(); nn], vec![sz(); wl]);
                        let op = if nul { null_mut() } else { o.as_mut_ptr() };
                        // SAFETY: disjoint live buffers have the stated lengths; null out is checked.
                        let c = unsafe { $p3(if bad { 0 } else { m.d }, m.h.as_ptr(), m.h.len(), m.j.as_ptr(), m.j.len(), m.r.as_ptr(), m.r.len(), a.as_ptr(), a.len(), q.as_ptr(), q.len(), r.as_ptr(), r.len(), t, op, o.len(), w.as_mut_ptr(), w.len(), det) };
                        (c, [zb(&o)].concat())
                    }, |bad| { let (mut o, mut w) = (vec![cz(); nn], vec![cz(); wl]); propagate::correlation_series(&m.model(bad)?, &zc(&m.rest[..2 * dd]), &zc(&m.rest[2 * dd..4 * dd]), &zc(&m.rest[4 * dd..6 * dd]), t, &mut o, &mut w)?; Ok([cb(&o)].concat()) }, 3843, "out");
                }
                // Given fixture input, when both interfaces run, then bits and failure details agree.
                #[test] fn part4_qubit_relaxation() {
                    let (_, a) = fx("qubit_relaxation"); let nn = 4; let v = z(&a[3..11]);
                    check(|bad, nul, det| {
                        let mut o = vec![sz(); nn];
                        let op = if nul { null_mut() } else { o.as_mut_ptr() };
                        // SAFETY: disjoint live buffers have the stated lengths; null out is checked.
                        let c = unsafe { $p4(if bad { -1.0 } else { a[0] }, a[1], a[2], v.as_ptr(), v.len(), a[11], op, o.len(), det) };
                        (c, [zb(&o)].concat())
                    }, |bad| { let mut o = vec![cz(); nn]; qubit::qubit_relaxation(if bad { -1.0 } else { a[0] }, a[1], a[2], &zc(&a[3..11]), a[11], &mut o)?; Ok([cb(&o)].concat()) }, 1795, "out");
                }
                // Given fixture input, when both interfaces run, then bits and failure details agree.
                #[test] fn part4_driven_qubit_steady_state() {
                    let (_, a) = fx("driven_qubit_steady_state"); let nn = 4;
                    check(|bad, nul, det| {
                        let mut o = vec![sz(); nn];
                        let op = if nul { null_mut() } else { o.as_mut_ptr() };
                        // SAFETY: disjoint live buffers have the stated lengths; null out is checked.
                        let c = unsafe { $p5(if bad { F::NAN } else { a[0] }, a[1], a[2], a[3], op, o.len(), det) };
                        (c, [zb(&o)].concat())
                    }, |bad| { let mut o = vec![cz(); nn]; qubit::driven_qubit_steady_state(if bad { F::NAN } else { a[0] }, a[1], a[2], a[3], &mut o)?; Ok([cb(&o)].concat()) }, 1283, "out");
                }
                // Given fixture input, when both interfaces run, then bits and failure details agree.
                #[test] fn part4_qubit_thermal_relaxation() {
                    let (_, a) = fx("qubit_thermal_relaxation"); let nn = 4; let v = z(&a[4..12]);
                    check(|bad, nul, det| {
                        let mut o = vec![sz(); nn];
                        let op = if nul { null_mut() } else { o.as_mut_ptr() };
                        // SAFETY: disjoint live buffers have the stated lengths; null out is checked.
                        let c = unsafe { $p6(if bad { -1.0 } else { a[0] }, a[1], a[2], a[3], v.as_ptr(), v.len(), a[12], op, o.len(), det) };
                        (c, [zb(&o)].concat())
                    }, |bad| { let mut o = vec![cz(); nn]; qubit::qubit_thermal_relaxation(if bad { -1.0 } else { a[0] }, a[1], a[2], a[3], &zc(&a[4..12]), a[12], &mut o)?; Ok([cb(&o)].concat()) }, 2051, "out");
                }
                // Given fixture input, when both interfaces run, then bits and failure details agree.
                #[test] fn part4_bloch_vector() {
                    let (_, a) = fx("bloch_vector"); let nn = 3; let v = z(&a);
                    check(|bad, nul, det| {
                        let mut o = vec![7.0; nn];
                        let op = if nul { null_mut() } else { o.as_mut_ptr() };
                        // SAFETY: disjoint live buffers have the stated lengths; null out is checked.
                        let c = unsafe { $p7(v.as_ptr(), if bad { 0 } else { v.len() }, op, o.len(), det) };
                        (c, [rb(&o)].concat())
                    }, |bad| { let mut o = vec![0.0; nn]; let r = zc(&a); qubit::bloch_vector(if bad { &[] } else { &r }, &mut o)?; Ok([rb(&o)].concat()) }, 771, "out");
                }
                // Given fixture input, when both interfaces run, then bits and failure details agree.
                #[test] fn part4_bloch_state() {
                    let (_, a) = fx("bloch_state"); let nn = 4;
                    check(|bad, nul, det| {
                        let mut o = vec![sz(); nn];
                        let op = if nul { null_mut() } else { o.as_mut_ptr() };
                        // SAFETY: disjoint live buffers have the stated lengths; null out is checked.
                        let c = unsafe { $p8(if bad { F::NAN } else { a[0] }, a[1], a[2], op, o.len(), det) };
                        (c, [zb(&o)].concat())
                    }, |bad| { let mut o = vec![cz(); nn]; qubit::bloch_state(if bad { F::NAN } else { a[0] }, a[1], a[2], &mut o)?; Ok([cb(&o)].concat()) }, 1027, "out");
                }
                // Given fixture input, when both interfaces run, then bits and failure details agree.
                #[test] fn part4_evolve_rk4() {
                    let m = Md::get("evolve_rk4"); let dd = m.d * m.d; let v = z(&m.rest[..2 * dd]); let t = m.rest[2 * dd]; let (nn, wl) = (dd, 5 * dd);
                    check(|bad, nul, det| {
                        let (mut o, mut w) = (vec![sz(); nn], vec![sz(); wl]);
                        let op = if nul { null_mut() } else { o.as_mut_ptr() };
                        // SAFETY: disjoint live buffers have the stated lengths; null out is checked.
                        let c = unsafe { $p9(if bad { 0 } else { m.d }, m.h.as_ptr(), m.h.len(), m.j.as_ptr(), m.j.len(), m.r.as_ptr(), m.r.len(), v.as_ptr(), v.len(), t, m.which, op, o.len(), w.as_mut_ptr(), w.len(), det) };
                        (c, [zb(&o)].concat())
                    }, |bad| { let (mut o, mut w) = (vec![cz(); nn], vec![cz(); wl]); rk4::evolve_rk4(&m.model(bad)?, &zc(&m.rest[..2 * dd]), t, m.which, &mut o, &mut w)?; Ok([cb(&o)].concat()) }, 3075, "out");
                }
                // Given fixture input, when both interfaces run, then bits and failure details agree.
                #[test] fn part4_evolve_rk4_driven() {
                    let m = Md::get("evolve_rk4_driven"); let dd = m.d * m.d; let h1 = z(&m.rest[..2 * dd]); let omega = m.rest[2 * dd]; let v = z(&m.rest[2 * dd + 1..4 * dd + 1]); let t = m.rest[4 * dd + 1]; let (nn, wl) = (dd, 5 * dd);
                    check(|bad, nul, det| {
                        let (mut o, mut w) = (vec![sz(); nn], vec![sz(); wl]);
                        let op = if nul { null_mut() } else { o.as_mut_ptr() };
                        // SAFETY: disjoint live buffers have the stated lengths; null out is checked.
                        let c = unsafe { $p10(if bad { 0 } else { m.d }, m.h.as_ptr(), m.h.len(), m.j.as_ptr(), m.j.len(), m.r.as_ptr(), m.r.len(), h1.as_ptr(), h1.len(), omega, v.as_ptr(), v.len(), t, m.which, op, o.len(), w.as_mut_ptr(), w.len(), det) };
                        (c, [zb(&o)].concat())
                    }, |bad| { let (mut o, mut w) = (vec![cz(); nn], vec![cz(); wl]); rk4::evolve_rk4_driven(&m.model(bad)?, &zc(&m.rest[..2 * dd]), omega, &zc(&m.rest[2 * dd + 1..4 * dd + 1]), t, m.which, &mut o, &mut w)?; Ok([cb(&o)].concat()) }, 3843, "out");
                }
                // Given fixture input, when both interfaces run, then bits and failure details agree.
                #[test] fn part4_steady_state() {
                    let m = Md::get("steady_state"); let dd = m.d * m.d; let (nn, wl) = (dd, dd * dd + dd);
                    check(|bad, nul, det| {
                        let (mut o, mut w) = (vec![sz(); nn], vec![sz(); wl]);
                        let op = if nul { null_mut() } else { o.as_mut_ptr() };
                        // SAFETY: disjoint live buffers have the stated lengths; null out is checked.
                        let c = unsafe { $p11(if bad { 0 } else { m.d }, m.h.as_ptr(), m.h.len(), m.j.as_ptr(), m.j.len(), m.r.as_ptr(), m.r.len(), op, o.len(), w.as_mut_ptr(), w.len(), det) };
                        (c, [zb(&o)].concat())
                    }, |bad| { let (mut o, mut w) = (vec![cz(); nn], vec![cz(); wl]); steady::steady_state(&m.model(bad)?, &mut o, &mut w)?; Ok([cb(&o)].concat()) }, 2051, "out");
                }
                // Given fixture input, when both interfaces run, then bits and failure details agree.
                #[test] fn part4_no_jump_evolve() {
                    let m = Md::get("no_jump_evolve"); let dd = m.d * m.d; let v = z(&m.rest[..2 * m.d]); let t = m.rest[2 * m.d]; let (nn, wl) = (m.d, 5 * dd);
                    check(|bad, nul, det| {
                        let (mut o, mut w) = (vec![sz(); nn], vec![sz(); wl]); let mut value: F = 7.0;
                        let op = if nul { null_mut() } else { o.as_mut_ptr() };
                        // SAFETY: disjoint live buffers have the stated lengths; null out is checked.
                        let c = unsafe { $p12(if bad { 0 } else { m.d }, m.h.as_ptr(), m.h.len(), m.j.as_ptr(), m.j.len(), m.r.as_ptr(), m.r.len(), v.as_ptr(), v.len(), t, op, o.len(), w.as_mut_ptr(), w.len(), &raw mut value, det) };
                        (c, [zb(&o), vec![b(value)]].concat())
                    }, |bad| { let (mut o, mut w) = (vec![cz(); nn], vec![cz(); wl]); let value = trajectory::no_jump_evolve(&m.model(bad)?, &zc(&m.rest[..2 * m.d]), t, &mut o, &mut w)?; Ok([cb(&o), vec![b(value)]].concat()) }, 2819, "out");
                }
                // Given fixture input, when both interfaces run, then bits and failure details agree.
                #[test] fn part4_jump_trajectory() {
                    let m = Md::get("jump_trajectory"); let dd = m.d * m.d; let v = z(&m.rest[..2 * m.d]); let t = m.rest[2 * m.d]; let u = &m.rest[2 * m.d + 1..]; let (nn, wl) = (m.d, 5 * dd);
                    check(|bad, nul, det| {
                        let (mut o, mut w) = (vec![sz(); nn], vec![sz(); wl]); let mut value: usize = 7;
                        let op = if nul { null_mut() } else { o.as_mut_ptr() };
                        // SAFETY: disjoint live buffers have the stated lengths; null out is checked.
                        let c = unsafe { $p13(if bad { 0 } else { m.d }, m.h.as_ptr(), m.h.len(), m.j.as_ptr(), m.j.len(), m.r.as_ptr(), m.r.len(), v.as_ptr(), v.len(), t, u.as_ptr(), u.len(), op, o.len(), w.as_mut_ptr(), w.len(), &raw mut value, det) };
                        (c, [zb(&o), vec![nb(value)]].concat())
                    }, |bad| { let (mut o, mut w) = (vec![cz(); nn], vec![cz(); wl]); let value = trajectory::jump_trajectory(&m.model(bad)?, &zc(&m.rest[..2 * m.d]), t, u, &mut o, &mut w)?; Ok([cb(&o), vec![nb(value)]].concat()) }, 3331, "out");
                }
                // Given a model above the small-buffer threshold, when the propagator uses large buffers, then core bits and the output tail agree.
                #[test] fn part4_large_buffers() {
                    std::thread::Builder::new().stack_size(16 * 1024 * 1024).spawn(|| {
                        let h = vec![Z { re: 0.0, im: 0.0 }; 25];
                        let (mut out, mut work) = (vec![sz(); 626], vec![sz(); 1875]);
                        let mut expected = vec![Complex::new(7.0, 7.0); out.len()];
                        let hc = vec![cz(); 25]; let model = Model::new(5, &hc, &[], &[]).unwrap();
                        propagate::propagator(&model, 0.0, &mut expected, &mut vec![cz(); work.len()]).unwrap();
                        // SAFETY: all buffers are disjoint; zero-length inputs have non-null aligned pointers.
                        assert_eq!(unsafe { $p0(5, h.as_ptr(), h.len(), [].as_ptr(), 0, [].as_ptr(), 0,
                            0.0, out.as_mut_ptr(), out.len(), work.as_mut_ptr(), work.len(), null_mut()) }, 0);
                        assert_eq!(zb(&out), cb(&expected));
                    }).unwrap().join().unwrap();
                }
                #[test] fn part4_propagate_failure() {
                    let m = Md::get("evolve_exact"); let dd = m.d * m.d; let mut co = vec![cz(); dd]; let v = z(&m.rest[..2 * dd]);
                    let error = propagate::evolve_exact(&m.model(false).unwrap(), &zc(&m.rest[..2 * dd]), F::NAN, &mut co, &mut vec![cz(); 5 * dd * dd]).unwrap_err();
                    failure(|det| {
                        let (mut o, mut w) = (vec![sz(); dd], vec![sz(); 5 * dd * dd]);

                        // SAFETY: live disjoint buffers; all lengths fit their buffers.
                        let c = unsafe { $p1(m.d, m.h.as_ptr(), m.h.len(), m.j.as_ptr(), m.j.len(), m.r.as_ptr(), m.r.len(), v.as_ptr(), v.len(), F::NAN, o.as_mut_ptr(), o.len(), w.as_mut_ptr(), w.len(), det) };
                        (c, [zb(&o), zb(&w)].concat())
                    }, error, 2561);
                }
                #[test] fn part4_rk4_failure() {
                    let m = Md::get("evolve_rk4"); let dd = m.d * m.d; let mut co = vec![cz(); dd]; let v = z(&m.rest[..2 * dd]);
                    let error = rk4::evolve_rk4(&m.model(false).unwrap(), &zc(&m.rest[..2 * dd]), F::NAN, 1, &mut co, &mut vec![cz(); 5 * dd * dd]).unwrap_err();
                    failure(|det| {
                        let (mut o, mut w) = (vec![sz(); dd], vec![sz(); 5 * dd * dd]);

                        // SAFETY: live disjoint buffers; all lengths fit their buffers.
                        let c = unsafe { $p9(m.d, m.h.as_ptr(), m.h.len(), m.j.as_ptr(), m.j.len(), m.r.as_ptr(), m.r.len(), v.as_ptr(), v.len(), F::NAN, 1, o.as_mut_ptr(), o.len(), w.as_mut_ptr(), w.len(), det) };
                        (c, [zb(&o), zb(&w)].concat())
                    }, error, 2561);
                }
                #[test] fn part4_steady_failure() {
                    let m = Md::get("steady_state"); let dd = m.d * m.d; let mut co = vec![cz(); dd];
                    let error = steady::steady_state(&m.model(false).unwrap(), &mut co, &mut []).unwrap_err();
                    failure(|det| {
                        let (mut o, mut w) = (vec![sz(); dd], vec![sz(); 5 * dd * dd]);

                        // SAFETY: live disjoint buffers; all lengths fit their buffers.
                        let c = unsafe { $p11(m.d, m.h.as_ptr(), m.h.len(), m.j.as_ptr(), m.j.len(), m.r.as_ptr(), m.r.len(), o.as_mut_ptr(), o.len(), w.as_mut_ptr(), 0, det) };
                        (c, [zb(&o), zb(&w)].concat())
                    }, error, 2561);
                }
                #[test] fn part4_trajectory_failure() {
                    let m = Md::get("jump_trajectory"); let dd = m.d * m.d; let mut co = vec![cz(); dd]; let v = z(&m.rest[..2 * m.d]);
                    let error = trajectory::jump_trajectory(&m.model(false).unwrap(), &zc(&m.rest[..2 * m.d]), 1.0, &[], &mut co, &mut vec![cz(); 5 * dd * dd]).unwrap_err();
                    failure(|det| {
                        let (mut o, mut w) = (vec![sz(); m.d], vec![sz(); 5 * dd * dd]);
                        let mut count = 7usize;
                        // SAFETY: live disjoint buffers; all lengths fit their buffers.
                        let c = unsafe { $p13(m.d, m.h.as_ptr(), m.h.len(), m.j.as_ptr(), m.j.len(), m.r.as_ptr(), m.r.len(), v.as_ptr(), v.len(), 1.0, [].as_ptr(), 0, o.as_mut_ptr(), o.len(), w.as_mut_ptr(), w.len(), &raw mut count, det) };
                        (c, [zb(&o), zb(&w), vec![nb(count)]].concat())
                    }, error, 2);
                }
                #[test] fn generator_rhs() {
                    let m = Md::get("lindblad_rhs"); let (dd, rho) = (m.d * m.d, z(&m.rest));
                    check(|bad, nul, det| {
                        let (mut o, mut w) = (vec![sz(); dd], vec![sz(); 2 * dd]);
                        // SAFETY: live disjoint buffers with the stated lengths; null out is allowed to fail.
                        let c = unsafe { $rhs(if bad { 0 } else { m.d }, m.h.as_ptr(), m.h.len(), m.j.as_ptr(), m.j.len(), m.r.as_ptr(), m.r.len(), rho.as_ptr(), rho.len(), if nul { null_mut() } else { o.as_mut_ptr() }, o.len(), w.as_mut_ptr(), w.len(), det) };
                        (c, zb(&o))
                    }, |bad| { let mut o = vec![cz(); dd]; lindblad_rhs(&m.model(bad)?, &zc(&m.rest), &mut o, &mut vec![cz(); 2 * dd])?; Ok(cb(&o)) }, 2563, "out");
                }
                #[test] fn generator_liouvillian() {
                    let m = Md::get("liouvillian"); let dd = m.d * m.d;
                    check(|bad, nul, det| {
                        let (mut o, mut w) = (vec![sz(); dd * dd], vec![sz(); dd]);
                        // SAFETY: live disjoint buffers with the stated lengths.
                        let c = unsafe { $liou(if bad { 0 } else { m.d }, m.h.as_ptr(), m.h.len(), m.j.as_ptr(), m.j.len(), m.r.as_ptr(), m.r.len(), if nul { null_mut() } else { o.as_mut_ptr() }, o.len(), w.as_mut_ptr(), w.len(), det) };
                        (c, zb(&o))
                    }, |bad| { let mut o = vec![cz(); dd * dd]; liouvillian(&m.model(bad)?, &mut o, &mut vec![cz(); dd])?; Ok(cb(&o)) }, 2051, "out");
                }
                #[test] fn generator_effective_hamiltonian() {
                    let m = Md::get("effective_hamiltonian"); let dd = m.d * m.d;
                    check(|bad, nul, det| {
                        let mut o = vec![sz(); dd];
                        // SAFETY: live buffers with the stated lengths.
                        let c = unsafe { $heff(if bad { 0 } else { m.d }, m.h.as_ptr(), m.h.len(), m.j.as_ptr(), m.j.len(), m.r.as_ptr(), m.r.len(), if nul { null_mut() } else { o.as_mut_ptr() }, o.len(), det) };
                        (c, zb(&o))
                    }, |bad| { let mut o = vec![cz(); dd]; effective_hamiltonian(&m.model(bad)?, &mut o)?; Ok(cb(&o)) }, 2051, "out");
                }
                #[test] fn adaptive_evolve() {
                    let m = Md::get("evolve_adaptive"); let (dd, k) = (m.d * m.d, m.rest.len());
                    let (rho, t, tol) = (z(&m.rest[..2 * dd]), m.rest[k - 2], m.rest[k - 1]);
                    check(|bad, nul, det| {
                        let (mut o, mut w, mut n) = (vec![sz(); dd], vec![sz(); 12 * dd], 7usize);
                        // SAFETY: live disjoint buffers with the stated lengths.
                        let c = unsafe { $adapt(if bad { 0 } else { m.d }, m.h.as_ptr(), m.h.len(), m.j.as_ptr(), m.j.len(), m.r.as_ptr(), m.r.len(), rho.as_ptr(), rho.len(), t, tol, if nul { null_mut() } else { o.as_mut_ptr() }, o.len(), w.as_mut_ptr(), w.len(), &mut n, det) };
                        (c, [zb(&o), vec![nb(n)]].concat())
                    }, |bad| {
                        let mut o = vec![cz(); dd];
                        let n = evolve_adaptive(&m.model(bad)?, &zc(&m.rest[..2 * dd]), t, tol, &mut o, &mut vec![cz(); 12 * dd])?;
                        Ok([cb(&o), vec![nb(n)]].concat())
                    }, 3075, "out");
                }
                #[test] fn jumps_normalize() {
                    let (dims, v) = fx("normalize_ket"); let (d, p) = (dims[0], z(&v));
                    check(|bad, nul, det| {
                        let (mut o, mut n) = (vec![sz(); d], 7.0);
                        // SAFETY: live buffers with the stated lengths.
                        let c = unsafe { $norm(if bad { 0 } else { d }, p.as_ptr(), p.len(), if nul { null_mut() } else { o.as_mut_ptr() }, o.len(), &mut n, det) };
                        (c, [zb(&o), vec![b(n)]].concat())
                    }, |bad| { let mut o = vec![cz(); d]; let n = normalize_ket(if bad { 0 } else { d }, &zc(&v), &mut o)?; Ok([cb(&o), vec![b(n)]].concat()) }, 1027, "out");
                }
                #[test] fn jumps_probabilities() {
                    let m = Md::get("jump_probabilities"); let p = z(&m.rest);
                    check(|bad, nul, det| {
                        let (mut o, mut s) = (vec![7.0; m.r.len()], 7.0);
                        // SAFETY: live buffers with the stated lengths.
                        let c = unsafe { $jp(if bad { 0 } else { m.d }, m.h.as_ptr(), m.h.len(), m.j.as_ptr(), m.j.len(), m.r.as_ptr(), m.r.len(), p.as_ptr(), p.len(), if nul { null_mut() } else { o.as_mut_ptr() }, o.len(), &mut s, det) };
                        (c, [rb(&o), vec![b(s)]].concat())
                    }, |bad| { let mut o = vec![0.0; m.r.len()]; let s = jump_probabilities(&m.model(bad)?, &zc(&m.rest), &mut o)?; Ok([rb(&o), vec![b(s)]].concat()) }, 2563, "out");
                }
                #[test] fn jumps_apply() {
                    let m = Md::get("apply_jump"); let p = z(&m.rest);
                    check(|bad, nul, det| {
                        let mut o = vec![sz(); m.d];
                        // SAFETY: live buffers with the stated lengths.
                        let c = unsafe { $aj(if bad { 0 } else { m.d }, m.h.as_ptr(), m.h.len(), m.j.as_ptr(), m.j.len(), m.r.as_ptr(), m.r.len(), m.which, p.as_ptr(), p.len(), if nul { null_mut() } else { o.as_mut_ptr() }, o.len(), det) };
                        (c, zb(&o))
                    }, |bad| { let mut o = vec![cz(); m.d]; apply_jump(&m.model(bad)?, m.which, &zc(&m.rest), &mut o)?; Ok(cb(&o)) }, 2819, "out");
                }
                #[test] fn observe_expectation() {
                    let (dims, v) = fx("expectation"); let (d, k) = (dims[0], 2 * dims[0] * dims[0]); let (op, rho) = (z(&v[..k]), z(&v[k..]));
                    check(|bad, nul, det| {
                        let mut o = [sz()];
                        // SAFETY: live buffers with the stated lengths.
                        let c = unsafe { $ex(if bad { 0 } else { d }, op.as_ptr(), op.len(), rho.as_ptr(), rho.len(), if nul { null_mut() } else { o.as_mut_ptr() }, det) };
                        (c, zb(&o))
                    }, |bad| Ok(cb(&[expectation(if bad { 0 } else { d }, &zc(&v[..k]), &zc(&v[k..]))?])), 1539, "out");
                }
                #[test] fn observe_trace() {
                    let (dims, v) = fx("trace_of"); let (d, a) = (dims[0], z(&v));
                    check(|bad, nul, det| {
                        let mut o = [sz()];
                        // SAFETY: live buffers with the stated lengths.
                        let c = unsafe { $tr(if bad { 0 } else { d }, a.as_ptr(), a.len(), if nul { null_mut() } else { o.as_mut_ptr() }, det) };
                        (c, zb(&o))
                    }, |bad| Ok(cb(&[trace_of(if bad { 0 } else { d }, &zc(&v))?])), 1027, "out");
                }
                macro_rules! real1 { ($name:ident, $row:literal, $c:ident, $core:ident) => {
                    #[test] fn $name() {
                        let (dims, v) = fx($row); let (d, a) = (dims[0], z(&v));
                        check(|bad, nul, det| {
                            let mut o = 7.0;
                            // SAFETY: live buffers with the stated lengths.
                            let c = unsafe { $c(if bad { 0 } else { d }, a.as_ptr(), a.len(), if nul { null_mut() } else { &mut o }, det) };
                            (c, vec![b(o)])
                        }, |bad| Ok(vec![b($core(if bad { 0 } else { d }, &zc(&v))?)]), 1027, "out");
                    }
                }; }
                real1!(observe_defect, "hermiticity_defect", $hd, hermiticity_defect);
                real1!(observe_purity, "purity_of", $pu, purity_of);
                #[test] fn observe_eigenvalues() {
                    let (dims, v) = fo("hermitian_eigenvalues", false); let (d, a) = (dims[0], z(&v));
                    check(|bad, nul, det| {
                        let (mut o, mut w) = (vec![7.0; d], vec![sz(); d * d]);
                        // SAFETY: live buffers with the stated lengths.
                        let c = unsafe { $ev(if bad { 0 } else { d }, a.as_ptr(), a.len(), if nul { null_mut() } else { o.as_mut_ptr() }, o.len(), w.as_mut_ptr(), w.len(), det) };
                        (c, rb(&o))
                    }, |bad| { let mut o = vec![0.0; d]; hermitian_eigenvalues(if bad { 0 } else { d }, &zc(&v), &mut o, &mut vec![cz(); d * d])?; Ok(rb(&o)) }, 1027, "out");
                }
                #[test] fn observe_entropy() {
                    let (dims, v) = fo("von_neumann_entropy", false); let (d, a) = (dims[0], z(&v));
                    check(|bad, nul, det| {
                        let (mut o, mut w) = (7.0, vec![sz(); d * d + d]);
                        // SAFETY: live buffers with the stated lengths.
                        let c = unsafe { $vn(if bad { 0 } else { d }, a.as_ptr(), a.len(), w.as_mut_ptr(), w.len(), if nul { null_mut() } else { &mut o }, det) };
                        (c, vec![b(o)])
                    }, |bad| Ok(vec![b(von_neumann_entropy(if bad { 0 } else { d }, &zc(&v), &mut vec![cz(); d * d + d])?)]), 1539, "out");
                }
                macro_rules! pair { ($name:ident, $row:literal, $c:ident, $core:ident, $w:expr) => {
                    #[test] fn $name() {
                        let (dims, v) = fo($row, true); let (d, k) = (dims[0], 2 * dims[0] * dims[0]); let (r, s, wn) = (z(&v[..k]), z(&v[k..2 * k]), $w(d));
                        check(|bad, nul, det| {
                            let (mut o, mut w) = (7.0, vec![sz(); wn]);
                            // SAFETY: live buffers with the stated lengths.
                            let c = unsafe { $c(if bad { 0 } else { d }, r.as_ptr(), r.len(), s.as_ptr(), s.len(), w.as_mut_ptr(), w.len(), if nul { null_mut() } else { &mut o }, det) };
                            (c, vec![b(o)])
                        }, |bad| Ok(vec![b($core(if bad { 0 } else { d }, &zc(&v[..k]), &zc(&v[k..2 * k]), &mut vec![cz(); wn])?)]), 2051, "out");
                    }
                }; }
                pair!(observe_trace_distance, "trace_distance", $td, trace_distance, |d: usize| d * d + d);
                pair!(observe_fidelity, "state_fidelity", $sf, state_fidelity, |d: usize| 4 * d * d);
                #[test] fn observe_eigensystem() {
                    let (dims, v) = fo("hermitian_eigensystem", false); let (d, a) = (dims[0], z(&v));
                    check(|bad, nul, det| {
                        let (mut o, mut x, mut w) = (vec![7.0; d], vec![sz(); d * d], vec![sz(); d * d]);
                        // SAFETY: live buffers with the stated lengths.
                        let c = unsafe { $es(if bad { 0 } else { d }, a.as_ptr(), a.len(), w.as_mut_ptr(), w.len(), if nul { null_mut() } else { o.as_mut_ptr() }, o.len(), x.as_mut_ptr(), x.len(), det) };
                        (c, [rb(&o), zb(&x)].concat())
                    }, |bad| {
                        let (mut o, mut x) = (vec![0.0; d], vec![cz(); d * d]);
                        hermitian_eigensystem(if bad { 0 } else { d }, &zc(&v), &mut o, &mut x, &mut vec![cz(); d * d])?;
                        Ok([rb(&o), cb(&x)].concat())
                    }, 1539, "values");
                }
            }
        };
    }
    suite!(c64, f64, "../../tests/fixtures/values.tsv", "../../tests/data/entropy.tsv", "../../tests/data/fidelity.tsv", rm_lindblad_lindblad_rhs, rm_lindblad_liouvillian, rm_lindblad_effective_hamiltonian,
        rm_lindblad_evolve_adaptive, rm_lindblad_normalize_ket, rm_lindblad_jump_probabilities, rm_lindblad_apply_jump, rm_lindblad_expectation,
        rm_lindblad_trace_of, rm_lindblad_hermiticity_defect, rm_lindblad_purity_of, rm_lindblad_hermitian_eigenvalues,
        rm_lindblad_von_neumann_entropy, rm_lindblad_trace_distance, rm_lindblad_hermitian_eigensystem, rm_lindblad_state_fidelity,
        rm_lindblad_propagator, rm_lindblad_evolve_exact, rm_lindblad_two_time_correlation, rm_lindblad_correlation_series, rm_lindblad_qubit_relaxation, rm_lindblad_driven_qubit_steady_state, rm_lindblad_qubit_thermal_relaxation, rm_lindblad_bloch_vector, rm_lindblad_bloch_state, rm_lindblad_evolve_rk4, rm_lindblad_evolve_rk4_driven, rm_lindblad_steady_state, rm_lindblad_no_jump_evolve, rm_lindblad_jump_trajectory);
    suite!(c32, f32, "../../tests/fixtures/values_f32.tsv", "../../tests/data/entropy_f32.tsv", "../../tests/data/fidelity_f32.tsv", rm_lindblad_lindblad_rhs_f32, rm_lindblad_liouvillian_f32, rm_lindblad_effective_hamiltonian_f32,
        rm_lindblad_evolve_adaptive_f32, rm_lindblad_normalize_ket_f32, rm_lindblad_jump_probabilities_f32, rm_lindblad_apply_jump_f32, rm_lindblad_expectation_f32,
        rm_lindblad_trace_of_f32, rm_lindblad_hermiticity_defect_f32, rm_lindblad_purity_of_f32, rm_lindblad_hermitian_eigenvalues_f32,
        rm_lindblad_von_neumann_entropy_f32, rm_lindblad_trace_distance_f32, rm_lindblad_hermitian_eigensystem_f32, rm_lindblad_state_fidelity_f32,
        rm_lindblad_propagator_f32, rm_lindblad_evolve_exact_f32, rm_lindblad_two_time_correlation_f32, rm_lindblad_correlation_series_f32, rm_lindblad_qubit_relaxation_f32, rm_lindblad_driven_qubit_steady_state_f32, rm_lindblad_qubit_thermal_relaxation_f32, rm_lindblad_bloch_vector_f32, rm_lindblad_bloch_state_f32, rm_lindblad_evolve_rk4_f32, rm_lindblad_evolve_rk4_driven_f32, rm_lindblad_steady_state_f32, rm_lindblad_no_jump_evolve_f32, rm_lindblad_jump_trajectory_f32);
    check_expm!(expm_f64, f64, rm_lindblad_complex_expm);
    check_expm!(expm_f32, f32, rm_lindblad_complex_expm_f32);
    #[test]
    fn layouts_and_metadata() {
        assert_eq!(size_of::<RmLindbladErrorDetail>(), 208);
        macro_rules! offsets {
            ($($f:ident),*) => { [$(offset_of!(RmLindbladErrorDetail, $f)),*] };
        }
        assert_eq!(offsets!(code, set, expected, found, index, expected_value, found_value, field, reason),
            [0, 4, 8, 16, 24, 32, 40, 48, 80]);
        assert_eq!((size_of::<RmLindbladComplex<f64>>(), size_of::<RmLindbladComplex<f32>>()), (16, 8));
        assert_eq!((offset_of!(RmLindbladComplex<f64>, re), offset_of!(RmLindbladComplex<f32>, re)), (0, 0));
        assert_eq!((offset_of!(RmLindbladComplex<f64>, im), offset_of!(RmLindbladComplex<f32>, im)), (8, 4));
        // SAFETY: fixed functions return static null-terminated texts.
        let version = unsafe { core::ffi::CStr::from_ptr(rm_lindblad_version()) };
        assert_eq!(version.to_bytes(), ricemath_lindblad::VERSION.as_bytes());
        for (code, name) in [(0, c"ok"), (257, c"invalid_input"), (2, c"no_value"),
            (515, c"null_pointer"), (4, c"panic"), (5, c"unknown_error"), (255, c"unknown")] {
            assert_eq!(rm_lindblad_error_kind(code), code & 255);
            // SAFETY: kind names are static null-terminated texts.
            let actual = unsafe { core::ffi::CStr::from_ptr(rm_lindblad_error_kind_name(code)) };
            assert_eq!(actual, name);
        }
    }
    #[test]
    fn mapping_and_text() {
        let e = Error::InvalidInput { name: "core", reason: "reason" };
        assert_eq!(error_code(&e, &[&[], &["alias", "core"]]), 513);
        assert_eq!(error_code(&e, &[]), 1);
        let d = fault_of(&e, &[]).detail();
        assert_eq!(d.set, 0);
        assert_eq!((d.expected, d.found, d.index), (0, 0, 0));
        assert_eq!((d.expected_value.to_bits(), d.found_value.to_bits()), (0, 0));
        assert_eq!(text::<4>("aéé"), [97, c_char::from_ne_bytes([195]), c_char::from_ne_bytes([169]), 0]);
        assert_eq!(text::<3>("aé"), [97, 0, 0]);
    }
    #[cfg(feature = "std")]
    #[test]
    fn caught_panic() {
        let e = run(&[], || panic!("test panic")).unwrap_err();
        assert_eq!(e.code, 4);
        assert_eq!(e.detail().reason, text("the library had an internal error"));
    }
}
