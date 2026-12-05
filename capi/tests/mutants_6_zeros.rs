//! C caller checks for empty jump-rate staging in both float precisions.
use core::ffi::CStr;
use ricemath_lindblad::{Complex, Model, jump_probabilities};
use ricemath_lindblad_capi as capi;

macro_rules! empty_jump_rates {
    ($test:ident, $t:ty, $call:ident) => {
        #[test]
        fn $test() {
            // Given no jumps, when C receives a zero-length output, then core bits and untouched tails agree.
            let h = [Complex::<$t>::zero()];
            let psi = [Complex::<$t>::one()];
            let model = Model::new(1, &h, &[], &[]).unwrap();
            let sentinel: $t = -7.0;
            let mut expected = [sentinel];
            let expected_total = jump_probabilities(&model, &psi, &mut []).unwrap();
            let input = h.map(|z| capi::RmLindbladComplex { re: z.re, im: z.im });
            let ket = psi.map(|z| capi::RmLindbladComplex { re: z.re, im: z.im });
            let jumps = input;
            let rates = [sentinel];
            for len in [0, 1] {
                jump_probabilities(&model, &psi, &mut expected[..len]).unwrap();
                for null_output in [false, true] {
                    let mut output = [sentinel];
                    let mut total = sentinel;
                    let mut detail = core::mem::MaybeUninit::uninit();
                    let pointer = if null_output {
                        core::ptr::null_mut()
                    } else {
                        output.as_mut_ptr()
                    };
                    // SAFETY: buffers and detail are aligned, live and disjoint; null output is rejected before use.
                    let code = unsafe {
                        capi::$call(
                            1,
                            input.as_ptr(),
                            input.len(),
                            jumps.as_ptr(),
                            0,
                            rates.as_ptr(),
                            0,
                            ket.as_ptr(),
                            ket.len(),
                            pointer,
                            len,
                            &mut total,
                            detail.as_mut_ptr(),
                        )
                    };
                    let (wanted_code, kind, name) = if null_output {
                        (2563, 3, c"null_pointer")
                    } else {
                        (0, 0, c"ok")
                    };
                    assert_eq!(code, wanted_code);
                    assert_eq!(capi::rm_lindblad_error_kind(code), kind);
                    let name_pointer = capi::rm_lindblad_error_kind_name(code);
                    // SAFETY: the exported name is a static nul-terminated string.
                    let actual_name = unsafe { CStr::from_ptr(name_pointer) };
                    assert_eq!(actual_name, name);
                    assert_eq!(output.map(<$t>::to_bits), expected.map(<$t>::to_bits));
                    let wanted_total = if null_output {
                        sentinel
                    } else {
                        expected_total
                    };
                    assert_eq!(total.to_bits(), wanted_total.to_bits());
                    // SAFETY: every completed call initializes all fields of the non-null detail.
                    let detail = unsafe { detail.assume_init() };
                    assert_eq!((detail.code, detail.set), (wanted_code, 0));
                    assert_eq!((detail.expected, detail.found, detail.index), (0, 0, 0));
                    assert_eq!(detail.expected_value.to_bits(), 0);
                    assert_eq!(detail.found_value.to_bits(), 0);
                    let mut field = [0; 32];
                    let mut reason = [0; 128];
                    if null_output {
                        field[..3].copy_from_slice(b"out");
                        reason[..19].copy_from_slice(b"the pointer is null");
                    }
                    assert_eq!(detail.field.map(|c| c.to_ne_bytes()[0]), field);
                    assert_eq!(detail.reason.map(|c| c.to_ne_bytes()[0]), reason);
                }
            }
        }
    };
}

empty_jump_rates!(empty_jump_staging_f64, f64, rm_lindblad_jump_probabilities);
empty_jump_rates!(
    empty_jump_staging_f32,
    f32,
    rm_lindblad_jump_probabilities_f32
);
