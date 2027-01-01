# ricemath-lindblad

**Languages:** [Rust](https://github.com/ricemath/ricemath-lindblad/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-lindblad/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-lindblad/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-lindblad/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-lindblad/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-lindblad/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#ada) | [Kotlin](https://github.com/ricemath/ricemath-lindblad/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-lindblad/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-lindblad/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-lindblad/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-lindblad/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-lindblad/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-lindblad/blob/main/cobol/README.md)

## In plain words

This library calculates how a small <abbr title="A system described by quantum mechanics, such as an atom or a few energy levels.">quantum system</abbr> changes as it exchanges energy or information with its surroundings.
It can predict what you will measure later or what the system settles into.

For a function `name`, the plain form takes `f64`; `name_f32` takes `f32` and rounds one time; `name_u` takes measured numbers; and `name_ratio` takes integers and exact ratios. A ratio result is exact when the function has an exact formula. A 64-bit integer that `f64` cannot hold is an error. For example, `thermal_state(2, 0.5, &mut out)` gives diagonal entries `2/3` and `1/3`; using `0.5_f32` gives those values as `f32`; and `thermal_state_ratio(2, (1, 2), &mut out)` accepts the exact input ratio and gives the same state. The complete list is in `docs/number-forms.tsv`.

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
- **Rules for change:** build the <abbr title="The rule for change written as one large matrix acting on a flattened state.">Liouvillian</abbr> from the model; see the [Liouvillian](https://en.wikipedia.org/wiki/Lindbladian).
- **Operators and starting states:** make tables for adding or removing energy units and prepare states; see the [quantum harmonic oscillator](https://en.wikipedia.org/wiki/Quantum_harmonic_oscillator).
- **Measurements and checks:** calculate averages and compare states stored as a <abbr title="A square table of complex numbers describing a quantum state; its diagonal gives level probabilities.">density matrix</abbr>; see the [density matrix](https://en.wikipedia.org/wiki/Density_matrix).
- **Matrix calculations:** compute the <abbr title="The matrix version of e raised to a power, used to advance a constant rule in time.">matrix exponential</abbr>, which advances a constant rule in time; see the [matrix exponential](https://en.wikipedia.org/wiki/Matrix_exponential).
- **Time evolution:** advance a state directly or in small steps with a <abbr title="A numerical method that advances a changing quantity through time in small steps.">Runge–Kutta method</abbr>; see [Runge–Kutta methods](https://en.wikipedia.org/wiki/Runge%E2%80%93Kutta_methods).
- **Steady states:** solve for a state that no longer changes; see a [stationary state](https://en.wikipedia.org/wiki/Stationary_state).
- **Two-time measurements:** find how measurements at different times relate; see [quantum correlation functions](https://en.wikipedia.org/wiki/Correlation_function_(statistical_mechanics)).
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
- **[Liouvillian](https://en.wikipedia.org/wiki/Lindbladian):** the Lindblad rule written as one large matrix acting on the state written as a long vector.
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
- **[Correlation function](https://en.wikipedia.org/wiki/Correlation_function_(statistical_mechanics)):** a quantity relating measurements at different times.
- **[Row by row](https://en.wikipedia.org/wiki/Row-_and_column-major_order):** store a matrix as one list, with its first row first, then its second row, and so on.
- **<abbr title="Temporary storage you supply for a calculation.">Scratch space</abbr>:** temporary storage you supply for a calculation.

- **[Basis](https://en.wikipedia.org/wiki/Basis_(linear_algebra)):** the ordered set of levels used to describe vectors and matrices. The dimension d counts those levels.
- **[Quantum](https://en.wikipedia.org/wiki/Quantum_mechanics):** relating to the laws that describe atoms and other systems where energy and measurement follow quantum mechanics.
- **[Operator](https://en.wikipedia.org/wiki/Operator_(physics)):** a linear rule acting on a state vector. This library represents it as a matrix.
- **[Quantum harmonic oscillator](https://en.wikipedia.org/wiki/Quantum_harmonic_oscillator):** a model with equally spaced energy levels. A mode is one such independent pattern of oscillation.
- **[Quantum and quanta](https://en.wikipedia.org/wiki/Quantum):** one discrete unit of excitation, and the plural of that unit.
- **[Ladder operator](https://en.wikipedia.org/wiki/Ladder_operator):** a matrix that moves a state between adjacent levels with a specified weight.
- **[Spin](https://en.wikipedia.org/wiki/Spin_(physics)):** intrinsic angular momentum. Here j labels the spin and fixes the number of levels as twice j plus one.
- **[Population](https://en.wikipedia.org/wiki/Density_matrix):** a diagonal entry of a density matrix, giving a level probability for a physical state.
- **[Coherence](https://en.wikipedia.org/wiki/Quantum_coherence):** an off-diagonal density-matrix entry that carries information about relative phase.
- **[Phase](https://en.wikipedia.org/wiki/Phase_(waves)):** the position within an oscillation cycle.
- **[Spectrum](https://en.wikipedia.org/wiki/Spectrum_(functional_analysis)):** the set of eigenvalues of a matrix in this finite-dimensional setting.
- **[Derivative](https://en.wikipedia.org/wiki/Derivative):** an instantaneous rate of change. The right-hand side of the evolution equation gives this rate.
- **[Dagger](https://en.wikipedia.org/wiki/Conjugate_transpose):** notation for the conjugate transpose of a matrix.
- **[Norm](https://en.wikipedia.org/wiki/Norm_(mathematics)):** a measure of size. A ket's length is the square root of the sum of its squared component magnitudes.
- **[Identity matrix](https://en.wikipedia.org/wiki/Identity_matrix):** the matrix that leaves a vector unchanged when it multiplies it.
- **[Positive semidefinite](https://en.wikipedia.org/wiki/Definite_matrix):** Hermitian with no negative eigenvalues. A physical density matrix has this property and trace 1.
- **[Floating-point rounding](https://en.wikipedia.org/wiki/Floating-point_arithmetic):** the small changes caused by keeping only a finite number of significant digits.
- **[Machine precision](https://en.wikipedia.org/wiki/Machine_epsilon):** the gap between 1 and the next larger representable number for the chosen float type, also called epsilon.
- **[Overflow](https://en.wikipedia.org/wiki/Floating-point_arithmetic):** a calculation exceeds the available number range. Underflow occurs at the small-magnitude end of that range.
- **[NaN](https://en.wikipedia.org/wiki/NaN):** a floating-point marker meaning not a number. Finite entries exclude both NaN and infinity.
- **[Taylor polynomial](https://en.wikipedia.org/wiki/Taylor_series):** a finite sum of powers used to approximate a function such as the exponential.
- **[Jacobi method](https://en.wikipedia.org/wiki/Jacobi_eigenvalue_algorithm):** repeated coordinate rotations that reduce a Hermitian matrix toward diagonal form. A sweep visits every pair of coordinates.
- **[Gaussian elimination](https://en.wikipedia.org/wiki/Gaussian_elimination):** row operations that reduce a linear system so its unknowns can be found in reverse order.
- **[Pivot](https://en.wikipedia.org/wiki/Pivot_element):** an entry used to divide a row during elimination. Partial pivoting selects a large available entry in the current column.
- **[Singular system](https://en.wikipedia.org/wiki/Invertible_matrix):** a linear system whose matrix has no inverse. A nearly singular system can amplify rounding errors.
- **[Convergence](https://en.wikipedia.org/wiki/Rate_of_convergence):** approaching the desired result as an iterative calculation continues or its steps become smaller.
- **[Local and global error](https://en.wikipedia.org/wiki/Truncation_error_(numerical_integration)):** the error introduced in one time step, and the accumulated error at the final time.
- **[Dormand–Prince method](https://en.wikipedia.org/wiki/Dormand%E2%80%93Prince_method):** a Runge–Kutta pair that uses two orders of approximation to estimate the local error.
- **[Bisection](https://en.wikipedia.org/wiki/Bisection_method):** a search that repeatedly halves an interval containing a solution.
- **[Uniform random number](https://en.wikipedia.org/wiki/Continuous_uniform_distribution):** a random value with equal probability density across its allowed interval. Trajectories use values strictly between 0 and 1.
- **[Ensemble](https://en.wikipedia.org/wiki/Statistical_ensemble_(mathematical_physics)):** a collection of independently sampled histories used to estimate an average state.
- **[Residual](https://en.wikipedia.org/wiki/Errors_and_residuals):** the mismatch left when a computed answer is inserted into its defining equation.
- **[Natural logarithm](https://en.wikipedia.org/wiki/Natural_logarithm):** logarithm to base e, written ln. Entropy using this logarithm is measured in nats.
- **[Rabi frequency](https://en.wikipedia.org/wiki/Rabi_frequency):** the angular-frequency scale of a drive coupling two levels. Detuning is the difference between the drive and qubit frequencies in the convention listed below.
- **[Quantum regression rule](https://en.wikipedia.org/wiki/Correlation_function_(statistical_mechanics)):** the rule used here to evolve a measurement-weighted state when computing an ordered two-time correlation.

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

**More detail:** The result holds references to your energy matrix, jump matrices and rates. Input checks cover systems with 1 to 16 levels and allow zero channels. The [Lindblad equation](https://en.wikipedia.org/wiki/Lindblad_equation) combines energy-driven change with the effect of each channel. Calculations use the lower triangle and real diagonal of the checked energy matrix.

**How it fits:** Build jump matrices with [destroy](#destroy) or [spin_lower](#spin_lower), then pass the model to [evolve_exact](#evolve_exact) or [steady_state](#steady_state).

**Inputs:**
- `d`: matrix size (a count, no unit), a whole number from 1 to 16
- `h`: the energy matrix, `d*d` complex numbers, row by row, in angular frequency units (rad per unit time); it must be Hermitian (see Words to know)
- `jumps`: all jump matrices one after the other, `rates.len()*d*d` complex numbers, no unit
- `rates`: one rate for each jump matrix, in 1 per unit time, each at least 0

**Result:** A `Model` that borrows your slices.

**It fails when:** `d` is 0 or above 16; `h` is not Hermitian or has a NaN or infinite entry; a jump entry is NaN or infinite; a rate is negative or not finite.

**Method:** It checks each input and stores the slices; it copies nothing.

**Sources:** a definition, written out in the method page; status: complete. Method and equations: [docs/methods/model.md#modelnew](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/methods/model.md#modelnew).

### Model::dim

**In plain words:** Tells you the size of the system. Use it when you only hold the model and need the size.

**More detail:** The result counts the basis levels in the checked model. This accessor reads the stored integer without a numerical approximation. The count lies between 1 and 16.

**How it fits:** Use this count to size the state passed to [lindblad_rhs](#lindblad_rhs). Use [Model::jump_count](#modeljump_count) to size channel arrays.

**Inputs:**
- none

**Result:** The size `d`, a whole number from 1 to 16.

**It fails when:** It never fails.

**Method:** It returns the stored size.

**Sources:** a definition, written out in the method page; status: complete. Method and equations: [docs/methods/model.md#model-accessors](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/methods/model.md#model-accessors).

### Model::jump_count

**In plain words:** Tells you how many loss channels the model has. Use it to size the list that `jump_probabilities` fills.

**More detail:** The result is the length of the stored rate list. This accessor counts channels even when their rates are zero. A model with no channels returns zero.

**How it fits:** Use the count to size the output of [jump_probabilities](#jump_probabilities). It also bounds valid indices for [Model::jump](#modeljump) and [Model::rate](#modelrate).

**Inputs:**
- none

**Result:** The number of jump matrices, a whole number from 0 up.

**It fails when:** It never fails.

**Method:** It returns the stored count.

**Sources:** a definition, written out in the method page; status: complete. Method and equations: [docs/methods/model.md#model-accessors](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/methods/model.md#model-accessors).

### Model::hamiltonian

**In plain words:** Gives you back the energy matrix that you put in. Use it to check what a model holds.

**More detail:** The result borrows the original energy matrix without copying entries. This accessor returns all supplied entries in row-by-row order. Later calculations use the lower triangle and real diagonal after the model checks Hermiticity.

**How it fits:** Use [Model::dim](#modeldim) to interpret the matrix size. Use [effective_hamiltonian](#effective_hamiltonian) when you need the decay contribution as well.

**Inputs:**
- none

**Result:** The slice of `d*d` complex numbers, row by row.

**It fails when:** It never fails.

**Method:** It returns the stored slice.

**Sources:** a definition, written out in the method page; status: complete. Method and equations: [docs/methods/model.md#model-accessors](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/methods/model.md#model-accessors).

### Model::jump

**In plain words:** Gives you one jump matrix of the model. Use it to check which channel has which number.

**More detail:** The result borrows one stored channel matrix without copying it. The accessor selects a block of d squared entries by its channel number. Check that the number is below the channel count before calling it.

**How it fits:** Pair the matrix with [Model::rate](#modelrate) at the same index. Check the index against [Model::jump_count](#modeljump_count) first.

**Inputs:**
- `k`: the number of the jump matrix, from 0 to `jump_count - 1`

**Result:** The slice of `d*d` complex numbers, row by row.

**It fails when:** `k` is too large. The call stops the program, so check `k` first.

**Method:** It returns the slice at position `k`.

**Sources:** a definition, written out in the method page; status: complete. Method and equations: [docs/methods/model.md#model-accessors](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/methods/model.md#model-accessors).

### Model::rate

**In plain words:** Gives you the rate of one loss channel. Use it to check the rates that a model holds.

**More detail:** The result is the coefficient multiplying one channel in the Lindblad equation. This accessor reads a stored finite, nonnegative rate. The rate has inverse time units and may be zero.

**How it fits:** Use [Model::jump](#modeljump) at the same index to inspect the matching matrix. [jump_probabilities](#jump_probabilities) combines these rates with the current ket.

**Inputs:**
- `k`: the number of the jump matrix, from 0 to `jump_count - 1`

**Result:** The rate, in 1 per unit time.

**It fails when:** `k` is too large. The call stops the program, so check `k` first.

**Method:** It returns the stored rate at position `k`.

**Sources:** a definition, written out in the method page; status: complete. Method and equations: [docs/methods/model.md#model-accessors](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/methods/model.md#model-accessors).

## Generator and Liouvillian

These functions give the rule that says how a state changes in one moment.

### lindblad_rhs

**In plain words:** Tells you how fast each entry of a state changes right now. Use it when you write your own time-step loop.

**More detail:** The result is the derivative of every density-matrix entry at the current time. The [Lindblad equation](https://en.wikipedia.org/wiki/Lindblad_equation) adds an energy term to the channel terms. The energy term subtracts the two matrix-product orders and multiplies by minus i. Each channel adds the jumped state and subtracts half of each loss-product order. The calculation accepts finite matrices without checking that they are physical states.

**How it fits:** Create the model with [Model::new](#modelnew) first. Use [evolve_rk4](#evolve_rk4) for a ready-made time loop or [liouvillian](#liouvillian) for the same rule as a matrix.

**Inputs:**
- `model`: the model
- `rho`: the state, `d*d` complex numbers, trace 1 in normal use, all finite
- `out`: room for `d*d` results
- `work`: scratch space of complex numbers (the Rust docs give the size)

**Result:** `out` holds the rate of change of `rho`, per unit time.

**It fails when:** An input has a NaN or infinite entry, or `out` or `work` is too short.

**Method:** It adds the energy term and one loss term for each jump matrix.

**Sources:** a definition, written out in the method page; see-also: Lindblad, G. (1976), not read; see-also: Gorini, V. and others (1976), not read; see-also: Breuer, H.-P. and Petruccione, F. (2002), not read; status: complete. Method and equations: [docs/methods/generator.md#lindblad_rhs](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/methods/generator.md#lindblad_rhs).

### liouvillian

**In plain words:** Builds one big matrix that does the same job as the rule above. Use it when you want to study the rule with linear algebra.

**More detail:** The result acts on the state flattened row by row. The [Kronecker product](https://en.wikipedia.org/wiki/Kronecker_product) expresses left and right matrix multiplication as one larger matrix. Multiplying this matrix by the flattened state gives its derivative. Its dimension is d squared, so its entry count grows as d to the fourth power.

**How it fits:** Use [lindblad_rhs](#lindblad_rhs) when you only need one derivative. [propagator](#propagator) exponentiates this matrix to advance a constant model.

**Inputs:**
- `model`: the model
- `out`: room for `d^2 * d^2` complex numbers
- `work`: scratch space

**Result:** The Liouvillian matrix, row by row, for the row-by-row layout of the state.

**It fails when:** `out` or `work` is too short.

**Method:** It sums the Kronecker products (see Words to know) of the energy and jump matrices.

**Sources:** derived in this repository, the derivation is in the method page; see-also: Lindblad, G. (1976), not read; see-also: Breuer, H.-P. and Petruccione, F. (2002), not read; status: complete. Method and equations: [docs/methods/generator.md#liouvillian](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/methods/generator.md#liouvillian).

### effective_hamiltonian

**In plain words:** Gives the energy matrix with the losses added as a decay. Use it for quantum jump work.

**More detail:** The result combines the energy matrix with decay during an interval without a jump. The [quantum jump method](https://en.wikipedia.org/wiki/Quantum_jump_method) subtracts i times half the sum of rate-weighted jump-dagger-jump products. Here dagger means conjugate transpose. The result can be non-Hermitian because it describes loss of survival probability.

**How it fits:** [no_jump_evolve](#no_jump_evolve) uses this matrix to advance a ket between jumps. Use [apply_jump](#apply_jump) for the sudden change when a channel fires.

**Inputs:**
- `model`: the model
- `out`: room for `d*d` complex numbers

**Result:** The effective energy matrix (not Hermitian when a rate is above 0).

**It fails when:** `out` is too short.

**Method:** It subtracts half of i times each rate times jump-dagger-jump from the energy matrix.

**Sources:** a definition, written out in the method page; see-also: Dalibard, J. and others (1992), not read; status: complete. Method and equations: [docs/methods/generator.md#effective_hamiltonian](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/methods/generator.md#effective_hamiltonian).

## Operators and states

These functions fill a matrix or a vector that you often need.

### destroy

**In plain words:** Builds the matrix that removes one quantum from a mode. Use it as a loss channel or to build other operators.

**More detail:** The result lowers a level numbered n to level n minus one with weight square root of n. This is the [ladder operator](https://en.wikipedia.org/wiki/Ladder_operator) for an oscillator. Only the lowest d levels are retained, with d at most 16. The ground level maps to zero.

**How it fits:** Use it as a channel in [Model::new](#modelnew). Pair it with [create](#create) for drive terms or [number_operator](#number_operator) for measurements.

**Inputs:**
- `d`: matrix size (a count, no unit), a whole number from 1 to 16
- `out`: room for `d*d` complex numbers

**Result:** `out` holds the matrix, row by row.

**It fails when:** `d` is 0 or above 16, or `out` is too short.

**Method:** It puts the square root of n on the line just above the diagonal.

**Sources:** a definition, written out in the method page; see-also: Walls, D. F. and Milburn, G. J. (1994), not read; see-also: Gerry, C. C. and Knight, P. L. (2005), not read; status: complete. Method and equations: [docs/methods/operators.md#destroy](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/methods/operators.md#destroy).

### create

**In plain words:** Builds the matrix that adds one quantum to a mode. Use it with `destroy` to build drive terms.

**More detail:** The result raises a level numbered n to level n plus one with weight equal to the square root of the destination level number. It is the conjugate transpose of the oscillator [ladder operator](https://en.wikipedia.org/wiki/Ladder_operator) that lowers levels. The highest retained level maps to zero because the matrix has only d levels. Truncation therefore changes the infinite-oscillator algebra at that boundary.

**How it fits:** Combine it with [destroy](#destroy) to form an oscillator drive. Use [number_operator](#number_operator) to measure level occupation.

**Inputs:**
- `d`: matrix size (a count, no unit), a whole number from 1 to 16
- `out`: room for `d*d` complex numbers

**Result:** `out` holds the matrix, row by row.

**It fails when:** `d` is 0 or above 16, or `out` is too short.

**Method:** It puts the square root of n on the line just below the diagonal.

**Sources:** a definition, written out in the method page; see-also: Walls, D. F. and Milburn, G. J. (1994), not read; see-also: Gerry, C. C. and Knight, P. L. (2005), not read; status: complete. Method and equations: [docs/methods/operators.md#create](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/methods/operators.md#create).

### number_operator

**In plain words:** Builds the matrix that counts the quanta. Use it to read the mean number of quanta with `expectation`.

**More detail:** The result places each oscillator level number on the diagonal. This [number operator](https://en.wikipedia.org/wiki/Number_operator) weights each level probability by its number of quanta. All other entries are zero. The finite basis contains levels 0 through d minus one.

**How it fits:** Pass this matrix to [expectation](#expectation) to obtain the mean occupation. Prepare a comparison state with [thermal_state](#thermal_state).

**Inputs:**
- `d`: matrix size (a count, no unit), a whole number from 1 to 16
- `out`: room for `d*d` complex numbers

**Result:** `out` holds the matrix, row by row.

**It fails when:** `d` is 0 or above 16, or `out` is too short.

**Method:** It puts 0, 1, 2 and so on on the diagonal.

**Sources:** a definition, written out in the method page; see-also: Walls, D. F. and Milburn, G. J. (1994), not read; see-also: Gerry, C. C. and Knight, P. L. (2005), not read; status: complete. Method and equations: [docs/methods/operators.md#number_operator](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/methods/operators.md#number_operator).

### thermal_state

**In plain words:** Builds the state of a mode in heat balance. Use it as a start state, or to compare with a steady state.

**More detail:** The result is a [thermal state](https://en.wikipedia.org/wiki/Density_matrix) restricted to the lowest d oscillator levels. Successive diagonal weights have ratio q, where q is nbar divided by one plus nbar. Dividing by their finite sum gives trace 1. At nbar equal to zero only the ground level is occupied. With truncation, the returned mean occupation need not equal the supplied infinite-oscillator nbar.

**How it fits:** Use [number_operator](#number_operator) with [expectation](#expectation) to check the retained mean occupation. Compare against [steady_state](#steady_state) for a suitable thermal model.

**Inputs:**
- `d`: matrix size (a count, no unit), a whole number from 1 to 16
- `nbar`: the mean number of quanta (no unit), finite, at least 0
- `out`: room for `d*d` complex numbers

**Result:** `out` holds a diagonal matrix with trace 1.

**It fails when:** `d` is 0 or above 16, `nbar` is negative or not finite, or `out` is too short.

**Method:** It uses weights q^n with q = nbar/(1+nbar) and scales them to sum 1.

**Sources:** a definition, written out in the method page; see-also: Walls, D. F. and Milburn, G. J. (1994), not read; see-also: Gerry, C. C. and Knight, P. L. (2005), not read; status: complete. Method and equations: [docs/methods/operators.md#thermal_state](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/methods/operators.md#thermal_state).

### coherent_ket

**In plain words:** Builds the state of a mode that acts most like a classical wave. Use it as a start state.

**More detail:** The result is a normalized [coherent state](https://en.wikipedia.org/wiki/Coherent_state) within the retained oscillator levels. Each amplitude is the previous amplitude times alpha divided by the square root of the new level number. Scaling by a power of two protects normalization from overflow in f32. The supported amplitude magnitude is at most 64 and the basis has at most 16 levels. A large amplitude may require more levels than this truncation retains for a physical approximation.

**How it fits:** Use the ket as input to [jump_trajectory](#jump_trajectory). Use [thermal_state](#thermal_state) when the starting state should be a mixture in heat balance.

**Inputs:**
- `d`: matrix size (a count, no unit), a whole number from 1 to 16
- `alpha`: a complex number, finite, with size at most 64
- `out`: room for `d` complex numbers

**Result:** `out` holds a vector with length 1.

**It fails when:** `d` is 0 or above 16, `alpha` is not finite or larger than 64, or `out` is too short.

**Method:** It uses alpha^n / sqrt(n!) and scales the vector to length 1 over the `d` levels.

**Sources:** a definition, written out in the method page; see-also: Walls, D. F. and Milburn, G. J. (1994), not read; see-also: Gerry, C. C. and Knight, P. L. (2005), not read; status: complete. Method and equations: [docs/methods/operators.md#coherent_ket](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/methods/operators.md#coherent_ket).

### spin_z

**In plain words:** Builds the spin matrix for the z direction, for spin j = (d-1)/2. Use it as an energy term in a magnetic field.

**More detail:** The result is diagonal in the basis ordered from minus j to plus j. For [spin angular momentum](https://en.wikipedia.org/wiki/Spin_(physics)), j is half of d minus one. The diagonal increases by one at each level. The implementation supports 1 to 16 levels and uses units with <abbr title="The reduced Planck constant, set to 1 in this library.">hbar</abbr> equal to 1.

**How it fits:** Combine this matrix with [spin_x](#spin_x) or [spin_y](#spin_y) to build an energy matrix. Supply that matrix to [Model::new](#modelnew).

**Inputs:**
- `d`: matrix size (a count, no unit), a whole number from 1 to 16
- `out`: room for `d*d` complex numbers

**Result:** `out` holds the matrix, row by row.

**It fails when:** `d` is 0 or above 16, or `out` is too short.

**Method:** It puts the values from -j to +j on the diagonal.

**Sources:** a definition, written out in the method page; status: complete. Method and equations: [docs/methods/operators.md#spin_z](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/methods/operators.md#spin_z).

### spin_raise

**In plain words:** Builds the spin matrix that raises the spin value by one step. Use it to build `spin_x` and `spin_y`, or as a drive.

**More detail:** The result moves a spin level up by one. The [ladder operator](https://en.wikipedia.org/wiki/Ladder_operator) weight is the square root of the product of k plus one and d minus one minus k. Here k starts at zero in the lowest spin level. The highest level maps to zero, and d is at most 16.

**How it fits:** Use [spin_lower](#spin_lower) for the reverse direction. [spin_x](#spin_x) and [spin_y](#spin_y) combine both directions.

**Inputs:**
- `d`: matrix size (a count, no unit), a whole number from 1 to 16
- `out`: room for `d*d` complex numbers

**Result:** `out` holds the matrix, row by row.

**It fails when:** `d` is 0 or above 16, or `out` is too short.

**Method:** It fills the line below the diagonal with sqrt((k+1)(d-1-k)).

**Sources:** a definition, written out in the method page; status: complete. Method and equations: [docs/methods/operators.md#spin_raise](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/methods/operators.md#spin_raise).

### spin_lower

**In plain words:** Builds the spin matrix that lowers the spin value by one step. Use it as a loss channel for a spin.

**More detail:** The result moves a spin level down by one. The [ladder operator](https://en.wikipedia.org/wiki/Ladder_operator) matrix is the transpose of the real raising matrix. The lowest spin level maps to zero. The same basis supports 1 to 16 levels.

**How it fits:** Use [spin_raise](#spin_raise) for excitation. Put this lowering matrix into [Model::new](#modelnew) to describe a downward channel.

**Inputs:**
- `d`: matrix size (a count, no unit), a whole number from 1 to 16
- `out`: room for `d*d` complex numbers

**Result:** `out` holds the matrix, row by row.

**It fails when:** `d` is 0 or above 16, or `out` is too short.

**Method:** It is the transpose of `spin_raise`.

**Sources:** a definition, written out in the method page; status: complete. Method and equations: [docs/methods/operators.md#spin_lower](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/methods/operators.md#spin_lower).

### spin_x

**In plain words:** Builds the spin matrix for the x direction. Use it as a drive term.

**More detail:** The result describes the x component of [spin angular momentum](https://en.wikipedia.org/wiki/Spin_(physics)). It takes half the sum of the raising and lowering matrices. The output is Hermitian and uses the basis ordered from minus j to plus j. The supported dimension is 1 to 16.

**How it fits:** Use [spin_y](#spin_y) for the other transverse direction or [spin_z](#spin_z) for the diagonal component. Read a component average with [expectation](#expectation).

**Inputs:**
- `d`: matrix size (a count, no unit), a whole number from 1 to 16
- `out`: room for `d*d` complex numbers

**Result:** `out` holds the matrix, row by row.

**It fails when:** `d` is 0 or above 16, or `out` is too short.

**Method:** It is half of the sum of `spin_raise` and `spin_lower`.

**Sources:** a definition, written out in the method page; status: complete. Method and equations: [docs/methods/operators.md#spin_x](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/methods/operators.md#spin_x).

### spin_y

**In plain words:** Builds the spin matrix for the y direction. Use it as a drive term.

**More detail:** The result describes the y component of [spin angular momentum](https://en.wikipedia.org/wiki/Spin_(physics)). It divides the raising matrix minus the lowering matrix by twice i. Its nonzero entries are imaginary, and the matrix is Hermitian. The supported dimension is 1 to 16.

**How it fits:** Combine it with [spin_x](#spin_x) and [spin_z](#spin_z) to choose a field direction. Use [expectation](#expectation) to read the mean component.

**Inputs:**
- `d`: matrix size (a count, no unit), a whole number from 1 to 16
- `out`: room for `d*d` complex numbers

**Result:** `out` holds the matrix, row by row.

**It fails when:** `d` is 0 or above 16, or `out` is too short.

**Method:** It is the difference of `spin_raise` and `spin_lower`, divided by 2i.

**Sources:** a definition, written out in the method page; status: complete. Method and equations: [docs/methods/operators.md#spin_y](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/methods/operators.md#spin_y).

## Look at a state

These functions measure a state that you have.

### expectation

**In plain words:** Tells you the average value that a measurement gives on a state. Use it to read out a number such as the mean energy.

**More detail:** The result is the [expectation value](https://en.wikipedia.org/wiki/Expectation_value_(quantum_mechanics)) of a measurement for a normalized physical state. The calculation sums each measurement entry times the transposed state entry. It does not conjugate the measurement matrix or normalize the state. It retains complex results and does not require Hermiticity. Floating-point rounding can leave a small imaginary part for a Hermitian measurement.

**How it fits:** Build an occupation measurement with [number_operator](#number_operator). Check state normalization separately with [trace_of](#trace_of).

**Inputs:**
- `d`: matrix size (a count, no unit), a whole number from 1 to 16
- `op`: the measurement matrix, `d*d` complex numbers
- `rho`: the state, `d*d` complex numbers

**Result:** One complex number, Tr(op rho). For a Hermitian `op` the imaginary part is near 0.

**It fails when:** `d` is 0 or above 16, or an entry is NaN or infinite.

**Method:** It sums op[i][j] times rho[j][i].

**Sources:** a definition, written out in the method page; see-also: Nielsen, M. A. and Chuang, I. L. (2000), not read; status: complete. Method and equations: [docs/methods/observe.md#expectation](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/methods/observe.md#expectation).

### trace_of

**In plain words:** Tells you the total of the diagonal. Use it to check that a state still has total 1.

**More detail:** The result is the [trace](https://en.wikipedia.org/wiki/Trace_(linear_algebra)) obtained by adding the diagonal entries. A normalized physical density matrix has trace 1. This function accepts any finite matrix of the stated size, so the result may be complex. Trace alone does not establish that a matrix is a physical state.

**How it fits:** Pair this check with [hermiticity_defect](#hermiticity_defect). Use [expectation](#expectation) for a measurement average.

**Inputs:**
- `d`: matrix size (a count, no unit), a whole number from 1 to 16
- `a`: a matrix, `d*d` complex numbers

**Result:** One complex number.

**It fails when:** `d` is 0 or above 16, or an entry is NaN or infinite.

**Method:** It sums the diagonal.

**Sources:** a definition, written out in the method page; status: complete. Method and equations: [docs/methods/observe.md#trace_of](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/methods/observe.md#trace_of).

### hermiticity_defect

**In plain words:** Tells you how far a matrix is from being Hermitian. Use it to find rounding damage in a state.

**More detail:** The result measures the largest entrywise disagreement with the conjugate transpose. The calculation subtracts each transposed conjugate entry and takes the largest complex magnitude. A [Hermitian matrix](https://en.wikipedia.org/wiki/Hermitian_matrix) gives zero in exact arithmetic. A small value checks symmetry but does not establish trace 1 or nonnegative probabilities.

**How it fits:** Use this after [evolve_rk4](#evolve_rk4) to inspect numerical symmetry errors. Use [trace_of](#trace_of) to check normalization as well.

**Inputs:**
- `d`: matrix size (a count, no unit), a whole number from 1 to 16
- `a`: a matrix, `d*d` complex numbers

**Result:** A real number at least 0; 0 means Hermitian.

**It fails when:** `d` is 0 or above 16, or an entry is NaN or infinite.

**Method:** It takes the largest size of a[i][j] minus the conjugate of a[j][i].

**Sources:** a definition, written out in the method page; status: complete. Method and equations: [docs/methods/observe.md#hermiticity_defect](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/methods/observe.md#hermiticity_defect).

### purity_of

**In plain words:** Tells you if a state is pure or mixed. 1 means pure; a lower number means more mixed.

**More detail:** The result is the real part of the trace of the state matrix squared. For a physical normalized state, [purity](https://en.wikipedia.org/wiki/Purity_(quantum_mechanics)) runs from one divided by d to 1. The function evaluates the products directly without checking Hermiticity or normalization. Values outside that range can therefore indicate invalid input or numerical error.

**How it fits:** Use [von_neumann_entropy](#von_neumann_entropy) for another measure of mixing. Check normalization with [trace_of](#trace_of) before interpreting either measure.

**Inputs:**
- `d`: matrix size (a count, no unit), a whole number from 1 to 16
- `rho`: the state, `d*d` complex numbers

**Result:** A real number, 1/d to 1 for a true state.

**It fails when:** `d` is 0 or above 16, or an entry is NaN or infinite.

**Method:** It sums rho[i][j] times rho[j][i] and takes the real part.

**Sources:** a definition, written out in the method page; status: complete. Method and equations: [docs/methods/observe.md#purity_of](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/methods/observe.md#purity_of).

### hermitian_eigenvalues

**In plain words:** Gives the basic energy-like numbers of a Hermitian matrix, smallest first. Use it to see the spectrum.

**More detail:** The result lists the eigenvalues from smallest to largest. The cyclic [Jacobi method](https://en.wikipedia.org/wiki/Jacobi_eigenvalue_algorithm) rotates pairs of coordinates to reduce entries away from the diagonal. Scaling protects the intermediate calculation, but rounding still affects the result. The method stops when the off-diagonal size is at most machine precision times the matrix size measure. It permits at most 64 sweeps for matrices with at most 16 levels.

**How it fits:** Use [hermitian_eigensystem](#hermitian_eigensystem) when you also need eigenvectors. [von_neumann_entropy](#von_neumann_entropy) uses these eigenvalues to measure mixing.

**Inputs:**
- `d`: matrix size (a count, no unit), a whole number from 1 to 16
- `a`: a Hermitian matrix, `d*d` complex numbers
- `out`: room for `d` real numbers
- `work`: scratch space of `d*d` complex numbers

**Result:** `out` holds the eigenvalues in rising order.

**It fails when:** `d` is 0 or above 16; `a` is not Hermitian or has a NaN or infinite entry; a slice is too short; the method does not converge.

**Method:** It uses the cyclic Jacobi method with at most 64 sweeps.

**Sources:** algorithm: Golub, G. H. and Van Loan, C. F. (2013), not read; status: open: algorithm (cyclic Jacobi); Golub and Van Loan was not read (read: none). Method and equations: [docs/methods/observe.md#hermitian_eigenvalues](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/methods/observe.md#hermitian_eigenvalues).

### hermitian_eigensystem

**In plain words:** Gives the eigenvalues and the matching eigenvectors of a Hermitian matrix. Use it when you need the directions too.

**More detail:** The result pairs each sorted eigenvalue with a column of eigenvectors. The cyclic [Jacobi method](https://en.wikipedia.org/wiki/Jacobi_eigenvalue_algorithm) keeps the coordinate rotations as it reduces the matrix to diagonal form. It uses the same rounding-sensitive stopping rule and limit of 64 sweeps as the eigenvalue-only call. Repeated eigenvalues can have different valid choices of eigenvector directions.

**How it fits:** Choose [hermitian_eigenvalues](#hermitian_eigenvalues) when directions are unnecessary. [state_fidelity](#state_fidelity) uses eigenvectors to construct a matrix square root.

**Inputs:**
- `d`: matrix size (a count, no unit), a whole number from 1 to 16
- `a`: a Hermitian matrix, `d*d` complex numbers
- `values`: room for `d` real numbers
- `vectors`: room for `d*d` complex numbers
- `work`: scratch space of `d*d` complex numbers

**Result:** `values` in rising order; column k of `vectors` belongs to value k.

**It fails when:** The same causes as `hermitian_eigenvalues`, or `vectors` is too short.

**Method:** It uses the cyclic Jacobi method and keeps the rotations.

**Sources:** algorithm: Golub, G. H. and Van Loan, C. F. (2013), not read; status: open: algorithm (cyclic Jacobi with vectors); Golub and Van Loan was not read (read: none). Method and equations: [docs/methods/observe.md#hermitian_eigensystem](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/methods/observe.md#hermitian_eigensystem).

### von_neumann_entropy

**In plain words:** Tells you how mixed a state is, in one number. 0 means pure; larger means more mixed.

**More detail:** The result is [von Neumann entropy](https://en.wikipedia.org/wiki/Von_Neumann_entropy) in natural logarithm units called nats. The calculation sums minus each positive eigenvalue times its logarithm. It skips zero and negative eigenvalues rather than validating positivity. The range from zero to the logarithm of d applies to physical normalized states. The eigenvalue calculation inherits the Jacobi convergence limit.

**How it fits:** Use [purity_of](#purity_of) for a mixing measure that avoids an eigenvalue calculation. Use [hermitian_eigenvalues](#hermitian_eigenvalues) to inspect the values behind the entropy.

**Inputs:**
- `d`: matrix size (a count, no unit), a whole number from 1 to 16
- `rho`: the state, Hermitian, `d*d` complex numbers
- `work`: scratch space of `d*d + d` complex numbers

**Result:** A real number from 0 to ln(d), in natural units.

**It fails when:** `d` is 0 or above 16; `rho` is not Hermitian or has a NaN or infinite entry; `work` is too short; the method does not converge.

**Method:** It finds the eigenvalues and sums minus lambda times ln(lambda).

**Sources:** a definition, written out in the method page; see-also: Nielsen, M. A. and Chuang, I. L. (2000), not read; status: complete. Method and equations: [docs/methods/observe.md#von_neumann_entropy](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/methods/observe.md#von_neumann_entropy).

### trace_distance

**In plain words:** Tells you how well you can tell two states apart. 0 means equal; 1 means fully different.

**More detail:** The result is the [trace distance](https://en.wikipedia.org/wiki/Trace_distance) between two physical states. Subtracting the matrices gives a Hermitian difference. The calculation finds its eigenvalues and sums half their absolute values. The range from zero to 1 assumes both inputs are normalized physical states. The function checks Hermiticity but does not validate positivity or unit trace.

**How it fits:** Use [state_fidelity](#state_fidelity) for an overlap-based comparison. Check each trace with [trace_of](#trace_of) before interpreting the distance.

**Inputs:**
- `d`: matrix size (a count, no unit), a whole number from 1 to 16
- `rho`, `sigma`: two Hermitian states, `d*d` complex numbers each
- `work`: scratch space of `d*d + d` complex numbers

**Result:** A real number from 0 to 1 for true states.

**It fails when:** `d` is 0 or above 16; an input is not Hermitian or has a NaN or infinite entry; `work` is too short; the method does not converge.

**Method:** It takes half of the sum of the sizes of the eigenvalues of rho minus sigma.

**Sources:** a definition, written out in the method page; see-also: Nielsen, M. A. and Chuang, I. L. (2000), not read; status: complete. Method and equations: [docs/methods/observe.md#trace_distance](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/methods/observe.md#trace_distance).

### state_fidelity

**In plain words:** Tells you how close two states are. 1 means equal; 0 means fully different.

**More detail:** The result is the squared [Uhlmann fidelity](https://en.wikipedia.org/wiki/Fidelity_of_quantum_states). The calculation builds the square root of rho and places sigma between two copies of it. It sums the square roots of the resulting eigenvalues and squares that sum. Negative eigenvalues are clamped to zero before taking square roots. The range from zero to 1 assumes physical normalized inputs, which the function does not fully validate.

**How it fits:** Use [trace_distance](#trace_distance) to measure distinguishability instead of overlap. [hermitian_eigensystem](#hermitian_eigensystem) supplies the matrix decomposition used here.

**Inputs:**
- `d`: matrix size (a count, no unit), a whole number from 1 to 16
- `rho`, `sigma`: two Hermitian states, `d*d` complex numbers each
- `work`: scratch space of `4*d*d` complex numbers

**Result:** A real number from 0 to 1 for true states (the squared Uhlmann fidelity).

**It fails when:** `d` is 0 or above 16; an input is not Hermitian or has a NaN or infinite entry; `work` is too short; the method does not converge.

**Method:** It computes the square of the sum of the square roots of the eigenvalues of sqrt(rho) sigma sqrt(rho).

**Sources:** no source named; status: open: published formula (Uhlmann, Jozsa); the sources are not in the register and were not read. Method and equations: [docs/methods/observe.md#state_fidelity](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/methods/observe.md#state_fidelity).

## Matrix exponential

This function is the base of the exact time evolution.

### complex_expm

**In plain words:** Computes e to the power of a matrix times a number. Use it for exact evolution or for your own linear systems.

**More detail:** The result is a [matrix exponential](https://en.wikipedia.org/wiki/Matrix_exponential), rather than separate exponentials of its entries. Scaling and squaring first reduces the matrix size measure to at most one half. A [Taylor polynomial](https://en.wikipedia.org/wiki/Taylor_series) of degree 16 for f64 or 8 for f32 approximates the reduced exponential. Repeated squaring restores the requested scale. The reduced-series remainder is below machine precision, but rounding can grow during squaring. Matrices may have 1 to 256 rows, and overflow can prevent a result.

**How it fits:** Use [propagator](#propagator) to exponentiate a model directly. [no_jump_evolve](#no_jump_evolve) uses this calculation for a ket between jumps.

**Inputs:**
- `n`: matrix size, a whole number from 1 to 256
- `a`: a matrix, `n*n` complex numbers, all finite
- `t`: a real number, finite, any sign
- `out`: room for `n*n` complex numbers
- `work`: scratch space (the Rust docs give the size)

**Result:** `out` holds exp(t a).

**It fails when:** `n` is 0 or above 256; `a` or `t` is not finite; a slice is too short; the size of t a or of the result overflows.

**Method:** It scales the matrix down, sums a Taylor polynomial and squares the result back.

**Sources:** algorithm: Moler, C. and Van Loan, C. (2003), not read; algorithm: Higham, N. J. (2005), not read; status: open: algorithm; Moler and Van Loan, and Higham, were not read (read: none). Method and equations: [docs/methods/expm.md#complex_expm](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/methods/expm.md#complex_expm).

## Time evolution

These functions give the state at a later time.

### propagator

**In plain words:** Builds the matrix that moves any state forward by a time t. Use it when you move many states by the same time.

**More detail:** The result advances a flattened state by the requested time for a constant model. It applies the [matrix exponential](https://en.wikipedia.org/wiki/Matrix_exponential) to time multiplied by the Liouvillian. There is no time-step discretization, but the exponential still has approximation and rounding errors. Finite negative times are accepted, although backward evolution need not preserve physical states.

**How it fits:** Use [evolve_exact](#evolve_exact) to apply the matrix to one starting state. Use [liouvillian](#liouvillian) to inspect the rule before exponentiating it.

**Inputs:**
- `model`: the model
- `t`: time, finite, any sign
- `out`: room for `d^2 * d^2` complex numbers
- `work`: scratch space

**Result:** The matrix exp(S t) of the Liouvillian S.

**It fails when:** `t` is not finite; a slice is too short; the result overflows.

**Method:** It takes the matrix exponential of the Liouvillian times t.

**Sources:** derived in this repository, the derivation is in the method page; see-also: Breuer, H.-P. and Petruccione, F. (2002), not read; status: complete. Method and equations: [docs/methods/propagate.md#propagator](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/methods/propagate.md#propagator).

### evolve_exact

**In plain words:** Gives the state after a time t, with no step error. Use it for small systems when you want the best answer.

**More detail:** The result is the propagated density matrix for a constant model. The [matrix exponential](https://en.wikipedia.org/wiki/Matrix_exponential) advances the row-by-row state vector in one calculation. Exact here means there is no time-step discretization error. Polynomial approximation and floating-point rounding still limit accuracy. The function accepts finite negative times without checking whether the resulting matrix is a physical state.

**How it fits:** Use [propagator](#propagator) when several states need the same advance matrix. Choose [evolve_adaptive](#evolve_adaptive) when you prefer to advance the state in controlled steps.

**Inputs:**
- `model`: the model
- `rho0`: the start state, `d*d` complex numbers, all finite
- `t`: time, finite, any sign
- `out`: room for `d*d` complex numbers
- `work`: scratch space

**Result:** `out` holds the state at time t.

**It fails when:** `rho0` or `t` is not finite; a slice is too short; the result overflows.

**Method:** It applies the propagator to the start state.

**Sources:** derived in this repository, the derivation is in the method page; see-also: Breuer, H.-P. and Petruccione, F. (2002), not read; status: complete. Method and equations: [docs/methods/propagate.md#evolve_exact](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/methods/propagate.md#evolve_exact).

### evolve_rk4

**In plain words:** Gives the state after a time t, by a fixed number of equal steps. Use it when you want a fast, simple answer and know the step size is small enough.

**More detail:** The result approximates the state using equal time steps. The classical [fourth-order Runge–Kutta method](https://en.wikipedia.org/wiki/Runge%E2%80%93Kutta_methods) combines four derivative samples per step. For smooth solutions in the convergent regime, the total step error decreases as the fourth power of the step size. The code accepts 1 to 1048576 steps but does not estimate the error. Steps that are too large can give unstable or unphysical results.

**How it fits:** Compare with [evolve_exact](#evolve_exact) or increase the step count to assess accuracy. Choose [evolve_adaptive](#evolve_adaptive) for automatic local error control.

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

**Sources:** algorithm: Butcher, J. C. (2016), not read; see-also: Breuer, H.-P. and Petruccione, F. (2002), not read; status: open: algorithm (classical Runge-Kutta 4); the books were not read (read: none). Method and equations: [docs/methods/rk4.md#evolve_rk4](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/methods/rk4.md#evolve_rk4).

### evolve_rk4_driven

**In plain words:** Does the same as `evolve_rk4`, but the energy changes with a cosine drive. Use it for a system under a periodic field.

**More detail:** The result follows a model with an added cosine energy term. The [fourth-order Runge–Kutta method](https://en.wikipedia.org/wiki/Runge%E2%80%93Kutta_methods) samples the time-dependent energy at its stage times. The added matrix is multiplied by the cosine of drive frequency times stage time. The code accepts 1 to 1048576 equal steps without an error estimate. Resolve both the drive oscillation and the loss times with sufficiently small steps.

**How it fits:** Use [evolve_rk4](#evolve_rk4) when the energy is constant. Use [driven_qubit_steady_state](#driven_qubit_steady_state) only when its specific two-level steady-drive model applies.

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

**Sources:** algorithm: Butcher, J. C. (2016), not read; status: open: algorithm (classical Runge-Kutta 4 with a driven term); the book was not read (read: none). Method and equations: [docs/methods/rk4.md#evolve_rk4_driven](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/methods/rk4.md#evolve_rk4_driven).

### evolve_adaptive

**In plain words:** Gives the state after a time t, and picks the step size for you to meet an error limit. Use it when you do not know a good step size.

**More detail:** The result advances the state with an automatically adjusted step size. The [Dormand–Prince method](https://en.wikipedia.org/wiki/Dormand%E2%80%93Prince_method) compares fifth-order and fourth-order estimates to estimate local error. It accepts a step when that estimate is within tol times the larger of 1 and the largest state-entry magnitude. This controls an estimate of local error rather than guaranteeing the final global error. The allowed tol runs from 64 times machine precision to one sixteenth. More than 100000 attempts gives a failure.

**How it fits:** Use [evolve_exact](#evolve_exact) as a comparison for a constant model. Use [evolve_rk4](#evolve_rk4) when a fixed step count is part of your calculation.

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

**Sources:** algorithm: Dormand, J. R. and Prince, P. J. (1980), not read; see-also: Hairer, E. and others (1993), not read; status: open: algorithm; the Dormand-Prince paper and the book were not read (read: none). Method and equations: [docs/methods/adaptive.md#evolve_adaptive](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/methods/adaptive.md#evolve_adaptive).

## Steady state

This function finds the state that does not change any more.

### steady_state

**In plain words:** Tells you the state that the system reaches after a long time. Use it to see the end point without a time loop.

**More detail:** The result solves for a trace-one state whose Lindblad derivative vanishes. [Gaussian elimination](https://en.wikipedia.org/wiki/Gaussian_elimination) replaces one Liouvillian row with the trace constraint and solves the resulting system. Partial pivot selection chooses the largest available entry in each column. A pivot at or below d squared times machine precision times the largest entry size is rejected. The solver requires a unique numerical solution and can reject a nearly singular system.

**How it fits:** Use [lindblad_rhs](#lindblad_rhs) to check the residual rate of change. For the specified driven two-level model, [driven_qubit_steady_state](#driven_qubit_steady_state) gives a direct alternative.

**Inputs:**
- `model`: the model
- `out`: room for `d*d` complex numbers
- `work`: scratch space

**Result:** `out` holds the steady state, with trace 1.

**It fails when:** A slice is too short, or the steady state is not unique (for example a model with no loss).

**Method:** It solves the Liouvillian equation with the trace row by Gaussian elimination.

**Sources:** algorithm: Golub, G. H. and Van Loan, C. F. (2013), not read; see-also: Breuer, H.-P. and Petruccione, F. (2002), not read; status: open: algorithm (Gaussian elimination with pivoting); the books were not read (read: none). Method and equations: [docs/methods/steady.md#steady_state](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/methods/steady.md#steady_state).

## Correlations

These functions tell how a value at one time relates to a value at a later time.

### two_time_correlation

**In plain words:** Tells you how a measurement now relates to a measurement after a delay. Use it for spectra and decay times.

**More detail:** The result is the ordered correlation of measurement a after a delay with measurement b at the starting time. The [quantum regression rule](https://en.wikipedia.org/wiki/Correlation_function_(statistical_mechanics)) first multiplies b by rho. It evolves that product with the same constant-model propagator and takes the trace after multiplying by a. The delay must be nonnegative, and the result inherits matrix-exponential approximation and rounding errors. Its units are the product of the two measurement units.

**How it fits:** Use [correlation_series](#correlation_series) for many equally spaced delays. Use [expectation](#expectation) when you need only a single-time average.

**Inputs:**
- `model`: the model
- `a`, `b`: two measurement matrices, `d*d` complex numbers each
- `rho`: the state, `d*d` complex numbers
- `tau`: the delay, finite, at least 0
- `work`: scratch space of `4*d^4 + 2*d^2` complex numbers

**Result:** One complex number, C(tau).

**It fails when:** An input is not finite; `tau` is negative; `work` is too short; the exponential overflows.

**Method:** It uses the quantum regression rule with the propagator.

**Sources:** formula: Breuer, H.-P. and Petruccione, F. (2002), not read; status: open: published rule (quantum regression); Breuer and Petruccione was not read (read: none). Method and equations: [docs/methods/propagate.md#two_time_correlation](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/methods/propagate.md#two_time_correlation).

### correlation_series

**In plain words:** Does the same for many equally spaced delays. Use it to draw a whole curve.

**More detail:** The result is a list of ordered correlations starting at zero delay. The [quantum regression rule](https://en.wikipedia.org/wiki/Correlation_function_(statistical_mechanics)) starts from b times rho. One propagator advances this product repeatedly by dtau. Each output is the trace after multiplication by a. Reusing the propagator saves exponential calculations, while rounding can accumulate along the series. The output must contain at least one entry, and dtau may be zero.

**How it fits:** Use [two_time_correlation](#two_time_correlation) for one delay. [propagator](#propagator) provides the repeated advance used by this series.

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

**Sources:** the same calculation as two_time_correlation; status: open: same as `two_time_correlation`, which is open.

## One qubit

A qubit is a system with two levels. These functions give closed formulas for it, with no time stepping.

### qubit_relaxation

**In plain words:** Tells you how a free qubit decays and loses its phase over time.

**More detail:** The result follows energy loss and phase loss in the ground/excited basis. The [amplitude damping](https://en.wikipedia.org/wiki/Amplitude_damping_channel) formula multiplies excited population by the exponential of minus gamma1 times time. Coherence rotates at omega and decays at gamma1 divided by two plus gamma_phi. An exponential-minus-one calculation avoids subtracting nearly equal numbers for very short decay times. The formula requires nonnegative rates and time, while finite omega may have either sign.

**How it fits:** Use [qubit_thermal_relaxation](#qubit_thermal_relaxation) when the bath can also excite the qubit. Convert the result with [bloch_vector](#bloch_vector) to plot its motion.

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

**Sources:** formula: Breuer, H.-P. and Petruccione, F. (2002), not read; formula: Allen, L. and Eberly, J. H. (1975), not read; status: open: published closed form; the books were not read (read: none). Method and equations: [docs/methods/qubit.md#qubit_relaxation](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/methods/qubit.md#qubit_relaxation).

### qubit_thermal_relaxation

**In plain words:** Tells you how a qubit in a warm bath moves to heat balance.

**More detail:** The result includes both downward and upward transitions in a [thermal bath](https://en.wikipedia.org/wiki/Heat_bath). The downward rate is gamma1 multiplied by (nbar + 1). The upward rate is gamma1 multiplied by nbar. The excited population approaches nbar divided by twice nbar plus one at total rate gamma1 times twice nbar plus one. Coherence decays at half that total rate plus gamma_phi. The code rejects nonfinite output, including overflow in the thermal-rate calculation.

**How it fits:** Use [qubit_relaxation](#qubit_relaxation) for the zero-temperature case. Use [bloch_vector](#bloch_vector) to display the returned state.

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

**Sources:** formula: Breuer, H.-P. and Petruccione, F. (2002), not read; status: open: published closed form; the book was not read (read: none). Method and equations: [docs/methods/qubit.md#qubit_thermal_relaxation](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/methods/qubit.md#qubit_thermal_relaxation).

### driven_qubit_steady_state

**In plain words:** Tells you the state that a qubit reaches under a steady drive with loss.

**More detail:** The result balances a steady drive against relaxation and dephasing. The closed solution of the [optical Bloch equations](https://en.wikipedia.org/wiki/Optical_Bloch_equations) gives the populations and coherence directly. Scaling all frequencies and rates by a common power of two protects intermediate products from overflow. The decay rate gamma1 must be strictly positive. There is no time-step error, but floating-point rounding remains.

**How it fits:** Use [steady_state](#steady_state) for a more general model. Use [bloch_vector](#bloch_vector) to express this two-level result as three real coordinates.

**Inputs:**
- `omega_rabi`: drive strength, rad per unit time, finite
- `detuning`: drive minus qubit frequency, rad per unit time, finite
- `gamma1`: decay rate, above 0
- `gamma_phi`: dephasing rate, at least 0
- `out`: room for 4 complex numbers

**Result:** `out` holds the steady state.

**It fails when:** `gamma1` is 0 or negative; `gamma_phi` is negative; an input is not finite; `out` is too short.

**Method:** It uses the closed solution of the optical Bloch equations.

**Sources:** formula: Allen, L. and Eberly, J. H. (1975), not read; see-also: Breuer, H.-P. and Petruccione, F. (2002), not read; status: open: published closed form (optical Bloch equations); the books were not read (read: none). Method and equations: [docs/methods/qubit.md#driven_qubit_steady_state](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/methods/qubit.md#driven_qubit_steady_state).

### bloch_vector

**In plain words:** Turns a qubit state into three coordinates on a ball. Use it to draw the state.

**More detail:** The result gives the three coordinates of the [Bloch vector](https://en.wikipedia.org/wiki/Bloch_sphere) in the library ground/excited convention. It doubles the real and imaginary parts of the lower off-diagonal entry for x and y. It subtracts ground population from excited population for z. A physical trace-one state lies within the unit ball, but the function does not check positivity or unit trace.

**How it fits:** Use [bloch_state](#bloch_state) to convert coordinates back to a matrix. Apply this conversion after [qubit_relaxation](#qubit_relaxation) to draw the decay.

**Inputs:**
- `rho`: the state, 4 complex numbers, Hermitian
- `out`: room for 3 real numbers

**Result:** `out` holds x, y and z.

**It fails when:** `rho` is not Hermitian or not finite, or `out` is too short.

**Method:** It takes x = 2 Re r10, y = 2 Im r10 and z = r11 - r00.

**Sources:** a definition, written out in the method page; status: complete. Method and equations: [docs/methods/qubit.md#bloch_vector](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/methods/qubit.md#bloch_vector).

### bloch_state

**In plain words:** Turns three ball coordinates into a qubit state. It is the reverse of `bloch_vector`.

**More detail:** The result constructs a trace-one Hermitian matrix from a [Bloch vector](https://en.wikipedia.org/wiki/Bloch_sphere). The diagonal entries are one minus z and one plus z, each divided by two. The lower off-diagonal entry is x plus i times y, divided by two. Finite coordinates outside the unit ball are accepted even though they do not describe a physical state.

**How it fits:** Use [bloch_vector](#bloch_vector) for the reverse conversion. Pass a physical starting matrix to [qubit_relaxation](#qubit_relaxation) to evolve it.

**Inputs:**
- `x`, `y`, `z`: the coordinates, finite
- `out`: room for 4 complex numbers

**Result:** `out` holds the state.

**It fails when:** A coordinate is not finite, or `out` is too short.

**Method:** It puts (1-z)/2 and (1+z)/2 on the diagonal and (x + i y)/2 below it.

**Sources:** a definition, written out in the method page; status: complete. Method and equations: [docs/methods/qubit.md#bloch_state](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/methods/qubit.md#bloch_state).

## Quantum jumps

In the jump method you follow one random history of the system instead of the whole state.

### normalize_ket

**In plain words:** Scales a state vector so its length is 1.

**More detail:** The result is a [normalized ket](https://en.wikipedia.org/wiki/Quantum_state) pointing in the original direction. Dividing by the square root of the sum of squared component magnitudes gives unit length. Power-of-two scaling protects this norm calculation for very small or very large components. The original length is returned separately, and a zero vector cannot be normalized. The supported vector length is 1 to 16.

**How it fits:** Normalize before calling [jump_probabilities](#jump_probabilities) if you want rates for a unit ket. [apply_jump](#apply_jump) combines a channel operation with normalization.

**Inputs:**
- `d`: matrix size (a count, no unit), a whole number from 1 to 16
- `psi`: a vector, `d` complex numbers, finite
- `out`: room for `d` complex numbers

**Result:** `out` holds the scaled vector. The function returns the old length.

**It fails when:** `d` is out of range; `psi` is not finite; `out` is too short; `psi` is the zero vector.

**Method:** It divides the vector by its length.

**Sources:** a definition, written out in the method page; status: complete. Method and equations: [docs/methods/jumps.md#normalize_ket](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/methods/jumps.md#normalize_ket).

### jump_probabilities

**In plain words:** Tells you how likely each loss channel is to fire now.

**More detail:** The result lists instantaneous channel rates in the [quantum jump method](https://en.wikipedia.org/wiki/Quantum_jump_method). Each rate is the stored channel rate times the squared length of its jump matrix applied to psi. The function also returns the sum of these rates. It does not normalize psi, so a non-unit ket scales the reported rates. These are rates per unit time rather than finite-interval probabilities.

**How it fits:** Use [normalize_ket](#normalize_ket) first when needed. Use [apply_jump](#apply_jump) after selecting a channel, or [jump_trajectory](#jump_trajectory) for the whole history.

**Inputs:**
- `model`: the model
- `psi`: a state vector, `d` complex numbers
- `out`: room for one real number for each jump matrix

**Result:** `out[k]` is the rate of channel k, in 1 per unit time. The function returns the total.

**It fails when:** `psi` is not finite, or `out` is too short.

**Method:** It takes rate k times the squared length of jump matrix k applied to `psi`.

**Sources:** a definition, written out in the method page; see-also: Dalibard, J. and others (1992), not read; see-also: Plenio, M. B. and Knight, P. L. (1998), not read; status: complete. Method and equations: [docs/methods/jumps.md#jump_probabilities](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/methods/jumps.md#jump_probabilities).

### apply_jump

**In plain words:** Gives the state right after one loss channel fired.

**More detail:** The result is the normalized ket immediately after a chosen channel acts. The [quantum jump method](https://en.wikipedia.org/wiki/Quantum_jump_method) multiplies by that channel matrix and divides by the resulting length. The stored rate affects channel selection but does not multiply this final normalized ket. A channel that maps the input to zero cannot supply a resulting state.

**How it fits:** Use [jump_probabilities](#jump_probabilities) to obtain the weights for channel selection. Use [no_jump_evolve](#no_jump_evolve) for motion between events.

**Inputs:**
- `model`: the model
- `which`: the channel number, below `jump_count`
- `psi`: a state vector, `d` complex numbers
- `out`: room for `d` complex numbers

**Result:** `out` holds the new vector with length 1.

**It fails when:** `which` is too large; `psi` is not finite; `out` is too short; the channel gives the zero vector.

**Method:** It applies the jump matrix and scales the result to length 1.

**Sources:** a definition, written out in the method page; see-also: Dalibard, J. and others (1992), not read; see-also: Plenio, M. B. and Knight, P. L. (1998), not read; status: complete. Method and equations: [docs/methods/jumps.md#apply_jump](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/methods/jumps.md#apply_jump).

### no_jump_evolve

**In plain words:** Tells you how a state evolves while no jump happens, and how likely that is.

**More detail:** The result is an unnormalized ket for an interval with no jump. The [quantum jump method](https://en.wikipedia.org/wiki/Quantum_jump_method) applies the exponential of minus i times the effective Hamiltonian times time. For a unit starting ket, the returned squared length is the probability of surviving that interval without a jump. A non-unit starting ket scales this value by its original squared length. Nonnegative time is required, and the exponential introduces approximation and rounding errors.

**How it fits:** Use [effective_hamiltonian](#effective_hamiltonian) to inspect the decay generator. [jump_trajectory](#jump_trajectory) combines this motion with channel events.

**Inputs:**
- `model`: the model
- `psi`: a state vector, `d` complex numbers
- `t`: time, finite, at least 0
- `out`: room for `d` complex numbers
- `work`: scratch space

**Result:** `out` holds the vector, not scaled. The function returns its squared length: the chance of no jump up to time t.

**It fails when:** `psi` or `t` is not finite; `t` is negative; a slice is too short.

**Method:** It applies exp(-i H_eff t) to the vector.

**Sources:** algorithm: Dalibard, J. and others (1992), not read; status: open: algorithm (quantum jump method); Dalibard, Castin and Molmer was not read (read: none). Method and equations: [docs/methods/trajectory.md#no_jump_evolve](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/methods/trajectory.md#no_jump_evolve).

### jump_trajectory

**In plain words:** Follows one random history of the system up to time t. You give the random numbers.

**More detail:** The result is one normalized random history, rather than an average density matrix. The [quantum jump method](https://en.wikipedia.org/wiki/Quantum_jump_method) compares survival probability with a caller-supplied uniform number. A [bisection search](https://en.wikipedia.org/wiki/Bisection_method) locates the waiting time, then another uniform number selects a channel by its rate weight. The waiting-time interval stops at a width of at most four times machine precision times the remaining time, or after 200 halvings. Reaching 4096 jumps or exhausting uniform numbers gives a failure. Average many histories separately when you need an ensemble prediction.

**How it fits:** Use [no_jump_evolve](#no_jump_evolve) and [apply_jump](#apply_jump) for separate control of the steps. Compare an ensemble with [evolve_exact](#evolve_exact) for the same model.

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

**Sources:** algorithm: Dalibard, J. and others (1992), not read; see-also: Dum, R. and others (1992), not read; status: open: algorithm (quantum jump method); Dalibard, Castin and Molmer, and Dum, Zoller and Ritsch, were not read (read: none). Method and equations: [docs/methods/trajectory.md#jump_trajectory](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/methods/trajectory.md#jump_trajectory).

## Release notes

See [CHANGELOG.md](https://github.com/ricemath/ricemath-lindblad/blob/main/CHANGELOG.md) for what is new in each release.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-lindblad/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-lindblad/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
