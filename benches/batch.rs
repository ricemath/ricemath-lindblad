//! Dependency-free batch timings and checks of the benchmark documentation.

#[cfg(test)]
#[path = "../tests/common/mod.rs"]
mod common;

#[test]
fn benchmark_document_has_all_measurements() -> Result<(), Box<dyn core::error::Error>> {
    // Given the measured document, when parsed, then every function and size has three timings.
    let doc = std::fs::read_to_string("docs/benchmarks.md")?;
    assert!(doc.contains("cargo test --offline --locked --release -j 2 --bench batch --features simd"));
    assert!(doc.contains("rustc "));
    assert!(doc.contains("Processor family:"));
    assert!(doc.contains("| Function | Elements | Scalar loop ns | Batch scalar ns | Batch SIMD ns |"));
    let rows: Vec<_> = doc.lines().filter(|line| line.starts_with("| `")).collect();
    assert_eq!(rows.len(), 9);
    for function in ["bloch_state_batch", "bloch_vector_batch", "driven_qubit_steady_state_batch"] {
        for size in [64, 1_000, 100_000] {
            let prefix = format!("| `{function}` | {size} |");
            let matched: Vec<_> = rows.iter().filter(|row| row.starts_with(&prefix)).collect();
            assert_eq!(matched.len(), 1, "missing or duplicate {prefix}");
            for row in matched {
                let fields: Vec<_> = row.split('|').map(str::trim).collect();
                assert_eq!(fields.len(), 7);
                for value in fields.iter().skip(3).take(3) {
                    let ns: f64 = value.parse()?;
                    assert!(ns.is_finite() && ns > 0.0);
                }
            }
        }
    }
    Ok(())
}

#[test]
fn readme_explains_simd_feature_and_bits() -> Result<(), Box<dyn core::error::Error>> {
    // Given README, when read, then it gives the opt-in setting and the bit identity promise.
    let readme = std::fs::read_to_string("README.md")?;
    assert!(readme.contains("features = [\"simd\"]"));
    assert!(readme.contains("same bits"));
    assert!(readme.contains("docs/benchmarks.md"));
    Ok(())
}
