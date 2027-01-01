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

#[test]
fn index_coverage_and_generator_are_current() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap_or_else(|| panic!("repository root absent"));
    let result = std::process::Command::new("python3")
        .args(["-I", "tools/gen_c_number_forms.py", "--check"])
        .current_dir(root)
        .output()
        .unwrap_or_else(|e| panic!("number-form generator: {e:?}"));
    assert!(
        result.status.success(),
        "{}{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    let table = std::fs::read_to_string(root.join("docs/c-number-forms.tsv"))
        .unwrap_or_else(|e| panic!("C inventory: {e:?}"));
    let header = std::fs::read_to_string(root.join("capi/include/ricemath_lindblad.h"))
        .unwrap_or_else(|e| panic!("C header: {e:?}"));
    let index = std::fs::read_to_string(root.join("docs/number-forms.tsv"))
        .unwrap_or_else(|e| panic!("shared index: {e:?}"));
    for line in table.lines().skip(1) {
        let cells: Vec<_> = line.split('\t').collect();
        for name in &cells[1..4] {
            if *name != "-" {
                assert!(header.contains(&format!("{name}(")), "missing {name}");
            } else {
                assert!(
                    !cells[4].is_empty(),
                    "unexplained missing form: {}",
                    cells[0]
                );
            }
        }
    }
    for row in index.lines().skip(1) {
        let cells: Vec<_> = row.split('\t').collect();
        if cells[2] != "-" {
            assert!(
                table.lines().any(|r| r
                    .split('\t')
                    .next()
                    .is_some_and(|n| n.strip_prefix("rm_lindblad_").unwrap_or(n) == cells[1])),
                "missing indexed function {}",
                cells[1]
            );
        }
    }
}

#[test]
fn ratios_reduce_before_the_integer_check_and_failures_preserve_outputs() {
    let mut out = [RmLindbladComplex { re: -7.0, im: -7.0 }; 4];
    for value in [
        RmRatio {
            num: 9_007_199_254_740_993,
            den: -1,
        },
        RmRatio {
            num: 18_014_398_509_481_986,
            den: 2,
        },
    ] {
        // SAFETY: out is a live buffer of four disjoint entries; detail is null.
        let code = unsafe {
            rm_lindblad_thermal_state_ratio(2, value, out.as_mut_ptr(), 4, core::ptr::null_mut())
        };
        assert_eq!(code, 513);
        for z in out {
            assert_eq!(z.re.to_bits(), (-7_f64).to_bits());
        }
    }
    // SAFETY: out is a live buffer of four disjoint entries; detail is null.
    let code = unsafe {
        rm_lindblad_thermal_state_ratio(
            2,
            RmRatio { num: -1, den: -2 },
            out.as_mut_ptr(),
            4,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(code, 0);
    assert_eq!(out[0].re.to_bits(), 0.75_f64.to_bits());
}
