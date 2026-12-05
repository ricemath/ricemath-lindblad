//! C caller checks for real staging with transverse qubit states and invalid input.
use core::ffi::CStr;
use ricemath_lindblad::{Complex, Error, qubit};
use ricemath_lindblad_capi as capi;

macro_rules! transverse_staging {
    ($test:ident, $t:ty, $call:ident) => {
        #[test]
        fn $test() {
            // Given transverse pure states, when C stages their Bloch vectors, then core bits and output tails agree.
            for (x, y) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
                let mut rho = [Complex::<$t>::zero(); 4];
                qubit::bloch_state(x, y, 0.0, &mut rho).unwrap();
                for invalid in [false, true] {
                    if invalid {
                        rho[0].re = <$t>::NAN;
                    }
                    let input = rho.map(|z| capi::RmLindbladComplex { re: z.re, im: z.im });
                    let sentinel: $t = -7.0;
                    let mut expected = [sentinel; 4];
                    let result = qubit::bloch_vector(&rho, &mut expected);
                    let (wanted_code, kind, name, field, reason) = match result {
                        Ok(()) => (0, 0, c"ok", "", ""),
                        Err(Error::InvalidInput { name, reason }) => {
                            (257, 1, c"invalid_input", name, reason)
                        }
                        Err(error) => panic!("unexpected core error: {error}"),
                    };
                    let mut output = [sentinel; 4];
                    let mut detail = core::mem::MaybeUninit::uninit();
                    // SAFETY: initialized input, output and detail are aligned, disjoint and valid for their stated sizes.
                    let code = unsafe {
                        capi::$call(
                            input.as_ptr(),
                            input.len(),
                            output.as_mut_ptr(),
                            output.len(),
                            detail.as_mut_ptr(),
                        )
                    };
                    assert_eq!(code, wanted_code);
                    check_kind(code, kind, name);
                    // SAFETY: every completed call initializes the whole non-null detail.
                    let detail = unsafe { detail.assume_init() };
                    check_detail(&detail, wanted_code, field, reason);
                    assert_eq!(output.map(<$t>::to_bits), expected.map(<$t>::to_bits));
                }
            }
        }
    };
}

fn check_kind(code: i32, kind: i32, name: &CStr) {
    assert_eq!(capi::rm_lindblad_error_kind(code), kind);
    // SAFETY: the exported helper returns a static nul-terminated string.
    let actual = unsafe { CStr::from_ptr(capi::rm_lindblad_error_kind_name(code)) };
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
    for (dst, src) in output.iter_mut().zip(s.bytes()) {
        *dst = src;
    }
    output
}

transverse_staging!(transverse_bloch_staging_f64, f64, rm_lindblad_bloch_vector);
transverse_staging!(
    transverse_bloch_staging_f32,
    f32,
    rm_lindblad_bloch_vector_f32
);
