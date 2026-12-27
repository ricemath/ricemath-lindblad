Plan: read simd sources, benchmark, fix or remove AVX2 paths, update docs.
t1: causes a+b (per-lane from_f64/to_f64, non-inlined helpers). Rewriting state/driven as full-loop avx2 kernels; vector likely removed (cause c).
t2: state 5x, driven 5x faster measured; vector avx2 removed. Next: tests, docs.
t3: bit tests green (batch, sverif). Next clippy, bench, docs.
