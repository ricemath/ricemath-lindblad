# ricemath-lindblad for R

**Languages:** [Rust](https://github.com/ricemath/ricemath-lindblad/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-lindblad/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-lindblad/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-lindblad/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-lindblad/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#vb)

## In plain words

This library tells you how a small quantum system changes in time when it loses energy or
information to its surroundings. You give an energy matrix, jump matrices and rates. It gives the
state at a later time, the steady state, and numbers that describe a state.

## Install

You need R, a C compiler, GNU make and Rust. These steps are for Linux.

```sh
git clone https://github.com/ricemath/ricemath-lindblad
cd ricemath-lindblad
cargo build --release -p ricemath-lindblad-capi
R CMD INSTALL r
```

If you install from a copy of the `r` folder, set `RICEMATH_LINDBLAD_ROOT` to the full path of the
`ricemath-lindblad` folder.

## Example

A qubit starts in the upper level and decays at rate 1. The example asks for the state at time 1.

```r
library(ricemathlindblad)

h <- matrix(0, 2, 2)
rho0 <- diag(c(0, 1))
rho <- evolve_exact(h, list(destroy(2)), 1, rho0, t = 1)
print(round(Re(rho), 6))
print(round(purity_of(rho), 6))
```

Output:

```text
         [,1]     [,2]
[1,] 0.632121 0.000000
[2,] 0.000000 0.367879
[1] 0.534912
```

## Matrices and numbers

Write matrices as usual in R: `m[row, column]`. Numbers may be real or complex. If you give a plain
vector in the place of a matrix, the library reads it row by row. `d` is the number of levels. You
can leave it out when the first matrix is an R matrix. With `single = TRUE` the library computes in
single precision.

## How to read an error

Input that the library cannot use gives an R error of class `lindblad_error`. R does not stop.
The message names the function, the kind of error, the input and the reason. The error object also
has `code`, `kind`, `field`, `reason` and `index`.

```r
e <- tryCatch(destroy(0), lindblad_error = function(e) e)
e$kind   # "invalid_input"
e$field  # "d"
```

## Functions

### complex_expm

**In plain words:** Computes e to the power of a matrix times a number. Use it for exact evolution or for your own linear systems.

`complex_expm(a, t, d = nrow(a), single = FALSE)`

**Inputs:**
- `a`: matrix (for complex_expm its unit is 1 over the unit of t)
- `t`: time, in the time unit of the rates, at least 0
- `d`: number of levels, a whole number from 1 to 256

**Result:** a matrix.

### lindblad_rhs

**In plain words:** Tells you how fast each entry of a state changes right now. Use it when you write your own time-step loop.

`lindblad_rhs(h, jumps, rates, rho, d = nrow(h), single = FALSE)`

**Inputs:**
- `h`: energy matrix, Hermitian matrix of d rows and d columns, in rad per unit time
- `jumps`: list of jump matrices, each a matrix of d rows and d columns, no unit; list() for none
- `rates`: one rate for each jump matrix, 1 per unit time, at least 0
- `rho`: state (density matrix), matrix of d rows and d columns, no unit
- `d`: number of levels, a whole number from 1 to 16

**Result:** a matrix: the change of each entry of the state per unit time.

### liouvillian

**In plain words:** Builds one big matrix that does the same job as the rule above. Use it when you want to study the rule with linear algebra.

`liouvillian(h, jumps, rates, d = nrow(h), single = FALSE)`

**Inputs:**
- `h`: energy matrix, Hermitian matrix of d rows and d columns, in rad per unit time
- `jumps`: list of jump matrices, each a matrix of d rows and d columns, no unit; list() for none
- `rates`: one rate for each jump matrix, 1 per unit time, at least 0
- `d`: number of levels, a whole number from 1 to 16

**Result:** a matrix of d*d rows and d*d columns, 1 per unit time.

### effective_hamiltonian

**In plain words:** Gives the energy matrix with the losses added as a decay. Use it for quantum jump work.

`effective_hamiltonian(h, jumps, rates, d = nrow(h), single = FALSE)`

**Inputs:**
- `h`: energy matrix, Hermitian matrix of d rows and d columns, in rad per unit time
- `jumps`: list of jump matrices, each a matrix of d rows and d columns, no unit; list() for none
- `rates`: one rate for each jump matrix, 1 per unit time, at least 0
- `d`: number of levels, a whole number from 1 to 16

**Result:** a matrix, in rad per unit time.

### evolve_adaptive

**In plain words:** Gives the state after a time t, and picks the step size for you to meet an error limit. Use it when you do not know a good step size.

`evolve_adaptive(h, jumps, rates, rho0, t, tol, d = nrow(h), single = FALSE)`

**Inputs:**
- `h`: energy matrix, Hermitian matrix of d rows and d columns, in rad per unit time
- `jumps`: list of jump matrices, each a matrix of d rows and d columns, no unit; list() for none
- `rates`: one rate for each jump matrix, 1 per unit time, at least 0
- `rho0`: start state, matrix of d rows and d columns, no unit
- `t`: time, in the time unit of the rates, at least 0
- `tol`: relative error limit, no unit
- `d`: number of levels, a whole number from 1 to 16

**Result:** a list: rho, the state at time t, and steps, the number of steps.

### normalize_ket

**In plain words:** Scales a state vector so its length is 1.

`normalize_ket(psi, d = length(psi), single = FALSE)`

**Inputs:**
- `psi`: state vector of d complex numbers, no unit
- `d`: number of levels, a whole number from 1 to 16

**Result:** a list: psi, the vector of length 1, and norm, the old length.

### jump_probabilities

**In plain words:** Tells you how likely each loss channel is to fire now.

`jump_probabilities(h, jumps, rates, psi, d = nrow(h), single = FALSE)`

**Inputs:**
- `h`: energy matrix, Hermitian matrix of d rows and d columns, in rad per unit time
- `jumps`: list of jump matrices, each a matrix of d rows and d columns, no unit; list() for none
- `rates`: one rate for each jump matrix, 1 per unit time, at least 0
- `psi`: state vector of d complex numbers, no unit
- `d`: number of levels, a whole number from 1 to 16

**Result:** a list: probabilities and total, rates in 1 per unit time.

### apply_jump

**In plain words:** Gives the state right after one loss channel fired.

`apply_jump(h, jumps, rates, which, psi, d = nrow(h), single = FALSE)`

**Inputs:**
- `h`: energy matrix, Hermitian matrix of d rows and d columns, in rad per unit time
- `jumps`: list of jump matrices, each a matrix of d rows and d columns, no unit; list() for none
- `rates`: one rate for each jump matrix, 1 per unit time, at least 0
- `which`: number of the jump matrix, counted from 0
- `psi`: state vector of d complex numbers, no unit
- `d`: number of levels, a whole number from 1 to 16

**Result:** the state vector after the jump.

### expectation

**In plain words:** Tells you the average value that a measurement gives on a state. Use it to read out a number such as the mean energy.

`expectation(op, rho, d = nrow(op), single = FALSE)`

**Inputs:**
- `op`: measured quantity, matrix of d rows and d columns, in its own unit
- `rho`: state (density matrix), matrix of d rows and d columns, no unit
- `d`: number of levels, a whole number from 1 to 16

**Result:** one complex number, in the unit of op.

### trace_of

**In plain words:** Tells you the total of the diagonal. Use it to check that a state still has total 1.

`trace_of(a, d = nrow(a), single = FALSE)`

**Inputs:**
- `a`: matrix (for complex_expm its unit is 1 over the unit of t)
- `d`: number of levels, a whole number from 1 to 16

**Result:** one complex number.

### hermiticity_defect

**In plain words:** Tells you how far a matrix is from being Hermitian. Use it to find rounding damage in a state.

`hermiticity_defect(a, d = nrow(a), single = FALSE)`

**Inputs:**
- `a`: matrix (for complex_expm its unit is 1 over the unit of t)
- `d`: number of levels, a whole number from 1 to 16

**Result:** one number, at least 0.

### purity_of

**In plain words:** Tells you if a state is pure or mixed. 1 means pure; a lower number means more mixed.

`purity_of(rho, d = nrow(rho), single = FALSE)`

**Inputs:**
- `rho`: state (density matrix), matrix of d rows and d columns, no unit
- `d`: number of levels, a whole number from 1 to 16

**Result:** one number, no unit.

### hermitian_eigenvalues

**In plain words:** Gives the basic energy-like numbers of a Hermitian matrix, smallest first. Use it to see the spectrum.

`hermitian_eigenvalues(a, d = nrow(a), single = FALSE)`

**Inputs:**
- `a`: matrix (for complex_expm its unit is 1 over the unit of t)
- `d`: number of levels, a whole number from 1 to 16

**Result:** d real numbers, smallest first, in the unit of a.

### von_neumann_entropy

**In plain words:** Tells you how mixed a state is, in one number. 0 means pure; larger means more mixed.

`von_neumann_entropy(rho, d = nrow(rho), single = FALSE)`

**Inputs:**
- `rho`: state (density matrix), matrix of d rows and d columns, no unit
- `d`: number of levels, a whole number from 1 to 16

**Result:** one number, no unit.

### trace_distance

**In plain words:** Tells you how well you can tell two states apart. 0 means equal; 1 means fully different.

`trace_distance(rho, sigma, d = nrow(rho), single = FALSE)`

**Inputs:**
- `rho`: state (density matrix), matrix of d rows and d columns, no unit
- `sigma`: second state, matrix of d rows and d columns, no unit
- `d`: number of levels, a whole number from 1 to 16

**Result:** one number from 0 to 1.

### hermitian_eigensystem

**In plain words:** Gives the eigenvalues and the matching eigenvectors of a Hermitian matrix. Use it when you need the directions too.

`hermitian_eigensystem(a, d = nrow(a), single = FALSE)`

**Inputs:**
- `a`: matrix (for complex_expm its unit is 1 over the unit of t)
- `d`: number of levels, a whole number from 1 to 16

**Result:** a list: values, smallest first, and vectors, one in each column.

### state_fidelity

**In plain words:** Tells you how close two states are. 1 means equal; 0 means fully different.

`state_fidelity(rho, sigma, d = nrow(rho), single = FALSE)`

**Inputs:**
- `rho`: state (density matrix), matrix of d rows and d columns, no unit
- `sigma`: second state, matrix of d rows and d columns, no unit
- `d`: number of levels, a whole number from 1 to 16

**Result:** one number from 0 to 1.

### destroy

**In plain words:** Builds the matrix that removes one quantum from a mode. Use it as a loss channel or to build other operators.

`destroy(d, single = FALSE)`

**Inputs:**
- `d`: number of levels, a whole number from 1 to 16

**Result:** a matrix.

### create

**In plain words:** Builds the matrix that adds one quantum to a mode. Use it with `destroy` to build drive terms.

`create(d, single = FALSE)`

**Inputs:**
- `d`: number of levels, a whole number from 1 to 16

**Result:** a matrix.

### number_operator

**In plain words:** Builds the matrix that counts the quanta. Use it to read the mean number of quanta with `expectation`.

`number_operator(d, single = FALSE)`

**Inputs:**
- `d`: number of levels, a whole number from 1 to 16

**Result:** a matrix.

### thermal_state

**In plain words:** Builds the state of a mode in heat balance. Use it as a start state, or to compare with a steady state.

`thermal_state(d, nbar, single = FALSE)`

**Inputs:**
- `d`: number of levels, a whole number from 1 to 16
- `nbar`: mean number of quanta, no unit, at least 0

**Result:** a matrix.

### coherent_ket

**In plain words:** Builds the state of a mode that acts most like a classical wave. Use it as a start state.

`coherent_ket(d, alpha, single = FALSE)`

**Inputs:**
- `d`: number of levels, a whole number from 1 to 16
- `alpha`: complex amplitude of the coherent state, no unit

**Result:** a state vector of d complex numbers.

### spin_z

**In plain words:** Builds the spin matrix for the z direction, for spin j = (d-1)/2. Use it as an energy term in a magnetic field.

`spin_z(d, single = FALSE)`

**Inputs:**
- `d`: number of levels, a whole number from 1 to 16

**Result:** a matrix.

### spin_raise

**In plain words:** Builds the spin matrix that raises the spin value by one step. Use it to build `spin_x` and `spin_y`, or as a drive.

`spin_raise(d, single = FALSE)`

**Inputs:**
- `d`: number of levels, a whole number from 1 to 16

**Result:** a matrix.

### spin_lower

**In plain words:** Builds the spin matrix that lowers the spin value by one step. Use it as a loss channel for a spin.

`spin_lower(d, single = FALSE)`

**Inputs:**
- `d`: number of levels, a whole number from 1 to 16

**Result:** a matrix.

### spin_x

**In plain words:** Builds the spin matrix for the x direction. Use it as a drive term.

`spin_x(d, single = FALSE)`

**Inputs:**
- `d`: number of levels, a whole number from 1 to 16

**Result:** a matrix.

### spin_y

**In plain words:** Builds the spin matrix for the y direction. Use it as a drive term.

`spin_y(d, single = FALSE)`

**Inputs:**
- `d`: number of levels, a whole number from 1 to 16

**Result:** a matrix.

### propagator

**In plain words:** Builds the matrix that moves any state forward by a time t. Use it when you move many states by the same time.

`propagator(h, jumps, rates, t, d = nrow(h), single = FALSE)`

**Inputs:**
- `h`: energy matrix, Hermitian matrix of d rows and d columns, in rad per unit time
- `jumps`: list of jump matrices, each a matrix of d rows and d columns, no unit; list() for none
- `rates`: one rate for each jump matrix, 1 per unit time, at least 0
- `t`: time, in the time unit of the rates, at least 0
- `d`: number of levels, a whole number from 1 to 16

**Result:** a matrix of d*d rows and d*d columns, no unit.

### evolve_exact

**In plain words:** Gives the state after a time t, with no step error. Use it for small systems when you want the best answer.

`evolve_exact(h, jumps, rates, rho0, t, d = nrow(h), single = FALSE)`

**Inputs:**
- `h`: energy matrix, Hermitian matrix of d rows and d columns, in rad per unit time
- `jumps`: list of jump matrices, each a matrix of d rows and d columns, no unit; list() for none
- `rates`: one rate for each jump matrix, 1 per unit time, at least 0
- `rho0`: start state, matrix of d rows and d columns, no unit
- `t`: time, in the time unit of the rates, at least 0
- `d`: number of levels, a whole number from 1 to 16

**Result:** a matrix.

### two_time_correlation

**In plain words:** Tells you how a measurement now relates to a measurement after a delay. Use it for spectra and decay times.

`two_time_correlation(h, jumps, rates, a, b, rho, tau, d = nrow(h), single = FALSE)`

**Inputs:**
- `h`: energy matrix, Hermitian matrix of d rows and d columns, in rad per unit time
- `jumps`: list of jump matrices, each a matrix of d rows and d columns, no unit; list() for none
- `rates`: one rate for each jump matrix, 1 per unit time, at least 0
- `a`: matrix (for complex_expm its unit is 1 over the unit of t)
- `b`: second operator, matrix of d rows and d columns, in its own unit
- `rho`: state (density matrix), matrix of d rows and d columns, no unit
- `tau`: time lag, in the time unit of the rates, at least 0
- `d`: number of levels, a whole number from 1 to 16

**Result:** one complex number.

### correlation_series

**In plain words:** Does the same for many equally spaced delays. Use it to draw a whole curve.

`correlation_series(h, jumps, rates, a, b, rho, dtau, samples, d = nrow(h), single = FALSE)`

**Inputs:**
- `h`: energy matrix, Hermitian matrix of d rows and d columns, in rad per unit time
- `jumps`: list of jump matrices, each a matrix of d rows and d columns, no unit; list() for none
- `rates`: one rate for each jump matrix, 1 per unit time, at least 0
- `a`: matrix (for complex_expm its unit is 1 over the unit of t)
- `b`: second operator, matrix of d rows and d columns, in its own unit
- `rho`: state (density matrix), matrix of d rows and d columns, no unit
- `dtau`: time between samples, in the time unit of the rates, at least 0
- `samples`: number of samples, a whole number, at most 65536
- `d`: number of levels, a whole number from 1 to 16

**Result:** one complex number for each sample.

### evolve_rk4

**In plain words:** Gives the state after a time t, by a fixed number of equal steps. Use it when you want a fast, simple answer and know the step size is small enough.

`evolve_rk4(h, jumps, rates, rho0, t, steps, d = nrow(h), single = FALSE)`

**Inputs:**
- `h`: energy matrix, Hermitian matrix of d rows and d columns, in rad per unit time
- `jumps`: list of jump matrices, each a matrix of d rows and d columns, no unit; list() for none
- `rates`: one rate for each jump matrix, 1 per unit time, at least 0
- `rho0`: start state, matrix of d rows and d columns, no unit
- `t`: time, in the time unit of the rates, at least 0
- `steps`: number of time steps, a whole number
- `d`: number of levels, a whole number from 1 to 16

**Result:** a matrix.

### evolve_rk4_driven

**In plain words:** Does the same as `evolve_rk4`, but the energy changes with a cosine drive. Use it for a system under a periodic field.

`evolve_rk4_driven(h, jumps, rates, h1, omega, rho0, t, steps, d = nrow(h), single = FALSE)`

**Inputs:**
- `h`: energy matrix, Hermitian matrix of d rows and d columns, in rad per unit time
- `jumps`: list of jump matrices, each a matrix of d rows and d columns, no unit; list() for none
- `rates`: one rate for each jump matrix, 1 per unit time, at least 0
- `h1`: drive matrix, Hermitian matrix of d rows and d columns, in rad per unit time
- `omega`: angular frequency, rad per unit time
- `rho0`: start state, matrix of d rows and d columns, no unit
- `t`: time, in the time unit of the rates, at least 0
- `steps`: number of time steps, a whole number
- `d`: number of levels, a whole number from 1 to 16

**Result:** a matrix.

### steady_state

**In plain words:** Tells you the state that the system reaches after a long time. Use it to see the end point without a time loop.

`steady_state(h, jumps, rates, d = nrow(h), single = FALSE)`

**Inputs:**
- `h`: energy matrix, Hermitian matrix of d rows and d columns, in rad per unit time
- `jumps`: list of jump matrices, each a matrix of d rows and d columns, no unit; list() for none
- `rates`: one rate for each jump matrix, 1 per unit time, at least 0
- `d`: number of levels, a whole number from 1 to 16

**Result:** a matrix.

### no_jump_evolve

**In plain words:** Tells you how a state evolves while no jump happens, and how likely that is.

`no_jump_evolve(h, jumps, rates, psi, t, d = nrow(h), single = FALSE)`

**Inputs:**
- `h`: energy matrix, Hermitian matrix of d rows and d columns, in rad per unit time
- `jumps`: list of jump matrices, each a matrix of d rows and d columns, no unit; list() for none
- `rates`: one rate for each jump matrix, 1 per unit time, at least 0
- `psi`: state vector of d complex numbers, no unit
- `t`: time, in the time unit of the rates, at least 0
- `d`: number of levels, a whole number from 1 to 16

**Result:** a list: psi, the state vector, and survival, the chance of no jump.

### jump_trajectory

**In plain words:** Follows one random history of the system up to time t. You give the random numbers.

`jump_trajectory(h, jumps, rates, psi0, t, uniforms, d = nrow(h), single = FALSE)`

**Inputs:**
- `h`: energy matrix, Hermitian matrix of d rows and d columns, in rad per unit time
- `jumps`: list of jump matrices, each a matrix of d rows and d columns, no unit; list() for none
- `rates`: one rate for each jump matrix, 1 per unit time, at least 0
- `psi0`: start state vector of d complex numbers, no unit
- `t`: time, in the time unit of the rates, at least 0
- `uniforms`: random numbers above 0 and below 1, two for each jump
- `d`: number of levels, a whole number from 1 to 16

**Result:** a list: psi, the state vector at time t, and jumps, their number.

### qubit_relaxation

**In plain words:** Tells you how a free qubit decays and loses its phase over time.

`qubit_relaxation(gamma1, gamma_phi, omega, rho0, t, single = FALSE)`

**Inputs:**
- `gamma1`: decay rate, 1 per unit time, at least 0
- `gamma_phi`: dephasing rate, 1 per unit time, at least 0
- `omega`: angular frequency, rad per unit time
- `rho0`: start state, matrix of d rows and d columns, no unit
- `t`: time, in the time unit of the rates, at least 0

**Result:** a matrix.

### driven_qubit_steady_state

**In plain words:** Tells you the state that a qubit reaches under a steady drive with loss.

`driven_qubit_steady_state(omega_rabi, detuning, gamma1, gamma_phi, single = FALSE)`

**Inputs:**
- `omega_rabi`: drive strength, rad per unit time
- `detuning`: drive frequency minus qubit frequency, rad per unit time
- `gamma1`: decay rate, 1 per unit time, at least 0
- `gamma_phi`: dephasing rate, 1 per unit time, at least 0

**Result:** a matrix.

### qubit_thermal_relaxation

**In plain words:** Tells you how a qubit in a warm bath moves to heat balance.

`qubit_thermal_relaxation(gamma1, nbar, gamma_phi, omega, rho0, t, single = FALSE)`

**Inputs:**
- `gamma1`: decay rate, 1 per unit time, at least 0
- `nbar`: mean number of quanta, no unit, at least 0
- `gamma_phi`: dephasing rate, 1 per unit time, at least 0
- `omega`: angular frequency, rad per unit time
- `rho0`: start state, matrix of d rows and d columns, no unit
- `t`: time, in the time unit of the rates, at least 0

**Result:** a matrix.

### bloch_vector

**In plain words:** Turns a qubit state into three coordinates on a ball. Use it to draw the state.

`bloch_vector(rho, single = FALSE)`

**Inputs:**
- `rho`: state (density matrix), matrix of d rows and d columns, no unit

**Result:** three real numbers x, y, z, no unit.

### bloch_state

**In plain words:** Turns three ball coordinates into a qubit state. It is the reverse of `bloch_vector`.

`bloch_state(x, y, z, single = FALSE)`

**Inputs:**
- `x`: first Bloch component, no unit
- `y`: second Bloch component, no unit
- `z`: third Bloch component, no unit

**Result:** a matrix.

### lindblad_version

Gives the version of the C library.

`lindblad_version()`

**Result:** text.

### error_kind

Gives the kind of an error code.

`error_kind(code)`

**Result:** a whole number.

### error_kind_name

Gives the name of the kind of an error code.

`error_kind_name(code)`

**Result:** text.
## Release notes

- 0.1.1: first R package, with every function of the C library.

## Source

[The source folder of the R package](https://github.com/ricemath/ricemath-lindblad/tree/main/r)

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-lindblad/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-lindblad/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
