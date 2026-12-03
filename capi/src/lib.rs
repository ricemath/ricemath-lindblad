//! Stateless C boundary for the Lindblad library.
#![cfg_attr(not(feature = "std"), no_std)]
use core::ffi::c_char;
use ricemath_lindblad::observe::{hermitian_eigensystem, hermitian_eigenvalues, state_fidelity, trace_distance, von_neumann_entropy};
use ricemath_lindblad::{Complex, Error, Float, MAX_SUPER, Model, apply_jump, complex_expm, effective_hamiltonian};
use ricemath_lindblad::{evolve_adaptive, expectation, hermiticity_defect, jump_probabilities, lindblad_rhs};
use ricemath_lindblad::{liouvillian, normalize_ket, purity_of, trace_of};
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
/// Argument rules of every C function. `f64` is `double`; the generic float type gives an f64
/// function and an `_f32` twin with `float`; integers keep their width (`u64` is `uint64_t`, `i64`
/// `int64_t`, `usize` `size_t`, `u32` `uint32_t`); `bool` is `int32_t` 0 or 1; a slice is a pointer
/// and a `size_t` length (an empty slice is a pointer that is not null with length 0); a result
/// struct is a `#[repr(C)]` mirror with a `From` of the core struct; an `Option` result is the
/// value and an `int32_t` flag; a `Vec` result is a caller buffer, its capacity and a written
/// count; a callback is a C function pointer with a `void *ctx`; an enum without data is an
/// `int32_t` code. Kinds here: `size`, `real`, `input`/`output` (complex), `rin`/`rout` (real
/// pointer; a scalar result is a `rout` of one value) and `sout` (a `size_t` result).
#[rustfmt::skip]
macro_rules! abi {
    (size, $t:ty) => { usize }; (real, $t:ty) => { $t }; (input, $t:ty) => { *const RmLindbladComplex<$t> }; (output, $t:ty) => { *mut RmLindbladComplex<$t> };
    (rin, $t:ty) => { *const $t }; (rout, $t:ty) => { *mut $t }; (sout, $t:ty) => { *mut usize };
}
#[rustfmt::skip]
macro_rules! null {
    ($p:ident, size) => { false }; ($p:ident, real) => { false }; ($p:ident, input) => { $p.is_null() }; ($p:ident, output) => { $p.is_null() };
    ($p:ident, rin) => { $p.is_null() }; ($p:ident, rout) => { $p.is_null() }; ($p:ident, sout) => { $p.is_null() };
}
#[rustfmt::skip]
macro_rules! names { ($p:ident) => { &[stringify!($p)] }; }
macro_rules! export {
    ($doc:literal, $f:ident, $g:ident, ($($p:ident: $kind:ident),*), $body:expr) => {
        #[doc = concat!($doc, "\n\n# Safety\nNon-null pointers must be aligned and valid for their stated counts; inputs must be initialized. Buffers and detail must be disjoint. Null detail is allowed. Large matrices require at least 16 MiB of stack.")]
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f($($p: abi!($kind, f64)),*, detail: *mut RmLindbladErrorDetail) -> i32 {
            let result = run(&[$((null!($p, $kind), stringify!($p))),*], || {
                let params: &[&[&str]] = &[$(names!($p)),*];
                (|| -> Result<(), Error> { $body })().map_err(|e| fault_of(&e, params))
            });
            // SAFETY: detail is null or satisfies the documented boundary contract.
            unsafe { finish(result, detail) }
        }
        #[doc = concat!($doc, "\n\n# Safety\nNon-null pointers must be aligned and valid for their stated counts; inputs must be initialized. Buffers and detail must be disjoint. Null detail is allowed. Large matrices require at least 16 MiB of stack.")]
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $g($($p: abi!($kind, f32)),*, detail: *mut RmLindbladErrorDetail) -> i32 {
            let result = run(&[$((null!($p, $kind), stringify!($p))),*], || {
                let params: &[&[&str]] = &[$(names!($p)),*];
                (|| -> Result<(), Error> { $body })().map_err(|e| fault_of(&e, params))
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
macro_rules! ld { ($p:ident, $l:ident, $n:literal) => {
    // SAFETY: the pointer is non-null (checked by run) and valid for its length (C contract).
    unsafe { load::<_, $n>($p, $l, stringify!($p)) }?
}; }
macro_rules! st { ($p:ident, $b:expr, $c:expr) => {
    // SAFETY: the pointer is non-null and valid for the written count (C contract).
    unsafe { store($p, $b, $c) }
}; }
macro_rules! rst { ($p:ident, $b:expr, $c:expr) => {
    // SAFETY: the pointer is non-null and valid for the written count (C contract).
    unsafe { rstore($p, $b, $c) }
}; }
macro_rules! pt { ($p:ident, $v:expr) => {
    // SAFETY: the result pointer is non-null and valid for one value (C contract).
    unsafe { put($p, $v) }
}; }
macro_rules! mdl { ($d:ident, $h:ident, $hl:ident, $j:ident, $jl:ident, $r:ident, $rl:ident) => {
    Mdl { d: $d, h: $h, hl: $hl, j: $j, jl: $jl, r: $r, rl: $rl }
}; }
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
    liouvillian(m, o.m(), w.m())?;
    let nn = m.dim() * m.dim();
    st!(out, o.s(), nn * nn);
    Ok(())
}
export!("Evaluate the Lindblad right-hand side for the model and state rho.", rm_lindblad_lindblad_rhs, rm_lindblad_lindblad_rhs_f32,
    (d: size, h: input, h_len: size, jumps: input, jumps_len: size, rates: rin, rates_len: size, rho: input, rho_len: size, out: output, out_len: size, work: output, work_len: size), {
    with_model(mdl!(d, h, h_len, jumps, jumps_len, rates, rates_len), |m| {
        let r = ld!(rho, rho_len, 256);
        let (mut o, mut w) = (Buf::<_, 256>::blank(out_len), Buf::<_, 512>::blank(work_len));
        lindblad_rhs(m, r.s(), o.m(), w.m())?;
        st!(out, o.s(), m.dim() * m.dim());
        Ok(())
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
        effective_hamiltonian(m, o.m())?;
        st!(out, o.s(), m.dim() * m.dim());
        Ok(())
    })
});
export!("Integrate rho0 to time t with step control; steps gets the accepted step count.", rm_lindblad_evolve_adaptive, rm_lindblad_evolve_adaptive_f32,
    (d: size, h: input, h_len: size, jumps: input, jumps_len: size, rates: rin, rates_len: size, rho0: input, rho0_len: size, t: real, tol: real, out: output, out_len: size, work: output, work_len: size, steps: sout), {
    with_model(mdl!(d, h, h_len, jumps, jumps_len, rates, rates_len), |m| {
        let r = ld!(rho0, rho0_len, 256);
        let (mut o, mut w) = (Buf::<_, 256>::blank(out_len), Buf::<_, 3072>::blank(work_len));
        let n = evolve_adaptive(m, r.s(), t, tol, o.m(), w.m())?;
        st!(out, o.s(), m.dim() * m.dim());
        pt!(steps, n);
        Ok(())
    })
});
export!("Write psi / |psi| and its norm.", rm_lindblad_normalize_ket, rm_lindblad_normalize_ket_f32,
    (d: size, psi: input, psi_len: size, out: output, out_len: size, norm: rout), {
    let p = ld!(psi, psi_len, 16);
    let mut o = Buf::<_, 16>::blank(out_len);
    let n = normalize_ket(d, p.s(), o.m())?;
    st!(out, o.s(), d);
    pt!(norm, n);
    Ok(())
});
export!("Write the jump rates (one per operator) and their sum.", rm_lindblad_jump_probabilities, rm_lindblad_jump_probabilities_f32,
    (d: size, h: input, h_len: size, jumps: input, jumps_len: size, rates: rin, rates_len: size, psi: input, psi_len: size, out: rout, out_len: size, total: rout), {
    with_model(mdl!(d, h, h_len, jumps, jumps_len, rates, rates_len), |m| {
        let p = ld!(psi, psi_len, 16);
        let mut o = zeros::<_, 4096>();
        let s = jump_probabilities(m, p.s(), o.get_mut(..out_len.min(4096)).unwrap_or(&mut []))?;
        rst!(out, &o, m.jump_count());
        pt!(total, s);
        Ok(())
    })
});
export!("Write the normalized state after jump `which`.", rm_lindblad_apply_jump, rm_lindblad_apply_jump_f32,
    (d: size, h: input, h_len: size, jumps: input, jumps_len: size, rates: rin, rates_len: size, which: size, psi: input, psi_len: size, out: output, out_len: size), {
    with_model(mdl!(d, h, h_len, jumps, jumps_len, rates, rates_len), |m| {
        let p = ld!(psi, psi_len, 16);
        let mut o = Buf::<_, 16>::blank(out_len);
        apply_jump(m, which, p.s(), o.m())?;
        st!(out, o.s(), m.dim());
        Ok(())
    })
});
export!("Write Tr(op rho).", rm_lindblad_expectation, rm_lindblad_expectation_f32,
    (d: size, op: input, op_len: size, rho: input, rho_len: size, out: output), {
    let (a, r) = (ld!(op, op_len, 256), ld!(rho, rho_len, 256));
    st!(out, &[expectation(d, a.s(), r.s())?], 1);
    Ok(())
});
export!("Write the trace of a.", rm_lindblad_trace_of, rm_lindblad_trace_of_f32, (d: size, a: input, a_len: size, out: output), {
    let m = ld!(a, a_len, 256);
    st!(out, &[trace_of(d, m.s())?], 1);
    Ok(())
});
export!("Write the largest entry of |a - a^H|.", rm_lindblad_hermiticity_defect, rm_lindblad_hermiticity_defect_f32, (d: size, a: input, a_len: size, out: rout), {
    let m = ld!(a, a_len, 256);
    pt!(out, hermiticity_defect(d, m.s())?);
    Ok(())
});
export!("Write the purity Re Tr(rho rho).", rm_lindblad_purity_of, rm_lindblad_purity_of_f32, (d: size, rho: input, rho_len: size, out: rout), {
    let m = ld!(rho, rho_len, 256);
    pt!(out, purity_of(d, m.s())?);
    Ok(())
});
export!("Write the d ascending eigenvalues of a Hermitian matrix.", rm_lindblad_hermitian_eigenvalues, rm_lindblad_hermitian_eigenvalues_f32,
    (d: size, a: input, a_len: size, out: rout, out_len: size, work: output, work_len: size), {
    let m = ld!(a, a_len, 256);
    let (mut v, mut w) = (zeros::<_, 16>(), Buf::<_, 1024>::blank(work_len));
    hermitian_eigenvalues(d, m.s(), v.get_mut(..out_len.min(16)).unwrap_or(&mut []), w.m())?;
    rst!(out, &v, d);
    Ok(())
});
export!("Write the von Neumann entropy of rho.", rm_lindblad_von_neumann_entropy, rm_lindblad_von_neumann_entropy_f32,
    (d: size, rho: input, rho_len: size, work: output, work_len: size, out: rout), {
    let (m, mut w) = (ld!(rho, rho_len, 256), Buf::<_, 1024>::blank(work_len));
    pt!(out, von_neumann_entropy(d, m.s(), w.m())?);
    Ok(())
});
export!("Write the trace distance of two states.", rm_lindblad_trace_distance, rm_lindblad_trace_distance_f32,
    (d: size, rho: input, rho_len: size, sigma: input, sigma_len: size, work: output, work_len: size, out: rout), {
    let (a, b, mut w) = (ld!(rho, rho_len, 256), ld!(sigma, sigma_len, 256), Buf::<_, 1024>::blank(work_len));
    pt!(out, trace_distance(d, a.s(), b.s(), w.m())?);
    Ok(())
});
export!("Write the eigenvalues and eigenvectors (columns) of a Hermitian matrix.", rm_lindblad_hermitian_eigensystem, rm_lindblad_hermitian_eigensystem_f32,
    (d: size, a: input, a_len: size, work: output, work_len: size, values: rout, values_len: size, vectors: output, vectors_len: size), {
    let m = ld!(a, a_len, 256);
    let (mut v, mut x, mut w) = (zeros::<_, 16>(), Buf::<_, 256>::blank(vectors_len), Buf::<_, 1024>::blank(work_len));
    hermitian_eigensystem(d, m.s(), v.get_mut(..values_len.min(16)).unwrap_or(&mut []), x.m(), w.m())?;
    rst!(values, &v, d);
    st!(vectors, x.s(), d * d);
    Ok(())
});
export!("Write the fidelity of two states.", rm_lindblad_state_fidelity, rm_lindblad_state_fidelity_f32,
    (d: size, rho: input, rho_len: size, sigma: input, sigma_len: size, work: output, work_len: size, out: rout), {
    let (a, b, mut w) = (ld!(rho, rho_len, 256), ld!(sigma, sigma_len, 256), Buf::<_, 1024>::blank(work_len));
    pt!(out, state_fidelity(d, a.s(), b.s(), w.m())?);
    Ok(())
});
#[cfg(all(test, not(feature = "std")))]
extern crate std;
#[cfg(test)]
#[rustfmt::skip]
mod tests {
    use super::*;
    use core::mem::{offset_of, size_of};
    use core::ptr::{null, null_mut};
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
