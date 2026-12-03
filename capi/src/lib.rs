//! Stateless C boundary for the Lindblad library.
#![cfg_attr(not(feature = "std"), no_std)]

use core::ffi::c_char;
use ricemath_lindblad::{Complex, Error, Float, MAX_SUPER, complex_expm};

#[cfg(all(not(feature = "std"), target_os = "none"))]
#[panic_handler]
fn panic_handler(_: &core::panic::PanicInfo<'_>) -> ! {
    loop {
        core::hint::spin_loop();
    }
}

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
pub struct RmLindbladComplex<T> {
    /// Real part.
    pub re: T,
    /// Imaginary part.
    pub im: T,
}

/// Caller-owned details; `set` identifies numeric fields present in the core error.
#[repr(C)]
#[derive(Debug)]
pub struct RmLindbladErrorDetail {
    /// Full return code.
    pub code: i32,
    /// Presence flags.
    pub set: u32,
    /// Expected count.
    pub expected: u64,
    /// Found count.
    pub found: u64,
    /// Entry index.
    pub index: u64,
    /// Expected real value.
    pub expected_value: f64,
    /// Found real value.
    pub found_value: f64,
    /// Null-terminated core field name (or C name for a null pointer).
    pub field: [c_char; 32],
    /// Null-terminated explanation.
    pub reason: [c_char; 128],
}

impl Default for RmLindbladErrorDetail {
    fn default() -> Self {
        Self {
            code: 0,
            set: 0,
            expected: 0,
            found: 0,
            index: 0,
            expected_value: 0.0,
            found_value: 0.0,
            field: [0; 32],
            reason: [0; 128],
        }
    }
}

/// Stateless description of one failed call.
#[derive(Debug)]
pub struct Fault {
    code: i32,
    field: &'static str,
    reason: &'static str,
}

impl Fault {
    /// Materialize the caller-owned detail, with absent numeric fields zeroed.
    #[must_use]
    pub fn detail(&self) -> RmLindbladErrorDetail {
        RmLindbladErrorDetail {
            code: self.code,
            field: text(self.field),
            reason: text(self.reason),
            ..RmLindbladErrorDetail::default()
        }
    }
}

fn text<const N: usize>(s: &str) -> [c_char; N] {
    let mut result = [0; N];
    let mut end = s.len().min(N.saturating_sub(1));
    while !s.is_char_boundary(end) {
        end -= 1;
    }
    for (dst, b) in result.iter_mut().zip(s.bytes().take(end)) {
        *dst = c_char::from_ne_bytes([b]);
    }
    result
}

/// Encode an error using the first parameter whose aliases include its core name.
#[must_use]
pub fn error_code(e: &Error, params: &[&[&str]]) -> i32 {
    fault_of(e, params).code
}

/// Preserve the core field and reason while mapping its argument position.
#[must_use]
pub fn fault_of(e: &Error, params: &[&[&str]]) -> Fault {
    match *e {
        Error::InvalidInput { name, reason } => Fault {
            code: positioned(1, params.iter().position(|p| p.contains(&name))),
            field: name,
            reason,
        },
        Error::NoValue { reason } => Fault {
            code: 2,
            field: "",
            reason,
        },
        _ => Fault {
            code: 5,
            field: "",
            reason: "unknown core error",
        },
    }
}

fn positioned(kind: i32, pos: Option<usize>) -> i32 {
    pos.and_then(|p| i32::try_from(p).ok())
        .and_then(|p| p.checked_add(1))
        .and_then(|p| p.checked_mul(256))
        .and_then(|p| p.checked_add(kind))
        .unwrap_or(kind)
}

fn run(
    checks: &[(bool, &'static str)],
    call: impl FnOnce() -> Result<(), Fault>,
) -> Result<(), Fault> {
    if let Some((p, (_, name))) = checks.iter().enumerate().find(|(_, (bad, _))| *bad) {
        return Err(Fault {
            code: positioned(3, Some(p)),
            field: name,
            reason: "the pointer is null",
        });
    }
    #[cfg(feature = "std")]
    {
        std::panic::catch_unwind(core::panic::AssertUnwindSafe(call)).unwrap_or(Err(Fault {
            code: 4,
            field: "",
            reason: "the library had an internal error",
        }))
    }
    #[cfg(not(feature = "std"))]
    {
        call()
    }
}

unsafe fn put<T>(out: *mut T, value: T) {
    // SAFETY: the boundary contract provides a live, aligned writable output.
    unsafe {
        out.write(value);
    }
}

unsafe fn finish(result: Result<(), Fault>, detail: *mut RmLindbladErrorDetail) -> i32 {
    let d = result.map_or_else(|e| e.detail(), |()| RmLindbladErrorDetail::default());
    let code = d.code;
    if !detail.is_null() {
        // SAFETY: non-null detail is a separate aligned writable struct by the contract.
        unsafe {
            put(detail, d);
        }
    }
    code
}

macro_rules! abi {
    (size, $t:ty) => { usize }; (real, $t:ty) => { $t }; (input, $t:ty) => { *const RmLindbladComplex<$t> }; (output, $t:ty) => { *mut RmLindbladComplex<$t> };
}
#[rustfmt::skip]
macro_rules! null {
    ($p:ident, size) => { false }; ($p:ident, real) => { false }; ($p:ident, input) => { $p.is_null() }; ($p:ident, output) => { $p.is_null() };
}
#[rustfmt::skip]
macro_rules! names {
    ($p:ident) => { &[stringify!($p)] };
}
macro_rules! export {
    ($doc:literal, $f:ident, $g:ident, ($($p:ident: $kind:ident),*), $body:expr) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// Non-null pointers must be aligned and valid for their stated element counts.
        /// All buffers and detail must be disjoint; inputs must be initialized.
        /// Null detail is allowed. Large matrices require at least 8 MiB of stack.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f($($p: abi!($kind, f64)),*, detail: *mut RmLindbladErrorDetail) -> i32 {
            let result = run(&[$((null!($p, $kind), stringify!($p))),*], || {
                let params: &[&[&str]] = &[$(names!($p)),*];
                $body.map_err(|e| fault_of(&e, params))
            });
            // SAFETY: detail is null or satisfies the documented boundary contract.
            unsafe { finish(result, detail) }
        }
        #[doc = $doc]
        ///
        /// # Safety
        /// Non-null pointers must be aligned and valid for their stated element counts.
        /// All buffers and detail must be disjoint; inputs must be initialized.
        /// Null detail is allowed. Large matrices require at least 8 MiB of stack.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $g($($p: abi!($kind, f32)),*, detail: *mut RmLindbladErrorDetail) -> i32 {
            let result = run(&[$((null!($p, $kind), stringify!($p))),*], || {
                let params: &[&[&str]] = &[$(names!($p)),*];
                $body.map_err(|e| fault_of(&e, params))
            });
            // SAFETY: detail is null or satisfies the documented boundary contract.
            unsafe { finish(result, detail) }
        }
    };
}

/// Return the low-byte error kind.
#[unsafe(no_mangle)]
pub extern "C" fn rm_lindblad_error_kind(code: i32) -> i32 {
    code & 255
}
/// Return a static null-terminated kind name.
#[unsafe(no_mangle)]
pub extern "C" fn rm_lindblad_error_kind_name(code: i32) -> *const c_char {
    match rm_lindblad_error_kind(code) {
        0 => c"ok",
        1 => c"invalid_input",
        2 => c"no_value",
        3 => c"null_pointer",
        4 => c"panic",
        5 => c"unknown_error",
        _ => c"unknown",
    }
    .as_ptr()
}
static VERSION: [c_char; ricemath_lindblad::VERSION.len() + 1] = text_version();
const fn text_version() -> [c_char; ricemath_lindblad::VERSION.len() + 1] {
    let mut v = [0; ricemath_lindblad::VERSION.len() + 1];
    let mut dst: &mut [c_char] = &mut v;
    let mut src = ricemath_lindblad::VERSION.as_bytes();
    while let (Some((d, dt)), Some((s, st))) = (dst.split_first_mut(), src.split_first()) {
        *d = c_char::from_ne_bytes([*s]);
        dst = dt;
        src = st;
    }
    v
}
/// Return the static null-terminated core version.
#[unsafe(no_mangle)]
pub extern "C" fn rm_lindblad_version() -> *const c_char {
    VERSION.as_ptr()
}

#[derive(Clone, Copy)]
struct Expm<T> {
    n: usize,
    a: *const RmLindbladComplex<T>,
    t: T,
    out: *mut RmLindbladComplex<T>,
    work: *mut RmLindbladComplex<T>,
}

// Distinct non-inlined capacities avoid a maximum-size stack frame for small inputs.
#[inline(never)]
unsafe fn expm_buffer<T: Float, const N: usize, const W: usize>(c: &Expm<T>) -> Result<(), Error> {
    let (mut a, mut out, mut work) = (
        [Complex::zero(); N],
        [Complex::zero(); N],
        [Complex::zero(); W],
    );
    let nn = c.n * c.n;
    for (i, z) in a.iter_mut().take(nn).enumerate() {
        // SAFETY: validated n and the boundary contract cover nn input entries.
        let p = c.a.wrapping_add(i);
        // SAFETY: p is within the validated input buffer.
        let v = unsafe { p.read() };
        *z = Complex::new(v.re, v.im);
    }
    let input = a.get(..nn).unwrap_or(&[]);
    complex_expm(c.n, input, c.t, &mut out, &mut work)?;
    for (i, z) in out.iter().take(nn).enumerate() {
        // SAFETY: output has at least nn entries, and the core call succeeded.
        let p = unsafe { c.out.add(i) };
        // SAFETY: each output entry is written exactly once after success.
        unsafe {
            put(p, RmLindbladComplex { re: z.re, im: z.im });
        }
    }
    for (i, z) in work.iter().take(2 * nn).enumerate() {
        // SAFETY: workspace has at least 2 nn entries by validation.
        let p = unsafe { c.work.add(i) };
        // SAFETY: each workspace entry is within the caller's disjoint buffer.
        unsafe {
            put(p, RmLindbladComplex { re: z.re, im: z.im });
        }
    }
    Ok(())
}

unsafe fn expm<T: Float>(
    c: Expm<T>,
    a_len: usize,
    out_len: usize,
    work_len: usize,
) -> Result<(), Error> {
    let invalid = |name, reason| Error::InvalidInput { name, reason };
    if !(1..=MAX_SUPER).contains(&c.n) {
        return Err(invalid("n", "is outside its range"));
    }
    let nn = c.n * c.n;
    if a_len != nn {
        return Err(invalid("a", "has the wrong length"));
    }
    // SAFETY: a is non-null and valid for a_len entries by the boundary contract.
    let a = unsafe { core::slice::from_raw_parts(c.a, a_len) };
    if a.iter().any(|z| !z.re.is_finite() || !z.im.is_finite()) {
        return Err(invalid("a", "each entry must be finite"));
    }
    if !c.t.is_finite() {
        return Err(invalid("t", "must be finite"));
    }
    if out_len < nn {
        return Err(invalid("out", "is too short"));
    }
    if work_len < 2 * nn {
        return Err(invalid("work", "is too short"));
    }
    let f = match nn {
        1 => expm_buffer::<T, 1, 2>,
        2..=4 => expm_buffer::<T, 4, 8>,
        5..=16 => expm_buffer::<T, 16, 32>,
        17..=64 => expm_buffer::<T, 64, 128>,
        65..=256 => expm_buffer::<T, 256, 512>,
        257..=1024 => expm_buffer::<T, 1024, 2048>,
        1025..=4096 => expm_buffer::<T, 4096, 8192>,
        4097..=16384 => expm_buffer::<T, 16384, 32768>,
        _ => expm_buffer::<T, 65536, 131_072>,
    };
    // SAFETY: all dimensions and lengths are checked; the caller supplies valid buffers.
    unsafe { f(&c) }
}

export!("Compute exp(t A); t has the inverse unit of A.", rm_lindblad_complex_expm, rm_lindblad_complex_expm_f32, (n: size, a: input, a_len: size, t: real, out: output, out_len: size, work: output, work_len: size), {
    // SAFETY: run has checked null pointers; remaining obligations are the C contract.
    unsafe { expm(Expm { n, a, t, out, work }, a_len, out_len, work_len) }
});

#[cfg(all(test, not(feature = "std")))]
extern crate std;
#[cfg(test)]
mod tests {
    use super::*;
    use core::mem::{offset_of, size_of};
    use core::ptr::{null, null_mut};

    #[rustfmt::skip]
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
                let mut detail = RmLindbladErrorDetail::default();
                let mut expected = [Complex::zero(); 1];
                complex_expm(1, &[Complex::new(a.re, a.im)], args[2], &mut expected,
                    &mut [Complex::zero(); 2]).unwrap();
                // SAFETY: separate live buffers have the stated lengths.
                let code = unsafe { $call(1, &a, 1, args[2], &mut out, 1, work.as_mut_ptr(), 2, &mut detail) };
                assert_eq!(code, 0);
                assert_eq!(out.re.to_bits(), expected[0].re.to_bits());
                assert_eq!(out.im.to_bits(), expected[0].im.to_bits());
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
                    assert_eq!(detail.field, text(field));
                    assert_eq!(detail.reason, text(reason));
                    assert_eq!(out.re.to_bits(), saved.re.to_bits());
                    assert_eq!(out.im.to_bits(), saved.im.to_bits());
                }
                // SAFETY: null out is detected before all other checks.
                let code = unsafe { $call(0, &a, 1, args[2], null_mut(), 1, work.as_mut_ptr(), 2, &mut detail) };
                assert_eq!(code, 1283);
                assert_eq!(detail.field, text("out"));
                assert_eq!(detail.reason, text("the pointer is null"));
                // SAFETY: null detail is allowed, and null out is checked.
                assert_eq!(unsafe { $call(0, &a, 1, args[2], null_mut(), 1, work.as_mut_ptr(), 2, null_mut()) }, code);
                // SAFETY: both null pointers are checked in parameter order.
                assert_eq!(unsafe { $call(1, null(), 1, args[2], null_mut(), 1, work.as_mut_ptr(), 2, &mut detail) }, 515);
                assert_eq!(detail.field, text("a"));
                let large = RmLindbladComplex { re: <$t>::MAX, im: 0.0 };
                // SAFETY: live disjoint buffers; overflow is a core error.
                assert_eq!(unsafe { $call(1, &large, 1, <$t>::MAX, &mut out, 1, work.as_mut_ptr(), 2, &mut detail) }, 2);
                assert_eq!(detail.reason, text("the norm of t A overflows"));
                assert_eq!(out.re.to_bits(), saved.re.to_bits());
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
        assert_eq!(
            offsets!(
                code,
                set,
                expected,
                found,
                index,
                expected_value,
                found_value,
                field,
                reason
            ),
            [0, 4, 8, 16, 24, 32, 40, 48, 80]
        );
        assert_eq!(size_of::<RmLindbladComplex<f64>>(), 16);
        assert_eq!(size_of::<RmLindbladComplex<f32>>(), 8);
        assert_eq!(offset_of!(RmLindbladComplex<f64>, re), 0);
        assert_eq!(offset_of!(RmLindbladComplex<f32>, re), 0);
        assert_eq!(offset_of!(RmLindbladComplex<f64>, im), 8);
        assert_eq!(offset_of!(RmLindbladComplex<f32>, im), 4);
        // SAFETY: fixed functions return static null-terminated texts.
        let version = unsafe { core::ffi::CStr::from_ptr(rm_lindblad_version()) };
        assert_eq!(version.to_bytes(), ricemath_lindblad::VERSION.as_bytes());
        for (code, name) in [
            (0, c"ok"),
            (257, c"invalid_input"),
            (2, c"no_value"),
            (515, c"null_pointer"),
            (4, c"panic"),
            (5, c"unknown_error"),
            (255, c"unknown"),
        ] {
            assert_eq!(rm_lindblad_error_kind(code), code & 255);
            // SAFETY: kind names are static null-terminated texts.
            assert_eq!(
                unsafe { core::ffi::CStr::from_ptr(rm_lindblad_error_kind_name(code)) },
                name
            );
        }
    }

    #[test]
    fn mapping_and_text() {
        let e = Error::InvalidInput {
            name: "core",
            reason: "reason",
        };
        assert_eq!(error_code(&e, &[&[], &["alias", "core"]]), 513);
        assert_eq!(error_code(&e, &[]), 1);
        let d = fault_of(&e, &[]).detail();
        assert_eq!(d.set, 0);
        assert_eq!((d.expected, d.found, d.index), (0, 0, 0));
        assert_eq!(
            (d.expected_value.to_bits(), d.found_value.to_bits()),
            (0, 0)
        );
        assert_eq!(
            text::<4>("aéé"),
            [
                97,
                c_char::from_ne_bytes([195]),
                c_char::from_ne_bytes([169]),
                0
            ]
        );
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
