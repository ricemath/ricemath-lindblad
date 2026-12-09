//! C caller checks for the `zeros` staging array of the real Bloch vector output.
use core::ffi::CStr;
use ricemath_lindblad::{Complex, Error, qubit::bloch_vector};
use ricemath_lindblad_capi as capi;

macro_rules! bloch_staging {
    ($test:ident, $t:ty, $call:ident) => {
        #[test]
        fn $test() {
            // Given signed-zero and mixed qubit states, when out_len crosses 3, then C matches core bits and errors.
            let states: [[Complex<$t>; 4]; 3] = [
                [
                    Complex::new(0.5, 0.0),
                    Complex::new(-0.0, -0.0),
                    Complex::new(-0.0, 0.0),
                    Complex::new(0.5, 0.0),
                ],
                [
                    Complex::new(1.0, 0.0),
                    Complex::new(0.0, 0.0),
                    Complex::new(0.0, 0.0),
                    Complex::new(0.0, 0.0),
                ],
                [
                    Complex::new(0.25, 0.0),
                    Complex::new(0.125, -0.25),
                    Complex::new(0.125, 0.25),
                    Complex::new(0.75, 0.0),
                ],
            ];
            for rho in states {
                let input: Vec<_> = rho
                    .iter()
                    .map(|z| capi::RmLindbladComplex { re: z.re, im: z.im })
                    .collect();
                for capacity in [0_usize, 2, 3, 4] {
                    let mut expected: Vec<$t> = vec![-7.0; 5];
                    let result = bloch_vector(&rho, &mut expected[..capacity]);
                    let mut output: Vec<$t> = vec![-7.0; 5];
                    let mut detail = capi::RmLindbladErrorDetail {
                        code: -1,
                        set: u32::MAX,
                        expected: 9,
                        found: 9,
                        index: 9,
                        expected_value: 9.0,
                        found_value: 9.0,
                        field: [1; 32],
                        reason: [1; 128],
                    };
                    // SAFETY: input has 4 entries, output has 5 >= capacity, detail is a live disjoint struct.
                    let code = unsafe {
                        capi::$call(
                            input.as_ptr(),
                            4,
                            output.as_mut_ptr(),
                            capacity,
                            &mut detail,
                        )
                    };
                    match result {
                        Ok(()) => {
                            assert_eq!(code, 0);
                            assert_eq!(detail.code, 0);
                        }
                        Err(Error::InvalidInput { name, reason }) => {
                            assert_eq!(name, "out");
                            // out is the third C parameter, so the position byte is 3 and the kind is 1.
                            assert_eq!(code, 1 | (3 << 8));
                            assert_eq!(capi::rm_lindblad_error_kind(code), 1);
                            assert_eq!(detail.code, code);
                            let name_ptr = capi::rm_lindblad_error_kind_name(code);
                            // SAFETY: the kind name is a static nul-terminated string.
                            let kind = unsafe { CStr::from_ptr(name_ptr) };
                            assert_eq!(kind.to_str(), Ok("invalid_input"));
                            // SAFETY: the detail text fields are nul-terminated after a failed call.
                            let (field, why) = unsafe {
                                (
                                    CStr::from_ptr(detail.field.as_ptr()),
                                    CStr::from_ptr(detail.reason.as_ptr()),
                                )
                            };
                            assert_eq!(field.to_str(), Ok(name));
                            assert_eq!(why.to_str(), Ok(reason));
                        }
                        Err(error) => panic!("unexpected core error: {error}"),
                    }
                    let bits: Vec<_> = output.iter().map(|v| v.to_bits()).collect();
                    let want: Vec<_> = expected.iter().map(|v| v.to_bits()).collect();
                    assert_eq!(bits, want, "rho {rho:?} capacity {capacity}");
                }
            }
        }
    };
}

bloch_staging!(zero_staging_bloch_vector_f64, f64, rm_lindblad_bloch_vector);
bloch_staging!(
    zero_staging_bloch_vector_f32,
    f32,
    rm_lindblad_bloch_vector_f32
);
