# PHP Lindblad library

**Languages:** [Rust](https://github.com/ricemath/ricemath-lindblad/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-lindblad/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-lindblad/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-lindblad/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-lindblad/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-lindblad/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#ada) | [Kotlin](https://github.com/ricemath/ricemath-lindblad/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-lindblad/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-lindblad/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-lindblad/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-lindblad/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-lindblad/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-lindblad/blob/main/cobol/README.md)

This library follows a small quantum system that exchanges energy with its surroundings.
It advances a density matrix, finds a steady state, and simulates one quantum jump.
It uses dense matrices with at most 16 levels. The matrix exponential accepts at most 256 rows.
Every formula uses hbar = 1. Choose one time unit. A rate and an angular frequency use the inverse of that unit.

A complex array stores the real part, then the imaginary part, and then the next entry.
Matrices use row order. A matrix of `d` by `d` complex entries has `2*d*d` array elements.
The package calls the C library through FFI. It keeps no native state after a call returns.

## Install

You need PHP 8.2 or later and the FFI extension.

```sh
composer require ricemath/lindblad:0.1.2
```

If the registry does not have this version, build it from the source:

Copy the `php/` folder from a checkout of this repository.
Build the C library:

```sh
cargo build --release --offline --locked -p ricemath-lindblad-capi
```

On Linux the library file is `target/release/libricemath_lindblad_capi.so`.
On macOS it is `libricemath_lindblad_capi.dylib`. On Windows it is `ricemath_lindblad_capi.dll`.
Point `RICEMATH_LINDBLAD_LIB` at that file.

Use a Composer path repository in your own project. Put this in your `composer.json`:

```json
{
  "repositories": [
    {
      "type": "path",
      "url": "../ricemath-lindblad/php"
    }
  ],
  "require": {
    "php": ">=8.2",
    "ext-ffi": "*",
    "ricemath/lindblad": "*"
  }
}
```

Run `composer update` in your project.

The loader checks three places, in this order.
It loads the file named by `RICEMATH_LINDBLAD_LIB` when that variable is set.
It then looks in `php/lib/` for the shared library.
It then uses the system library search.
When every place fails, the exception lists each place that it tried.

## Web server

A command-line script can enable FFI for one run:

```sh
php -d ffi.enable=1 example.php
```

Set `ffi.enable=1` in `php.ini` when every script may use FFI.

A web server should not set `ffi.enable=1` for all requests.
Set `ffi.enable=preload`.
Set `opcache.preload` to a preload script that loads this package.
Only the preload script can then call FFI.
Give `RICEMATH_LINDBLAD_LIB` to the worker before the worker starts.
The worker keeps the loaded library.

## Example

Save this program as `example.php` in the repository root.
It loads the package from the checkout. After Composer installs the package, use `require 'vendor/autoload.php';` in place of the bootstrap line.
The program lets an excited qubit decay for one time unit at rate one.

```php
<?php

declare(strict_types=1);

require 'php/src/bootstrap.php';

use RiceMath\Lindblad\Lindblad;

setlocale(LC_NUMERIC, 'C');
$rho = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0];
$relaxed = Lindblad::qubitRelaxation(1.0, 0.0, 0.0, $rho, 1.0);
printf("excited population: %.6f\n", $relaxed->out[6]);
$purity = Lindblad::purityOf(2, $relaxed->out);
printf("purity: %.6f\n", $purity->real);
```

```text
excited population: 0.367879
purity: 0.534912
```

## Errors

A failed call throws `RiceMath\Lindblad\LindbladException`.
`kind` is an enum. The cases are `Ok`, `InvalidInput`, `NoValue`, `NullPointer`, `Panic`, and `UnknownError`.
`label()` returns the C name, such as `INVALID_INPUT`.
`detail` is a readonly object. It holds every field of the C error detail:
`code`, `set`, `expected`, `found`, `index`, `expectedValue`, `foundValue`, `field`, and `reason`.
The `set` bits 1, 2, 4, 8, and 16 mark which numeric fields are present, in that order.
`code` keeps the native status. The low byte is the kind. The upper bits name the argument position.

```php
<?php

declare(strict_types=1);

require 'php/src/bootstrap.php';

use RiceMath\Lindblad\Lindblad;
use RiceMath\Lindblad\LindbladException;

try {
    Lindblad::destroy(0);
} catch (LindbladException $error) {
    echo $error->kind->label() . ': ' . $error->detail->field . ': ' . $error->detail->reason . "\n";
}
```

```text
INVALID_INPUT: d: is outside its range
```

## Read a result

A method returns a readonly `Result`.
Read `out` for an array. A complex array stores the real part, then the imaginary part.
Read `real` for one real number.
Read `complex` for one complex number. `complex->re` is the real part. `complex->im` is the imaginary part.
Read `values` and `vectors` for the eigenvalues and eigenvectors of a Hermitian matrix.
Read `count` for a whole-number count, such as an accepted step count or a jump count.
This library does not return a standard deviation with a result. A result has no uncertainty note.

The float form of a method ends in `F32`. It uses the same inputs and the same result unit.
Pass PHP floats. The wrapper narrows them to 32-bit values at the C boundary.

## Functions

<!-- php-functions:start -->
### lindblad_rhs

**In plain words:** Tells you how fast each entry of a state changes right now. Use it when you write your own time-step loop.

### liouvillian

**In plain words:** Builds one big matrix that does the same job as the rule above. Use it when you want to study the rule with linear algebra.

### effective_hamiltonian

**In plain words:** Gives the energy matrix with the losses added as a decay. Use it for quantum jump work.

### destroy

**In plain words:** Builds the matrix that removes one quantum from a mode. Use it as a loss channel or to build other operators.

### create

**In plain words:** Builds the matrix that adds one quantum to a mode. Use it with `destroy` to build drive terms.

### number_operator

**In plain words:** Builds the matrix that counts the quanta. Use it to read the mean number of quanta with `expectation`.

### thermal_state

**In plain words:** Builds the state of a mode in heat balance. Use it as a start state, or to compare with a steady state.

### coherent_ket

**In plain words:** Builds the state of a mode that acts most like a classical wave. Use it as a start state.

### spin_z

**In plain words:** Builds the spin matrix for the z direction, for spin j = (d-1)/2. Use it as an energy term in a magnetic field.

### spin_raise

**In plain words:** Builds the spin matrix that raises the spin value by one step. Use it to build `spin_x` and `spin_y`, or as a drive.

### spin_lower

**In plain words:** Builds the spin matrix that lowers the spin value by one step. Use it as a loss channel for a spin.

### spin_x

**In plain words:** Builds the spin matrix for the x direction. Use it as a drive term.

### spin_y

**In plain words:** Builds the spin matrix for the y direction. Use it as a drive term.

### expectation

**In plain words:** Tells you the average value that a measurement gives on a state. Use it to read out a number such as the mean energy.

### trace_of

**In plain words:** Tells you the total of the diagonal. Use it to check that a state still has total 1.

### hermiticity_defect

**In plain words:** Tells you how far a matrix is from being Hermitian. Use it to find rounding damage in a state.

### purity_of

**In plain words:** Tells you if a state is pure or mixed. 1 means pure; a lower number means more mixed.

### hermitian_eigenvalues

**In plain words:** Gives the basic energy-like numbers of a Hermitian matrix, smallest first. Use it to see the spectrum.

### hermitian_eigensystem

**In plain words:** Gives the eigenvalues and the matching eigenvectors of a Hermitian matrix. Use it when you need the directions too.

### von_neumann_entropy

**In plain words:** Tells you how mixed a state is, in one number. 0 means pure; larger means more mixed.

### trace_distance

**In plain words:** Tells you how well you can tell two states apart. 0 means equal; 1 means fully different.

### state_fidelity

**In plain words:** Tells you how close two states are. 1 means equal; 0 means fully different.

### complex_expm

**In plain words:** Computes e to the power of a matrix times a number. Use it for exact evolution or for your own linear systems.

### propagator

**In plain words:** Builds the matrix that moves any state forward by a time t. Use it when you move many states by the same time.

### evolve_exact

**In plain words:** Gives the state after a time t, with no step error. Use it for small systems when you want the best answer.

### evolve_rk4

**In plain words:** Gives the state after a time t, by a fixed number of equal steps. Use it when you want a fast, simple answer and know the step size is small enough.

### evolve_rk4_driven

**In plain words:** Does the same as `evolve_rk4`, but the energy changes with a cosine drive. Use it for a system under a periodic field.

### evolve_adaptive

**In plain words:** Gives the state after a time t, and picks the step size for you to meet an error limit. Use it when you do not know a good step size.

### steady_state

**In plain words:** Tells you the state that the system reaches after a long time. Use it to see the end point without a time loop.

### two_time_correlation

**In plain words:** Tells you how a measurement now relates to a measurement after a delay. Use it for spectra and decay times.

### correlation_series

**In plain words:** Does the same for many equally spaced delays. Use it to draw a whole curve.

### qubit_relaxation

**In plain words:** Tells you how a free qubit decays and loses its phase over time.

### qubit_thermal_relaxation

**In plain words:** Tells you how a qubit in a warm bath moves to heat balance.

### driven_qubit_steady_state

**In plain words:** Tells you the state that a qubit reaches under a steady drive with loss.

### bloch_vector

**In plain words:** Turns a qubit state into three coordinates on a ball. Use it to draw the state.

### bloch_state

**In plain words:** Turns three ball coordinates into a qubit state. It is the reverse of `bloch_vector`.

### normalize_ket

**In plain words:** Scales a state vector so its length is 1.

### jump_probabilities

**In plain words:** Tells you how likely each loss channel is to fire now.

### apply_jump

**In plain words:** Gives the state right after one loss channel fired.

### no_jump_evolve

**In plain words:** Tells you how a state evolves while no jump happens, and how likely that is.

### jump_trajectory

**In plain words:** Follows one random history of the system up to time t. You give the random numbers.

### error_kind

**In plain words:** Return the low-byte error kind.

### error_kind_name

**In plain words:** Return a static null-terminated kind name.

### version

**In plain words:** Return the static null-terminated core version.

Each row is one function. The float form shares the row with the double form.
An uncertain form, when one exists, shares that row too.

| Function | Inputs | Result |
| --- | --- | --- |
| `complex_expm`, `complex_expm_f32` | `n` (count, no unit); `a` (no unit); `t` (time) | `out` holds exp(t a). Unit: no unit. |
| `lindblad_rhs`, `lindblad_rhs_f32` | `d` (count, no unit); `h` (rad per unit time); `jumps` (no unit); `rates` (per unit time); `rho` (no unit) | `out` holds the rate of change of `rho`, per unit time. Unit: per unit time. |
| `liouvillian`, `liouvillian_f32` | `d` (count, no unit); `h` (rad per unit time); `jumps` (no unit); `rates` (per unit time) | The Liouvillian matrix, row by row, for the row-by-row layout of the state. Unit: per unit time. |
| `effective_hamiltonian`, `effective_hamiltonian_f32` | `d` (count, no unit); `h` (rad per unit time); `jumps` (no unit); `rates` (per unit time) | The effective energy matrix (not Hermitian when a rate is above 0). Unit: rad per unit time. |
| `evolve_adaptive`, `evolve_adaptive_f32` | `d` (count, no unit); `h` (rad per unit time); `jumps` (no unit); `rates` (per unit time); `rho0` (no unit); `t` (time); `tol` (no unit) | `out` holds the state at time t. The function returns the number of accepted steps. Unit: state, no unit; step count, no unit. |
| `normalize_ket`, `normalize_ket_f32` | `d` (count, no unit); `psi` (no unit) | `out` holds the scaled vector. The function returns the old length. Unit: state, no unit; norm, no unit. |
| `jump_probabilities`, `jump_probabilities_f32` | `d` (count, no unit); `h` (rad per unit time); `jumps` (no unit); `rates` (per unit time); `psi` (no unit) | `out[k]` is the rate of channel k, in 1 per unit time. The function returns the total. Unit: per unit time. |
| `apply_jump`, `apply_jump_f32` | `d` (count, no unit); `h` (rad per unit time); `jumps` (no unit); `rates` (per unit time); `which` (count, no unit); `psi` (no unit) | `out` holds the new vector with length 1. Unit: no unit. |
| `expectation`, `expectation_f32` | `d` (count, no unit); `op` (no unit); `rho` (no unit) | One complex number, Tr(op rho). For a Hermitian `op` the imaginary part is near 0. Unit: the unit of the operator. |
| `trace_of`, `trace_of_f32` | `d` (count, no unit); `a` (no unit) | One complex number. Unit: no unit. |
| `hermiticity_defect`, `hermiticity_defect_f32` | `d` (count, no unit); `a` (no unit) | A real number at least 0; 0 means Hermitian. Unit: no unit. |
| `purity_of`, `purity_of_f32` | `d` (count, no unit); `rho` (no unit) | A real number, 1/d to 1 for a true state. Unit: no unit. |
| `hermitian_eigenvalues`, `hermitian_eigenvalues_f32` | `d` (count, no unit); `a` (no unit) | `out` holds the eigenvalues in rising order. Unit: the unit of the matrix. |
| `von_neumann_entropy`, `von_neumann_entropy_f32` | `d` (count, no unit); `rho` (no unit) | A real number from 0 to ln(d), in natural units. Unit: nats. |
| `trace_distance`, `trace_distance_f32` | `d` (count, no unit); `rho` (no unit); `sigma` (no unit) | A real number from 0 to 1 for true states. Unit: no unit. |
| `hermitian_eigensystem`, `hermitian_eigensystem_f32` | `d` (count, no unit); `a` (no unit) | `values` in rising order; column k of `vectors` belongs to value k. Unit: the unit of the matrix. |
| `state_fidelity`, `state_fidelity_f32` | `d` (count, no unit); `rho` (no unit); `sigma` (no unit) | A real number from 0 to 1 for true states (the squared Uhlmann fidelity). Unit: no unit. |
| `destroy`, `destroy_f32` | `d` (count, no unit) | `out` holds the matrix, row by row. Unit: no unit. |
| `create`, `create_f32` | `d` (count, no unit) | `out` holds the matrix, row by row. Unit: no unit. |
| `number_operator`, `number_operator_f32` | `d` (count, no unit) | `out` holds the matrix, row by row. Unit: no unit. |
| `thermal_state`, `thermal_state_f32` | `d` (count, no unit); `nbar` (count, no unit) | `out` holds a diagonal matrix with trace 1. Unit: no unit. |
| `coherent_ket`, `coherent_ket_f32` | `d` (count, no unit); `alpha` (no unit) | `out` holds a vector with length 1. Unit: no unit. |
| `spin_z`, `spin_z_f32` | `d` (count, no unit) | `out` holds the matrix, row by row. Unit: no unit (hbar = 1). |
| `spin_raise`, `spin_raise_f32` | `d` (count, no unit) | `out` holds the matrix, row by row. Unit: no unit (hbar = 1). |
| `spin_lower`, `spin_lower_f32` | `d` (count, no unit) | `out` holds the matrix, row by row. Unit: no unit (hbar = 1). |
| `spin_x`, `spin_x_f32` | `d` (count, no unit) | `out` holds the matrix, row by row. Unit: no unit (hbar = 1). |
| `spin_y`, `spin_y_f32` | `d` (count, no unit) | `out` holds the matrix, row by row. Unit: no unit (hbar = 1). |
| `propagator`, `propagator_f32` | `d` (count, no unit); `h` (rad per unit time); `jumps` (no unit); `rates` (per unit time); `t` (time) | The matrix exp(S t) of the Liouvillian S. Unit: no unit. |
| `evolve_exact`, `evolve_exact_f32` | `d` (count, no unit); `h` (rad per unit time); `jumps` (no unit); `rates` (per unit time); `rho0` (no unit); `t` (time) | `out` holds the state at time t. Unit: no unit. |
| `two_time_correlation`, `two_time_correlation_f32` | `d` (count, no unit); `h` (rad per unit time); `jumps` (no unit); `rates` (per unit time); `a` (no unit); `b` (no unit); `rho` (no unit); `tau` (time) | One complex number, C(tau). Unit: the unit of the operators. |
| `correlation_series`, `correlation_series_f32` | `d` (count, no unit); `h` (rad per unit time); `jumps` (no unit); `rates` (per unit time); `a` (no unit); `b` (no unit); `rho` (no unit); `dtau` (time); `samples` (count, no unit) | `out[m]` holds C(m times dtau). Unit: the unit of the operators. |
| `evolve_rk4`, `evolve_rk4_f32` | `d` (count, no unit); `h` (rad per unit time); `jumps` (no unit); `rates` (per unit time); `rho0` (no unit); `t` (time); `steps` (count, no unit) | `out` holds the state at time t. Unit: no unit. |
| `evolve_rk4_driven`, `evolve_rk4_driven_f32` | `d` (count, no unit); `h` (rad per unit time); `jumps` (no unit); `rates` (per unit time); `h1` (rad per unit time); `omega` (rad per unit time); `rho0` (no unit); `t` (time); `steps` (count, no unit) | `out` holds the state at time t. Unit: no unit. |
| `steady_state`, `steady_state_f32` | `d` (count, no unit); `h` (rad per unit time); `jumps` (no unit); `rates` (per unit time) | `out` holds the steady state, with trace 1. Unit: no unit. |
| `no_jump_evolve`, `no_jump_evolve_f32` | `d` (count, no unit); `h` (rad per unit time); `jumps` (no unit); `rates` (per unit time); `psi` (no unit); `t` (time) | `out` holds the vector, not scaled. The function returns its squared length: the chance of no jump up to time t. Unit: state, no unit; survival, no unit. |
| `jump_trajectory`, `jump_trajectory_f32` | `d` (count, no unit); `h` (rad per unit time); `jumps` (no unit); `rates` (per unit time); `psi0` (no unit); `t` (time); `uniforms` (no unit) | `out` holds the vector at time t, with length 1. The function returns the number of jumps. Unit: state, no unit; jump count, no unit. |
| `qubit_relaxation`, `qubit_relaxation_f32` | `gamma1` (per unit time); `gammaPhi` (no unit); `omega` (rad per unit time); `rho0` (no unit); `t` (time) | `out` holds the state at time t. Unit: no unit. |
| `driven_qubit_steady_state`, `driven_qubit_steady_state_f32` | `omegaRabi` (no unit); `detuning` (rad per unit time); `gamma1` (per unit time); `gammaPhi` (no unit) | `out` holds the steady state. Unit: no unit. |
| `qubit_thermal_relaxation`, `qubit_thermal_relaxation_f32` | `gamma1` (per unit time); `nbar` (count, no unit); `gammaPhi` (no unit); `omega` (rad per unit time); `rho0` (no unit); `t` (time) | `out` holds the state at time t. Unit: no unit. |
| `bloch_vector`, `bloch_vector_f32` | `rho` (no unit) | `out` holds x, y and z. Unit: no unit. |
| `bloch_state`, `bloch_state_f32` | `x` (no unit); `y` (no unit); `z` (no unit) | `out` holds the state. Unit: no unit. |
| `error_kind` | `code` (no unit) | Unit: no unit. |
| `error_kind_name` | `code` (no unit) | Unit: text, no unit. |
| `version` | none | Unit: text, no unit. |
<!-- php-functions:end -->

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-lindblad/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-lindblad/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
