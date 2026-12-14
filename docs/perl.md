# Math::RiceMath::Lindblad, for Perl

**Languages:** [Rust](https://github.com/ricemath/ricemath-lindblad/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-lindblad/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-lindblad/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-lindblad/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#vb)

This library helps you work out how a small quantum system changes when it is not alone. Such a system leaks energy to its surroundings. For example, an atom in an excited state sends out light and falls to its ground state. The library takes a description of the system and gives you the state at a later time, or the state it settles into at the end. It also gives you a way to follow one random history of the system. Physicists, students and engineers who build quantum devices use it. A concrete example: you give it a two-level atom that decays at the rate 1. It tells you that after one unit of time the chance to find the atom still excited is about 0.37. The library works for `f32` and `f64` numbers. It uses no heap memory, and it has no other dependency.

## Install

The module is not on CPAN. It is in the repository only. Build the C library, then run Perl with `perl/lib` on the include path:

```sh
git clone https://github.com/ricemath/ricemath-lindblad
cd ricemath-lindblad
cargo build --offline --locked --release -p ricemath-lindblad-capi
perl -Iperl/lib perl/examples/example.pl
```

- Perl version: 5.20 or later. The module needs FFI::Platypus 2.00. The tests need Test2::V0.
- Platforms: Linux. The loader reads `target/release/libricemath_lindblad_capi.so`. Set `RICEMATH_LINDBLAD_LIB` to use another library file.
- Import line: `use Math::RiceMath::Lindblad qw(function_name);`. List the functions that you need.

## Quick start

One program that gets results, and then shows an error. It catches the error with `eval`:

```perl
package main;

use 5.020;
use strict;
use warnings;

use Math::RiceMath::Lindblad qw(number_operator trace_of thermal_state purity_of);
use Math::RiceMath::Lindblad qw(bloch_state bloch_vector destroy);

my @number = map { { re => 0, im => 0 } } 1 .. 9;
number_operator( 3, \@number );
my $trace = trace_of( 3, \@number );
printf "trace of N (d=3): %.6f %.6f\n", $trace->{re}, $trace->{im};

my @thermal = map { { re => 0, im => 0 } } 1 .. 4;
thermal_state( 2, 1.0, \@thermal );
printf "thermal purity (nbar=1): %.6f\n", purity_of( 2, \@thermal );

my @state = map { { re => 0, im => 0 } } 1 .. 4;
bloch_state( 0.0, 0.0, 1.0, \@state );
my @vector = ( 0, 0, 0 );
bloch_vector( \@state, \@vector );
printf "bloch vector: %.6f %.6f %.6f\n", @vector;

my @lower = map { { re => 0, im => 0 } } 1 .. 9;
destroy( 3, \@lower );
printf "destroy(3)[0][1]: %.6f\n", $lower[1]{re};

my @short = ( { re => 0, im => 0 } );
my $ok    = eval { destroy( 3, \@short ); 1 };
if ( !$ok ) {
    my $error = $@;
    if ( ref $error && $error->isa('Math::RiceMath::Lindblad::Error') ) {
        printf "caught %s\n", $error->kind_name;
    }
}

1;
```

<!-- expected output of perl/examples/example.pl -->

```text
trace of N (d=3): 3.000000 0.000000
thermal purity (nbar=1): 0.555556
bloch vector: 0.000000 0.000000 1.000000
destroy(3)[0][1]: 1.000000
caught invalid_input
```

## Functions

Words to know:

- **State:** the full description of a quantum system at one time, kept as a matrix (the density matrix).
- **Density matrix:** a square table of complex numbers. Its diagonal holds the chances to find each level. Its total (the trace) is 1.
- **Complex number:** a number with a real part and an imaginary part.
- **Hermitian matrix:** a matrix that is equal to its own conjugate transpose. Energies and measurements use such matrices.
- **Hamiltonian:** the energy matrix of the system.
- **Jump operator:** a matrix that describes one way the system loses energy or information to its surroundings.
- **Rate:** how fast a loss channel acts, in 1 per unit time.
- **Lindblad equation:** the rule that gives how the state changes in time, with the energy matrix and the loss channels.
- **Liouvillian:** the Lindblad rule written as one large matrix that acts on the state written as a long vector.
- **Steady state:** the state that no longer changes.
- **Trace:** the sum of the diagonal entries of a matrix.
- **Purity:** a number that tells if a state is pure (1) or mixed (less than 1).
- **Eigenvalue and eigenvector:** a number and a direction that a matrix only scales and does not turn.
- **Entropy:** a number that tells how mixed a state is.
- **Fidelity:** a number that tells how close two states are.
- **Qubit:** a system with two levels.
- **Bloch vector:** three real numbers that give the state of a qubit as a point in a ball.
- **Kronecker product:** a way to join two matrices into one larger matrix.
- **Quantum jump trajectory:** one random history of a system, in which sudden jumps happen at random times.
- **Runge-Kutta:** a common way to follow a change in small time steps.
- **Matrix exponential:** e to the power of a matrix. It gives the exact change for a rule that stays the same in time.
- **Row by row:** a matrix is stored as one list. The first row comes first, then the second row, and so on.

A complex buffer is an array reference. Each entry is a number (the real part) or a hash reference with the fields `re` and `im`. A model is a hash reference with the keys `d`, `h`, `jumps` and `rates`. You give the output and work arrays. Their lengths count complex entries. Each function has a twin with the suffix `_f32` for single precision.

| Function | What it does |
|---|---|
| [`lindblad_rhs`](#lindblad_rhs) | Tells you how fast each entry of a state changes right now. |
| [`liouvillian`](#liouvillian) | Builds one big matrix that does the same job as the rule above. |
| [`effective_hamiltonian`](#effective_hamiltonian) | Gives the energy matrix with the losses added as a decay. |
| [`destroy`](#destroy) | Builds the matrix that removes one quantum from a mode. |
| [`create`](#create) | Builds the matrix that adds one quantum to a mode. |
| [`number_operator`](#number_operator) | Builds the matrix that counts the quanta. |
| [`thermal_state`](#thermal_state) | Builds the state of a mode in heat balance. |
| [`coherent_ket`](#coherent_ket) | Builds the state of a mode that acts most like a classical wave. |
| [`spin_z`](#spin_z) | Builds the spin matrix for the z direction, for spin j = (d-1)/2. |
| [`spin_raise`](#spin_raise) | Builds the spin matrix that raises the spin value by one step. |
| [`spin_lower`](#spin_lower) | Builds the spin matrix that lowers the spin value by one step. |
| [`spin_x`](#spin_x) | Builds the spin matrix for the x direction. |
| [`spin_y`](#spin_y) | Builds the spin matrix for the y direction. |
| [`expectation`](#expectation) | Tells you the average value that a measurement gives on a state. |
| [`trace_of`](#trace_of) | Tells you the total of the diagonal. |
| [`hermiticity_defect`](#hermiticity_defect) | Tells you how far a matrix is from being Hermitian. |
| [`purity_of`](#purity_of) | Tells you if a state is pure or mixed. |
| [`hermitian_eigenvalues`](#hermitian_eigenvalues) | Gives the basic energy-like numbers of a Hermitian matrix, smallest first. |
| [`hermitian_eigensystem`](#hermitian_eigensystem) | Gives the eigenvalues and the matching eigenvectors of a Hermitian matrix. |
| [`von_neumann_entropy`](#von_neumann_entropy) | Tells you how mixed a state is, in one number. |
| [`trace_distance`](#trace_distance) | Tells you how well you can tell two states apart. |
| [`state_fidelity`](#state_fidelity) | Tells you how close two states are. |
| [`complex_expm`](#complex_expm) | Computes e to the power of a matrix times a number. |
| [`propagator`](#propagator) | Builds the matrix that moves any state forward by a time t. |
| [`evolve_exact`](#evolve_exact) | Gives the state after a time t, with no step error. |
| [`evolve_rk4`](#evolve_rk4) | Gives the state after a time t, by a fixed number of equal steps. |
| [`evolve_rk4_driven`](#evolve_rk4_driven) | Does the same as `evolve_rk4`, but the energy changes with a cosine drive. |
| [`evolve_adaptive`](#evolve_adaptive) | Gives the state after a time t, and picks the step size for you to meet an error limit. |
| [`steady_state`](#steady_state) | Tells you the state that the system reaches after a long time. |
| [`two_time_correlation`](#two_time_correlation) | Tells you how a measurement now relates to a measurement after a delay. |
| [`correlation_series`](#correlation_series) | Does the same for many equally spaced delays. |
| [`qubit_relaxation`](#qubit_relaxation) | Tells you how a free qubit decays and loses its phase over time. |
| [`qubit_thermal_relaxation`](#qubit_thermal_relaxation) | Tells you how a qubit in a warm bath moves to heat balance. |
| [`driven_qubit_steady_state`](#driven_qubit_steady_state) | Tells you the state that a qubit reaches under a steady drive with loss. |
| [`bloch_vector`](#bloch_vector) | Turns a qubit state into three coordinates on a ball. |
| [`bloch_state`](#bloch_state) | Turns three ball coordinates into a qubit state. |
| [`normalize_ket`](#normalize_ket) | Scales a state vector so its length is 1. |
| [`jump_probabilities`](#jump_probabilities) | Tells you how likely each loss channel is to fire now. |
| [`apply_jump`](#apply_jump) | Gives the state right after one loss channel fired. |
| [`no_jump_evolve`](#no_jump_evolve) | Tells you how a state evolves while no jump happens, and how likely that is. |
| [`jump_trajectory`](#jump_trajectory) | Follows one random history of the system up to time t. |

### `lindblad_rhs`

**In plain words:** Tells you how fast each entry of a state changes right now. Use it when you write your own time-step loop.

- **Call:** `lindblad_rhs( model, rho, out, work )`, with `use Math::RiceMath::Lindblad qw(lindblad_rhs);`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | hash reference | none | the model | finite numbers only |
| `rho` | array reference | none | the state | `d*d` complex numbers, trace 1 in normal use, all finite |
| `out` | array reference | none | room for `d*d` results | finite numbers only |
| `work` | array reference | none | scratch space of complex numbers (at least the size the function needs; a shorter slice gives an error) | finite numbers only |

- **Result:** `out` holds the rate of change of `rho`, per unit time. The function returns the value that the table above names, if it has one. Output arrays are filled only when the call succeeds.

- **Errors:** It fails when: An input has a NaN or infinite entry, or `out` or `work` is too short. The call throws a `Math::RiceMath::Lindblad::Error::InvalidInput` or `Math::RiceMath::Lindblad::Error::NoValue` object. Correct the input that its `field` names.

- **Single precision:** call `lindblad_rhs_f32` with the same arguments. It works in single precision (about 7 digits).

- **Example:**

```perl
use Math::RiceMath::Lindblad qw(lindblad_rhs);
my $m = { d => 2, h => [ (0) x 4 ], jumps => [ 0, 1, 0, 0 ], rates => [1] };
my @rho = (0, 0, 0, 1);
my @out = map { { re => 0, im => 0 } } 1 .. 4;
my @work = map { { re => 0, im => 0 } } 1 .. 256;
lindblad_rhs( $m, \@rho, \@out, \@work );
printf "%.4f %.4f\n", $out[0]{re}, $out[3]{re};
```

```text
1.0000 -1.0000
```

- **Method:** It adds the energy term and one loss term for each jump matrix.

### `liouvillian`

**In plain words:** Builds one big matrix that does the same job as the rule above. Use it when you want to study the rule with linear algebra.

- **Call:** `liouvillian( model, out, work )`, with `use Math::RiceMath::Lindblad qw(liouvillian);`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | hash reference | none | the model | finite numbers only |
| `out` | array reference | none | room for `d^2 * d^2` complex numbers | finite numbers only |
| `work` | array reference | none | scratch space | finite numbers only |

- **Result:** The Liouvillian matrix, row by row, for the row-by-row layout of the state. The function returns the value that the table above names, if it has one. Output arrays are filled only when the call succeeds.

- **Errors:** It fails when: `out` or `work` is too short. The call throws a `Math::RiceMath::Lindblad::Error::InvalidInput` or `Math::RiceMath::Lindblad::Error::NoValue` object. Correct the input that its `field` names.

- **Single precision:** call `liouvillian_f32` with the same arguments. It works in single precision (about 7 digits).

- **Example:**

```perl
use Math::RiceMath::Lindblad qw(liouvillian);
my $m = { d => 2, h => [ (0) x 4 ], jumps => [ 0, 1, 0, 0 ], rates => [1] };
my @out = map { { re => 0, im => 0 } } 1 .. 16;
my @work = map { { re => 0, im => 0 } } 1 .. 256;
liouvillian( $m, \@out, \@work );
printf "%.4f %.4f %.4f\n", $out[0]{re}, $out[5]{re}, $out[15]{re};
```

```text
0.0000 -0.5000 -1.0000
```

- **Method:** It sums the Kronecker products (see Words to know) of the energy and jump matrices.

### `effective_hamiltonian`

**In plain words:** Gives the energy matrix with the losses added as a decay. Use it for quantum jump work.

- **Call:** `effective_hamiltonian( model, out )`, with `use Math::RiceMath::Lindblad qw(effective_hamiltonian);`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | hash reference | none | the model | finite numbers only |
| `out` | array reference | none | room for `d*d` complex numbers | finite numbers only |

- **Result:** The effective energy matrix (not Hermitian when a rate is above 0). The function returns the value that the table above names, if it has one. Output arrays are filled only when the call succeeds.

- **Errors:** It fails when: `out` is too short. The call throws a `Math::RiceMath::Lindblad::Error::InvalidInput` or `Math::RiceMath::Lindblad::Error::NoValue` object. Correct the input that its `field` names.

- **Single precision:** call `effective_hamiltonian_f32` with the same arguments. It works in single precision (about 7 digits).

- **Example:**

```perl
use Math::RiceMath::Lindblad qw(effective_hamiltonian);
my $m = { d => 2, h => [ (0) x 4 ], jumps => [ 0, 1, 0, 0 ], rates => [1] };
my @out = map { { re => 0, im => 0 } } 1 .. 4;
effective_hamiltonian( $m, \@out );
printf "%.4f %.4f\n", $out[3]{re}, $out[3]{im};
```

```text
0.0000 -0.5000
```

- **Method:** It subtracts half of i times each rate times jump-dagger-jump from the energy matrix.

### `destroy`

**In plain words:** Builds the matrix that removes one quantum from a mode. Use it as a loss channel or to build other operators.

- **Call:** `destroy( d, out )`, with `use Math::RiceMath::Lindblad qw(destroy);`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | integer | none (count) | matrix size (a count | no unit), a whole number from 1 to 16 |
| `out` | array reference | none | room for `d*d` complex numbers | finite numbers only |

- **Result:** `out` holds the matrix, row by row. The function returns the value that the table above names, if it has one. Output arrays are filled only when the call succeeds.

- **Errors:** It fails when: `d` is 0 or above 16, or `out` is too short. The call throws a `Math::RiceMath::Lindblad::Error::InvalidInput` or `Math::RiceMath::Lindblad::Error::NoValue` object. Correct the input that its `field` names.

- **Single precision:** call `destroy_f32` with the same arguments. It works in single precision (about 7 digits).

- **Example:**

```perl
use Math::RiceMath::Lindblad qw(destroy);
my @out = map { { re => 0, im => 0 } } 1 .. 9;
destroy( 3, \@out );
printf "%.4f\n", $out[1]{re};
```

```text
1.0000
```

- **Method:** It puts the square root of n on the line just above the diagonal.

### `create`

**In plain words:** Builds the matrix that adds one quantum to a mode. Use it with `destroy` to build drive terms.

- **Call:** `create( d, out )`, with `use Math::RiceMath::Lindblad qw(create);`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | integer | none (count) | matrix size (a count | no unit), a whole number from 1 to 16 |
| `out` | array reference | none | room for `d*d` complex numbers | finite numbers only |

- **Result:** `out` holds the matrix, row by row. The function returns the value that the table above names, if it has one. Output arrays are filled only when the call succeeds.

- **Errors:** It fails when: `d` is 0 or above 16, or `out` is too short. The call throws a `Math::RiceMath::Lindblad::Error::InvalidInput` or `Math::RiceMath::Lindblad::Error::NoValue` object. Correct the input that its `field` names.

- **Single precision:** call `create_f32` with the same arguments. It works in single precision (about 7 digits).

- **Example:**

```perl
use Math::RiceMath::Lindblad qw(create);
my @out = map { { re => 0, im => 0 } } 1 .. 9;
create( 3, \@out );
printf "%.4f\n", $out[3]{re};
```

```text
1.0000
```

- **Method:** It puts the square root of n on the line just below the diagonal.

### `number_operator`

**In plain words:** Builds the matrix that counts the quanta. Use it to read the mean number of quanta with `expectation`.

- **Call:** `number_operator( d, out )`, with `use Math::RiceMath::Lindblad qw(number_operator);`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | integer | none (count) | matrix size (a count | no unit), a whole number from 1 to 16 |
| `out` | array reference | none | room for `d*d` complex numbers | finite numbers only |

- **Result:** `out` holds the matrix, row by row. The function returns the value that the table above names, if it has one. Output arrays are filled only when the call succeeds.

- **Errors:** It fails when: `d` is 0 or above 16, or `out` is too short. The call throws a `Math::RiceMath::Lindblad::Error::InvalidInput` or `Math::RiceMath::Lindblad::Error::NoValue` object. Correct the input that its `field` names.

- **Single precision:** call `number_operator_f32` with the same arguments. It works in single precision (about 7 digits).

- **Example:**

```perl
use Math::RiceMath::Lindblad qw(number_operator);
my @out = map { { re => 0, im => 0 } } 1 .. 9;
number_operator( 3, \@out );
printf "%.4f\n", $out[8]{re};
```

```text
2.0000
```

- **Method:** It puts 0, 1, 2 and so on on the diagonal.

### `thermal_state`

**In plain words:** Builds the state of a mode in heat balance. Use it as a start state, or to compare with a steady state.

- **Call:** `thermal_state( d, nbar, out )`, with `use Math::RiceMath::Lindblad qw(thermal_state);`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | integer | none (count) | matrix size (a count | no unit), a whole number from 1 to 16 |
| `nbar` | number | none (mean count) | the mean number of quanta (no unit) | finite, at least 0 |
| `out` | array reference | none | room for `d*d` complex numbers | finite numbers only |

- **Result:** `out` holds a diagonal matrix with trace 1. The function returns the value that the table above names, if it has one. Output arrays are filled only when the call succeeds.

- **Errors:** It fails when: `d` is 0 or above 16, `nbar` is negative or not finite, or `out` is too short. The call throws a `Math::RiceMath::Lindblad::Error::InvalidInput` or `Math::RiceMath::Lindblad::Error::NoValue` object. Correct the input that its `field` names.

- **Single precision:** call `thermal_state_f32` with the same arguments. It works in single precision (about 7 digits).

- **Example:**

```perl
use Math::RiceMath::Lindblad qw(thermal_state);
my @out = map { { re => 0, im => 0 } } 1 .. 4;
thermal_state( 2, 1.0, \@out );
printf "%.4f %.4f\n", $out[0]{re}, $out[3]{re};
```

```text
0.6667 0.3333
```

- **Method:** It uses weights q^n with q = nbar/(1+nbar) and scales them to sum 1.

### `coherent_ket`

**In plain words:** Builds the state of a mode that acts most like a classical wave. Use it as a start state.

- **Call:** `coherent_ket( d, alpha, out )`, with `use Math::RiceMath::Lindblad qw(coherent_ket);`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | integer | none (count) | matrix size (a count | no unit), a whole number from 1 to 16 |
| `alpha` | number or `{re, im}` hash | none | a complex number | finite, with size at most 64 |
| `out` | array reference | none | room for `d` complex numbers | finite numbers only |

- **Result:** `out` holds a vector with length 1. The function returns the value that the table above names, if it has one. Output arrays are filled only when the call succeeds.

- **Errors:** It fails when: `d` is 0 or above 16, `alpha` is not finite or larger than 64, or `out` is too short. The call throws a `Math::RiceMath::Lindblad::Error::InvalidInput` or `Math::RiceMath::Lindblad::Error::NoValue` object. Correct the input that its `field` names.

- **Single precision:** call `coherent_ket_f32` with the same arguments. It works in single precision (about 7 digits).

- **Example:**

```perl
use Math::RiceMath::Lindblad qw(coherent_ket);
my @out = map { { re => 0, im => 0 } } 1 .. 3;
coherent_ket( 3, { re => 1, im => 0 }, \@out );
printf "%.4f %.4f %.4f\n", $out[0]{re}, $out[1]{re}, $out[2]{re};
```

```text
0.6325 0.6325 0.4472
```

- **Method:** It uses alpha^n / sqrt(n!) and scales the vector to length 1 over the `d` levels.

### `spin_z`

**In plain words:** Builds the spin matrix for the z direction, for spin j = (d-1)/2. Use it as an energy term in a magnetic field.

- **Call:** `spin_z( d, out )`, with `use Math::RiceMath::Lindblad qw(spin_z);`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | integer | none (count) | matrix size (a count | no unit), a whole number from 1 to 16 |
| `out` | array reference | none | room for `d*d` complex numbers | finite numbers only |

- **Result:** `out` holds the matrix, row by row. The function returns the value that the table above names, if it has one. Output arrays are filled only when the call succeeds.

- **Errors:** It fails when: `d` is 0 or above 16, or `out` is too short. The call throws a `Math::RiceMath::Lindblad::Error::InvalidInput` or `Math::RiceMath::Lindblad::Error::NoValue` object. Correct the input that its `field` names.

- **Single precision:** call `spin_z_f32` with the same arguments. It works in single precision (about 7 digits).

- **Example:**

```perl
use Math::RiceMath::Lindblad qw(spin_z);
my @out = map { { re => 0, im => 0 } } 1 .. 4;
spin_z( 2, \@out );
printf "%.4f\n", $out[0]{re};
```

```text
-0.5000
```

- **Method:** It puts the values from -j to +j on the diagonal.

### `spin_raise`

**In plain words:** Builds the spin matrix that raises the spin value by one step. Use it to build `spin_x` and `spin_y`, or as a drive.

- **Call:** `spin_raise( d, out )`, with `use Math::RiceMath::Lindblad qw(spin_raise);`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | integer | none (count) | matrix size (a count | no unit), a whole number from 1 to 16 |
| `out` | array reference | none | room for `d*d` complex numbers | finite numbers only |

- **Result:** `out` holds the matrix, row by row. The function returns the value that the table above names, if it has one. Output arrays are filled only when the call succeeds.

- **Errors:** It fails when: `d` is 0 or above 16, or `out` is too short. The call throws a `Math::RiceMath::Lindblad::Error::InvalidInput` or `Math::RiceMath::Lindblad::Error::NoValue` object. Correct the input that its `field` names.

- **Single precision:** call `spin_raise_f32` with the same arguments. It works in single precision (about 7 digits).

- **Example:**

```perl
use Math::RiceMath::Lindblad qw(spin_raise);
my @out = map { { re => 0, im => 0 } } 1 .. 4;
spin_raise( 2, \@out );
printf "%.4f\n", $out[1]{re};
```

```text
0.0000
```

- **Method:** It fills the line below the diagonal with sqrt((k+1)(d-1-k)).

### `spin_lower`

**In plain words:** Builds the spin matrix that lowers the spin value by one step. Use it as a loss channel for a spin.

- **Call:** `spin_lower( d, out )`, with `use Math::RiceMath::Lindblad qw(spin_lower);`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | integer | none (count) | matrix size (a count | no unit), a whole number from 1 to 16 |
| `out` | array reference | none | room for `d*d` complex numbers | finite numbers only |

- **Result:** `out` holds the matrix, row by row. The function returns the value that the table above names, if it has one. Output arrays are filled only when the call succeeds.

- **Errors:** It fails when: `d` is 0 or above 16, or `out` is too short. The call throws a `Math::RiceMath::Lindblad::Error::InvalidInput` or `Math::RiceMath::Lindblad::Error::NoValue` object. Correct the input that its `field` names.

- **Single precision:** call `spin_lower_f32` with the same arguments. It works in single precision (about 7 digits).

- **Example:**

```perl
use Math::RiceMath::Lindblad qw(spin_lower);
my @out = map { { re => 0, im => 0 } } 1 .. 4;
spin_lower( 2, \@out );
printf "%.4f\n", $out[2]{re};
```

```text
0.0000
```

- **Method:** It is the transpose of `spin_raise`.

### `spin_x`

**In plain words:** Builds the spin matrix for the x direction. Use it as a drive term.

- **Call:** `spin_x( d, out )`, with `use Math::RiceMath::Lindblad qw(spin_x);`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | integer | none (count) | matrix size (a count | no unit), a whole number from 1 to 16 |
| `out` | array reference | none | room for `d*d` complex numbers | finite numbers only |

- **Result:** `out` holds the matrix, row by row. The function returns the value that the table above names, if it has one. Output arrays are filled only when the call succeeds.

- **Errors:** It fails when: `d` is 0 or above 16, or `out` is too short. The call throws a `Math::RiceMath::Lindblad::Error::InvalidInput` or `Math::RiceMath::Lindblad::Error::NoValue` object. Correct the input that its `field` names.

- **Single precision:** call `spin_x_f32` with the same arguments. It works in single precision (about 7 digits).

- **Example:**

```perl
use Math::RiceMath::Lindblad qw(spin_x);
my @out = map { { re => 0, im => 0 } } 1 .. 4;
spin_x( 2, \@out );
printf "%.4f\n", $out[1]{re};
```

```text
0.5000
```

- **Method:** It is half of the sum of `spin_raise` and `spin_lower`.

### `spin_y`

**In plain words:** Builds the spin matrix for the y direction. Use it as a drive term.

- **Call:** `spin_y( d, out )`, with `use Math::RiceMath::Lindblad qw(spin_y);`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | integer | none (count) | matrix size (a count | no unit), a whole number from 1 to 16 |
| `out` | array reference | none | room for `d*d` complex numbers | finite numbers only |

- **Result:** `out` holds the matrix, row by row. The function returns the value that the table above names, if it has one. Output arrays are filled only when the call succeeds.

- **Errors:** It fails when: `d` is 0 or above 16, or `out` is too short. The call throws a `Math::RiceMath::Lindblad::Error::InvalidInput` or `Math::RiceMath::Lindblad::Error::NoValue` object. Correct the input that its `field` names.

- **Single precision:** call `spin_y_f32` with the same arguments. It works in single precision (about 7 digits).

- **Example:**

```perl
use Math::RiceMath::Lindblad qw(spin_y);
my @out = map { { re => 0, im => 0 } } 1 .. 4;
spin_y( 2, \@out );
printf "%.4f\n", $out[1]{im};
```

```text
0.5000
```

- **Method:** It is the difference of `spin_raise` and `spin_lower`, divided by 2i.

### `expectation`

**In plain words:** Tells you the average value that a measurement gives on a state. Use it to read out a number such as the mean energy.

- **Call:** `expectation( d, op, rho )`, with `use Math::RiceMath::Lindblad qw(expectation);`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | integer | none (count) | matrix size (a count | no unit), a whole number from 1 to 16 |
| `op` | array reference | none | the measurement matrix | `d*d` complex numbers |
| `rho` | array reference | none | the state | `d*d` complex numbers |

- **Result:** One complex number, Tr(op rho). For a Hermitian `op` the imaginary part is near 0. The function returns the value that the table above names, if it has one. Output arrays are filled only when the call succeeds.

- **Errors:** It fails when: `d` is 0 or above 16, or an entry is NaN or infinite. The call throws a `Math::RiceMath::Lindblad::Error::InvalidInput` or `Math::RiceMath::Lindblad::Error::NoValue` object. Correct the input that its `field` names.

- **Single precision:** call `expectation_f32` with the same arguments. It works in single precision (about 7 digits).

- **Example:**

```perl
use Math::RiceMath::Lindblad qw(expectation);
my @op = (1, 0, 0, -1);
my @rho = (0, 0, 0, 1);
my $v = expectation( 2, \@op, \@rho );
printf "%.4f %.4f\n", $v->{re}, $v->{im};
```

```text
-1.0000 0.0000
```

- **Method:** It sums op[i][j] times rho[j][i].

### `trace_of`

**In plain words:** Tells you the total of the diagonal. Use it to check that a state still has total 1.

- **Call:** `trace_of( d, a )`, with `use Math::RiceMath::Lindblad qw(trace_of);`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | integer | none (count) | matrix size (a count | no unit), a whole number from 1 to 16 |
| `a` | array reference | none | a matrix | `d*d` complex numbers |

- **Result:** One complex number. The function returns the value that the table above names, if it has one. Output arrays are filled only when the call succeeds.

- **Errors:** It fails when: `d` is 0 or above 16, or an entry is NaN or infinite. The call throws a `Math::RiceMath::Lindblad::Error::InvalidInput` or `Math::RiceMath::Lindblad::Error::NoValue` object. Correct the input that its `field` names.

- **Single precision:** call `trace_of_f32` with the same arguments. It works in single precision (about 7 digits).

- **Example:**

```perl
use Math::RiceMath::Lindblad qw(trace_of);
my @rho = (0, 0, 0, 1);
my $v = trace_of( 2, \@rho );
printf "%.4f %.4f\n", $v->{re}, $v->{im};
```

```text
1.0000 0.0000
```

- **Method:** It sums the diagonal.

### `hermiticity_defect`

**In plain words:** Tells you how far a matrix is from being Hermitian. Use it to find rounding damage in a state.

- **Call:** `hermiticity_defect( d, a )`, with `use Math::RiceMath::Lindblad qw(hermiticity_defect);`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | integer | none (count) | matrix size (a count | no unit), a whole number from 1 to 16 |
| `a` | array reference | none | a matrix | `d*d` complex numbers |

- **Result:** A real number at least 0; 0 means Hermitian. The function returns the value that the table above names, if it has one. Output arrays are filled only when the call succeeds.

- **Errors:** It fails when: `d` is 0 or above 16, or an entry is NaN or infinite. The call throws a `Math::RiceMath::Lindblad::Error::InvalidInput` or `Math::RiceMath::Lindblad::Error::NoValue` object. Correct the input that its `field` names.

- **Single precision:** call `hermiticity_defect_f32` with the same arguments. It works in single precision (about 7 digits).

- **Example:**

```perl
use Math::RiceMath::Lindblad qw(hermiticity_defect);
my @a = (0, 1, 0, 0);
my $v = hermiticity_defect( 2, \@a );
printf "%.4f\n", $v;
```

```text
1.0000
```

- **Method:** It takes the largest size of a[i][j] minus the conjugate of a[j][i].

### `purity_of`

**In plain words:** Tells you if a state is pure or mixed. 1 means pure; a lower number means more mixed.

- **Call:** `purity_of( d, rho )`, with `use Math::RiceMath::Lindblad qw(purity_of);`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | integer | none (count) | matrix size (a count | no unit), a whole number from 1 to 16 |
| `rho` | array reference | none | the state | `d*d` complex numbers |

- **Result:** A real number, 1/d to 1 for a true state. The function returns the value that the table above names, if it has one. Output arrays are filled only when the call succeeds.

- **Errors:** It fails when: `d` is 0 or above 16, or an entry is NaN or infinite. The call throws a `Math::RiceMath::Lindblad::Error::InvalidInput` or `Math::RiceMath::Lindblad::Error::NoValue` object. Correct the input that its `field` names.

- **Single precision:** call `purity_of_f32` with the same arguments. It works in single precision (about 7 digits).

- **Example:**

```perl
use Math::RiceMath::Lindblad qw(purity_of);
my @mix = (0.5, 0, 0, 0.5);
my $v = purity_of( 2, \@mix );
printf "%.4f\n", $v;
```

```text
0.5000
```

- **Method:** It sums rho[i][j] times rho[j][i] and takes the real part.

### `hermitian_eigenvalues`

**In plain words:** Gives the basic energy-like numbers of a Hermitian matrix, smallest first. Use it to see the spectrum.

- **Call:** `hermitian_eigenvalues( d, a, out, work )`, with `use Math::RiceMath::Lindblad qw(hermitian_eigenvalues);`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | integer | none (count) | matrix size (a count | no unit), a whole number from 1 to 16 |
| `a` | array reference | none | a Hermitian matrix | `d*d` complex numbers |
| `out` | array reference | none | room for `d` real numbers | finite numbers only |
| `work` | array reference | none | scratch space of `d*d` complex numbers | finite numbers only |

- **Result:** `out` holds the eigenvalues in rising order. The function returns the value that the table above names, if it has one. Output arrays are filled only when the call succeeds.

- **Errors:** It fails when: `d` is 0 or above 16; `a` is not Hermitian or has a NaN or infinite entry; a slice is too short; the method does not converge. The call throws a `Math::RiceMath::Lindblad::Error::InvalidInput` or `Math::RiceMath::Lindblad::Error::NoValue` object. Correct the input that its `field` names.

- **Single precision:** call `hermitian_eigenvalues_f32` with the same arguments. It works in single precision (about 7 digits).

- **Example:**

```perl
use Math::RiceMath::Lindblad qw(hermitian_eigenvalues);
my @a = (2, 1, 1, 2);
my @out = (0) x 2;
my @work = map { { re => 0, im => 0 } } 1 .. 64;
hermitian_eigenvalues( 2, \@a, \@out, \@work );
printf "%.4f %.4f\n", $out[0], $out[1];
```

```text
1.0000 3.0000
```

- **Method:** It uses the cyclic Jacobi method with at most 64 sweeps.

### `hermitian_eigensystem`

**In plain words:** Gives the eigenvalues and the matching eigenvectors of a Hermitian matrix. Use it when you need the directions too.

- **Call:** `hermitian_eigensystem( d, a, values, vectors, work )`, with `use Math::RiceMath::Lindblad qw(hermitian_eigensystem);`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | integer | none (count) | matrix size (a count | no unit), a whole number from 1 to 16 |
| `a` | array reference | none | a Hermitian matrix | `d*d` complex numbers |
| `values` | array reference | none | room for `d` real numbers | finite numbers only |
| `vectors` | array reference | none | room for `d*d` complex numbers | finite numbers only |
| `work` | array reference | none | scratch space of `d*d` complex numbers | finite numbers only |

- **Result:** `values` in rising order; column k of `vectors` belongs to value k. The function returns the value that the table above names, if it has one. Output arrays are filled only when the call succeeds.

- **Errors:** It fails when: The same causes as `hermitian_eigenvalues`, or `vectors` is too short. The call throws a `Math::RiceMath::Lindblad::Error::InvalidInput` or `Math::RiceMath::Lindblad::Error::NoValue` object. Correct the input that its `field` names.

- **Single precision:** call `hermitian_eigensystem_f32` with the same arguments. It works in single precision (about 7 digits).

- **Example:**

```perl
use Math::RiceMath::Lindblad qw(hermitian_eigensystem);
my @a = (2, 1, 1, 2);
my @values = (0) x 2;
my @vectors = map { { re => 0, im => 0 } } 1 .. 4;
my @work = map { { re => 0, im => 0 } } 1 .. 64;
hermitian_eigensystem( 2, \@a, \@values, \@vectors, \@work );
printf "%.4f %.4f %.4f %.4f\n", $values[0], $values[1], $vectors[0]{re}, $vectors[1]{re};
```

```text
1.0000 3.0000 0.7071 0.7071
```

- **Method:** It uses the cyclic Jacobi method and keeps the rotations.

### `von_neumann_entropy`

**In plain words:** Tells you how mixed a state is, in one number. 0 means pure; larger means more mixed.

- **Call:** `von_neumann_entropy( d, rho, work )`, with `use Math::RiceMath::Lindblad qw(von_neumann_entropy);`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | integer | none (count) | matrix size (a count | no unit), a whole number from 1 to 16 |
| `rho` | array reference | none | the state | Hermitian, `d*d` complex numbers |
| `work` | array reference | none | scratch space of `d*d + d` complex numbers | finite numbers only |

- **Result:** A real number from 0 to ln(d), in natural units. The function returns the value that the table above names, if it has one. Output arrays are filled only when the call succeeds.

- **Errors:** It fails when: `d` is 0 or above 16; `rho` is not Hermitian or has a NaN or infinite entry; `work` is too short; the method does not converge. The call throws a `Math::RiceMath::Lindblad::Error::InvalidInput` or `Math::RiceMath::Lindblad::Error::NoValue` object. Correct the input that its `field` names.

- **Single precision:** call `von_neumann_entropy_f32` with the same arguments. It works in single precision (about 7 digits).

- **Example:**

```perl
use Math::RiceMath::Lindblad qw(von_neumann_entropy);
my @mix = (0.5, 0, 0, 0.5);
my @work = map { { re => 0, im => 0 } } 1 .. 64;
my $v = von_neumann_entropy( 2, \@mix, \@work );
printf "%.4f\n", $v;
```

```text
0.6931
```

- **Method:** It finds the eigenvalues and sums minus lambda times ln(lambda).

### `trace_distance`

**In plain words:** Tells you how well you can tell two states apart. 0 means equal; 1 means fully different.

- **Call:** `trace_distance( d, rho, sigma, work )`, with `use Math::RiceMath::Lindblad qw(trace_distance);`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | integer | none (count) | matrix size (a count | no unit), a whole number from 1 to 16 |
| `rho` | array reference | none |  | `sigma`: two Hermitian states, `d*d` complex numbers each |
| `work` | array reference | none | scratch space of `d*d + d` complex numbers | finite numbers only |

- **Result:** A real number from 0 to 1 for true states. The function returns the value that the table above names, if it has one. Output arrays are filled only when the call succeeds.

- **Errors:** It fails when: `d` is 0 or above 16; an input is not Hermitian or has a NaN or infinite entry; `work` is too short; the method does not converge. The call throws a `Math::RiceMath::Lindblad::Error::InvalidInput` or `Math::RiceMath::Lindblad::Error::NoValue` object. Correct the input that its `field` names.

- **Single precision:** call `trace_distance_f32` with the same arguments. It works in single precision (about 7 digits).

- **Example:**

```perl
use Math::RiceMath::Lindblad qw(trace_distance);
my @rho = (0, 0, 0, 1);
my @sigma = (1, 0, 0, 0);
my @work = map { { re => 0, im => 0 } } 1 .. 64;
my $v = trace_distance( 2, \@rho, \@sigma, \@work );
printf "%.4f\n", $v;
```

```text
1.0000
```

- **Method:** It takes half of the sum of the sizes of the eigenvalues of rho minus sigma.

### `state_fidelity`

**In plain words:** Tells you how close two states are. 1 means equal; 0 means fully different.

- **Call:** `state_fidelity( d, rho, sigma, work )`, with `use Math::RiceMath::Lindblad qw(state_fidelity);`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | integer | none (count) | matrix size (a count | no unit), a whole number from 1 to 16 |
| `rho` | array reference | none |  | `sigma`: two Hermitian states, `d*d` complex numbers each |
| `work` | array reference | none | scratch space of `4*d*d` complex numbers | finite numbers only |

- **Result:** A real number from 0 to 1 for true states (the squared Uhlmann fidelity). The function returns the value that the table above names, if it has one. Output arrays are filled only when the call succeeds.

- **Errors:** It fails when: `d` is 0 or above 16; an input is not Hermitian or has a NaN or infinite entry; `work` is too short; the method does not converge. The call throws a `Math::RiceMath::Lindblad::Error::InvalidInput` or `Math::RiceMath::Lindblad::Error::NoValue` object. Correct the input that its `field` names.

- **Single precision:** call `state_fidelity_f32` with the same arguments. It works in single precision (about 7 digits).

- **Example:**

```perl
use Math::RiceMath::Lindblad qw(state_fidelity);
my @rho = (0, 0, 0, 1);
my @mix = (0.5, 0, 0, 0.5);
my @work = map { { re => 0, im => 0 } } 1 .. 64;
my $v = state_fidelity( 2, \@rho, \@mix, \@work );
printf "%.4f\n", $v;
```

```text
0.5000
```

- **Method:** It computes the square of the sum of the square roots of the eigenvalues of sqrt(rho) sigma sqrt(rho).

### `complex_expm`

**In plain words:** Computes e to the power of a matrix times a number. Use it for exact evolution or for your own linear systems.

- **Call:** `complex_expm( n, a, t, out, work )`, with `use Math::RiceMath::Lindblad qw(complex_expm);`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | integer | none (count) | matrix size | a whole number from 1 to 256 |
| `a` | array reference | none | a matrix | `n*n` complex numbers, all finite |
| `t` | number | time | a real number | finite, any sign |
| `out` | array reference | none | room for `n*n` complex numbers | finite numbers only |
| `work` | array reference | none | scratch space (at least the size the function needs; a shorter slice gives an error) | finite numbers only |

- **Result:** `out` holds exp(t a). The function returns the value that the table above names, if it has one. Output arrays are filled only when the call succeeds.

- **Errors:** It fails when: `n` is 0 or above 256; `a` or `t` is not finite; a slice is too short; the size of t a or of the result overflows. The call throws a `Math::RiceMath::Lindblad::Error::InvalidInput` or `Math::RiceMath::Lindblad::Error::NoValue` object. Correct the input that its `field` names.

- **Single precision:** call `complex_expm_f32` with the same arguments. It works in single precision (about 7 digits).

- **Example:**

```perl
use Math::RiceMath::Lindblad qw(complex_expm);
my @a = (0, 1, 0, 0);
my @out = map { { re => 0, im => 0 } } 1 .. 4;
my @work = map { { re => 0, im => 0 } } 1 .. 256;
complex_expm( 2, \@a, 1.0, \@out, \@work );
printf "%.4f %.4f %.4f\n", $out[0]{re}, $out[1]{re}, $out[3]{re};
```

```text
1.0000 1.0000 1.0000
```

- **Method:** It scales the matrix down, sums a Taylor polynomial and squares the result back.

### `propagator`

**In plain words:** Builds the matrix that moves any state forward by a time t. Use it when you move many states by the same time.

- **Call:** `propagator( model, t, out, work )`, with `use Math::RiceMath::Lindblad qw(propagator);`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | hash reference | none | the model | finite numbers only |
| `t` | number | time | time | finite, any sign |
| `out` | array reference | none | room for `d^2 * d^2` complex numbers | finite numbers only |
| `work` | array reference | none | scratch space | finite numbers only |

- **Result:** The matrix exp(S t) of the Liouvillian S. The function returns the value that the table above names, if it has one. Output arrays are filled only when the call succeeds.

- **Errors:** It fails when: `t` is not finite; a slice is too short; the result overflows. The call throws a `Math::RiceMath::Lindblad::Error::InvalidInput` or `Math::RiceMath::Lindblad::Error::NoValue` object. Correct the input that its `field` names.

- **Single precision:** call `propagator_f32` with the same arguments. It works in single precision (about 7 digits).

- **Example:**

```perl
use Math::RiceMath::Lindblad qw(propagator);
my $m = { d => 2, h => [ (0) x 4 ], jumps => [ 0, 1, 0, 0 ], rates => [1] };
my @out = map { { re => 0, im => 0 } } 1 .. 16;
my @work = map { { re => 0, im => 0 } } 1 .. 256;
propagator( $m, 1.0, \@out, \@work );
printf "%.4f %.4f\n", $out[0]{re}, $out[15]{re};
```

```text
1.0000 0.3679
```

- **Method:** It takes the matrix exponential of the Liouvillian times t.

### `evolve_exact`

**In plain words:** Gives the state after a time t, with no step error. Use it for small systems when you want the best answer.

- **Call:** `evolve_exact( model, rho0, t, out, work )`, with `use Math::RiceMath::Lindblad qw(evolve_exact);`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | hash reference | none | the model | finite numbers only |
| `rho0` | array reference | none | the start state | `d*d` complex numbers, all finite |
| `t` | number | time | time | finite, any sign |
| `out` | array reference | none | room for `d*d` complex numbers | finite numbers only |
| `work` | array reference | none | scratch space | finite numbers only |

- **Result:** `out` holds the state at time t. The function returns the value that the table above names, if it has one. Output arrays are filled only when the call succeeds.

- **Errors:** It fails when: `rho0` or `t` is not finite; a slice is too short; the result overflows. The call throws a `Math::RiceMath::Lindblad::Error::InvalidInput` or `Math::RiceMath::Lindblad::Error::NoValue` object. Correct the input that its `field` names.

- **Single precision:** call `evolve_exact_f32` with the same arguments. It works in single precision (about 7 digits).

- **Example:**

```perl
use Math::RiceMath::Lindblad qw(evolve_exact);
my $m = { d => 2, h => [ (0) x 4 ], jumps => [ 0, 1, 0, 0 ], rates => [1] };
my @rho = (0, 0, 0, 1);
my @out = map { { re => 0, im => 0 } } 1 .. 4;
my @work = map { { re => 0, im => 0 } } 1 .. 256;
evolve_exact( $m, \@rho, 1.0, \@out, \@work );
printf "%.4f %.4f\n", $out[0]{re}, $out[3]{re};
```

```text
0.6321 0.3679
```

- **Method:** It applies the propagator to the start state.

### `evolve_rk4`

**In plain words:** Gives the state after a time t, by a fixed number of equal steps. Use it when you want a fast, simple answer and know the step size is small enough.

- **Call:** `evolve_rk4( model, rho0, t, steps, out, work )`, with `use Math::RiceMath::Lindblad qw(evolve_rk4);`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | hash reference | none | the model | finite numbers only |
| `rho0` | array reference | none | the start state | `d*d` complex numbers |
| `t` | number | time | time | finite |
| `steps` | integer | none (count) | number of steps | a whole number from 1 to 1048576 |
| `out` | array reference | none | room for `d*d` complex numbers | finite numbers only |
| `work` | array reference | none | scratch space of `5*d*d` complex numbers | finite numbers only |

- **Result:** `out` holds the state at time t. The function returns the value that the table above names, if it has one. Output arrays are filled only when the call succeeds.

- **Errors:** It fails when: `rho0` or `t` is not finite; `steps` is 0 or above 1048576; a slice is too short. The call throws a `Math::RiceMath::Lindblad::Error::InvalidInput` or `Math::RiceMath::Lindblad::Error::NoValue` object. Correct the input that its `field` names.

- **Single precision:** call `evolve_rk4_f32` with the same arguments. It works in single precision (about 7 digits).

- **Example:**

```perl
use Math::RiceMath::Lindblad qw(evolve_rk4);
my $m = { d => 2, h => [ (0) x 4 ], jumps => [ 0, 1, 0, 0 ], rates => [1] };
my @rho = (0, 0, 0, 1);
my @out = map { { re => 0, im => 0 } } 1 .. 4;
my @work = map { { re => 0, im => 0 } } 1 .. 256;
evolve_rk4( $m, \@rho, 1.0, 100, \@out, \@work );
printf "%.4f %.4f\n", $out[0]{re}, $out[3]{re};
```

```text
0.6321 0.3679
```

- **Method:** It uses the classical fourth-order Runge-Kutta method.

### `evolve_rk4_driven`

**In plain words:** Does the same as `evolve_rk4`, but the energy changes with a cosine drive. Use it for a system under a periodic field.

- **Call:** `evolve_rk4_driven( model, h1, omega, rho0, t, steps, out, work )`, with `use Math::RiceMath::Lindblad qw(evolve_rk4_driven);`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | hash reference | none | the model | finite numbers only |
| `h1` | array reference | radians per time | the drive matrix | Hermitian, `d*d` complex numbers, same unit as `h` |
| `omega` | number | radians per time | drive angular frequency | rad per unit time, finite, any sign |
| `rho0` | array reference | none | the start state | `d*d` complex numbers |
| `t` | number | time | time | finite |
| `steps` | integer | none (count) | whole number from 1 to 1048576 | finite numbers only |
| `out` | array reference | none | room for `d*d` complex numbers | finite numbers only |
| `work` | array reference | none | scratch space of `5*d*d` complex numbers | finite numbers only |

- **Result:** `out` holds the state at time t. The function returns the value that the table above names, if it has one. Output arrays are filled only when the call succeeds.

- **Errors:** It fails when: `h1` is not Hermitian; `omega`, `rho0` or `t` is not finite; `steps` is out of range; a slice is too short. The call throws a `Math::RiceMath::Lindblad::Error::InvalidInput` or `Math::RiceMath::Lindblad::Error::NoValue` object. Correct the input that its `field` names.

- **Single precision:** call `evolve_rk4_driven_f32` with the same arguments. It works in single precision (about 7 digits).

- **Example:**

```perl
use Math::RiceMath::Lindblad qw(evolve_rk4_driven);
my $m = { d => 2, h => [ (0) x 4 ], jumps => [ 0, 1, 0, 0 ], rates => [1] };
my @h1 = (0, 1, 1, 0);
my @rho = (0, 0, 0, 1);
my @out = map { { re => 0, im => 0 } } 1 .. 4;
my @work = map { { re => 0, im => 0 } } 1 .. 256;
evolve_rk4_driven( $m, \@h1, 2.0, \@rho, 1.0, 200, \@out, \@work );
printf "%.4f %.4f\n", $out[0]{re}, $out[3]{re};
```

```text
0.6935 0.3065
```

- **Method:** It uses the fourth-order Runge-Kutta method with the energy H + cos(omega s) H1.

### `evolve_adaptive`

**In plain words:** Gives the state after a time t, and picks the step size for you to meet an error limit. Use it when you do not know a good step size.

- **Call:** `evolve_adaptive( model, rho0, t, tol, out, work )`, with `use Math::RiceMath::Lindblad qw(evolve_adaptive);`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | hash reference | none | the model | finite numbers only |
| `rho0` | array reference | none | the start state | `d*d` complex numbers |
| `t` | number | time | time | finite, at least 0 |
| `tol` | number | none (error size) | the error limit | relative, finite, from 64 times the machine precision to 1/16 |
| `out` | array reference | none | room for `d*d` complex numbers | finite numbers only |
| `work` | array reference | none | scratch space | finite numbers only |

- **Result:** `out` holds the state at time t. The function returns the number of accepted steps. The function returns the value that the table above names, if it has one. Output arrays are filled only when the call succeeds.

- **Errors:** It fails when: `t` is negative; `tol` is out of range; `rho0` is not finite; a slice is too short; the method needs more than 100000 attempts. The call throws a `Math::RiceMath::Lindblad::Error::InvalidInput` or `Math::RiceMath::Lindblad::Error::NoValue` object. Correct the input that its `field` names.

- **Single precision:** call `evolve_adaptive_f32` with the same arguments. It works in single precision (about 7 digits).

- **Example:**

```perl
use Math::RiceMath::Lindblad qw(evolve_adaptive);
my $m = { d => 2, h => [ (0) x 4 ], jumps => [ 0, 1, 0, 0 ], rates => [1] };
my @rho = (0, 0, 0, 1);
my @out = map { { re => 0, im => 0 } } 1 .. 4;
my @work = map { { re => 0, im => 0 } } 1 .. 256;
my $steps = evolve_adaptive( $m, \@rho, 1.0, 1e-9, \@out, \@work );
printf "%.4f %d\n", $out[3]{re}, $steps;
```

```text
0.3679 17
```

- **Method:** It uses the Dormand-Prince 5(4) pair and changes the step size from the error estimate.

### `steady_state`

**In plain words:** Tells you the state that the system reaches after a long time. Use it to see the end point without a time loop.

- **Call:** `steady_state( model, out, work )`, with `use Math::RiceMath::Lindblad qw(steady_state);`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | hash reference | none | the model | finite numbers only |
| `out` | array reference | none | room for `d*d` complex numbers | finite numbers only |
| `work` | array reference | none | scratch space | finite numbers only |

- **Result:** `out` holds the steady state, with trace 1. The function returns the value that the table above names, if it has one. Output arrays are filled only when the call succeeds.

- **Errors:** It fails when: A slice is too short, or the steady state is not unique (for example a model with no loss). The call throws a `Math::RiceMath::Lindblad::Error::InvalidInput` or `Math::RiceMath::Lindblad::Error::NoValue` object. Correct the input that its `field` names.

- **Single precision:** call `steady_state_f32` with the same arguments. It works in single precision (about 7 digits).

- **Example:**

```perl
use Math::RiceMath::Lindblad qw(steady_state);
my $m = { d => 2, h => [ (0) x 4 ], jumps => [ 0, 1, 0, 0 ], rates => [1] };
my @out = map { { re => 0, im => 0 } } 1 .. 4;
my @work = map { { re => 0, im => 0 } } 1 .. 256;
steady_state( $m, \@out, \@work );
printf "%.4f %.4f\n", $out[0]{re}, $out[3]{re};
```

```text
1.0000 -0.0000
```

- **Method:** It solves the Liouvillian equation with the trace row by Gaussian elimination.

### `two_time_correlation`

**In plain words:** Tells you how a measurement now relates to a measurement after a delay. Use it for spectra and decay times.

- **Call:** `two_time_correlation( model, a, b, rho, tau, work )`, with `use Math::RiceMath::Lindblad qw(two_time_correlation);`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | hash reference | none | the model | finite numbers only |
| `a` | array reference | none |  | `b`: two measurement matrices, `d*d` complex numbers each |
| `rho` | array reference | none | the state | `d*d` complex numbers |
| `tau` | number | time | the delay | finite, at least 0 |
| `work` | array reference | none | scratch space of `4*d^4 + 2*d^2` complex numbers | finite numbers only |

- **Result:** One complex number, C(tau). The function returns the value that the table above names, if it has one. Output arrays are filled only when the call succeeds.

- **Errors:** It fails when: An input is not finite; `tau` is negative; `work` is too short; the exponential overflows. The call throws a `Math::RiceMath::Lindblad::Error::InvalidInput` or `Math::RiceMath::Lindblad::Error::NoValue` object. Correct the input that its `field` names.

- **Single precision:** call `two_time_correlation_f32` with the same arguments. It works in single precision (about 7 digits).

- **Example:**

```perl
use Math::RiceMath::Lindblad qw(two_time_correlation);
my $m = { d => 2, h => [ (0) x 4 ], jumps => [ 0, 1, 0, 0 ], rates => [1] };
my @a = (0, 1, 0, 0);
my @b = (0, 0, 1, 0);
my @rho = (0, 0, 0, 1);
my @work = map { { re => 0, im => 0 } } 1 .. 256;
my $v = two_time_correlation( $m, \@b, \@a, \@rho, 0.5, \@work );
printf "%.4f %.4f\n", $v->{re}, $v->{im};
```

```text
0.7788 0.0000
```

- **Method:** It uses the quantum regression rule with the propagator.

### `correlation_series`

**In plain words:** Does the same for many equally spaced delays. Use it to draw a whole curve.

- **Call:** `correlation_series( model, a, b, rho, dtau, out, work )`, with `use Math::RiceMath::Lindblad qw(correlation_series);`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | hash reference | none | the model | finite numbers only |
| `a` | array reference | none |  | `b`: two measurement matrices, `d*d` complex numbers each |
| `rho` | array reference | none | the state | `d*d` complex numbers |
| `dtau` | number | time | the gap between delays | finite, at least 0 |
| `out` | array reference | none | room for one complex number for each delay | it must hold at least 1 |
| `work` | array reference | none | scratch space of `4*d^4 + 2*d^2` complex numbers | finite numbers only |

- **Result:** `out[m]` holds C(m times dtau). The function returns the value that the table above names, if it has one. Output arrays are filled only when the call succeeds.

- **Errors:** It fails when: An input is not finite; `dtau` is negative; `out` is empty; `work` is too short; the exponential overflows. The call throws a `Math::RiceMath::Lindblad::Error::InvalidInput` or `Math::RiceMath::Lindblad::Error::NoValue` object. Correct the input that its `field` names.

- **Single precision:** call `correlation_series_f32` with the same arguments. It works in single precision (about 7 digits).

- **Example:**

```perl
use Math::RiceMath::Lindblad qw(correlation_series);
my $m = { d => 2, h => [ (0) x 4 ], jumps => [ 0, 1, 0, 0 ], rates => [1] };
my @a = (0, 1, 0, 0);
my @b = (0, 0, 1, 0);
my @rho = (0, 0, 0, 1);
my @out = map { { re => 0, im => 0 } } 1 .. 3;
my @work = map { { re => 0, im => 0 } } 1 .. 256;
correlation_series( $m, \@b, \@a, \@rho, 0.5, \@out, \@work );
printf "%.4f %.4f %.4f\n", $out[0]{re}, $out[1]{re}, $out[2]{re};
```

```text
1.0000 0.7788 0.6065
```

- **Method:** It computes the propagator for `dtau` once and applies it again for each next delay.

### `qubit_relaxation`

**In plain words:** Tells you how a free qubit decays and loses its phase over time.

- **Call:** `qubit_relaxation( gamma1, gamma_phi, omega, rho0, t, out )`, with `use Math::RiceMath::Lindblad qw(qubit_relaxation);`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gamma1` | number | 1 per time | decay rate | 1 per unit time, at least 0 |
| `gamma_phi` | number | 1 per time | dephasing rate | 1 per unit time, at least 0 |
| `omega` | number | radians per time | qubit angular frequency | rad per unit time, finite |
| `rho0` | array reference | none | the start state | 4 complex numbers, Hermitian |
| `t` | number | time | time | finite, at least 0 |
| `out` | array reference | none | room for 4 complex numbers | finite numbers only |

- **Result:** `out` holds the state at time t. The function returns the value that the table above names, if it has one. Output arrays are filled only when the call succeeds.

- **Errors:** It fails when: A rate is negative, `omega` or `t` is not finite or negative, `rho0` is not Hermitian, or `out` is too short. The call throws a `Math::RiceMath::Lindblad::Error::InvalidInput` or `Math::RiceMath::Lindblad::Error::NoValue` object. Correct the input that its `field` names.

- **Single precision:** call `qubit_relaxation_f32` with the same arguments. It works in single precision (about 7 digits).

- **Example:**

```perl
use Math::RiceMath::Lindblad qw(qubit_relaxation);
my @rho = (0, 0, 0, 1);
my @out = map { { re => 0, im => 0 } } 1 .. 4;
qubit_relaxation( 1.0, 0.5, 2.0, \@rho, 1.0, \@out );
printf "%.4f %.4f\n", $out[0]{re}, $out[3]{re};
```

```text
0.6321 0.3679
```

- **Method:** It uses the closed formulas with exp(-gamma1 t) and exp(-gamma2 t).

### `qubit_thermal_relaxation`

**In plain words:** Tells you how a qubit in a warm bath moves to heat balance.

- **Call:** `qubit_thermal_relaxation( gamma1, nbar, gamma_phi, omega, rho0, t, out )`, with `use Math::RiceMath::Lindblad qw(qubit_thermal_relaxation);`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gamma1` | number | 1 per time | decay rate | 1 per unit time, at least 0 |
| `nbar` | number | none (mean count) | mean number of bath quanta | at least 0 |
| `gamma_phi` | number | 1 per time | dephasing rate | at least 0 |
| `omega` | number | radians per time | angular frequency | finite |
| `rho0` | array reference | none | the start state | 4 complex numbers, Hermitian |
| `t` | number | time | time | finite, at least 0 |
| `out` | array reference | none | room for 4 complex numbers | finite numbers only |

- **Result:** `out` holds the state at time t. The function returns the value that the table above names, if it has one. Output arrays are filled only when the call succeeds.

- **Errors:** It fails when: A rate or `nbar` is negative; `omega` or `t` is not finite; `rho0` is not Hermitian; `out` is too short; a result is not finite. The call throws a `Math::RiceMath::Lindblad::Error::InvalidInput` or `Math::RiceMath::Lindblad::Error::NoValue` object. Correct the input that its `field` names.

- **Single precision:** call `qubit_thermal_relaxation_f32` with the same arguments. It works in single precision (about 7 digits).

- **Example:**

```perl
use Math::RiceMath::Lindblad qw(qubit_thermal_relaxation);
my @rho = (0, 0, 0, 1);
my @out = map { { re => 0, im => 0 } } 1 .. 4;
qubit_thermal_relaxation( 1.0, 0.5, 0.2, 2.0, \@rho, 1.0, \@out );
printf "%.4f %.4f\n", $out[0]{re}, $out[3]{re};
```

```text
0.6485 0.3515
```

- **Method:** It uses the closed formulas with the total rate gamma1 (2 nbar + 1).

### `driven_qubit_steady_state`

**In plain words:** Tells you the state that a qubit reaches under a steady drive with loss.

- **Call:** `driven_qubit_steady_state( omega_rabi, detuning, gamma1, gamma_phi, out )`, with `use Math::RiceMath::Lindblad qw(driven_qubit_steady_state);`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `omega_rabi` | number | radians per time | drive strength | rad per unit time, finite |
| `detuning` | number | radians per time | drive minus qubit frequency | rad per unit time, finite |
| `gamma1` | number | 1 per time | decay rate | above 0 |
| `gamma_phi` | number | 1 per time | dephasing rate | at least 0 |
| `out` | array reference | none | room for 4 complex numbers | finite numbers only |

- **Result:** `out` holds the steady state. The function returns the value that the table above names, if it has one. Output arrays are filled only when the call succeeds.

- **Errors:** It fails when: `gamma1` is 0 or negative; `gamma_phi` is negative; an input is not finite; `out` is too short. The call throws a `Math::RiceMath::Lindblad::Error::InvalidInput` or `Math::RiceMath::Lindblad::Error::NoValue` object. Correct the input that its `field` names.

- **Single precision:** call `driven_qubit_steady_state_f32` with the same arguments. It works in single precision (about 7 digits).

- **Example:**

```perl
use Math::RiceMath::Lindblad qw(driven_qubit_steady_state);
my @out = map { { re => 0, im => 0 } } 1 .. 4;
driven_qubit_steady_state( 1.0, 0.0, 1.0, 0.0, \@out );
printf "%.4f %.4f\n", $out[0]{re}, $out[3]{re};
```

```text
0.6667 0.3333
```

- **Method:** It uses the closed solution of the optical Bloch equations.

### `bloch_vector`

**In plain words:** Turns a qubit state into three coordinates on a ball. Use it to draw the state.

- **Call:** `bloch_vector( rho, out )`, with `use Math::RiceMath::Lindblad qw(bloch_vector);`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rho` | array reference | none | the state | 4 complex numbers, Hermitian |
| `out` | array reference | none | room for 3 real numbers | finite numbers only |

- **Result:** `out` holds x, y and z. The function returns the value that the table above names, if it has one. Output arrays are filled only when the call succeeds.

- **Errors:** It fails when: `rho` is not Hermitian or not finite, or `out` is too short. The call throws a `Math::RiceMath::Lindblad::Error::InvalidInput` or `Math::RiceMath::Lindblad::Error::NoValue` object. Correct the input that its `field` names.

- **Single precision:** call `bloch_vector_f32` with the same arguments. It works in single precision (about 7 digits).

- **Example:**

```perl
use Math::RiceMath::Lindblad qw(bloch_vector);
my @rho = (0, 0, 0, 1);
my @out = (0) x 3;
bloch_vector( \@rho, \@out );
printf "%.4f %.4f %.4f\n", $out[0], $out[1], $out[2];
```

```text
0.0000 0.0000 1.0000
```

- **Method:** It takes x = 2 Re r10, y = 2 Im r10 and z = r11 - r00.

### `bloch_state`

**In plain words:** Turns three ball coordinates into a qubit state. It is the reverse of `bloch_vector`.

- **Call:** `bloch_state( x, y, z, out )`, with `use Math::RiceMath::Lindblad qw(bloch_state);`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number | none |  | `y`, `z`: the coordinates, finite |
| `out` | array reference | none | room for 4 complex numbers | finite numbers only |

- **Result:** `out` holds the state. The function returns the value that the table above names, if it has one. Output arrays are filled only when the call succeeds.

- **Errors:** It fails when: A coordinate is not finite, or `out` is too short. The call throws a `Math::RiceMath::Lindblad::Error::InvalidInput` or `Math::RiceMath::Lindblad::Error::NoValue` object. Correct the input that its `field` names.

- **Single precision:** call `bloch_state_f32` with the same arguments. It works in single precision (about 7 digits).

- **Example:**

```perl
use Math::RiceMath::Lindblad qw(bloch_state);
my @out = map { { re => 0, im => 0 } } 1 .. 4;
bloch_state( 0.0, 0.0, 1.0, \@out );
printf "%.4f %.4f\n", $out[0]{re}, $out[3]{re};
```

```text
0.0000 1.0000
```

- **Method:** It puts (1-z)/2 and (1+z)/2 on the diagonal and (x + i y)/2 below it.

### `normalize_ket`

**In plain words:** Scales a state vector so its length is 1.

- **Call:** `normalize_ket( d, psi, out )`, with `use Math::RiceMath::Lindblad qw(normalize_ket);`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | integer | none (count) | matrix size (a count | no unit), a whole number from 1 to 16 |
| `psi` | array reference | none | a vector | `d` complex numbers, finite |
| `out` | array reference | none | room for `d` complex numbers | finite numbers only |

- **Result:** `out` holds the scaled vector. The function returns the old length. The function returns the value that the table above names, if it has one. Output arrays are filled only when the call succeeds.

- **Errors:** It fails when: `d` is out of range; `psi` is not finite; `out` is too short; `psi` is the zero vector. The call throws a `Math::RiceMath::Lindblad::Error::InvalidInput` or `Math::RiceMath::Lindblad::Error::NoValue` object. Correct the input that its `field` names.

- **Single precision:** call `normalize_ket_f32` with the same arguments. It works in single precision (about 7 digits).

- **Example:**

```perl
use Math::RiceMath::Lindblad qw(normalize_ket);
my @psi = (3, { re => 0, im => 4 });
my @out = map { { re => 0, im => 0 } } 1 .. 2;
my $norm = normalize_ket( 2, \@psi, \@out );
printf "%.4f %.4f %.4f\n", $norm, $out[0]{re}, $out[1]{im};
```

```text
5.0000 0.6000 0.8000
```

- **Method:** It divides the vector by its length.

### `jump_probabilities`

**In plain words:** Tells you how likely each loss channel is to fire now.

- **Call:** `jump_probabilities( model, psi, out )`, with `use Math::RiceMath::Lindblad qw(jump_probabilities);`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | hash reference | none | the model | finite numbers only |
| `psi` | array reference | none | a state vector | `d` complex numbers |
| `out` | array reference | none | room for one real number for each jump matrix | finite numbers only |

- **Result:** `out[k]` is the rate of channel k, in 1 per unit time. The function returns the total. The function returns the value that the table above names, if it has one. Output arrays are filled only when the call succeeds.

- **Errors:** It fails when: `psi` is not finite, or `out` is too short. The call throws a `Math::RiceMath::Lindblad::Error::InvalidInput` or `Math::RiceMath::Lindblad::Error::NoValue` object. Correct the input that its `field` names.

- **Single precision:** call `jump_probabilities_f32` with the same arguments. It works in single precision (about 7 digits).

- **Example:**

```perl
use Math::RiceMath::Lindblad qw(jump_probabilities);
my $m = { d => 2, h => [ (0) x 4 ], jumps => [ 0, 1, 0, 0 ], rates => [1] };
my @psi = (0, 1);
my @out = (0) x 1;
my $total = jump_probabilities( $m, \@psi, \@out );
printf "%.4f %.4f\n", $total, $out[0];
```

```text
1.0000 1.0000
```

- **Method:** It takes rate k times the squared length of jump matrix k applied to `psi`.

### `apply_jump`

**In plain words:** Gives the state right after one loss channel fired.

- **Call:** `apply_jump( model, which, psi, out )`, with `use Math::RiceMath::Lindblad qw(apply_jump);`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | hash reference | none | the model | finite numbers only |
| `which` | integer | none (index from 0) | the channel number | below `jump_count` |
| `psi` | array reference | none | a state vector | `d` complex numbers |
| `out` | array reference | none | room for `d` complex numbers | finite numbers only |

- **Result:** `out` holds the new vector with length 1. The function returns the value that the table above names, if it has one. Output arrays are filled only when the call succeeds.

- **Errors:** It fails when: `which` is too large; `psi` is not finite; `out` is too short; the channel gives the zero vector. The call throws a `Math::RiceMath::Lindblad::Error::InvalidInput` or `Math::RiceMath::Lindblad::Error::NoValue` object. Correct the input that its `field` names.

- **Single precision:** call `apply_jump_f32` with the same arguments. It works in single precision (about 7 digits).

- **Example:**

```perl
use Math::RiceMath::Lindblad qw(apply_jump);
my $m = { d => 2, h => [ (0) x 4 ], jumps => [ 0, 1, 0, 0 ], rates => [1] };
my @psi = (0, 1);
my @out = map { { re => 0, im => 0 } } 1 .. 2;
apply_jump( $m, 0, \@psi, \@out );
printf "%.4f %.4f\n", $out[0]{re}, $out[1]{re};
```

```text
1.0000 0.0000
```

- **Method:** It applies the jump matrix and scales the result to length 1.

### `no_jump_evolve`

**In plain words:** Tells you how a state evolves while no jump happens, and how likely that is.

- **Call:** `no_jump_evolve( model, psi, t, out, work )`, with `use Math::RiceMath::Lindblad qw(no_jump_evolve);`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | hash reference | none | the model | finite numbers only |
| `psi` | array reference | none | a state vector | `d` complex numbers |
| `t` | number | time | time | finite, at least 0 |
| `out` | array reference | none | room for `d` complex numbers | finite numbers only |
| `work` | array reference | none | scratch space | finite numbers only |

- **Result:** `out` holds the vector, not scaled. The function returns its squared length: the chance of no jump up to time t. The function returns the value that the table above names, if it has one. Output arrays are filled only when the call succeeds.

- **Errors:** It fails when: `psi` or `t` is not finite; `t` is negative; a slice is too short. The call throws a `Math::RiceMath::Lindblad::Error::InvalidInput` or `Math::RiceMath::Lindblad::Error::NoValue` object. Correct the input that its `field` names.

- **Single precision:** call `no_jump_evolve_f32` with the same arguments. It works in single precision (about 7 digits).

- **Example:**

```perl
use Math::RiceMath::Lindblad qw(no_jump_evolve);
my $m = { d => 2, h => [ (0) x 4 ], jumps => [ 0, 1, 0, 0 ], rates => [1] };
my @psi = (0, 1);
my @out = map { { re => 0, im => 0 } } 1 .. 2;
my @work = map { { re => 0, im => 0 } } 1 .. 256;
my $survival = no_jump_evolve( $m, \@psi, 1.0, \@out, \@work );
printf "%.4f %.4f\n", $survival, $out[1]{re};
```

```text
0.3679 0.6065
```

- **Method:** It applies exp(-i H_eff t) to the vector.

### `jump_trajectory`

**In plain words:** Follows one random history of the system up to time t. You give the random numbers.

- **Call:** `jump_trajectory( model, psi0, t, uniforms, out, work )`, with `use Math::RiceMath::Lindblad qw(jump_trajectory);`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | hash reference | none | the model | finite numbers only |
| `psi0` | array reference | none | the start vector | `d` complex numbers |
| `t` | number | time | time | finite, at least 0 |
| `uniforms` | array reference | none (0 to 1) | random numbers | each above 0 and below 1; use two for each jump and the list must be long enough |
| `out` | array reference | none | room for `d` complex numbers | finite numbers only |
| `work` | array reference | none | scratch space | finite numbers only |

- **Result:** `out` holds the vector at time t, with length 1. The function returns the number of jumps. The function returns the value that the table above names, if it has one. Output arrays are filled only when the call succeeds.

- **Errors:** It fails when: An input is not valid; a slice is too short; `psi0` is the zero vector; the random numbers run out; there are more than 4096 jumps. The call throws a `Math::RiceMath::Lindblad::Error::InvalidInput` or `Math::RiceMath::Lindblad::Error::NoValue` object. Correct the input that its `field` names.

- **Single precision:** call `jump_trajectory_f32` with the same arguments. It works in single precision (about 7 digits).

- **Example:**

```perl
use Math::RiceMath::Lindblad qw(jump_trajectory);
my $m = { d => 2, h => [ (0) x 4 ], jumps => [ 0, 1, 0, 0 ], rates => [1] };
my @psi = (0, 1);
my @uniforms = (0.5, 0.5, 0.5, 0.5, 0.5, 0.5, 0.5, 0.5);
my @out = map { { re => 0, im => 0 } } 1 .. 2;
my @work = map { { re => 0, im => 0 } } 1 .. 256;
my $count = jump_trajectory( $m, \@psi, 2.0, \@uniforms, \@out, \@work );
printf "%d\n", $count;
```

```text
1
```

- **Method:** It finds each waiting time by bisection and picks the channel from the second random number.

## Errors

A failed call throws an object of the class `Math::RiceMath::Lindblad::Error` or one of its subclasses:

- `InvalidInput`: an argument is not valid. Correct the argument that `field` names.
- `NoValue`: the arguments are valid, but no result exists.
- `NullPointer`, `Panic`, `UnknownError`: an internal fault. Report it on the issues page.
- `LibraryNotFound`: the C library did not load. Build it, or set `RICEMATH_LINDBLAD_LIB`.

The object has the fields `status`, `kind`, `kind_name`, `field`, `reason` and `position`. The `position` is a zero-based index, or `undef`. The object turns into a text message when you print it.

```perl
my $ok = eval { destroy( 3, [ { re => 0, im => 0 } ] ); 1 };
if ( !$ok ) {
    my $error = $@;
    if ( ref $error && $error->isa('Math::RiceMath::Lindblad::Error') ) {
        printf "%s: %s\n", $error->field, $error->reason;
    }
}
```

## Number types

- Numbers are Perl numbers. The `_f32` functions copy them to single precision (about 7 digits). The other functions use double precision (about 16 digits).
- A complex number is a number (real part only) or a hash reference with `re` and `im`.
- A model is a hash reference. `d` is the size. `h` holds `d*d` complex entries. `jumps` holds all jump matrices one after the other. `rates` holds one rate for each jump matrix.

## Accuracy

The library was compared with an independent calculation at high precision (60 digits). The comparison used many cases for each function, in `float64` and in `float32`. A result passes when its largest error is at most `k` times `eps * scale`. Here `eps` is the rounding unit of the number type, and `scale` is the size of the values in the case. The largest error that was found, in units of `eps * scale`, is 1651601581018.6 for `float64` and 3076.4 for `float32`. These checks cover the cases that were tried. They are not a promise for every input. The Perl module calls the C library, which holds the same code as the Rust crate.

## Release notes

Newest first. The notes show only what a Perl user can see. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-lindblad/blob/main/CHANGELOG.md).

- **Unreleased:** The module `Math::RiceMath::Lindblad` has all 41 functions, each with an `_f32` twin. It is not on CPAN. Build it from a checkout.

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-lindblad/issues).

## Technical notes

FFI::Platypus calls the existing C library without an XS build step. The numerical methods stay in the Rust core. Perl only converts arguments and copies results back. Outputs are copied only when the call succeeds.

The gate runs `perl -c` and `podchecker`, then `perlcritic` at severity 3 with `perl/.perlcriticrc`, then `perltidy` with `perl/.perltidyrc`, then `prove -I perl/lib -r perl/t`. An exception to a policy is written on the line as `## no critic (Policy::Name) -- reason`. The reason is required.

The test `perl/t/22-page-examples.t` runs each example of this page and compares its output with the block after it. It skips when FFI::Platypus or the C library is missing.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-lindblad/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-lindblad/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
