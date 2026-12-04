//! C caller checks for real staging buffers initialized by the private zeros helper.
use core::ffi::CStr;
use ricemath_lindblad::Complex;
use ricemath_lindblad_capi as capi;

#[test]
fn full_codes_decode_to_exact_kinds_and_names() {
    // Given each documented kind, when upper position bits are set, then only the low byte selects its name.
    for (kind, name) in [
        (0, c"ok"),
        (1, c"invalid_input"),
        (2, c"no_value"),
        (3, c"null_pointer"),
        (4, c"panic"),
        (5, c"unknown_error"),
        (255, c"unknown"),
    ] {
        for upper in [0, 256, 65_536] {
            let code = upper + kind;
            assert_eq!(capi::rm_lindblad_error_kind(code), kind);
            // SAFETY: the exported helper returns a static nul-terminated name for every code.
            let actual = unsafe { CStr::from_ptr(capi::rm_lindblad_error_kind_name(code)) };
            assert_eq!(actual, name);
        }
    }
}

macro_rules! check_real_staging {
    ($test:ident, $t:ty, $call:ident) => {
        #[test]
        fn $test() {
            // Given a valid state, when an exact or longer output is supplied, then C preserves core bits and tails.
            let rho: [Complex<$t>; 4] = [
                Complex::real(0.5),
                Complex::new(0.25, -0.125),
                Complex::new(0.25, 0.125),
                Complex::real(0.5),
            ];
            let input = rho.map(|z| capi::RmLindbladComplex { re: z.re, im: z.im });
            let sentinel: $t = 7.0;
            let mut expected = [sentinel; 3];
            ricemath_lindblad::qubit::bloch_vector(&rho, &mut expected).unwrap();
            for len in [3, 4] {
                let mut output = [sentinel; 4];
                let mut detail = core::mem::MaybeUninit::<capi::RmLindbladErrorDetail>::uninit();
                // SAFETY: input, output and detail are disjoint live buffers with the stated capacities.
                let code = unsafe {
                    capi::$call(
                        input.as_ptr(),
                        4,
                        output.as_mut_ptr(),
                        len,
                        detail.as_mut_ptr(),
                    )
                };
                assert_eq!(code, 0);
                // SAFETY: a completed call writes the entire non-null detail.
                let detail = unsafe { detail.assume_init() };
                assert_eq!((detail.code, detail.set), (0, 0));
                assert_eq!((detail.expected, detail.found, detail.index), (0, 0, 0));
                assert_eq!(detail.expected_value.to_bits(), 0.0_f64.to_bits());
                assert_eq!(detail.found_value.to_bits(), 0.0_f64.to_bits());
                assert_eq!(detail.field, [0; 32]);
                assert_eq!(detail.reason, [0; 128]);
                for (actual, expected) in output.iter().zip(expected) {
                    assert_eq!(actual.to_bits(), expected.to_bits());
                }
                assert_eq!(output.last().unwrap().to_bits(), sentinel.to_bits());
            }
            // Given a short output, when validation fails, then the C code identifies out and preserves all output bits.
            let mut output = [sentinel; 3];
            let mut detail = core::mem::MaybeUninit::<capi::RmLindbladErrorDetail>::uninit();
            assert!(ricemath_lindblad::qubit::bloch_vector(&rho, &mut [0.0; 2]).is_err());
            // SAFETY: every pointer is live and disjoint; the declared output length is within its capacity.
            let code = unsafe {
                capi::$call(
                    input.as_ptr(),
                    4,
                    output.as_mut_ptr(),
                    2,
                    detail.as_mut_ptr(),
                )
            };
            assert_eq!(code, 769);
            assert_eq!(capi::rm_lindblad_error_kind(code), 1);
            // SAFETY: a completed call writes the entire non-null detail.
            let detail = unsafe { detail.assume_init() };
            assert_eq!((detail.code, detail.set), (769, 0));
            assert_eq!(
                detail
                    .field
                    .map(|c| u8::from_ne_bytes(c.to_ne_bytes()))
                    .get(..4),
                Some(b"out\0".as_slice())
            );
            for value in output {
                assert_eq!(value.to_bits(), sentinel.to_bits());
            }
        }
    };
}

check_real_staging!(real_staging_matches_core_f64, f64, rm_lindblad_bloch_vector);
check_real_staging!(
    real_staging_matches_core_f32,
    f32,
    rm_lindblad_bloch_vector_f32
);
