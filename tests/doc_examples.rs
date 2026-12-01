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
