# Release notes

## Unreleased

- Gate: a review that sets `SKYBUILD_REVIEW_BASE` runs only the steps of the languages it changed (`tools/gate_scope.py`); a failing step of that shorter gate makes the whole gate run. The merge gate runs every step, as before.
- Pages for Kotlin, PHP, Swift and Visual Basic (package in preparation), the Languages line links to them, and the gate has a step for each of the four packages.
- SIMD: the AVX2 kernels of `bloch_state_batch` and `driven_qubit_steady_state_batch` are one loop over the `f64` slices and are faster than the scalar loop; the AVX2 kernel of `bloch_vector_batch` was slower and is removed (the function uses the scalar kernel). Same bits; no public function changed. See `docs/benchmarks.md`.
- The C shared library now names itself by its file name (on macOS, `@rpath/lib...dylib`; on Linux, its SONAME), so a program linked with it starts on another computer. The release workflow checks the name and runs the library from a folder with no build folder.
- Gate: require Pyright as a mandatory tool and include the public package type completeness check in prerequisite contract coverage. The Python package already scores 100 percent.
- Tests: the f64 to f32 rounding test checks a NaN input only as a NaN, and a direct test checks that a NaN gives a NaN and -0.0 keeps its sign. IEEE 754 leaves the sign and payload of a NaN from a conversion open, so RISC-V (`0x7fc00000`) and x86-64 (`0xffc00000`) can differ; no result changed.
- Tests: the gate and the platform runs (`release-ci.yml`) now test the unpacked crate package, as a user gets it, with no python3, node or git. Tests of the repository itself (`bibliography`, `doc_examples`, `docs_reference`, `docs_rustdoc`, `fn_docs`, `lint_standard`, `sverif`, `validation_report_coverage`, `version_tree`) and their support files are no longer in the package; they still run in `tools/gate.sh`.
- Tests: an edge table of all 41 functions (invalid values, the smallest subnormal number, the largest finite number, short and long buffers) and a check that each `read: none` citation in `spec/` says the text was not read (SVERIF findings F17 and F5). A second route for each of the 41 functions and a list of the error branches, each with its test (D7.3, D7.4).

- The workflow `gate` in `.github/workflows/ci.yml` runs for pushes to `main`, `dev-*` and `release/**`, for tags and for pull requests only; task branches are no longer run on GitHub, and a newer run cancels an older one except for tags and releases.
- Part 1 of the source register: each public function of 13 modules shows its sources and its method in its rustdoc (`# References`), in [docs/methods/](docs/methods/) and in [docs/pages/bibliography.md](docs/pages/bibliography.md). The open functions are listed with the reason. `tools/bibliography.py --check` runs in the gate. No result changes.
- Go: the function `lindblad_rhs` is documented under its Rust name in `go/README.md`; its Go name is `RHS`, which already existed. The gate page check passes again.
- The workflow `wheels.yml` builds a Python source package and wheels for free-threaded Python 3.14t (artifacts `extra-*`, not published). The ctypes layer loads the C library from the module file as the last step.
- The C release has archives for Windows on ARM64 and, for Linux and Windows on x86-64, builds for the processor levels x86-64-v3 and x86-64-v4; the normal archives stay baseline. See [docs/c-api.md](docs/c-api.md).
- The gate now builds and runs the tests of `fortran/` and `cobol/`, and `cobol/README.md` is a user page. COBOL cannot call a single-precision function with a scalar real input, and its page says so.
- Sixteen new functions in the Rust crate: `spin_z`, `spin_raise`, `spin_lower`, `spin_x`, `spin_y`, `hermitian_eigenvalues`, `hermitian_eigensystem`, `von_neumann_entropy`, `trace_distance`, `state_fidelity`, `evolve_rk4_driven`, `two_time_correlation`, `correlation_series`, `qubit_thermal_relaxation`, `bloch_vector` and `bloch_state`.
- A C# and .NET binding in `csharp/` with replay tests and a user page, over the C library.
- A NuGet package `RiceMath.Lindblad` with the C library for each built platform, and the workflow `.github/workflows/nuget.yml` that publishes it on a `v*` tag.
- A C library with 85 functions, with a checked C99 example in [docs/c-api.md](docs/c-api.md).
- A WebAssembly module with 41 operations in both precisions, with a checked Node example in [docs/wasm.md](docs/wasm.md).
- Python, Go, Perl, MATLAB and Octave, and Excel pages in [docs/](docs/). See [docs/pages/functions.md](docs/pages/functions.md) for a plain-words guide to every function.

## 0.1.2 (Rust and Python, 2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.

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
