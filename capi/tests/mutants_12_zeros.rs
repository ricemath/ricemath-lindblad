//! C boundary checks for real zero staging in Bloch-vector output.
use core::ffi::CStr;
use ricemath_lindblad::qubit::bloch_vector;
use ricemath_lindblad::{Complex, Error};
use ricemath_lindblad_capi as capi;

macro_rules! bloch_staging {
    ($test:ident, $t:ty, $call:ident) => {
        #[test]
        fn $test() {
            // Given a state with signed zeros, when capacity crosses three, then C matches core bits and errors.
            let rho = [
                Complex::<$t>::real(0.5),
                Complex::new(0.0, -0.0),
                Complex::new(0.0, 0.0),
                Complex::real(0.5),
            ];
            let input = rho.map(|z| capi::RmLindbladComplex { re: z.re, im: z.im });
            for capacity in 0..=4 {
                let mut expected: [$t; 4] = [-7.0; 4];
                let result = bloch_vector(&rho, &mut expected[..capacity]);
                let (core_code, field, reason) = match result {
                    Ok(()) => (0, "", ""),
                    Err(Error::InvalidInput { name, reason }) => (769, name, reason),
                    Err(error) => panic!("unexpected core error: {error}"),
                };
                for null_output in [false, true] {
                    let mut output: [$t; 4] = [-7.0; 4];
                    let mut detail = core::mem::MaybeUninit::uninit();
                    let pointer = if null_output {
                        core::ptr::null_mut()
                    } else {
                        output.as_mut_ptr()
                    };
                    // SAFETY: all buffers are live and disjoint; null output is rejected before use.
                    let code = unsafe {
                        capi::$call(
                            input.as_ptr(),
                            input.len(),
                            pointer,
                            capacity,
                            detail.as_mut_ptr(),
                        )
                    };
                    let (wanted_code, field, reason) = if null_output {
                        (771, "out", "the pointer is null")
                    } else {
                        (core_code, field, reason)
                    };
                    assert_eq!(code, wanted_code);
                    assert_eq!(capi::rm_lindblad_error_kind(code), wanted_code & 255);
                    let wanted = if null_output { [-7.0; 4] } else { expected };
                    assert_eq!(output.map(<$t>::to_bits), wanted.map(<$t>::to_bits));
                    // SAFETY: each completed call writes the whole non-null detail.
                    let detail = unsafe { detail.assume_init() };
                    check_detail(&detail, wanted_code, field, reason);
                }
            }
        }
    };
}

fn check_detail(detail: &capi::RmLindbladErrorDetail, code: i32, field: &str, reason: &str) {
    assert_eq!((detail.code, detail.set), (code, 0));
    assert_eq!((detail.expected, detail.found, detail.index), (0, 0, 0));
    assert_eq!(detail.expected_value.to_bits(), 0);
    assert_eq!(detail.found_value.to_bits(), 0);
    assert_eq!(detail.field.map(|c| c.to_ne_bytes()[0]), padded(field));
    assert_eq!(detail.reason.map(|c| c.to_ne_bytes()[0]), padded(reason));
}

fn padded<const N: usize>(text: &str) -> [u8; N] {
    let mut output = [0; N];
    for (dst, src) in output.iter_mut().zip(text.bytes()) {
        *dst = src;
    }
    output
}

#[test]
fn positioned_codes_keep_exact_kind_names() {
    // Given every defined kind and an unknown kind, when upper bits encode a position, then names ignore them.
    for (kind, name) in [
        (0, c"ok"),
        (1, c"invalid_input"),
        (2, c"no_value"),
        (3, c"null_pointer"),
        (4, c"panic"),
        (5, c"unknown_error"),
        (255, c"unknown"),
    ] {
        for position in [0, 256, 65_536] {
            let code = position + kind;
            assert_eq!(capi::rm_lindblad_error_kind(code), kind);
            // SAFETY: the exported helper returns a static nul-terminated string.
            let actual = unsafe { CStr::from_ptr(capi::rm_lindblad_error_kind_name(code)) };
            assert_eq!(actual, name);
        }
    }
}

bloch_staging!(bloch_staging_boundaries_f64, f64, rm_lindblad_bloch_vector);
bloch_staging!(
    bloch_staging_boundaries_f32,
    f32,
    rm_lindblad_bloch_vector_f32
);
