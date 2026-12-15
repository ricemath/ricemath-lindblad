# Release notes

## Unreleased

- A C library with 85 functions, with a checked C99 example in [docs/c-api.md](docs/c-api.md).
- A WebAssembly module with 41 operations in both precisions, with a checked Node example in [docs/wasm.md](docs/wasm.md).

## 0.1.2 (Rust and Python, 2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- Python, Go, Perl, MATLAB and Octave, and Excel pages in [docs/](docs/). See [docs/pages/functions.md](docs/pages/functions.md) for a plain-words guide to every function.
- Sixteen more functions at the root of the Rust crate: `spin_z`, `spin_raise`, `spin_lower`, `spin_x`, `spin_y`, `hermitian_eigenvalues`, `hermitian_eigensystem`, `von_neumann_entropy`, `trace_distance`, `state_fidelity`, `evolve_rk4_driven`, `two_time_correlation`, `correlation_series`, `qubit_thermal_relaxation`, `bloch_vector` and `bloch_state`. Before, you could call them only by their module path.
- A new module `batch` in the Rust crate runs `bloch_state`, `bloch_vector` and `driven_qubit_steady_state` for many inputs in one call.
- A new feature `simd` lets the batch functions use SIMD (several numbers in one CPU step) on x86_64 and aarch64. It is off by default. Without it, the crate has no unsafe code.
- No change to the other functions or their results. The Python package has no change to its functions or their results.

## 0.1.1 (Rust 2026-12-08, Python 2026-12-11, JavaScript 2026-12-12)

- Rust crate `ricemath-lindblad` 0.1.1 on crates.io.
- Python package `pyrmathlindblad` 0.1.1 on PyPI.
- JavaScript package `@ricemath/lindblad` 0.1.1 on npm.

## 0.1.0 (Rust, 2026-12-08)

First release of the Rust crate `ricemath-lindblad`, for `f32` and `f64`, with 25 functions:

- Lindblad equation: `lindblad_rhs`, `liouvillian` and `effective_hamiltonian`.
- Oscillator tools: `destroy`, `create`, `number_operator`, `thermal_state` and `coherent_ket`.
- State checks: `expectation`, `trace_of`, `hermiticity_defect` and `purity_of`.
- Matrix exponential: `complex_expm`.
- Time evolution: `evolve_rk4`, `evolve_adaptive`, `propagator` and `evolve_exact`.
- Steady state: `steady_state`.
- One qubit: `qubit_relaxation` and `driven_qubit_steady_state`.
- Quantum jumps: `normalize_ket`, `jump_probabilities`, `apply_jump`, `no_jump_evolve` and `jump_trajectory`.
- Checked inputs: a `Model` that checks the energy matrix, the jump matrices and the rates.
- Each result agrees with an independent high-precision calculation. The report is in `docs/validation-report.json`.
- MIT and Apache 2.0 licences, at your option.
