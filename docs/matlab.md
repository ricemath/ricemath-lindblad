# ricemath-lindblad, for MATLAB and Octave

**Languages:** [Rust](https://github.com/ricemath/ricemath-lindblad/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-lindblad/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-lindblad/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-lindblad/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#vb)

This library helps you work out how a small quantum system changes when it is not alone. Such a system leaks energy to its surroundings. For example, an atom in an excited state sends out light and falls to its ground state. The library takes a description of the system and gives you the state at a later time, or the state it settles into at the end. It also gives you a way to follow one random history of the system. Physicists, students and engineers who build quantum devices use it. A concrete example: you give it a two-level atom that decays at the rate 1. It tells you that after one unit of time the chance to find the atom still excited is about 0.37. The library works for `f32` and `f64` numbers. It uses no heap memory, and it has no other dependency.

## Install

The package is in no registry. Build it from a checkout of the repository. You need Rust with `cargo`, and Octave 8.0.0 or later or MATLAB with a C compiler. The platform is Linux with Octave; MATLAB needs a licence.

```sh
cargo build --offline --locked --release -p ricemath-lindblad-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated \
  matlab/src/mex_core.c target/release/libricemath_lindblad_capi.a -ldl -lpthread -lm \
  -o target/matlab/ricemath_lindblad_mex.mex
```

The import line (in Octave or MATLAB):

```matlab
addpath('matlab/src', 'matlab/generated', 'target/matlab');
```

Or install the Octave package:

```matlab
addpath('matlab/pkg');
out_dir = tempname(); mkdir(out_dir);
tarball = build_pkg(out_dir, 'target/matlab/ricemath_lindblad_mex.mex');
pkg('install', '-local', tarball);
pkg load ricemath-lindblad
```

What differs: Octave builds with `mkoctfile --mex` and can install the package. MATLAB builds with `mex` (see Technical notes) and uses `addpath` only.

## Quick start

One program gets results and shows one error. The last line of its output is the error.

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
version 0.1.1
spin_z diagonal -0.5 0.5
thermal trace 1
thermal purity 0.538461538462
excited population after t=1: 0.367879441171
error: invalid input d: is outside its range (invalid_input), empty value 1
```

## Functions

Every function is `ricemath.lindblad.<name>`. Each call takes `double` arrays, or `single` arrays for single precision. Matrices are complex, in row and column order.

- [`apply_jump`](#apply_jump)
- [`bloch_state`](#bloch_state)
- [`bloch_vector`](#bloch_vector)
- [`coherent_ket`](#coherent_ket)
- [`complex_expm`](#complex_expm)
- [`correlation_series`](#correlation_series)
- [`create`](#create)
- [`destroy`](#destroy)
- [`driven_qubit_steady_state`](#driven_qubit_steady_state)
- [`effective_hamiltonian`](#effective_hamiltonian)
- [`error_kind`](#error_kind)
- [`error_kind_name`](#error_kind_name)
- [`evolve_adaptive`](#evolve_adaptive)
- [`evolve_exact`](#evolve_exact)
- [`evolve_rk4`](#evolve_rk4)
- [`evolve_rk4_driven`](#evolve_rk4_driven)
- [`expectation`](#expectation)
- [`hermitian_eigensystem`](#hermitian_eigensystem)
- [`hermitian_eigenvalues`](#hermitian_eigenvalues)
- [`hermiticity_defect`](#hermiticity_defect)
- [`jump_probabilities`](#jump_probabilities)
- [`jump_trajectory`](#jump_trajectory)
- [`lindblad_rhs`](#lindblad_rhs)
- [`liouvillian`](#liouvillian)
- [`no_jump_evolve`](#no_jump_evolve)
- [`normalize_ket`](#normalize_ket)
- [`number_operator`](#number_operator)
- [`propagator`](#propagator)
- [`purity_of`](#purity_of)
- [`qubit_relaxation`](#qubit_relaxation)
- [`qubit_thermal_relaxation`](#qubit_thermal_relaxation)
- [`spin_lower`](#spin_lower)
- [`spin_raise`](#spin_raise)
- [`spin_x`](#spin_x)
- [`spin_y`](#spin_y)
- [`spin_z`](#spin_z)
- [`state_fidelity`](#state_fidelity)
- [`steady_state`](#steady_state)
- [`thermal_state`](#thermal_state)
- [`trace_distance`](#trace_distance)
- [`trace_of`](#trace_of)
- [`two_time_correlation`](#two_time_correlation)
- [`version`](#version)
- [`von_neumann_entropy`](#von_neumann_entropy)

### `apply_jump`

**In plain words:** Gives the state right after one loss channel fired.

- **Call:** `ricemath.lindblad.apply_jump(d, h, jumps, rates, which, psi, out)`; with `single` arguments the call uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `double` or `single` real scalar | none | Number of levels | Integer from 1 to 16. |
  | `h` | `double` or `single` complex array | rad per time | Energy matrix | d-by-d; finite and Hermitian. |
  | `jumps` | `double` or `single` complex array | none | Loss matrices, one block per rate | d-by-d-by-k, or k*d*d entries row by row; all finite. |
  | `rates` | `double` or `single` real array | 1 per time | Rate of each loss matrix | k entries, finite and nonnegative. Use [] with no loss matrices. |
  | `which` | `double` or `single` real scalar | none | Loss channel index | Integer from 0 to k-1. The first channel is 0. |
  | `psi` | `double` or `single` complex array | none | State vector | d entries, finite. |
  | `out` | `double` or `single` complex array | result unit below | Room for the result | d-by-1. |
- **Result:** Unit: none. A complex d-by-1 array, in the precision of the inputs. `out` holds the new vector with length 1.
- **Errors:** identifier `ricemath:lindblad:invalid_input` or `ricemath:lindblad:no_value`. Cause: `which` is too large; `psi` is not finite; `out` is too short; the channel gives the zero vector. Correct the input that the message names. Catch it with `try ... catch err, disp(err.identifier), end`.
- **Example:**

  ```matlab
  value = ricemath.lindblad.apply_jump(2, zeros(2), [0, 1; 0, 0], 1, 0, [0; 1], zeros(2, 1));
  fprintf('real:'); fprintf(' %.12g', real(reshape(value.', [], 1))); fprintf('\n');
  fprintf('imag:'); fprintf(' %.12g', imag(reshape(value.', [], 1))); fprintf('\n');
  ```

  ```text
  real: 1 0
  imag: 0 0
  ```
- **Method:** It applies the jump matrix and scales the result to length 1.

### `bloch_state`

**In plain words:** Turns three ball coordinates into a qubit state. It is the reverse of `bloch_vector`.

- **Call:** `ricemath.lindblad.bloch_state(x, y, z, out)`; with `single` arguments the call uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` or `single` real scalar or array | none | Bloch x coordinate | Finite. |
  | `y` | `double` or `single` real scalar or array | none | Bloch y coordinate | Finite. |
  | `z` | `double` or `single` real scalar or array | none | Bloch z coordinate | Finite. |
  | `out` | `double` or `single` complex array | result unit below | Room for the result | 2-by-2. |
- **Result:** Unit: none. A complex 2-by-2 array, in the precision of the inputs. `out` holds the state.
- **Errors:** identifier `ricemath:lindblad:invalid_input` or `ricemath:lindblad:no_value`. Cause: A coordinate is not finite, or `out` is too short. Correct the input that the message names. Catch it with `try ... catch err, disp(err.identifier), end`.
- **Example:**

  ```matlab
  rho = ricemath.lindblad.bloch_state(0, 0, 1, zeros(2));
  fprintf('%.12g %.12g\n', real(rho(1, 1)), real(rho(2, 2)));
  ```

  ```text
  0 1
  ```
- **Method:** It puts (1-z)/2 and (1+z)/2 on the diagonal and (x + i y)/2 below it.

### `bloch_vector`

**In plain words:** Turns a qubit state into three coordinates on a ball. Use it to draw the state.

- **Call:** `ricemath.lindblad.bloch_vector(rho, out)`; with `single` arguments the call uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rho` | `double` or `single` complex array | none | State matrix | 2-by-2; finite and Hermitian. |
  | `out` | `double` or `single` real array | result unit below | Room for the result | 3-by-1. |
- **Result:** Unit: none. A real 3-by-1 array, in the precision of the inputs. `out` holds x, y and z.
- **Errors:** identifier `ricemath:lindblad:invalid_input` or `ricemath:lindblad:no_value`. Cause: `rho` is not Hermitian or not finite, or `out` is too short. Correct the input that the message names. Catch it with `try ... catch err, disp(err.identifier), end`.
- **Example:**

  ```matlab
  value = ricemath.lindblad.bloch_vector([0, 0; 0, 1], zeros(3, 1));
  fprintf('real:'); fprintf(' %.12g', real(reshape(value.', [], 1))); fprintf('\n');
  fprintf('imag:'); fprintf(' %.12g', imag(reshape(value.', [], 1))); fprintf('\n');
  ```

  ```text
  real: 0 0 1
  imag: 0 0 0
  ```
- **Method:** It takes x = 2 Re r10, y = 2 Im r10 and z = r11 - r00.

### `coherent_ket`

**In plain words:** Builds the state of a mode that acts most like a classical wave. Use it as a start state.

- **Call:** `ricemath.lindblad.coherent_ket(d, alpha, out)`; with `single` arguments the call uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `double` or `single` real scalar | none | Number of levels | Integer from 1 to 16. |
  | `alpha` | `double` or `single` complex scalar | none | Coherent amplitude | Finite; absolute value at most 64. |
  | `out` | `double` or `single` complex array | result unit below | Room for the result | d-by-1. |
- **Result:** Unit: none. A complex d-by-1 array, in the precision of the inputs. `out` holds a vector with length 1.
- **Errors:** identifier `ricemath:lindblad:invalid_input` or `ricemath:lindblad:no_value`. Cause: `d` is 0 or above 16, `alpha` is not finite or larger than 64, or `out` is too short. Correct the input that the message names. Catch it with `try ... catch err, disp(err.identifier), end`.
- **Example:**

  ```matlab
  value = ricemath.lindblad.coherent_ket(2, 1i, zeros(2, 1));
  fprintf('real:'); fprintf(' %.12g', real(reshape(value.', [], 1))); fprintf('\n');
  fprintf('imag:'); fprintf(' %.12g', imag(reshape(value.', [], 1))); fprintf('\n');
  ```

  ```text
  real: 0.707106781187 0
  imag: 0 0.707106781187
  ```
- **Method:** It uses alpha^n / sqrt(n!) and scales the vector to length 1 over the `d` levels.

### `complex_expm`

**In plain words:** Computes e to the power of a matrix times a number. Use it for exact evolution or for your own linear systems.

- **Call:** `ricemath.lindblad.complex_expm(n, a, t, out, work)`; with `single` arguments the call uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `double` or `single` real scalar | none | Matrix dimension | Integer from 1 to 256. |
  | `a` | `double` or `single` complex array | chosen matrix unit | Input matrix | n-by-n; finite. |
  | `t` | `double` or `single` real scalar | inverse unit of a | Elapsed time | Finite, any sign. |
  | `out` | `double` or `single` complex array | result unit below | Room for the result | n-by-n. |
  | `work` | `double` or `single` complex array | none | Temporary calculation space | At least 2*n*n entries. |
- **Result:** Unit: none. A complex n-by-n array, in the precision of the inputs. `out` holds exp(t a).
- **Errors:** identifier `ricemath:lindblad:invalid_input` or `ricemath:lindblad:no_value`. Cause: `n` is 0 or above 256; `a` or `t` is not finite; a slice is too short; the size of t a or of the result overflows. Correct the input that the message names. Catch it with `try ... catch err, disp(err.identifier), end`.
- **Example:**

  ```matlab
  value = ricemath.lindblad.complex_expm(2, [0, 1; 0, 0], 1, zeros(2), zeros(8, 1));
  fprintf('real:'); fprintf(' %.12g', real(reshape(value.', [], 1))); fprintf('\n');
  fprintf('imag:'); fprintf(' %.12g', imag(reshape(value.', [], 1))); fprintf('\n');
  ```

  ```text
  real: 1 1 0 1
  imag: 0 0 0 0
  ```
- **Method:** It scales the matrix down, sums a Taylor polynomial and squares the result back.

### `correlation_series`

**In plain words:** Does the same for many equally spaced delays. Use it to draw a whole curve.

- **Call:** `ricemath.lindblad.correlation_series(d, h, jumps, rates, a, b, rho, dtau, out, work)`; with `single` arguments the call uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `double` or `single` real scalar | none | Number of levels | Integer from 1 to 16. |
  | `h` | `double` or `single` complex array | rad per time | Energy matrix | d-by-d; finite and Hermitian. |
  | `jumps` | `double` or `single` complex array | none | Loss matrices, one block per rate | d-by-d-by-k, or k*d*d entries row by row; all finite. |
  | `rates` | `double` or `single` real array | 1 per time | Rate of each loss matrix | k entries, finite and nonnegative. Use [] with no loss matrices. |
  | `a` | `double` or `single` complex array | chosen matrix unit | Input matrix | d-by-d, finite. |
  | `b` | `double` or `single` complex array | chosen operator unit | Second operator | d-by-d, finite. |
  | `rho` | `double` or `single` complex array | none | State matrix | d-by-d, finite. |
  | `dtau` | `double` or `single` real scalar | time | Time between samples | Finite and nonnegative. |
  | `out` | `double` or `single` complex array | result unit below | Room for the result | One or more entries; its length is the sample count. |
  | `work` | `double` or `single` complex array | none | Temporary calculation space | At least 4*d^4+2*d*d entries. |
- **Result:** Unit: the unit of a times the unit of b. A complex one entry per requested sample array, in the precision of the inputs. `out[m]` holds C(m times dtau).
- **Errors:** identifier `ricemath:lindblad:invalid_input` or `ricemath:lindblad:no_value`. Cause: An input is not finite; `dtau` is negative; `out` is empty; `work` is too short; the exponential overflows. Correct the input that the message names. Catch it with `try ... catch err, disp(err.identifier), end`.
- **Example:**

  ```matlab
  value = ricemath.lindblad.correlation_series(2, zeros(2), [0, 1; 0, 0], 1, eye(2), eye(2), [0, 0; 0, 1], 0.5, zeros(3, 1), zeros(72, 1));
  fprintf('real:'); fprintf(' %.12g', real(reshape(value.', [], 1))); fprintf('\n');
  fprintf('imag:'); fprintf(' %.12g', imag(reshape(value.', [], 1))); fprintf('\n');
  ```

  ```text
  real: 1 1 1
  imag: 0 0 0
  ```
- **Method:** It computes the propagator for `dtau` once and applies it again for each next delay.

### `create`

**In plain words:** Builds the matrix that adds one quantum to a mode. Use it with `destroy` to build drive terms.

- **Call:** `ricemath.lindblad.create(d, out)`; with `single` arguments the call uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `double` or `single` real scalar | none | Number of levels | Integer from 1 to 16. |
  | `out` | `double` or `single` complex array | result unit below | Room for the result | d-by-d. |
- **Result:** Unit: none. A complex d-by-d array, in the precision of the inputs. `out` holds the matrix, row by row.
- **Errors:** identifier `ricemath:lindblad:invalid_input` or `ricemath:lindblad:no_value`. Cause: `d` is 0 or above 16, or `out` is too short. Correct the input that the message names. Catch it with `try ... catch err, disp(err.identifier), end`.
- **Example:**

  ```matlab
  value = ricemath.lindblad.create(2, zeros(2));
  fprintf('real:'); fprintf(' %.12g', real(reshape(value.', [], 1))); fprintf('\n');
  fprintf('imag:'); fprintf(' %.12g', imag(reshape(value.', [], 1))); fprintf('\n');
  ```

  ```text
  real: 0 0 1 0
  imag: 0 0 0 0
  ```
- **Method:** It puts the square root of n on the line just below the diagonal.

### `destroy`

**In plain words:** Builds the matrix that removes one quantum from a mode. Use it as a loss channel or to build other operators.

- **Call:** `ricemath.lindblad.destroy(d, out)`; with `single` arguments the call uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `double` or `single` real scalar | none | Number of levels | Integer from 1 to 16. |
  | `out` | `double` or `single` complex array | result unit below | Room for the result | d-by-d. |
- **Result:** Unit: none. A complex d-by-d array, in the precision of the inputs. `out` holds the matrix, row by row.
- **Errors:** identifier `ricemath:lindblad:invalid_input` or `ricemath:lindblad:no_value`. Cause: `d` is 0 or above 16, or `out` is too short. Correct the input that the message names. Catch it with `try ... catch err, disp(err.identifier), end`.
- **Example:**

  ```matlab
  value = ricemath.lindblad.destroy(2, zeros(2));
  fprintf('real:'); fprintf(' %.12g', real(reshape(value.', [], 1))); fprintf('\n');
  fprintf('imag:'); fprintf(' %.12g', imag(reshape(value.', [], 1))); fprintf('\n');
  ```

  ```text
  real: 0 1 0 0
  imag: 0 0 0 0
  ```
- **Method:** It puts the square root of n on the line just above the diagonal.

### `driven_qubit_steady_state`

**In plain words:** Tells you the state that a qubit reaches under a steady drive with loss.

- **Call:** `ricemath.lindblad.driven_qubit_steady_state(omega_rabi, detuning, gamma1, gamma_phi, out)`; with `single` arguments the call uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `omega_rabi` | `double` or `single` real scalar | 1 per time | Drive frequency | Finite. |
  | `detuning` | `double` or `single` real scalar | 1 per time | Frequency offset | Finite. |
  | `gamma1` | `double` or `single` real scalar | 1 per time | Relaxation rate | Finite and nonnegative. |
  | `gamma_phi` | `double` or `single` real scalar | 1 per time | Dephasing rate | Finite and nonnegative. |
  | `out` | `double` or `single` complex array | result unit below | Room for the result | 2-by-2. |
- **Result:** Unit: none. A complex 2-by-2 array, in the precision of the inputs. `out` holds the steady state.
- **Errors:** identifier `ricemath:lindblad:invalid_input` or `ricemath:lindblad:no_value`. Cause: `gamma1` is 0 or negative; `gamma_phi` is negative; an input is not finite; `out` is too short. Correct the input that the message names. Catch it with `try ... catch err, disp(err.identifier), end`.
- **Example:**

  ```matlab
  value = ricemath.lindblad.driven_qubit_steady_state(1, 0, 1, 0, zeros(2));
  fprintf('real:'); fprintf(' %.12g', real(reshape(value.', [], 1))); fprintf('\n');
  fprintf('imag:'); fprintf(' %.12g', imag(reshape(value.', [], 1))); fprintf('\n');
  ```

  ```text
  real: 0.666666666667 -0 -0 0.333333333333
  imag: 0 0.333333333333 -0.333333333333 0
  ```
- **Method:** It uses the closed solution of the optical Bloch equations.

### `effective_hamiltonian`

**In plain words:** Gives the energy matrix with the losses added as a decay. Use it for quantum jump work.

- **Call:** `ricemath.lindblad.effective_hamiltonian(d, h, jumps, rates, out)`; with `single` arguments the call uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `double` or `single` real scalar | none | Number of levels | Integer from 1 to 16. |
  | `h` | `double` or `single` complex array | rad per time | Energy matrix | d-by-d; finite and Hermitian. |
  | `jumps` | `double` or `single` complex array | none | Loss matrices, one block per rate | d-by-d-by-k, or k*d*d entries row by row; all finite. |
  | `rates` | `double` or `single` real array | 1 per time | Rate of each loss matrix | k entries, finite and nonnegative. Use [] with no loss matrices. |
  | `out` | `double` or `single` complex array | result unit below | Room for the result | d-by-d. |
- **Result:** Unit: 1 per time, with hbar = 1. A complex d-by-d array, in the precision of the inputs. The effective energy matrix (not Hermitian when a rate is above 0).
- **Errors:** identifier `ricemath:lindblad:invalid_input` or `ricemath:lindblad:no_value`. Cause: `out` is too short. Correct the input that the message names. Catch it with `try ... catch err, disp(err.identifier), end`.
- **Example:**

  ```matlab
  value = ricemath.lindblad.effective_hamiltonian(2, zeros(2), [0, 1; 0, 0], 1, zeros(2));
  fprintf('real:'); fprintf(' %.12g', real(reshape(value.', [], 1))); fprintf('\n');
  fprintf('imag:'); fprintf(' %.12g', imag(reshape(value.', [], 1))); fprintf('\n');
  ```

  ```text
  real: 0 0 0 0
  imag: 0 -0 0 -0.5
  ```
- **Method:** It subtracts half of i times each rate times jump-dagger-jump from the energy matrix.

### `error_kind`

**In plain words:** Turns an error code of the library into its kind number.

- **Call:** `ricemath.lindblad.error_kind(code)`; with `single` arguments the call uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `code` | int32, double or single scalar | none | Status code | Finite integer in the int32 range. |
- **Result:** Unit: none. A real scalar, in the precision of the inputs. 
- **Errors:** identifier `ricemath:lindblad:invalid_input` or `ricemath:lindblad:no_value`. Cause: It fails when the C library gives an error. Correct the input that the message names. Catch it with `try ... catch err, disp(err.identifier), end`.
- **Example:**

  ```matlab
  value = ricemath.lindblad.error_kind(257);
  fprintf('real:'); fprintf(' %.12g', real(reshape(value.', [], 1))); fprintf('\n');
  ```

  ```text
  real: 1
  ```
- **Method:** It calls the C library and returns the value.

### `error_kind_name`

**In plain words:** Turns an error code of the library into its kind name.

- **Call:** `ricemath.lindblad.error_kind_name(code)`; with `single` arguments the call uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `code` | int32, double or single scalar | none | Status code | Finite integer in the int32 range. |
- **Result:** 
- **Errors:** identifier `ricemath:lindblad:invalid_input` or `ricemath:lindblad:no_value`. Cause: It fails when the C library gives an error. Correct the input that the message names. Catch it with `try ... catch err, disp(err.identifier), end`.
- **Example:**

  ```matlab
  fprintf('%s\n', ricemath.lindblad.error_kind_name(257));
  ```

  ```text
  invalid_input
  ```
- **Method:** It calls the C library and returns the value.

### `evolve_adaptive`

**In plain words:** Gives the state after a time t, and picks the step size for you to meet an error limit. Use it when you do not know a good step size.

- **Call:** `ricemath.lindblad.evolve_adaptive(d, h, jumps, rates, rho0, t, tol, out, work)`; with `single` arguments the call uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `double` or `single` real scalar | none | Number of levels | Integer from 1 to 16. |
  | `h` | `double` or `single` complex array | rad per time | Energy matrix | d-by-d; finite and Hermitian. |
  | `jumps` | `double` or `single` complex array | none | Loss matrices, one block per rate | d-by-d-by-k, or k*d*d entries row by row; all finite. |
  | `rates` | `double` or `single` real array | 1 per time | Rate of each loss matrix | k entries, finite and nonnegative. Use [] with no loss matrices. |
  | `rho0` | `double` or `single` complex array | none | Initial state matrix | d-by-d, finite. |
  | `t` | `double` or `single` real scalar | time | Elapsed time | Finite and nonnegative. |
  | `tol` | `double` or `single` real scalar | none | Local error limit | 64*eps to 1/16; eps is the precision of this call. |
  | `out` | `double` or `single` complex array | result unit below | Room for the result | d-by-d. |
  | `work` | `double` or `single` complex array | none | Temporary calculation space | At least 12*d*d entries. |
- **Result:** Unit: none. A complex d-by-d array, in the precision of the inputs. MATLAB output: out, steps. `out` holds the state at time t. The function returns the number of accepted steps.
- **Errors:** identifier `ricemath:lindblad:invalid_input` or `ricemath:lindblad:no_value`. Cause: `t` is negative; `tol` is out of range; `rho0` is not finite; a slice is too short; the method needs more than 100000 attempts. Correct the input that the message names. Catch it with `try ... catch err, disp(err.identifier), end`.
- **Example:**

  ```matlab
  [value, steps] = ricemath.lindblad.evolve_adaptive(2, zeros(2), [0, 1; 0, 0], 1, [0, 0; 0, 1], 1, 1e-6, zeros(2), zeros(48, 1));
  fprintf('real:'); fprintf(' %.12g', real(reshape(value.', [], 1))); fprintf('\n');
  fprintf('imag:'); fprintf(' %.12g', imag(reshape(value.', [], 1))); fprintf('\n');
  fprintf('steps:'); fprintf(' %.12g', steps(:)); fprintf('\n');
  ```

  ```text
  real: 0.632120466222 0 0 0.367879533778
  imag: 0 0 0 0
  steps: 6
  ```
- **Method:** It uses the Dormand-Prince 5(4) pair and changes the step size from the error estimate.

### `evolve_exact`

**In plain words:** Gives the state after a time t, with no step error. Use it for small systems when you want the best answer.

- **Call:** `ricemath.lindblad.evolve_exact(d, h, jumps, rates, rho0, t, out, work)`; with `single` arguments the call uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `double` or `single` real scalar | none | Number of levels | Integer from 1 to 16. |
  | `h` | `double` or `single` complex array | rad per time | Energy matrix | d-by-d; finite and Hermitian. |
  | `jumps` | `double` or `single` complex array | none | Loss matrices, one block per rate | d-by-d-by-k, or k*d*d entries row by row; all finite. |
  | `rates` | `double` or `single` real array | 1 per time | Rate of each loss matrix | k entries, finite and nonnegative. Use [] with no loss matrices. |
  | `rho0` | `double` or `single` complex array | none | Initial state matrix | d-by-d, finite. |
  | `t` | `double` or `single` real scalar | time | Elapsed time | Finite. |
  | `out` | `double` or `single` complex array | result unit below | Room for the result | d-by-d. |
  | `work` | `double` or `single` complex array | none | Temporary calculation space | At least 4*d^4 entries. |
- **Result:** Unit: none. A complex d-by-d array, in the precision of the inputs. `out` holds the state at time t.
- **Errors:** identifier `ricemath:lindblad:invalid_input` or `ricemath:lindblad:no_value`. Cause: `rho0` or `t` is not finite; a slice is too short; the result overflows. Correct the input that the message names. Catch it with `try ... catch err, disp(err.identifier), end`.
- **Example:**

  ```matlab
  value = ricemath.lindblad.evolve_exact(2, zeros(2), [0, 1; 0, 0], 1, [0, 0; 0, 1], 1, zeros(2), zeros(64, 1));
  fprintf('real:'); fprintf(' %.12g', real(reshape(value.', [], 1))); fprintf('\n');
  fprintf('imag:'); fprintf(' %.12g', imag(reshape(value.', [], 1))); fprintf('\n');
  ```

  ```text
  real: 0.632120558829 0 0 0.367879441171
  imag: 0 0 0 0
  ```
- **Method:** It applies the propagator to the start state.

### `evolve_rk4`

**In plain words:** Gives the state after a time t, by a fixed number of equal steps. Use it when you want a fast, simple answer and know the step size is small enough.

- **Call:** `ricemath.lindblad.evolve_rk4(d, h, jumps, rates, rho0, t, steps, out, work)`; with `single` arguments the call uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `double` or `single` real scalar | none | Number of levels | Integer from 1 to 16. |
  | `h` | `double` or `single` complex array | rad per time | Energy matrix | d-by-d; finite and Hermitian. |
  | `jumps` | `double` or `single` complex array | none | Loss matrices, one block per rate | d-by-d-by-k, or k*d*d entries row by row; all finite. |
  | `rates` | `double` or `single` real array | 1 per time | Rate of each loss matrix | k entries, finite and nonnegative. Use [] with no loss matrices. |
  | `rho0` | `double` or `single` complex array | none | Initial state matrix | d-by-d, finite. |
  | `t` | `double` or `single` real scalar | time | Elapsed time | Finite. |
  | `steps` | `double` or `single` real scalar | none | Number of equal steps | Integer from 1 to 1048576. |
  | `out` | `double` or `single` complex array | result unit below | Room for the result | d-by-d. |
  | `work` | `double` or `single` complex array | none | Temporary calculation space | At least 5*d*d entries. |
- **Result:** Unit: none. A complex d-by-d array, in the precision of the inputs. `out` holds the state at time t.
- **Errors:** identifier `ricemath:lindblad:invalid_input` or `ricemath:lindblad:no_value`. Cause: `rho0` or `t` is not finite; `steps` is 0 or above 1048576; a slice is too short. Correct the input that the message names. Catch it with `try ... catch err, disp(err.identifier), end`.
- **Example:**

  ```matlab
  value = ricemath.lindblad.evolve_rk4(2, zeros(2), [0, 1; 0, 0], 1, [0, 0; 0, 1], 1, 16, zeros(2), zeros(20, 1));
  fprintf('real:'); fprintf(' %.12g', real(reshape(value.', [], 1))); fprintf('\n');
  fprintf('imag:'); fprintf(' %.12g', imag(reshape(value.', [], 1))); fprintf('\n');
  ```

  ```text
  real: 0.632120509547 0 0 0.367879490453
  imag: 0 0 0 0
  ```
- **Method:** It uses the classical fourth-order Runge-Kutta method.

### `evolve_rk4_driven`

**In plain words:** Does the same as `evolve_rk4`, but the energy changes with a cosine drive. Use it for a system under a periodic field.

- **Call:** `ricemath.lindblad.evolve_rk4_driven(d, h, jumps, rates, h1, omega, rho0, t, steps, out, work)`; with `single` arguments the call uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `double` or `single` real scalar | none | Number of levels | Integer from 1 to 16. |
  | `h` | `double` or `single` complex array | rad per time | Energy matrix | d-by-d; finite and Hermitian. |
  | `jumps` | `double` or `single` complex array | none | Loss matrices, one block per rate | d-by-d-by-k, or k*d*d entries row by row; all finite. |
  | `rates` | `double` or `single` real array | 1 per time | Rate of each loss matrix | k entries, finite and nonnegative. Use [] with no loss matrices. |
  | `h1` | `double` or `single` complex array | rad per time | Drive energy matrix | d-by-d; finite and Hermitian. |
  | `omega` | `double` or `single` real scalar | 1 per time | Angular frequency | Finite. |
  | `rho0` | `double` or `single` complex array | none | Initial state matrix | d-by-d, finite. |
  | `t` | `double` or `single` real scalar | time | Elapsed time | Finite. |
  | `steps` | `double` or `single` real scalar | none | Number of equal steps | Integer from 1 to 1048576. |
  | `out` | `double` or `single` complex array | result unit below | Room for the result | d-by-d. |
  | `work` | `double` or `single` complex array | none | Temporary calculation space | At least 5*d*d entries. |
- **Result:** Unit: none. A complex d-by-d array, in the precision of the inputs. `out` holds the state at time t.
- **Errors:** identifier `ricemath:lindblad:invalid_input` or `ricemath:lindblad:no_value`. Cause: `h1` is not Hermitian; `omega`, `rho0` or `t` is not finite; `steps` is out of range; a slice is too short. Correct the input that the message names. Catch it with `try ... catch err, disp(err.identifier), end`.
- **Example:**

  ```matlab
  value = ricemath.lindblad.evolve_rk4_driven(2, zeros(2), [0, 1; 0, 0], 1, zeros(2), 1, [0, 0; 0, 1], 1, 16, zeros(2), zeros(20, 1));
  fprintf('real:'); fprintf(' %.12g', real(reshape(value.', [], 1))); fprintf('\n');
  fprintf('imag:'); fprintf(' %.12g', imag(reshape(value.', [], 1))); fprintf('\n');
  ```

  ```text
  real: 0.632120509547 0 0 0.367879490453
  imag: 0 0 0 0
  ```
- **Method:** It uses the fourth-order Runge-Kutta method with the energy H + cos(omega s) H1.

### `expectation`

**In plain words:** Tells you the average value that a measurement gives on a state. Use it to read out a number such as the mean energy.

- **Call:** `ricemath.lindblad.expectation(d, op, rho)`; with `single` arguments the call uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `double` or `single` real scalar | none | Number of levels | Integer from 1 to 16. |
  | `op` | `double` or `single` complex array | chosen measurement unit | Measured operator | d-by-d, finite. |
  | `rho` | `double` or `single` complex array | none | State matrix | d-by-d, finite. |
- **Result:** Unit: the unit of op. A complex scalar, in the precision of the inputs. One complex number, Tr(op rho). For a Hermitian `op` the imaginary part is near 0.
- **Errors:** identifier `ricemath:lindblad:invalid_input` or `ricemath:lindblad:no_value`. Cause: `d` is 0 or above 16, or an entry is NaN or infinite. Correct the input that the message names. Catch it with `try ... catch err, disp(err.identifier), end`.
- **Example:**

  ```matlab
  rho = ricemath.lindblad.thermal_state(2, 0.5, zeros(2));
  sz = ricemath.lindblad.spin_z(2, zeros(2));
  fprintf('%.12g\n', real(ricemath.lindblad.expectation(2, sz, rho)));
  ```

  ```text
  -0.25
  ```
- **Method:** It sums op[i][j] times rho[j][i].

### `hermitian_eigensystem`

**In plain words:** Gives the eigenvalues and the matching eigenvectors of a Hermitian matrix. Use it when you need the directions too.

- **Call:** `ricemath.lindblad.hermitian_eigensystem(d, a, work, values, vectors)`; with `single` arguments the call uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `double` or `single` real scalar | none | Number of levels | Integer from 1 to 16. |
  | `a` | `double` or `single` complex array | chosen matrix unit | Input matrix | d-by-d, finite Must be Hermitian. |
  | `work` | `double` or `single` complex array | none | Temporary calculation space | At least d*d entries. |
  | `values` | `double` or `single` real array | unit of a | Room for eigenvalues | d entries. |
  | `vectors` | `double` or `single` complex array | none | Room for eigenvectors | d-by-d; each column is one vector. |
- **Result:** Unit: the unit of the input matrix. A complex d-by-d array, in the precision of the inputs. MATLAB output: values, vectors. `values` in rising order; column k of `vectors` belongs to value k.
- **Errors:** identifier `ricemath:lindblad:invalid_input` or `ricemath:lindblad:no_value`. Cause: The same causes as `hermitian_eigenvalues`, or `vectors` is too short. Correct the input that the message names. Catch it with `try ... catch err, disp(err.identifier), end`.
- **Example:**

  ```matlab
  [value, vectors] = ricemath.lindblad.hermitian_eigensystem(2, diag([0.25, 0.75]), zeros(8, 1), zeros(2, 1), zeros(2));
  fprintf('real:'); fprintf(' %.12g', real(reshape(value.', [], 1))); fprintf('\n');
  fprintf('imag:'); fprintf(' %.12g', imag(reshape(value.', [], 1))); fprintf('\n');
  fprintf('vectors:'); fprintf(' %.12g', vectors(:)); fprintf('\n');
  ```

  ```text
  real: 0.25 0.75
  imag: 0 0
  vectors: 1 0 0 1
  ```
- **Method:** It uses the cyclic Jacobi method and keeps the rotations.

### `hermitian_eigenvalues`

**In plain words:** Gives the basic energy-like numbers of a Hermitian matrix, smallest first. Use it to see the spectrum.

- **Call:** `ricemath.lindblad.hermitian_eigenvalues(d, a, out, work)`; with `single` arguments the call uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `double` or `single` real scalar | none | Number of levels | Integer from 1 to 16. |
  | `a` | `double` or `single` complex array | chosen matrix unit | Input matrix | d-by-d, finite Must be Hermitian. |
  | `out` | `double` or `single` real array | result unit below | Room for the result | d-by-1. |
  | `work` | `double` or `single` complex array | none | Temporary calculation space | At least d*d entries. |
- **Result:** Unit: the unit of the input matrix. A real d-by-1 array, in the precision of the inputs. `out` holds the eigenvalues in rising order.
- **Errors:** identifier `ricemath:lindblad:invalid_input` or `ricemath:lindblad:no_value`. Cause: `d` is 0 or above 16; `a` is not Hermitian or has a NaN or infinite entry; a slice is too short; the method does not converge. Correct the input that the message names. Catch it with `try ... catch err, disp(err.identifier), end`.
- **Example:**

  ```matlab
  value = ricemath.lindblad.hermitian_eigenvalues(2, diag([0.25, 0.75]), zeros(2, 1), zeros(8, 1));
  fprintf('real:'); fprintf(' %.12g', real(reshape(value.', [], 1))); fprintf('\n');
  ```

  ```text
  real: 0.25 0.75
  ```
- **Method:** It uses the cyclic Jacobi method with at most 64 sweeps.

### `hermiticity_defect`

**In plain words:** Tells you how far a matrix is from being Hermitian. Use it to find rounding damage in a state.

- **Call:** `ricemath.lindblad.hermiticity_defect(d, a)`; with `single` arguments the call uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `double` or `single` real scalar | none | Number of levels | Integer from 1 to 16. |
  | `a` | `double` or `single` complex array | chosen matrix unit | Input matrix | d-by-d, finite. |
- **Result:** Unit: the unit of the input matrix. A real scalar, in the precision of the inputs. A real number at least 0; 0 means Hermitian.
- **Errors:** identifier `ricemath:lindblad:invalid_input` or `ricemath:lindblad:no_value`. Cause: `d` is 0 or above 16, or an entry is NaN or infinite. Correct the input that the message names. Catch it with `try ... catch err, disp(err.identifier), end`.
- **Example:**

  ```matlab
  a = ricemath.lindblad.spin_y(2, zeros(2));
  fprintf('%.12g\n', real(ricemath.lindblad.hermiticity_defect(2, a)));
  ```

  ```text
  0
  ```
- **Method:** It takes the largest size of a[i][j] minus the conjugate of a[j][i].

### `jump_probabilities`

**In plain words:** Tells you how likely each loss channel is to fire now.

- **Call:** `ricemath.lindblad.jump_probabilities(d, h, jumps, rates, psi, out)`; with `single` arguments the call uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `double` or `single` real scalar | none | Number of levels | Integer from 1 to 16. |
  | `h` | `double` or `single` complex array | rad per time | Energy matrix | d-by-d; finite and Hermitian. |
  | `jumps` | `double` or `single` complex array | none | Loss matrices, one block per rate | d-by-d-by-k, or k*d*d entries row by row; all finite. |
  | `rates` | `double` or `single` real array | 1 per time | Rate of each loss matrix | k entries, finite and nonnegative. Use [] with no loss matrices. |
  | `psi` | `double` or `single` complex array | none | State vector | d entries, finite. |
  | `out` | `double` or `single` real array | result unit below | Room for the result | k real entries, one per rate. |
- **Result:** Unit: 1 per time for a unit vector. A real d-by-d array, in the precision of the inputs. MATLAB output: out, total rate. `out[k]` is the rate of channel k, in 1 per unit time. The function returns the total.
- **Errors:** identifier `ricemath:lindblad:invalid_input` or `ricemath:lindblad:no_value`. Cause: `psi` is not finite, or `out` is too short. Correct the input that the message names. Catch it with `try ... catch err, disp(err.identifier), end`.
- **Example:**

  ```matlab
  [value, total] = ricemath.lindblad.jump_probabilities(2, zeros(2), [0, 1; 0, 0], 1, [0; 1], zeros(1, 1));
  fprintf('real:'); fprintf(' %.12g', real(reshape(value.', [], 1))); fprintf('\n');
  fprintf('imag:'); fprintf(' %.12g', imag(reshape(value.', [], 1))); fprintf('\n');
  fprintf('total:'); fprintf(' %.12g', total(:)); fprintf('\n');
  ```

  ```text
  real: 1
  imag: 0
  total: 1
  ```
- **Method:** It takes rate k times the squared length of jump matrix k applied to `psi`.

### `jump_trajectory`

**In plain words:** Follows one random history of the system up to time t. You give the random numbers.

- **Call:** `ricemath.lindblad.jump_trajectory(d, h, jumps, rates, psi0, t, uniforms, out, work)`; with `single` arguments the call uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `double` or `single` real scalar | none | Number of levels | Integer from 1 to 16. |
  | `h` | `double` or `single` complex array | rad per time | Energy matrix | d-by-d; finite and Hermitian. |
  | `jumps` | `double` or `single` complex array | none | Loss matrices, one block per rate | d-by-d-by-k, or k*d*d entries row by row; all finite. |
  | `rates` | `double` or `single` real array | 1 per time | Rate of each loss matrix | k entries, finite and nonnegative. Use [] with no loss matrices. |
  | `psi0` | `double` or `single` complex array | none | Initial state vector | d entries, finite and not all zero. |
  | `t` | `double` or `single` real scalar | time | Elapsed time | Finite and nonnegative. |
  | `uniforms` | `double` or `single` real array | none | Random numbers supplied by the caller | Each in [0,1); supply enough for all jumps. |
  | `out` | `double` or `single` complex array | result unit below | Room for the result | d-by-1. |
  | `work` | `double` or `single` complex array | none | Temporary calculation space | At least 5*d*d entries. |
- **Result:** Unit: none. A complex d-by-1 array, in the precision of the inputs. MATLAB output: out, count. `out` holds the vector at time t, with length 1. The function returns the number of jumps.
- **Errors:** identifier `ricemath:lindblad:invalid_input` or `ricemath:lindblad:no_value`. Cause: An input is not valid; a slice is too short; `psi0` is the zero vector; the random numbers run out; there are more than 4096 jumps. Correct the input that the message names. Catch it with `try ... catch err, disp(err.identifier), end`.
- **Example:**

  ```matlab
  [value, count] = ricemath.lindblad.jump_trajectory(2, zeros(2), [0, 1; 0, 0], 1, [0; 1], 0.25, [0.5; 0.5; 0.5], zeros(2, 1), zeros(20, 1));
  fprintf('real:'); fprintf(' %.12g', real(reshape(value.', [], 1))); fprintf('\n');
  fprintf('imag:'); fprintf(' %.12g', imag(reshape(value.', [], 1))); fprintf('\n');
  fprintf('count:'); fprintf(' %.12g', count(:)); fprintf('\n');
  ```

  ```text
  real: 0 1
  imag: 0 0
  count: 0
  ```
- **Method:** It finds each waiting time by bisection and picks the channel from the second random number.

### `lindblad_rhs`

**In plain words:** Tells you how fast each entry of a state changes right now. Use it when you write your own time-step loop.

- **Call:** `ricemath.lindblad.lindblad_rhs(d, h, jumps, rates, rho, out, work)`; with `single` arguments the call uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `double` or `single` real scalar | none | Number of levels | Integer from 1 to 16. |
  | `h` | `double` or `single` complex array | rad per time | Energy matrix | d-by-d; finite and Hermitian. |
  | `jumps` | `double` or `single` complex array | none | Loss matrices, one block per rate | d-by-d-by-k, or k*d*d entries row by row; all finite. |
  | `rates` | `double` or `single` real array | 1 per time | Rate of each loss matrix | k entries, finite and nonnegative. Use [] with no loss matrices. |
  | `rho` | `double` or `single` complex array | none | State matrix | d-by-d, finite. |
  | `out` | `double` or `single` complex array | result unit below | Room for the result | d-by-d. |
  | `work` | `double` or `single` complex array | none | Temporary calculation space | At least 2*d*d entries. |
- **Result:** Unit: 1 per time. A complex d-by-d array, in the precision of the inputs. `out` holds the rate of change of `rho`, per unit time.
- **Errors:** identifier `ricemath:lindblad:invalid_input` or `ricemath:lindblad:no_value`. Cause: An input has a NaN or infinite entry, or `out` or `work` is too short. Correct the input that the message names. Catch it with `try ... catch err, disp(err.identifier), end`.
- **Example:**

  ```matlab
  value = ricemath.lindblad.lindblad_rhs(2, zeros(2), [0, 1; 0, 0], 1, [0, 0; 0, 1], zeros(2), zeros(8, 1));
  fprintf('real:'); fprintf(' %.12g', real(reshape(value.', [], 1))); fprintf('\n');
  fprintf('imag:'); fprintf(' %.12g', imag(reshape(value.', [], 1))); fprintf('\n');
  ```

  ```text
  real: 1 0 0 -1
  imag: 0 0 0 0
  ```
- **Method:** It adds the energy term and one loss term for each jump matrix.

### `liouvillian`

**In plain words:** Builds one big matrix that does the same job as the rule above. Use it when you want to study the rule with linear algebra.

- **Call:** `ricemath.lindblad.liouvillian(d, h, jumps, rates, out, work)`; with `single` arguments the call uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `double` or `single` real scalar | none | Number of levels | Integer from 1 to 16. |
  | `h` | `double` or `single` complex array | rad per time | Energy matrix | d-by-d; finite and Hermitian. |
  | `jumps` | `double` or `single` complex array | none | Loss matrices, one block per rate | d-by-d-by-k, or k*d*d entries row by row; all finite. |
  | `rates` | `double` or `single` real array | 1 per time | Rate of each loss matrix | k entries, finite and nonnegative. Use [] with no loss matrices. |
  | `out` | `double` or `single` complex array | result unit below | Room for the result | d*d-by-d*d. |
  | `work` | `double` or `single` complex array | none | Temporary calculation space | At least d*d entries. |
- **Result:** Unit: 1 per time, with hbar = 1. A complex d*d-by-d*d array, in the precision of the inputs. The Liouvillian matrix, row by row, for the row-by-row layout of the state.
- **Errors:** identifier `ricemath:lindblad:invalid_input` or `ricemath:lindblad:no_value`. Cause: `out` or `work` is too short. Correct the input that the message names. Catch it with `try ... catch err, disp(err.identifier), end`.
- **Example:**

  ```matlab
  value = ricemath.lindblad.liouvillian(2, zeros(2), [0, 1; 0, 0], 1, zeros(4), zeros(4, 1));
  fprintf('real:'); fprintf(' %.12g', real(reshape(value.', [], 1))); fprintf('\n');
  fprintf('imag:'); fprintf(' %.12g', imag(reshape(value.', [], 1))); fprintf('\n');
  ```

  ```text
  real: 0 0 0 1 0 -0.5 0 0 0 0 -0.5 0 0 0 0 -1
  imag: 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0
  ```
- **Method:** It sums the Kronecker products (see Words to know) of the energy and jump matrices.

### `no_jump_evolve`

**In plain words:** Tells you how a state evolves while no jump happens, and how likely that is.

- **Call:** `ricemath.lindblad.no_jump_evolve(d, h, jumps, rates, psi, t, out, work)`; with `single` arguments the call uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `double` or `single` real scalar | none | Number of levels | Integer from 1 to 16. |
  | `h` | `double` or `single` complex array | rad per time | Energy matrix | d-by-d; finite and Hermitian. |
  | `jumps` | `double` or `single` complex array | none | Loss matrices, one block per rate | d-by-d-by-k, or k*d*d entries row by row; all finite. |
  | `rates` | `double` or `single` real array | 1 per time | Rate of each loss matrix | k entries, finite and nonnegative. Use [] with no loss matrices. |
  | `psi` | `double` or `single` complex array | none | State vector | d entries, finite. |
  | `t` | `double` or `single` real scalar | time | Elapsed time | Finite and nonnegative. |
  | `out` | `double` or `single` complex array | result unit below | Room for the result | d-by-1. |
  | `work` | `double` or `single` complex array | none | Temporary calculation space | At least 4*d*d entries. |
- **Result:** Unit: none. A complex d-by-1 array, in the precision of the inputs. MATLAB output: out, survival. `out` holds the vector, not scaled. The function returns its squared length: the chance of no jump up to time t.
- **Errors:** identifier `ricemath:lindblad:invalid_input` or `ricemath:lindblad:no_value`. Cause: `psi` or `t` is not finite; `t` is negative; a slice is too short. Correct the input that the message names. Catch it with `try ... catch err, disp(err.identifier), end`.
- **Example:**

  ```matlab
  [value, survival] = ricemath.lindblad.no_jump_evolve(2, zeros(2), [0, 1; 0, 0], 1, [0; 1], 1, zeros(2, 1), zeros(16, 1));
  fprintf('real:'); fprintf(' %.12g', real(reshape(value.', [], 1))); fprintf('\n');
  fprintf('imag:'); fprintf(' %.12g', imag(reshape(value.', [], 1))); fprintf('\n');
  fprintf('survival:'); fprintf(' %.12g', survival(:)); fprintf('\n');
  ```

  ```text
  real: 0 0.606530659713
  imag: 0 0
  survival: 0.367879441171
  ```
- **Method:** It applies exp(-i H_eff t) to the vector.

### `normalize_ket`

**In plain words:** Scales a state vector so its length is 1.

- **Call:** `ricemath.lindblad.normalize_ket(d, psi, out)`; with `single` arguments the call uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `double` or `single` real scalar | none | Number of levels | Integer from 1 to 16. |
  | `psi` | `double` or `single` complex array | none | State vector | d entries, finite. |
  | `out` | `double` or `single` complex array | result unit below | Room for the result | d-by-1. |
- **Result:** Unit: none. A complex d-by-1 array, in the precision of the inputs. MATLAB output: out, norm. `out` holds the scaled vector. The function returns the old length.
- **Errors:** identifier `ricemath:lindblad:invalid_input` or `ricemath:lindblad:no_value`. Cause: `d` is out of range; `psi` is not finite; `out` is too short; `psi` is the zero vector. Correct the input that the message names. Catch it with `try ... catch err, disp(err.identifier), end`.
- **Example:**

  ```matlab
  [value, norm] = ricemath.lindblad.normalize_ket(2, [3; 4i], zeros(2, 1));
  fprintf('real:'); fprintf(' %.12g', real(reshape(value.', [], 1))); fprintf('\n');
  fprintf('imag:'); fprintf(' %.12g', imag(reshape(value.', [], 1))); fprintf('\n');
  fprintf('norm:'); fprintf(' %.12g', norm(:)); fprintf('\n');
  ```

  ```text
  real: 0.6 0
  imag: 0 0.8
  norm: 5
  ```
- **Method:** It divides the vector by its length.

### `number_operator`

**In plain words:** Builds the matrix that counts the quanta. Use it to read the mean number of quanta with `expectation`.

- **Call:** `ricemath.lindblad.number_operator(d, out)`; with `single` arguments the call uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `double` or `single` real scalar | none | Number of levels | Integer from 1 to 16. |
  | `out` | `double` or `single` complex array | result unit below | Room for the result | d-by-d. |
- **Result:** Unit: none. A complex d-by-d array, in the precision of the inputs. `out` holds the matrix, row by row.
- **Errors:** identifier `ricemath:lindblad:invalid_input` or `ricemath:lindblad:no_value`. Cause: `d` is 0 or above 16, or `out` is too short. Correct the input that the message names. Catch it with `try ... catch err, disp(err.identifier), end`.
- **Example:**

  ```matlab
  n = ricemath.lindblad.number_operator(3, zeros(3));
  fprintf('%.12g %.12g %.12g\n', real(n(1, 1)), real(n(2, 2)), real(n(3, 3)));
  ```

  ```text
  0 1 2
  ```
- **Method:** It puts 0, 1, 2 and so on on the diagonal.

### `propagator`

**In plain words:** Builds the matrix that moves any state forward by a time t. Use it when you move many states by the same time.

- **Call:** `ricemath.lindblad.propagator(d, h, jumps, rates, t, out, work)`; with `single` arguments the call uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `double` or `single` real scalar | none | Number of levels | Integer from 1 to 16. |
  | `h` | `double` or `single` complex array | rad per time | Energy matrix | d-by-d; finite and Hermitian. |
  | `jumps` | `double` or `single` complex array | none | Loss matrices, one block per rate | d-by-d-by-k, or k*d*d entries row by row; all finite. |
  | `rates` | `double` or `single` real array | 1 per time | Rate of each loss matrix | k entries, finite and nonnegative. Use [] with no loss matrices. |
  | `t` | `double` or `single` real scalar | time | Elapsed time | Finite. |
  | `out` | `double` or `single` complex array | result unit below | Room for the result | d*d-by-d*d. |
  | `work` | `double` or `single` complex array | none | Temporary calculation space | At least 3*d^4 entries. |
- **Result:** Unit: none. A complex d*d-by-d*d array, in the precision of the inputs. The matrix exp(S t) of the Liouvillian S.
- **Errors:** identifier `ricemath:lindblad:invalid_input` or `ricemath:lindblad:no_value`. Cause: `t` is not finite; a slice is too short; the result overflows. Correct the input that the message names. Catch it with `try ... catch err, disp(err.identifier), end`.
- **Example:**

  ```matlab
  value = ricemath.lindblad.propagator(2, zeros(2), [0, 1; 0, 0], 1, 1, zeros(4), zeros(48, 1));
  fprintf('real:'); fprintf(' %.12g', real(reshape(value.', [], 1))); fprintf('\n');
  fprintf('imag:'); fprintf(' %.12g', imag(reshape(value.', [], 1))); fprintf('\n');
  ```

  ```text
  real: 1 0 0 0.632120558829 0 0.606530659713 0 0 0 0 0.606530659713 0 0 0 0 0.367879441171
  imag: 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0
  ```
- **Method:** It takes the matrix exponential of the Liouvillian times t.

### `purity_of`

**In plain words:** Tells you if a state is pure or mixed. 1 means pure; a lower number means more mixed.

- **Call:** `ricemath.lindblad.purity_of(d, rho)`; with `single` arguments the call uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `double` or `single` real scalar | none | Number of levels | Integer from 1 to 16. |
  | `rho` | `double` or `single` complex array | none | State matrix | d-by-d, finite. |
- **Result:** Unit: none. A real scalar, in the precision of the inputs. A real number, 1/d to 1 for a true state.
- **Errors:** identifier `ricemath:lindblad:invalid_input` or `ricemath:lindblad:no_value`. Cause: `d` is 0 or above 16, or an entry is NaN or infinite. Correct the input that the message names. Catch it with `try ... catch err, disp(err.identifier), end`.
- **Example:**

  ```matlab
  rho = ricemath.lindblad.thermal_state(2, 0.5, zeros(2));
  fprintf('%.12g\n', real(ricemath.lindblad.purity_of(2, rho)));
  ```

  ```text
  0.625
  ```
- **Method:** It sums rho[i][j] times rho[j][i] and takes the real part.

### `qubit_relaxation`

**In plain words:** Tells you how a free qubit decays and loses its phase over time.

- **Call:** `ricemath.lindblad.qubit_relaxation(gamma1, gamma_phi, omega, rho0, t, out)`; with `single` arguments the call uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma1` | `double` or `single` real scalar | 1 per time | Relaxation rate | Finite and nonnegative. |
  | `gamma_phi` | `double` or `single` real scalar | 1 per time | Dephasing rate | Finite and nonnegative. |
  | `omega` | `double` or `single` real scalar | 1 per time | Angular frequency | Finite. |
  | `rho0` | `double` or `single` complex array | none | Initial state matrix | 2-by-2; finite and Hermitian Must be Hermitian. |
  | `t` | `double` or `single` real scalar | time | Elapsed time | Finite and nonnegative. |
  | `out` | `double` or `single` complex array | result unit below | Room for the result | 2-by-2. |
- **Result:** Unit: none. A complex 2-by-2 array, in the precision of the inputs. `out` holds the state at time t.
- **Errors:** identifier `ricemath:lindblad:invalid_input` or `ricemath:lindblad:no_value`. Cause: A rate is negative, `omega` or `t` is not finite or negative, `rho0` is not Hermitian, or `out` is too short. Correct the input that the message names. Catch it with `try ... catch err, disp(err.identifier), end`.
- **Example:**

  ```matlab
  rho0 = [0, 0; 0, 1];
  rho1 = ricemath.lindblad.qubit_relaxation(1, 0, 0, rho0, 1, zeros(2));
  fprintf('%.12g\n', real(rho1(2, 2)));
  ```

  ```text
  0.367879441171
  ```
- **Method:** It uses the closed formulas with exp(-gamma1 t) and exp(-gamma2 t).

### `qubit_thermal_relaxation`

**In plain words:** Tells you how a qubit in a warm bath moves to heat balance.

- **Call:** `ricemath.lindblad.qubit_thermal_relaxation(gamma1, nbar, gamma_phi, omega, rho0, t, out)`; with `single` arguments the call uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma1` | `double` or `single` real scalar | 1 per time | Relaxation rate | Finite and nonnegative. |
  | `nbar` | `double` or `single` real scalar | none | Mean occupation | Finite and nonnegative. |
  | `gamma_phi` | `double` or `single` real scalar | 1 per time | Dephasing rate | Finite and nonnegative. |
  | `omega` | `double` or `single` real scalar | 1 per time | Angular frequency | Finite. |
  | `rho0` | `double` or `single` complex array | none | Initial state matrix | 2-by-2; finite and Hermitian Must be Hermitian. |
  | `t` | `double` or `single` real scalar | time | Elapsed time | Finite and nonnegative. |
  | `out` | `double` or `single` complex array | result unit below | Room for the result | 2-by-2. |
- **Result:** Unit: none. A complex 2-by-2 array, in the precision of the inputs. `out` holds the state at time t.
- **Errors:** identifier `ricemath:lindblad:invalid_input` or `ricemath:lindblad:no_value`. Cause: A rate or `nbar` is negative; `omega` or `t` is not finite; `rho0` is not Hermitian; `out` is too short; a result is not finite. Correct the input that the message names. Catch it with `try ... catch err, disp(err.identifier), end`.
- **Example:**

  ```matlab
  value = ricemath.lindblad.qubit_thermal_relaxation(1, 0.5, 0, 0, [0, 0; 0, 1], 1, zeros(2));
  fprintf('real:'); fprintf(' %.12g', real(reshape(value.', [], 1))); fprintf('\n');
  fprintf('imag:'); fprintf(' %.12g', imag(reshape(value.', [], 1))); fprintf('\n');
  ```

  ```text
  real: 0.648498537573 0 0 0.351501462427
  imag: 0 0 0 0
  ```
- **Method:** It uses the closed formulas with the total rate gamma1 (2 nbar + 1).

### `spin_lower`

**In plain words:** Builds the spin matrix that lowers the spin value by one step. Use it as a loss channel for a spin.

- **Call:** `ricemath.lindblad.spin_lower(d, out)`; with `single` arguments the call uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `double` or `single` real scalar | none | Number of levels | Integer from 1 to 16. |
  | `out` | `double` or `single` complex array | result unit below | Room for the result | d-by-d. |
- **Result:** Unit: none. A complex d-by-d array, in the precision of the inputs. `out` holds the matrix, row by row.
- **Errors:** identifier `ricemath:lindblad:invalid_input` or `ricemath:lindblad:no_value`. Cause: `d` is 0 or above 16, or `out` is too short. Correct the input that the message names. Catch it with `try ... catch err, disp(err.identifier), end`.
- **Example:**

  ```matlab
  value = ricemath.lindblad.spin_lower(2, zeros(2));
  fprintf('real:'); fprintf(' %.12g', real(reshape(value.', [], 1))); fprintf('\n');
  fprintf('imag:'); fprintf(' %.12g', imag(reshape(value.', [], 1))); fprintf('\n');
  ```

  ```text
  real: 0 1 0 0
  imag: 0 0 0 0
  ```
- **Method:** It is the transpose of `spin_raise`.

### `spin_raise`

**In plain words:** Builds the spin matrix that raises the spin value by one step. Use it to build `spin_x` and `spin_y`, or as a drive.

- **Call:** `ricemath.lindblad.spin_raise(d, out)`; with `single` arguments the call uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `double` or `single` real scalar | none | Number of levels | Integer from 1 to 16. |
  | `out` | `double` or `single` complex array | result unit below | Room for the result | d-by-d. |
- **Result:** Unit: none. A complex d-by-d array, in the precision of the inputs. `out` holds the matrix, row by row.
- **Errors:** identifier `ricemath:lindblad:invalid_input` or `ricemath:lindblad:no_value`. Cause: `d` is 0 or above 16, or `out` is too short. Correct the input that the message names. Catch it with `try ... catch err, disp(err.identifier), end`.
- **Example:**

  ```matlab
  value = ricemath.lindblad.spin_raise(2, zeros(2));
  fprintf('real:'); fprintf(' %.12g', real(reshape(value.', [], 1))); fprintf('\n');
  fprintf('imag:'); fprintf(' %.12g', imag(reshape(value.', [], 1))); fprintf('\n');
  ```

  ```text
  real: 0 0 1 0
  imag: 0 0 0 0
  ```
- **Method:** It fills the line below the diagonal with sqrt((k+1)(d-1-k)).

### `spin_x`

**In plain words:** Builds the spin matrix for the x direction. Use it as a drive term.

- **Call:** `ricemath.lindblad.spin_x(d, out)`; with `single` arguments the call uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `double` or `single` real scalar | none | Number of levels | Integer from 1 to 16. |
  | `out` | `double` or `single` complex array | result unit below | Room for the result | d-by-d. |
- **Result:** Unit: none. A complex d-by-d array, in the precision of the inputs. `out` holds the matrix, row by row.
- **Errors:** identifier `ricemath:lindblad:invalid_input` or `ricemath:lindblad:no_value`. Cause: `d` is 0 or above 16, or `out` is too short. Correct the input that the message names. Catch it with `try ... catch err, disp(err.identifier), end`.
- **Example:**

  ```matlab
  value = ricemath.lindblad.spin_x(2, zeros(2));
  fprintf('real:'); fprintf(' %.12g', real(reshape(value.', [], 1))); fprintf('\n');
  fprintf('imag:'); fprintf(' %.12g', imag(reshape(value.', [], 1))); fprintf('\n');
  ```

  ```text
  real: 0 0.5 0.5 0
  imag: 0 0 0 0
  ```
- **Method:** It is half of the sum of `spin_raise` and `spin_lower`.

### `spin_y`

**In plain words:** Builds the spin matrix for the y direction. Use it as a drive term.

- **Call:** `ricemath.lindblad.spin_y(d, out)`; with `single` arguments the call uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `double` or `single` real scalar | none | Number of levels | Integer from 1 to 16. |
  | `out` | `double` or `single` complex array | result unit below | Room for the result | d-by-d. |
- **Result:** Unit: none. A complex d-by-d array, in the precision of the inputs. `out` holds the matrix, row by row.
- **Errors:** identifier `ricemath:lindblad:invalid_input` or `ricemath:lindblad:no_value`. Cause: `d` is 0 or above 16, or `out` is too short. Correct the input that the message names. Catch it with `try ... catch err, disp(err.identifier), end`.
- **Example:**

  ```matlab
  value = ricemath.lindblad.spin_y(2, zeros(2));
  fprintf('real:'); fprintf(' %.12g', real(reshape(value.', [], 1))); fprintf('\n');
  fprintf('imag:'); fprintf(' %.12g', imag(reshape(value.', [], 1))); fprintf('\n');
  ```

  ```text
  real: 0 0 0 0
  imag: 0 0.5 -0.5 0
  ```
- **Method:** It is the difference of `spin_raise` and `spin_lower`, divided by 2i.

### `spin_z`

**In plain words:** Builds the spin matrix for the z direction, for spin j = (d-1)/2. Use it as an energy term in a magnetic field.

- **Call:** `ricemath.lindblad.spin_z(d, out)`; with `single` arguments the call uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `double` or `single` real scalar | none | Number of levels | Integer from 1 to 16. |
  | `out` | `double` or `single` complex array | result unit below | Room for the result | d-by-d. |
- **Result:** Unit: none. A complex d-by-d array, in the precision of the inputs. `out` holds the matrix, row by row.
- **Errors:** identifier `ricemath:lindblad:invalid_input` or `ricemath:lindblad:no_value`. Cause: `d` is 0 or above 16, or `out` is too short. Correct the input that the message names. Catch it with `try ... catch err, disp(err.identifier), end`.
- **Example:**

  ```matlab
  sz = ricemath.lindblad.spin_z(2, zeros(2));
  fprintf('%.12g %.12g\n', real(sz(1, 1)), real(sz(2, 2)));
  ```

  ```text
  -0.5 0.5
  ```
- **Method:** It puts the values from -j to +j on the diagonal.

### `state_fidelity`

**In plain words:** Tells you how close two states are. 1 means equal; 0 means fully different.

- **Call:** `ricemath.lindblad.state_fidelity(d, rho, sigma, work)`; with `single` arguments the call uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `double` or `single` real scalar | none | Number of levels | Integer from 1 to 16. |
  | `rho` | `double` or `single` complex array | none | State matrix | d-by-d, finite Must be Hermitian. |
  | `sigma` | `double` or `single` complex array | none | Second state matrix | d-by-d, finite and Hermitian. |
  | `work` | `double` or `single` complex array | none | Temporary calculation space | At least 4*d*d entries. |
- **Result:** Unit: none. A real scalar, in the precision of the inputs. A real number from 0 to 1 for true states (the squared Uhlmann fidelity).
- **Errors:** identifier `ricemath:lindblad:invalid_input` or `ricemath:lindblad:no_value`. Cause: `d` is 0 or above 16; an input is not Hermitian or has a NaN or infinite entry; `work` is too short; the method does not converge. Correct the input that the message names. Catch it with `try ... catch err, disp(err.identifier), end`.
- **Example:**

  ```matlab
  value = ricemath.lindblad.state_fidelity(2, diag([0.75, 0.25]), diag([0.5, 0.5]), zeros(56, 1));
  fprintf('real:'); fprintf(' %.12g', real(reshape(value.', [], 1))); fprintf('\n');
  ```

  ```text
  real: 0.933012701892
  ```
- **Method:** It computes the square of the sum of the square roots of the eigenvalues of sqrt(rho) sigma sqrt(rho).

### `steady_state`

**In plain words:** Tells you the state that the system reaches after a long time. Use it to see the end point without a time loop.

- **Call:** `ricemath.lindblad.steady_state(d, h, jumps, rates, out, work)`; with `single` arguments the call uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `double` or `single` real scalar | none | Number of levels | Integer from 1 to 16. |
  | `h` | `double` or `single` complex array | rad per time | Energy matrix | d-by-d; finite and Hermitian. |
  | `jumps` | `double` or `single` complex array | none | Loss matrices, one block per rate | d-by-d-by-k, or k*d*d entries row by row; all finite. |
  | `rates` | `double` or `single` real array | 1 per time | Rate of each loss matrix | k entries, finite and nonnegative. Use [] with no loss matrices. |
  | `out` | `double` or `single` complex array | result unit below | Room for the result | d-by-d. |
  | `work` | `double` or `single` complex array | none | Temporary calculation space | At least d^4+d*d entries. |
- **Result:** Unit: none. A complex d-by-d array, in the precision of the inputs. `out` holds the steady state, with trace 1.
- **Errors:** identifier `ricemath:lindblad:invalid_input` or `ricemath:lindblad:no_value`. Cause: A slice is too short, or the steady state is not unique (for example a model with no loss). Correct the input that the message names. Catch it with `try ... catch err, disp(err.identifier), end`.
- **Example:**

  ```matlab
  value = ricemath.lindblad.steady_state(2, zeros(2), [0, 1; 0, 0], 1, zeros(2), zeros(20, 1));
  fprintf('real:'); fprintf(' %.12g', real(reshape(value.', [], 1))); fprintf('\n');
  fprintf('imag:'); fprintf(' %.12g', imag(reshape(value.', [], 1))); fprintf('\n');
  ```

  ```text
  real: 1 -0 -0 -0
  imag: 0 0 0 0
  ```
- **Method:** It solves the Liouvillian equation with the trace row by Gaussian elimination.

### `thermal_state`

**In plain words:** Builds the state of a mode in heat balance. Use it as a start state, or to compare with a steady state.

- **Call:** `ricemath.lindblad.thermal_state(d, nbar, out)`; with `single` arguments the call uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `double` or `single` real scalar | none | Number of levels | Integer from 1 to 16. |
  | `nbar` | `double` or `single` real scalar | none | Mean occupation | Finite and nonnegative. |
  | `out` | `double` or `single` complex array | result unit below | Room for the result | d-by-d. |
- **Result:** Unit: none. A complex d-by-d array, in the precision of the inputs. `out` holds a diagonal matrix with trace 1.
- **Errors:** identifier `ricemath:lindblad:invalid_input` or `ricemath:lindblad:no_value`. Cause: `d` is 0 or above 16, `nbar` is negative or not finite, or `out` is too short. Correct the input that the message names. Catch it with `try ... catch err, disp(err.identifier), end`.
- **Example:**

  ```matlab
  rho = ricemath.lindblad.thermal_state(2, 0.5, zeros(2));
  fprintf('%.12g %.12g\n', real(rho(1, 1)), real(rho(2, 2)));
  ```

  ```text
  0.75 0.25
  ```
- **Method:** It uses weights q^n with q = nbar/(1+nbar) and scales them to sum 1.

### `trace_distance`

**In plain words:** Tells you how well you can tell two states apart. 0 means equal; 1 means fully different.

- **Call:** `ricemath.lindblad.trace_distance(d, rho, sigma, work)`; with `single` arguments the call uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `double` or `single` real scalar | none | Number of levels | Integer from 1 to 16. |
  | `rho` | `double` or `single` complex array | none | State matrix | d-by-d, finite Must be Hermitian. |
  | `sigma` | `double` or `single` complex array | none | Second state matrix | d-by-d, finite and Hermitian. |
  | `work` | `double` or `single` complex array | none | Temporary calculation space | At least d*d+d entries. |
- **Result:** Unit: none. A real scalar, in the precision of the inputs. A real number from 0 to 1 for true states.
- **Errors:** identifier `ricemath:lindblad:invalid_input` or `ricemath:lindblad:no_value`. Cause: `d` is 0 or above 16; an input is not Hermitian or has a NaN or infinite entry; `work` is too short; the method does not converge. Correct the input that the message names. Catch it with `try ... catch err, disp(err.identifier), end`.
- **Example:**

  ```matlab
  value = ricemath.lindblad.trace_distance(2, diag([0.75, 0.25]), diag([0.5, 0.5]), zeros(12, 1));
  fprintf('real:'); fprintf(' %.12g', real(reshape(value.', [], 1))); fprintf('\n');
  fprintf('imag:'); fprintf(' %.12g', imag(reshape(value.', [], 1))); fprintf('\n');
  ```

  ```text
  real: 0.25
  imag: 0
  ```
- **Method:** It takes half of the sum of the sizes of the eigenvalues of rho minus sigma.

### `trace_of`

**In plain words:** Tells you the total of the diagonal. Use it to check that a state still has total 1.

- **Call:** `ricemath.lindblad.trace_of(d, a)`; with `single` arguments the call uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `double` or `single` real scalar | none | Number of levels | Integer from 1 to 16. |
  | `a` | `double` or `single` complex array | chosen matrix unit | Input matrix | d-by-d, finite. |
- **Result:** Unit: the unit of the input matrix. A complex scalar, in the precision of the inputs. One complex number.
- **Errors:** identifier `ricemath:lindblad:invalid_input` or `ricemath:lindblad:no_value`. Cause: `d` is 0 or above 16, or an entry is NaN or infinite. Correct the input that the message names. Catch it with `try ... catch err, disp(err.identifier), end`.
- **Example:**

  ```matlab
  rho = ricemath.lindblad.thermal_state(2, 0.5, zeros(2));
  fprintf('%.12g\n', real(ricemath.lindblad.trace_of(2, rho)));
  ```

  ```text
  1
  ```
- **Method:** It sums the diagonal.

### `two_time_correlation`

**In plain words:** Tells you how a measurement now relates to a measurement after a delay. Use it for spectra and decay times.

- **Call:** `ricemath.lindblad.two_time_correlation(d, h, jumps, rates, a, b, rho, tau, work)`; with `single` arguments the call uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `double` or `single` real scalar | none | Number of levels | Integer from 1 to 16. |
  | `h` | `double` or `single` complex array | rad per time | Energy matrix | d-by-d; finite and Hermitian. |
  | `jumps` | `double` or `single` complex array | none | Loss matrices, one block per rate | d-by-d-by-k, or k*d*d entries row by row; all finite. |
  | `rates` | `double` or `single` real array | 1 per time | Rate of each loss matrix | k entries, finite and nonnegative. Use [] with no loss matrices. |
  | `a` | `double` or `single` complex array | chosen matrix unit | Input matrix | d-by-d, finite. |
  | `b` | `double` or `single` complex array | chosen operator unit | Second operator | d-by-d, finite. |
  | `rho` | `double` or `single` complex array | none | State matrix | d-by-d, finite. |
  | `tau` | `double` or `single` real scalar | time | Delay | Finite and nonnegative. |
  | `work` | `double` or `single` complex array | none | Temporary calculation space | At least 4*d^4+2*d*d entries. |
- **Result:** Unit: the unit of a times the unit of b. A complex scalar, in the precision of the inputs. One complex number, C(tau).
- **Errors:** identifier `ricemath:lindblad:invalid_input` or `ricemath:lindblad:no_value`. Cause: An input is not finite; `tau` is negative; `work` is too short; the exponential overflows. Correct the input that the message names. Catch it with `try ... catch err, disp(err.identifier), end`.
- **Example:**

  ```matlab
  value = ricemath.lindblad.two_time_correlation(2, zeros(2), [0, 1; 0, 0], 1, eye(2), eye(2), [0, 0; 0, 1], 1, zeros(72, 1));
  fprintf('real:'); fprintf(' %.12g', real(reshape(value.', [], 1))); fprintf('\n');
  fprintf('imag:'); fprintf(' %.12g', imag(reshape(value.', [], 1))); fprintf('\n');
  ```

  ```text
  real: 1
  imag: 0
  ```
- **Method:** It uses the quantum regression rule with the propagator.

### `version`

**In plain words:** Gives the version text of the library.

- **Call:** `ricemath.lindblad.version()`; with `single` arguments the call uses single precision.
- **Inputs:**

  No inputs.
- **Result:** 
- **Errors:** identifier `ricemath:lindblad:invalid_input` or `ricemath:lindblad:no_value`. Cause: It fails when the C library gives an error. Correct the input that the message names. Catch it with `try ... catch err, disp(err.identifier), end`.
- **Example:**

  ```matlab
  fprintf('%s\n', ricemath.lindblad.version());
  ```

  ```text
  0.1.1
  ```
- **Method:** It calls the C library and returns the value.

### `von_neumann_entropy`

**In plain words:** Tells you how mixed a state is, in one number. 0 means pure; larger means more mixed.

- **Call:** `ricemath.lindblad.von_neumann_entropy(d, rho, work)`; with `single` arguments the call uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `double` or `single` real scalar | none | Number of levels | Integer from 1 to 16. |
  | `rho` | `double` or `single` complex array | none | State matrix | d-by-d, finite Must be Hermitian. |
  | `work` | `double` or `single` complex array | none | Temporary calculation space | At least d*d+d entries. |
- **Result:** Unit: natural logarithm units. A real scalar, in the precision of the inputs. A real number from 0 to ln(d), in natural units.
- **Errors:** identifier `ricemath:lindblad:invalid_input` or `ricemath:lindblad:no_value`. Cause: `d` is 0 or above 16; `rho` is not Hermitian or has a NaN or infinite entry; `work` is too short; the method does not converge. Correct the input that the message names. Catch it with `try ... catch err, disp(err.identifier), end`.
- **Example:**

  ```matlab
  value = ricemath.lindblad.von_neumann_entropy(2, diag([0.75, 0.25]), zeros(8, 1));
  fprintf('real:'); fprintf(' %.12g', real(reshape(value.', [], 1))); fprintf('\n');
  ```

  ```text
  real: 0.562335144619
  ```
- **Method:** It finds the eigenvalues and sums minus lambda times ln(lambda).

## Errors

- With the normal number of outputs, a failed call raises an error. Its identifier is `ricemath:lindblad:<kind>`. The kind is `invalid_input`, `no_value` or another error kind name.
- Catch it: `try, ricemath.lindblad.destroy(0, zeros(1)); catch err, disp(err.identifier); end`.
- With one extra output, the call returns a detail struct as its last output. The other outputs are empty. The struct has `status`, `kind_name`, `message` and `reason`. It may have `field`, `expected`, `found`, `index`, `expected_value` and `found_value`. On success the last output is empty.

## Number types

- All arguments of one call use one precision: all `double` or all `single`.
- A `single` call uses the single-precision export of the same name.
- Scalar arguments expand to arrays when needed. Arrays are copied.
- `out` holds room for the result. `work` holds temporary calculation space. Each function gives their sizes above. Arrays use MATLAB row and column order. A vector buffer may hold the same entries row by row. Extra entries in a buffer stay unchanged.

## Accuracy

The numerical functions were compared with independent calculations at 60 decimal digits. Double-precision NumPy and SciPy calculations provide a second comparison. The bindings also replay results against the Rust library. This checks that the binding preserves values.

The largest reported f64 error is about 1.6516e+12 times epsilon times the row scale, in `evolve_adaptive`. Epsilon is `2^-52`. The row scale is at least 1 and grows with the size of the reference value and the terms in the calculation. This is a scaled error, not a relative error of every result.

The largest reported f32 error is about 3076.38 times epsilon times the row scale, in `evolve_adaptive`. Epsilon is `2^-23`. The row scale is at least 1 and grows with the size of the reference value and the terms in the calculation. This is a scaled error, not a relative error of every result.

The largest errors include time-step error in adaptive evolution. A smaller tolerance can reduce this error. Fixed-step evolution needs enough steps. The full measurements are in [the accuracy report](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/validation-report.json).

## Release notes

- Unreleased: MATLAB and Octave pages and functions in this repository, in double and single precision. There is no package registry release.
- The Rust, Python and JavaScript releases 0.1.0 and 0.1.1 do not change these functions.

Read the full list in [CHANGELOG.md](https://github.com/ricemath/ricemath-lindblad/blob/main/CHANGELOG.md).

## Help

Report a problem on the [issues page](https://github.com/ricemath/ricemath-lindblad/issues).

## Technical notes

### Build with Octave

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
out_dir = tempname(); mkdir(out_dir);
tarball = build_pkg(out_dir, 'target/matlab/ricemath_lindblad_mex.mex');
pkg('install', '-local', tarball);
pkg load ricemath-lindblad
```

`build_pkg(out_dir, mex_file)` makes a staging folder under `out_dir` and writes
`ricemath-lindblad-<version>.tar.gz` there. It never writes into the source tree. Give it an existing `out_dir`.
Pass the path of the tarball to `pkg install`.

### Build with MATLAB

```matlab
mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c ...
    target/release/libricemath_lindblad_capi.a -output ricemath_lindblad_mex
```

The gate does not run this step: it needs a MATLAB licence. Running `checkcode` is an owner step (D54).

### API

Every function is `ricemath.lindblad.<name>`. Each function takes `double` arrays and uses the C
`rm_lindblad_<name>` export; `single` arrays select the `_f32` export of the same name. All arguments of a call must have one
precision. Lengths are inferred from the arguments; `out` and `work` are caller-sized arrays whose
sizes follow [docs/c-api.md](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/c-api.md). Matrices use MATLAB row and column order. Arrays are copied.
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

### Bits

The C detail has a set of bits that name the fields that hold a value: bit 1 `expected`, bit 2 `found`,
bit 3 `index`, bit 4 `expected_value`, bit 5 `found_value`. The detail struct has only the fields whose bit is set.

### Lint and tests

The gate checks the MATLAB files in this order: `python3 -I tools/matlab/gen_mex.py --check` (generated
files equal the C header), `miss_hit` (`mh_style`, `mh_lint`, `mh_metric --ci`), the C lint of the gateway
(`gcc` with strict warnings, `clang-tidy`, `cppcheck`), then the MEX build and `run_tests`. `run_tests` runs every
`matlab/tests/test_*.m`, including the replay of every fixture row with the bits, codes and detail fields of the
Rust core, the package test and the document test.
An exception to a MISS_HIT rule is set in a `miss_hit.cfg` file (see `matlab/miss_hit.cfg`), not in the code.
The tests need no MATLAB licence.


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-lindblad/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-lindblad/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
