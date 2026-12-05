//! C caller checks for zero-initialized eigenvalue staging at output boundaries.
use core::ffi::CStr;
use ricemath_lindblad::observe::hermitian_eigenvalues;
use ricemath_lindblad::{Complex, Error};
use ricemath_lindblad_capi as capi;

macro_rules! eigenvalue_staging {
    ($test:ident, $t:ty, $call:ident) => {
        #[test]
        fn $test() {
            // Given a scalar zero matrix, when output is short, exact, oversized or null, then C matches core.
            let matrix = [Complex::<$t>::zero()];
            let input = matrix.map(|v| capi::RmLindbladComplex { re: v.re, im: v.im });
            for capacity in 0..=2 {
                let mut expected: [$t; 2] = [-7.0; 2];
                let mut core_work = [Complex::zero(); 4];
                let result =
                    hermitian_eigenvalues(1, &matrix, &mut expected[..capacity], &mut core_work);
                let (core_code, core_field, core_reason) = match result {
                    Ok(()) => (0, "", ""),
                    Err(Error::InvalidInput { name, reason }) => (1025, name, reason),
                    Err(error) => panic!("unexpected core error: {error}"),
                };
                for null_output in [false, true] {
                    let mut output: [$t; 2] = [-7.0; 2];
                    let mut work = [capi::RmLindbladComplex { re: -7.0, im: -7.0 }; 4];
                    let mut detail = core::mem::MaybeUninit::uninit();
                    let pointer = if null_output {
                        core::ptr::null_mut()
                    } else {
                        output.as_mut_ptr()
                    };
                    // SAFETY: buffers and detail are live, aligned and disjoint; null output is rejected before use.
                    let code = unsafe {
                        capi::$call(
                            1,
                            input.as_ptr(),
                            input.len(),
                            pointer,
                            capacity,
                            work.as_mut_ptr(),
                            work.len(),
                            detail.as_mut_ptr(),
                        )
                    };
                    let (wanted_code, kind, name, field, reason) = if null_output {
                        (1027, 3, c"null_pointer", "out", "the pointer is null")
                    } else if core_code == 0 {
                        (0, 0, c"ok", core_field, core_reason)
                    } else {
                        (core_code, 1, c"invalid_input", core_field, core_reason)
                    };
                    assert_eq!(code, wanted_code);
                    assert_eq!(capi::rm_lindblad_error_kind(code), kind);
                    let actual_name = unsafe {
                        // SAFETY: the helper returns a static nul-terminated string.
                        CStr::from_ptr(capi::rm_lindblad_error_kind_name(code))
                    };
                    assert_eq!(actual_name, name);
                    let wanted_output = if null_output { [-7.0; 2] } else { expected };
                    assert_eq!(output.map(<$t>::to_bits), wanted_output.map(<$t>::to_bits));
                    // SAFETY: the completed call initializes the entire non-null detail.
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

fn padded<const N: usize>(s: &str) -> [u8; N] {
    let mut output = [0; N];
    for (dst, src) in output.iter_mut().zip(s.bytes()) {
        *dst = src;
    }
    output
}

eigenvalue_staging!(
    scalar_eigenvalue_staging_f64,
    f64,
    rm_lindblad_hermitian_eigenvalues
);
eigenvalue_staging!(
    scalar_eigenvalue_staging_f32,
    f32,
    rm_lindblad_hermitian_eigenvalues_f32
);
