# ricemath-lindblad

**Languages:** [Rust](https://github.com/ricemath/ricemath-lindblad/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-lindblad/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-lindblad/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-lindblad/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-lindblad/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-lindblad/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-lindblad/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#vb)

## In plain words

This library calculates how a small quantum system changes as it exchanges energy or information with its surroundings.
It can predict what you will measure later or what the system settles into.

**What you can do with it:**

- [Build a model](#modelnew) from an energy table and descriptions of the surroundings.
- [Prepare a starting <abbr title="The description of a quantum system at one time.">state</abbr>](#operators-and-states), the description of the system at one time.
- [Follow change over time](#time-evolution) to predict the state later.
- [Find a <abbr title="A state that no longer changes in time.">steady state</abbr>](#steady_state), a state that no longer changes.
- [Calculate a measurement average](#expectation) or [compare two states](#state_fidelity).
- [Follow one random history](#jump_trajectory) with sudden changes at random times.
- [Compare measurements at two times](#two_time_correlation).

**Who uses it:**

- Physics students explore how an excited atom emits light and loses energy.
- Quantum physicists calculate how a small system responds to a drive and its surroundings.
- Device engineers estimate how loss affects a two-level device.

**Main topics:**

These English Wikipedia links are optional reading aids.
They are separate from the mathematical source citations in the specifications.
Hover over a marked term for a short definition.

- **Models:** describe the energy and environmental effects in the [<abbr title="The rule for change using the system energy and environmental channels.">Lindblad equation</abbr>](https://en.wikipedia.org/wiki/Lindblad_equation), the rule for change used here.
- **Rules for change:** build the <abbr title="The rule for change written as one large matrix acting on a flattened state.">Liouvillian</abbr> from the model; see the [Liouvillian](https://en.wikipedia.org/wiki/Liouvillian_(quantum_mechanics)).
- **Operators and starting states:** make tables for adding or removing energy units and prepare states; see the [quantum harmonic oscillator](https://en.wikipedia.org/wiki/Quantum_harmonic_oscillator).
- **Measurements and checks:** calculate averages and compare states stored as a <abbr title="A square table of complex numbers describing a quantum state; its diagonal gives level probabilities.">density matrix</abbr>; see the [density matrix](https://en.wikipedia.org/wiki/Density_matrix).
- **Matrix calculations:** compute the <abbr title="The matrix version of e raised to a power, used to advance a constant rule in time.">matrix exponential</abbr>, which advances a constant rule in time; see the [matrix exponential](https://en.wikipedia.org/wiki/Matrix_exponential).
- **Time evolution:** advance a state directly or in small steps with a <abbr title="A numerical method that advances a changing quantity through time in small steps.">Runge–Kutta method</abbr>; see [Runge–Kutta methods](https://en.wikipedia.org/wiki/Runge%E2%80%93Kutta_methods).
- **Steady states:** solve for a state that no longer changes; see a [stationary state](https://en.wikipedia.org/wiki/Stationary_state).
- **Two-time measurements:** find how measurements at different times relate; see [quantum correlation functions](https://en.wikipedia.org/wiki/Correlation_function_(quantum_statistical_mechanics)).
- **Two-level systems:** use direct formulas for a <abbr title="A quantum system with two levels.">qubit</abbr>; see the [qubit](https://en.wikipedia.org/wiki/Qubit).
- **Random histories:** follow a <abbr title="One random history of a quantum system with sudden changes at random times.">quantum jump trajectory</abbr>; see the [quantum jump method](https://en.wikipedia.org/wiki/Quantum_jump_method).

**Worked example: an atom losing energy**

Start with a two-level atom in its excited state.
The ground state is its lower-energy level.
Use [qubit_relaxation](#qubit_relaxation) with `gamma1 = 1` per unit time, `gamma_phi = 0`, `omega = 0` and `t = 1` unit of time.
Here `gamma1` is the energy-loss <abbr title="How fast a channel acts, in inverse time units.">rate</abbr>.
`gamma_phi` controls <abbr title="Loss of the relative phase information between levels.">dephasing</abbr>, the loss of relative phase information.
`omega` is the <abbr title="The rate of phase rotation, measured in radians per unit time.">angular frequency</abbr>.

The input is `rho0 = [0, 0, 0, 1]` in <abbr title="Store the first row, then the second row, and so on in one list.">row-by-row</abbr> order.
Each entry is a <abbr title="A number with a real part and an imaginary part.">complex number</abbr> with imaginary part zero.
The excited-level probability is `exp(-gamma1 * t) = exp(-1)`, about `0.36787944117144233`.
Rounded to two decimal places, this is about `0.37`.
The ground-level probability is `1 - exp(-1)`, about `0.6321205588285577`.
Thus `out` is approximately `[0.6321205588285577, 0, 0, 0.36787944117144233]`.
The probabilities sum to 1.
These results follow the closed formula in [the implementation](../../src/qubit.rs) and are checked against the implementation during validation.

The library supports `f32` and `f64`, the Rust types for 32-bit and 64-bit floating-point numbers.
It uses no heap memory: you supply the storage for inputs, outputs and temporary work.
Its only library dependency is `libm`, which supplies mathematical functions.

## Words to know

The links below are English Wikipedia reading aids, not source citations.

- **[State](https://en.wikipedia.org/wiki/Quantum_state):** the full description of a quantum system at one time, kept here as a density matrix or a state vector.
- **[Density matrix](https://en.wikipedia.org/wiki/Density_matrix):** a square table of complex numbers describing a state. Its diagonal holds the chances to find each level. For a normalized physical state, its trace is 1.
- **[Matrix](https://en.wikipedia.org/wiki/Matrix_(mathematics)):** a rectangular table of numbers. A square matrix has as many rows as columns.
- **[Complex number](https://en.wikipedia.org/wiki/Complex_number):** a number with a real part and an imaginary part.
- **[Hermitian matrix](https://en.wikipedia.org/wiki/Hermitian_matrix):** a matrix equal to its conjugate transpose. Energies and measurements use such matrices.
- **[Conjugate transpose](https://en.wikipedia.org/wiki/Conjugate_transpose):** exchange rows with columns and reverse the sign of each imaginary part.
- **[Hamiltonian](https://en.wikipedia.org/wiki/Hamiltonian_(quantum_mechanics)):** the energy matrix of the system.
- **[Jump operator](https://en.wikipedia.org/wiki/Lindblad_equation):** a matrix describing one way the system loses energy or information to its surroundings. Such channels can also describe energy gained from the surroundings.
- **[Rate](https://en.wikipedia.org/wiki/Rate_(mathematics)):** how fast a channel acts, in 1 per unit time.
- **[Angular frequency](https://en.wikipedia.org/wiki/Angular_frequency):** the rate of phase rotation, in radians per unit time.
- **[Dephasing](https://en.wikipedia.org/wiki/Quantum_decoherence):** loss of the relative phase information between levels.
- **[Lindblad equation](https://en.wikipedia.org/wiki/Lindblad_equation):** the rule for how the state changes in time, using the energy matrix and the environmental channels.
- **[Liouvillian](https://en.wikipedia.org/wiki/Liouvillian_(quantum_mechanics)):** the Lindblad rule written as one large matrix acting on the state written as a long vector.
- **[Steady state](https://en.wikipedia.org/wiki/Stationary_state):** a state that no longer changes.
- **[Trace](https://en.wikipedia.org/wiki/Trace_(linear_algebra)):** the sum of the diagonal entries of a matrix.
- **[Purity](https://en.wikipedia.org/wiki/Purity_(quantum_mechanics)):** a number that tells whether a state is pure (1) or mixed (less than 1).
- **[Eigenvalue and eigenvector](https://en.wikipedia.org/wiki/Eigenvalues_and_eigenvectors):** a number and a direction that a matrix only scales and does not turn.
- **[Entropy](https://en.wikipedia.org/wiki/Von_Neumann_entropy):** a number that tells how mixed a state is.
- **[Fidelity](https://en.wikipedia.org/wiki/Fidelity_of_quantum_states):** a number that tells how close two states are.
- **[Trace distance](https://en.wikipedia.org/wiki/Trace_distance):** a measure of how distinguishable two states are.
- **[Qubit](https://en.wikipedia.org/wiki/Qubit):** a system with two levels.
- **[Bloch vector](https://en.wikipedia.org/wiki/Bloch_sphere):** three real numbers giving the state of a qubit as a point in a ball.
- **[Kronecker product](https://en.wikipedia.org/wiki/Kronecker_product):** a way to join two matrices into one larger matrix.
- **[Quantum jump trajectory](https://en.wikipedia.org/wiki/Quantum_jump_method):** one random history of a system, with sudden jumps at random times.
- **[Ket](https://en.wikipedia.org/wiki/Bra%E2%80%93ket_notation):** a state vector, written as a column of complex numbers.
- **[Normalization](https://en.wikipedia.org/wiki/Quantum_state):** scaling a state so its total probability is 1. A normalized ket has length 1.
- **[Runge–Kutta](https://en.wikipedia.org/wiki/Runge%E2%80%93Kutta_methods):** a way to follow a change in small time steps.
- **[Adaptive step](https://en.wikipedia.org/wiki/Adaptive_step_size):** a time step whose size changes to keep an estimated error within a chosen bound.
- **[Matrix exponential](https://en.wikipedia.org/wiki/Matrix_exponential):** e to the power of a matrix. It gives the exact change for a rule that stays the same in time, up to numerical rounding and approximation.
- **[Propagator](https://en.wikipedia.org/wiki/Propagator):** a matrix that advances a state through a chosen time interval.
- **[Correlation function](https://en.wikipedia.org/wiki/Correlation_function_(quantum_statistical_mechanics)):** a quantity relating measurements at different times.
- **[Row by row](https://en.wikipedia.org/wiki/Row-_and_column-major_order):** store a matrix as one list, with its first row first, then its second row, and so on.
- **Scratch space:** temporary storage you supply for a calculation.

## How the parts fit together

- **Prepare the inputs.** Use [operators and states](#operators-and-states) to build a starting density matrix or a ket. Combine a Hamiltonian, jump operators and rates with [Model::new](#modelnew). The model borrows your input storage.
- **Inspect the rule if needed.** [lindblad_rhs](#lindblad_rhs) gives the current rate of change. [liouvillian](#liouvillian) makes the large matrix for the same rule. [effective_hamiltonian](#effective_hamiltonian) prepares the energy-and-loss matrix for a jump calculation.
- **Choose one way to advance a density matrix.** [evolve_exact](#evolve_exact) applies the matrix exponential for a constant model. Use [propagator](#propagator) when you want to keep the advance matrix. [evolve_rk4](#evolve_rk4) uses fixed steps. [evolve_adaptive](#evolve_adaptive) chooses its step sizes. [evolve_rk4_driven](#evolve_rk4_driven) accepts a drive that changes with time.
- **Choose a different destination if needed.** [steady_state](#steady_state) solves directly for a state that no longer changes. It does not require a time-evolution run first. The [one-qubit formulas](#one-qubit) give direct alternatives for the models they cover. [complex_expm](#complex_expm) also works on general complex matrices without a model.
- **Read the result.** Pass the resulting density matrix to [expectation](#expectation) for an average. Use [trace_of](#trace_of), [hermiticity_defect](#hermiticity_defect) and [purity_of](#purity_of) to check it. Use the [other state tools](#look-at-a-state) for eigenvalues, entropy, distance or fidelity. The [Bloch tools](#bloch_vector) convert between a qubit state and its three coordinates.
- **Relate two times.** [two_time_correlation](#two_time_correlation) takes a model, two measurement matrices, a state and a delay. [correlation_series](#correlation_series) repeats this for a list of delays.
- **Follow individual histories instead.** [normalize_ket](#normalize_ket) prepares a ket. [jump_trajectory](#jump_trajectory) takes the model, ket and uniform numbers you supply. It fills your output ket and returns the number of jumps. [jump_probabilities](#jump_probabilities), [apply_jump](#apply_jump) and [no_jump_evolve](#no_jump_evolve) let you build a custom loop. You average histories yourself.
- **Supply storage throughout.** Inputs flow into the model and the chosen solver. A density-matrix solver fills your output matrix; a trajectory solver fills your output ket. Supply scratch space where the function asks for it. Matrix entries are stored row by row.

![Model inputs lead to either density-matrix calculations or individual ket histories; both lead to measurements.](../images/lindblad-call-flow.svg)

The arrows show alternative routes through the library, not a requirement to call every function.
For a ket history, form a density matrix yourself before using the density-matrix measurement helpers.

![A two-by-two matrix with symbolic entries a, b, c and d is stored as the list a, b, c, d, taking the top row first.](../images/row-major-storage.svg)

The letters are symbolic entries, not measured values: illustration, not to scale.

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
