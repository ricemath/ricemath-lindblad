//! Executable README examples and coverage of the crate-root function index.

#[cfg(test)]
mod common;

#[test]
fn readme_function_index_covers_root_exports() {
    // Given the root exports, when a reader scans the index, then every function has one row.
    let root = include_str!("../src/lib.rs");
    let readme = include_str!("../README.md");
    for line in root.lines().filter(|line| line.starts_with("pub use ")) {
        let Some((module, exports)) = line.trim_end_matches(';').split_once("::") else {
            continue;
        };
        if [
            "pub use complex",
            "pub use error",
            "pub use float",
            "pub use model",
            "pub use types",
        ]
        .contains(&module)
        {
            continue;
        }
        for name in exports.trim_matches(['{', '}']).split(", ") {
            assert_eq!(
                readme.matches(&format!("| [`{name}`](#{name}) | ")).count(),
                1
            );
        }
    }
}

fn assert_block_matches(page: &str, name: &str) {
    let blocks: Vec<_> = page.split("```rust\n").skip(1).collect();
    assert_eq!(blocks.len(), 1, "{name}");
    let body = include_str!("doc_examples.rs")
        .split_once(&format!("fn {name}_block_1()"))
        .and_then(|(_, text)| text.split_once("{\n"))
        .and_then(|(_, text)| text.split_once("\n}"))
        .map(|(text, _)| text);
    let block = blocks.first().and_then(|text| text.split("```").next());
    assert!(body.is_some() && block.is_some(), "{name}");
    let tokens = |text: &str| {
        text.chars()
            .filter(|c| !c.is_whitespace())
            .collect::<String>()
    };
    assert_eq!(
        tokens(body.unwrap_or("")),
        tokens(block.unwrap_or("")),
        "{name}"
    );
}

#[test]
fn readme_sections_and_metadata_obey_package_limits() {
    // Given the documentation, when inspected, then sections are ordered and metadata is bounded.
    let readme = include_str!("../README.md");
    let headings: Vec<_> = readme
        .lines()
        .filter(|line| line.starts_with("## "))
        .collect();
    assert_eq!(
        headings,
        [
            "## Install",
            "## Quick start",
            "## Functions",
            "## Errors",
            "## Number types",
            "## Accuracy",
            "## Sources",
            "## Release notes",
            "## Help",
        ]
    );
    let package = include_str!("../Cargo.toml")
        .split("[lib]")
        .next()
        .unwrap_or("");
    let metadata = include_str!("../docs/metadata.toml");
    for (text, key, min, max) in [
        (package, "description", 1, 200),
        (metadata, "description", 1, 350),
    ] {
        let fields = quoted_field(text, key);
        let length = fields.first().map_or(0, |value| value.len());
        assert!((min..=max).contains(&length));
    }
    for (text, key, min, max) in [
        (package, "keywords", 1, 5),
        (metadata, "topics", 1, 20),
        (metadata, "search_phrases", 10, 20),
    ] {
        assert!((min..=max).contains(&quoted_field(text, key).len()));
    }
    for value in quoted_field(metadata, "topics")
        .iter()
        .chain(quoted_field(package, "keywords").iter())
    {
        assert!(
            value
                .bytes()
                .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
        );
    }
    for category in quoted_field(package, "categories") {
        assert!(["science", "mathematics", "no-std"].contains(&category));
    }
}

fn quoted_field<'a>(text: &'a str, key: &str) -> Vec<&'a str> {
    let Some((_, tail)) = text.split_once(&format!("{key} = ")) else {
        return Vec::new();
    };
    let value = if tail.starts_with('[') {
        tail.split(']').next().unwrap_or("")
    } else {
        tail.lines().next().unwrap_or("")
    };
    value.split('"').skip(1).step_by(2).collect()
}

#[test]
fn guide_rust_blocks_match_executable_tests() {
    // Given the guide pages, when a block changes, then its executable copy must change with it.
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/guide");
    for page in [
        "build-lindblad-generator",
        "build-oscillator-states",
        "compute-expectation-values",
        "compute-matrix-exponential",
        "evolve-density-matrix",
        "solve-lindblad-steady-state",
        "compute-qubit-relaxation",
        "simulate-quantum-jump-trajectories",
    ] {
        let text = std::fs::read_to_string(dir.join(format!("{page}.md"))).unwrap_or_default();
        assert_block_matches(&text, &format!("guide_{}", page.replace('-', "_")));
    }
}

#[test]
fn readme_and_guide_links_resolve() {
    // Given README and guide pages, when links are followed, then each target file exists.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut pages = vec![(root.to_path_buf(), root.join("README.md"))];
    if let Ok(entries) = std::fs::read_dir(root.join("docs/guide")) {
        for entry in entries.flatten() {
            pages.push((root.join("docs/guide"), entry.path()));
        }
    }
    let mut checked = 0;
    for (base, page) in pages {
        let text = std::fs::read_to_string(&page).unwrap_or_default();
        for target in text.split("](").skip(1).filter_map(|t| t.split(')').next()) {
            if target.starts_with("http") || target.starts_with('#') {
                continue;
            }
            let file = target.split('#').next().unwrap_or("");
            assert!(base.join(file).exists(), "{} -> {target}", page.display());
            checked += 1;
        }
    }
    assert!(checked > 20);
}

#[test]
fn guide_build_lindblad_generator_block_1() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_lindblad::{Complex, Model, effective_hamiltonian, lindblad_rhs, liouvillian};
    use std::io::Write;
    let z = Complex::<f64>::zero();
    let h = [z; 4];
    let lower = [z, Complex::one(), z, z];
    let rates = [2.0];
    let model = Model::new(2, &h, &lower, &rates)?;
    let excited = [z, z, z, Complex::one()];
    let (mut drho, mut s, mut heff) = ([z; 4], [z; 16], [z; 4]);
    lindblad_rhs(&model, &excited, &mut drho, &mut [z; 8])?;
    liouvillian(&model, &mut s, &mut [z; 4])?;
    effective_hamiltonian(&model, &mut heff)?;
    let ([gg, _, _, ee], [.., s_last], [.., h_ee]) = (drho, s, heff);
    let (dg, de, s15, he) = (gg.re, ee.re, s_last.re, h_ee.im);
    writeln!(std::io::stdout(), "d rho/dt: gg {dg}, ee {de}")?;
    writeln!(std::io::stdout(), "S[15] {s15}, Im H_eff {he}")?;
    assert!((gg.re - 2.0).abs() < 1e-15 && (ee.re + 2.0).abs() < 1e-15);
    assert!((s_last.re + 2.0).abs() < 1e-15 && (h_ee.im + 1.0).abs() < 1e-15);
    Ok::<(), Box<dyn core::error::Error>>(())
}

#[test]
fn guide_build_oscillator_states_block_1() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_lindblad::{
        Complex, coherent_ket, create, destroy, number_operator, thermal_state,
    };
    use std::io::Write;
    let z = Complex::<f64>::zero();
    let (mut a, mut adag, mut n) = ([z; 16], [z; 16], [z; 16]);
    destroy(4, &mut a)?;
    create(4, &mut adag)?;
    number_operator(4, &mut n)?;
    let mut rho = [z; 16];
    thermal_state(4, 0.5, &mut rho)?;
    let mut ket = [z; 4];
    coherent_ket(4, Complex::new(0.5, 0.0), &mut ket)?;
    let ([p0, ..], [c0, c1, ..]) = (rho, ket);
    let norm: f64 = ket.iter().map(|c| c.norm_sqr()).sum();
    writeln!(std::io::stdout(), "thermal p0 = {}", p0.re)?;
    let ratio = c1.re / c0.re;
    writeln!(std::io::stdout(), "c1/c0 = {ratio}, norm = {norm}")?;
    assert!(a.get(1).is_some_and(|v| (v.re - 1.0).abs() < 1e-15));
    assert!(adag.get(4).is_some_and(|v| (v.re - 1.0).abs() < 1e-15));
    assert!(n.get(15).is_some_and(|v| (v.re - 3.0).abs() < 1e-15));
    assert!((p0.re - 0.675).abs() < 1e-15);
    assert!((c1.re / c0.re - 0.5).abs() < 1e-15 && (norm - 1.0).abs() < 1e-14);
    Ok::<(), Box<dyn core::error::Error>>(())
}

#[test]
fn guide_compute_expectation_values_block_1() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_lindblad::{Complex, expectation, hermiticity_defect, purity_of, trace_of};
    use std::io::Write;
    let z = Complex::<f64>::zero();
    let projector = [z, z, z, Complex::one()];
    let quarter = Complex::real(0.25);
    let rho = [Complex::real(0.75), quarter, quarter, quarter];
    let population = expectation(2, &projector, &rho)?;
    let trace = trace_of(2, &rho)?;
    let purity = purity_of(2, &rho)?;
    let defect = hermiticity_defect(2, &rho)?;
    let (pe, tr) = (population.re, trace.re);
    writeln!(std::io::stdout(), "<P_e> = {pe}, trace = {tr}")?;
    writeln!(std::io::stdout(), "purity = {purity}, defect = {defect}")?;
    assert!((population.re - 0.25).abs() < 1e-15);
    assert!((trace.re - 1.0).abs() < 1e-15);
    assert!((purity - 0.75).abs() < 1e-15 && defect < 1e-15);
    Ok::<(), Box<dyn core::error::Error>>(())
}

#[test]
fn guide_compute_matrix_exponential_block_1() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_lindblad::{Complex, complex_expm};
    use std::io::Write;
    let z = Complex::<f64>::zero();
    let one = Complex::one();
    let a = [z, -one, one, z];
    let t = core::f64::consts::FRAC_PI_2;
    let (mut out, mut work) = ([z; 4], [z; 8]);
    complex_expm(2, &a, t, &mut out, &mut work)?;
    let [cos, minus_sin, sin, _] = out;
    let (c, m, s) = (cos.re, minus_sin.re, sin.re);
    writeln!(std::io::stdout(), "cos {c}, -sin {m}, sin {s}")?;
    assert!(cos.re.abs() < 1e-14);
    assert!((minus_sin.re + 1.0).abs() < 1e-14 && (sin.re - 1.0).abs() < 1e-14);
    Ok::<(), Box<dyn core::error::Error>>(())
}

#[test]
fn guide_evolve_density_matrix_block_1() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_lindblad::{Complex, Model, evolve_adaptive, evolve_exact, evolve_rk4};
    use std::io::Write;
    let z = Complex::<f64>::zero();
    let lower = [z, Complex::one(), z, z];
    let h = [z; 4];
    let model = Model::new(2, &h, &lower, &[1.0])?;
    let rho0 = [z, z, z, Complex::one()];
    let (mut exact, mut rk4, mut adaptive) = ([z; 4], [z; 4], [z; 4]);
    evolve_exact(&model, &rho0, 1.0, &mut exact, &mut [z; 64])?;
    evolve_rk4(&model, &rho0, 1.0, 200, &mut rk4, &mut [z; 20])?;
    let accepted = evolve_adaptive(&model, &rho0, 1.0, 1e-10, &mut adaptive, &mut [z; 48])?;
    let want = (-1.0_f64).exp();
    let pops = [exact[3].re, rk4[3].re, adaptive[3].re];
    writeln!(
        std::io::stdout(),
        "excited population {pops:?}, steps {accepted}"
    )?;
    assert!(pops.iter().all(|p| (p - want).abs() < 1e-8));
    Ok::<(), Box<dyn core::error::Error>>(())
}

#[test]
fn guide_solve_lindblad_steady_state_block_1() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_lindblad::{Complex, Model, driven_qubit_steady_state, steady_state};
    use std::io::Write;
    let z = Complex::<f64>::zero();
    let half = Complex::real(0.5);
    let h = [z, half, half, z];
    let lower = [z, Complex::one(), z, z];
    let model = Model::new(2, &h, &lower, &[1.0])?;
    let (mut rho, mut closed) = ([z; 4], [z; 4]);
    steady_state(&model, &mut rho, &mut [z; 20])?;
    driven_qubit_steady_state(1.0, 0.0, 1.0, 0.0, &mut closed)?;
    let pe = rho[3].re;
    writeln!(std::io::stdout(), "excited population {pe}")?;
    assert!((rho[0].re + rho[3].re - 1.0).abs() < 1e-12);
    assert!(
        rho.iter()
            .zip(closed.iter())
            .all(|(a, b)| (a.re - b.re).abs() < 1e-12 && (a.im - b.im).abs() < 1e-12)
    );
    Ok::<(), Box<dyn core::error::Error>>(())
}

#[test]
fn guide_compute_qubit_relaxation_block_1() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_lindblad::{Complex, qubit_relaxation};
    use std::io::Write;
    let z = Complex::<f64>::zero();
    let rho0 = [z, z, z, Complex::one()];
    let mut rho = [z; 4];
    qubit_relaxation(1.0, 0.0, 0.0, &rho0, 1.0, &mut rho)?;
    let pe = rho[3].re;
    writeln!(std::io::stdout(), "excited population {pe}")?;
    assert!((pe - (-1.0_f64).exp()).abs() < 1e-14);
    Ok::<(), Box<dyn core::error::Error>>(())
}

#[test]
fn guide_simulate_quantum_jump_trajectories_block_1() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_lindblad::{Complex, Model, jump_trajectory, no_jump_evolve};
    use std::io::Write;
    let z = Complex::<f64>::zero();
    let lower = [z, Complex::one(), z, z];
    let h = [z; 4];
    let model = Model::new(2, &h, &lower, &[1.0])?;
    let psi0 = [z, Complex::one()];
    let mut phi = [z; 2];
    let survival = no_jump_evolve(&model, &psi0, 1.0, &mut phi, &mut [z; 20])?;
    let mut psi = [z; 2];
    let uniforms = [0.5, 0.5, 0.5, 0.5];
    let jumps = jump_trajectory(&model, &psi0, 1.0, &uniforms, &mut psi, &mut [z; 20])?;
    writeln!(std::io::stdout(), "survival {survival}, jumps {jumps}")?;
    assert!((survival - (-1.0_f64).exp()).abs() < 1e-12);
    assert_eq!(jumps, 1);
    assert!((psi[0].re - 1.0).abs() < 1e-12 && psi[1].re.abs() < 1e-12);
    Ok::<(), Box<dyn core::error::Error>>(())
}

// GENERATED EXAMPLES BEGIN
// Each README example has a tested copy below. The test runs the copy, captures what it prints
// and compares it with the block that follows the example in README.md.
use std::cell::RefCell;

thread_local! {
    static CAPTURED: RefCell<String> = const { RefCell::new(String::new()) };
}

macro_rules! println {
    ($($arg:tt)*) => {
        $crate::CAPTURED.with(|captured| {
            use std::fmt::Write as _;
            let _ = writeln!(captured.borrow_mut(), $($arg)*);
        })
    };
}

fn tokens(text: &str) -> String {
    text.chars().filter(|c| !c.is_whitespace()).collect()
}

fn example_blocks(heading: &str) -> Vec<(String, String)> {
    let readme = include_str!("../README.md");
    let rest = readme
        .split_once(&format!("\n{heading}\n"))
        .map_or("", |(_, rest)| rest);
    let body = rest.split("\n## ").next().unwrap_or("");
    let body = body.split("\n### ").next().unwrap_or("");
    body.split("```rust\n")
        .skip(1)
        .map(|piece| {
            let code = piece.split("```").next().unwrap_or("");
            let shown = piece.split_once("```text\n").map_or("", |(_, text)| text);
            (
                code.to_string(),
                shown.split("```").next().unwrap_or("").to_string(),
            )
        })
        .collect()
}

fn tested_copy(name: &str) -> String {
    let source = include_str!("doc_examples.rs");
    let after = source
        .split_once(&format!("// BEGIN {name}\n"))
        .map_or("", |(_, rest)| rest);
    after
        .split(&format!("// END {name}\n"))
        .next()
        .unwrap_or("")
        .to_string()
}

fn check(
    heading: &str,
    index: usize,
    name: &str,
    run: impl FnOnce() -> Result<(), ricemath_lindblad::Error>,
) -> Result<(), ricemath_lindblad::Error> {
    CAPTURED.with(|captured| captured.borrow_mut().clear());
    run()?;
    let actual = CAPTURED.with(|captured| captured.borrow().clone());
    let (code, expected) = example_blocks(heading)
        .get(index)
        .cloned()
        .unwrap_or_default();
    assert!(
        !code.is_empty(),
        "no README example {index} under {heading}"
    );
    assert!(
        tokens(&code) == tokens(&tested_copy(name)),
        "README code of {name} differs from its tested copy"
    );
    assert!(actual == expected, "@@{name}@@\n{actual}@@END@@");
    Ok(())
}

mod quick_start_1 {
    // BEGIN quick_start_1
    use ricemath_lindblad::{Complex, Model, evolve_exact};

    fn main() -> Result<(), ricemath_lindblad::Error> {
        let z = Complex::<f64>::zero();
        let h = [z; 4];
        let lower = [z, Complex::one(), z, z];
        let model = Model::new(2, &h, &lower, &[1.0])?;
        let rho0 = [z, z, z, Complex::one()];
        let (mut rho, mut work) = ([z; 4], [z; 64]);
        evolve_exact(&model, &rho0, 1.0, &mut rho, &mut work)?;
        let [_, _, _, excited] = rho;
        println!("excited population: {:.4}", excited.re);
        Ok(())
    }
    // END quick_start_1
    pub(crate) fn run() -> Result<(), ricemath_lindblad::Error> {
        main()
    }
}

#[test]
fn readme_example_quick_start_1() -> Result<(), ricemath_lindblad::Error> {
    // Given the README program 1 of Quick start, when it runs, then it prints the block after it.
    check("## Quick start", 0, "quick_start_1", quick_start_1::run)
}

mod quick_start_2 {
    // BEGIN quick_start_2
    use ricemath_lindblad::Model;

    fn main() {
        // A model with size 0 is not valid.
        if let Err(error) = Model::<f64>::new(0, &[], &[], &[]) {
            println!("{error}");
        }
    }
    // END quick_start_2
    pub(crate) fn run() -> Result<(), ricemath_lindblad::Error> {
        main();
        Ok(())
    }
}

#[test]
fn readme_example_quick_start_2() -> Result<(), ricemath_lindblad::Error> {
    // Given the README program 2 of Quick start, when it runs, then it prints the block after it.
    check("## Quick start", 1, "quick_start_2", quick_start_2::run)
}

#[test]
fn readme_example_model_new() -> Result<(), ricemath_lindblad::Error> {
    // Given the README example of Model::new, when it runs, then it prints the block after it.
    check(
        "### `Model::new`",
        0,
        "model_new",
        || -> Result<(), ricemath_lindblad::Error> {
            // BEGIN model_new
            use ricemath_lindblad::{Complex, Model};
            let z = Complex::<f64>::zero();
            let h = [z; 4];
            let lower = [z, Complex::one(), z, z];
            let rates = [1.0];
            let model = Model::new(2, &h, &lower, &rates)?;
            println!("size {}, channels {}", model.dim(), model.jump_count());
            // END model_new
            Ok(())
        },
    )
}

#[test]
fn readme_example_model_dim() -> Result<(), ricemath_lindblad::Error> {
    // Given the README example of Model::dim, when it runs, then it prints the block after it.
    check(
        "### `Model::dim`",
        0,
        "model_dim",
        || -> Result<(), ricemath_lindblad::Error> {
            // BEGIN model_dim
            use ricemath_lindblad::{Complex, Model};
            let z = Complex::<f64>::zero();
            let h = [z; 4];
            let lower = [z, Complex::one(), z, z];
            let rates = [1.0];
            let model = Model::new(2, &h, &lower, &rates)?;
            println!("{}", model.dim());
            // END model_dim
            Ok(())
        },
    )
}

#[test]
fn readme_example_model_jump_count() -> Result<(), ricemath_lindblad::Error> {
    // Given the README example of Model::jump_count, when it runs, then it prints the block after it.
    check(
        "### `Model::jump_count`",
        0,
        "model_jump_count",
        || -> Result<(), ricemath_lindblad::Error> {
            // BEGIN model_jump_count
            use ricemath_lindblad::{Complex, Model};
            let z = Complex::<f64>::zero();
            let h = [z; 4];
            let lower = [z, Complex::one(), z, z];
            let rates = [1.0];
            let model = Model::new(2, &h, &lower, &rates)?;
            println!("{}", model.jump_count());
            // END model_jump_count
            Ok(())
        },
    )
}

#[test]
fn readme_example_model_hamiltonian() -> Result<(), ricemath_lindblad::Error> {
    // Given the README example of Model::hamiltonian, when it runs, then it prints the block after it.
    check(
        "### `Model::hamiltonian`",
        0,
        "model_hamiltonian",
        || -> Result<(), ricemath_lindblad::Error> {
            // BEGIN model_hamiltonian
            use ricemath_lindblad::{Complex, Model};
            let z = Complex::<f64>::zero();
            let h = [z; 4];
            let lower = [z, Complex::one(), z, z];
            let rates = [1.0];
            let model = Model::new(2, &h, &lower, &rates)?;
            println!("{}", model.hamiltonian().len());
            // END model_hamiltonian
            Ok(())
        },
    )
}

#[test]
fn readme_example_model_jump() -> Result<(), ricemath_lindblad::Error> {
    // Given the README example of Model::jump, when it runs, then it prints the block after it.
    check(
        "### `Model::jump`",
        0,
        "model_jump",
        || -> Result<(), ricemath_lindblad::Error> {
            // BEGIN model_jump
            use ricemath_lindblad::{Complex, Model};
            let z = Complex::<f64>::zero();
            let h = [z; 4];
            let lower = [z, Complex::one(), z, z];
            let rates = [1.0];
            let model = Model::new(2, &h, &lower, &rates)?;
            let entries: Vec<f64> = model.jump(0).iter().map(|c| c.re).collect();
            println!("{entries:?}");
            // END model_jump
            Ok(())
        },
    )
}

#[test]
fn readme_example_model_rate() -> Result<(), ricemath_lindblad::Error> {
    // Given the README example of Model::rate, when it runs, then it prints the block after it.
    check(
        "### `Model::rate`",
        0,
        "model_rate",
        || -> Result<(), ricemath_lindblad::Error> {
            // BEGIN model_rate
            use ricemath_lindblad::{Complex, Model};
            let z = Complex::<f64>::zero();
            let h = [z; 4];
            let lower = [z, Complex::one(), z, z];
            let rates = [1.0];
            let model = Model::new(2, &h, &lower, &rates)?;
            println!("{}", model.rate(0));
            // END model_rate
            Ok(())
        },
    )
}

#[test]
fn readme_example_lindblad_rhs() -> Result<(), ricemath_lindblad::Error> {
    // Given the README example of lindblad_rhs, when it runs, then it prints the block after it.
    check(
        "### `lindblad_rhs`",
        0,
        "lindblad_rhs",
        || -> Result<(), ricemath_lindblad::Error> {
            // BEGIN lindblad_rhs
            use ricemath_lindblad::{Complex, Model, lindblad_rhs};
            let z = Complex::<f64>::zero();
            let h = [z; 4];
            let lower = [z, Complex::one(), z, z];
            let rates = [1.0];
            let model = Model::new(2, &h, &lower, &rates)?;
            let excited = [z, z, z, Complex::one()];
            let (mut out, mut work) = ([z; 4], [z; 8]);
            lindblad_rhs(&model, &excited, &mut out, &mut work)?;
            let [_, _, _, ee] = out;
            println!("{:.4}", ee.re);
            // END lindblad_rhs
            Ok(())
        },
    )
}

#[test]
fn readme_example_liouvillian() -> Result<(), ricemath_lindblad::Error> {
    // Given the README example of liouvillian, when it runs, then it prints the block after it.
    check(
        "### `liouvillian`",
        0,
        "liouvillian",
        || -> Result<(), ricemath_lindblad::Error> {
            // BEGIN liouvillian
            use ricemath_lindblad::{Complex, Model, liouvillian};
            let z = Complex::<f64>::zero();
            let h = [z; 4];
            let lower = [z, Complex::one(), z, z];
            let rates = [1.0];
            let model = Model::new(2, &h, &lower, &rates)?;
            let (mut out, mut work) = ([z; 16], [z; 4]);
            liouvillian(&model, &mut out, &mut work)?;
            let diagonal: Vec<f64> = (0..4)
                .map(|k| out.get(5 * k).map_or(0.0, |c| c.re))
                .collect();
            println!("{diagonal:.4?}");
            // END liouvillian
            Ok(())
        },
    )
}

#[test]
fn readme_example_effective_hamiltonian() -> Result<(), ricemath_lindblad::Error> {
    // Given the README example of effective_hamiltonian, when it runs, then it prints the block after it.
    check(
        "### `effective_hamiltonian`",
        0,
        "effective_hamiltonian",
        || -> Result<(), ricemath_lindblad::Error> {
            // BEGIN effective_hamiltonian
            use ricemath_lindblad::{Complex, Model, effective_hamiltonian};
            let z = Complex::<f64>::zero();
            let h = [z; 4];
            let lower = [z, Complex::one(), z, z];
            let rates = [1.0];
            let model = Model::new(2, &h, &lower, &rates)?;
            let mut out = [z; 4];
            effective_hamiltonian(&model, &mut out)?;
            let [_, _, _, ee] = out;
            println!("{:.4} {:.4}", ee.re, ee.im);
            // END effective_hamiltonian
            Ok(())
        },
    )
}

#[test]
fn readme_example_destroy() -> Result<(), ricemath_lindblad::Error> {
    // Given the README example of destroy, when it runs, then it prints the block after it.
    check(
        "### `destroy`",
        0,
        "destroy",
        || -> Result<(), ricemath_lindblad::Error> {
            // BEGIN destroy
            use ricemath_lindblad::{Complex, destroy};
            let mut out = [Complex::<f64>::zero(); 9];
            destroy(3, &mut out)?;
            println!("{:.4?}", out.iter().map(|c| c.re).collect::<Vec<_>>());
            // END destroy
            Ok(())
        },
    )
}

#[test]
fn readme_example_create() -> Result<(), ricemath_lindblad::Error> {
    // Given the README example of create, when it runs, then it prints the block after it.
    check(
        "### `create`",
        0,
        "create",
        || -> Result<(), ricemath_lindblad::Error> {
            // BEGIN create
            use ricemath_lindblad::{Complex, create};
            let mut out = [Complex::<f64>::zero(); 9];
            create(3, &mut out)?;
            println!("{:.4?}", out.iter().map(|c| c.re).collect::<Vec<_>>());
            // END create
            Ok(())
        },
    )
}

#[test]
fn readme_example_number_operator() -> Result<(), ricemath_lindblad::Error> {
    // Given the README example of number_operator, when it runs, then it prints the block after it.
    check(
        "### `number_operator`",
        0,
        "number_operator",
        || -> Result<(), ricemath_lindblad::Error> {
            // BEGIN number_operator
            use ricemath_lindblad::{Complex, number_operator};
            let mut out = [Complex::<f64>::zero(); 9];
            number_operator(3, &mut out)?;
            println!("{:.4?}", out.iter().map(|c| c.re).collect::<Vec<_>>());
            // END number_operator
            Ok(())
        },
    )
}

#[test]
fn readme_example_thermal_state() -> Result<(), ricemath_lindblad::Error> {
    // Given the README example of thermal_state, when it runs, then it prints the block after it.
    check(
        "### `thermal_state`",
        0,
        "thermal_state",
        || -> Result<(), ricemath_lindblad::Error> {
            // BEGIN thermal_state
            use ricemath_lindblad::{Complex, thermal_state};
            let mut out = [Complex::<f64>::zero(); 9];
            thermal_state(3, 0.5, &mut out)?;
            let diagonal: Vec<f64> = (0..3)
                .map(|n| out.get(4 * n).map_or(0.0, |c| c.re))
                .collect();
            println!("{diagonal:.4?}");
            // END thermal_state
            Ok(())
        },
    )
}

#[test]
fn readme_example_coherent_ket() -> Result<(), ricemath_lindblad::Error> {
    // Given the README example of coherent_ket, when it runs, then it prints the block after it.
    check(
        "### `coherent_ket`",
        0,
        "coherent_ket",
        || -> Result<(), ricemath_lindblad::Error> {
            // BEGIN coherent_ket
            use ricemath_lindblad::{Complex, coherent_ket};
            let mut out = [Complex::<f64>::zero(); 4];
            coherent_ket(4, Complex::new(1.0, 0.0), &mut out)?;
            let chances: Vec<f64> = out.iter().map(|c| c.norm_sqr()).collect();
            println!("{chances:.4?}");
            // END coherent_ket
            Ok(())
        },
    )
}

#[test]
fn readme_example_spin_z() -> Result<(), ricemath_lindblad::Error> {
    // Given the README example of spin_z, when it runs, then it prints the block after it.
    check(
        "### `spin_z`",
        0,
        "spin_z",
        || -> Result<(), ricemath_lindblad::Error> {
            // BEGIN spin_z
            use ricemath_lindblad::{Complex, spin_z};
            let mut out = [Complex::<f64>::zero(); 9];
            spin_z(3, &mut out)?;
            println!("{:.4?}", out.iter().map(|c| c.re).collect::<Vec<_>>());
            // END spin_z
            Ok(())
        },
    )
}

#[test]
fn readme_example_spin_raise() -> Result<(), ricemath_lindblad::Error> {
    // Given the README example of spin_raise, when it runs, then it prints the block after it.
    check(
        "### `spin_raise`",
        0,
        "spin_raise",
        || -> Result<(), ricemath_lindblad::Error> {
            // BEGIN spin_raise
            use ricemath_lindblad::{Complex, spin_raise};
            let mut out = [Complex::<f64>::zero(); 9];
            spin_raise(3, &mut out)?;
            println!("{:.4?}", out.iter().map(|c| c.re).collect::<Vec<_>>());
            // END spin_raise
            Ok(())
        },
    )
}

#[test]
fn readme_example_spin_lower() -> Result<(), ricemath_lindblad::Error> {
    // Given the README example of spin_lower, when it runs, then it prints the block after it.
    check(
        "### `spin_lower`",
        0,
        "spin_lower",
        || -> Result<(), ricemath_lindblad::Error> {
            // BEGIN spin_lower
            use ricemath_lindblad::{Complex, spin_lower};
            let mut out = [Complex::<f64>::zero(); 9];
            spin_lower(3, &mut out)?;
            println!("{:.4?}", out.iter().map(|c| c.re).collect::<Vec<_>>());
            // END spin_lower
            Ok(())
        },
    )
}

#[test]
fn readme_example_spin_x() -> Result<(), ricemath_lindblad::Error> {
    // Given the README example of spin_x, when it runs, then it prints the block after it.
    check(
        "### `spin_x`",
        0,
        "spin_x",
        || -> Result<(), ricemath_lindblad::Error> {
            // BEGIN spin_x
            use ricemath_lindblad::{Complex, spin_x};
            let mut out = [Complex::<f64>::zero(); 9];
            spin_x(3, &mut out)?;
            println!("{:.4?}", out.iter().map(|c| c.re).collect::<Vec<_>>());
            // END spin_x
            Ok(())
        },
    )
}

#[test]
fn readme_example_spin_y() -> Result<(), ricemath_lindblad::Error> {
    // Given the README example of spin_y, when it runs, then it prints the block after it.
    check(
        "### `spin_y`",
        0,
        "spin_y",
        || -> Result<(), ricemath_lindblad::Error> {
            // BEGIN spin_y
            use ricemath_lindblad::{Complex, spin_y};
            let mut out = [Complex::<f64>::zero(); 9];
            spin_y(3, &mut out)?;
            let imaginary_parts: Vec<f64> = out.iter().map(|c| c.im).collect();
            println!("{imaginary_parts:.4?}");
            // END spin_y
            Ok(())
        },
    )
}

#[test]
fn readme_example_expectation() -> Result<(), ricemath_lindblad::Error> {
    // Given the README example of expectation, when it runs, then it prints the block after it.
    check(
        "### `expectation`",
        0,
        "expectation",
        || -> Result<(), ricemath_lindblad::Error> {
            // BEGIN expectation
            use ricemath_lindblad::{Complex, expectation};
            let z = Complex::<f64>::zero();
            let rho = [Complex::real(0.75), z, z, Complex::real(0.25)];
            let op = [z, z, z, Complex::one()];
            let value = expectation(2, &op, &rho)?;
            println!("{:.4}", value.re);
            // END expectation
            Ok(())
        },
    )
}

#[test]
fn readme_example_trace_of() -> Result<(), ricemath_lindblad::Error> {
    // Given the README example of trace_of, when it runs, then it prints the block after it.
    check(
        "### `trace_of`",
        0,
        "trace_of",
        || -> Result<(), ricemath_lindblad::Error> {
            // BEGIN trace_of
            use ricemath_lindblad::{Complex, trace_of};
            let z = Complex::<f64>::zero();
            let rho = [Complex::real(0.75), z, z, Complex::real(0.25)];
            let trace = trace_of(2, &rho)?;
            println!("{:.4}", trace.re);
            // END trace_of
            Ok(())
        },
    )
}

#[test]
fn readme_example_hermiticity_defect() -> Result<(), ricemath_lindblad::Error> {
    // Given the README example of hermiticity_defect, when it runs, then it prints the block after it.
    check(
        "### `hermiticity_defect`",
        0,
        "hermiticity_defect",
        || -> Result<(), ricemath_lindblad::Error> {
            // BEGIN hermiticity_defect
            use ricemath_lindblad::{Complex, hermiticity_defect};
            let z = Complex::<f64>::zero();
            let a = [z, Complex::real(1.0), z, z];
            let defect = hermiticity_defect(2, &a)?;
            println!("{defect:.4}");
            // END hermiticity_defect
            Ok(())
        },
    )
}

#[test]
fn readme_example_purity_of() -> Result<(), ricemath_lindblad::Error> {
    // Given the README example of purity_of, when it runs, then it prints the block after it.
    check(
        "### `purity_of`",
        0,
        "purity_of",
        || -> Result<(), ricemath_lindblad::Error> {
            // BEGIN purity_of
            use ricemath_lindblad::{Complex, purity_of};
            let z = Complex::<f64>::zero();
            let rho = [Complex::real(0.75), z, z, Complex::real(0.25)];
            let purity = purity_of(2, &rho)?;
            println!("{purity:.4}");
            // END purity_of
            Ok(())
        },
    )
}

#[test]
fn readme_example_hermitian_eigenvalues() -> Result<(), ricemath_lindblad::Error> {
    // Given the README example of hermitian_eigenvalues, when it runs, then it prints the block after it.
    check(
        "### `hermitian_eigenvalues`",
        0,
        "hermitian_eigenvalues",
        || -> Result<(), ricemath_lindblad::Error> {
            // BEGIN hermitian_eigenvalues
            use ricemath_lindblad::{Complex, hermitian_eigenvalues};
            let z = Complex::<f64>::zero();
            let a = [
                Complex::real(2.0),
                Complex::real(1.0),
                Complex::real(1.0),
                Complex::real(2.0),
            ];
            let (mut values, mut work) = ([0.0; 2], [z; 64]);
            hermitian_eigenvalues(2, &a, &mut values, &mut work)?;
            println!("{values:.4?}");
            // END hermitian_eigenvalues
            Ok(())
        },
    )
}

#[test]
fn readme_example_hermitian_eigensystem() -> Result<(), ricemath_lindblad::Error> {
    // Given the README example of hermitian_eigensystem, when it runs, then it prints the block after it.
    check(
        "### `hermitian_eigensystem`",
        0,
        "hermitian_eigensystem",
        || -> Result<(), ricemath_lindblad::Error> {
            // BEGIN hermitian_eigensystem
            use ricemath_lindblad::{Complex, hermitian_eigensystem};
            let z = Complex::<f64>::zero();
            let a = [
                Complex::real(2.0),
                Complex::real(1.0),
                Complex::real(1.0),
                Complex::real(2.0),
            ];
            let (mut values, mut vectors, mut work) = ([0.0; 2], [z; 4], [z; 64]);
            hermitian_eigensystem(2, &a, &mut values, &mut vectors, &mut work)?;
            println!("{values:.4?}");
            // END hermitian_eigensystem
            Ok(())
        },
    )
}

#[test]
fn readme_example_von_neumann_entropy() -> Result<(), ricemath_lindblad::Error> {
    // Given the README example of von_neumann_entropy, when it runs, then it prints the block after it.
    check(
        "### `von_neumann_entropy`",
        0,
        "von_neumann_entropy",
        || -> Result<(), ricemath_lindblad::Error> {
            // BEGIN von_neumann_entropy
            use ricemath_lindblad::{Complex, von_neumann_entropy};
            let z = Complex::<f64>::zero();
            let rho = [Complex::real(0.5), z, z, Complex::real(0.5)];
            let mut work = [z; 64];
            let entropy = von_neumann_entropy(2, &rho, &mut work)?;
            println!("{entropy:.4}");
            // END von_neumann_entropy
            Ok(())
        },
    )
}

#[test]
fn readme_example_trace_distance() -> Result<(), ricemath_lindblad::Error> {
    // Given the README example of trace_distance, when it runs, then it prints the block after it.
    check(
        "### `trace_distance`",
        0,
        "trace_distance",
        || -> Result<(), ricemath_lindblad::Error> {
            // BEGIN trace_distance
            use ricemath_lindblad::{Complex, trace_distance};
            let z = Complex::<f64>::zero();
            let rho = [Complex::one(), z, z, z];
            let sigma = [z, z, z, Complex::one()];
            let mut work = [z; 64];
            let distance = trace_distance(2, &rho, &sigma, &mut work)?;
            println!("{distance:.4}");
            // END trace_distance
            Ok(())
        },
    )
}

#[test]
fn readme_example_state_fidelity() -> Result<(), ricemath_lindblad::Error> {
    // Given the README example of state_fidelity, when it runs, then it prints the block after it.
    check(
        "### `state_fidelity`",
        0,
        "state_fidelity",
        || -> Result<(), ricemath_lindblad::Error> {
            // BEGIN state_fidelity
            use ricemath_lindblad::{Complex, state_fidelity};
            let z = Complex::<f64>::zero();
            let rho = [Complex::one(), z, z, z];
            let sigma = [Complex::real(0.5), z, z, Complex::real(0.5)];
            let mut work = [z; 64];
            let fidelity = state_fidelity(2, &rho, &sigma, &mut work)?;
            println!("{fidelity:.4}");
            // END state_fidelity
            Ok(())
        },
    )
}

#[test]
fn readme_example_complex_expm() -> Result<(), ricemath_lindblad::Error> {
    // Given the README example of complex_expm, when it runs, then it prints the block after it.
    check(
        "### `complex_expm`",
        0,
        "complex_expm",
        || -> Result<(), ricemath_lindblad::Error> {
            // BEGIN complex_expm
            use ricemath_lindblad::{Complex, complex_expm};
            let z = Complex::<f64>::zero();
            let a = [z, Complex::one(), z, z];
            let (mut out, mut work) = ([z; 4], [z; 8]);
            complex_expm(2, &a, 2.0, &mut out, &mut work)?;
            println!("{:.4?}", out.iter().map(|c| c.re).collect::<Vec<_>>());
            // END complex_expm
            Ok(())
        },
    )
}

#[test]
fn readme_example_propagator() -> Result<(), ricemath_lindblad::Error> {
    // Given the README example of propagator, when it runs, then it prints the block after it.
    check(
        "### `propagator`",
        0,
        "propagator",
        || -> Result<(), ricemath_lindblad::Error> {
            // BEGIN propagator
            use ricemath_lindblad::{Complex, Model, propagator};
            let z = Complex::<f64>::zero();
            let h = [z; 4];
            let lower = [z, Complex::one(), z, z];
            let rates = [1.0];
            let model = Model::new(2, &h, &lower, &rates)?;
            let (mut out, mut work) = ([z; 16], [z; 48]);
            propagator(&model, 1.0, &mut out, &mut work)?;
            let diagonal: Vec<f64> = (0..4)
                .map(|k| out.get(5 * k).map_or(0.0, |c| c.re))
                .collect();
            println!("{diagonal:.4?}");
            // END propagator
            Ok(())
        },
    )
}

#[test]
fn readme_example_evolve_exact() -> Result<(), ricemath_lindblad::Error> {
    // Given the README example of evolve_exact, when it runs, then it prints the block after it.
    check(
        "### `evolve_exact`",
        0,
        "evolve_exact",
        || -> Result<(), ricemath_lindblad::Error> {
            // BEGIN evolve_exact
            use ricemath_lindblad::{Complex, Model, evolve_exact};
            let z = Complex::<f64>::zero();
            let h = [z; 4];
            let lower = [z, Complex::one(), z, z];
            let rates = [1.0];
            let model = Model::new(2, &h, &lower, &rates)?;
            let excited = [z, z, z, Complex::one()];
            let (mut out, mut work) = ([z; 4], [z; 64]);
            evolve_exact(&model, &excited, 1.0, &mut out, &mut work)?;
            let [_, _, _, ee] = out;
            println!("{:.4}", ee.re);
            // END evolve_exact
            Ok(())
        },
    )
}

#[test]
fn readme_example_evolve_rk4() -> Result<(), ricemath_lindblad::Error> {
    // Given the README example of evolve_rk4, when it runs, then it prints the block after it.
    check(
        "### `evolve_rk4`",
        0,
        "evolve_rk4",
        || -> Result<(), ricemath_lindblad::Error> {
            // BEGIN evolve_rk4
            use ricemath_lindblad::{Complex, Model, evolve_rk4};
            let z = Complex::<f64>::zero();
            let h = [z; 4];
            let lower = [z, Complex::one(), z, z];
            let rates = [1.0];
            let model = Model::new(2, &h, &lower, &rates)?;
            let excited = [z, z, z, Complex::one()];
            let (mut out, mut work) = ([z; 4], [z; 64]);
            evolve_rk4(&model, &excited, 1.0, 100, &mut out, &mut work)?;
            let [_, _, _, ee] = out;
            println!("{:.4}", ee.re);
            // END evolve_rk4
            Ok(())
        },
    )
}

#[test]
fn readme_example_evolve_rk4_driven() -> Result<(), ricemath_lindblad::Error> {
    // Given the README example of evolve_rk4_driven, when it runs, then it prints the block after it.
    check(
        "### `evolve_rk4_driven`",
        0,
        "evolve_rk4_driven",
        || -> Result<(), ricemath_lindblad::Error> {
            // BEGIN evolve_rk4_driven
            use ricemath_lindblad::{Complex, Model, evolve_rk4_driven};
            let z = Complex::<f64>::zero();
            let h = [z; 4];
            let lower = [z, Complex::one(), z, z];
            let rates = [1.0];
            let model = Model::new(2, &h, &lower, &rates)?;
            let excited = [z, z, z, Complex::one()];
            let h1 = [z, Complex::real(0.5), Complex::real(0.5), z];
            let (mut out, mut work) = ([z; 4], [z; 64]);
            evolve_rk4_driven(&model, &h1, 1.0, &excited, 1.0, 200, &mut out, &mut work)?;
            let [_, _, _, ee] = out;
            println!("{:.4}", ee.re);
            // END evolve_rk4_driven
            Ok(())
        },
    )
}

#[test]
fn readme_example_evolve_adaptive() -> Result<(), ricemath_lindblad::Error> {
    // Given the README example of evolve_adaptive, when it runs, then it prints the block after it.
    check(
        "### `evolve_adaptive`",
        0,
        "evolve_adaptive",
        || -> Result<(), ricemath_lindblad::Error> {
            // BEGIN evolve_adaptive
            use ricemath_lindblad::{Complex, Model, evolve_adaptive};
            let z = Complex::<f64>::zero();
            let h = [z; 4];
            let lower = [z, Complex::one(), z, z];
            let rates = [1.0];
            let model = Model::new(2, &h, &lower, &rates)?;
            let excited = [z, z, z, Complex::one()];
            let (mut out, mut work) = ([z; 4], [z; 64]);
            let steps = evolve_adaptive(&model, &excited, 1.0, 1e-8, &mut out, &mut work)?;
            let [_, _, _, ee] = out;
            println!("{:.4} after {steps} steps", ee.re);
            // END evolve_adaptive
            Ok(())
        },
    )
}

#[test]
fn readme_example_steady_state() -> Result<(), ricemath_lindblad::Error> {
    // Given the README example of steady_state, when it runs, then it prints the block after it.
    check(
        "### `steady_state`",
        0,
        "steady_state",
        || -> Result<(), ricemath_lindblad::Error> {
            // BEGIN steady_state
            use ricemath_lindblad::{Complex, Model, steady_state};
            let z = Complex::<f64>::zero();
            let h = [z; 4];
            let lower = [z, Complex::one(), z, z];
            let rates = [1.0];
            let model = Model::new(2, &h, &lower, &rates)?;
            let (mut out, mut work) = ([z; 4], [z; 64]);
            steady_state(&model, &mut out, &mut work)?;
            let [ground, _, _, excited] = out;
            println!("{:.4} {:.4}", ground.re, excited.re);
            // END steady_state
            Ok(())
        },
    )
}

#[test]
fn readme_example_two_time_correlation() -> Result<(), ricemath_lindblad::Error> {
    // Given the README example of two_time_correlation, when it runs, then it prints the block after it.
    check(
        "### `two_time_correlation`",
        0,
        "two_time_correlation",
        || -> Result<(), ricemath_lindblad::Error> {
            // BEGIN two_time_correlation
            use ricemath_lindblad::{Complex, Model, two_time_correlation};
            let z = Complex::<f64>::zero();
            let h = [z; 4];
            let lower = [z, Complex::one(), z, z];
            let rates = [1.0];
            let model = Model::new(2, &h, &lower, &rates)?;
            let excited = [z, z, z, Complex::one()];
            let raise = [z, z, Complex::one(), z];
            let mut work = [z; 72];
            let value = two_time_correlation(&model, &raise, &lower, &excited, 1.0, &mut work)?;
            println!("{:.4}", value.re);
            // END two_time_correlation
            Ok(())
        },
    )
}

#[test]
fn readme_example_correlation_series() -> Result<(), ricemath_lindblad::Error> {
    // Given the README example of correlation_series, when it runs, then it prints the block after it.
    check(
        "### `correlation_series`",
        0,
        "correlation_series",
        || -> Result<(), ricemath_lindblad::Error> {
            // BEGIN correlation_series
            use ricemath_lindblad::{Complex, Model, correlation_series};
            let z = Complex::<f64>::zero();
            let h = [z; 4];
            let lower = [z, Complex::one(), z, z];
            let rates = [1.0];
            let model = Model::new(2, &h, &lower, &rates)?;
            let excited = [z, z, z, Complex::one()];
            let raise = [z, z, Complex::one(), z];
            let (mut out, mut work) = ([z; 3], [z; 72]);
            correlation_series(&model, &raise, &lower, &excited, 0.5, &mut out, &mut work)?;
            println!("{:.4?}", out.iter().map(|c| c.re).collect::<Vec<_>>());
            // END correlation_series
            Ok(())
        },
    )
}

#[test]
fn readme_example_qubit_relaxation() -> Result<(), ricemath_lindblad::Error> {
    // Given the README example of qubit_relaxation, when it runs, then it prints the block after it.
    check(
        "### `qubit_relaxation`",
        0,
        "qubit_relaxation",
        || -> Result<(), ricemath_lindblad::Error> {
            // BEGIN qubit_relaxation
            use ricemath_lindblad::{Complex, qubit_relaxation};
            let z = Complex::<f64>::zero();
            let excited = [z, z, z, Complex::one()];
            let mut out = [z; 4];
            qubit_relaxation(1.0, 0.0, 0.0, &excited, 1.0, &mut out)?;
            let [_, _, _, ee] = out;
            println!("{:.4}", ee.re);
            // END qubit_relaxation
            Ok(())
        },
    )
}

#[test]
fn readme_example_qubit_thermal_relaxation() -> Result<(), ricemath_lindblad::Error> {
    // Given the README example of qubit_thermal_relaxation, when it runs, then it prints the block after it.
    check(
        "### `qubit_thermal_relaxation`",
        0,
        "qubit_thermal_relaxation",
        || -> Result<(), ricemath_lindblad::Error> {
            // BEGIN qubit_thermal_relaxation
            use ricemath_lindblad::{Complex, qubit_thermal_relaxation};
            let z = Complex::<f64>::zero();
            let excited = [z, z, z, Complex::one()];
            let mut out = [z; 4];
            qubit_thermal_relaxation(1.0, 0.5, 0.0, 0.0, &excited, 1.0, &mut out)?;
            let [_, _, _, ee] = out;
            println!("{:.4}", ee.re);
            // END qubit_thermal_relaxation
            Ok(())
        },
    )
}

#[test]
fn readme_example_driven_qubit_steady_state() -> Result<(), ricemath_lindblad::Error> {
    // Given the README example of driven_qubit_steady_state, when it runs, then it prints the block after it.
    check(
        "### `driven_qubit_steady_state`",
        0,
        "driven_qubit_steady_state",
        || -> Result<(), ricemath_lindblad::Error> {
            // BEGIN driven_qubit_steady_state
            use ricemath_lindblad::{Complex, driven_qubit_steady_state};
            let mut out = [Complex::<f64>::zero(); 4];
            driven_qubit_steady_state(1.0, 0.0, 1.0, 0.0, &mut out)?;
            let [_, _, _, ee] = out;
            println!("{:.4}", ee.re);
            // END driven_qubit_steady_state
            Ok(())
        },
    )
}

#[test]
fn readme_example_bloch_vector() -> Result<(), ricemath_lindblad::Error> {
    // Given the README example of bloch_vector, when it runs, then it prints the block after it.
    check(
        "### `bloch_vector`",
        0,
        "bloch_vector",
        || -> Result<(), ricemath_lindblad::Error> {
            // BEGIN bloch_vector
            use ricemath_lindblad::{Complex, bloch_vector};
            let z = Complex::<f64>::zero();
            let excited = [z, z, z, Complex::one()];
            let mut out = [0.0; 3];
            bloch_vector(&excited, &mut out)?;
            println!("{out:.4?}");
            // END bloch_vector
            Ok(())
        },
    )
}

#[test]
fn readme_example_bloch_state() -> Result<(), ricemath_lindblad::Error> {
    // Given the README example of bloch_state, when it runs, then it prints the block after it.
    check(
        "### `bloch_state`",
        0,
        "bloch_state",
        || -> Result<(), ricemath_lindblad::Error> {
            // BEGIN bloch_state
            use ricemath_lindblad::{Complex, bloch_state};
            let mut out = [Complex::<f64>::zero(); 4];
            bloch_state(0.0, 0.0, 1.0, &mut out)?;
            println!("{:.4?}", out.iter().map(|c| c.re).collect::<Vec<_>>());
            // END bloch_state
            Ok(())
        },
    )
}

#[test]
fn readme_example_normalize_ket() -> Result<(), ricemath_lindblad::Error> {
    // Given the README example of normalize_ket, when it runs, then it prints the block after it.
    check(
        "### `normalize_ket`",
        0,
        "normalize_ket",
        || -> Result<(), ricemath_lindblad::Error> {
            // BEGIN normalize_ket
            use ricemath_lindblad::{Complex, normalize_ket};
            let psi = [Complex::real(3.0), Complex::real(4.0)];
            let mut out = [Complex::<f64>::zero(); 2];
            let norm = normalize_ket(2, &psi, &mut out)?;
            println!(
                "{norm:.4} {:.4?}",
                out.iter().map(|c| c.re).collect::<Vec<_>>()
            );
            // END normalize_ket
            Ok(())
        },
    )
}

#[test]
fn readme_example_jump_probabilities() -> Result<(), ricemath_lindblad::Error> {
    // Given the README example of jump_probabilities, when it runs, then it prints the block after it.
    check(
        "### `jump_probabilities`",
        0,
        "jump_probabilities",
        || -> Result<(), ricemath_lindblad::Error> {
            // BEGIN jump_probabilities
            use ricemath_lindblad::{Complex, Model, jump_probabilities};
            let z = Complex::<f64>::zero();
            let h = [z; 4];
            let lower = [z, Complex::one(), z, z];
            let rates = [1.0];
            let model = Model::new(2, &h, &lower, &rates)?;
            let psi = [z, Complex::one()];
            let mut out = [0.0; 1];
            let total = jump_probabilities(&model, &psi, &mut out)?;
            println!("{total:.4} {out:.4?}");
            // END jump_probabilities
            Ok(())
        },
    )
}

#[test]
fn readme_example_apply_jump() -> Result<(), ricemath_lindblad::Error> {
    // Given the README example of apply_jump, when it runs, then it prints the block after it.
    check(
        "### `apply_jump`",
        0,
        "apply_jump",
        || -> Result<(), ricemath_lindblad::Error> {
            // BEGIN apply_jump
            use ricemath_lindblad::{Complex, Model, apply_jump};
            let z = Complex::<f64>::zero();
            let h = [z; 4];
            let lower = [z, Complex::one(), z, z];
            let rates = [1.0];
            let model = Model::new(2, &h, &lower, &rates)?;
            let psi = [z, Complex::one()];
            let mut out = [z; 2];
            apply_jump(&model, 0, &psi, &mut out)?;
            println!("{:.4?}", out.iter().map(|c| c.re).collect::<Vec<_>>());
            // END apply_jump
            Ok(())
        },
    )
}

#[test]
fn readme_example_no_jump_evolve() -> Result<(), ricemath_lindblad::Error> {
    // Given the README example of no_jump_evolve, when it runs, then it prints the block after it.
    check(
        "### `no_jump_evolve`",
        0,
        "no_jump_evolve",
        || -> Result<(), ricemath_lindblad::Error> {
            // BEGIN no_jump_evolve
            use ricemath_lindblad::{Complex, Model, no_jump_evolve};
            let z = Complex::<f64>::zero();
            let h = [z; 4];
            let lower = [z, Complex::one(), z, z];
            let rates = [1.0];
            let model = Model::new(2, &h, &lower, &rates)?;
            let psi = [z, Complex::one()];
            let (mut out, mut work) = ([z; 2], [z; 64]);
            let survival = no_jump_evolve(&model, &psi, 1.0, &mut out, &mut work)?;
            println!("{survival:.4}");
            // END no_jump_evolve
            Ok(())
        },
    )
}

#[test]
fn readme_example_jump_trajectory() -> Result<(), ricemath_lindblad::Error> {
    // Given the README example of jump_trajectory, when it runs, then it prints the block after it.
    check(
        "### `jump_trajectory`",
        0,
        "jump_trajectory",
        || -> Result<(), ricemath_lindblad::Error> {
            // BEGIN jump_trajectory
            use ricemath_lindblad::{Complex, Model, jump_trajectory};
            let z = Complex::<f64>::zero();
            let h = [z; 4];
            let lower = [z, Complex::one(), z, z];
            let rates = [1.0];
            let model = Model::new(2, &h, &lower, &rates)?;
            let psi = [z, Complex::one()];
            let uniforms = [0.3, 0.6, 0.9, 0.2];
            let (mut out, mut work) = ([z; 2], [z; 64]);
            let jumps = jump_trajectory(&model, &psi, 3.0, &uniforms, &mut out, &mut work)?;
            let chances: Vec<f64> = out.iter().map(|c| c.norm_sqr()).collect();
            println!("{jumps} jumps, final chances {chances:.4?}");
            // END jump_trajectory
            Ok(())
        },
    )
}

// GENERATED EXAMPLES END
