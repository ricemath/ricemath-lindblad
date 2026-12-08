# Python bindings

## Status

The `pyrmathlindblad` package in `python/` is built with maturin as abi3 platform wheels
(`pyrmathlindblad-0.1.0-cp311-abi3-<platform>.whl`, Python 3.11 or later). Each wheel holds two
layers: the compiled pyo3 module `pyrmathlindblad._native_pyo3` (the Cargo package `python/pyo3`)
and the ctypes layer with the C library of `capi/` in `pyrmathlindblad/_lib/`. The installed wheel
uses the compiled module: `import pyrmathlindblad` binds every public function to
`pyrmathlindblad._native_pyo3`, and `pyrmathlindblad.BACKEND` is `"pyo3"`. Without the compiled
module (a source checkout on `PYTHONPATH`), the package falls back to ctypes and `BACKEND` is
`"ctypes"`. Both layers have the same names, signatures, error classes and bits. The runtime uses only the Python standard library. Tests use pytest,
and lint checks use ruff.

## Install

```sh
pip install pyrmathlindblad
```

```python
import pyrmathlindblad
```

The package needs Python 3.11 or later. `.github/workflows/wheels.yml` builds the wheels for Linux
(x86_64, aarch64), macOS (x86_64, arm64) and Windows (x64). A wheel has no runtime dependency.

The ctypes loader tries `RICEMATH_LINDBLAD_LIB` first, then the library in `_lib/` next to
`_native.py` (an installed wheel), then `target/release/` of a checkout.

To build from source, install maturin and build a wheel locally. Put the C library in `python/pyrmathlindblad/_lib/` (ignored by git) and run maturin:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-lindblad-capi
mkdir -p python/pyrmathlindblad/_lib && cp target/release/libricemath_lindblad_capi.so python/pyrmathlindblad/_lib/
cd python && maturin build --release --offline --locked -o ../target/wheels
```

`tools/gate.sh` does the same, installs the wheel in a fresh virtual environment, checks that
`pyrmathlindblad._native_pyo3` is in use and runs the fixture replay through it.

## Call overhead: ctypes vs pyo3

The ctypes layer converts each Python sequence to a new native array and back on every call;
the pyo3 module reads the sequence directly in Rust. For small inputs the call overhead is most
of the time. Measured on one Linux x86_64 host with Python 3.14, the installed wheel, the best
of five `timeit` runs:

| call | ctypes | pyo3 |
| --- | --- | --- |
| `trace_of(2, rho)` (2x2) | 57.0 us | 5.0 us |
| `destroy(4, out)` (4x4 output) | 66.8 us | 9.6 us |

For large inputs (for example `evolve_rk4` with many steps) the Rust computation dominates and
the two layers take about the same time. The results are bit for bit the same.

## Why ctypes

`ctypes` calls the existing C ABI without a Python extension build or NumPy. It stays in the
wheel as the fallback layer of a source checkout. The numerical methods remain in the Rust core,
including its `libm` math, for both layers. The ctypes wrapper converts Python sequences to
per-call native arrays and copies successful results back into caller-supplied mutable
sequences.

## Setup

From the repository root, build the shared C library offline:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-lindblad-capi
PYTHONPATH=python python3 python/examples/example.py
```

The loader uses `target/release/libricemath_lindblad_capi.so` by default on Linux,
`.dylib` on macOS and `.dll` on Windows. To choose a library explicitly, set
`RICEMATH_LINDBLAD_LIB` before importing the package:

```sh
PYTHONPATH=python RICEMATH_LINDBLAD_LIB=/absolute/path/libricemath_lindblad_capi.so python3 python/examples/example.py
```

Use the platform's shared-library filename. `PYTHONPATH=python` makes the local
package importable; the library override selects the native binary. Neither
command installs or publishes a package.

## API

Import with `import pyrmathlindblad as rm`. Each numerical function below has
an unsuffixed binary64 form and a `_f32` binary32 form. Both use Python `float`
and `complex`: the `_f32` form rounds inputs to binary32 and promotes returned
binary32 values exactly to Python floats. Dimensions, steps and channel indices
are nonnegative Python integers. The table lists all names in `__all__`.

Matrices are row-major flat sequences of complex-compatible numbers. Supply
mutable lists for `out`, `values`, `vectors` and `work`; the functions do not
allocate these Python output lists for you. Native temporary arrays are allocated
per call. Outputs are copied back only on success, and output tails are retained.
Use the workspace sizes and validation rules in [the C API](c-api.md) and the
linked [core specifications](../spec/). Work buffers are scratch storage.
Dimensions are at most 16, or 256 for `complex_expm`.

`Model(d, h, jumps, rates)` groups the dimension, Hamiltonian, consecutive jump
matrices and rates. Its fields cannot be reassigned, but the supplied sequences
can still be mutable. Construction groups inputs; native validation occurs when
calling a numerical function. All times, frequencies and rates use the same
units as the core (`hbar = 1`). The qubit basis is ground then excited.

| Python names | C functions | Return and output |
|---|---|---|
| `complex_expm`, `complex_expm_f32` | `rm_lindblad_complex_expm`, `rm_lindblad_complex_expm_f32` | `None`; writes `out: list[complex]` |
| `lindblad_rhs`, `lindblad_rhs_f32` | `rm_lindblad_lindblad_rhs`, `rm_lindblad_lindblad_rhs_f32` | `None`; writes `out: list[complex]` |
| `liouvillian`, `liouvillian_f32` | `rm_lindblad_liouvillian`, `rm_lindblad_liouvillian_f32` | `None`; writes `out: list[complex]` |
| `effective_hamiltonian`, `effective_hamiltonian_f32` | `rm_lindblad_effective_hamiltonian`, `rm_lindblad_effective_hamiltonian_f32` | `None`; writes `out: list[complex]` |
| `evolve_adaptive`, `evolve_adaptive_f32` | `rm_lindblad_evolve_adaptive`, `rm_lindblad_evolve_adaptive_f32` | `int`; writes `out: list[complex]` |
| `normalize_ket`, `normalize_ket_f32` | `rm_lindblad_normalize_ket`, `rm_lindblad_normalize_ket_f32` | `float`; writes `out: list[complex]` |
| `jump_probabilities`, `jump_probabilities_f32` | `rm_lindblad_jump_probabilities`, `rm_lindblad_jump_probabilities_f32` | `float`; writes `out: list[float]` |
| `apply_jump`, `apply_jump_f32` | `rm_lindblad_apply_jump`, `rm_lindblad_apply_jump_f32` | `None`; writes `out: list[complex]` |
| `expectation`, `expectation_f32` | `rm_lindblad_expectation`, `rm_lindblad_expectation_f32` | `complex` |
| `trace_of`, `trace_of_f32` | `rm_lindblad_trace_of`, `rm_lindblad_trace_of_f32` | `complex` |
| `hermiticity_defect`, `hermiticity_defect_f32` | `rm_lindblad_hermiticity_defect`, `rm_lindblad_hermiticity_defect_f32` | `float` |
| `purity_of`, `purity_of_f32` | `rm_lindblad_purity_of`, `rm_lindblad_purity_of_f32` | `float` |
| `hermitian_eigenvalues`, `hermitian_eigenvalues_f32` | `rm_lindblad_hermitian_eigenvalues`, `rm_lindblad_hermitian_eigenvalues_f32` | `None`; writes `out: list[float]` |
| `von_neumann_entropy`, `von_neumann_entropy_f32` | `rm_lindblad_von_neumann_entropy`, `rm_lindblad_von_neumann_entropy_f32` | `float` |
| `trace_distance`, `trace_distance_f32` | `rm_lindblad_trace_distance`, `rm_lindblad_trace_distance_f32` | `float` |
| `hermitian_eigensystem`, `hermitian_eigensystem_f32` | `rm_lindblad_hermitian_eigensystem`, `rm_lindblad_hermitian_eigensystem_f32` | `None`; writes `values: list[float]`, `vectors: list[complex]` (eigenvectors in columns) |
| `state_fidelity`, `state_fidelity_f32` | `rm_lindblad_state_fidelity`, `rm_lindblad_state_fidelity_f32` | `float` |
| `destroy`, `destroy_f32` | `rm_lindblad_destroy`, `rm_lindblad_destroy_f32` | `None`; writes `out: list[complex]` |
| `create`, `create_f32` | `rm_lindblad_create`, `rm_lindblad_create_f32` | `None`; writes `out: list[complex]` |
| `number_operator`, `number_operator_f32` | `rm_lindblad_number_operator`, `rm_lindblad_number_operator_f32` | `None`; writes `out: list[complex]` |
| `thermal_state`, `thermal_state_f32` | `rm_lindblad_thermal_state`, `rm_lindblad_thermal_state_f32` | `None`; writes `out: list[complex]` |
| `coherent_ket`, `coherent_ket_f32` | `rm_lindblad_coherent_ket`, `rm_lindblad_coherent_ket_f32` | `None`; writes `out: list[complex]` |
| `spin_z`, `spin_z_f32` | `rm_lindblad_spin_z`, `rm_lindblad_spin_z_f32` | `None`; writes `out: list[complex]` |
| `spin_raise`, `spin_raise_f32` | `rm_lindblad_spin_raise`, `rm_lindblad_spin_raise_f32` | `None`; writes `out: list[complex]` |
| `spin_lower`, `spin_lower_f32` | `rm_lindblad_spin_lower`, `rm_lindblad_spin_lower_f32` | `None`; writes `out: list[complex]` |
| `spin_x`, `spin_x_f32` | `rm_lindblad_spin_x`, `rm_lindblad_spin_x_f32` | `None`; writes `out: list[complex]` |
| `spin_y`, `spin_y_f32` | `rm_lindblad_spin_y`, `rm_lindblad_spin_y_f32` | `None`; writes `out: list[complex]` |
| `propagator`, `propagator_f32` | `rm_lindblad_propagator`, `rm_lindblad_propagator_f32` | `None`; writes `out: list[complex]` |
| `evolve_exact`, `evolve_exact_f32` | `rm_lindblad_evolve_exact`, `rm_lindblad_evolve_exact_f32` | `None`; writes `out: list[complex]` |
| `two_time_correlation`, `two_time_correlation_f32` | `rm_lindblad_two_time_correlation`, `rm_lindblad_two_time_correlation_f32` | `complex` |
| `correlation_series`, `correlation_series_f32` | `rm_lindblad_correlation_series`, `rm_lindblad_correlation_series_f32` | `None`; writes `out: list[complex]` |
| `evolve_rk4`, `evolve_rk4_f32` | `rm_lindblad_evolve_rk4`, `rm_lindblad_evolve_rk4_f32` | `None`; writes `out: list[complex]` |
| `evolve_rk4_driven`, `evolve_rk4_driven_f32` | `rm_lindblad_evolve_rk4_driven`, `rm_lindblad_evolve_rk4_driven_f32` | `None`; writes `out: list[complex]` |
| `steady_state`, `steady_state_f32` | `rm_lindblad_steady_state`, `rm_lindblad_steady_state_f32` | `None`; writes `out: list[complex]` |
| `no_jump_evolve`, `no_jump_evolve_f32` | `rm_lindblad_no_jump_evolve`, `rm_lindblad_no_jump_evolve_f32` | `float`; writes `out: list[complex]` |
| `jump_trajectory`, `jump_trajectory_f32` | `rm_lindblad_jump_trajectory`, `rm_lindblad_jump_trajectory_f32` | `int`; writes `out: list[complex]` |
| `qubit_relaxation`, `qubit_relaxation_f32` | `rm_lindblad_qubit_relaxation`, `rm_lindblad_qubit_relaxation_f32` | `None`; writes `out: list[complex]` |
| `driven_qubit_steady_state`, `driven_qubit_steady_state_f32` | `rm_lindblad_driven_qubit_steady_state`, `rm_lindblad_driven_qubit_steady_state_f32` | `None`; writes `out: list[complex]` |
| `qubit_thermal_relaxation`, `qubit_thermal_relaxation_f32` | `rm_lindblad_qubit_thermal_relaxation`, `rm_lindblad_qubit_thermal_relaxation_f32` | `None`; writes `out: list[complex]` |
| `bloch_vector`, `bloch_vector_f32` | `rm_lindblad_bloch_vector`, `rm_lindblad_bloch_vector_f32` | `None`; writes `out: list[float]` |
| `bloch_state`, `bloch_state_f32` | `rm_lindblad_bloch_state`, `rm_lindblad_bloch_state_f32` | `None`; writes `out: list[complex]` |

Scalar `float` results are norms (`normalize_ket`), summed jump rates
(`jump_probabilities`), survival probability (`no_jump_evolve`) or the named
observable. Scalar `complex` results are traces, expectations or correlations.
The `int` results count accepted steps (`evolve_adaptive`) or jumps
(`jump_trajectory`). Functions returning `None` write output buffers.

| Python names | C counterpart | Meaning |
|---|---|---|
| `Model` | Expanded `d, h, jumps, rates` arguments | Frozen input container; sequences are borrowed until marshalled. |
| `Kind` | Low byte of status; `rm_lindblad_error_kind` | Enum: OK=0, INVALID_INPUT=1, NO_VALUE=2, NULL_POINTER=3, PANIC=4, UNKNOWN_ERROR=5. |
| `LindbladError` | `RmLindbladErrorDetail` | Base exception for native failures. |
| `InvalidInputError` | INVALID_INPUT | Also a `ValueError`; invalid native input. |
| `NoValueError` | NO_VALUE | Also an `ArithmeticError`; no numerical result. |
| `NullPointerError` | NULL_POINTER | Also a `ValueError`; null ABI argument. |
| `PanicError` | PANIC | Also an `ArithmeticError`; caught native panic. |
| `UnknownError` | UNKNOWN_ERROR | Also an `ArithmeticError`; unclassified native failure. |
| `BACKEND` | Package `__init__` | `"pyo3"` when `pyrmathlindblad._native_pyo3` imports (functions and error classes come from it), else `"ctypes"`. |
| `LibraryNotFoundError` | Shared-library loader | An `OSError`; configured or default library could not load. |

Each native exception carries `status` (packed integer code), `kind` (`Kind`),
`kind_name` (C helper string), `position` (zero-based argument position or `None`),
`name` (C detail field) and `reason` (detail text). The numeric attributes
`expected`, `found`, `index`, `expected_value` and `found_value` exist only when
the C detail presence bits mark them present. The first three are integers;
the last two are floats. Details are independent for every call.
`LibraryNotFoundError` has the loader diagnostic, not native detail fields.
Python argument binding or marshalling may also raise `TypeError`, `ValueError`
or `OverflowError` before entering C; these have no native error fields.
The version string is available as `rm.__version__`.

## Threads

The C library has no stored state. Each wrapper call makes its own detail struct
and native buffers. `ctypes.CDLL` releases the Python interpreter lock while C
runs. Use separate output and work lists for concurrent calls; do not mutate
input lists during calls. Sharing an immutable input model is safe under that
condition. Sharing mutable output lists has no defined ordering.

`python/tests/test_threads.py` runs every native fixture row four times with
`ThreadPoolExecutor(max_workers=8)`. It checks return values and output bits
against serial calls, and checks each error's class, `status` and `name`.
The test enforces a 20-second bound including serial replay.

## Equal bits

`python/tests/test_replay.py` consumes the native fixture transport supplied by
`RICEMATH_LINDBLAD_RESULTS`. It checks all 41 operations in both precisions,
including expected errors, against the Rust core's exact result words, codes
and field names. The wrapper does not reimplement mathematical formulas.
Signed zeros are compared as bits. This equality concerns matching inputs and
precision; binary32 and binary64 are not expected to match each other.
These replay tests supplement the independent oracle validation of the core.

Run the Python checks after generating the native transport:

```sh
mkdir -p target/python
nice -n 10 cargo run --offline --locked -j 2 --quiet -p ricemath-lindblad-wasm --example fixture_results > target/python/fixture_results.tsv
ruff check --config tools/lint/ruff.toml --select ALL python
ruff format --config tools/lint/ruff.toml --check python
PYTHONPATH=python RICEMATH_LINDBLAD_RESULTS="$PWD/target/python/fixture_results.tsv" python3 -m pytest -q -p no:cacheprovider python/tests
```

The project gate, `tools/gate.sh`, builds the C library, generates this transport
and runs the lint and Python checks along with the other language checks.

## Example

[example.py](../python/examples/example.py) uses only `sys` and the package.
It computes the same oscillator, purity, normalization, exponential, relaxation
and error examples as [the C99 example](../capi/examples/example.c).
It uses `.15g` for binary64 and `.6g` for binary32 output, matching C's formats.
`python/tests/test_example.py` runs it in a subprocess, checks the nonempty block
below and checks that block against [the C document](c-api.md). A second test
checks all API exports and the required document sections.

<!-- expected output of python/examples/example.py -->
```text
destroy_f32: a[1,2] = 1.41421
purity: 0.625
normalize: norm = 5, ket = (0.6, 0.8)
expm: 0.367879441171442
relaxation: excited = 0.0919698602928606
error: code = 257, kind = 1 (invalid_input), position = 0, field = d, reason = is outside its range
```
