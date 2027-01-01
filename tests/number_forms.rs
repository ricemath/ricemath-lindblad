//! Generated number forms preserve the plain API and its output bits.
#[cfg(test)]
mod common;

use core::fmt::Debug;
use ricemath_lindblad::*;

fn compare_outputs<T: Debug + Eq, const N: usize>(
    plain: impl FnOnce(&mut [Complex<f64>]) -> Result<T, Error>,
    ratio: impl FnOnce(&mut [Complex<f64>]) -> Result<T, Error>,
) {
    let (mut expected, mut actual) = ([Complex::zero(); N], [Complex::zero(); N]);
    let result = plain(&mut expected);
    assert!(result.is_ok(), "example must succeed: {result:?}");
    assert_eq!(ratio(&mut actual), result);
    for (a, b) in actual.iter().zip(expected) {
        assert_eq!(a.re.to_bits(), b.re.to_bits());
        assert_eq!(a.im.to_bits(), b.im.to_bits());
    }
}

#[test]
fn assigned_lists_and_examples_are_complete_and_current() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools").is_dir() || !root.join("docs/number-forms").is_dir() {
        println!("number-form repository check omitted: generator folders are absent");
        return;
    }
    let result = std::process::Command::new("python3")
        .args(["-I", "tools/gen_number_forms.py", "--check", "--complete"])
        .current_dir(root)
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
}

#[test]
fn qubit_and_thermal_ratio_outputs_have_the_plain_bits() {
    let z = Complex::zero();
    let rho = [
        Complex::real(0.5),
        Complex::real(0.25),
        Complex::real(0.25),
        Complex::real(0.5),
    ];
    compare_outputs::<_, 4>(
        |out| thermal_state(2, 0.5, out),
        |out| thermal_state_ratio(2, (1, 2), out),
    );
    compare_outputs::<_, 4>(
        |out| qubit_relaxation(1.0, 0.5, -0.5, &rho, 0.5, out),
        |out| qubit_relaxation_ratio(1_i32, (1, 2), (-1, 2), &rho, (1, 2), out),
    );
    compare_outputs::<_, 4>(
        |out| driven_qubit_steady_state(0.5, -0.5, 1.0, 0.5, out),
        |out| driven_qubit_steady_state_ratio((1, 2), (-1, 2), 1_i64, (1, 2), out),
    );
    compare_outputs::<_, 4>(
        |out| qubit_thermal_relaxation(1.0, 0.5, 0.5, -0.5, &rho, 0.5, out),
        |out| qubit_thermal_relaxation_ratio(1_i32, (1, 2), (1, 2), (-1, 2), &rho, (1, 2), out),
    );
    compare_outputs::<_, 4>(
        |out| bloch_state(0.5, 0.0, -0.5, out),
        |out| bloch_state_ratio((1, 2), 0_i64, (-1, 2), out),
    );
    let mut out = [z; 4];
    assert!(thermal_state_ratio(2, (1, 0), &mut out).is_err());
    assert!(thermal_state_ratio(2, 9_007_199_254_740_993_i64, &mut out).is_err());
    assert_eq!(
        thermal_state_ratio(2, -1_i32, &mut out),
        thermal_state(2, -1.0, &mut out)
    );
    compare_outputs::<_, 4>(
        |out| qubit_relaxation(0.0, 0.0, 0.0, &rho, 0.0, out),
        |out| qubit_relaxation_ratio(0_i32, 0_i64, 0_i32, &rho, 0_i64, out),
    );
}

#[test]
fn matrix_evolution_and_correlation_ratio_outputs_have_the_plain_bits() {
    let z = Complex::zero();
    let h = [Complex::real(-0.5), z, z, Complex::real(0.5)];
    let lower = [z, Complex::one(), z, z];
    let model = Model::new(2, &h, &lower, &[1.0]).unwrap();
    let rho = [z, z, z, Complex::one()];
    compare_outputs::<_, 4>(
        |out| complex_expm(2, &h, 0.5, out, &mut [z; 8]),
        |out| complex_expm_ratio(2, &h, (1, 2), out, &mut [z; 8]),
    );
    compare_outputs::<_, 16>(
        |out| propagator(&model, 0.5, out, &mut [z; 48]),
        |out| propagator_ratio(&model, (1, 2), out, &mut [z; 48]),
    );
    compare_outputs::<_, 4>(
        |out| evolve_exact(&model, &rho, 0.5, out, &mut [z; 64]),
        |out| evolve_exact_ratio(&model, &rho, (1, 2), out, &mut [z; 64]),
    );
    compare_outputs::<_, 4>(
        |out| evolve_adaptive(&model, &rho, 0.5, 0.0001, out, &mut [z; 48]),
        |out| evolve_adaptive_ratio(&model, &rho, (1, 2), (1, 10_000), out, &mut [z; 48]),
    );
    compare_outputs::<_, 4>(
        |out| evolve_rk4(&model, &rho, 0.5, 4, out, &mut [z; 20]),
        |out| evolve_rk4_ratio(&model, &rho, (1, 2), 4, out, &mut [z; 20]),
    );
    compare_outputs::<_, 4>(
        |out| evolve_rk4_driven(&model, &h, 0.5, &rho, 0.5, 4, out, &mut [z; 20]),
        |out| evolve_rk4_driven_ratio(&model, &h, (1, 2), &rho, (1, 2), 4, out, &mut [z; 20]),
    );
    compare_outputs::<_, 4>(
        |out| correlation_series(&model, &rho, &rho, &rho, 0.5, out, &mut [z; 72]),
        |out| correlation_series_ratio(&model, &rho, &rho, &rho, (1, 2), out, &mut [z; 72]),
    );
    let plain = two_time_correlation(&model, &rho, &rho, &rho, 0.5, &mut [z; 72]).unwrap();
    let ratio = two_time_correlation_ratio(&model, &rho, &rho, &rho, (1, 2), &mut [z; 72]).unwrap();
    assert_eq!(ratio.re.to_bits(), plain.re.to_bits());
    assert_eq!(ratio.im.to_bits(), plain.im.to_bits());
}

#[test]
fn trajectory_ratio_outputs_have_the_plain_bits() {
    let z = Complex::zero();
    let h = [z; 4];
    let lower = [z, Complex::one(), z, z];
    let model = Model::new(2, &h, &lower, &[1.0]).unwrap();
    let psi = [z, Complex::one()];
    compare_outputs::<_, 2>(
        |out| no_jump_evolve(&model, &psi, 0.5, out, &mut [z; 16]).map(f64::to_bits),
        |out| no_jump_evolve_ratio(&model, &psi, (1, 2), out, &mut [z; 16]).map(f64::to_bits),
    );
    for (uniforms, ratios) in [
        ([0.5, 0.5, 0.5], [(1, 2), (1, 2), (1, 2)]),
        ([0.75, 0.5, 0.5], [(3, 4), (1, 2), (1, 2)]),
    ] {
        compare_outputs::<_, 2>(
            |out| jump_trajectory(&model, &psi, 0.5, &uniforms, out, &mut [z; 20]),
            |out| {
                jump_trajectory_ratio(
                    &model,
                    &psi,
                    (1, 2),
                    &ratios,
                    out,
                    &mut [z; 20],
                    &mut [0.0; 3],
                )
            },
        );
    }
}

#[test]
fn exact_numbers_refuse_integers_f64_cannot_hold() {
    let limit = 9_007_199_254_740_992_i64;
    assert_eq!(limit.to_f64(), Some(9_007_199_254_740_992.0));
    assert_eq!(9_007_199_254_740_993_i64.to_f64(), None);
    assert_eq!(u64::MAX.to_f64(), None);
    assert_eq!(i32::MIN.to_f64(), Some(-2_147_483_648.0));
    assert_eq!(7_u32.to_f64(), Some(7.0));
    assert_eq!(
        (1_i64, 3_i64).to_f64(),
        Fraction::new(1, 3).and_then(Fraction::to_float)
    );
    assert_eq!((1_i64, 0_i64).to_f64(), None);
}

fn number_forms_tool(root: &std::path::Path, args: &[&str]) -> (bool, String) {
    let run = std::process::Command::new("python3")
        .arg("-I")
        .arg(root.join("tools/gen_number_forms.py"))
        .args(args)
        .output()
        .unwrap();
    let text = [run.stdout, run.stderr].concat();
    (run.status.success(), String::from_utf8(text).unwrap())
}

#[test]
fn check_names_new_functions_and_open_cells() {
    let here = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    if !here.join("tools").is_dir() {
        println!("number-form generator check omitted: tools folder is absent");
        return;
    }
    let root = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("number-forms-check");
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::create_dir_all(root.join("tools")).unwrap();
    std::fs::copy(
        here.join("tools/gen_number_forms.py"),
        root.join("tools/gen_number_forms.py"),
    )
    .unwrap();
    let source = root.join("src/a.rs");
    std::fs::write(
        &source,
        "/// `half(1.0)`\npub fn half(x: f64) -> Result<f64, Error> {}\n\npub fn half_u() {}\n",
    )
    .unwrap();
    assert!(number_forms_tool(&root, &["--write", "a"]).0);
    assert_eq!(
        number_forms_tool(&root, &["--check"]),
        (
            true,
            "number forms: ok, 1 modules; without a list: none\n".into()
        )
    );
    let text = std::fs::read_to_string(&source).unwrap();
    std::fs::write(
        &source,
        format!("{text}\npub fn twice(x: f64) -> f64 {{}}\n"),
    )
    .unwrap();
    let (ok, message) = number_forms_tool(&root, &["--check"]);
    assert!(!ok && message.contains("a.tsv: is old"), "{message}");
    assert!(number_forms_tool(&root, &["--write", "a"]).0);
    let (ok, message) = number_forms_tool(&root, &["--check"]);
    assert!(
        !ok && message.contains("twice: replace the `?`"),
        "{message}"
    );
    std::fs::remove_dir_all(root).unwrap();
}
