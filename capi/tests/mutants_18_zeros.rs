//! C caller checks for the `zeros` staging array of the eigensystem values output.
use core::ffi::CStr;
use ricemath_lindblad::{Complex, Error, observe::hermitian_eigensystem};
use ricemath_lindblad_capi as capi;

fn blank_detail() -> capi::RmLindbladErrorDetail {
    capi::RmLindbladErrorDetail {
        code: -1,
        set: u32::MAX,
        expected: 9,
        found: 9,
        index: 9,
        expected_value: 9.0,
        found_value: 9.0,
        field: [1; 32],
        reason: [1; 128],
    }
}

/// Check what a C caller sees after the core gives `result` for the same input.
fn check_outcome(result: Result<(), Error>, code: i32, detail: &capi::RmLindbladErrorDetail) {
    match result {
        Ok(()) => {
            assert_eq!(code, 0);
            assert_eq!(detail.code, 0);
        }
        Err(Error::InvalidInput { name, reason }) => {
            assert_eq!(name, "values");
            // values is the sixth C parameter, so the position byte is 6 and the kind is 1.
            assert_eq!(code, 1 | (6 << 8));
            assert_eq!(capi::rm_lindblad_error_kind(code), 1);
            assert_eq!(detail.code, code);
            let name_ptr = capi::rm_lindblad_error_kind_name(code);
            // SAFETY: the kind name is a static nul-terminated string.
            let kind = unsafe { CStr::from_ptr(name_ptr) };
            assert_eq!(kind.to_str(), Ok("invalid_input"));
            // SAFETY: the detail field text is nul-terminated after a failed call.
            let field = unsafe { CStr::from_ptr(detail.field.as_ptr()) };
            // SAFETY: the detail reason text is nul-terminated after a failed call.
            let why = unsafe { CStr::from_ptr(detail.reason.as_ptr()) };
            assert_eq!(field.to_str(), Ok(name));
            assert_eq!(why.to_str(), Ok(reason));
        }
        Err(error) => assert_eq!(Err(error), Ok(()), "unexpected core error"),
    }
}

macro_rules! eigensystem_staging {
    ($test:ident, $t:ty, $call:ident) => {
        #[test]
        fn $test() {
            // Given zero, signed-zero and diagonal 2x2 matrices, when values_len crosses d, then C matches core bits and errors.
            let z = |re: $t, im: $t| Complex::new(re, im);
            let mats: [[Complex<$t>; 4]; 3] = [
                [z(0.0, 0.0); 4],
                [z(-0.0, 0.0), z(-0.0, -0.0), z(-0.0, 0.0), z(-0.0, 0.0)],
                [z(0.0, 0.0), z(0.0, 0.0), z(0.0, 0.0), z(-2.0, 0.0)],
            ];
            for a in mats {
                let input: Vec<_> = a
                    .iter()
                    .map(|c| capi::RmLindbladComplex { re: c.re, im: c.im })
                    .collect();
                for capacity in [0_usize, 1, 2, 3] {
                    let mut want_values: Vec<$t> = vec![-7.0; 4];
                    let mut want_vectors = vec![z(-7.0, -7.0); 4];
                    let mut core_work = vec![z(0.0, 0.0); 4];
                    let result = hermitian_eigensystem(
                        2,
                        &a,
                        &mut want_values[..capacity],
                        &mut want_vectors,
                        &mut core_work,
                    );
                    let mut values: Vec<$t> = vec![-7.0; 4];
                    let mut vectors = vec![capi::RmLindbladComplex::<$t> { re: -7.0, im: -7.0 }; 4];
                    let mut work = vec![capi::RmLindbladComplex::<$t> { re: 0.0, im: 0.0 }; 4];
                    let mut detail = blank_detail();
                    // SAFETY: input, work and vectors have 4 entries, values has 4 >= capacity, detail is live.
                    let code = unsafe {
                        capi::$call(
                            2,
                            input.as_ptr(),
                            4,
                            work.as_mut_ptr(),
                            4,
                            values.as_mut_ptr(),
                            capacity,
                            vectors.as_mut_ptr(),
                            4,
                            &mut detail,
                        )
                    };
                    if result.is_ok() {
                        let got: Vec<_> = vectors
                            .iter()
                            .map(|c| (c.re.to_bits(), c.im.to_bits()))
                            .collect();
                        let want: Vec<_> = want_vectors
                            .iter()
                            .map(|c| (c.re.to_bits(), c.im.to_bits()))
                            .collect();
                        assert_eq!(got, want, "vectors of {a:?}");
                    }
                    check_outcome(result, code, &detail);
                    let bits: Vec<_> = values.iter().map(|v| v.to_bits()).collect();
                    let want: Vec<_> = want_values.iter().map(|v| v.to_bits()).collect();
                    assert_eq!(bits, want, "a {a:?} capacity {capacity}");
                }
            }
        }
    };
}

eigensystem_staging!(
    zero_staging_eigensystem_f64,
    f64,
    rm_lindblad_hermitian_eigensystem
);
eigensystem_staging!(
    zero_staging_eigensystem_f32,
    f32,
    rm_lindblad_hermitian_eigensystem_f32
);
