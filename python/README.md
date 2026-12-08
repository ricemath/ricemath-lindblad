# pyrmathlindblad

This package solves the Lindblad master equation for small dense open quantum systems.
It is for Python users who do physics, engineering and quantum optics calculations.
It evolves density matrices, finds steady states and simulates quantum jump trajectories.
It uses Liouvillian propagation, Runge-Kutta 4 and Dormand-Prince 5(4).
All formulas use `hbar = 1`.

## Install

```sh
pip install pyrmathlindblad
```

- Python 3.11 or later is required (`requires-python = ">=3.11"`).
- The wheel is one abi3 file for each platform: Linux (x86_64 and aarch64), macOS (x86_64 and arm64) and Windows (x64).
- The wheel has no runtime dependency.

See also [Install](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/python-install.md),
[Wheels](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/python-wheels.md) and
[Python notes](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/python-notes.md).

## Example

This example lets an excited qubit decay for one time unit at decay rate one.

```python
import pyrmathlindblad as rm

rho = [0j, 0j, 0j, 1 + 0j]
relaxed = [0j] * 4
rm.qubit_relaxation(1.0, 0.0, 0.0, rho, 1.0, relaxed)
print(f"excited population: {relaxed[3].real:.6f}")
print(f"purity: {rm.purity_of(2, relaxed):.6f}")
```

The program prints these lines:

```text
excited population: 0.367879
purity: 0.534912
```

## What you can calculate

Each name has an `_f32` form that rounds to f32.
The Python package has 41 functions.

- Lindblad generators: `lindblad_rhs`, `liouvillian`, `effective_hamiltonian`.
- Oscillator and spin operators and states: `destroy`, `create`, `number_operator`, `thermal_state`, `coherent_ket`, `spin_x`, `spin_y`, `spin_z`, `spin_raise`, `spin_lower`.
- Evolution: `propagator`, `evolve_exact`, `evolve_rk4`, `evolve_rk4_driven`, `evolve_adaptive`, `complex_expm`.
- Steady states: `steady_state`, `driven_qubit_steady_state`.
- Qubit relaxation and Bloch vectors: `qubit_relaxation`, `qubit_thermal_relaxation`, `bloch_vector`, `bloch_state`.
- Quantum jump trajectories: `no_jump_evolve`, `jump_trajectory`, `jump_probabilities`, `apply_jump`, `normalize_ket`.
- Observables and state measures: `expectation`, `trace_of`, `hermiticity_defect`, `purity_of`, `hermitian_eigenvalues`, `hermitian_eigensystem`, `von_neumann_entropy`, `trace_distance`, `state_fidelity`.
- Correlations: `two_time_correlation`, `correlation_series`.

`Model(d, h, jumps, rates)` groups the dimension, the Hamiltonian, the jump matrices and the rates.
A matrix is a flat row-major sequence of numbers.
An output buffer is a list that the call fills in place.

## Errors and number types

A failed call raises a subclass of `LindbladError`.

- `InvalidInputError` (also a `ValueError`): an argument is not valid.
- `NoValueError` (also an `ArithmeticError`): the inputs are valid, but no result exists.
- `NullPointerError` (also a `ValueError`), `PanicError` (also an `ArithmeticError`) and `UnknownError`.

An error has the fields `status`, `kind`, `kind_name`, `name`, `reason` and `position`.
Float and complex arguments are Python `float` and `complex`.
The `_f32` form rounds its inputs to f32 and returns exact Python floats.
Dimensions, steps and channel indices are non-negative Python integers.

## Accuracy

The validation report checks each function at f64 and at f32.
Route O uses mpmath at 60 digits, and route S checks route O independently.
Route X uses NumPy and SciPy at float64.
Each row has a bound: error is at most `k * epsilon * scale`.
Read the [validation report](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/validation-report.json) for the numbers.

## Rust core

The package calls the Rust crate `ricemath-lindblad` (https://crates.io/crates/ricemath-lindblad).
The [Python guide](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/python.md) describes the package in full.

## Licence

MIT OR Apache-2.0
