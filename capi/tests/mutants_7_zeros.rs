//! C caller checks for zero eigenvalue staging and paired eigenvector outputs.
use core::ffi::CStr;
use ricemath_lindblad::observe::hermitian_eigensystem;
use ricemath_lindblad::{Complex, Error};
use ricemath_lindblad_capi as capi;

macro_rules! zero_eigensystem {
    ($test:ident, $t:ty, $call:ident) => {
        #[test]
        fn $test() {
            // Given a zero matrix at either dimension bound, when C computes its eigensystem, then core bits and tails agree.
            for d in [1, 16] {
                let matrix = [Complex::<$t>::zero(); 256];
                let input = matrix.map(|z| capi::RmLindbladComplex { re: z.re, im: z.im });
                let sentinel: $t = -7.0;
                let mut expected_values = [sentinel; 17];
                let mut expected_vectors = [Complex::real(sentinel); 257];
                let mut core_work = [Complex::zero(); 1024];
                hermitian_eigensystem(
                    d,
                    &matrix[..d * d],
                    &mut expected_values,
                    &mut expected_vectors,
                    &mut core_work,
                )
                .unwrap();
                for len in [0, d, d + 1] {
                    let mut values = [sentinel; 17];
                    let mut vectors = [capi::RmLindbladComplex {
                        re: sentinel,
                        im: 0.0,
                    }; 257];
                    let mut work = [capi::RmLindbladComplex {
                        re: sentinel,
                        im: sentinel,
                    }; 1024];
                    let mut detail = core::mem::MaybeUninit::uninit();
                    // SAFETY: all buffers and detail are disjoint, aligned and live for their declared lengths.
                    let code = unsafe {
                        capi::$call(
                            d,
                            input.as_ptr(),
                            d * d,
                            work.as_mut_ptr(),
                            work.len(),
                            values.as_mut_ptr(),
                            len,
                            vectors.as_mut_ptr(),
                            vectors.len(),
                            detail.as_mut_ptr(),
                        )
                    };
                    let (wanted_code, kind, kind_name, field, reason) = if len == 0 {
                        // Given zero values capacity, when validation fails, then both outputs are preserved and core text agrees.
                        let error = hermitian_eigensystem(
                            d,
                            &matrix[..d * d],
                            &mut [],
                            &mut expected_vectors,
                            &mut core_work,
                        )
                        .unwrap_err();
                        let Error::InvalidInput { name, reason } = error else {
                            panic!("expected a short-output error");
                        };
                        (1537, 1, c"invalid_input", name, reason)
                    } else {
                        (0, 0, c"ok", "", "")
                    };
                    assert_eq!(code, wanted_code);
                    check_kind(code, kind, kind_name);
                    // SAFETY: the completed call initializes every field of non-null detail.
                    let detail = unsafe { detail.assume_init() };
                    check_detail(&detail, wanted_code, field, reason);
                    for (actual, expected) in values.into_iter().zip(expected_values) {
                        let wanted = if len == 0 { sentinel } else { expected };
                        assert_eq!(actual.to_bits(), wanted.to_bits());
                    }
                    for (actual, expected) in vectors.into_iter().zip(expected_vectors) {
                        let wanted = if len == 0 {
                            Complex::real(sentinel)
                        } else {
                            expected
                        };
                        assert_eq!(actual.re.to_bits(), wanted.re.to_bits());
                        assert_eq!(actual.im.to_bits(), wanted.im.to_bits());
                    }
                }
            }
        }
    };
}

fn check_kind(code: i32, kind: i32, name: &CStr) {
    assert_eq!(capi::rm_lindblad_error_kind(code), kind);
    let pointer = capi::rm_lindblad_error_kind_name(code);
    // SAFETY: the exported helper returns a static nul-terminated string.
    let actual = unsafe { CStr::from_ptr(pointer) };
    assert_eq!(actual, name);
}

fn check_detail(detail: &capi::RmLindbladErrorDetail, code: i32, field: &str, reason: &str) {
    assert_eq!((detail.code, detail.set), (code, 0));
    assert_eq!((detail.expected, detail.found, detail.index), (0, 0, 0));
    assert_eq!(detail.expected_value.to_bits(), 0);
    assert_eq!(detail.found_value.to_bits(), 0);
    assert_eq!(detail.field.map(|c| c.to_ne_bytes()[0]), padded(field));
    assert_eq!(detail.reason.map(|c| c.to_ne_bytes()[0]), padded(reason));
}

fn padded<const N: usize>(s: &str) -> [u8; N] {
    let mut output = [0; N];
    for (dst, src) in output.iter_mut().take(N.saturating_sub(1)).zip(s.bytes()) {
        *dst = src;
    }
    output
}

zero_eigensystem!(zero_eigensystem_f64, f64, rm_lindblad_hermitian_eigensystem);
zero_eigensystem!(
    zero_eigensystem_f32,
    f32,
    rm_lindblad_hermitian_eigensystem_f32
);
