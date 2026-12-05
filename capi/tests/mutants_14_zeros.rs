//! C caller regression checks for invalid inputs to real Bloch staging.
use core::ffi::CStr;
use ricemath_lindblad::{Complex, Error, qubit::bloch_vector};
use ricemath_lindblad_capi as capi;

macro_rules! rejected_bloch {
    ($test:ident, $t:ty, $call:ident) => {
        #[test]
        fn $test() {
            // Given invalid state lengths or entries, when C stages real output, then core errors and untouched bits agree.
            for length in 0..=4 {
                for bad in [None, Some(0), Some(3)] {
                    let mut rho = [Complex::<$t>::real(0.5); 4];
                    if let Some(index) = bad {
                        rho[index].im = <$t>::NAN;
                    }
                    let input = rho.map(|z| capi::RmLindbladComplex { re: z.re, im: z.im });
                    for capacity in [0, 2, 3, 4] {
                        let mut expected: [$t; 4] = [-7.0; 4];
                        let result = bloch_vector(&rho[..length], &mut expected[..capacity]);
                        let (wanted_code, field, reason) = match result {
                            Ok(()) => (0, "", ""),
                            Err(Error::InvalidInput {
                                name: "rho",
                                reason,
                            }) => (257, "rho", reason),
                            Err(Error::InvalidInput {
                                name: "out",
                                reason,
                            }) => (769, "out", reason),
                            Err(error) => panic!("unexpected core error: {error}"),
                        };
                        let mut output: [$t; 4] = [-7.0; 4];
                        let mut detail = dirty_detail();
                        // SAFETY: input, output and detail are live, aligned, disjoint and valid for their stated lengths.
                        let code = unsafe {
                            capi::$call(
                                input.as_ptr(),
                                length,
                                output.as_mut_ptr(),
                                capacity,
                                &mut detail,
                            )
                        };
                        assert_eq!(code, wanted_code);
                        assert_eq!(output.map(<$t>::to_bits), expected.map(<$t>::to_bits));
                        check_detail(&detail, wanted_code, field, reason);
                    }
                }
            }
        }
    };
}

fn dirty_detail() -> capi::RmLindbladErrorDetail {
    capi::RmLindbladErrorDetail {
        code: -1,
        set: u32::MAX,
        expected: u64::MAX,
        found: u64::MAX,
        index: u64::MAX,
        expected_value: -7.0,
        found_value: -7.0,
        field: [1; 32],
        reason: [1; 128],
    }
}

fn padded<const N: usize>(text: &str) -> [u8; N] {
    assert!(text.len() < N);
    let mut bytes = [0; N];
    for (dst, src) in bytes.iter_mut().zip(text.bytes()) {
        *dst = src;
    }
    bytes
}

fn check_detail(detail: &capi::RmLindbladErrorDetail, code: i32, field: &str, reason: &str) {
    assert_eq!((detail.code, detail.set), (code, 0));
    assert_eq!((detail.expected, detail.found, detail.index), (0, 0, 0));
    assert_eq!(detail.expected_value.to_bits(), 0);
    assert_eq!(detail.found_value.to_bits(), 0);
    assert_eq!(detail.field.map(|c| c.to_ne_bytes()[0]), padded(field));
    assert_eq!(detail.reason.map(|c| c.to_ne_bytes()[0]), padded(reason));
    let (kind, name) = match code {
        0 => (0, c"ok"),
        257 | 769 => (1, c"invalid_input"),
        _ => panic!("unexpected code {code}"),
    };
    assert_eq!(capi::rm_lindblad_error_kind(code), kind);
    // SAFETY: the exported kind-name helper returns a static nul-terminated string.
    let actual = unsafe { CStr::from_ptr(capi::rm_lindblad_error_kind_name(code)) };
    assert_eq!(actual.to_bytes_with_nul(), name.to_bytes_with_nul());
}

rejected_bloch!(invalid_bloch_staging_f64, f64, rm_lindblad_bloch_vector);
rejected_bloch!(invalid_bloch_staging_f32, f32, rm_lindblad_bloch_vector_f32);
