# MATLAB and Octave bindings

## Status

The MATLAB and Octave functions in `matlab/` are not published. There is no File Exchange upload.
The Octave package `ricemath-lindblad` is built locally by `matlab/pkg/build_pkg.m`; the owner handles publication.
The numerical methods stay in the Rust core. A C gateway (`matlab/src/mex_core.c`) binds the C library
of [docs/c-api.md](c-api.md) as one MEX file; generated wrappers in `matlab/generated/+ricemath/+lindblad`
call it.

## Build with Octave

From the repository root (the gate runs the same commands):

```sh
cargo build --offline --locked --release -p ricemath-lindblad-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated \
  matlab/src/mex_core.c target/release/libricemath_lindblad_capi.a -ldl -lpthread -lm \
  -o target/matlab/ricemath_lindblad_mex.mex
```

Then, in Octave, use the folders directly:

```matlab
addpath('matlab/src', 'matlab/generated', 'target/matlab');
```

Or build and install the package (needs Octave 8.0.0 or later):

```matlab
addpath('matlab/pkg');
tarball = build_pkg(tempname(), 'target/matlab/ricemath_lindblad_mex.mex');
pkg install -local ricemath-lindblad-0.1.0.tar.gz
pkg load ricemath-lindblad
```

`build_pkg(out_dir, mex_file)` makes a staging folder under `out_dir` and writes
`ricemath-lindblad-<version>.tar.gz` there. It never writes into the source tree. Give it an existing `out_dir`.
Pass the path of the tarball to `pkg install`.

## Build with MATLAB

```matlab
mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c ...
    target/release/libricemath_lindblad_capi.a -output ricemath_lindblad_mex
```

The gate does not run this step: it needs a MATLAB licence. Running `checkcode` is an owner step (D54).

## API

Every function is `ricemath.lindblad.<name>`. Each function takes `double` arrays and uses the C
`rm_lindblad_<name>` export; `single` arrays select the `_f32` export of the same name. All arguments of a call must have one
precision. Lengths are inferred from the arguments; `out` and `work` are caller-sized arrays whose
sizes follow [docs/c-api.md](c-api.md). Matrices use MATLAB row and column order. Arrays are copied.
Scalar arguments broadcast by singleton expansion.

Two output forms exist. With the normal number of outputs, a C failure raises an error with the
identifier `ricemath:lindblad:<kind>`, where kind is `invalid_input`, `no_value` or another C error kind name.
With one extra output, the call returns a detail struct as the last output and the other outputs are empty.
The struct has `status`, `kind_name`, `message` and `reason`, and may have `field`, `expected`, `found`, `index`,
`expected_value` and `found_value`. The last output is empty on success.

| C export | MATLAB call | Result fields |
|---|---|---|
| `rm_lindblad_apply_jump` | `ricemath.lindblad.apply_jump(d, h, jumps, rates, which, psi, out)` | out |
| `rm_lindblad_bloch_state` | `ricemath.lindblad.bloch_state(x, y, z, out)` | out |
| `rm_lindblad_bloch_vector` | `ricemath.lindblad.bloch_vector(rho, out)` | out |
| `rm_lindblad_coherent_ket` | `ricemath.lindblad.coherent_ket(d, alpha, out)` | out |
| `rm_lindblad_complex_expm` | `ricemath.lindblad.complex_expm(n, a, t, out, work)` | out |
| `rm_lindblad_correlation_series` | `ricemath.lindblad.correlation_series(d, h, jumps, rates, a, b, rho, dtau, out, work)` | out |
| `rm_lindblad_create` | `ricemath.lindblad.create(d, out)` | out |
| `rm_lindblad_destroy` | `ricemath.lindblad.destroy(d, out)` | out |
| `rm_lindblad_driven_qubit_steady_state` | `ricemath.lindblad.driven_qubit_steady_state(omega_rabi, detuning, gamma1, gamma_phi, out)` | out |
| `rm_lindblad_effective_hamiltonian` | `ricemath.lindblad.effective_hamiltonian(d, h, jumps, rates, out)` | out |
| `rm_lindblad_error_kind` | `ricemath.lindblad.error_kind(code)` | value |
| `rm_lindblad_error_kind_name` | `ricemath.lindblad.error_kind_name(code)` | value |
| `rm_lindblad_evolve_adaptive` | `ricemath.lindblad.evolve_adaptive(d, h, jumps, rates, rho0, t, tol, out, work)` | out, steps |
| `rm_lindblad_evolve_exact` | `ricemath.lindblad.evolve_exact(d, h, jumps, rates, rho0, t, out, work)` | out |
| `rm_lindblad_evolve_rk4` | `ricemath.lindblad.evolve_rk4(d, h, jumps, rates, rho0, t, steps, out, work)` | out |
| `rm_lindblad_evolve_rk4_driven` | `ricemath.lindblad.evolve_rk4_driven(d, h, jumps, rates, h1, omega, rho0, t, steps, out, work)` | out |
| `rm_lindblad_expectation` | `ricemath.lindblad.expectation(d, op, rho)` | value |
| `rm_lindblad_hermitian_eigensystem` | `ricemath.lindblad.hermitian_eigensystem(d, a, work, values, vectors)` | values, vectors |
| `rm_lindblad_hermitian_eigenvalues` | `ricemath.lindblad.hermitian_eigenvalues(d, a, out, work)` | out |
| `rm_lindblad_hermiticity_defect` | `ricemath.lindblad.hermiticity_defect(d, a)` | value |
| `rm_lindblad_jump_probabilities` | `ricemath.lindblad.jump_probabilities(d, h, jumps, rates, psi, out)` | out, total rate |
| `rm_lindblad_jump_trajectory` | `ricemath.lindblad.jump_trajectory(d, h, jumps, rates, psi0, t, uniforms, out, work)` | out, count |
| `rm_lindblad_lindblad_rhs` | `ricemath.lindblad.lindblad_rhs(d, h, jumps, rates, rho, out, work)` | out |
| `rm_lindblad_liouvillian` | `ricemath.lindblad.liouvillian(d, h, jumps, rates, out, work)` | out |
| `rm_lindblad_no_jump_evolve` | `ricemath.lindblad.no_jump_evolve(d, h, jumps, rates, psi, t, out, work)` | out, survival |
| `rm_lindblad_normalize_ket` | `ricemath.lindblad.normalize_ket(d, psi, out)` | out, norm |
| `rm_lindblad_number_operator` | `ricemath.lindblad.number_operator(d, out)` | out |
| `rm_lindblad_propagator` | `ricemath.lindblad.propagator(d, h, jumps, rates, t, out, work)` | out |
| `rm_lindblad_purity_of` | `ricemath.lindblad.purity_of(d, rho)` | value |
| `rm_lindblad_qubit_relaxation` | `ricemath.lindblad.qubit_relaxation(gamma1, gamma_phi, omega, rho0, t, out)` | out |
| `rm_lindblad_qubit_thermal_relaxation` | `ricemath.lindblad.qubit_thermal_relaxation(gamma1, nbar, gamma_phi, omega, rho0, t, out)` | out |
| `rm_lindblad_spin_lower` | `ricemath.lindblad.spin_lower(d, out)` | out |
| `rm_lindblad_spin_raise` | `ricemath.lindblad.spin_raise(d, out)` | out |
| `rm_lindblad_spin_x` | `ricemath.lindblad.spin_x(d, out)` | out |
| `rm_lindblad_spin_y` | `ricemath.lindblad.spin_y(d, out)` | out |
| `rm_lindblad_spin_z` | `ricemath.lindblad.spin_z(d, out)` | out |
| `rm_lindblad_state_fidelity` | `ricemath.lindblad.state_fidelity(d, rho, sigma, work)` | value |
| `rm_lindblad_steady_state` | `ricemath.lindblad.steady_state(d, h, jumps, rates, out, work)` | out |
| `rm_lindblad_thermal_state` | `ricemath.lindblad.thermal_state(d, nbar, out)` | out |
| `rm_lindblad_trace_distance` | `ricemath.lindblad.trace_distance(d, rho, sigma, work)` | value |
| `rm_lindblad_trace_of` | `ricemath.lindblad.trace_of(d, a)` | value |
| `rm_lindblad_two_time_correlation` | `ricemath.lindblad.two_time_correlation(d, h, jumps, rates, a, b, rho, tau, work)` | value |
| `rm_lindblad_version` | `ricemath.lindblad.version()` | value |
| `rm_lindblad_von_neumann_entropy` | `ricemath.lindblad.von_neumann_entropy(d, rho, work)` | value |

## Bits

The C detail has a set of bits that name the fields that hold a value: bit 1 `expected`, bit 2 `found`,
bit 3 `index`, bit 4 `expected_value`, bit 5 `found_value`. The detail struct has only the fields whose bit is set.

## Lint and tests

The gate checks the MATLAB files in this order: `python3 -I tools/matlab/gen_mex.py --check` (generated
files equal the C header), `miss_hit` (`mh_style`, `mh_lint`, `mh_metric --ci`), the C lint of the gateway
(`gcc` with strict warnings, `clang-tidy`, `cppcheck`), then the MEX build and `run_tests`. `run_tests` runs every
`matlab/tests/test_*.m`, including the replay of every fixture row with the bits, codes and detail fields of the
Rust core, the package test and the document test.
An exception to a MISS_HIT rule is set in a `miss_hit.cfg` file (see `matlab/miss_hit.cfg`), not in the code.
The tests need no MATLAB licence.

## Example

`matlab/examples/example.m`:

```matlab
% EXAMPLE Call five modules of ricemath.lindblad and show one error.
% Usage: example; inputs: none; output: fixed text on the console.
% Errors: none; the failing call returns its detail in the second output.
% Copyright (c) 2026 Kevin J. Rice
d = 3;
fprintf('version %s\n', ricemath.lindblad.version());
sz = ricemath.lindblad.spin_z(2, zeros(2));
fprintf('spin_z diagonal %.12g %.12g\n', real(sz(1, 1)), real(sz(2, 2)));
rho = ricemath.lindblad.thermal_state(d, 0.5, zeros(d));
fprintf('thermal trace %.12g\n', real(ricemath.lindblad.trace_of(d, rho)));
fprintf('thermal purity %.12g\n', real(ricemath.lindblad.purity_of(d, rho)));
rho0 = [0, 0; 0, 1];
rho1 = ricemath.lindblad.qubit_relaxation(1, 0, 0, rho0, 1, zeros(2));
fprintf('excited population after t=1: %.12g\n', real(rho1(2, 2)));
[value, fault] = ricemath.lindblad.destroy(0, zeros(1));
fprintf('error: %s (%s), empty value %d\n', fault.message, fault.kind_name, isempty(value));
```

<!-- expected output of matlab/examples/example.m -->
```text
version 0.1.0
spin_z diagonal -0.5 0.5
thermal trace 1
thermal purity 0.538461538462
excited population after t=1: 0.367879441171
error: invalid input d: is outside its range (invalid_input), empty value 1
```
