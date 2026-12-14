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
    assert_block_matches(include_str!("../README.md"), "readme_quick_start");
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
            "## Example",
            "## What you can calculate",
            "## Functions",
            "## Errors and inputs",
            "## Number types",
            "## Accuracy and validation",
            "## Other languages",
            "## Citations and licence",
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

// BEGIN README EXAMPLES (made by a generator from the README blocks)
fn example_00() -> Result<String, Box<dyn core::error::Error>> {
    use std::fmt::Write as _;
    let mut printed = String::new();
    use ricemath_lindblad::{Complex, Model, evolve_exact};
    let z = Complex::<f64>::zero();
    let (h, lower) = ([z; 4], [z, Complex::one(), z, z]);
    let model = Model::new(2, &h, &lower, &[1.0])?;
    let rho0 = [z, z, z, Complex::one()];
    let mut rho = [z; 4];
    let mut work = [z; 512];
    evolve_exact(&model, &rho0, 1.0, &mut rho, &mut work)?;
    writeln!(
        printed,
        "excited population: {:.6}",
        rho.iter().map(|c| c.re).last().unwrap_or(0.0)
    )?;
    Ok(printed)
}

fn example_01() -> Result<String, Box<dyn core::error::Error>> {
    use std::fmt::Write as _;
    let mut printed = String::new();
    use ricemath_lindblad::Model;
    let result = Model::<f64>::new(0, &[], &[], &[]);
    if let Err(error) = result {
        writeln!(printed, "error: {error}")?;
    }
    Ok(printed)
}

fn example_02() -> Result<String, Box<dyn core::error::Error>> {
    use std::fmt::Write as _;
    let mut printed = String::new();
    use ricemath_lindblad::{Complex, Model};
    let z = Complex::<f64>::zero();
    let (h, lower) = ([z; 4], [z, Complex::one(), z, z]);
    let model = Model::new(2, &h, &lower, &[1.0])?;
    writeln!(printed, "{} {}", model.dim(), model.jump_count())?;
    Ok(printed)
}

fn example_03() -> Result<String, Box<dyn core::error::Error>> {
    use std::fmt::Write as _;
    let mut printed = String::new();
    use ricemath_lindblad::{Complex, Model};
    let z = Complex::<f64>::zero();
    let (h, lower) = ([z; 4], [z, Complex::one(), z, z]);
    let model = Model::new(2, &h, &lower, &[1.0])?;
    writeln!(printed, "{}", model.dim())?;
    Ok(printed)
}

fn example_04() -> Result<String, Box<dyn core::error::Error>> {
    use std::fmt::Write as _;
    let mut printed = String::new();
    use ricemath_lindblad::{Complex, Model};
    let z = Complex::<f64>::zero();
    let (h, lower) = ([z; 4], [z, Complex::one(), z, z]);
    let model = Model::new(2, &h, &lower, &[1.0])?;
    writeln!(printed, "{}", model.jump_count())?;
    Ok(printed)
}

fn example_05() -> Result<String, Box<dyn core::error::Error>> {
    use std::fmt::Write as _;
    let mut printed = String::new();
    use ricemath_lindblad::{Complex, Model};
    let z = Complex::<f64>::zero();
    let (h, lower) = ([z; 4], [z, Complex::one(), z, z]);
    let model = Model::new(2, &h, &lower, &[1.0])?;
    writeln!(printed, "{}", model.hamiltonian().len())?;
    Ok(printed)
}

fn example_06() -> Result<String, Box<dyn core::error::Error>> {
    use std::fmt::Write as _;
    let mut printed = String::new();
    use ricemath_lindblad::{Complex, Model};
    let z = Complex::<f64>::zero();
    let (h, lower) = ([z; 4], [z, Complex::one(), z, z]);
    let model = Model::new(2, &h, &lower, &[1.0])?;
    writeln!(
        printed,
        "{:.4?}",
        model.jump(0).iter().map(|c| c.re).collect::<Vec<_>>()
    )?;
    Ok(printed)
}

fn example_07() -> Result<String, Box<dyn core::error::Error>> {
    use std::fmt::Write as _;
    let mut printed = String::new();
    use ricemath_lindblad::{Complex, Model};
    let z = Complex::<f64>::zero();
    let (h, lower) = ([z; 4], [z, Complex::one(), z, z]);
    let model = Model::new(2, &h, &lower, &[1.0])?;
    writeln!(printed, "{}", model.rate(0))?;
    Ok(printed)
}

fn example_08() -> Result<String, Box<dyn core::error::Error>> {
    use std::fmt::Write as _;
    let mut printed = String::new();
    use ricemath_lindblad::{Complex, Model, lindblad_rhs};
    let z = Complex::<f64>::zero();
    let (h, lower) = ([z; 4], [z, Complex::one(), z, z]);
    let model = Model::new(2, &h, &lower, &[1.0])?;
    let rho0 = [z, z, z, Complex::one()];
    let mut out = [z; 4];
    let mut work = [z; 512];
    lindblad_rhs(&model, &rho0, &mut out, &mut work)?;
    writeln!(
        printed,
        "{:.4?}",
        out.iter().map(|c| c.re).collect::<Vec<_>>()
    )?;
    Ok(printed)
}

fn example_09() -> Result<String, Box<dyn core::error::Error>> {
    use std::fmt::Write as _;
    let mut printed = String::new();
    use ricemath_lindblad::{Complex, Model, liouvillian};
    let z = Complex::<f64>::zero();
    let (h, lower) = ([z; 4], [z, Complex::one(), z, z]);
    let model = Model::new(2, &h, &lower, &[1.0])?;
    let mut out = [z; 16];
    let mut work = [z; 512];
    liouvillian(&model, &mut out, &mut work)?;
    writeln!(
        printed,
        "{:.4?}",
        out.iter().take(4).map(|c| c.re).collect::<Vec<_>>()
    )?;
    Ok(printed)
}

fn example_10() -> Result<String, Box<dyn core::error::Error>> {
    use std::fmt::Write as _;
    let mut printed = String::new();
    use ricemath_lindblad::{Complex, Model, effective_hamiltonian};
    let z = Complex::<f64>::zero();
    let (h, lower) = ([z; 4], [z, Complex::one(), z, z]);
    let model = Model::new(2, &h, &lower, &[1.0])?;
    let mut out = [z; 4];
    effective_hamiltonian(&model, &mut out)?;
    writeln!(
        printed,
        "{:.4?}",
        out.iter().map(|c| c.im).collect::<Vec<_>>()
    )?;
    Ok(printed)
}

fn example_11() -> Result<String, Box<dyn core::error::Error>> {
    use std::fmt::Write as _;
    let mut printed = String::new();
    use ricemath_lindblad::{Complex, destroy};
    let z = Complex::<f64>::zero();
    let mut out = [z; 9];
    destroy(3, &mut out)?;
    writeln!(
        printed,
        "{:.4?}",
        out.iter().map(|c| c.re).collect::<Vec<_>>()
    )?;
    Ok(printed)
}

fn example_12() -> Result<String, Box<dyn core::error::Error>> {
    use std::fmt::Write as _;
    let mut printed = String::new();
    use ricemath_lindblad::{Complex, create};
    let z = Complex::<f64>::zero();
    let mut out = [z; 9];
    create(3, &mut out)?;
    writeln!(
        printed,
        "{:.4?}",
        out.iter().map(|c| c.re).collect::<Vec<_>>()
    )?;
    Ok(printed)
}

fn example_13() -> Result<String, Box<dyn core::error::Error>> {
    use std::fmt::Write as _;
    let mut printed = String::new();
    use ricemath_lindblad::{Complex, number_operator};
    let z = Complex::<f64>::zero();
    let mut out = [z; 9];
    number_operator(3, &mut out)?;
    writeln!(
        printed,
        "{:.4?}",
        out.iter().map(|c| c.re).collect::<Vec<_>>()
    )?;
    Ok(printed)
}

fn example_14() -> Result<String, Box<dyn core::error::Error>> {
    use std::fmt::Write as _;
    let mut printed = String::new();
    use ricemath_lindblad::{Complex, thermal_state};
    let z = Complex::<f64>::zero();
    let mut out = [z; 9];
    thermal_state(3, 0.5, &mut out)?;
    writeln!(
        printed,
        "{:.4?}",
        out.iter().step_by(4).map(|c| c.re).collect::<Vec<_>>()
    )?;
    Ok(printed)
}

fn example_15() -> Result<String, Box<dyn core::error::Error>> {
    use std::fmt::Write as _;
    let mut printed = String::new();
    use ricemath_lindblad::{Complex, coherent_ket};
    let z = Complex::<f64>::zero();
    let mut out = [z; 3];
    coherent_ket(3, Complex { re: 0.5, im: 0.0 }, &mut out)?;
    writeln!(
        printed,
        "{:.4?}",
        out.iter().map(|c| c.re).collect::<Vec<_>>()
    )?;
    Ok(printed)
}

fn example_16() -> Result<String, Box<dyn core::error::Error>> {
    use std::fmt::Write as _;
    let mut printed = String::new();
    use ricemath_lindblad::{Complex, spin_z};
    let z = Complex::<f64>::zero();
    let mut out = [z; 9];
    spin_z(3, &mut out)?;
    writeln!(
        printed,
        "{:.4?}",
        out.iter().step_by(4).map(|c| c.re).collect::<Vec<_>>()
    )?;
    Ok(printed)
}

fn example_17() -> Result<String, Box<dyn core::error::Error>> {
    use std::fmt::Write as _;
    let mut printed = String::new();
    use ricemath_lindblad::{Complex, spin_raise};
    let z = Complex::<f64>::zero();
    let mut out = [z; 9];
    spin_raise(3, &mut out)?;
    writeln!(
        printed,
        "{:.4?}",
        out.iter().map(|c| c.re).collect::<Vec<_>>()
    )?;
    Ok(printed)
}

fn example_18() -> Result<String, Box<dyn core::error::Error>> {
    use std::fmt::Write as _;
    let mut printed = String::new();
    use ricemath_lindblad::{Complex, spin_lower};
    let z = Complex::<f64>::zero();
    let mut out = [z; 9];
    spin_lower(3, &mut out)?;
    writeln!(
        printed,
        "{:.4?}",
        out.iter().map(|c| c.re).collect::<Vec<_>>()
    )?;
    Ok(printed)
}

fn example_19() -> Result<String, Box<dyn core::error::Error>> {
    use std::fmt::Write as _;
    let mut printed = String::new();
    use ricemath_lindblad::{Complex, spin_x};
    let z = Complex::<f64>::zero();
    let mut out = [z; 9];
    spin_x(3, &mut out)?;
    writeln!(
        printed,
        "{:.4?}",
        out.iter().map(|c| c.re).collect::<Vec<_>>()
    )?;
    Ok(printed)
}

fn example_20() -> Result<String, Box<dyn core::error::Error>> {
    use std::fmt::Write as _;
    let mut printed = String::new();
    use ricemath_lindblad::{Complex, spin_y};
    let z = Complex::<f64>::zero();
    let mut out = [z; 9];
    spin_y(3, &mut out)?;
    writeln!(
        printed,
        "{:.4?}",
        out.iter().map(|c| c.im).collect::<Vec<_>>()
    )?;
    Ok(printed)
}

fn example_21() -> Result<String, Box<dyn core::error::Error>> {
    use std::fmt::Write as _;
    let mut printed = String::new();
    use ricemath_lindblad::{Complex, expectation, number_operator};
    let z = Complex::<f64>::zero();
    let mut n = [z; 4];
    number_operator(2, &mut n)?;
    let rho = [z, z, z, Complex::one()];
    let value = expectation(2, &n, &rho)?;
    writeln!(printed, "{:.4} {:.4}", value.re, value.im)?;
    Ok(printed)
}

fn example_22() -> Result<String, Box<dyn core::error::Error>> {
    use std::fmt::Write as _;
    let mut printed = String::new();
    use ricemath_lindblad::{Complex, trace_of};
    let z = Complex::<f64>::zero();
    let rho = [Complex::real(0.25), z, z, Complex::real(0.75)];
    writeln!(printed, "{:.4}", trace_of(2, &rho)?.re)?;
    Ok(printed)
}

fn example_23() -> Result<String, Box<dyn core::error::Error>> {
    use std::fmt::Write as _;
    let mut printed = String::new();
    use ricemath_lindblad::{Complex, hermiticity_defect};
    let z = Complex::<f64>::zero();
    let a = [z, Complex::one(), z, z];
    writeln!(printed, "{:.4}", hermiticity_defect(2, &a)?)?;
    Ok(printed)
}

fn example_24() -> Result<String, Box<dyn core::error::Error>> {
    use std::fmt::Write as _;
    let mut printed = String::new();
    use ricemath_lindblad::{Complex, purity_of};
    let z = Complex::<f64>::zero();
    let half = Complex::real(0.5);
    let rho = [half, z, z, half];
    writeln!(printed, "{:.4}", purity_of(2, &rho)?)?;
    Ok(printed)
}

fn example_25() -> Result<String, Box<dyn core::error::Error>> {
    use std::fmt::Write as _;
    let mut printed = String::new();
    use ricemath_lindblad::{Complex, hermitian_eigenvalues, spin_x};
    let z = Complex::<f64>::zero();
    let mut a = [z; 4];
    spin_x(2, &mut a)?;
    let (mut values, mut work) = ([0.0_f64; 2], [z; 64]);
    hermitian_eigenvalues(2, &a, &mut values, &mut work)?;
    writeln!(printed, "{:.4?}", values)?;
    Ok(printed)
}

fn example_26() -> Result<String, Box<dyn core::error::Error>> {
    use std::fmt::Write as _;
    let mut printed = String::new();
    use ricemath_lindblad::{Complex, hermitian_eigensystem, spin_x};
    let z = Complex::<f64>::zero();
    let mut a = [z; 4];
    spin_x(2, &mut a)?;
    let (mut values, mut vectors, mut work) = ([0.0_f64; 2], [z; 4], [z; 64]);
    hermitian_eigensystem(2, &a, &mut values, &mut vectors, &mut work)?;
    writeln!(printed, "{:.4?}", values)?;
    Ok(printed)
}

fn example_27() -> Result<String, Box<dyn core::error::Error>> {
    use std::fmt::Write as _;
    let mut printed = String::new();
    use ricemath_lindblad::{Complex, von_neumann_entropy};
    let z = Complex::<f64>::zero();
    let half = Complex::real(0.5);
    let rho = [half, z, z, half];
    let mut work = [z; 64];
    writeln!(printed, "{:.4}", von_neumann_entropy(2, &rho, &mut work)?)?;
    Ok(printed)
}

fn example_28() -> Result<String, Box<dyn core::error::Error>> {
    use std::fmt::Write as _;
    let mut printed = String::new();
    use ricemath_lindblad::{Complex, trace_distance};
    let z = Complex::<f64>::zero();
    let half = Complex::real(0.5);
    let (rho, sigma) = ([Complex::one(), z, z, z], [half, z, z, half]);
    let mut work = [z; 64];
    writeln!(
        printed,
        "{:.4}",
        trace_distance(2, &rho, &sigma, &mut work)?
    )?;
    Ok(printed)
}

fn example_29() -> Result<String, Box<dyn core::error::Error>> {
    use std::fmt::Write as _;
    let mut printed = String::new();
    use ricemath_lindblad::{Complex, state_fidelity};
    let z = Complex::<f64>::zero();
    let half = Complex::real(0.5);
    let (rho, sigma) = ([Complex::one(), z, z, z], [half, z, z, half]);
    let mut work = [z; 64];
    writeln!(
        printed,
        "{:.4}",
        state_fidelity(2, &rho, &sigma, &mut work)?
    )?;
    Ok(printed)
}

fn example_30() -> Result<String, Box<dyn core::error::Error>> {
    use std::fmt::Write as _;
    let mut printed = String::new();
    use ricemath_lindblad::{Complex, complex_expm};
    let z = Complex::<f64>::zero();
    let a = [z, z, z, Complex::real(-1.0)];
    let mut out = [z; 4];
    let mut work = [z; 512];
    complex_expm(2, &a, 1.0, &mut out, &mut work)?;
    writeln!(
        printed,
        "{:.4?}",
        out.iter().step_by(3).map(|c| c.re).collect::<Vec<_>>()
    )?;
    Ok(printed)
}

fn example_31() -> Result<String, Box<dyn core::error::Error>> {
    use std::fmt::Write as _;
    let mut printed = String::new();
    use ricemath_lindblad::{Complex, Model, propagator};
    let z = Complex::<f64>::zero();
    let (h, lower) = ([z; 4], [z, Complex::one(), z, z]);
    let model = Model::new(2, &h, &lower, &[1.0])?;
    let mut out = [z; 16];
    let mut work = [z; 512];
    propagator(&model, 1.0, &mut out, &mut work)?;
    writeln!(
        printed,
        "{:.4?}",
        out.iter().step_by(5).map(|c| c.re).collect::<Vec<_>>()
    )?;
    Ok(printed)
}

fn example_32() -> Result<String, Box<dyn core::error::Error>> {
    use std::fmt::Write as _;
    let mut printed = String::new();
    use ricemath_lindblad::{Complex, Model, evolve_exact};
    let z = Complex::<f64>::zero();
    let (h, lower) = ([z; 4], [z, Complex::one(), z, z]);
    let model = Model::new(2, &h, &lower, &[1.0])?;
    let rho0 = [z, z, z, Complex::one()];
    let mut out = [z; 4];
    let mut work = [z; 512];
    evolve_exact(&model, &rho0, 1.0, &mut out, &mut work)?;
    writeln!(
        printed,
        "{:.4?}",
        out.iter().map(|c| c.re).collect::<Vec<_>>()
    )?;
    Ok(printed)
}

fn example_33() -> Result<String, Box<dyn core::error::Error>> {
    use std::fmt::Write as _;
    let mut printed = String::new();
    use ricemath_lindblad::{Complex, Model, evolve_rk4};
    let z = Complex::<f64>::zero();
    let (h, lower) = ([z; 4], [z, Complex::one(), z, z]);
    let model = Model::new(2, &h, &lower, &[1.0])?;
    let rho0 = [z, z, z, Complex::one()];
    let mut out = [z; 4];
    let mut work = [z; 512];
    evolve_rk4(&model, &rho0, 1.0, 100, &mut out, &mut work)?;
    writeln!(
        printed,
        "{:.4?}",
        out.iter().map(|c| c.re).collect::<Vec<_>>()
    )?;
    Ok(printed)
}

fn example_34() -> Result<String, Box<dyn core::error::Error>> {
    use std::fmt::Write as _;
    let mut printed = String::new();
    use ricemath_lindblad::{Complex, Model, evolve_rk4_driven};
    let z = Complex::<f64>::zero();
    let (h, lower) = ([z; 4], [z, Complex::one(), z, z]);
    let model = Model::new(2, &h, &lower, &[1.0])?;
    let rho0 = [z, z, z, Complex::one()];
    let h1 = [z, Complex::one(), Complex::one(), z];
    let mut out = [z; 4];
    let mut work = [z; 512];
    evolve_rk4_driven(&model, &h1, 1.0, &rho0, 1.0, 100, &mut out, &mut work)?;
    writeln!(
        printed,
        "{:.4?}",
        out.iter().step_by(3).map(|c| c.re).collect::<Vec<_>>()
    )?;
    Ok(printed)
}

fn example_35() -> Result<String, Box<dyn core::error::Error>> {
    use std::fmt::Write as _;
    let mut printed = String::new();
    use ricemath_lindblad::{Complex, Model, evolve_adaptive};
    let z = Complex::<f64>::zero();
    let (h, lower) = ([z; 4], [z, Complex::one(), z, z]);
    let model = Model::new(2, &h, &lower, &[1.0])?;
    let rho0 = [z, z, z, Complex::one()];
    let mut out = [z; 4];
    let mut work = [z; 512];
    let steps = evolve_adaptive(&model, &rho0, 1.0, 1e-8, &mut out, &mut work)?;
    writeln!(printed, "{} steps", steps)?;
    writeln!(
        printed,
        "{:.4?}",
        out.iter().map(|c| c.re).collect::<Vec<_>>()
    )?;
    Ok(printed)
}

fn example_36() -> Result<String, Box<dyn core::error::Error>> {
    use std::fmt::Write as _;
    let mut printed = String::new();
    use ricemath_lindblad::{Complex, Model, steady_state};
    let z = Complex::<f64>::zero();
    let (h, lower) = ([z; 4], [z, Complex::one(), z, z]);
    let model = Model::new(2, &h, &lower, &[1.0])?;
    let mut out = [z; 4];
    let mut work = [z; 512];
    steady_state(&model, &mut out, &mut work)?;
    writeln!(
        printed,
        "{:.4?}",
        out.iter().map(|c| c.re).collect::<Vec<_>>()
    )?;
    Ok(printed)
}

fn example_37() -> Result<String, Box<dyn core::error::Error>> {
    use std::fmt::Write as _;
    let mut printed = String::new();
    use ricemath_lindblad::{Complex, Model, two_time_correlation};
    let z = Complex::<f64>::zero();
    let (h, lower) = ([z; 4], [z, Complex::one(), z, z]);
    let model = Model::new(2, &h, &lower, &[1.0])?;
    let rho0 = [z, z, z, Complex::one()];
    let raise = [z, z, Complex::one(), z];
    let mut work = [z; 512];
    let c = two_time_correlation(&model, &raise, &lower, &rho0, 1.0, &mut work)?;
    writeln!(printed, "{:.4} {:.4}", c.re, c.im)?;
    Ok(printed)
}

fn example_38() -> Result<String, Box<dyn core::error::Error>> {
    use std::fmt::Write as _;
    let mut printed = String::new();
    use ricemath_lindblad::{Complex, Model, correlation_series};
    let z = Complex::<f64>::zero();
    let (h, lower) = ([z; 4], [z, Complex::one(), z, z]);
    let model = Model::new(2, &h, &lower, &[1.0])?;
    let rho0 = [z, z, z, Complex::one()];
    let raise = [z, z, Complex::one(), z];
    let mut out = [z; 3];
    let mut work = [z; 512];
    correlation_series(&model, &raise, &lower, &rho0, 0.5, &mut out, &mut work)?;
    writeln!(
        printed,
        "{:.4?}",
        out.iter().map(|c| c.re).collect::<Vec<_>>()
    )?;
    Ok(printed)
}

fn example_39() -> Result<String, Box<dyn core::error::Error>> {
    use std::fmt::Write as _;
    let mut printed = String::new();
    use ricemath_lindblad::{Complex, qubit_relaxation};
    let z = Complex::<f64>::zero();
    let rho0 = [z, z, z, Complex::one()];
    let mut out = [z; 4];
    qubit_relaxation(1.0, 0.0, 0.0, &rho0, 1.0, &mut out)?;
    writeln!(
        printed,
        "{:.4?}",
        out.iter().map(|c| c.re).collect::<Vec<_>>()
    )?;
    Ok(printed)
}

fn example_40() -> Result<String, Box<dyn core::error::Error>> {
    use std::fmt::Write as _;
    let mut printed = String::new();
    use ricemath_lindblad::{Complex, qubit_thermal_relaxation};
    let z = Complex::<f64>::zero();
    let rho0 = [z, z, z, Complex::one()];
    let mut out = [z; 4];
    qubit_thermal_relaxation(1.0, 0.5, 0.0, 0.0, &rho0, 1.0, &mut out)?;
    writeln!(
        printed,
        "{:.4?}",
        out.iter().map(|c| c.re).collect::<Vec<_>>()
    )?;
    Ok(printed)
}

fn example_41() -> Result<String, Box<dyn core::error::Error>> {
    use std::fmt::Write as _;
    let mut printed = String::new();
    use ricemath_lindblad::{Complex, driven_qubit_steady_state};
    let z = Complex::<f64>::zero();
    let mut out = [z; 4];
    driven_qubit_steady_state(1.0, 0.0, 1.0, 0.0, &mut out)?;
    writeln!(
        printed,
        "{:.4?}",
        out.iter().map(|c| c.re).collect::<Vec<_>>()
    )?;
    Ok(printed)
}

fn example_42() -> Result<String, Box<dyn core::error::Error>> {
    use std::fmt::Write as _;
    let mut printed = String::new();
    use ricemath_lindblad::{Complex, bloch_vector};
    let z = Complex::<f64>::zero();
    let rho = [z, z, z, Complex::one()];
    let mut out = [0.0_f64; 3];
    bloch_vector(&rho, &mut out)?;
    writeln!(printed, "{:.4?}", out)?;
    Ok(printed)
}

fn example_43() -> Result<String, Box<dyn core::error::Error>> {
    use std::fmt::Write as _;
    let mut printed = String::new();
    use ricemath_lindblad::{Complex, bloch_state};
    let z = Complex::<f64>::zero();
    let mut out = [z; 4];
    bloch_state(0.0, 0.0, 1.0, &mut out)?;
    writeln!(
        printed,
        "{:.4?}",
        out.iter().map(|c| c.re).collect::<Vec<_>>()
    )?;
    Ok(printed)
}

fn example_44() -> Result<String, Box<dyn core::error::Error>> {
    use std::fmt::Write as _;
    let mut printed = String::new();
    use ricemath_lindblad::{Complex, normalize_ket};
    let z = Complex::<f64>::zero();
    let psi = [Complex::real(3.0), Complex::real(4.0)];
    let mut out = [z; 2];
    let norm = normalize_ket(2, &psi, &mut out)?;
    writeln!(printed, "{:.4}", norm)?;
    writeln!(
        printed,
        "{:.4?}",
        out.iter().map(|c| c.re).collect::<Vec<_>>()
    )?;
    Ok(printed)
}

fn example_45() -> Result<String, Box<dyn core::error::Error>> {
    use std::fmt::Write as _;
    let mut printed = String::new();
    use ricemath_lindblad::{Complex, Model, jump_probabilities};
    let z = Complex::<f64>::zero();
    let (h, lower) = ([z; 4], [z, Complex::one(), z, z]);
    let model = Model::new(2, &h, &lower, &[1.0])?;
    let psi = [z, Complex::one()];
    let mut rates = [0.0_f64; 1];
    let total = jump_probabilities(&model, &psi, &mut rates)?;
    writeln!(printed, "{:.4}", total)?;
    Ok(printed)
}

fn example_46() -> Result<String, Box<dyn core::error::Error>> {
    use std::fmt::Write as _;
    let mut printed = String::new();
    use ricemath_lindblad::{Complex, Model, apply_jump};
    let z = Complex::<f64>::zero();
    let (h, lower) = ([z; 4], [z, Complex::one(), z, z]);
    let model = Model::new(2, &h, &lower, &[1.0])?;
    let psi = [z, Complex::one()];
    let mut out = [z; 2];
    apply_jump(&model, 0, &psi, &mut out)?;
    writeln!(
        printed,
        "{:.4?}",
        out.iter().map(|c| c.re).collect::<Vec<_>>()
    )?;
    Ok(printed)
}

fn example_47() -> Result<String, Box<dyn core::error::Error>> {
    use std::fmt::Write as _;
    let mut printed = String::new();
    use ricemath_lindblad::{Complex, Model, no_jump_evolve};
    let z = Complex::<f64>::zero();
    let (h, lower) = ([z; 4], [z, Complex::one(), z, z]);
    let model = Model::new(2, &h, &lower, &[1.0])?;
    let psi = [z, Complex::one()];
    let mut out = [z; 2];
    let mut work = [z; 512];
    let survival = no_jump_evolve(&model, &psi, 1.0, &mut out, &mut work)?;
    writeln!(printed, "{:.4}", survival)?;
    Ok(printed)
}

fn example_48() -> Result<String, Box<dyn core::error::Error>> {
    use std::fmt::Write as _;
    let mut printed = String::new();
    use ricemath_lindblad::{Complex, Model, jump_trajectory};
    let z = Complex::<f64>::zero();
    let (h, lower) = ([z; 4], [z, Complex::one(), z, z]);
    let model = Model::new(2, &h, &lower, &[1.0])?;
    let psi = [z, Complex::one()];
    let uniforms = [0.5, 0.5, 0.5, 0.5];
    let mut out = [z; 2];
    let mut work = [z; 512];
    let jumps = jump_trajectory(&model, &psi, 1.0, &uniforms, &mut out, &mut work)?;
    writeln!(printed, "{} jump", jumps)?;
    writeln!(
        printed,
        "{:.4?}",
        out.iter().map(|c| c.re).collect::<Vec<_>>()
    )?;
    Ok(printed)
}

const EXAMPLES: &[fn() -> Result<String, Box<dyn core::error::Error>>] = &[
    example_00, example_01, example_02, example_03, example_04, example_05, example_06, example_07,
    example_08, example_09, example_10, example_11, example_12, example_13, example_14, example_15,
    example_16, example_17, example_18, example_19, example_20, example_21, example_22, example_23,
    example_24, example_25, example_26, example_27, example_28, example_29, example_30, example_31,
    example_32, example_33, example_34, example_35, example_36, example_37, example_38, example_39,
    example_40, example_41, example_42, example_43, example_44, example_45, example_46, example_47,
    example_48,
];
// END README EXAMPLES

#[test]
fn dump_examples() -> Result<(), Box<dyn core::error::Error>> {
    for (i, example) in EXAMPLES.iter().enumerate() {
        println!("@@{i}\n{}", example()?);
    }
    Ok(())
}
