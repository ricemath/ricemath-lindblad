# pyrmathlindblad

**Languages:** [Rust](https://github.com/ricemath/ricemath-lindblad/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-lindblad/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-lindblad/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-lindblad/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-lindblad/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-lindblad/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#ada) | [Kotlin](https://github.com/ricemath/ricemath-lindblad/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-lindblad/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-lindblad/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-lindblad/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-lindblad/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-lindblad/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-lindblad/blob/main/cobol/README.md)

This library helps you work out how a small quantum system changes when it is not alone. Such a system leaks energy to its surroundings. For example, an atom in an excited state sends out light and falls to its ground state. The library takes a description of the system and gives you the state at a later time, or the state it settles into at the end. It also gives you a way to follow one random history of the system. Physicists, students and engineers who build quantum devices use it. A concrete example: you give it a two-level atom that decays at the rate 1. It tells you that after one unit of time the chance to find the atom still excited is about 0.37. The library works for `f32` and `f64` numbers. It uses no heap memory, and it has no other dependency.

It is for Python users who do physics, engineering and quantum optics calculations.
It evolves density matrices, finds steady states and simulates quantum jump trajectories.
All formulas use `hbar = 1`, where hbar is the reduced Planck constant. Choose one time unit for the whole calculation.
Use its inverse for rates and angular frequencies.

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

## Install

```sh
pip install pyrmathlindblad
```

- Python 3.11 or later is required.
- Wheels support Linux (x86_64 and aarch64), macOS (x86_64 and arm64) and Windows (x64).
- The package has no runtime dependency.

| Platform | Package | State |
|---|---|---|
| Linux (x86_64, aarch64), macOS (x86_64, arm64), Windows (x64) | Wheels (abi3, Python 3.11 or later) | On PyPI |
| Any system that has Rust (for example FreeBSD, riscv64 or ppc64le) | Source package (`.tar.gz`) | Not on PyPI yet |
| Free-threaded Python 3.14t (Linux, macOS, Windows) | Wheels for 3.14t only | Built by the workflow; not on PyPI yet |

Import the package with `import pyrmathlindblad as rm`.
See [Install](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/python-install.md),
[Wheels](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/python-wheels.md) and
[Python notes](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/python-notes.md).

## Quick start

This program lets an excited qubit decay for one time unit at decay rate one.
Purity measures how mixed the final state is.

```python
import pyrmathlindblad as rm

rho = [0j, 0j, 0j, 1 + 0j]
relaxed = [0j] * 4
rm.qubit_relaxation(1.0, 0.0, 0.0, rho, 1.0, relaxed)
print(f"excited population: {relaxed[3].real:.6f}")
print(f"purity: {rm.purity_of(2, relaxed):.6f}")
```

```text
excited population: 0.367879
purity: 0.534912
```

This program shows how to catch an invalid dimension.

```python
import pyrmathlindblad as rm

try:
    rm.destroy(0, [])
except rm.InvalidInputError as error:  # Also a ValueError.
    print(f"{error.kind_name}: {error.name}: {error.reason}")
    print(f"status: {error.status}, position: {error.position}")
```

```text
invalid_input: d: is outside its range
status: 257, position: 0
```

## Functions

Each numerical function has an `_f32` form in the same section.
The package has 41 numerical functions in each precision.

- [Model](#model) groups the inputs for a system.
- Lindblad generators: [lindblad_rhs](#lindblad_rhs), [liouvillian](#liouvillian), [effective_hamiltonian](#effective_hamiltonian).
- Oscillator and spin operators and states: [destroy](#destroy), [create](#create), [number_operator](#number_operator), [thermal_state](#thermal_state), [coherent_ket](#coherent_ket), [spin_x](#spin_x), [spin_y](#spin_y), [spin_z](#spin_z), [spin_raise](#spin_raise), [spin_lower](#spin_lower).
- Evolution: [propagator](#propagator), [evolve_exact](#evolve_exact), [evolve_rk4](#evolve_rk4), [evolve_rk4_driven](#evolve_rk4_driven), [evolve_adaptive](#evolve_adaptive), [complex_expm](#complex_expm).
- Steady states: [steady_state](#steady_state), [driven_qubit_steady_state](#driven_qubit_steady_state).
- Qubit relaxation and Bloch vectors: [qubit_relaxation](#qubit_relaxation), [qubit_thermal_relaxation](#qubit_thermal_relaxation), [bloch_vector](#bloch_vector), [bloch_state](#bloch_state).
- Quantum jump trajectories: [no_jump_evolve](#no_jump_evolve), [jump_trajectory](#jump_trajectory), [jump_probabilities](#jump_probabilities), [apply_jump](#apply_jump), [normalize_ket](#normalize_ket).
- Observables and state measures: [expectation](#expectation), [trace_of](#trace_of), [hermiticity_defect](#hermiticity_defect), [purity_of](#purity_of), [hermitian_eigenvalues](#hermitian_eigenvalues), [hermitian_eigensystem](#hermitian_eigensystem), [von_neumann_entropy](#von_neumann_entropy), [trace_distance](#trace_distance), [state_fidelity](#state_fidelity).
- Correlations: [two_time_correlation](#two_time_correlation), [correlation_series](#correlation_series).

A matrix is a flat sequence stored row by row.
For example, `[1, 0, 0, 0]` is a two by two ground-state matrix.
A ket is a vector of complex amplitudes for a pure state.
Supply a mutable list for each output and work buffer.
A work buffer is temporary space used during a call. Its contents have no meaning after a call.
Input matrices and vectors must have exactly the stated length.
Output and work buffers must have at least the stated length.
Extra output entries keep their old values.
All input numbers must be finite: no NaN (not a number) or infinity.
State matrices normally have trace 1 and no negative eigenvalues.
The functions do not all check these two physical conditions.

The signatures use the aliases from the type stubs:
`C = Sequence[complex]`, `B = MutableSequence[complex]`, and `R = MutableSequence[float]`.
`Sequence` and `MutableSequence` come from `collections.abc`.
A Python list works for all three aliases.
For error classes shared by every call, see [Errors](#errors).
Angular frequency uses radians (rad) per time unit.
A conjugate transpose turns rows into columns and reverses the imaginary parts.
Calls that require Hermitian inputs use the lower triangle and real diagonal.
Small rounding differences between the two triangles are accepted.
The check allows a difference of at most `64*epsilon*m`.
Here `m` is the largest absolute real or imaginary input part.

### Model

**In plain words:** Packs the energy matrix, the loss channels and their rates into one checked object. You need it before you evolve a state or look for a steady state.

**Call:** `Model(d: int, h: Sequence[complex], jumps: Sequence[complex], rates: Sequence[float])`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `int` | count | Number of levels | 1 to 16 |
| `h` | `Sequence[complex]` | rad per time | Hamiltonian | Exactly `d*d` finite entries; Hermitian |
| `jumps` | `Sequence[complex]` | none | Consecutive loss matrices | Exactly `len(rates)*d*d` finite entries |
| `rates` | `Sequence[float]` | 1 per time | Rate for each channel | Finite and at least 0 |

**Result:** A `Model` object with fields `d`, `h`, `jumps` and `rates`, as in the table.
The fields cannot be reassigned. The sequences can still change if you supplied mutable lists.
Use separate outputs and work lists for concurrent calls. Do not change inputs during a call.

**Errors:** Construction stores the inputs. It does not check their numerical limits.
A numerical call checks the model and raises `InvalidInputError` (also `ValueError`) for a bad field.
Correct that field to meet the table. Python raises `TypeError` for missing or unknown arguments.

**Example:** A two-level atom loses energy at rate one.

```python
import pyrmathlindblad as rm

model = rm.Model(2, [0j] * 4, [0j, 1 + 0j, 0j, 0j], [1.0])
print(model.d, model.rates)
```

```text
2 [1.0]
```

**Method:** It stores the dimension and the three input sequences.

### lindblad_rhs

**In plain words:** Tells you how fast each entry of a state changes right now. Use it when you write your own time-step loop.

**Call:**

```text
def lindblad_rhs(model: Model, rho: C, out: B, work: B) -> None:
```

Also available as `lindblad_rhs_f32`, with the same arguments and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `Model` | none | System inputs; `d = model.d` | Must meet the Model table |
| `rho` | `C` | none | State matrix | Exactly `d*d` finite entries |
| `out` | `B` | 1 per time | Output buffer | At least `d*d` entries |
| `work` | `B` | none | Temporary space | At least `2*d*d` complex entries |

**Result:** Returns `None`. Output unit: 1 per unit time. `out` holds the rate of change of `rho`, per unit time.

**Errors:** `InvalidInputError` (also `ValueError`) for an input outside the table limits. Correct the named input or enlarge the named buffer.
This includes invalid fields in `model`.
Python argument and conversion errors also apply; see [Errors](#errors).

**Example:**

```python
import pyrmathlindblad as rm

model = rm.Model(2, [0j] * 4, [0j, 1 + 0j, 0j, 0j], [1.0])
rho = [0j, 0j, 0j, 1 + 0j]
out = [0j] * 4
work = [0j] * 8
rm.lindblad_rhs(model, rho, out, work)
print(out)
```

```text
[(1+0j), 0j, 0j, (-1+0j)]
```

**Method:** It adds the energy term and one loss term for each jump matrix.

### liouvillian

**In plain words:** Builds one big matrix that does the same job as the rule above. Use it when you want to study the rule with linear algebra.

**Call:**

```text
def liouvillian(model: Model, out: B, work: B) -> None:
```

Also available as `liouvillian_f32`, with the same arguments and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `Model` | none | System inputs; `d = model.d` | Must meet the Model table |
| `out` | `B` | 1 per time | Output buffer | At least `d**4` entries |
| `work` | `B` | none | Temporary space | At least `d*d` complex entries |

**Result:** Returns `None`. Output unit: 1 per unit time. The Liouvillian matrix, row by row, for the row-by-row layout of the state.

**Errors:** `InvalidInputError` (also `ValueError`) for an input outside the table limits. Correct the named input or enlarge the named buffer.
This includes invalid fields in `model`.
Python argument and conversion errors also apply; see [Errors](#errors).

**Example:**

```python
import pyrmathlindblad as rm

model = rm.Model(2, [0j] * 4, [0j, 1 + 0j, 0j, 0j], [1.0])
out = [0j] * 16
work = [0j] * 4
rm.liouvillian(model, out, work)
print(out[12:16])
```

```text
[0j, 0j, 0j, (-1+0j)]
```

**Method:** It sums the Kronecker products (see Words to know) of the energy and jump matrices.

### effective_hamiltonian

**In plain words:** Gives the energy matrix with the losses added as a decay. Use it for quantum jump work.

**Call:**

```text
def effective_hamiltonian(model: Model, out: B) -> None:
```

Also available as `effective_hamiltonian_f32`, with the same arguments and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `Model` | none | System inputs; `d = model.d` | Must meet the Model table |
| `out` | `B` | 1 per time | Output buffer | At least `d*d` entries |

**Result:** Returns `None`. Output unit: 1 per unit time. The effective energy matrix (not Hermitian when a rate is above 0).

**Errors:** `InvalidInputError` (also `ValueError`) for an input outside the table limits. Correct the named input or enlarge the named buffer.
This includes invalid fields in `model`.
Python argument and conversion errors also apply; see [Errors](#errors).

**Example:**

```python
import pyrmathlindblad as rm

model = rm.Model(2, [0j] * 4, [0j, 1 + 0j, 0j, 0j], [1.0])
out = [0j] * 4
rm.effective_hamiltonian(model, out)
print(out[3])
```

```text
-0.5j
```

**Method:** It subtracts half of i times each rate times jump-dagger-jump from the energy matrix.

### destroy

**In plain words:** Builds the matrix that removes one quantum from a mode. Use it as a loss channel or to build other operators.

**Call:**

```text
def destroy(d: int, out: B) -> None:
```

Also available as `destroy_f32`, with the same arguments and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `int` | count | Matrix dimension | Integer from 1 to 16 |
| `out` | `B` | none | Output buffer | At least `d*d` entries |

**Result:** Returns `None`. Output unit: no unit. `out` holds the matrix, row by row.

**Errors:** `InvalidInputError` (also `ValueError`) for an input outside the table limits. Correct the named input or enlarge the named buffer.
Python argument and conversion errors also apply; see [Errors](#errors).

**Example:**

```python
import pyrmathlindblad as rm

out = [0j] * 4
rm.destroy(2, out)
print(out)
```

```text
[0j, (1+0j), 0j, 0j]
```

**Method:** It puts the square root of n on the line just above the diagonal.

### create

**In plain words:** Builds the matrix that adds one quantum to a mode. Use it with `destroy` to build drive terms.

**Call:**

```text
def create(d: int, out: B) -> None:
```

Also available as `create_f32`, with the same arguments and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `int` | count | Matrix dimension | Integer from 1 to 16 |
| `out` | `B` | none | Output buffer | At least `d*d` entries |

**Result:** Returns `None`. Output unit: no unit. `out` holds the matrix, row by row.

**Errors:** `InvalidInputError` (also `ValueError`) for an input outside the table limits. Correct the named input or enlarge the named buffer.
Python argument and conversion errors also apply; see [Errors](#errors).

**Example:**

```python
import pyrmathlindblad as rm

out = [0j] * 4
rm.create(2, out)
print(out)
```

```text
[0j, 0j, (1+0j), 0j]
```

**Method:** It puts the square root of n on the line just below the diagonal.

### number_operator

**In plain words:** Builds the matrix that counts the quanta. Use it to read the mean number of quanta with `expectation`.

**Call:**

```text
def number_operator(d: int, out: B) -> None:
```

Also available as `number_operator_f32`, with the same arguments and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `int` | count | Matrix dimension | Integer from 1 to 16 |
| `out` | `B` | none | Output buffer | At least `d*d` entries |

**Result:** Returns `None`. Output unit: no unit. `out` holds the matrix, row by row.

**Errors:** `InvalidInputError` (also `ValueError`) for an input outside the table limits. Correct the named input or enlarge the named buffer.
Python argument and conversion errors also apply; see [Errors](#errors).

**Example:**

```python
import pyrmathlindblad as rm

out = [0j] * 4
rm.number_operator(2, out)
print(out)
```

```text
[0j, 0j, 0j, (1+0j)]
```

**Method:** It puts 0, 1, 2 and so on on the diagonal.

### thermal_state

**In plain words:** Builds the state of a mode in heat balance. Use it as a start state, or to compare with a steady state.

**Call:**

```text
def thermal_state(d: int, nbar: RealInput, out: B) -> None:
```

Also available as `thermal_state_f32`, with the same arguments and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `int` | count | Matrix dimension | Integer from 1 to 16 |
| `nbar` | `float` | none | Mean number of bath quanta | Finite and at least 0 |
| `out` | `B` | none | Output buffer | At least `d*d` entries |

**Result:** Returns `None`. Output unit: no unit. `out` holds a diagonal matrix with trace 1.

**Errors:** `InvalidInputError` (also `ValueError`) for an input outside the table limits. Correct the named input or enlarge the named buffer.
Python argument and conversion errors also apply; see [Errors](#errors).

**Example:**

```python
import pyrmathlindblad as rm

out = [0j] * 4
rm.thermal_state(2, 0.5, out)
print([round(z.real, 6) for z in out])
```

```text
[0.75, 0.0, 0.0, 0.25]
```

**Method:** It uses weights q^n with q = nbar/(1+nbar) and scales them to sum 1.

### coherent_ket

**In plain words:** Builds the state of a mode that acts most like a classical wave. Use it as a start state.

**Call:**

```text
def coherent_ket(d: int, alpha: complex, out: B) -> None:
```

Also available as `coherent_ket_f32`, with the same arguments and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `int` | count | Matrix dimension | Integer from 1 to 16 |
| `alpha` | `complex` | none | Coherent amplitude | Finite; absolute value at most 64 |
| `out` | `B` | none | Output buffer | At least `d` entries |

**Result:** Returns `None`. Output unit: no unit. `out` holds a vector with length 1.

**Errors:** `InvalidInputError` (also `ValueError`) for an input outside the table limits. Correct the named input or enlarge the named buffer.
Python argument and conversion errors also apply; see [Errors](#errors).

**Example:**

```python
import pyrmathlindblad as rm

out = [0j] * 4
rm.coherent_ket(4, 0.5 + 0j, out)
print([round(z.real, 6) for z in out])
```

```text
[0.882556, 0.441278, 0.156015, 0.045038]
```

**Method:** It uses alpha^n / sqrt(n!) and scales the vector to length 1 over the `d` levels.

### spin_x

**In plain words:** Builds the spin matrix for the x direction. Use it as a drive term.

**Call:**

```text
def spin_x(d: int, out: B) -> None:
```

Also available as `spin_x_f32`, with the same arguments and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `int` | count | Matrix dimension | Integer from 1 to 16 |
| `out` | `B` | none | Output buffer | At least `d*d` entries |

**Result:** Returns `None`. Output unit: no unit. `out` holds the matrix, row by row.

**Errors:** `InvalidInputError` (also `ValueError`) for an input outside the table limits. Correct the named input or enlarge the named buffer.
Python argument and conversion errors also apply; see [Errors](#errors).

**Example:**

```python
import pyrmathlindblad as rm

out = [0j] * 4
rm.spin_x(2, out)
print(out)
```

```text
[0j, (0.5+0j), (0.5+0j), 0j]
```

**Method:** It is half of the sum of `spin_raise` and `spin_lower`.

### spin_y

**In plain words:** Builds the spin matrix for the y direction. Use it as a drive term.

**Call:**

```text
def spin_y(d: int, out: B) -> None:
```

Also available as `spin_y_f32`, with the same arguments and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `int` | count | Matrix dimension | Integer from 1 to 16 |
| `out` | `B` | none | Output buffer | At least `d*d` entries |

**Result:** Returns `None`. Output unit: no unit. `out` holds the matrix, row by row.

**Errors:** `InvalidInputError` (also `ValueError`) for an input outside the table limits. Correct the named input or enlarge the named buffer.
Python argument and conversion errors also apply; see [Errors](#errors).

**Example:**

```python
import pyrmathlindblad as rm

out = [0j] * 4
rm.spin_y(2, out)
print(out)
```

```text
[0j, 0.5j, -0.5j, 0j]
```

**Method:** It is the difference of `spin_raise` and `spin_lower`, divided by 2i.

### spin_z

**In plain words:** Builds the spin matrix for the z direction, for spin j = (d-1)/2. Use it as an energy term in a magnetic field.

**Call:**

```text
def spin_z(d: int, out: B) -> None:
```

Also available as `spin_z_f32`, with the same arguments and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `int` | count | Matrix dimension | Integer from 1 to 16 |
| `out` | `B` | none | Output buffer | At least `d*d` entries |

**Result:** Returns `None`. Output unit: no unit. `out` holds the matrix, row by row.

**Errors:** `InvalidInputError` (also `ValueError`) for an input outside the table limits. Correct the named input or enlarge the named buffer.
Python argument and conversion errors also apply; see [Errors](#errors).

**Example:**

```python
import pyrmathlindblad as rm

out = [0j] * 4
rm.spin_z(2, out)
print(out)
```

```text
[(-0.5+0j), 0j, 0j, (0.5+0j)]
```

**Method:** It puts the values from -j to +j on the diagonal.

### spin_raise

**In plain words:** Builds the spin matrix that raises the spin value by one step. Use it to build `spin_x` and `spin_y`, or as a drive.

**Call:**

```text
def spin_raise(d: int, out: B) -> None:
```

Also available as `spin_raise_f32`, with the same arguments and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `int` | count | Matrix dimension | Integer from 1 to 16 |
| `out` | `B` | none | Output buffer | At least `d*d` entries |

**Result:** Returns `None`. Output unit: no unit. `out` holds the matrix, row by row.

**Errors:** `InvalidInputError` (also `ValueError`) for an input outside the table limits. Correct the named input or enlarge the named buffer.
Python argument and conversion errors also apply; see [Errors](#errors).

**Example:**

```python
import pyrmathlindblad as rm

out = [0j] * 4
rm.spin_raise(2, out)
print(out)
```

```text
[0j, 0j, (1+0j), 0j]
```

**Method:** It fills the line below the diagonal with sqrt((k+1)(d-1-k)).

### spin_lower

**In plain words:** Builds the spin matrix that lowers the spin value by one step. Use it as a loss channel for a spin.

**Call:**

```text
def spin_lower(d: int, out: B) -> None:
```

Also available as `spin_lower_f32`, with the same arguments and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `int` | count | Matrix dimension | Integer from 1 to 16 |
| `out` | `B` | none | Output buffer | At least `d*d` entries |

**Result:** Returns `None`. Output unit: no unit. `out` holds the matrix, row by row.

**Errors:** `InvalidInputError` (also `ValueError`) for an input outside the table limits. Correct the named input or enlarge the named buffer.
Python argument and conversion errors also apply; see [Errors](#errors).

**Example:**

```python
import pyrmathlindblad as rm

out = [0j] * 4
rm.spin_lower(2, out)
print(out)
```

```text
[0j, (1+0j), 0j, 0j]
```

**Method:** It is the transpose of `spin_raise`.

### propagator

**In plain words:** Builds the matrix that moves any state forward by a time t. Use it when you move many states by the same time.

**Call:**

```text
def propagator(model: Model, t: RealInput, out: B, work: B) -> None:
```

Also available as `propagator_f32`, with the same arguments and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `Model` | none | System inputs; `d = model.d` | Must meet the Model table |
| `t` | `float` | time | Evolution interval | Finite; any sign |
| `out` | `B` | none | Output buffer | At least `d**4` entries |
| `work` | `B` | none | Temporary space | At least `3*d**4` complex entries |

**Result:** Returns `None`. Output unit: no unit. The matrix exp(S t) of the Liouvillian S.

**Errors:** `InvalidInputError` (also `ValueError`) for an input outside the table limits. Correct the named input or enlarge the named buffer.
This includes invalid fields in `model`.
`NoValueError` (also `ArithmeticError`): The matrix norm or exponential overflows. Reduce the time or model scale.
Python argument and conversion errors also apply; see [Errors](#errors).

**Example:**

```python
import pyrmathlindblad as rm

model = rm.Model(2, [0j] * 4, [0j, 1 + 0j, 0j, 0j], [1.0])
out = [0j] * 16
work = [0j] * 48
rm.propagator(model, 1.0, out, work)
print(f"{out[15].real:.6f}")
```

```text
0.367879
```

**Method:** It takes the matrix exponential of the Liouvillian times t.

### evolve_exact

**In plain words:** Gives the state after a time t, with no step error. Use it for small systems when you want the best answer.

**Call:**

```text
def evolve_exact(model: Model, rho0: C, t: RealInput, out: B, work: B) -> None:
```

Also available as `evolve_exact_f32`, with the same arguments and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `Model` | none | System inputs; `d = model.d` | Must meet the Model table |
| `rho0` | `C` | none | Initial state matrix | Exactly `d*d` finite entries |
| `t` | `float` | time | Evolution interval | Finite; any sign |
| `out` | `B` | none | Output buffer | At least `d*d` entries |
| `work` | `B` | none | Temporary space | At least `4*d**4` complex entries |

**Result:** Returns `None`. Output unit: no unit. `out` holds the state at time t.

**Errors:** `InvalidInputError` (also `ValueError`) for an input outside the table limits. Correct the named input or enlarge the named buffer.
This includes invalid fields in `model`.
`NoValueError` (also `ArithmeticError`): The matrix norm or exponential overflows. Reduce the time or model scale.
Python argument and conversion errors also apply; see [Errors](#errors).

**Example:**

```python
import pyrmathlindblad as rm

model = rm.Model(2, [0j] * 4, [0j, 1 + 0j, 0j, 0j], [1.0])
rho = [0j, 0j, 0j, 1 + 0j]
out = [0j] * 4
work = [0j] * 64
rm.evolve_exact(model, rho, 1.0, out, work)
print(f"{out[3].real:.6f}")
```

```text
0.367879
```

**Method:** It applies the propagator to the start state.

### evolve_rk4

**In plain words:** Gives the state after a time t, by a fixed number of equal steps. Use it when you want a fast, simple answer and know the step size is small enough.

**Call:**

```text
def evolve_rk4(model: Model, rho0: C, t: RealInput, steps: int, out: B, work: B) -> None:
```

Also available as `evolve_rk4_f32`, with the same arguments and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `Model` | none | System inputs; `d = model.d` | Must meet the Model table |
| `rho0` | `C` | none | Initial state matrix | Exactly `d*d` finite entries |
| `t` | `float` | time | Evolution interval | Finite; any sign |
| `steps` | `int` | count | Equal time steps | Integer from 1 to 1048576 |
| `out` | `B` | none | Output buffer | At least `d*d` entries |
| `work` | `B` | none | Temporary space | At least `5*d*d` complex entries |

**Result:** Returns `None`. Output unit: no unit. `out` holds the state at time t.

**Errors:** `InvalidInputError` (also `ValueError`) for an input outside the table limits. Correct the named input or enlarge the named buffer.
This includes invalid fields in `model`.
Python argument and conversion errors also apply; see [Errors](#errors).

**Example:**

```python
import pyrmathlindblad as rm

model = rm.Model(2, [0j] * 4, [0j, 1 + 0j, 0j, 0j], [1.0])
rho = [0j, 0j, 0j, 1 + 0j]
out = [0j] * 4
work = [0j] * 20
rm.evolve_rk4(model, rho, 1.0, 100, out, work)
print(f"{out[3].real:.6f}")
```

```text
0.367879
```

**Method:** It uses the classical fourth-order Runge-Kutta method.

### evolve_rk4_driven

**In plain words:** Does the same as `evolve_rk4`, but the energy changes with a cosine drive. Use it for a system under a periodic field.

**Call:**

```text
def evolve_rk4_driven(model: Model, h1: C, omega: RealInput, rho0: C, t: RealInput, steps: int, out: B, work: B) -> None:
```

Also available as `evolve_rk4_driven_f32`, with the same arguments and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `Model` | none | System inputs; `d = model.d` | Must meet the Model table |
| `h1` | `C` | rad per time | Cosine drive matrix | Exactly `d*d` finite entries; Hermitian |
| `omega` | `float` | rad per time | Angular frequency | Finite; any sign |
| `rho0` | `C` | none | Initial state matrix | Exactly `d*d` finite entries |
| `t` | `float` | time | Evolution interval | Finite; any sign |
| `steps` | `int` | count | Equal time steps | Integer from 1 to 1048576 |
| `out` | `B` | none | Output buffer | At least `d*d` entries |
| `work` | `B` | none | Temporary space | At least `5*d*d` complex entries |

**Result:** Returns `None`. Output unit: no unit. `out` holds the state at time t.

**Errors:** `InvalidInputError` (also `ValueError`) for an input outside the table limits. Correct the named input or enlarge the named buffer.
This includes invalid fields in `model`.
Python argument and conversion errors also apply; see [Errors](#errors).

**Example:**

```python
import pyrmathlindblad as rm

model = rm.Model(2, [0j] * 4, [0j, 1 + 0j, 0j, 0j], [1.0])
rho = [0j, 0j, 0j, 1 + 0j]
out = [0j] * 4
work = [0j] * 20
h1 = [0j, 0.5 + 0j, 0.5 + 0j, 0j]
rm.evolve_rk4_driven(model, h1, 2.0, rho, 1.0, 100, out, work)
print(f"{out[3].real:.6f}")
```

```text
0.351646
```

**Method:** It uses the fourth-order Runge-Kutta method with the energy H + cos(omega s) H1.

### evolve_adaptive

**In plain words:** Gives the state after a time t, and picks the step size for you to meet an error limit. Use it when you do not know a good step size.

**Call:**

```text
def evolve_adaptive(model: Model, rho0: C, t: RealInput, tol: RealInput, out: B, work: B) -> int:
```

Also available as `evolve_adaptive_f32`, with the same arguments and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `Model` | none | System inputs; `d = model.d` | Must meet the Model table |
| `rho0` | `C` | none | Initial state matrix | Exactly `d*d` finite entries |
| `t` | `float` | time | Evolution interval | Finite and at least 0 |
| `tol` | `float` | none | Relative error limit | Finite; `64*epsilon` to `1/16`; see Number types |
| `out` | `B` | none | Output buffer | At least `d*d` entries |
| `work` | `B` | none | Temporary space | At least `12*d*d` complex entries |

**Result:** `int`; no unit. `out` holds the state at time t. The function returns the number of accepted steps.
The returned integer is a count and has no unit.

**Errors:** `InvalidInputError` (also `ValueError`) for an input outside the table limits. Correct the named input or enlarge the named buffer.
This includes invalid fields in `model`.
`NoValueError` (also `ArithmeticError`): The solver reaches 100000 attempted steps. Split the time interval or use a suitable error limit.
Python argument and conversion errors also apply; see [Errors](#errors).

**Example:**

```python
import pyrmathlindblad as rm

model = rm.Model(2, [0j] * 4, [0j, 1 + 0j, 0j, 0j], [1.0])
rho = [0j, 0j, 0j, 1 + 0j]
out = [0j] * 4
work = [0j] * 48
steps = rm.evolve_adaptive(model, rho, 1.0, 1e-6, out, work)
print(steps > 0)
print(f"{out[3].real:.6f}")
```

```text
True
0.367880
```

**Method:** It uses the Dormand-Prince 5(4) pair and changes the step size from the error estimate.

### complex_expm

**In plain words:** Computes e to the power of a matrix times a number. Use it for exact evolution or for your own linear systems.

**Call:**

```text
def complex_expm(n: int, a: C, t: RealInput, out: B, work: B) -> None:
```

Also available as `complex_expm_f32`, with the same arguments and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | count | Matrix dimension | Integer from 1 to 256 |
| `a` | `C` | inverse of t | Matrix | Exactly `n*n` finite entries |
| `t` | `float` | inverse of a | Evolution interval | Finite; any sign |
| `out` | `B` | none | Output buffer | At least `n*n` entries |
| `work` | `B` | none | Temporary space | At least `2*n*n` complex entries |

**Result:** Returns `None`. Output unit: no unit. `out` holds exp(t a).

**Errors:** `InvalidInputError` (also `ValueError`) for an input outside the table limits. Correct the named input or enlarge the named buffer.
`NoValueError` (also `ArithmeticError`): The matrix norm or exponential overflows. Reduce the magnitude of `t*a`.
Python argument and conversion errors also apply; see [Errors](#errors).

**Example:**

```python
import pyrmathlindblad as rm

out = [0j]
work = [0j] * 2
rm.complex_expm(1, [-1 + 0j], 1.0, out, work)
print(f"{out[0].real:.6f}")
```

```text
0.367879
```

**Method:** It scales the matrix down, sums a Taylor polynomial and squares the result back.

### steady_state

**In plain words:** Tells you the state that the system reaches after a long time. Use it to see the end point without a time loop.

**Call:**

```text
def steady_state(model: Model, out: B, work: B) -> None:
```

Also available as `steady_state_f32`, with the same arguments and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `Model` | none | System inputs; `d = model.d` | Must meet the Model table |
| `out` | `B` | none | Output buffer | At least `d*d` entries |
| `work` | `B` | none | Temporary space | At least `d**4 + d*d` complex entries |

**Result:** Returns `None`. Output unit: no unit. `out` holds the steady state, with trace 1.

**Errors:** `InvalidInputError` (also `ValueError`) for an input outside the table limits. Correct the named input or enlarge the named buffer.
This includes invalid fields in `model`.
`NoValueError` (also `ArithmeticError`): The steady state is not unique or a pivot is too small. Use a model with a unique steady state and suitable scales.
Python argument and conversion errors also apply; see [Errors](#errors).

**Example:**

```python
import pyrmathlindblad as rm

model = rm.Model(2, [0j] * 4, [0j, 1 + 0j, 0j, 0j], [1.0])
out = [0j] * 4
work = [0j] * 20
rm.steady_state(model, out, work)
print([round(z.real, 6) for z in out])
```

```text
[1.0, -0.0, -0.0, -0.0]
```

**Method:** It solves the Liouvillian equation with the trace row by Gaussian elimination.

### driven_qubit_steady_state

**In plain words:** Tells you the state that a qubit reaches under a steady drive with loss.

**Call:**

```text
def driven_qubit_steady_state(omega_rabi: RealInput, detuning: RealInput, gamma1: RealInput, gamma_phi: RealInput, out: B) -> None:
```

Also available as `driven_qubit_steady_state_f32`, with the same arguments and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `omega_rabi` | `float` | rad per time | Drive strength | Finite; any sign |
| `detuning` | `float` | rad per time | Drive minus qubit frequency | Finite; any sign |
| `gamma1` | `float` | 1 per time | Energy decay rate | Finite and strictly above 0 |
| `gamma_phi` | `float` | 1 per time | Phase decay rate | Finite and at least 0 |
| `out` | `B` | none | Output buffer | At least `4` entries |

**Result:** Returns `None`. Output unit: no unit. `out` holds the steady state.

**Errors:** `InvalidInputError` (also `ValueError`) for an input outside the table limits. Correct the named input or enlarge the named buffer.
Python argument and conversion errors also apply; see [Errors](#errors).

**Example:**

```python
import pyrmathlindblad as rm

out = [0j] * 4
rm.driven_qubit_steady_state(1.0, 0.0, 1.0, 0.0, out)
print(f"{out[3].real:.6f}")
```

```text
0.333333
```

**Method:** It uses the closed solution of the optical Bloch equations.

### qubit_relaxation

**In plain words:** Tells you how a free qubit decays and loses its phase over time.

**Call:**

```text
def qubit_relaxation(gamma1: RealInput, gamma_phi: RealInput, omega: RealInput, rho0: C, t: RealInput, out: B) -> None:
```

Also available as `qubit_relaxation_f32`, with the same arguments and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gamma1` | `float` | 1 per time | Energy decay rate | Finite and at least 0 |
| `gamma_phi` | `float` | 1 per time | Phase decay rate | Finite and at least 0 |
| `omega` | `float` | rad per time | Angular frequency | Finite; any sign |
| `rho0` | `C` | none | Initial state matrix | Exactly `4` finite entries; Hermitian |
| `t` | `float` | time | Evolution interval | Finite and at least 0 |
| `out` | `B` | none | Output buffer | At least `4` entries |

**Result:** Returns `None`. Output unit: no unit. `out` holds the state at time t.

**Errors:** `InvalidInputError` (also `ValueError`) for an input outside the table limits. Correct the named input or enlarge the named buffer.
Python argument and conversion errors also apply; see [Errors](#errors).

**Example:**

```python
import pyrmathlindblad as rm

rho = [0j, 0j, 0j, 1 + 0j]
out = [0j] * 4
rm.qubit_relaxation(1.0, 0.0, 0.0, rho, 1.0, out)
print(f"{out[3].real:.6f}")
```

```text
0.367879
```

**Method:** It uses the closed formulas with exp(-gamma1 t) and exp(-gamma2 t).

### qubit_thermal_relaxation

**In plain words:** Tells you how a qubit in a warm bath moves to heat balance.

**Call:**

```text
def qubit_thermal_relaxation(gamma1: RealInput, nbar: RealInput, gamma_phi: RealInput, omega: RealInput, rho0: C, t: RealInput, out: B) -> None:
```

Also available as `qubit_thermal_relaxation_f32`, with the same arguments and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gamma1` | `float` | 1 per time | Energy decay rate | Finite and at least 0 |
| `nbar` | `float` | none | Mean number of bath quanta | Finite and at least 0 |
| `gamma_phi` | `float` | 1 per time | Phase decay rate | Finite and at least 0 |
| `omega` | `float` | rad per time | Angular frequency | Finite; any sign |
| `rho0` | `C` | none | Initial state matrix | Exactly `4` finite entries; Hermitian |
| `t` | `float` | time | Evolution interval | Finite and at least 0 |
| `out` | `B` | none | Output buffer | At least `4` entries |

**Result:** Returns `None`. Output unit: no unit. `out` holds the state at time t.

**Errors:** `InvalidInputError` (also `ValueError`) for an input outside the table limits. Correct the named input or enlarge the named buffer.
`NoValueError` (also `ArithmeticError`): The combined rate or a result is not finite. Reduce the rates, bath occupation or time.
Python argument and conversion errors also apply; see [Errors](#errors).

**Example:**

```python
import pyrmathlindblad as rm

rho = [0j, 0j, 0j, 1 + 0j]
out = [0j] * 4
rm.qubit_thermal_relaxation(1.0, 0.5, 0.0, 0.0, rho, 1.0, out)
print(f"{out[3].real:.6f}")
```

```text
0.351501
```

**Method:** It uses the closed formulas with the total rate gamma1 (2 nbar + 1).

### bloch_vector

**In plain words:** Turns a qubit state into three coordinates on a ball. Use it to draw the state.

**Call:**

```text
def bloch_vector(rho: C, out: R) -> None:
```

Also available as `bloch_vector_f32`, with the same arguments and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rho` | `C` | none | State matrix | Exactly `4` finite entries; Hermitian |
| `out` | `R` | none | Output buffer | At least `3` entries |

**Result:** Returns `None`. Output unit: no unit. `out` holds x, y and z.

**Errors:** `InvalidInputError` (also `ValueError`) for an input outside the table limits. Correct the named input or enlarge the named buffer.
Python argument and conversion errors also apply; see [Errors](#errors).

**Example:**

```python
import pyrmathlindblad as rm

rho = [0j, 0j, 0j, 1 + 0j]
out = [0.0] * 3
rm.bloch_vector(rho, out)
print(out)
```

```text
[0.0, 0.0, 1.0]
```

**Method:** It takes x = 2 Re r10, y = 2 Im r10 and z = r11 - r00.

### bloch_state

**In plain words:** Turns three ball coordinates into a qubit state. It is the reverse of `bloch_vector`.

**Call:**

```text
def bloch_state(x: RealInput, y: RealInput, z: RealInput, out: B) -> None:
```

Also available as `bloch_state_f32`, with the same arguments and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `float` | none | Bloch coordinate | Finite; use `x*x+y*y+z*z <= 1` for a physical state |
| `y` | `float` | none | Bloch coordinate | Finite; use `x*x+y*y+z*z <= 1` for a physical state |
| `z` | `float` | none | Bloch coordinate | Finite; use `x*x+y*y+z*z <= 1` for a physical state |
| `out` | `B` | none | Output buffer | At least `4` entries |

**Result:** Returns `None`. Output unit: no unit. `out` holds the state.

**Errors:** `InvalidInputError` (also `ValueError`) for an input outside the table limits. Correct the named input or enlarge the named buffer.
Python argument and conversion errors also apply; see [Errors](#errors).

**Example:**

```python
import pyrmathlindblad as rm

out = [0j] * 4
rm.bloch_state(0.0, 0.0, -1.0, out)
print(out)
```

```text
[(1+0j), -0j, 0j, 0j]
```

**Method:** It puts (1-z)/2 and (1+z)/2 on the diagonal and (x + i y)/2 below it.

### no_jump_evolve

**In plain words:** Tells you how a state evolves while no jump happens, and how likely that is.

**Call:**

```text
def no_jump_evolve(model: Model, psi: C, t: RealInput, out: B, work: B) -> float:
```

Also available as `no_jump_evolve_f32`, with the same arguments and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `Model` | none | System inputs; `d = model.d` | Must meet the Model table |
| `psi` | `C` | none | State vector | Exactly `d` finite complex entries |
| `t` | `float` | time | Evolution interval | Finite and at least 0 |
| `out` | `B` | none | Output buffer | At least `d` entries |
| `work` | `B` | none | Temporary space | At least `4*d*d` complex entries |

**Result:** `float`; no unit. `out` holds the vector, not scaled. The function returns its squared length: the chance of no jump up to time t.

**Errors:** `InvalidInputError` (also `ValueError`) for an input outside the table limits. Correct the named input or enlarge the named buffer.
This includes invalid fields in `model`.
`NoValueError` (also `ArithmeticError`): The matrix norm or exponential overflows. Reduce the time or model scale.
Python argument and conversion errors also apply; see [Errors](#errors).

**Example:**

```python
import pyrmathlindblad as rm

model = rm.Model(2, [0j] * 4, [0j, 1 + 0j, 0j, 0j], [1.0])
out = [0j] * 2
work = [0j] * 16
survival = rm.no_jump_evolve(model, [0j, 1 + 0j], 1.0, out, work)
print(f"{survival:.6f}")
```

```text
0.367879
```

**Method:** It applies exp(-i H_eff t) to the vector.

### jump_trajectory

**In plain words:** Follows one random history of the system up to time t. You give the random numbers.

**Call:**

```text
def jump_trajectory(model: Model, psi0: C, t: RealInput, uniforms: Sequence[float], out: B, work: B) -> int:
```

Also available as `jump_trajectory_f32`, with the same arguments and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `Model` | none | System inputs; `d = model.d` | Must meet the Model table |
| `psi0` | `C` | none | State vector | Exactly `d` finite complex entries |
| `t` | `float` | time | Evolution interval | Finite and at least 0 |
| `uniforms` | `Sequence[float]` | none | Caller supplied random numbers | Finite; strictly between 0 and 1; enough for the trajectory |
| `out` | `B` | none | Output buffer | At least `d` entries |
| `work` | `B` | none | Temporary space | At least `5*d*d` complex entries |

**Result:** `int`; no unit. `out` holds the vector at time t, with length 1. The function returns the number of jumps.
The returned integer is a count and has no unit.

**Errors:** `InvalidInputError` (also `ValueError`) for an input outside the table limits. Correct the named input or enlarge the named buffer.
This includes invalid fields in `model`.
`NoValueError` (also `ArithmeticError`): A vector is zero, random numbers run out, the jump limit of 4096 is reached, or the exponential overflows. Supply a nonzero initial vector and enough numbers, or shorten the time interval.
Python argument and conversion errors also apply; see [Errors](#errors).

**Example:**

```python
import pyrmathlindblad as rm

model = rm.Model(2, [0j] * 4, [0j, 1 + 0j, 0j, 0j], [1.0])
out = [0j] * 2
work = [0j] * 20
jumps = rm.jump_trajectory(model, [0j, 1 + 0j], 1.0, [0.8, 0.5, 0.5], out, work)
print(jumps)
print([round(z.real, 6) for z in out])
```

```text
1
[1.0, 0.0]
```

**Method:** It finds each waiting time by bisection and picks the channel from the second random number.

### jump_probabilities

**In plain words:** Tells you how likely each loss channel is to fire now.

**Call:**

```text
def jump_probabilities(model: Model, psi: C, out: R) -> float:
```

Also available as `jump_probabilities_f32`, with the same arguments and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `Model` | none | System inputs; `d = model.d` | Must meet the Model table |
| `psi` | `C` | none | State vector | Exactly `d` finite complex entries |
| `out` | `R` | 1 per time | Output buffer | At least `len(model.rates)` entries |

**Result:** `float`; 1 per unit time. `out[k]` is the rate of channel k, in 1 per unit time. The function returns the total.

**Errors:** `InvalidInputError` (also `ValueError`) for an input outside the table limits. Correct the named input or enlarge the named buffer.
This includes invalid fields in `model`.
Python argument and conversion errors also apply; see [Errors](#errors).

**Example:**

```python
import pyrmathlindblad as rm

model = rm.Model(2, [0j] * 4, [0j, 1 + 0j, 0j, 0j], [1.0])
out = [0.0]
total = rm.jump_probabilities(model, [0j, 1 + 0j], out)
print(total, out)
```

```text
1.0 [1.0]
```

**Method:** It takes rate k times the squared length of jump matrix k applied to `psi`.

### apply_jump

**In plain words:** Gives the state right after one loss channel fired.

**Call:**

```text
def apply_jump(model: Model, which: int, psi: C, out: B) -> None:
```

Also available as `apply_jump_f32`, with the same arguments and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `Model` | none | System inputs; `d = model.d` | Must meet the Model table |
| `which` | `int` | index | Loss channel | Integer from 0 to `len(model.rates)-1` |
| `psi` | `C` | none | State vector | Exactly `d` finite complex entries |
| `out` | `B` | none | Output buffer | At least `d` entries |

**Result:** Returns `None`. Output unit: no unit. `out` holds the new vector with length 1.

**Errors:** `InvalidInputError` (also `ValueError`) for an input outside the table limits. Correct the named input or enlarge the named buffer.
This includes invalid fields in `model`.
`NoValueError` (also `ArithmeticError`): The selected jump gives a zero vector. Select a channel with a positive jump rate.
Python argument and conversion errors also apply; see [Errors](#errors).

**Example:**

```python
import pyrmathlindblad as rm

model = rm.Model(2, [0j] * 4, [0j, 1 + 0j, 0j, 0j], [1.0])
out = [0j] * 2
rm.apply_jump(model, 0, [0j, 1 + 0j], out)
print(out)
```

```text
[(1+0j), 0j]
```

**Method:** It applies the jump matrix and scales the result to length 1.

### normalize_ket

**In plain words:** Scales a state vector so its length is 1.

**Call:**

```text
def normalize_ket(d: int, psi: C, out: B) -> float:
```

Also available as `normalize_ket_f32`, with the same arguments and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `int` | count | Matrix dimension | Integer from 1 to 16 |
| `psi` | `C` | none | State vector | Exactly `d` finite complex entries |
| `out` | `B` | none | Output buffer | At least `d` entries |

**Result:** `float`; no unit. `out` holds the scaled vector. The function returns the old length.

**Errors:** `InvalidInputError` (also `ValueError`) for an input outside the table limits. Correct the named input or enlarge the named buffer.
`NoValueError` (also `ArithmeticError`): The input vector is zero. Supply a nonzero vector.
Python argument and conversion errors also apply; see [Errors](#errors).

**Example:**

```python
import pyrmathlindblad as rm

out = [0j] * 2
norm = rm.normalize_ket(2, [3 + 0j, 4 + 0j], out)
print(norm, out)
```

```text
5.0 [(0.6+0j), (0.8+0j)]
```

**Method:** It divides the vector by its length.

### expectation

**In plain words:** Tells you the average value that a measurement gives on a state. Use it to read out a number such as the mean energy.

**Call:**

```text
def expectation(d: int, op: C, rho: C) -> complex:
```

Also available as `expectation_f32`, with the same arguments and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `int` | count | Matrix dimension | Integer from 1 to 16 |
| `op` | `C` | measurement unit | Measurement matrix | Exactly `d*d` finite entries |
| `rho` | `C` | none | State matrix | Exactly `d*d` finite entries |

**Result:** `complex`; the unit of `op` times the unit of `rho` (normally none). One complex number, Tr(op rho). For a Hermitian `op` the imaginary part is near 0.

**Errors:** `InvalidInputError` (also `ValueError`) for an input outside the table limits. Correct the named input or enlarge the named buffer.
Python argument and conversion errors also apply; see [Errors](#errors).

**Example:**

```python
import pyrmathlindblad as rm

rho = [0j, 0j, 0j, 1 + 0j]
value = rm.expectation(2, [0j, 0j, 0j, 1 + 0j], rho)
print(value)
```

```text
(1+0j)
```

**Method:** It sums op[i][j] times rho[j][i].

### trace_of

**In plain words:** Tells you the total of the diagonal. Use it to check that a state still has total 1.

**Call:**

```text
def trace_of(d: int, a: C) -> complex:
```

Also available as `trace_of_f32`, with the same arguments and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `int` | count | Matrix dimension | Integer from 1 to 16 |
| `a` | `C` | chosen matrix unit | Matrix | Exactly `d*d` finite entries |

**Result:** `complex`; the unit of `a` (eigenvectors have no unit). One complex number.

**Errors:** `InvalidInputError` (also `ValueError`) for an input outside the table limits. Correct the named input or enlarge the named buffer.
Python argument and conversion errors also apply; see [Errors](#errors).

**Example:**

```python
import pyrmathlindblad as rm

rho = [0j, 0j, 0j, 1 + 0j]
value = rm.trace_of(2, rho)
print(value)
```

```text
(1+0j)
```

**Method:** It sums the diagonal.

### hermiticity_defect

**In plain words:** Tells you how far a matrix is from being Hermitian. Use it to find rounding damage in a state.

**Call:**

```text
def hermiticity_defect(d: int, a: C) -> float:
```

Also available as `hermiticity_defect_f32`, with the same arguments and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `int` | count | Matrix dimension | Integer from 1 to 16 |
| `a` | `C` | chosen matrix unit | Matrix | Exactly `d*d` finite entries |

**Result:** `float`; the unit of `a` (eigenvectors have no unit). A real number at least 0; 0 means Hermitian.

**Errors:** `InvalidInputError` (also `ValueError`) for an input outside the table limits. Correct the named input or enlarge the named buffer.
Python argument and conversion errors also apply; see [Errors](#errors).

**Example:**

```python
import pyrmathlindblad as rm

rho = [0j, 0j, 0j, 1 + 0j]
value = rm.hermiticity_defect(2, rho)
print(value)
```

```text
0.0
```

**Method:** It takes the largest size of a[i][j] minus the conjugate of a[j][i].

### purity_of

**In plain words:** Tells you if a state is pure or mixed. 1 means pure; a lower number means more mixed.

**Call:**

```text
def purity_of(d: int, rho: C) -> float:
```

Also available as `purity_of_f32`, with the same arguments and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `int` | count | Matrix dimension | Integer from 1 to 16 |
| `rho` | `C` | none | State matrix | Exactly `d*d` finite entries |

**Result:** `float`; no unit. A real number, 1/d to 1 for a true state.

**Errors:** `InvalidInputError` (also `ValueError`) for an input outside the table limits. Correct the named input or enlarge the named buffer.
Python argument and conversion errors also apply; see [Errors](#errors).

**Example:**

```python
import pyrmathlindblad as rm

value = rm.purity_of(2, [0.75 + 0j, 0j, 0j, 0.25 + 0j])
print(value)
```

```text
0.625
```

**Method:** It sums rho[i][j] times rho[j][i] and takes the real part.

### hermitian_eigenvalues

**In plain words:** Gives the basic energy-like numbers of a Hermitian matrix, smallest first. Use it to see the spectrum.

**Call:**

```text
def hermitian_eigenvalues(d: int, a: C, out: R, work: B) -> None:
```

Also available as `hermitian_eigenvalues_f32`, with the same arguments and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `int` | count | Matrix dimension | Integer from 1 to 16 |
| `a` | `C` | chosen matrix unit | Matrix | Exactly `d*d` finite entries; Hermitian |
| `out` | `R` | unit of `a` | Output buffer | At least `d` entries |
| `work` | `B` | none | Temporary space | At least `d*d` complex entries |

**Result:** Returns `None`. Output unit: the unit of `a` (eigenvectors have no unit). `out` holds the eigenvalues in rising order.

**Errors:** `InvalidInputError` (also `ValueError`) for an input outside the table limits. Correct the named input or enlarge the named buffer.
`NoValueError` (also `ArithmeticError`): The eigenvalue calculation overflows or does not converge within 64 sweeps. Use a smaller matrix scale.
Python argument and conversion errors also apply; see [Errors](#errors).

**Example:**

```python
import pyrmathlindblad as rm

rho = [0j, 0j, 0j, 1 + 0j]
out = [0.0] * 2
work = [0j] * 4
rm.hermitian_eigenvalues(2, rho, out, work)
print(out)
```

```text
[0.0, 1.0]
```

**Method:** It uses the cyclic Jacobi method with at most 64 sweeps.

### hermitian_eigensystem

**In plain words:** Gives the eigenvalues and the matching eigenvectors of a Hermitian matrix. Use it when you need the directions too.

**Call:**

```text
def hermitian_eigensystem(d: int, a: C, values: R, vectors: B, work: B) -> None:
```

Also available as `hermitian_eigensystem_f32`, with the same arguments and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `int` | count | Matrix dimension | Integer from 1 to 16 |
| `a` | `C` | chosen matrix unit | Matrix | Exactly `d*d` finite entries; Hermitian |
| `values` | `R` | unit of `a` | Eigenvalues, smallest first | At least `d` entries |
| `vectors` | `B` | none | Eigenvectors in columns | At least `d*d` entries |
| `work` | `B` | none | Temporary space | At least `d*d` complex entries |

**Result:** Returns `None`. Output unit: the unit of `a` (eigenvectors have no unit). `values` in rising order; column k of `vectors` belongs to value k.

**Errors:** `InvalidInputError` (also `ValueError`) for an input outside the table limits. Correct the named input or enlarge the named buffer.
`NoValueError` (also `ArithmeticError`): The eigenvalue calculation overflows or does not converge within 64 sweeps. Use a smaller matrix scale.
Python argument and conversion errors also apply; see [Errors](#errors).

**Example:**

```python
import pyrmathlindblad as rm

rho = [0j, 0j, 0j, 1 + 0j]
values = [0.0] * 2
vectors = [0j] * 4
work = [0j] * 4
rm.hermitian_eigensystem(2, rho, values, vectors, work)
print(values)
print(vectors)
```

```text
[0.0, 1.0]
[(1+0j), 0j, 0j, (1+0j)]
```

**Method:** It uses the cyclic Jacobi method and keeps the rotations.

### von_neumann_entropy

**In plain words:** Tells you how mixed a state is, in one number. 0 means pure; larger means more mixed.

**Call:**

```text
def von_neumann_entropy(d: int, rho: C, work: B) -> float:
```

Also available as `von_neumann_entropy_f32`, with the same arguments and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `int` | count | Matrix dimension | Integer from 1 to 16 |
| `rho` | `C` | none | State matrix | Exactly `d*d` finite entries; Hermitian |
| `work` | `B` | none | Temporary space | At least `d*d + d` complex entries |

**Result:** `float`; natural entropy units. A real number from 0 to ln(d), in natural units.

**Errors:** `InvalidInputError` (also `ValueError`) for an input outside the table limits. Correct the named input or enlarge the named buffer.
`NoValueError` (also `ArithmeticError`): The eigenvalue calculation overflows or does not converge within 64 sweeps. Use a smaller matrix scale.
Python argument and conversion errors also apply; see [Errors](#errors).

**Example:**

```python
import pyrmathlindblad as rm

work = [0j] * 6
value = rm.von_neumann_entropy(2, [0.5 + 0j, 0j, 0j, 0.5 + 0j], work)
print(f"{value:.6f}")
```

```text
0.693147
```

**Method:** It finds the eigenvalues and sums minus lambda times ln(lambda).

### trace_distance

**In plain words:** Tells you how well you can tell two states apart. 0 means equal; 1 means fully different.

**Call:**

```text
def trace_distance(d: int, rho: C, sigma: C, work: B) -> float:
```

Also available as `trace_distance_f32`, with the same arguments and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `int` | count | Matrix dimension | Integer from 1 to 16 |
| `rho` | `C` | none | State matrix | Exactly `d*d` finite entries; Hermitian |
| `sigma` | `C` | none | Second state matrix | Exactly `d*d` finite entries; Hermitian |
| `work` | `B` | none | Temporary space | At least `d*d + d` complex entries |

**Result:** `float`; no unit. A real number from 0 to 1 for true states.

**Errors:** `InvalidInputError` (also `ValueError`) for an input outside the table limits. Correct the named input or enlarge the named buffer.
`NoValueError` (also `ArithmeticError`): The eigenvalue calculation overflows or does not converge within 64 sweeps. Use a smaller matrix scale.
Python argument and conversion errors also apply; see [Errors](#errors).

**Example:**

```python
import pyrmathlindblad as rm

rho = [0j, 0j, 0j, 1 + 0j]
work = [0j] * 6
value = rm.trace_distance(2, rho, [1 + 0j, 0j, 0j, 0j], work)
print(value)
```

```text
1.0
```

**Method:** It takes half of the sum of the sizes of the eigenvalues of rho minus sigma.

### state_fidelity

**In plain words:** Tells you how close two states are. 1 means equal; 0 means fully different.

**Call:**

```text
def state_fidelity(d: int, rho: C, sigma: C, work: B) -> float:
```

Also available as `state_fidelity_f32`, with the same arguments and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `int` | count | Matrix dimension | Integer from 1 to 16 |
| `rho` | `C` | none | State matrix | Exactly `d*d` finite entries; Hermitian |
| `sigma` | `C` | none | Second state matrix | Exactly `d*d` finite entries; Hermitian |
| `work` | `B` | none | Temporary space | At least `4*d*d` complex entries |

**Result:** `float`; no unit. A real number from 0 to 1 for true states (the squared Uhlmann fidelity).

**Errors:** `InvalidInputError` (also `ValueError`) for an input outside the table limits. Correct the named input or enlarge the named buffer.
`NoValueError` (also `ArithmeticError`): The eigenvalue calculation overflows or does not converge within 64 sweeps. Use a smaller matrix scale.
Python argument and conversion errors also apply; see [Errors](#errors).

**Example:**

```python
import pyrmathlindblad as rm

rho = [0j, 0j, 0j, 1 + 0j]
work = [0j] * 16
value = rm.state_fidelity(2, rho, rho, work)
print(value)
```

```text
1.0
```

**Method:** It computes the square of the sum of the square roots of the eigenvalues of sqrt(rho) sigma sqrt(rho).

### two_time_correlation

**In plain words:** Tells you how a measurement now relates to a measurement after a delay. Use it for spectra and decay times.

**Call:**

```text
def two_time_correlation(model: Model, a: C, b: C, rho: C, tau: RealInput, work: B) -> complex:
```

Also available as `two_time_correlation_f32`, with the same arguments and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `Model` | none | System inputs; `d = model.d` | Must meet the Model table |
| `a` | `C` | measurement unit | Matrix | Exactly `d*d` finite entries |
| `b` | `C` | measurement unit | Second measurement matrix | Exactly `d*d` finite entries |
| `rho` | `C` | none | State matrix | Exactly `d*d` finite entries |
| `tau` | `float` | time | Delay | Finite and at least 0 |
| `work` | `B` | none | Temporary space | At least `4*d**4 + 2*d*d` complex entries |

**Result:** `complex`; the product of the units of `a` and `b`. One complex number, C(tau).

**Errors:** `InvalidInputError` (also `ValueError`) for an input outside the table limits. Correct the named input or enlarge the named buffer.
This includes invalid fields in `model`.
`NoValueError` (also `ArithmeticError`): The exponential overflows. Reduce the delay or model scale.
Python argument and conversion errors also apply; see [Errors](#errors).

**Example:**

```python
import pyrmathlindblad as rm

model = rm.Model(2, [0j] * 4, [0j, 1 + 0j, 0j, 0j], [1.0])
rho = [0j, 0j, 0j, 1 + 0j]
work = [0j] * 72
number = [0j, 0j, 0j, 1 + 0j]
value = rm.two_time_correlation(model, number, number, rho, 1.0, work)
print(f"{value.real:.6f}")
```

```text
0.367879
```

**Method:** It uses the quantum regression rule with the propagator.

### correlation_series

**In plain words:** Does the same for many equally spaced delays. Use it to draw a whole curve.

**Call:**

```text
def correlation_series(model: Model, a: C, b: C, rho: C, dtau: RealInput, out: B, work: B) -> None:
```

Also available as `correlation_series_f32`, with the same arguments and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `Model` | none | System inputs; `d = model.d` | Must meet the Model table |
| `a` | `C` | measurement unit | Matrix | Exactly `d*d` finite entries |
| `b` | `C` | measurement unit | Second measurement matrix | Exactly `d*d` finite entries |
| `rho` | `C` | none | State matrix | Exactly `d*d` finite entries |
| `dtau` | `float` | time | Gap between samples | Finite and at least 0 |
| `out` | `B` | none | Output buffer | 1 to 65536 entries; length sets the sample count |
| `work` | `B` | none | Temporary space | At least `4*d**4 + 2*d*d` complex entries |

**Result:** Returns `None`. Output unit: the product of the units of `a` and `b`. `out[m]` holds C(m times dtau).

**Errors:** `InvalidInputError` (also `ValueError`) for an input outside the table limits. Correct the named input or enlarge the named buffer.
This includes invalid fields in `model`.
`NoValueError` (also `ArithmeticError`): The exponential overflows. Reduce the delay or model scale.
Python argument and conversion errors also apply; see [Errors](#errors).

**Example:**

```python
import pyrmathlindblad as rm

model = rm.Model(2, [0j] * 4, [0j, 1 + 0j, 0j, 0j], [1.0])
rho = [0j, 0j, 0j, 1 + 0j]
out = [0j] * 3
work = [0j] * 72
number = [0j, 0j, 0j, 1 + 0j]
rm.correlation_series(model, number, number, rho, 0.5, out, work)
print([round(z.real, 6) for z in out])
```

```text
[1.0, 0.606531, 0.367879]
```

**Method:** It computes the propagator for `dtau` once and applies it again for each next delay.

## Errors

A failed numerical call raises a subclass of `LindbladError` (base class `Exception`).

| Exception | Built-in base | Cause and action |
|---|---|---|
| `InvalidInputError` | `ValueError` | Invalid input. Correct the field named by the error. |
| `NoValueError` | `ArithmeticError` | No numerical result. Use the cause and action in the function section. |
| `NullPointerError` | `ValueError` | A required value is missing. Check the call and report the problem if normal Python inputs cause it. |
| `PanicError` | `ArithmeticError` | An unexpected internal failure. Report the call and inputs. |
| `UnknownError` | `ArithmeticError` | An unclassified failure. Report the call and error details. |
| `LibraryNotFoundError` | `OSError` | The package cannot load. Reinstall a wheel for your platform; see the Python guide. |

Python can also raise `TypeError`, `ValueError` or `OverflowError` for a wrong argument type,
an invalid count or a value that cannot be converted.
These built-in exceptions have no package error attributes.
`LibraryNotFoundError` has a diagnostic message, but no numerical error attributes.

For numerical errors, read these attributes:

| Attribute | Type | Meaning |
|---|---|---|
| `status` | `int` | Error code |
| `kind` | `int` or `Kind` | Error category as an integer code |
| `kind_name` | `str` | Category as text |
| `name` | `str` | Bad field name |
| `reason` | `str` | Cause as text |
| `position` | `int` or `None` | Argument position, starting at zero, when available |
| `expected`, `found`, `index` | `int`, when present | Required size, actual size or bad entry index |
| `expected_value`, `found_value` | `float`, when present | Required or actual numerical limit |

`Kind` is an integer enum: `OK=0`, `INVALID_INPUT=1`, `NO_VALUE=2`,
`NULL_POINTER=3`, `PANIC=4`, and `UNKNOWN_ERROR=5`.
Use `getattr` for optional attributes. Catch the package base class to handle all numerical errors.

```python
import pyrmathlindblad as rm

try:
    rm.trace_of(2, [1 + 0j])
except rm.LindbladError as error:
    print(error.kind_name, error.name)
    print(error.reason)
    print("expected:", getattr(error, "expected", None))
    print("found:", getattr(error, "found", None))
```

```text
invalid_input a
has the wrong length
expected: None
found: None
```

## Number types

A real scalar accepts `float`, `int`, `fractions.Fraction`, or `numpy.float32`
(the `RealInput` type in the hints). All Python floats keep the existing binary64
results. Integers and Fractions together select the rounded C ratio form.
A float beside them selects binary64; each integer must be exactly representable.
`2**53 + 1` raises `ValueError`, including when it is a Fraction with denominator 1.
Booleans raise `TypeError`. Fractions need a nonzero denominator; Python rejects
`Fraction(1, 0)` with `ZeroDivisionError`. The normalized numerator and denominator
must fit signed 64-bit integers for the C ratio call.

When every real scalar is `numpy.float32`, the call selects binary32. NumPy is
optional and the package never imports it. The existing `_f32` names remain for
arrays, structures, complex inputs, and callers without NumPy. Finite scalar
inputs above the binary32 range raise `OverflowError` on those explicit forms.
Results use Python floats and complex numbers, including results written to caller
buffers. No exact scalar result exists in this index: its ratio forms are rounded.
If an exact scalar result is added to the index, it needs a Fraction result binding.

```python
from fractions import Fraction
import pyrmathlindblad as rm

for value in (0.5, 1, Fraction(1, 2)):
    out = [0j] * 4
    rm.thermal_state(2, value, out)
    print([round(z.real, 6) for z in out])
out = [0j] * 4
rm.thermal_state_f32(2, 0.5, out)
print([round(z.real, 6) for z in out])
```

```text
[0.75, 0.0, 0.0, 0.25]
[0.666667, 0.0, 0.0, 0.333333]
[0.75, 0.0, 0.0, 0.25]
[0.75, 0.0, 0.0, 0.25]
```

With NumPy already imported, `rm.thermal_state(2, numpy.float32(0.5), out)`
prints the same last list when formatted as above. Mixed binary32 and binary64
scalars select binary64.

Arrays, complex numbers and `Model` fields retain their existing representation;
the library allocates no conversion buffers. They do not get ratio or integer forms
when the index marks them absent. A scalar time, tolerance, rate or Bloch coordinate
beside such an input can still select its indexed ratio form. Dimensions, steps and
channel indices keep their integer meaning and do not select a number form.

The array-only `bloch_state_batch`, `bloch_vector_batch` and
`driven_qubit_steady_state_batch` have no Python binding: this binding carries
individual caller buffers, with no batch input conversion interface.
`batch_kernel` and `force_scalar_kernel` are internal Rust controls with no Python
binding and no real-number forms in the index.

Binary32 has less precision and a smaller range than binary64. The forms need not
return the same bits. For `evolve_adaptive`, epsilon is `2**-52` in binary64 and
`2**-23` in binary32. The qubit basis is ground first, then excited; its z coordinate
is excited population minus ground population. Dephasing gives a coherence decay
rate of `gamma1/2 + gamma_phi`. The package version is `rm.__version__`.

## Accuracy

The core validation report compares each function that has reference values in both number types with
independent calculations made with mpmath at 60 decimal digits.
A second mpmath calculation checks the reference values.
NumPy and SciPy give a separate comparison in 64-bit arithmetic.
Other tests check properties such as trace conservation.
Python tests compare all 41 numerical operations in both precisions with the core results,
including errors and the exact result bits.

Each checked case has its own error bound: `k * epsilon * scale`.
Here epsilon is the precision of the number type.
Scale accounts for the magnitude of the result and intermediate terms.
The largest measured error in the report is `1651601581018.551 * epsilon * scale`
for adaptive evolution in binary64. This includes time-step error.
That is about `0.000367 * scale`, below that case's bound of `0.003907 * scale`.
The largest binary32 error is `3076.383 * epsilon * scale`, also for adaptive evolution.
These measurements describe the checked cases. They are not a bound for every input.
Fixed-step evolution also has time-step error. Check that smaller steps give a stable answer.
Read the [validation report](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/validation-report.json)
for the per-function measurements.

## Release notes

**Latest update**

- Python pages include installation, wheel and usage notes.
- The plain-language function guide covers the available calculations.

Read the full [Changelog](https://github.com/ricemath/ricemath-lindblad/blob/main/CHANGELOG.md).

## Help

Report problems on the [issues page](https://github.com/ricemath/ricemath-lindblad/issues).
See the [Python guide](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/python.md)
for implementation and build details.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-lindblad/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-lindblad/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
