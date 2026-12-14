# ricemath-lindblad

**Languages:** [Rust](https://github.com/ricemath/ricemath-lindblad/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-lindblad/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-lindblad/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-lindblad/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#vb)

## In plain words

This library helps you work out how a small quantum system changes when it is not alone. Such a system leaks energy to its surroundings. For example, an atom in an excited state sends out light and falls to its ground state. The library takes a description of the system and gives you the state at a later time, or the state it settles into at the end. It also gives you a way to follow one random history of the system. Physicists, students and engineers who build quantum devices use it. A concrete example: you give it a two-level atom that decays at the rate 1. It tells you that after one unit of time the chance to find the atom still excited is about 0.37. The library works for `f32` and `f64` numbers. It uses no heap memory, and it has no other dependency.

## Words to know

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

## Build a model

A model holds the energy matrix, the jump matrices and the rates of one small quantum system. Every other function that takes a model needs one.

### Model::new

**In plain words:** Packs the energy matrix, the loss channels and their rates into one checked object. You need it before you evolve a state or look for a steady state.

**Inputs:**
- `d`: matrix size (a count, no unit), a whole number from 1 to 16
- `h`: the energy matrix, `d*d` complex numbers, row by row, in angular frequency units (rad per unit time); it must be Hermitian (see Words to know)
- `jumps`: all jump matrices one after the other, `rates.len()*d*d` complex numbers, no unit
- `rates`: one rate for each jump matrix, in 1 per unit time, each at least 0

**Result:** A `Model` that borrows your slices.

**It fails when:** `d` is 0 or above 16; `h` is not Hermitian or has a NaN or infinite entry; a jump entry is NaN or infinite; a rate is negative or not finite.

**Method:** It checks each input and stores the slices; it copies nothing.

### Model::dim

**In plain words:** Tells you the size of the system. Use it when you only hold the model and need the size.

**Inputs:**
- none

**Result:** The size `d`, a whole number from 1 to 16.

**It fails when:** It never fails.

**Method:** It returns the stored size.

### Model::jump_count

**In plain words:** Tells you how many loss channels the model has. Use it to size the list that `jump_probabilities` fills.

**Inputs:**
- none

**Result:** The number of jump matrices, a whole number from 0 up.

**It fails when:** It never fails.

**Method:** It returns the stored count.

### Model::hamiltonian

**In plain words:** Gives you back the energy matrix that you put in. Use it to check what a model holds.

**Inputs:**
- none

**Result:** The slice of `d*d` complex numbers, row by row.

**It fails when:** It never fails.

**Method:** It returns the stored slice.

### Model::jump

**In plain words:** Gives you one jump matrix of the model. Use it to check which channel has which number.

**Inputs:**
- `k`: the number of the jump matrix, from 0 to `jump_count - 1`

**Result:** The slice of `d*d` complex numbers, row by row.

**It fails when:** `k` is too large. The call stops the program, so check `k` first.

**Method:** It returns the slice at position `k`.

### Model::rate

**In plain words:** Gives you the rate of one loss channel. Use it to check the rates that a model holds.

**Inputs:**
- `k`: the number of the jump matrix, from 0 to `jump_count - 1`

**Result:** The rate, in 1 per unit time.

**It fails when:** `k` is too large. The call stops the program, so check `k` first.

**Method:** It returns the stored rate at position `k`.

## Generator and Liouvillian

These functions give the rule that says how a state changes in one moment.

### lindblad_rhs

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

**In plain words:** Builds one big matrix that does the same job as the rule above. Use it when you want to study the rule with linear algebra.

**Inputs:**
- `model`: the model
- `out`: room for `d^2 * d^2` complex numbers
- `work`: scratch space

**Result:** The Liouvillian matrix, row by row, for the row-by-row layout of the state.

**It fails when:** `out` or `work` is too short.

**Method:** It sums the Kronecker products (see Words to know) of the energy and jump matrices.

### effective_hamiltonian

**In plain words:** Gives the energy matrix with the losses added as a decay. Use it for quantum jump work.

**Inputs:**
- `model`: the model
- `out`: room for `d*d` complex numbers

**Result:** The effective energy matrix (not Hermitian when a rate is above 0).

**It fails when:** `out` is too short.

**Method:** It subtracts half of i times each rate times jump-dagger-jump from the energy matrix.

## Operators and states

These functions fill a matrix or a vector that you often need.

### destroy

**In plain words:** Builds the matrix that removes one quantum from a mode. Use it as a loss channel or to build other operators.

**Inputs:**
- `d`: matrix size (a count, no unit), a whole number from 1 to 16
- `out`: room for `d*d` complex numbers

**Result:** `out` holds the matrix, row by row.

**It fails when:** `d` is 0 or above 16, or `out` is too short.

**Method:** It puts the square root of n on the line just above the diagonal.

### create

**In plain words:** Builds the matrix that adds one quantum to a mode. Use it with `destroy` to build drive terms.

**Inputs:**
- `d`: matrix size (a count, no unit), a whole number from 1 to 16
- `out`: room for `d*d` complex numbers

**Result:** `out` holds the matrix, row by row.

**It fails when:** `d` is 0 or above 16, or `out` is too short.

**Method:** It puts the square root of n on the line just below the diagonal.

### number_operator

**In plain words:** Builds the matrix that counts the quanta. Use it to read the mean number of quanta with `expectation`.

**Inputs:**
- `d`: matrix size (a count, no unit), a whole number from 1 to 16
- `out`: room for `d*d` complex numbers

**Result:** `out` holds the matrix, row by row.

**It fails when:** `d` is 0 or above 16, or `out` is too short.

**Method:** It puts 0, 1, 2 and so on on the diagonal.

### thermal_state

**In plain words:** Builds the state of a mode in heat balance. Use it as a start state, or to compare with a steady state.

**Inputs:**
- `d`: matrix size (a count, no unit), a whole number from 1 to 16
- `nbar`: the mean number of quanta (no unit), finite, at least 0
- `out`: room for `d*d` complex numbers

**Result:** `out` holds a diagonal matrix with trace 1.

**It fails when:** `d` is 0 or above 16, `nbar` is negative or not finite, or `out` is too short.

**Method:** It uses weights q^n with q = nbar/(1+nbar) and scales them to sum 1.

### coherent_ket

**In plain words:** Builds the state of a mode that acts most like a classical wave. Use it as a start state.

**Inputs:**
- `d`: matrix size (a count, no unit), a whole number from 1 to 16
- `alpha`: a complex number, finite, with size at most 64
- `out`: room for `d` complex numbers

**Result:** `out` holds a vector with length 1.

**It fails when:** `d` is 0 or above 16, `alpha` is not finite or larger than 64, or `out` is too short.

**Method:** It uses alpha^n / sqrt(n!) and scales the vector to length 1 over the `d` levels.

### spin_z

**In plain words:** Builds the spin matrix for the z direction, for spin j = (d-1)/2. Use it as an energy term in a magnetic field.

**Inputs:**
- `d`: matrix size (a count, no unit), a whole number from 1 to 16
- `out`: room for `d*d` complex numbers

**Result:** `out` holds the matrix, row by row.

**It fails when:** `d` is 0 or above 16, or `out` is too short.

**Method:** It puts the values from -j to +j on the diagonal.

### spin_raise

**In plain words:** Builds the spin matrix that raises the spin value by one step. Use it to build `spin_x` and `spin_y`, or as a drive.

**Inputs:**
- `d`: matrix size (a count, no unit), a whole number from 1 to 16
- `out`: room for `d*d` complex numbers

**Result:** `out` holds the matrix, row by row.

**It fails when:** `d` is 0 or above 16, or `out` is too short.

**Method:** It fills the line below the diagonal with sqrt((k+1)(d-1-k)).

### spin_lower

**In plain words:** Builds the spin matrix that lowers the spin value by one step. Use it as a loss channel for a spin.

**Inputs:**
- `d`: matrix size (a count, no unit), a whole number from 1 to 16
- `out`: room for `d*d` complex numbers

**Result:** `out` holds the matrix, row by row.

**It fails when:** `d` is 0 or above 16, or `out` is too short.

**Method:** It is the transpose of `spin_raise`.

### spin_x

**In plain words:** Builds the spin matrix for the x direction. Use it as a drive term.

**Inputs:**
- `d`: matrix size (a count, no unit), a whole number from 1 to 16
- `out`: room for `d*d` complex numbers

**Result:** `out` holds the matrix, row by row.

**It fails when:** `d` is 0 or above 16, or `out` is too short.

**Method:** It is half of the sum of `spin_raise` and `spin_lower`.

### spin_y

**In plain words:** Builds the spin matrix for the y direction. Use it as a drive term.

**Inputs:**
- `d`: matrix size (a count, no unit), a whole number from 1 to 16
- `out`: room for `d*d` complex numbers

**Result:** `out` holds the matrix, row by row.

**It fails when:** `d` is 0 or above 16, or `out` is too short.

**Method:** It is the difference of `spin_raise` and `spin_lower`, divided by 2i.

## Look at a state

These functions measure a state that you have.

### expectation

**In plain words:** Tells you the average value that a measurement gives on a state. Use it to read out a number such as the mean energy.

**Inputs:**
- `d`: matrix size (a count, no unit), a whole number from 1 to 16
- `op`: the measurement matrix, `d*d` complex numbers
- `rho`: the state, `d*d` complex numbers

**Result:** One complex number, Tr(op rho). For a Hermitian `op` the imaginary part is near 0.

**It fails when:** `d` is 0 or above 16, or an entry is NaN or infinite.

**Method:** It sums op[i][j] times rho[j][i].

### trace_of

**In plain words:** Tells you the total of the diagonal. Use it to check that a state still has total 1.

**Inputs:**
- `d`: matrix size (a count, no unit), a whole number from 1 to 16
- `a`: a matrix, `d*d` complex numbers

**Result:** One complex number.

**It fails when:** `d` is 0 or above 16, or an entry is NaN or infinite.

**Method:** It sums the diagonal.

### hermiticity_defect

**In plain words:** Tells you how far a matrix is from being Hermitian. Use it to find rounding damage in a state.

**Inputs:**
- `d`: matrix size (a count, no unit), a whole number from 1 to 16
- `a`: a matrix, `d*d` complex numbers

**Result:** A real number at least 0; 0 means Hermitian.

**It fails when:** `d` is 0 or above 16, or an entry is NaN or infinite.

**Method:** It takes the largest size of a[i][j] minus the conjugate of a[j][i].

### purity_of

**In plain words:** Tells you if a state is pure or mixed. 1 means pure; a lower number means more mixed.

**Inputs:**
- `d`: matrix size (a count, no unit), a whole number from 1 to 16
- `rho`: the state, `d*d` complex numbers

**Result:** A real number, 1/d to 1 for a true state.

**It fails when:** `d` is 0 or above 16, or an entry is NaN or infinite.

**Method:** It sums rho[i][j] times rho[j][i] and takes the real part.

### hermitian_eigenvalues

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

**In plain words:** Tells you how mixed a state is, in one number. 0 means pure; larger means more mixed.

**Inputs:**
- `d`: matrix size (a count, no unit), a whole number from 1 to 16
- `rho`: the state, Hermitian, `d*d` complex numbers
- `work`: scratch space of `d*d + d` complex numbers

**Result:** A real number from 0 to ln(d), in natural units.

**It fails when:** `d` is 0 or above 16; `rho` is not Hermitian or has a NaN or infinite entry; `work` is too short; the method does not converge.

**Method:** It finds the eigenvalues and sums minus lambda times ln(lambda).

### trace_distance

**In plain words:** Tells you how well you can tell two states apart. 0 means equal; 1 means fully different.

**Inputs:**
- `d`: matrix size (a count, no unit), a whole number from 1 to 16
- `rho`, `sigma`: two Hermitian states, `d*d` complex numbers each
- `work`: scratch space of `d*d + d` complex numbers

**Result:** A real number from 0 to 1 for true states.

**It fails when:** `d` is 0 or above 16; an input is not Hermitian or has a NaN or infinite entry; `work` is too short; the method does not converge.

**Method:** It takes half of the sum of the sizes of the eigenvalues of rho minus sigma.

### state_fidelity

**In plain words:** Tells you how close two states are. 1 means equal; 0 means fully different.

**Inputs:**
- `d`: matrix size (a count, no unit), a whole number from 1 to 16
- `rho`, `sigma`: two Hermitian states, `d*d` complex numbers each
- `work`: scratch space of `4*d*d` complex numbers

**Result:** A real number from 0 to 1 for true states (the squared Uhlmann fidelity).

**It fails when:** `d` is 0 or above 16; an input is not Hermitian or has a NaN or infinite entry; `work` is too short; the method does not converge.

**Method:** It computes the square of the sum of the square roots of the eigenvalues of sqrt(rho) sigma sqrt(rho).

## Matrix exponential

This function is the base of the exact time evolution.

### complex_expm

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

## Time evolution

These functions give the state at a later time.

### propagator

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

## Steady state

This function finds the state that does not change any more.

### steady_state

**In plain words:** Tells you the state that the system reaches after a long time. Use it to see the end point without a time loop.

**Inputs:**
- `model`: the model
- `out`: room for `d*d` complex numbers
- `work`: scratch space

**Result:** `out` holds the steady state, with trace 1.

**It fails when:** A slice is too short, or the steady state is not unique (for example a model with no loss).

**Method:** It solves the Liouvillian equation with the trace row by Gaussian elimination.

## Correlations

These functions tell how a value at one time relates to a value at a later time.

### two_time_correlation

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

## One qubit

A qubit is a system with two levels. These functions give closed formulas for it, with no time stepping.

### qubit_relaxation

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

**In plain words:** Turns a qubit state into three coordinates on a ball. Use it to draw the state.

**Inputs:**
- `rho`: the state, 4 complex numbers, Hermitian
- `out`: room for 3 real numbers

**Result:** `out` holds x, y and z.

**It fails when:** `rho` is not Hermitian or not finite, or `out` is too short.

**Method:** It takes x = 2 Re r10, y = 2 Im r10 and z = r11 - r00.

### bloch_state

**In plain words:** Turns three ball coordinates into a qubit state. It is the reverse of `bloch_vector`.

**Inputs:**
- `x`, `y`, `z`: the coordinates, finite
- `out`: room for 4 complex numbers

**Result:** `out` holds the state.

**It fails when:** A coordinate is not finite, or `out` is too short.

**Method:** It puts (1-z)/2 and (1+z)/2 on the diagonal and (x + i y)/2 below it.

## Quantum jumps

In the jump method you follow one random history of the system instead of the whole state.

### normalize_ket

**In plain words:** Scales a state vector so its length is 1.

**Inputs:**
- `d`: matrix size (a count, no unit), a whole number from 1 to 16
- `psi`: a vector, `d` complex numbers, finite
- `out`: room for `d` complex numbers

**Result:** `out` holds the scaled vector. The function returns the old length.

**It fails when:** `d` is out of range; `psi` is not finite; `out` is too short; `psi` is the zero vector.

**Method:** It divides the vector by its length.

### jump_probabilities

**In plain words:** Tells you how likely each loss channel is to fire now.

**Inputs:**
- `model`: the model
- `psi`: a state vector, `d` complex numbers
- `out`: room for one real number for each jump matrix

**Result:** `out[k]` is the rate of channel k, in 1 per unit time. The function returns the total.

**It fails when:** `psi` is not finite, or `out` is too short.

**Method:** It takes rate k times the squared length of jump matrix k applied to `psi`.

### apply_jump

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

See [CHANGELOG.md](https://github.com/ricemath/ricemath-lindblad/blob/main/CHANGELOG.md) for what is new in each release.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-lindblad/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-lindblad/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
