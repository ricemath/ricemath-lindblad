# Batch benchmarks

Processor family: Intel Xeon E5 v4 (Broadwell), x86-64, with AVX2.
Compiler: `rustc 1.100.1 (20ddd0171 2026-11-25)`.
Measured on 2026-12-14. The selected kernel was `avx2`.
The build used the default release profile and no added compiler flags.

Run this command from the repository root:

```sh
nice -n 10 cargo test --offline --locked --release -j 2 --bench batch --features simd -- --ignored --nocapture --test-threads=1
```

The program needs no benchmark dependency. It uses the Rust test harness.
It refuses to label a scalar fallback as a SIMD measurement.
Use an AVX2 processor on x86-64 or a NEON processor on ARM64.
The table below measures AVX2 only. No NEON timing was taken.

All inputs and outputs use `f64`. Each row measures a whole batch in nanoseconds.
The scalar loop calls the scalar function once per element.
Batch scalar forces the scalar kernel with `force_scalar_kernel(true)`.
Batch SIMD uses the kernel selected with `force_scalar_kernel(false)`.
The program checks that both batch outputs have the same bits as the scalar loop.
These checks run outside the timed sections.

| Function | Elements | Scalar loop ns | Batch scalar ns | Batch SIMD ns |
|---|---:|---:|---:|---:|
| `bloch_state_batch` | 64 | 346.6 | 957.3 | 1080.7 |
| `bloch_state_batch` | 1000 | 5164.7 | 11796.4 | 13458.1 |
| `bloch_state_batch` | 100000 | 539590.1 | 1328518.2 | 1401387.5 |
| `bloch_vector_batch` | 64 | 1677.9 | 1063.3 | 3469.2 |
| `bloch_vector_batch` | 1000 | 24527.8 | 13884.8 | 52010.4 |
| `bloch_vector_batch` | 100000 | 2339591.1 | 1393424.8 | 5632419.7 |
| `driven_qubit_steady_state_batch` | 64 | 2097.9 | 2036.6 | 2619.5 |
| `driven_qubit_steady_state_batch` | 1000 | 26126.4 | 28164.8 | 41270.1 |
| `driven_qubit_steady_state_batch` | 100000 | 4721791.3 | 3153136.0 | 4881277.2 |

Each value is the median of seven samples. Each sample runs `1000000 / elements`
whole batches. Three warm-up calls precede each set of samples.
Inputs vary by lane on a cycle of 31 values. All lanes are valid.
Storage and input preparation are outside the timed sections.
The program keeps each call and its output visible with `black_box`.
It measures the scalar loop first, then batch scalar, then batch SIMD.
The inputs are reused, so the table describes repeated calls with warm storage.

AVX2 gave no speed gain over batch scalar in this run.
It was about 1.05 to 4.04 times as slow as batch scalar.
This is less gain than expected. The feature does not promise a speed increase.
Processor load, compiler choices, and memory traffic can change the timings.
Measure your own workload before you select a kernel.
The `f32` batch functions still use scalar kernels.

The gate runs `cargo test --offline --locked -j 2 --bench batch`.
The tests `benchmark_document_has_all_measurements` and
`readme_explains_simd_feature_and_bits` check the table and the README statements.
The timing test is ignored in the gate.
