//! C caller checks for real zero staging, output lengths and error details.
use core::ffi::CStr;
use ricemath_lindblad::{Complex, Error, qubit};
use ricemath_lindblad_capi as capi;

fn check_kind(code: i32, kind: i32, name: &CStr) {
    assert_eq!(capi::rm_lindblad_error_kind(code), kind);
    // SAFETY: the exported helper returns a static nul-terminated string.
    let actual = unsafe { CStr::from_ptr(capi::rm_lindblad_error_kind_name(code)) };
    assert_eq!(actual, name);
}

fn check_detail(detail: &capi::RmLindbladErrorDetail, code: i32) {
    assert_eq!((detail.code, detail.set), (code, 0));
    assert_eq!((detail.expected, detail.found, detail.index), (0, 0, 0));
    assert_eq!(detail.expected_value.to_bits(), 0);
    assert_eq!(detail.found_value.to_bits(), 0);
}

fn padded<const N: usize>(s: &str) -> [u8; N] {
    let mut bytes = [0; N];
    for (dst, src) in bytes.iter_mut().take(N.saturating_sub(1)).zip(s.bytes()) {
        *dst = src;
    }
    bytes
}

#[test]
fn every_kind_preserves_its_exact_name_with_position_bits() {
    // Given each kind, when position bits are present, then the exported helpers preserve its name and low byte.
    for (kind, name) in [
        (0, c"ok"),
        (1, c"invalid_input"),
        (2, c"no_value"),
        (3, c"null_pointer"),
        (4, c"panic"),
        (5, c"unknown_error"),
        (255, c"unknown"),
    ] {
        for upper in [0, 256, 65_536, i32::MIN] {
            check_kind(upper | kind, kind, name);
        }
    }
}

macro_rules! bloch_staging {
    ($test:ident, $t:ty, $call:ident) => {
        #[test]
        fn $test() {
            // Given boundary Bloch states, when C writes exact or extended buffers, then core bits and tails agree.
            for z in [-1.0, 0.0, 1.0] {
                let mut rho = [Complex::<$t>::zero(); 4];
                qubit::bloch_state(0.0, 0.0, z, &mut rho).unwrap();
                let input = rho.map(|v| capi::RmLindbladComplex { re: v.re, im: v.im });
                let sentinel: $t = -7.0;
                let mut expected = [sentinel; 4];
                qubit::bloch_vector(&rho, &mut expected).unwrap();
                for len in [3, 4] {
                    let mut output = [sentinel; 4];
                    let mut detail = core::mem::MaybeUninit::uninit();
                    // SAFETY: input, output and detail are live, aligned and disjoint with the stated lengths.
                    let code = unsafe {
                        capi::$call(
                            input.as_ptr(),
                            input.len(),
                            output.as_mut_ptr(),
                            len,
                            detail.as_mut_ptr(),
                        )
                    };
                    assert_eq!(code, 0);
                    check_kind(code, 0, c"ok");
                    for (actual, wanted) in output.into_iter().zip(expected) {
                        assert_eq!(actual.to_bits(), wanted.to_bits());
                    }
                    // SAFETY: the completed call initializes every detail field.
                    let detail = unsafe { detail.assume_init() };
                    check_detail(&detail, code);
                    assert_eq!(detail.field, [0; 32]);
                    assert_eq!(detail.reason, [0; 128]);
                }
                // Given short output lengths, when C rejects them, then core error text agrees and outputs remain untouched.
                for len in [0, 1, 2] {
                    let mut scratch = [sentinel; 4];
                    let error = qubit::bloch_vector(&rho, &mut scratch[..len]).unwrap_err();
                    let Error::InvalidInput { name, reason } = error else {
                        unreachable!("short output must be invalid input");
                    };
                    let mut output = [sentinel; 4];
                    let mut detail = core::mem::MaybeUninit::uninit();
                    // SAFETY: shorter declared lengths remain within valid disjoint buffers.
                    let code = unsafe {
                        capi::$call(
                            input.as_ptr(),
                            input.len(),
                            output.as_mut_ptr(),
                            len,
                            detail.as_mut_ptr(),
                        )
                    };
                    assert_eq!(code, 769);
                    check_kind(code, 1, c"invalid_input");
                    assert!(output.iter().all(|v| v.to_bits() == sentinel.to_bits()));
                    // SAFETY: rejected calls also initialize every detail field.
                    let detail = unsafe { detail.assume_init() };
                    check_detail(&detail, code);
                    assert_eq!(detail.field.map(|c| c.to_ne_bytes()[0]), padded(name));
                    assert_eq!(detail.reason.map(|c| c.to_ne_bytes()[0]), padded(reason));
                }
            }
        }
    };
}

bloch_staging!(bloch_zero_staging_f64, f64, rm_lindblad_bloch_vector);
bloch_staging!(bloch_zero_staging_f32, f32, rm_lindblad_bloch_vector_f32);
