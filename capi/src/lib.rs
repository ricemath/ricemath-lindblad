//! Stateless C boundary for the Lindblad library.

#[cfg(test)]
mod tests {
    use super::*;
    use core::mem::{offset_of, size_of};
    use core::ptr::{null, null_mut};

    macro_rules! check_expm {
        ($test:ident, $t:ty, $call:ident) => {
            #[test]
            fn $test() {
                let row = include_str!("../../tests/fixtures/values.tsv").lines()
                    .find(|s| s.starts_with("complex_expm\t-\tgeneric\t1\t")).unwrap();
                let args: std::vec::Vec<$t> = row.split('\t').nth(4).unwrap()
                    .split(';').map(|s| s.parse().unwrap()).collect();
                let a = RmLindbladComplex { re: args[0], im: args[1] };
                let mut out = RmLindbladComplex { re: 7.0, im: 9.0 };
                let mut work = [a; 2];
                let mut detail = Fault { code: 9, field: "old", reason: "old" }.detail();
                let mut expected = [Complex::zero(); 1];
                complex_expm(1, &[Complex::new(a.re, a.im)], args[2], &mut expected,
                    &mut [Complex::zero(); 2]).unwrap();
                // SAFETY: all pointers refer to separate live buffers of the stated lengths.
                let code = unsafe { $call(1, &a, 1, args[2], &mut out, 1, work.as_mut_ptr(), 2, &mut detail) };
                assert_eq!(code, 0);
                assert_eq!(out.re.to_bits(), expected[0].re.to_bits());
                assert_eq!(out.im.to_bits(), expected[0].im.to_bits());
                assert_eq!(detail.code, 0);
                assert_eq!(detail.field, [0; 32]);
                let saved = out;
                // SAFETY: valid disjoint buffers; invalid n is checked before conversion.
                let code = unsafe { $call(0, &a, 1, args[2], &mut out, 1, work.as_mut_ptr(), 2, &mut detail) };
                assert_eq!(code, 257);
                assert_eq!(detail.field, text("n"));
                assert_eq!(detail.reason, text("is outside its range"));
                assert_eq!(out.re.to_bits(), saved.re.to_bits());
                // SAFETY: null out is detected before any dereference.
                let code = unsafe { $call(0, &a, 1, args[2], null_mut(), 1, work.as_mut_ptr(), 2, &mut detail) };
                assert_eq!(code, 3 + 256 * 5);
                assert_eq!(detail.field, text("out"));
                assert_eq!(detail.reason, text("the pointer is null"));
                // SAFETY: null detail is expressly permitted and null out is checked.
                assert_eq!(unsafe { $call(0, &a, 1, args[2], null_mut(), 1, work.as_mut_ptr(), 2, null_mut()) }, code);
                // SAFETY: both null pointers are checked in parameter order.
                assert_eq!(unsafe { $call(1, null(), 1, args[2], null_mut(), 1, work.as_mut_ptr(), 2, &mut detail) }, 515);
                assert_eq!(detail.field, text("a"));
            }
        };
    }
    check_expm!(expm_f64, f64, rm_lindblad_complex_expm);
    check_expm!(expm_f32, f32, rm_lindblad_complex_expm_f32);

    #[test]
    fn layouts() {
        assert_eq!(size_of::<RmLindbladErrorDetail>(), 208);
        assert_eq!([offset_of!(RmLindbladErrorDetail, code), offset_of!(RmLindbladErrorDetail, set),
            offset_of!(RmLindbladErrorDetail, expected), offset_of!(RmLindbladErrorDetail, found),
            offset_of!(RmLindbladErrorDetail, index), offset_of!(RmLindbladErrorDetail, expected_value),
            offset_of!(RmLindbladErrorDetail, found_value), offset_of!(RmLindbladErrorDetail, field),
            offset_of!(RmLindbladErrorDetail, reason)], [0, 4, 8, 16, 24, 32, 40, 48, 80]);
        assert_eq!(size_of::<RmLindbladComplex<f64>>(), 16);
        assert_eq!(size_of::<RmLindbladComplex<f32>>(), 8);
        assert_eq!(offset_of!(RmLindbladComplex<f64>, im), 8);
        assert_eq!(offset_of!(RmLindbladComplex<f32>, im), 4);
    }
}
