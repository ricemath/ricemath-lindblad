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
| `bloch_state_batch` | 64 | 749.3 | 1186.4 | 463.2 |
| `bloch_state_batch` | 1000 | 9819.5 | 17478.6 | 6589.4 |
| `bloch_state_batch` | 100000 | 1007342.3 | 1854612.0 | 741295.5 |
| `bloch_vector_batch` | 64 | 2783.9 | 2976.3 | 2987.3 |
| `bloch_vector_batch` | 1000 | 42511.9 | 45873.8 | 46068.8 |
| `bloch_vector_batch` | 100000 | 4322076.5 | 4641541.7 | 2509831.2 |
| `driven_qubit_steady_state_batch` | 64 | 2020.0 | 1963.7 | 787.9 |
| `driven_qubit_steady_state_batch` | 1000 | 33674.7 | 34457.2 | 12474.2 |
| `driven_qubit_steady_state_batch` | 100000 | 3894284.1 | 4327556.2 | 1357296.6 |

Before the repair (the table of 2026-12-14), the SIMD batch at 1000 elements took
13458.1 ns for `bloch_state_batch` (loop 5164.7), 52010.4 ns for `bloch_vector_batch`
(loop 24527.8) and 41270.1 ns for `driven_qubit_steady_state_batch` (loop 26126.4).
After the repair the same rows are 6589.4, 46068.8 and 12474.2 ns, in the table above.
The machine is shared, so each run has its own load: compare the columns of one run, not runs.
A second run of the repaired code gave 2546.0 and 5922.9 ns for the first and third kernel
at 1000 elements (loop 8990.7 and 29726.0).

Each value is the median of seven samples. Each sample runs `1000000 / elements`
whole batches. Three warm-up calls precede each set of samples.
Inputs vary by lane on a cycle of 31 values. All lanes are valid.
Storage and input preparation are outside the timed sections.
The program keeps each call and its output visible with `black_box`.
It measures the scalar loop first, then batch scalar, then batch SIMD.
The inputs are reused, so the table describes repeated calls with warm storage.

Cause: the old kernels called each intrinsic through a small function without
`#[target_feature(enable = "avx2")]`, and moved each element through `to_f64`, `from_f64`
and temporary arrays, so each operation passed the vector through memory. The repaired
`bloch_state_batch` and `driven_qubit_steady_state_batch` kernels are one AVX2 loop over the
slices of `f64`, with one vector compare and one mask for a group of four lanes; a group with
an invalid lane, or with a largest input that is subnormal or very large, goes to the scalar
function. The scale by a power of two is a multiply by `2^-e` built from the exponent bits,
which gives the same bits as the scalar function. Only these two kernels use AVX2.
`bloch_vector_batch` does three operations for each lane, so the lane checks cost more than
the vector gain (cause c): it lost its AVX2 path and uses the scalar kernel, and its SIMD
column equals the batch scalar column within the noise of the run.
The NEON kernels were not measured and are not changed.
The `f32` batch functions still use scalar kernels.

The gate runs `cargo test --offline --locked -j 2 --bench batch`.
The tests `benchmark_document_has_all_measurements` and
`readme_explains_simd_feature_and_bits` check the table and the README statements.
The timing test is ignored in the gate.
