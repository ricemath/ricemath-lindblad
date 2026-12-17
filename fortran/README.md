# lindblad, for Fortran

**Languages:** [Rust](https://github.com/ricemath/ricemath-lindblad/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-lindblad/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-lindblad/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-lindblad/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-lindblad/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-lindblad/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#vb)

## What it does

This library works out how a small quantum system changes when it is not alone. Such a system leaks energy to its surroundings. The Fortran module `ricemath_lindblad` gives you the same functions as the Rust library. It calls the C library, so you get the same numbers as every other language.

## Install

You need a Fortran compiler (`gfortran`), the Fortran package manager `fpm`, and the C library file `libricemath_lindblad_capi.a` or `.so`.

1. Build the C library: `cargo build --release -p ricemath-lindblad-capi`.
2. Copy the folder `fortran` to your project, or name it in the `[dependencies]` of your `fpm.toml` with a `path`.
3. Build and run with the link flags of the C library:

```
fpm run --link-flag "-Ltarget/release -lricemath_lindblad_capi -ldl -lpthread -lm"
```

There is no release of the package yet. Build it from a checkout.

## Example

This program finds the purity of a qubit state and the norm of a vector.

```fortran
program example
  use, intrinsic :: iso_c_binding
  use ricemath_lindblad
  implicit none
  complex(c_double) :: rho(4), psi(2), ket(2)
  real(c_double) :: purity, norm
  type(rm_error_detail) :: detail

  rho = [(0.75_c_double, 0.0_c_double), (0.0_c_double, 0.0_c_double), &
         (0.0_c_double, 0.0_c_double), (0.25_c_double, 0.0_c_double)]
  if (rm_lindblad_purity_of(2_c_size_t, rho, 4_c_size_t, purity, detail) /= RM_OK) stop 1
  print '(a,f6.3)', "purity: ", purity

  psi = [(3.0_c_double, 0.0_c_double), (4.0_c_double, 0.0_c_double)]
  if (rm_lindblad_normalize_ket(2_c_size_t, psi, 2_c_size_t, ket, 2_c_size_t, norm, detail) &
      /= RM_OK) stop 1
  print '(a,f6.3)', "norm: ", norm
end program example
```

Output:

```
purity:  0.625
norm:  5.000
```

## Errors

Each function returns a status code. `RM_OK` (0) means it worked. Any other code means it failed, and the outputs are not written. Your program does not stop.

- The low byte of the code is the kind: 1 `RM_INVALID_INPUT`, 2 `RM_NO_VALUE`, 3 `RM_NULL_POINTER`, 4 `RM_PANIC`, 5 `RM_UNKNOWN_ERROR`.
- `rm_status_kind(code)` gives the kind. `rm_error_kind_name_f(code)` gives its name, for example `invalid_input`.
- The last argument `detail` (type `rm_error_detail`) holds the code, the name of the field in `field` and an explanation in `reason`.

```fortran
code = rm_lindblad_purity_of(2_c_size_t, rho, 3_c_size_t, purity, detail)
if (code /= RM_OK) print '(a)', rm_error_kind_name_f(rm_status_kind(code))
```

## Number types

The module uses `real(c_double)` and `complex(c_double)`. A matrix is a plain list of `d*d` numbers, row by row. Sizes and lengths are `integer(c_size_t)`. The list is `rm_lindblad_...` for each function below.

## Functions

Every function has the prefix `rm_lindblad_`. Each takes the sizes and lengths of its lists, and ends with `detail`.

### lindblad_rhs

Fortran call: `rm_lindblad_lindblad_rhs`

**In plain words:** Tells you how fast each entry of a state changes right now. Use it when you write your own time-step loop.

**Inputs:**
- `model`: the model
- `rho`: the state, `d*d` complex numbers, trace 1 in normal use, all finite
- `out`: room for `d*d` results
- `work`: scratch space of complex numbers (the Rust docs give the size)

**Result:** `out` holds the rate of change of `rho`, per unit time.

**It fails when:** An input has a NaN or infinite entry, or `out` or `work` is too short.

**Method:** It adds the energy term and one loss term for each jump matrix.

### liouvillian

Fortran call: `rm_lindblad_liouvillian`

**In plain words:** Builds one big matrix that does the same job as the rule above. Use it when you want to study the rule with linear algebra.

**Inputs:**
- `model`: the model
- `out`: room for `d^2 * d^2` complex numbers
- `work`: scratch space

**Result:** The Liouvillian matrix, row by row, for the row-by-row layout of the state.

**It fails when:** `out` or `work` is too short.

**Method:** It sums the Kronecker products (see Words to know) of the energy and jump matrices.

### effective_hamiltonian

Fortran call: `rm_lindblad_effective_hamiltonian`

**In plain words:** Gives the energy matrix with the losses added as a decay. Use it for quantum jump work.

**Inputs:**
- `model`: the model
- `out`: room for `d*d` complex numbers

**Result:** The effective energy matrix (not Hermitian when a rate is above 0).

**It fails when:** `out` is too short.

**Method:** It subtracts half of i times each rate times jump-dagger-jump from the energy matrix.

### destroy

Fortran call: `rm_lindblad_destroy`

**In plain words:** Builds the matrix that removes one quantum from a mode. Use it as a loss channel or to build other operators.

**Inputs:**
- `d`: matrix size (a count, no unit), a whole number from 1 to 16
- `out`: room for `d*d` complex numbers

**Result:** `out` holds the matrix, row by row.

**It fails when:** `d` is 0 or above 16, or `out` is too short.

**Method:** It puts the square root of n on the line just above the diagonal.

### create

Fortran call: `rm_lindblad_create`

**In plain words:** Builds the matrix that adds one quantum to a mode. Use it with `destroy` to build drive terms.

**Inputs:**
- `d`: matrix size (a count, no unit), a whole number from 1 to 16
- `out`: room for `d*d` complex numbers

**Result:** `out` holds the matrix, row by row.

**It fails when:** `d` is 0 or above 16, or `out` is too short.

**Method:** It puts the square root of n on the line just below the diagonal.

### number_operator

Fortran call: `rm_lindblad_number_operator`

**In plain words:** Builds the matrix that counts the quanta. Use it to read the mean number of quanta with `expectation`.

**Inputs:**
- `d`: matrix size (a count, no unit), a whole number from 1 to 16
- `out`: room for `d*d` complex numbers

**Result:** `out` holds the matrix, row by row.

**It fails when:** `d` is 0 or above 16, or `out` is too short.

**Method:** It puts 0, 1, 2 and so on on the diagonal.

### thermal_state

Fortran call: `rm_lindblad_thermal_state`

**In plain words:** Builds the state of a mode in heat balance. Use it as a start state, or to compare with a steady state.

**Inputs:**
- `d`: matrix size (a count, no unit), a whole number from 1 to 16
- `nbar`: the mean number of quanta (no unit), finite, at least 0
- `out`: room for `d*d` complex numbers

**Result:** `out` holds a diagonal matrix with trace 1.

**It fails when:** `d` is 0 or above 16, `nbar` is negative or not finite, or `out` is too short.

**Method:** It uses weights q^n with q = nbar/(1+nbar) and scales them to sum 1.

### coherent_ket

Fortran call: `rm_lindblad_coherent_ket`

**In plain words:** Builds the state of a mode that acts most like a classical wave. Use it as a start state.

**Inputs:**
- `d`: matrix size (a count, no unit), a whole number from 1 to 16
- `alpha`: a complex number, finite, with size at most 64
- `out`: room for `d` complex numbers

**Result:** `out` holds a vector with length 1.

**It fails when:** `d` is 0 or above 16, `alpha` is not finite or larger than 64, or `out` is too short.

**Method:** It uses alpha^n / sqrt(n!) and scales the vector to length 1 over the `d` levels.

### spin_z

Fortran call: `rm_lindblad_spin_z`

**In plain words:** Builds the spin matrix for the z direction, for spin j = (d-1)/2. Use it as an energy term in a magnetic field.

**Inputs:**
- `d`: matrix size (a count, no unit), a whole number from 1 to 16
- `out`: room for `d*d` complex numbers

**Result:** `out` holds the matrix, row by row.

**It fails when:** `d` is 0 or above 16, or `out` is too short.

**Method:** It puts the values from -j to +j on the diagonal.

### spin_raise

Fortran call: `rm_lindblad_spin_raise`

**In plain words:** Builds the spin matrix that raises the spin value by one step. Use it to build `spin_x` and `spin_y`, or as a drive.

**Inputs:**
- `d`: matrix size (a count, no unit), a whole number from 1 to 16
- `out`: room for `d*d` complex numbers

**Result:** `out` holds the matrix, row by row.

**It fails when:** `d` is 0 or above 16, or `out` is too short.

**Method:** It fills the line below the diagonal with sqrt((k+1)(d-1-k)).

### spin_lower

Fortran call: `rm_lindblad_spin_lower`

**In plain words:** Builds the spin matrix that lowers the spin value by one step. Use it as a loss channel for a spin.

**Inputs:**
- `d`: matrix size (a count, no unit), a whole number from 1 to 16
- `out`: room for `d*d` complex numbers

**Result:** `out` holds the matrix, row by row.

**It fails when:** `d` is 0 or above 16, or `out` is too short.

**Method:** It is the transpose of `spin_raise`.

### spin_x

Fortran call: `rm_lindblad_spin_x`

**In plain words:** Builds the spin matrix for the x direction. Use it as a drive term.

**Inputs:**
- `d`: matrix size (a count, no unit), a whole number from 1 to 16
- `out`: room for `d*d` complex numbers

**Result:** `out` holds the matrix, row by row.

**It fails when:** `d` is 0 or above 16, or `out` is too short.

**Method:** It is half of the sum of `spin_raise` and `spin_lower`.

### spin_y

Fortran call: `rm_lindblad_spin_y`

**In plain words:** Builds the spin matrix for the y direction. Use it as a drive term.

**Inputs:**
- `d`: matrix size (a count, no unit), a whole number from 1 to 16
- `out`: room for `d*d` complex numbers

**Result:** `out` holds the matrix, row by row.

**It fails when:** `d` is 0 or above 16, or `out` is too short.

**Method:** It is the difference of `spin_raise` and `spin_lower`, divided by 2i.

### expectation

Fortran call: `rm_lindblad_expectation`

**In plain words:** Tells you the average value that a measurement gives on a state. Use it to read out a number such as the mean energy.

**Inputs:**
- `d`: matrix size (a count, no unit), a whole number from 1 to 16
- `op`: the measurement matrix, `d*d` complex numbers
- `rho`: the state, `d*d` complex numbers

**Result:** One complex number, Tr(op rho). For a Hermitian `op` the imaginary part is near 0.

**It fails when:** `d` is 0 or above 16, or an entry is NaN or infinite.

**Method:** It sums op[i][j] times rho[j][i].

### trace_of

Fortran call: `rm_lindblad_trace_of`

**In plain words:** Tells you the total of the diagonal. Use it to check that a state still has total 1.

**Inputs:**
- `d`: matrix size (a count, no unit), a whole number from 1 to 16
- `a`: a matrix, `d*d` complex numbers

**Result:** One complex number.

**It fails when:** `d` is 0 or above 16, or an entry is NaN or infinite.

**Method:** It sums the diagonal.

### hermiticity_defect

Fortran call: `rm_lindblad_hermiticity_defect`

**In plain words:** Tells you how far a matrix is from being Hermitian. Use it to find rounding damage in a state.

**Inputs:**
- `d`: matrix size (a count, no unit), a whole number from 1 to 16
- `a`: a matrix, `d*d` complex numbers

**Result:** A real number at least 0; 0 means Hermitian.

**It fails when:** `d` is 0 or above 16, or an entry is NaN or infinite.

**Method:** It takes the largest size of a[i][j] minus the conjugate of a[j][i].

### purity_of

Fortran call: `rm_lindblad_purity_of`

**In plain words:** Tells you if a state is pure or mixed. 1 means pure; a lower number means more mixed.

**Inputs:**
- `d`: matrix size (a count, no unit), a whole number from 1 to 16
- `rho`: the state, `d*d` complex numbers

**Result:** A real number, 1/d to 1 for a true state.

**It fails when:** `d` is 0 or above 16, or an entry is NaN or infinite.

**Method:** It sums rho[i][j] times rho[j][i] and takes the real part.

### hermitian_eigenvalues

Fortran call: `rm_lindblad_hermitian_eigenvalues`

**In plain words:** Gives the basic energy-like numbers of a Hermitian matrix, smallest first. Use it to see the spectrum.

**Inputs:**
- `d`: matrix size (a count, no unit), a whole number from 1 to 16
- `a`: a Hermitian matrix, `d*d` complex numbers
- `out`: room for `d` real numbers
- `work`: scratch space of `d*d` complex numbers

**Result:** `out` holds the eigenvalues in rising order.

**It fails when:** `d` is 0 or above 16; `a` is not Hermitian or has a NaN or infinite entry; a slice is too short; the method does not converge.

**Method:** It uses the cyclic Jacobi method with at most 64 sweeps.

### hermitian_eigensystem

Fortran call: `rm_lindblad_hermitian_eigensystem`

**In plain words:** Gives the eigenvalues and the matching eigenvectors of a Hermitian matrix. Use it when you need the directions too.

**Inputs:**
- `d`: matrix size (a count, no unit), a whole number from 1 to 16
- `a`: a Hermitian matrix, `d*d` complex numbers
- `values`: room for `d` real numbers
- `vectors`: room for `d*d` complex numbers
- `work`: scratch space of `d*d` complex numbers

**Result:** `values` in rising order; column k of `vectors` belongs to value k.

**It fails when:** The same causes as `hermitian_eigenvalues`, or `vectors` is too short.

**Method:** It uses the cyclic Jacobi method and keeps the rotations.

### von_neumann_entropy

Fortran call: `rm_lindblad_von_neumann_entropy`

**In plain words:** Tells you how mixed a state is, in one number. 0 means pure; larger means more mixed.

**Inputs:**
- `d`: matrix size (a count, no unit), a whole number from 1 to 16
- `rho`: the state, Hermitian, `d*d` complex numbers
- `work`: scratch space of `d*d + d` complex numbers

**Result:** A real number from 0 to ln(d), in natural units.

**It fails when:** `d` is 0 or above 16; `rho` is not Hermitian or has a NaN or infinite entry; `work` is too short; the method does not converge.

**Method:** It finds the eigenvalues and sums minus lambda times ln(lambda).

### trace_distance

Fortran call: `rm_lindblad_trace_distance`

**In plain words:** Tells you how well you can tell two states apart. 0 means equal; 1 means fully different.

**Inputs:**
- `d`: matrix size (a count, no unit), a whole number from 1 to 16
- `rho`, `sigma`: two Hermitian states, `d*d` complex numbers each
- `work`: scratch space of `d*d + d` complex numbers

**Result:** A real number from 0 to 1 for true states.

**It fails when:** `d` is 0 or above 16; an input is not Hermitian or has a NaN or infinite entry; `work` is too short; the method does not converge.

**Method:** It takes half of the sum of the sizes of the eigenvalues of rho minus sigma.

### state_fidelity

Fortran call: `rm_lindblad_state_fidelity`

**In plain words:** Tells you how close two states are. 1 means equal; 0 means fully different.

**Inputs:**
- `d`: matrix size (a count, no unit), a whole number from 1 to 16
- `rho`, `sigma`: two Hermitian states, `d*d` complex numbers each
- `work`: scratch space of `4*d*d` complex numbers

**Result:** A real number from 0 to 1 for true states (the squared Uhlmann fidelity).

**It fails when:** `d` is 0 or above 16; an input is not Hermitian or has a NaN or infinite entry; `work` is too short; the method does not converge.

**Method:** It computes the square of the sum of the square roots of the eigenvalues of sqrt(rho) sigma sqrt(rho).

### complex_expm

Fortran call: `rm_lindblad_complex_expm`

**In plain words:** Computes e to the power of a matrix times a number. Use it for exact evolution or for your own linear systems.

**Inputs:**
- `n`: matrix size, a whole number from 1 to 256
- `a`: a matrix, `n*n` complex numbers, all finite
- `t`: a real number, finite, any sign
- `out`: room for `n*n` complex numbers
- `work`: scratch space (the Rust docs give the size)

**Result:** `out` holds exp(t a).

**It fails when:** `n` is 0 or above 256; `a` or `t` is not finite; a slice is too short; the size of t a or of the result overflows.

**Method:** It scales the matrix down, sums a Taylor polynomial and squares the result back.

### propagator

Fortran call: `rm_lindblad_propagator`

**In plain words:** Builds the matrix that moves any state forward by a time t. Use it when you move many states by the same time.

**Inputs:**
- `model`: the model
- `t`: time, finite, any sign
- `out`: room for `d^2 * d^2` complex numbers
- `work`: scratch space

**Result:** The matrix exp(S t) of the Liouvillian S.

**It fails when:** `t` is not finite; a slice is too short; the result overflows.

**Method:** It takes the matrix exponential of the Liouvillian times t.

### evolve_exact

Fortran call: `rm_lindblad_evolve_exact`

**In plain words:** Gives the state after a time t, with no step error. Use it for small systems when you want the best answer.

**Inputs:**
- `model`: the model
- `rho0`: the start state, `d*d` complex numbers, all finite
- `t`: time, finite, any sign
- `out`: room for `d*d` complex numbers
- `work`: scratch space

**Result:** `out` holds the state at time t.

**It fails when:** `rho0` or `t` is not finite; a slice is too short; the result overflows.

**Method:** It applies the propagator to the start state.

### evolve_rk4

Fortran call: `rm_lindblad_evolve_rk4`

**In plain words:** Gives the state after a time t, by a fixed number of equal steps. Use it when you want a fast, simple answer and know the step size is small enough.

**Inputs:**
- `model`: the model
- `rho0`: the start state, `d*d` complex numbers
- `t`: time, finite
- `steps`: number of steps, a whole number from 1 to 1048576
- `out`: room for `d*d` complex numbers
- `work`: scratch space of `5*d*d` complex numbers

**Result:** `out` holds the state at time t.

**It fails when:** `rho0` or `t` is not finite; `steps` is 0 or above 1048576; a slice is too short.

**Method:** It uses the classical fourth-order Runge-Kutta method.

### evolve_rk4_driven

Fortran call: `rm_lindblad_evolve_rk4_driven`

**In plain words:** Does the same as `evolve_rk4`, but the energy changes with a cosine drive. Use it for a system under a periodic field.

**Inputs:**
- `model`: the model
- `h1`: the drive matrix, Hermitian, `d*d` complex numbers, same unit as `h`
- `omega`: drive angular frequency, rad per unit time, finite, any sign
- `rho0`: the start state, `d*d` complex numbers
- `t`: time, finite
- `steps`: whole number from 1 to 1048576
- `out`: room for `d*d` complex numbers
- `work`: scratch space of `5*d*d` complex numbers

**Result:** `out` holds the state at time t.

**It fails when:** `h1` is not Hermitian; `omega`, `rho0` or `t` is not finite; `steps` is out of range; a slice is too short.

**Method:** It uses the fourth-order Runge-Kutta method with the energy H + cos(omega s) H1.

### evolve_adaptive

Fortran call: `rm_lindblad_evolve_adaptive`

**In plain words:** Gives the state after a time t, and picks the step size for you to meet an error limit. Use it when you do not know a good step size.

**Inputs:**
- `model`: the model
- `rho0`: the start state, `d*d` complex numbers
- `t`: time, finite, at least 0
- `tol`: the error limit, relative, finite, from 64 times the machine precision to 1/16
- `out`: room for `d*d` complex numbers
- `work`: scratch space

**Result:** `out` holds the state at time t. The function returns the number of accepted steps.

**It fails when:** `t` is negative; `tol` is out of range; `rho0` is not finite; a slice is too short; the method needs more than 100000 attempts.

**Method:** It uses the Dormand-Prince 5(4) pair and changes the step size from the error estimate.

### steady_state

Fortran call: `rm_lindblad_steady_state`

**In plain words:** Tells you the state that the system reaches after a long time. Use it to see the end point without a time loop.

**Inputs:**
- `model`: the model
- `out`: room for `d*d` complex numbers
- `work`: scratch space

**Result:** `out` holds the steady state, with trace 1.

**It fails when:** A slice is too short, or the steady state is not unique (for example a model with no loss).

**Method:** It solves the Liouvillian equation with the trace row by Gaussian elimination.

### two_time_correlation

Fortran call: `rm_lindblad_two_time_correlation`

**In plain words:** Tells you how a measurement now relates to a measurement after a delay. Use it for spectra and decay times.

**Inputs:**
- `model`: the model
- `a`, `b`: two measurement matrices, `d*d` complex numbers each
- `rho`: the state, `d*d` complex numbers
- `tau`: the delay, finite, at least 0
- `work`: scratch space of `4*d^4 + 2*d^2` complex numbers

**Result:** One complex number, C(tau).

**It fails when:** An input is not finite; `tau` is negative; `work` is too short; the exponential overflows.

**Method:** It uses the quantum regression rule with the propagator.

### correlation_series

Fortran call: `rm_lindblad_correlation_series`

**In plain words:** Does the same for many equally spaced delays. Use it to draw a whole curve.

**Inputs:**
- `model`: the model
- `a`, `b`: two measurement matrices, `d*d` complex numbers each
- `rho`: the state, `d*d` complex numbers
- `dtau`: the gap between delays, finite, at least 0
- `out`: room for one complex number for each delay; it must hold at least 1
- `work`: scratch space of `4*d^4 + 2*d^2` complex numbers

**Result:** `out[m]` holds C(m times dtau).

**It fails when:** An input is not finite; `dtau` is negative; `out` is empty; `work` is too short; the exponential overflows.

**Method:** It computes the propagator for `dtau` once and applies it again for each next delay.

### qubit_relaxation

Fortran call: `rm_lindblad_qubit_relaxation`

**In plain words:** Tells you how a free qubit decays and loses its phase over time.

**Inputs:**
- `gamma1`: decay rate, 1 per unit time, at least 0
- `gamma_phi`: dephasing rate, 1 per unit time, at least 0
- `omega`: qubit angular frequency, rad per unit time, finite
- `rho0`: the start state, 4 complex numbers, Hermitian
- `t`: time, finite, at least 0
- `out`: room for 4 complex numbers

**Result:** `out` holds the state at time t.

**It fails when:** A rate is negative, `omega` or `t` is not finite or negative, `rho0` is not Hermitian, or `out` is too short.

**Method:** It uses the closed formulas with exp(-gamma1 t) and exp(-gamma2 t).

### qubit_thermal_relaxation

Fortran call: `rm_lindblad_qubit_thermal_relaxation`

**In plain words:** Tells you how a qubit in a warm bath moves to heat balance.

**Inputs:**
- `gamma1`: decay rate, 1 per unit time, at least 0
- `nbar`: mean number of bath quanta, at least 0
- `gamma_phi`: dephasing rate, at least 0
- `omega`: angular frequency, finite
- `rho0`: the start state, 4 complex numbers, Hermitian
- `t`: time, finite, at least 0
- `out`: room for 4 complex numbers

**Result:** `out` holds the state at time t.

**It fails when:** A rate or `nbar` is negative; `omega` or `t` is not finite; `rho0` is not Hermitian; `out` is too short; a result is not finite.

**Method:** It uses the closed formulas with the total rate gamma1 (2 nbar + 1).

### driven_qubit_steady_state

Fortran call: `rm_lindblad_driven_qubit_steady_state`

**In plain words:** Tells you the state that a qubit reaches under a steady drive with loss.

**Inputs:**
- `omega_rabi`: drive strength, rad per unit time, finite
- `detuning`: drive minus qubit frequency, rad per unit time, finite
- `gamma1`: decay rate, above 0
- `gamma_phi`: dephasing rate, at least 0
- `out`: room for 4 complex numbers

**Result:** `out` holds the steady state.

**It fails when:** `gamma1` is 0 or negative; `gamma_phi` is negative; an input is not finite; `out` is too short.

**Method:** It uses the closed solution of the optical Bloch equations.

### bloch_vector

Fortran call: `rm_lindblad_bloch_vector`

**In plain words:** Turns a qubit state into three coordinates on a ball. Use it to draw the state.

**Inputs:**
- `rho`: the state, 4 complex numbers, Hermitian
- `out`: room for 3 real numbers

**Result:** `out` holds x, y and z.

**It fails when:** `rho` is not Hermitian or not finite, or `out` is too short.

**Method:** It takes x = 2 Re r10, y = 2 Im r10 and z = r11 - r00.

### bloch_state

Fortran call: `rm_lindblad_bloch_state`

**In plain words:** Turns three ball coordinates into a qubit state. It is the reverse of `bloch_vector`.

**Inputs:**
- `x`, `y`, `z`: the coordinates, finite
- `out`: room for 4 complex numbers

**Result:** `out` holds the state.

**It fails when:** A coordinate is not finite, or `out` is too short.

**Method:** It puts (1-z)/2 and (1+z)/2 on the diagonal and (x + i y)/2 below it.

### normalize_ket

Fortran call: `rm_lindblad_normalize_ket`

**In plain words:** Scales a state vector so its length is 1.

**Inputs:**
- `d`: matrix size (a count, no unit), a whole number from 1 to 16
- `psi`: a vector, `d` complex numbers, finite
- `out`: room for `d` complex numbers

**Result:** `out` holds the scaled vector. The function returns the old length.

**It fails when:** `d` is out of range; `psi` is not finite; `out` is too short; `psi` is the zero vector.

**Method:** It divides the vector by its length.

### jump_probabilities

Fortran call: `rm_lindblad_jump_probabilities`

**In plain words:** Tells you how likely each loss channel is to fire now.

**Inputs:**
- `model`: the model
- `psi`: a state vector, `d` complex numbers
- `out`: room for one real number for each jump matrix

**Result:** `out[k]` is the rate of channel k, in 1 per unit time. The function returns the total.

**It fails when:** `psi` is not finite, or `out` is too short.

**Method:** It takes rate k times the squared length of jump matrix k applied to `psi`.

### apply_jump

Fortran call: `rm_lindblad_apply_jump`

**In plain words:** Gives the state right after one loss channel fired.

**Inputs:**
- `model`: the model
- `which`: the channel number, below `jump_count`
- `psi`: a state vector, `d` complex numbers
- `out`: room for `d` complex numbers

**Result:** `out` holds the new vector with length 1.

**It fails when:** `which` is too large; `psi` is not finite; `out` is too short; the channel gives the zero vector.

**Method:** It applies the jump matrix and scales the result to length 1.

### no_jump_evolve

Fortran call: `rm_lindblad_no_jump_evolve`

**In plain words:** Tells you how a state evolves while no jump happens, and how likely that is.

**Inputs:**
- `model`: the model
- `psi`: a state vector, `d` complex numbers
- `t`: time, finite, at least 0
- `out`: room for `d` complex numbers
- `work`: scratch space

**Result:** `out` holds the vector, not scaled. The function returns its squared length: the chance of no jump up to time t.

**It fails when:** `psi` or `t` is not finite; `t` is negative; a slice is too short.

**Method:** It applies exp(-i H_eff t) to the vector.

### jump_trajectory

Fortran call: `rm_lindblad_jump_trajectory`

**In plain words:** Follows one random history of the system up to time t. You give the random numbers.

**Inputs:**
- `model`: the model
- `psi0`: the start vector, `d` complex numbers
- `t`: time, finite, at least 0
- `uniforms`: random numbers, each above 0 and below 1; use two for each jump and the list must be long enough
- `out`: room for `d` complex numbers
- `work`: scratch space

**Result:** `out` holds the vector at time t, with length 1. The function returns the number of jumps.

**It fails when:** An input is not valid; a slice is too short; `psi0` is the zero vector; the random numbers run out; there are more than 4096 jumps.

**Method:** It finds each waiting time by bisection and picks the channel from the second random number.

## Release notes

Newest first. The notes show only what a Fortran user can see.

- **Unreleased:** The Fortran module `ricemath_lindblad` has all 41 functions in double precision. It has no release yet. Build it from a checkout.
- The Rust crate `ricemath-lindblad` 0.1.1 and 0.1.0 are on crates.io. They are not part of the Fortran module.

## Source

The source folder is [fortran](https://github.com/ricemath/ricemath-lindblad/tree/main/fortran).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-lindblad/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-lindblad/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
