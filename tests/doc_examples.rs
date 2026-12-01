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
            assert_eq!(readme.matches(&format!("| `{name}` | ")).count(), 1);
        }
    }
}

#[test]
fn readme_quick_start_block_1() -> Result<(), ricemath_lindblad::Error> {
    use ricemath_lindblad::{Complex, Model, evolve_exact};
    let z = Complex::<f64>::zero();
    let h = [z; 4];
    let lower = [z, Complex::one(), z, z];
    let model = Model::new(2, &h, &lower, &[1.0])?;
    let rho0 = [z, z, z, Complex::one()];
    let (mut rho, mut work) = ([z; 4], [z; 64]);
    evolve_exact(&model, &rho0, 1.0, &mut rho, &mut work)?;
    assert!(
        rho.get(3)
            .is_some_and(|ee| (ee.re - (-1.0_f64).exp()).abs() < 1e-12)
    );
    Ok::<(), ricemath_lindblad::Error>(())
}

#[test]
fn readme_rust_blocks_match_executable_tests() {
    // Given README code, when examples change, then the executable copy must change with it.
    let readme = include_str!("../README.md");
    let blocks: Vec<_> = readme.split("```rust\n").skip(1).collect();
    assert_eq!(blocks.len(), 1);
    let source = include_str!("doc_examples.rs");
    let body = source
        .split("fn readme_quick_start_block_1()")
        .nth(1)
        .and_then(|text| text.split_once("{\n"))
        .and_then(|(_, text)| text.split_once("\n}"))
        .map(|(text, _)| text);
    let block = blocks.first().and_then(|text| text.split("```").next());
    assert!(body.is_some() && block.is_some());
    let tokens = |text: &str| {
        text.chars()
            .filter(|c| !c.is_whitespace())
            .collect::<String>()
    };
    assert_eq!(tokens(body.unwrap_or("")), tokens(block.unwrap_or("")));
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
            "## What you can compute",
            "## Install and evolve a decaying qubit",
            "## Find a function by quantity",
            "## Handle errors and prepare inputs",
            "## Assess accuracy and validation",
            "## Check citations and licence",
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
    let source = include_str!("doc_examples.rs");
    let tokens = |text: &str| {
        text.chars()
            .filter(|c| !c.is_whitespace())
            .collect::<String>()
    };
    for (name, page) in [
        (
            "build_lindblad_generator",
            include_str!("../docs/guide/build-lindblad-generator.md"),
        ),
        (
            "build_oscillator_states",
            include_str!("../docs/guide/build-oscillator-states.md"),
        ),
        (
            "compute_expectation_values",
            include_str!("../docs/guide/compute-expectation-values.md"),
        ),
        (
            "compute_matrix_exponential",
            include_str!("../docs/guide/compute-matrix-exponential.md"),
        ),
        (
            "evolve_density_matrix",
            include_str!("../docs/guide/evolve-density-matrix.md"),
        ),
        (
            "solve_lindblad_steady_state",
            include_str!("../docs/guide/solve-lindblad-steady-state.md"),
        ),
    ] {
        let blocks: Vec<_> = page.split("```rust\n").skip(1).collect();
        assert_eq!(blocks.len(), 1, "{name}");
        let body = source
            .split_once(&format!("fn guide_{name}_block_1()"))
            .and_then(|(_, text)| text.split_once("{\n"))
            .and_then(|(_, text)| text.split_once("\n}"))
            .map(|(text, _)| text);
        let block = blocks.first().and_then(|text| text.split("```").next());
        assert!(body.is_some() && block.is_some(), "{name}");
        assert_eq!(
            tokens(body.unwrap_or("")),
            tokens(block.unwrap_or("")),
            "{name}"
        );
    }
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
    let [gg, _, _, ee] = drho;
    let [.., s_last] = s;
    let [.., h_ee] = heff;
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
    let [p0, ..] = rho;
    let [c0, c1, ..] = ket;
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
    let h = [z; 4];
    let lower = [z, Complex::one(), z, z];
    let rates = [1.0];
    let model = Model::new(2, &h, &lower, &rates)?;
    let rho0 = [z, z, z, Complex::one()];
    let (mut exact, mut fixed, mut adaptive) = ([z; 4], [z; 4], [z; 4]);
    evolve_exact(&model, &rho0, 1.0, &mut exact, &mut [z; 64])?;
    evolve_rk4(&model, &rho0, 1.0, 64, &mut fixed, &mut [z; 20])?;
    let accepted = evolve_adaptive(&model, &rho0, 1.0, 1e-10, &mut adaptive, &mut [z; 48])?;
    let ([.., e], [.., f], [.., g]) = (exact, fixed, adaptive);
    let (a, b, c) = (e.re, f.re, g.re);
    writeln!(std::io::stdout(), "exact {a}, RK4 {b}, RK45 {c}")?;
    writeln!(std::io::stdout(), "accepted steps: {accepted}")?;
    let expected = (-1.0_f64).exp();
    assert!((e.re - expected).abs() < 1e-12);
    assert!((f.re - expected).abs() < 1e-8 && (g.re - expected).abs() < 1e-8);
    Ok::<(), Box<dyn core::error::Error>>(())
}

#[test]
fn guide_solve_lindblad_steady_state_block_1() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_lindblad::{Complex, Model, steady_state};
    use std::io::Write;
    let z = Complex::<f64>::zero();
    let half = Complex::real(0.5);
    let h = [z, half, half, z];
    let lower = [z, Complex::one(), z, z];
    let rates = [1.0];
    let model = Model::new(2, &h, &lower, &rates)?;
    let (mut rho, mut work) = ([z; 4], [z; 20]);
    steady_state(&model, &mut rho, &mut work)?;
    let [ground, .., excited] = rho;
    let (pg, pe) = (ground.re, excited.re);
    writeln!(std::io::stdout(), "rho_gg = {pg}, rho_ee = {pe}")?;
    assert!((excited.re - 1.0 / 3.0).abs() < 1e-14);
    assert!((ground.re + excited.re - 1.0).abs() < 1e-14);
    Ok::<(), Box<dyn core::error::Error>>(())
}
