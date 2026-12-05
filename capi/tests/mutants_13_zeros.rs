//! C caller checks for zero-initialized real staging and empty jump lists.
#[cfg(test)]
#[path = "../../tests/common/mod.rs"]
mod common;

use core::ffi::CStr;
use ricemath_lindblad::{Complex, Error, Model, jump_probabilities};
use ricemath_lindblad_capi as capi;

macro_rules! jump_staging {
    ($test:ident, $t:ty, $call:ident) => {
        #[test]
        fn $test() {
            // Given zero through two jumps, when output crosses its required length, then C matches core.
            let h = [Complex::<$t>::zero(); 4];
            let jumps = [Complex::one(); 8];
            let rates: [$t; 2] = [-0.0, 0.5];
            let psi = [Complex::zero(), Complex::one()];
            let ch = h.map(|z| capi::RmLindbladComplex { re: z.re, im: z.im });
            let cj = jumps.map(|z| capi::RmLindbladComplex { re: z.re, im: z.im });
            let cp = psi.map(|z| capi::RmLindbladComplex { re: z.re, im: z.im });
            for count in 0..=2 {
                let model = Model::new(2, &h, &jumps[..4 * count], &rates[..count]).unwrap();
                for capacity in 0..=3 {
                    let mut expected: [$t; 3] = [-7.0; 3];
                    let result = jump_probabilities(&model, &psi, &mut expected[..capacity]);
                    let (wanted_code, field, reason, total) = match result {
                        Ok(total) => (0, "", "", total),
                        Err(Error::InvalidInput { name, reason }) => (2561, name, reason, -7.0),
                        Err(error) => panic!("unexpected core error: {error}"),
                    };
                    let mut output: [$t; 3] = [-7.0; 3];
                    let mut actual_total: $t = -7.0;
                    let mut detail = core::mem::MaybeUninit::uninit();
                    // SAFETY: all pointers refer to live disjoint storage, including empty-input dummies.
                    let code = unsafe {
                        capi::$call(
                            2,
                            ch.as_ptr(),
                            ch.len(),
                            cj.as_ptr(),
                            4 * count,
                            rates.as_ptr(),
                            count,
                            cp.as_ptr(),
                            cp.len(),
                            output.as_mut_ptr(),
                            capacity,
                            &mut actual_total,
                            detail.as_mut_ptr(),
                        )
                    };
                    assert_eq!(code, wanted_code);
                    assert_eq!(output.map(<$t>::to_bits), expected.map(<$t>::to_bits));
                    assert_eq!(actual_total.to_bits(), total.to_bits());
                    // SAFETY: every completed call initializes the whole detail.
                    let detail = unsafe { detail.assume_init() };
                    check_detail(&detail, wanted_code, field, reason);
                }
            }
            // Given an empty rate list, when its pointer is null, then C still rejects it before reading.
            let mut output: [$t; 1] = [-7.0];
            let mut total: $t = -7.0;
            let mut detail = core::mem::MaybeUninit::uninit();
            // SAFETY: buffers are live and disjoint; the deliberately null rates pointer is rejected.
            let code = unsafe {
                capi::$call(
                    2,
                    ch.as_ptr(),
                    ch.len(),
                    cj.as_ptr(),
                    0,
                    core::ptr::null(),
                    0,
                    cp.as_ptr(),
                    cp.len(),
                    output.as_mut_ptr(),
                    0,
                    &mut total,
                    detail.as_mut_ptr(),
                )
            };
            assert_eq!(code, 1539);
            let sentinel: $t = -7.0;
            assert_eq!(output[0].to_bits(), sentinel.to_bits());
            assert_eq!(total.to_bits(), sentinel.to_bits());
            // SAFETY: the null-pointer error also initializes the entire detail.
            let detail = unsafe { detail.assume_init() };
            check_detail(&detail, 1539, "rates", "the pointer is null");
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
    assert_eq!(capi::rm_lindblad_error_kind(code), code & 255);
    let name = match code {
        0 => c"ok",
        2561 => c"invalid_input",
        1539 => c"null_pointer",
        _ => panic!("unexpected code"),
    };
    // SAFETY: the exported helper returns a static nul-terminated name.
    assert_eq!(
        unsafe { CStr::from_ptr(capi::rm_lindblad_error_kind_name(code)) },
        name
    );
}

fn padded<const N: usize>(text: &str) -> [u8; N] {
    let mut bytes = [0; N];
    for (dst, src) in bytes.iter_mut().zip(text.bytes()) {
        *dst = src;
    }
    bytes
}

#[test]
fn all_kind_names_preserve_nul_and_ignore_position_bits() {
    // Given each kind, when position bits are present, then the exact kind and terminated name survive.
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
            // SAFETY: kind names are static nul-terminated strings.
            let actual = unsafe { CStr::from_ptr(capi::rm_lindblad_error_kind_name(code)) };
            assert_eq!(actual.to_bytes_with_nul(), name.to_bytes_with_nul());
        }
    }
}

jump_staging!(jump_staging_f64, f64, rm_lindblad_jump_probabilities);
jump_staging!(jump_staging_f32, f32, rm_lindblad_jump_probabilities_f32);
