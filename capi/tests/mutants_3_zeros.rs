//! C caller checks for zero jump counts and zero rates in real staging buffers.
use core::ffi::CStr;
use ricemath_lindblad::{Complex, Model, jump_probabilities};
use ricemath_lindblad_capi as capi;

macro_rules! zero_jump_staging {
    ($test:ident, $t:ty, $call:ident) => {
        #[test]
        fn $test() {
            let h = [Complex::<$t>::zero()];
            let jump = [Complex::<$t>::one()];
            let rates: [$t; 1] = [0.0];
            let psi = [Complex::<$t>::one()];
            let c_h = h.map(|z| capi::RmLindbladComplex { re: z.re, im: z.im });
            let c_jump = jump.map(|z| capi::RmLindbladComplex { re: z.re, im: z.im });
            let c_psi = psi.map(|z| capi::RmLindbladComplex { re: z.re, im: z.im });
            let sentinel: $t = -7.0;
            // Given zero jumps or a zero rate, when C is called, then core bits and untouched tails agree.
            for count in [0, 1] {
                let model = Model::new(1, &h, &jump[..count], &rates[..count]).unwrap();
                let mut expected = [sentinel; 2];
                let expected_total = jump_probabilities(&model, &psi, &mut expected).unwrap();
                for len in [count, count + 1] {
                    let mut output = [sentinel; 2];
                    let mut total = sentinel;
                    let mut detail = core::mem::MaybeUninit::uninit();
                    // SAFETY: all pointers are live, aligned and disjoint, including zero-length buffers.
                    let code = unsafe {
                        capi::$call(
                            1,
                            c_h.as_ptr(),
                            1,
                            c_jump.as_ptr(),
                            count,
                            rates.as_ptr(),
                            count,
                            c_psi.as_ptr(),
                            1,
                            output.as_mut_ptr(),
                            len,
                            &raw mut total,
                            detail.as_mut_ptr(),
                        )
                    };
                    assert_eq!(code, 0);
                    check_kind(code, 0, c"ok");
                    assert_eq!(total.to_bits(), expected_total.to_bits());
                    for (actual, expected) in output.into_iter().zip(expected) {
                        assert_eq!(actual.to_bits(), expected.to_bits());
                    }
                    // SAFETY: every completed numerical call initializes the entire detail.
                    let detail = unsafe { detail.assume_init() };
                    check_detail(&detail, code);
                    assert_eq!(detail.field, [0; 32]);
                    assert_eq!(detail.reason, [0; 128]);
                }
            }
            // Given zero jumps and a null output, when C validates pointers, then it rejects out and preserves total.
            let mut total = sentinel;
            let mut detail = core::mem::MaybeUninit::uninit();
            // SAFETY: null output is rejected before use; remaining buffers and detail are valid and disjoint.
            let code = unsafe {
                capi::$call(
                    1,
                    c_h.as_ptr(),
                    1,
                    c_jump.as_ptr(),
                    0,
                    rates.as_ptr(),
                    0,
                    c_psi.as_ptr(),
                    1,
                    core::ptr::null_mut(),
                    0,
                    &raw mut total,
                    detail.as_mut_ptr(),
                )
            };
            assert_eq!(code, 2563);
            check_kind(code, 3, c"null_pointer");
            assert_eq!(total.to_bits(), sentinel.to_bits());
            // SAFETY: the rejected call still initializes every field of detail.
            let detail = unsafe { detail.assume_init() };
            check_detail(&detail, code);
            assert_eq!(detail.field.map(|c| c.to_ne_bytes()[0]), padded("out"));
            assert_eq!(
                detail.reason.map(|c| c.to_ne_bytes()[0]),
                padded("the pointer is null")
            );
        }
    };
}

fn check_kind(code: i32, kind: i32, name: &CStr) {
    assert_eq!(capi::rm_lindblad_error_kind(code), kind);
    // SAFETY: the helper returns a static nul-terminated string for every code.
    let actual = unsafe { CStr::from_ptr(capi::rm_lindblad_error_kind_name(code)) };
    assert_eq!(actual, name);
}

fn check_detail(detail: &capi::RmLindbladErrorDetail, code: i32) {
    assert_eq!((detail.code, detail.set), (code, 0));
    assert_eq!((detail.expected, detail.found, detail.index), (0, 0, 0));
    assert_eq!(detail.expected_value.to_bits(), 0);
    assert_eq!(detail.found_value.to_bits(), 0);
}

fn padded<const N: usize>(text: &str) -> [u8; N] {
    let mut result = [0; N];
    for (dst, src) in result.iter_mut().take(N - 1).zip(text.bytes()) {
        *dst = src;
    }
    result
}

zero_jump_staging!(zero_jump_staging_f64, f64, rm_lindblad_jump_probabilities);
zero_jump_staging!(
    zero_jump_staging_f32,
    f32,
    rm_lindblad_jump_probabilities_f32
);
