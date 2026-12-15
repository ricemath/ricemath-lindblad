//! Dependency-free batch timings and checks of the benchmark documentation.

#[cfg(test)]
#[path = "../tests/common/mod.rs"]
mod common;

#[test]
fn benchmark_document_has_all_measurements() -> Result<(), Box<dyn core::error::Error>> {
    // Given the measured document, when parsed, then every function and size has three timings.
    let doc = std::fs::read_to_string("docs/benchmarks.md")?;
    assert!(
        doc.contains("cargo test --offline --locked --release -j 2 --bench batch --features simd")
    );
    assert!(doc.contains("rustc "));
    assert!(doc.contains("Processor family:"));
    assert!(
        doc.contains("| Function | Elements | Scalar loop ns | Batch scalar ns | Batch SIMD ns |")
    );
    let rows: Vec<_> = doc.lines().filter(|line| line.starts_with("| `")).collect();
    assert_eq!(rows.len(), 9);
    for function in [
        "bloch_state_batch",
        "bloch_vector_batch",
        "driven_qubit_steady_state_batch",
    ] {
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

use core::hint::black_box;
use ricemath_lindblad::batch::{
    batch_kernel, bloch_state_batch, bloch_vector_batch, driven_qubit_steady_state_batch,
    force_scalar_kernel,
};
use ricemath_lindblad::{Complex, bloch_state, bloch_vector, driven_qubit_steady_state};
use std::io::{self, Write};
use std::time::Instant;

#[derive(Clone, Copy)]
enum Function {
    State,
    Vector,
    Driven,
}

impl Function {
    fn name(self) -> &'static str {
        match self {
            Self::State => "bloch_state_batch",
            Self::Vector => "bloch_vector_batch",
            Self::Driven => "driven_qubit_steady_state_batch",
        }
    }
}

struct Inputs {
    x: Vec<f64>,
    y: Vec<f64>,
    z: Vec<f64>,
    rates: Vec<f64>,
    rho: Vec<Complex<f64>>,
    out: Vec<Complex<f64>>,
    vector: Vec<f64>,
}

impl Inputs {
    fn new(n: usize) -> Self {
        let x: Vec<_> = (0..n)
            .map(|i| 0.125 + f64::from(u8::try_from(i % 31).unwrap_or(0)) / 128.0)
            .collect();
        let y: Vec<_> = x.iter().map(|v| -v * 0.5).collect();
        let z = vec![-0.5; n];
        let mut rho = vec![Complex::zero(); 4 * n];
        for (((a, b), c), out) in x.iter().zip(&y).zip(&z).zip(rho.chunks_exact_mut(4)) {
            assert!(bloch_state(*a, *b, *c, out).is_ok());
        }
        Self {
            x,
            y,
            z,
            rho,
            rates: vec![1.0; n],
            out: vec![Complex::zero(); 4 * n],
            vector: vec![0.0; 3 * n],
        }
    }

    fn run(&mut self, function: Function, scalar: bool) {
        let Self {
            x,
            y,
            z,
            rates,
            rho,
            out,
            vector,
        } = black_box(self);
        match (function, scalar) {
            (Function::State, true) => {
                for (((a, b), c), o) in x.iter().zip(&*y).zip(&*z).zip(out.chunks_exact_mut(4)) {
                    assert!(bloch_state(*a, *b, *c, o).is_ok());
                }
            }
            (Function::State, false) => assert!(bloch_state_batch(x, y, z, out).is_ok()),
            (Function::Vector, true) => {
                for (r, o) in rho.chunks_exact(4).zip(vector.chunks_exact_mut(3)) {
                    assert!(bloch_vector(r, o).is_ok());
                }
            }
            (Function::Vector, false) => assert!(bloch_vector_batch(rho, vector).is_ok()),
            (Function::Driven, true) => {
                for (((a, b), g), o) in x.iter().zip(&*y).zip(&*rates).zip(out.chunks_exact_mut(4))
                {
                    assert!(driven_qubit_steady_state(*a, *b, *g, 0.125, o).is_ok());
                }
            }
            (Function::Driven, false) => {
                assert!(driven_qubit_steady_state_batch(x, y, rates, z, out).is_ok());
            }
        }
        black_box(out);
        black_box(vector);
    }

    fn bits(&self) -> Vec<u64> {
        self.out
            .iter()
            .flat_map(|v| [v.re.to_bits(), v.im.to_bits()])
            .chain(self.vector.iter().map(|v| v.to_bits()))
            .collect()
    }
}

fn measure(mut run: impl FnMut(), repeats: u32) -> f64 {
    for _ in 0..3 {
        run();
    }
    let mut samples = [0.0_f64; 7];
    for sample in &mut samples {
        let start = Instant::now();
        for _ in 0..repeats {
            run();
        }
        *sample = start.elapsed().as_secs_f64() * 1e9 / f64::from(repeats);
    }
    samples.sort_by(f64::total_cmp);
    samples[3]
}

#[test]
#[ignore = "release timing run; requires a SIMD kernel and an idle processor"]
fn measurements() -> io::Result<()> {
    force_scalar_kernel(false);
    let kernel = batch_kernel();
    assert_ne!(
        kernel, "scalar",
        "enable simd and run on an AVX2 or ARM64 processor"
    );
    let mut stdout = io::stdout().lock();
    writeln!(
        stdout,
        "Kernel: {kernel}; f64; median of seven samples; ns per whole batch"
    )?;
    writeln!(
        stdout,
        "| Function | Elements | Scalar loop ns | Batch scalar ns | Batch SIMD ns |"
    )?;
    writeln!(stdout, "|---|---:|---:|---:|---:|")?;
    for function in [Function::State, Function::Vector, Function::Driven] {
        for n in [64, 1_000, 100_000] {
            let mut inputs = Inputs::new(n);
            // Use a valid dephasing rate in the driven-state case.
            if matches!(function, Function::Driven) {
                inputs.z.fill(0.125);
            }
            let repeats = u32::try_from(1_000_000 / n).unwrap();
            inputs.run(function, true);
            let expected = inputs.bits();
            let scalar = measure(|| inputs.run(function, true), repeats);
            force_scalar_kernel(true);
            let batch = measure(|| inputs.run(function, false), repeats);
            assert_eq!(inputs.bits(), expected);
            force_scalar_kernel(false);
            let simd = measure(|| inputs.run(function, false), repeats);
            assert_eq!(inputs.bits(), expected);
            let name = function.name();
            writeln!(
                stdout,
                "| `{name}` | {n} | {scalar:.1} | {batch:.1} | {simd:.1} |"
            )?;
        }
    }
    Ok(())
}
