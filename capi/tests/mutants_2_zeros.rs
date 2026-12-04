//! C caller regression checks for the real eigenvalue staging buffer.
use core::ffi::CStr;
use ricemath_lindblad::observe::hermitian_eigenvalues;
use ricemath_lindblad::{Complex, Error};
use ricemath_lindblad_capi as capi;

macro_rules! eigenvalue_staging {
    ($test:ident, $t:ty, $call:ident) => {
        #[test]
        fn $test() {
            // Given boundary dimensions, when C computes eigenvalues, then core bits and unused output tails agree.
            for d in [1, 16] {
                let mut matrix = [Complex::<$t>::zero(); 256];
                for i in 0..d {
                    matrix[i * d + i] = Complex::real(-0.0);
                }
                let input = matrix.map(|z| capi::RmLindbladComplex { re: z.re, im: z.im });
                let sentinel: $t = 7.0;
                let mut expected = [sentinel; 17];
                let mut core_work = [Complex::<$t>::zero(); 1024];
                hermitian_eigenvalues(d, &matrix[..d * d], &mut expected, &mut core_work).unwrap();
                for len in [d, d + 1] {
                    let mut output = [sentinel; 17];
                    let mut work = [capi::RmLindbladComplex { re: 9.0, im: 9.0 }; 1024];
                    let mut detail =
                        core::mem::MaybeUninit::<capi::RmLindbladErrorDetail>::uninit();
                    // SAFETY: disjoint live arrays and detail have the stated capacities.
                    let code = unsafe {
                        capi::$call(
                            d,
                            input.as_ptr(),
                            d * d,
                            output.as_mut_ptr(),
                            len,
                            work.as_mut_ptr(),
                            work.len(),
                            detail.as_mut_ptr(),
                        )
                    };
                    assert_eq!(code, 0);
                    assert_eq!(capi::rm_lindblad_error_kind(code), 0);
                    // SAFETY: the kind helper returns a static nul-terminated string.
                    assert_eq!(
                        unsafe { CStr::from_ptr(capi::rm_lindblad_error_kind_name(code)) },
                        c"ok"
                    );
                    // SAFETY: the completed call initializes every field of detail.
                    let detail = unsafe { detail.assume_init() };
                    assert_eq!((detail.code, detail.set), (0, 0));
                    assert_eq!((detail.expected, detail.found, detail.index), (0, 0, 0));
                    assert_eq!(
                        (
                            detail.expected_value.to_bits(),
                            detail.found_value.to_bits()
                        ),
                        (0, 0)
                    );
                    assert_eq!((detail.field, detail.reason), ([0; 32], [0; 128]));
                    for (actual, expected) in output.into_iter().zip(expected) {
                        assert_eq!(actual.to_bits(), expected.to_bits());
                    }
                }
                // Given a zero-length output, when C rejects it, then the core error and every sentinel are preserved.
                let error = hermitian_eigenvalues(d, &matrix[..d * d], &mut [], &mut core_work)
                    .unwrap_err();
                let Error::InvalidInput { name, reason } = error else {
                    panic!("expected input error")
                };
                let mut output = [sentinel; 17];
                let mut work = [capi::RmLindbladComplex { re: 9.0, im: 9.0 }; 1024];
                let mut detail = core::mem::MaybeUninit::<capi::RmLindbladErrorDetail>::uninit();
                // SAFETY: the output pointer is live even with zero declared length; buffers are disjoint.
                let code = unsafe {
                    capi::$call(
                        d,
                        input.as_ptr(),
                        d * d,
                        output.as_mut_ptr(),
                        0,
                        work.as_mut_ptr(),
                        work.len(),
                        detail.as_mut_ptr(),
                    )
                };
                assert_eq!(code, 1025);
                assert_eq!(capi::rm_lindblad_error_kind(code), 1);
                // SAFETY: the kind helper returns a static nul-terminated string.
                assert_eq!(
                    unsafe { CStr::from_ptr(capi::rm_lindblad_error_kind_name(code)) },
                    c"invalid_input"
                );
                // SAFETY: the completed call initializes every field of detail.
                let detail = unsafe { detail.assume_init() };
                assert_eq!((detail.code, detail.set), (code, 0));
                assert_eq!((detail.expected, detail.found, detail.index), (0, 0, 0));
                assert_eq!(
                    (
                        detail.expected_value.to_bits(),
                        detail.found_value.to_bits()
                    ),
                    (0, 0)
                );
                assert_eq!(
                    detail.field.map(|c| c.to_ne_bytes()[0]).as_slice(),
                    padded::<32>(name)
                );
                assert_eq!(
                    detail.reason.map(|c| c.to_ne_bytes()[0]).as_slice(),
                    padded::<128>(reason)
                );
                assert!(
                    output
                        .into_iter()
                        .all(|x| x.to_bits() == sentinel.to_bits())
                );
            }
        }
    };
}

fn padded<const N: usize>(text: &str) -> [u8; N] {
    let mut result = [0; N];
    for (dst, src) in result.iter_mut().take(N - 1).zip(text.bytes()) {
        *dst = src;
    }
    result
}

eigenvalue_staging!(
    eigenvalue_staging_f64,
    f64,
    rm_lindblad_hermitian_eigenvalues
);
eigenvalue_staging!(
    eigenvalue_staging_f32,
    f32,
    rm_lindblad_hermitian_eigenvalues_f32
);
