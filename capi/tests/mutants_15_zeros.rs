//! C caller checks for real eigenvalue staging at output capacity boundaries.
use core::ffi::CStr;
use ricemath_lindblad::{Complex, Error, observe::hermitian_eigenvalues};
use ricemath_lindblad_capi as capi;

macro_rules! eigenvalue_staging {
    ($test:ident, $t:ty, $call:ident) => {
        #[test]
        fn $test() {
            // Given signed-zero matrices, when output capacity crosses d, then C preserves core bits and errors.
            for d in [1, 2, 16] {
                let matrix = vec![Complex::<$t>::new(-0.0, 0.0); d * d];
                let input: Vec<_> = matrix
                    .iter()
                    .map(|z| capi::RmLindbladComplex { re: z.re, im: z.im })
                    .collect();
                for capacity in [d - 1, d, d + 1] {
                    let mut expected: Vec<$t> = vec![-7.0; d + 1];
                    let mut core_work = vec![Complex::<$t>::zero(); d * d];
                    let result = hermitian_eigenvalues(
                        d,
                        &matrix,
                        &mut expected[..capacity],
                        &mut core_work,
                    );
                    let (wanted_code, field, reason) = match result {
                        Ok(()) => (0, "", ""),
                        Err(Error::InvalidInput { name, reason }) => {
                            assert_eq!(name, "out");
                            (1025, name, reason)
                        }
                        Err(error) => panic!("unexpected core error: {error}"),
                    };
                    let mut output: Vec<$t> = vec![-7.0; d + 1];
                    let mut work = vec![capi::RmLindbladComplex { re: -7.0, im: -7.0 }; d * d];
                    let mut detail = dirty_detail();
                    // SAFETY: input, output, workspace and detail are live disjoint buffers of the stated lengths.
                    let code = unsafe {
                        capi::$call(
                            d,
                            input.as_ptr(),
                            input.len(),
                            output.as_mut_ptr(),
                            capacity,
                            work.as_mut_ptr(),
                            work.len(),
                            &mut detail,
                        )
                    };
                    assert_eq!(code, wanted_code);
                    for (actual, wanted) in output.iter().zip(&expected) {
                        assert_eq!(actual.to_bits(), wanted.to_bits());
                    }
                    check_detail(&detail, wanted_code, field, reason);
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
        1025 => (1, c"invalid_input"),
        other => panic!("unexpected C code: {other}"),
    };
    assert_eq!(capi::rm_lindblad_error_kind(code), kind);
    // SAFETY: the exported helper returns an immutable static nul-terminated string.
    let actual = unsafe { CStr::from_ptr(capi::rm_lindblad_error_kind_name(code)) };
    assert_eq!(actual.to_bytes_with_nul(), name.to_bytes_with_nul());
}

eigenvalue_staging!(
    zero_eigenvalue_staging_f64,
    f64,
    rm_lindblad_hermitian_eigenvalues
);
eigenvalue_staging!(
    zero_eigenvalue_staging_f32,
    f32,
    rm_lindblad_hermitian_eigenvalues_f32
);
