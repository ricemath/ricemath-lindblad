//! C caller checks for zero-initialized jump-rate staging at output boundaries.
use core::ffi::CStr;
use ricemath_lindblad::{Complex, Error, Model, jump_probabilities};
use ricemath_lindblad_capi as capi;

macro_rules! jump_staging {
    ($test:ident, $t:ty, $call:ident) => {
        #[test]
        fn $test() {
            // Given zero or one jump, when output capacity meets or misses the bound, then C matches core bits and errors.
            let z = Complex::<$t>::zero();
            let h = [z; 4];
            let jumps = [z, Complex::one(), z, z];
            let rates = [0.5];
            let psi = [z, Complex::one()];
            let ch = h.map(|v| capi::RmLindbladComplex { re: v.re, im: v.im });
            let cj = jumps.map(|v| capi::RmLindbladComplex { re: v.re, im: v.im });
            let cp = psi.map(|v| capi::RmLindbladComplex { re: v.re, im: v.im });
            for count in 0..=1 {
                let model = Model::new(2, &h, &jumps[..4 * count], &rates[..count]).unwrap();
                for capacity in 0..=2 {
                    let mut expected = [-7.0; 2];
                    let result = jump_probabilities(&model, &psi, &mut expected[..capacity]);
                    let (wanted_code, kind, name, field, reason, total) = match result {
                        Ok(total) => (0, 0, c"ok", "", "", total),
                        Err(Error::InvalidInput { name, reason }) => {
                            (2561, 1, c"invalid_input", name, reason, -7.0)
                        }
                        Err(error) => panic!("unexpected core error: {error}"),
                    };
                    let mut output: [$t; 2] = [-7.0; 2];
                    let mut actual_total: $t = -7.0;
                    let mut detail = core::mem::MaybeUninit::uninit();
                    // SAFETY: all pointers are aligned, disjoint and valid for the stated counts, including empty slices.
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
                    assert_eq!(capi::rm_lindblad_error_kind(code), kind);
                    let actual_name = unsafe {
                        // SAFETY: the helper returns a static nul-terminated string.
                        CStr::from_ptr(capi::rm_lindblad_error_kind_name(code))
                    };
                    assert_eq!(actual_name, name);
                    // SAFETY: a completed call initializes the entire non-null detail.
                    let detail = unsafe { detail.assume_init() };
                    check_detail(&detail, wanted_code, field, reason);
                    assert_eq!(output.map(<$t>::to_bits), expected.map(<$t>::to_bits));
                    assert_eq!(actual_total.to_bits(), total.to_bits());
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

jump_staging!(
    jump_staging_boundaries_f64,
    f64,
    rm_lindblad_jump_probabilities
);
jump_staging!(
    jump_staging_boundaries_f32,
    f32,
    rm_lindblad_jump_probabilities_f32
);
