//! C number forms reject lossy integers and preserve caller outputs on failure.
use ricemath_lindblad_capi::*;

#[test]
fn checked_number_inputs_and_native_f32_range() {
    let mut out = [RmLindbladComplex { re: -7.0, im: -7.0 }; 4];
    let mut expected = out;
    // SAFETY: disjoint live buffers have the declared lengths; detail may be null.
    {
        assert_eq!(
            // SAFETY: buffers are disjoint and valid for the stated lengths.
            unsafe {
                rm_lindblad_thermal_state(2, 0.5, expected.as_mut_ptr(), 4, core::ptr::null_mut())
            },
            0
        );
        assert_eq!(
            // SAFETY: buffers are disjoint and valid for the stated lengths.
            unsafe {
                rm_lindblad_thermal_state_ratio(
                    2,
                    RmRatio { num: 1, den: 2 },
                    out.as_mut_ptr(),
                    4,
                    core::ptr::null_mut(),
                )
            },
            0
        );
        for (a, b) in out.iter().zip(expected) {
            assert_eq!(a.re.to_bits(), b.re.to_bits());
            assert_eq!(a.im.to_bits(), b.im.to_bits());
        }
        for value in [
            RmRatio { num: 1, den: 0 },
            RmRatio {
                num: 9_007_199_254_740_993,
                den: 1,
            },
        ] {
            assert_eq!(
                // SAFETY: buffers are disjoint and valid for the stated lengths.
                unsafe {
                    rm_lindblad_thermal_state_ratio(
                        2,
                        value,
                        out.as_mut_ptr(),
                        4,
                        core::ptr::null_mut(),
                    )
                } & 255,
                1
            );
        }
        assert_eq!(
            // SAFETY: buffers are disjoint and valid for the stated lengths.
            unsafe {
                rm_lindblad_thermal_state_i64(
                    2,
                    9_007_199_254_740_993,
                    out.as_mut_ptr(),
                    4,
                    core::ptr::null_mut(),
                )
            } & 255,
            1
        );
        let mut single = [RmLindbladComplex {
            re: -7_f32,
            im: -7_f32,
        }; 4];
        assert_eq!(
            // SAFETY: buffers are disjoint and valid for the stated lengths.
            unsafe {
                rm_lindblad_thermal_state_f32(
                    2,
                    f32::INFINITY,
                    single.as_mut_ptr(),
                    4,
                    core::ptr::null_mut(),
                )
            } & 255,
            1
        );
        assert_eq!(single[0].re.to_bits(), (-7_f32).to_bits());
    }
}
