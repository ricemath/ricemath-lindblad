# pyrmathlindblad

**Languages:** [Rust](https://github.com/ricemath/ricemath-lindblad/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-lindblad/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-lindblad/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-lindblad/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#vb)

This library helps you work out how a small quantum system changes when it is not alone. Such a system leaks energy to its surroundings. For example, an atom in an excited state sends out light and falls to its ground state. The library takes a description of the system and gives you the state at a later time, or the state it settles into at the end. It also gives you a way to follow one random history of the system. Physicists, students and engineers who build quantum devices use it. A concrete example: you give it a two-level atom that decays at the rate 1. It tells you that after one unit of time the chance to find the atom still excited is about 0.37. The library works for `f32` and `f64` numbers. It uses no heap memory, and it has no other dependency.

It is for Python users who do physics, engineering and quantum optics calculations.
All formulas use `hbar = 1`. Choose one time unit for all inputs.
Frequencies use radians per time unit. Rates use 1 per time unit.

## Install

```sh
pip install pyrmathlindblad
```

- Python 3.11 or later is required (`requires-python = ">=3.11"`).
- The wheel is one abi3 file for each platform: Linux (x86_64 and aarch64), macOS (x86_64 and arm64) and Windows (x64).
- The wheel has no runtime dependency.

See also [Install](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/python-install.md),
[Wheels](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/python-wheels.md) and
[Python notes](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/python-notes.md).

Import the package with `import pyrmathlindblad as rm`.

## Quick start

This example lets an excited qubit decay for one time unit at decay rate one.

```python
import pyrmathlindblad as rm

rho = [0j, 0j, 0j, 1 + 0j]
relaxed = [0j] * 4
rm.qubit_relaxation(1.0, 0.0, 0.0, rho, 1.0, relaxed)
print(f"excited population: {relaxed[3].real:.6f}")
print(f"purity: {rm.purity_of(2, relaxed):.6f}")
```

The program prints these lines:

```text
excited population: 0.367879
purity: 0.534912
```

This complete program shows an input error:

```python
import pyrmathlindblad as rm

try:
    rm.destroy(0, [])
except rm.InvalidInputError as error:
    print(type(error).__name__)
    print("argument:", error.name)
    print("reason:", error.reason)
```

```text
InvalidInputError
argument: d
reason: is outside its range
```

## Functions

Each of the 41 functions has an `_f32` form in the same section.
Use the form without a suffix for the usual Python number precision.

[Model](#model) groups the system inputs.

- [complex_expm](#complex_expm)
- [lindblad_rhs](#lindblad_rhs)
- [liouvillian](#liouvillian)
- [effective_hamiltonian](#effective_hamiltonian)
- [evolve_adaptive](#evolve_adaptive)
- [normalize_ket](#normalize_ket)
- [jump_probabilities](#jump_probabilities)
- [apply_jump](#apply_jump)
- [expectation](#expectation)
- [trace_of](#trace_of)
- [hermiticity_defect](#hermiticity_defect)
- [purity_of](#purity_of)
- [hermitian_eigenvalues](#hermitian_eigenvalues)
- [von_neumann_entropy](#von_neumann_entropy)
- [trace_distance](#trace_distance)
- [hermitian_eigensystem](#hermitian_eigensystem)
- [state_fidelity](#state_fidelity)
- [destroy](#destroy)
- [create](#create)
- [number_operator](#number_operator)
- [thermal_state](#thermal_state)
- [coherent_ket](#coherent_ket)
- [spin_z](#spin_z)
- [spin_raise](#spin_raise)
- [spin_lower](#spin_lower)
- [spin_x](#spin_x)
- [spin_y](#spin_y)
- [propagator](#propagator)
- [evolve_exact](#evolve_exact)
- [two_time_correlation](#two_time_correlation)
- [correlation_series](#correlation_series)
- [evolve_rk4](#evolve_rk4)
- [evolve_rk4_driven](#evolve_rk4_driven)
- [steady_state](#steady_state)
- [no_jump_evolve](#no_jump_evolve)
- [jump_trajectory](#jump_trajectory)
- [qubit_relaxation](#qubit_relaxation)
- [driven_qubit_steady_state](#driven_qubit_steady_state)
- [qubit_thermal_relaxation](#qubit_thermal_relaxation)
- [bloch_vector](#bloch_vector)
- [bloch_state](#bloch_state)

Words used below:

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

- **Ket:** a vector of complex amplitudes for a pure state. Its squared length is 1.
- **Dephasing:** loss of the relative phase between levels.
- **Scratch space:** a list used for temporary results. Its final contents have no meaning.
- **Finite:** neither infinity nor NaN (the special value for an invalid number).
- **Conjugate:** a complex number with the sign of its imaginary part reversed.

In the signatures, `C = Sequence[complex]`, `B = MutableSequence[complex]`, and
`R = MutableSequence[float]`. These types come from `collections.abc`.
Use lists for `B` and `R`. Input sequences can be lists or tuples.
Matrices are flat lists stored row by row.
`d` is the number of levels. `m = len(model.rates)` is the number of loss channels.
The qubit basis is ground first, then excited.

Input lists have the exact stated length. Output and scratch lists need at least the stated length.
Make each list separately. Calls fill output lists in place and keep any extra entries.
The Python return value is separate from those lists.
Use finite numbers for all numeric inputs.
A physical density matrix is Hermitian, has trace 1, and has no negative eigenvalues.
The functions do not check all of these physical conditions.

### Model

**In plain words:** Groups the energy matrix, the loss channels and their rates for later calls.

**Call:** `Model(d: int, h: Sequence[complex], jumps: Sequence[complex], rates: Sequence[float])`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `int` | none | Number of levels | 1 to 16 |
| `h` | `Sequence[complex]` | rad/time | Energy matrix | Exactly `d*d` finite entries; Hermitian |
| `jumps` | `Sequence[complex]` | none | Consecutive loss matrices | Exactly `m*d*d` finite entries |
| `rates` | `Sequence[float]` | 1/time | One rate per loss matrix | Each finite and at least 0 |

**Result:** A `Model` object, with no unit. Its fields are `d`, `h`, `jumps`, and `rates`, as described above.
You cannot reassign a field. You can still change the entries of a supplied list.
There is no separate `_f32` model. The function you call selects the precision.

**Errors:** The constructor groups the inputs. A numerical call checks them and raises
`InvalidInputError` (`ValueError`) if a model limit above is broken.
Correct the named field before you call the function again.

**Example:**

```python
import pyrmathlindblad as rm

model = rm.Model(2, [0j, 0j, 0j, 1+0j], [0j, 1+0j, 0j, 0j], [1.0])
print(model.d, len(model.rates))
```

```text
2 1
```

**Method:** It stores the four inputs for later numerical calls.

### complex_expm

**In plain words:** Computes e to the power of a matrix times a number. Use it for exact evolution or for your own linear systems.

**Call:** `complex_expm(n: int, a: C, t: float, out: B, work: B) -> None`

`complex_expm_f32` has the same arguments and result types.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | none | Matrix size | Whole number from 1 to 256 |
| `a` | `C` | matrix unit | Input matrix | Exactly `n*n` finite entries |
| `t` | `float` | inverse of matrix unit | Evolution time | Finite; any sign |
| `out` | `B` | see Result | Filled output list | At least `n*n` entries |
| `work` | `B` | scratch | Temporary storage | At least `2*n*n` complex entries |

**Result:** `None`. `out` holds exp(t a).
The output matrix has no unit.

**Errors:**

- `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named argument or enlarge the named buffer.
- `NoValueError` (`ArithmeticError`): The scaled matrix or its exponential overflows. Reduce the magnitude of the matrix entries or reduce `t`.
- The common Python conversion and unexpected errors are listed in [Errors](#errors).

**Example:**

```python
import pyrmathlindblad as rm

out = [0j] * 4
work = [0j] * 8
rm.complex_expm(2, [0j, 0j, 0j, 1+0j], 1.0, out, work)
print([f"{z:.6f}" for z in out])
```

```text
['1.000000+0.000000j', '0.000000+0.000000j', '0.000000+0.000000j', '2.718282+0.000000j']
```

**Method:** It scales the matrix down, sums a Taylor polynomial and squares the result back.

### lindblad_rhs

**In plain words:** Tells you how fast each entry of a state changes right now. Use it when you write your own time-step loop.

**Call:** `lindblad_rhs(model: Model, rho: C, out: B, work: B) -> None`

`lindblad_rhs_f32` has the same arguments and result types.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `Model` | mixed; see Model | Energy and loss model | All fields meet the Model limits above |
| `rho` | `C` | none | State matrix | Exactly `d*d` finite entries |
| `out` | `B` | see Result | Filled output list | At least `d*d` entries |
| `work` | `B` | scratch | Temporary storage | At least `2*d*d` complex entries |

**Result:** `None`. `out` holds the rate of change of `rho`, per unit time.
Output entries have unit 1/time.

**Errors:**

- `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named argument or enlarge the named buffer.
  This includes invalid model fields. Check `d`, `h`, `jumps`, and `rates`.
- The common Python conversion and unexpected errors are listed in [Errors](#errors).

**Example:**

```python
import pyrmathlindblad as rm

model = rm.Model(2, [0j, 0j, 0j, 1+0j], [0j, 1+0j, 0j, 0j], [1.0])
rho = [0j, 0j, 0j, 1+0j]
out = [0j] * 4
work = [0j] * 8
rm.lindblad_rhs(model, rho, out, work)
print([f"{z:.6f}" for z in out])
```

```text
['1.000000+0.000000j', '0.000000+0.000000j', '0.000000+0.000000j', '-1.000000+0.000000j']
```

**Method:** It adds the energy term and one loss term for each jump matrix.

### liouvillian

**In plain words:** Builds one big matrix that does the same job as the rule above. Use it when you want to study the rule with linear algebra.

**Call:** `liouvillian(model: Model, out: B, work: B) -> None`

`liouvillian_f32` has the same arguments and result types.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `Model` | mixed; see Model | Energy and loss model | All fields meet the Model limits above |
| `out` | `B` | see Result | Filled output list | At least `d**4` entries |
| `work` | `B` | scratch | Temporary storage | At least `d*d` complex entries |

**Result:** `None`. The Liouvillian matrix, row by row, for the row-by-row layout of the state.
Output entries have unit 1/time.

**Errors:**

- `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named argument or enlarge the named buffer.
  This includes invalid model fields. Check `d`, `h`, `jumps`, and `rates`.
- The common Python conversion and unexpected errors are listed in [Errors](#errors).

**Example:**

```python
import pyrmathlindblad as rm

model = rm.Model(2, [0j, 0j, 0j, 1+0j], [0j, 1+0j, 0j, 0j], [1.0])
out = [0j] * 16
work = [0j] * 4
rm.liouvillian(model, out, work)
print([f"{z:.6f}" for z in out])
```

```text
['0.000000+0.000000j', '0.000000+0.000000j', '0.000000+0.000000j', '1.000000+0.000000j', '0.000000+0.000000j', '-0.500000+1.000000j', '0.000000+0.000000j', '0.000000+0.000000j', '0.000000+0.000000j', '0.000000+0.000000j', '-0.500000-1.000000j', '0.000000+0.000000j', '0.000000+0.000000j', '0.000000+0.000000j', '0.000000+0.000000j', '-1.000000+0.000000j']
```

**Method:** It sums the Kronecker products (see Words to know) of the energy and jump matrices.

### effective_hamiltonian

**In plain words:** Gives the energy matrix with the losses added as a decay. Use it for quantum jump work.

**Call:** `effective_hamiltonian(model: Model, out: B) -> None`

`effective_hamiltonian_f32` has the same arguments and result types.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `Model` | mixed; see Model | Energy and loss model | All fields meet the Model limits above |
| `out` | `B` | see Result | Filled output list | At least `d*d` entries |

**Result:** `None`. The effective energy matrix (not Hermitian when a rate is above 0).
Output entries have unit rad/time.

**Errors:**

- `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named argument or enlarge the named buffer.
  This includes invalid model fields. Check `d`, `h`, `jumps`, and `rates`.
- The common Python conversion and unexpected errors are listed in [Errors](#errors).

**Example:**

```python
import pyrmathlindblad as rm

model = rm.Model(2, [0j, 0j, 0j, 1+0j], [0j, 1+0j, 0j, 0j], [1.0])
out = [0j] * 4
rm.effective_hamiltonian(model, out)
print([f"{z:.6f}" for z in out])
```

```text
['0.000000+0.000000j', '0.000000-0.000000j', '0.000000+0.000000j', '1.000000-0.500000j']
```

**Method:** It subtracts half of i times each rate times jump-dagger-jump from the energy matrix.

### evolve_adaptive

**In plain words:** Gives the state after a time t, and picks the step size for you to meet an error limit. Use it when you do not know a good step size.

**Call:** `evolve_adaptive(model: Model, rho0: C, t: float, tol: float, out: B, work: B) -> int`

`evolve_adaptive_f32` has the same arguments and result types.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `Model` | mixed; see Model | Energy and loss model | All fields meet the Model limits above |
| `rho0` | `C` | none | Start state matrix | Exactly `d*d` finite entries |
| `t` | `float` | time | Evolution time | Finite; at least 0 |
| `tol` | `float` | none | Local relative error limit | Finite; `64*epsilon` to `1/16`; controls local error, not final error |
| `out` | `B` | see Result | Filled output list | At least `d*d` entries |
| `work` | `B` | scratch | Temporary storage | At least `12*d*d` complex entries |

**Result:** `int`. `out` holds the state at time t. The function returns the number of accepted steps.
No unit for a state, spin matrix, state vector, Bloch coordinate or count.

**Errors:**

- `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named argument or enlarge the named buffer.
  This includes invalid model fields. Check `d`, `h`, `jumps`, and `rates`.
- `NoValueError` (`ArithmeticError`): The method reaches 100000 attempted steps. Reduce the time interval or use a larger permitted `tol`.
- The common Python conversion and unexpected errors are listed in [Errors](#errors).

**Example:**

```python
import pyrmathlindblad as rm

model = rm.Model(2, [0j, 0j, 0j, 1+0j], [0j, 1+0j, 0j, 0j], [1.0])
rho = [0j, 0j, 0j, 1+0j]
out = [0j] * 4
work = [0j] * 48
result = rm.evolve_adaptive(model, rho, 1.0, 1e-5, out, work)
print(f"{result:.6f}")
print([f"{z:.6f}" for z in out])
```

```text
5.000000
['0.632120+0.000000j', '0.000000+0.000000j', '0.000000+0.000000j', '0.367880+0.000000j']
```

**Method:** It uses the Dormand-Prince 5(4) pair and changes the step size from the error estimate.

### normalize_ket

**In plain words:** Scales a state vector so its length is 1.

**Call:** `normalize_ket(d: int, psi: C, out: B) -> float`

`normalize_ket_f32` has the same arguments and result types.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `int` | none | Number of levels | Whole number from 1 to 16 |
| `psi` | `C` | none | State vector | Exactly `d` finite entries; nonzero |
| `out` | `B` | see Result | Filled output list | At least `d` entries |

**Result:** `float`. `out` holds the scaled vector. The function returns the old length.
The output and old length have no unit for a state vector.

**Errors:**

- `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named argument or enlarge the named buffer.
- `NoValueError` (`ArithmeticError`): The vector is zero. Supply a nonzero vector.
- The common Python conversion and unexpected errors are listed in [Errors](#errors).

**Example:**

```python
import pyrmathlindblad as rm

out = [0j] * 2
result = rm.normalize_ket(2, [0j, 1+0j], out)
print(f"{result:.6f}")
print([f"{z:.6f}" for z in out])
```

```text
1.000000
['0.000000+0.000000j', '1.000000+0.000000j']
```

**Method:** It divides the vector by its length.

### jump_probabilities

**In plain words:** Tells you how likely each loss channel is to fire now.

**Call:** `jump_probabilities(model: Model, psi: C, out: R) -> float`

`jump_probabilities_f32` has the same arguments and result types.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `Model` | mixed; see Model | Energy and loss model | All fields meet the Model limits above |
| `psi` | `C` | none | State vector | Exactly `d` finite entries |
| `out` | `R` | see Result | Filled output list | At least `m` entries |

**Result:** `float`. `out[k]` is the rate of channel k, in 1 per unit time. The function returns the total.
The return value and each output entry have unit 1/time. These are rates, not normalized probabilities.

**Errors:**

- `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named argument or enlarge the named buffer.
  This includes invalid model fields. Check `d`, `h`, `jumps`, and `rates`.
- The common Python conversion and unexpected errors are listed in [Errors](#errors).

**Example:**

```python
import pyrmathlindblad as rm

model = rm.Model(2, [0j, 0j, 0j, 1+0j], [0j, 1+0j, 0j, 0j], [1.0])
out = [0.0] * 1
result = rm.jump_probabilities(model, [0j, 1+0j], out)
print(f"{result:.6f}")
print([round(x, 6) for x in out])
```

```text
1.000000
[1.0]
```

**Method:** It takes rate k times the squared length of jump matrix k applied to `psi`.

### apply_jump

**In plain words:** Gives the state right after one loss channel fired.

**Call:** `apply_jump(model: Model, which: int, psi: C, out: B) -> None`

`apply_jump_f32` has the same arguments and result types.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `Model` | mixed; see Model | Energy and loss model | All fields meet the Model limits above |
| `which` | `int` | none | Loss channel index | Whole number from 0 to `m-1` |
| `psi` | `C` | none | State vector | Exactly `d` finite entries |
| `out` | `B` | see Result | Filled output list | At least `d` entries |

**Result:** `None`. `out` holds the new vector with length 1.
No unit for a state, spin matrix, state vector, Bloch coordinate or count.

**Errors:**

- `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named argument or enlarge the named buffer.
  This includes invalid model fields. Check `d`, `h`, `jumps`, and `rates`.
- `NoValueError` (`ArithmeticError`): The selected channel maps the vector to zero. Select a channel with a positive jump rate for this vector.
- The common Python conversion and unexpected errors are listed in [Errors](#errors).

**Example:**

```python
import pyrmathlindblad as rm

model = rm.Model(2, [0j, 0j, 0j, 1+0j], [0j, 1+0j, 0j, 0j], [1.0])
out = [0j] * 2
rm.apply_jump(model, 0, [0j, 1+0j], out)
print([f"{z:.6f}" for z in out])
```

```text
['1.000000+0.000000j', '0.000000+0.000000j']
```

**Method:** It applies the jump matrix and scales the result to length 1.

### expectation

**In plain words:** Tells you the average value that a measurement gives on a state. Use it to read out a number such as the mean energy.

**Call:** `expectation(d: int, op: C, rho: C) -> complex`

`expectation_f32` has the same arguments and result types.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `int` | none | Number of levels | Whole number from 1 to 16 |
| `op` | `C` | measurement unit | Measurement matrix | Exactly `d*d` finite entries |
| `rho` | `C` | none | State matrix | Exactly `d*d` finite entries |

**Result:** `complex`. One complex number, Tr(op rho). For a Hermitian `op` the imaginary part is near 0.
The result has the unit of `op`.

**Errors:**

- `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named argument or enlarge the named buffer.
- The common Python conversion and unexpected errors are listed in [Errors](#errors).

**Example:**

```python
import pyrmathlindblad as rm

rho = [0j, 0j, 0j, 1+0j]
result = rm.expectation(2, [0j, 0j, 0j, 1+0j], rho)
print(f"{result:.6f}")
```

```text
1.000000+0.000000j
```

**Method:** It sums op[i][j] times rho[j][i].

### trace_of

**In plain words:** Tells you the total of the diagonal. Use it to check that a state still has total 1.

**Call:** `trace_of(d: int, a: C) -> complex`

`trace_of_f32` has the same arguments and result types.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `int` | none | Number of levels | Whole number from 1 to 16 |
| `a` | `C` | matrix unit | Input matrix | Exactly `d*d` finite entries |

**Result:** `complex`. One complex number.
The result has the unit of `a`.

**Errors:**

- `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named argument or enlarge the named buffer.
- The common Python conversion and unexpected errors are listed in [Errors](#errors).

**Example:**

```python
import pyrmathlindblad as rm

result = rm.trace_of(2, [0j, 0j, 0j, 1+0j])
print(f"{result:.6f}")
```

```text
1.000000+0.000000j
```

**Method:** It sums the diagonal.

### hermiticity_defect

**In plain words:** Tells you how far a matrix is from being Hermitian. Use it to find rounding damage in a state.

**Call:** `hermiticity_defect(d: int, a: C) -> float`

`hermiticity_defect_f32` has the same arguments and result types.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `int` | none | Number of levels | Whole number from 1 to 16 |
| `a` | `C` | matrix unit | Input matrix | Exactly `d*d` finite entries |

**Result:** `float`. A real number at least 0; 0 means Hermitian.
The result has the unit of `a`.

**Errors:**

- `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named argument or enlarge the named buffer.
- The common Python conversion and unexpected errors are listed in [Errors](#errors).

**Example:**

```python
import pyrmathlindblad as rm

result = rm.hermiticity_defect(2, [0j, 0j, 0j, 1+0j])
print(f"{result:.6f}")
```

```text
0.000000
```

**Method:** It takes the largest size of a[i][j] minus the conjugate of a[j][i].

### purity_of

**In plain words:** Tells you if a state is pure or mixed. 1 means pure; a lower number means more mixed.

**Call:** `purity_of(d: int, rho: C) -> float`

`purity_of_f32` has the same arguments and result types.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `int` | none | Number of levels | Whole number from 1 to 16 |
| `rho` | `C` | none | State matrix | Exactly `d*d` finite entries |

**Result:** `float`. A real number, 1/d to 1 for a true state.
The result has no unit.

**Errors:**

- `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named argument or enlarge the named buffer.
- The common Python conversion and unexpected errors are listed in [Errors](#errors).

**Example:**

```python
import pyrmathlindblad as rm

rho = [0j, 0j, 0j, 1+0j]
result = rm.purity_of(2, rho)
print(f"{result:.6f}")
```

```text
1.000000
```

**Method:** It sums rho[i][j] times rho[j][i] and takes the real part.

### hermitian_eigenvalues

**In plain words:** Gives the basic energy-like numbers of a Hermitian matrix, smallest first. Use it to see the spectrum.

**Call:** `hermitian_eigenvalues(d: int, a: C, out: R, work: B) -> None`

`hermitian_eigenvalues_f32` has the same arguments and result types.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `int` | none | Number of levels | Whole number from 1 to 16 |
| `a` | `C` | matrix unit | Input matrix | Exactly `d*d` finite entries; Hermitian |
| `out` | `R` | see Result | Filled output list | At least `d` entries |
| `work` | `B` | scratch | Temporary storage | At least `d*d` complex entries |

**Result:** `None`. `out` holds the eigenvalues in rising order.
Eigenvalues have the unit of `a`. Eigenvectors have no unit.

**Errors:**

- `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named argument or enlarge the named buffer.
- `NoValueError` (`ArithmeticError`): The eigenvalue calculation overflows or does not converge in 64 sweeps, or a result is not finite. Check the input matrices and their scale.
- The common Python conversion and unexpected errors are listed in [Errors](#errors).

**Example:**

```python
import pyrmathlindblad as rm

out = [0.0] * 2
work = [0j] * 4
rm.hermitian_eigenvalues(2, [0j, 0j, 0j, 1+0j], out, work)
print([round(x, 6) for x in out])
```

```text
[0.0, 1.0]
```

**Method:** It uses the cyclic Jacobi method with at most 64 sweeps.

### von_neumann_entropy

**In plain words:** Tells you how mixed a state is, in one number. 0 means pure; larger means more mixed.

**Call:** `von_neumann_entropy(d: int, rho: C, work: B) -> float`

`von_neumann_entropy_f32` has the same arguments and result types.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `int` | none | Number of levels | Whole number from 1 to 16 |
| `rho` | `C` | none | State matrix | Exactly `d*d` finite entries; Hermitian |
| `work` | `B` | scratch | Temporary storage | At least `d*d+d` complex entries |

**Result:** `float`. A real number from 0 to ln(d), in natural units.
The result uses nats, based on the natural logarithm.

**Errors:**

- `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named argument or enlarge the named buffer.
- `NoValueError` (`ArithmeticError`): The eigenvalue calculation overflows or does not converge in 64 sweeps, or a result is not finite. Check the input matrices and their scale.
- The common Python conversion and unexpected errors are listed in [Errors](#errors).

**Example:**

```python
import pyrmathlindblad as rm

rho = [0j, 0j, 0j, 1+0j]
work = [0j] * 6
result = rm.von_neumann_entropy(2, rho, work)
print(f"{result:.6f}")
```

```text
0.000000
```

**Method:** It finds the eigenvalues and sums minus lambda times ln(lambda).

### trace_distance

**In plain words:** Tells you how well you can tell two states apart. 0 means equal; 1 means fully different.

**Call:** `trace_distance(d: int, rho: C, sigma: C, work: B) -> float`

`trace_distance_f32` has the same arguments and result types.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `int` | none | Number of levels | Whole number from 1 to 16 |
| `rho` | `C` | none | State matrix | Exactly `d*d` finite entries; Hermitian |
| `sigma` | `C` | none | Second state matrix | Exactly `d*d` finite entries; Hermitian |
| `work` | `B` | scratch | Temporary storage | At least `d*d+d` complex entries |

**Result:** `float`. A real number from 0 to 1 for true states.
The result has no unit.

**Errors:**

- `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named argument or enlarge the named buffer.
- `NoValueError` (`ArithmeticError`): The eigenvalue calculation overflows or does not converge in 64 sweeps, or a result is not finite. Check the input matrices and their scale.
- The common Python conversion and unexpected errors are listed in [Errors](#errors).

**Example:**

```python
import pyrmathlindblad as rm

rho = [0j, 0j, 0j, 1+0j]
work = [0j] * 6
result = rm.trace_distance(2, rho, [1+0j, 0j, 0j, 0j], work)
print(f"{result:.6f}")
```

```text
1.000000
```

**Method:** It takes half of the sum of the sizes of the eigenvalues of rho minus sigma.

### hermitian_eigensystem

**In plain words:** Gives the eigenvalues and the matching eigenvectors of a Hermitian matrix. Use it when you need the directions too.

**Call:** `hermitian_eigensystem(d: int, a: C, values: R, vectors: B, work: B) -> None`

`hermitian_eigensystem_f32` has the same arguments and result types.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `int` | none | Number of levels | Whole number from 1 to 16 |
| `a` | `C` | matrix unit | Input matrix | Exactly `d*d` finite entries; Hermitian |
| `values` | `R` | matrix unit | Eigenvalues, smallest first | At least `d` entries |
| `vectors` | `B` | none | Eigenvectors in columns | At least `d*d` entries |
| `work` | `B` | scratch | Temporary storage | At least `d*d` complex entries |

**Result:** `None`. `values` in rising order; column k of `vectors` belongs to value k.
Eigenvalues have the unit of `a`. Eigenvectors have no unit.

**Errors:**

- `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named argument or enlarge the named buffer.
- `NoValueError` (`ArithmeticError`): The eigenvalue calculation overflows or does not converge in 64 sweeps, or a result is not finite. Check the input matrices and their scale.
- The common Python conversion and unexpected errors are listed in [Errors](#errors).

**Example:**

```python
import pyrmathlindblad as rm

values = [0.0] * 2
vectors = [0j] * 4
work = [0j] * 4
rm.hermitian_eigensystem(2, [0j, 0j, 0j, 1+0j], values, vectors, work)
print([round(x, 6) for x in values])
print([f"{z:.6f}" for z in vectors])
```

```text
[0.0, 1.0]
['1.000000+0.000000j', '0.000000+0.000000j', '0.000000+0.000000j', '1.000000+0.000000j']
```

**Method:** It uses the cyclic Jacobi method and keeps the rotations.

### state_fidelity

**In plain words:** Tells you how close two states are. 1 means equal; 0 means fully different.

**Call:** `state_fidelity(d: int, rho: C, sigma: C, work: B) -> float`

`state_fidelity_f32` has the same arguments and result types.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `int` | none | Number of levels | Whole number from 1 to 16 |
| `rho` | `C` | none | State matrix | Exactly `d*d` finite entries; Hermitian |
| `sigma` | `C` | none | Second state matrix | Exactly `d*d` finite entries; Hermitian |
| `work` | `B` | scratch | Temporary storage | At least `4*d*d` complex entries |

**Result:** `float`. A real number from 0 to 1 for true states (the squared Uhlmann fidelity).
The result has no unit.

**Errors:**

- `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named argument or enlarge the named buffer.
- `NoValueError` (`ArithmeticError`): The eigenvalue calculation overflows or does not converge in 64 sweeps, or a result is not finite. Check the input matrices and their scale.
- The common Python conversion and unexpected errors are listed in [Errors](#errors).

**Example:**

```python
import pyrmathlindblad as rm

rho = [0j, 0j, 0j, 1+0j]
work = [0j] * 16
result = rm.state_fidelity(2, rho, [1+0j, 0j, 0j, 0j], work)
print(f"{result:.6f}")
```

```text
0.000000
```

**Method:** It computes the square of the sum of the square roots of the eigenvalues of sqrt(rho) sigma sqrt(rho).

### destroy

**In plain words:** Builds the matrix that removes one quantum from a mode. Use it as a loss channel or to build other operators.

**Call:** `destroy(d: int, out: B) -> None`

`destroy_f32` has the same arguments and result types.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `int` | none | Number of levels | Whole number from 1 to 16 |
| `out` | `B` | see Result | Filled output list | At least `d*d` entries |

**Result:** `None`. `out` holds the matrix, row by row.
No unit for a state, spin matrix, state vector, Bloch coordinate or count.

**Errors:**

- `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named argument or enlarge the named buffer.
- The common Python conversion and unexpected errors are listed in [Errors](#errors).

**Example:**

```python
import pyrmathlindblad as rm

out = [0j] * 4
rm.destroy(2, out)
print([f"{z:.6f}" for z in out])
```

```text
['0.000000+0.000000j', '1.000000+0.000000j', '0.000000+0.000000j', '0.000000+0.000000j']
```

**Method:** It puts the square root of n on the line just above the diagonal.

### create

**In plain words:** Builds the matrix that adds one quantum to a mode. Use it with `destroy` to build drive terms.

**Call:** `create(d: int, out: B) -> None`

`create_f32` has the same arguments and result types.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `int` | none | Number of levels | Whole number from 1 to 16 |
| `out` | `B` | see Result | Filled output list | At least `d*d` entries |

**Result:** `None`. `out` holds the matrix, row by row.
No unit for a state, spin matrix, state vector, Bloch coordinate or count.

**Errors:**

- `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named argument or enlarge the named buffer.
- The common Python conversion and unexpected errors are listed in [Errors](#errors).

**Example:**

```python
import pyrmathlindblad as rm

out = [0j] * 4
rm.create(2, out)
print([f"{z:.6f}" for z in out])
```

```text
['0.000000+0.000000j', '0.000000+0.000000j', '1.000000+0.000000j', '0.000000+0.000000j']
```

**Method:** It puts the square root of n on the line just below the diagonal.

### number_operator

**In plain words:** Builds the matrix that counts the quanta. Use it to read the mean number of quanta with `expectation`.

**Call:** `number_operator(d: int, out: B) -> None`

`number_operator_f32` has the same arguments and result types.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `int` | none | Number of levels | Whole number from 1 to 16 |
| `out` | `B` | see Result | Filled output list | At least `d*d` entries |

**Result:** `None`. `out` holds the matrix, row by row.
No unit for a state, spin matrix, state vector, Bloch coordinate or count.

**Errors:**

- `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named argument or enlarge the named buffer.
- The common Python conversion and unexpected errors are listed in [Errors](#errors).

**Example:**

```python
import pyrmathlindblad as rm

out = [0j] * 4
rm.number_operator(2, out)
print([f"{z:.6f}" for z in out])
```

```text
['0.000000+0.000000j', '0.000000+0.000000j', '0.000000+0.000000j', '1.000000+0.000000j']
```

**Method:** It puts 0, 1, 2 and so on on the diagonal.

### thermal_state

**In plain words:** Builds the state of a mode in heat balance. Use it as a start state, or to compare with a steady state.

**Call:** `thermal_state(d: int, nbar: float, out: B) -> None`

`thermal_state_f32` has the same arguments and result types.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `int` | none | Number of levels | Whole number from 1 to 16 |
| `nbar` | `float` | none | Mean number of bath or mode quanta | Finite; at least 0 |
| `out` | `B` | see Result | Filled output list | At least `d*d` entries |

**Result:** `None`. `out` holds a diagonal matrix with trace 1.
No unit for a state, spin matrix, state vector, Bloch coordinate or count.

**Errors:**

- `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named argument or enlarge the named buffer.
- The common Python conversion and unexpected errors are listed in [Errors](#errors).

**Example:**

```python
import pyrmathlindblad as rm

out = [0j] * 4
rm.thermal_state(2, 0.5, out)
print([f"{z:.6f}" for z in out])
```

```text
['0.750000+0.000000j', '0.000000+0.000000j', '0.000000+0.000000j', '0.250000+0.000000j']
```

**Method:** It uses weights q^n with q = nbar/(1+nbar) and scales them to sum 1.

### coherent_ket

**In plain words:** Builds the state of a mode that acts most like a classical wave. Use it as a start state.

**Call:** `coherent_ket(d: int, alpha: complex, out: B) -> None`

`coherent_ket_f32` has the same arguments and result types.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `int` | none | Number of levels | Whole number from 1 to 16 |
| `alpha` | `complex` | none | Coherent amplitude | Finite real and imaginary parts; magnitude at most 64 |
| `out` | `B` | see Result | Filled output list | At least `d` entries |

**Result:** `None`. `out` holds a vector with length 1.
No unit for a state, spin matrix, state vector, Bloch coordinate or count.

**Errors:**

- `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named argument or enlarge the named buffer.
- The common Python conversion and unexpected errors are listed in [Errors](#errors).

**Example:**

```python
import pyrmathlindblad as rm

out = [0j] * 2
rm.coherent_ket(2, 0.5+0.25j, out)
print([f"{z:.6f}" for z in out])
```

```text
['0.872872+0.000000j', '0.436436+0.218218j']
```

**Method:** It uses alpha^n / sqrt(n!) and scales the vector to length 1 over the `d` levels.

### spin_z

**In plain words:** Builds the spin matrix for the z direction, for spin j = (d-1)/2. Use it as an energy term in a magnetic field.

**Call:** `spin_z(d: int, out: B) -> None`

`spin_z_f32` has the same arguments and result types.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `int` | none | Number of levels | Whole number from 1 to 16 |
| `out` | `B` | see Result | Filled output list | At least `d*d` entries |

**Result:** `None`. `out` holds the matrix, row by row.
No unit for a state, spin matrix, state vector, Bloch coordinate or count.

**Errors:**

- `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named argument or enlarge the named buffer.
- The common Python conversion and unexpected errors are listed in [Errors](#errors).

**Example:**

```python
import pyrmathlindblad as rm

out = [0j] * 4
rm.spin_z(2, out)
print([f"{z:.6f}" for z in out])
```

```text
['-0.500000+0.000000j', '0.000000+0.000000j', '0.000000+0.000000j', '0.500000+0.000000j']
```

**Method:** It puts the values from -j to +j on the diagonal.

### spin_raise

**In plain words:** Builds the spin matrix that raises the spin value by one step. Use it to build `spin_x` and `spin_y`, or as a drive.

**Call:** `spin_raise(d: int, out: B) -> None`

`spin_raise_f32` has the same arguments and result types.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `int` | none | Number of levels | Whole number from 1 to 16 |
| `out` | `B` | see Result | Filled output list | At least `d*d` entries |

**Result:** `None`. `out` holds the matrix, row by row.
No unit for a state, spin matrix, state vector, Bloch coordinate or count.

**Errors:**

- `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named argument or enlarge the named buffer.
- The common Python conversion and unexpected errors are listed in [Errors](#errors).

**Example:**

```python
import pyrmathlindblad as rm

out = [0j] * 4
rm.spin_raise(2, out)
print([f"{z:.6f}" for z in out])
```

```text
['0.000000+0.000000j', '0.000000+0.000000j', '1.000000+0.000000j', '0.000000+0.000000j']
```

**Method:** It fills the line below the diagonal with sqrt((k+1)(d-1-k)).

### spin_lower

**In plain words:** Builds the spin matrix that lowers the spin value by one step. Use it as a loss channel for a spin.

**Call:** `spin_lower(d: int, out: B) -> None`

`spin_lower_f32` has the same arguments and result types.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `int` | none | Number of levels | Whole number from 1 to 16 |
| `out` | `B` | see Result | Filled output list | At least `d*d` entries |

**Result:** `None`. `out` holds the matrix, row by row.
No unit for a state, spin matrix, state vector, Bloch coordinate or count.

**Errors:**

- `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named argument or enlarge the named buffer.
- The common Python conversion and unexpected errors are listed in [Errors](#errors).

**Example:**

```python
import pyrmathlindblad as rm

out = [0j] * 4
rm.spin_lower(2, out)
print([f"{z:.6f}" for z in out])
```

```text
['0.000000+0.000000j', '1.000000+0.000000j', '0.000000+0.000000j', '0.000000+0.000000j']
```

**Method:** It is the transpose of `spin_raise`.

### spin_x

**In plain words:** Builds the spin matrix for the x direction. Use it as a drive term.

**Call:** `spin_x(d: int, out: B) -> None`

`spin_x_f32` has the same arguments and result types.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `int` | none | Number of levels | Whole number from 1 to 16 |
| `out` | `B` | see Result | Filled output list | At least `d*d` entries |

**Result:** `None`. `out` holds the matrix, row by row.
No unit for a state, spin matrix, state vector, Bloch coordinate or count.

**Errors:**

- `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named argument or enlarge the named buffer.
- The common Python conversion and unexpected errors are listed in [Errors](#errors).

**Example:**

```python
import pyrmathlindblad as rm

out = [0j] * 4
rm.spin_x(2, out)
print([f"{z:.6f}" for z in out])
```

```text
['0.000000+0.000000j', '0.500000+0.000000j', '0.500000+0.000000j', '0.000000+0.000000j']
```

**Method:** It is half of the sum of `spin_raise` and `spin_lower`.

### spin_y

**In plain words:** Builds the spin matrix for the y direction. Use it as a drive term.

**Call:** `spin_y(d: int, out: B) -> None`

`spin_y_f32` has the same arguments and result types.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `int` | none | Number of levels | Whole number from 1 to 16 |
| `out` | `B` | see Result | Filled output list | At least `d*d` entries |

**Result:** `None`. `out` holds the matrix, row by row.
No unit for a state, spin matrix, state vector, Bloch coordinate or count.

**Errors:**

- `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named argument or enlarge the named buffer.
- The common Python conversion and unexpected errors are listed in [Errors](#errors).

**Example:**

```python
import pyrmathlindblad as rm

out = [0j] * 4
rm.spin_y(2, out)
print([f"{z:.6f}" for z in out])
```

```text
['0.000000+0.000000j', '0.000000+0.500000j', '0.000000-0.500000j', '0.000000+0.000000j']
```

**Method:** It is the difference of `spin_raise` and `spin_lower`, divided by 2i.

### propagator

**In plain words:** Builds the matrix that moves any state forward by a time t. Use it when you move many states by the same time.

**Call:** `propagator(model: Model, t: float, out: B, work: B) -> None`

`propagator_f32` has the same arguments and result types.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `Model` | mixed; see Model | Energy and loss model | All fields meet the Model limits above |
| `t` | `float` | time | Evolution time | Finite; any sign |
| `out` | `B` | see Result | Filled output list | At least `d**4` entries |
| `work` | `B` | scratch | Temporary storage | At least `3*d**4` complex entries |

**Result:** `None`. The matrix exp(S t) of the Liouvillian S.
The output matrix has no unit.

**Errors:**

- `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named argument or enlarge the named buffer.
  This includes invalid model fields. Check `d`, `h`, `jumps`, and `rates`.
- `NoValueError` (`ArithmeticError`): The matrix exponential overflows. Reduce the time or delay, or reduce the model scale.
- The common Python conversion and unexpected errors are listed in [Errors](#errors).

**Example:**

```python
import pyrmathlindblad as rm

model = rm.Model(2, [0j, 0j, 0j, 1+0j], [0j, 1+0j, 0j, 0j], [1.0])
out = [0j] * 16
work = [0j] * 48
rm.propagator(model, 1.0, out, work)
print([f"{z:.6f}" for z in out])
```

```text
['1.000000+0.000000j', '0.000000+0.000000j', '0.000000+0.000000j', '0.632121+0.000000j', '0.000000+0.000000j', '0.327710+0.510378j', '0.000000+0.000000j', '0.000000+0.000000j', '0.000000+0.000000j', '0.000000+0.000000j', '0.327710-0.510378j', '0.000000+0.000000j', '0.000000+0.000000j', '0.000000+0.000000j', '0.000000+0.000000j', '0.367879+0.000000j']
```

**Method:** It takes the matrix exponential of the Liouvillian times t.

### evolve_exact

**In plain words:** Gives the state after a time t, with no step error. Use it for small systems when you want the best answer.

**Call:** `evolve_exact(model: Model, rho0: C, t: float, out: B, work: B) -> None`

`evolve_exact_f32` has the same arguments and result types.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `Model` | mixed; see Model | Energy and loss model | All fields meet the Model limits above |
| `rho0` | `C` | none | Start state matrix | Exactly `d*d` finite entries |
| `t` | `float` | time | Evolution time | Finite; any sign |
| `out` | `B` | see Result | Filled output list | At least `d*d` entries |
| `work` | `B` | scratch | Temporary storage | At least `4*d**4` complex entries |

**Result:** `None`. `out` holds the state at time t.
No unit for a state, spin matrix, state vector, Bloch coordinate or count.

**Errors:**

- `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named argument or enlarge the named buffer.
  This includes invalid model fields. Check `d`, `h`, `jumps`, and `rates`.
- `NoValueError` (`ArithmeticError`): The matrix exponential overflows. Reduce the time or delay, or reduce the model scale.
- The common Python conversion and unexpected errors are listed in [Errors](#errors).

**Example:**

```python
import pyrmathlindblad as rm

model = rm.Model(2, [0j, 0j, 0j, 1+0j], [0j, 1+0j, 0j, 0j], [1.0])
rho = [0j, 0j, 0j, 1+0j]
out = [0j] * 4
work = [0j] * 64
rm.evolve_exact(model, rho, 1.0, out, work)
print([f"{z:.6f}" for z in out])
```

```text
['0.632121+0.000000j', '0.000000+0.000000j', '0.000000+0.000000j', '0.367879+0.000000j']
```

**Method:** It applies the propagator to the start state.

### two_time_correlation

**In plain words:** Tells you how a measurement now relates to a measurement after a delay. Use it for spectra and decay times.

**Call:** `two_time_correlation(model: Model, a: C, b: C, rho: C, tau: float, work: B) -> complex`

`two_time_correlation_f32` has the same arguments and result types.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `Model` | mixed; see Model | Energy and loss model | All fields meet the Model limits above |
| `a` | `C` | measurement unit | First measurement matrix | Exactly `d*d` finite entries |
| `b` | `C` | measurement unit | Second measurement matrix | Exactly `d*d` finite entries |
| `rho` | `C` | none | State matrix | Exactly `d*d` finite entries |
| `tau` | `float` | time | Delay | Finite; at least 0 |
| `work` | `B` | scratch | Temporary storage | At least `4*d**4+2*d*d` complex entries |

**Result:** `complex`. One complex number, C(tau).
Each result has the product of the units of `a` and `b`.

**Errors:**

- `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named argument or enlarge the named buffer.
  This includes invalid model fields. Check `d`, `h`, `jumps`, and `rates`.
- `NoValueError` (`ArithmeticError`): The matrix exponential overflows. Reduce the time or delay, or reduce the model scale.
- The common Python conversion and unexpected errors are listed in [Errors](#errors).

**Example:**

```python
import pyrmathlindblad as rm

model = rm.Model(2, [0j, 0j, 0j, 1+0j], [0j, 1+0j, 0j, 0j], [1.0])
rho = [0j, 0j, 0j, 1+0j]
work = [0j] * 72
result = rm.two_time_correlation(model, [0j, 0j, 0j, 1+0j], [0j, 1+0j, 0j, 0j], rho, 1.0, work)
print(f"{result:.6f}")
```

```text
0.000000+0.000000j
```

**Method:** It uses the quantum regression rule with the propagator.

### correlation_series

**In plain words:** Does the same for many equally spaced delays. Use it to draw a whole curve.

**Call:** `correlation_series(model: Model, a: C, b: C, rho: C, dtau: float, out: B, work: B) -> None`

`correlation_series_f32` has the same arguments and result types.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `Model` | mixed; see Model | Energy and loss model | All fields meet the Model limits above |
| `a` | `C` | measurement unit | First measurement matrix | Exactly `d*d` finite entries |
| `b` | `C` | measurement unit | Second measurement matrix | Exactly `d*d` finite entries |
| `rho` | `C` | none | State matrix | Exactly `d*d` finite entries |
| `dtau` | `float` | time | Gap between delays | Finite; at least 0 |
| `out` | `B` | see Result | One result per delay, including zero delay | `1` to `65536` entries |
| `work` | `B` | scratch | Temporary storage | At least `4*d**4+2*d*d` complex entries |

**Result:** `None`. `out[m]` holds C(m times dtau).
Each result has the product of the units of `a` and `b`.

**Errors:**

- `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named argument or enlarge the named buffer.
  This includes invalid model fields. Check `d`, `h`, `jumps`, and `rates`.
- `NoValueError` (`ArithmeticError`): The matrix exponential overflows. Reduce the time or delay, or reduce the model scale.
- The common Python conversion and unexpected errors are listed in [Errors](#errors).

**Example:**

```python
import pyrmathlindblad as rm

model = rm.Model(2, [0j, 0j, 0j, 1+0j], [0j, 1+0j, 0j, 0j], [1.0])
rho = [0j, 0j, 0j, 1+0j]
out = [0j] * 3
work = [0j] * 72
rm.correlation_series(model, [0j, 0j, 0j, 1+0j], [0j, 1+0j, 0j, 0j], rho, 0.5, out, work)
print([f"{z:.6f}" for z in out])
```

```text
['0.000000+0.000000j', '0.000000+0.000000j', '0.000000+0.000000j']
```

**Method:** It computes the propagator for `dtau` once and applies it again for each next delay.

### evolve_rk4

**In plain words:** Gives the state after a time t, by a fixed number of equal steps. Use it when you want a fast, simple answer and know the step size is small enough.

**Call:** `evolve_rk4(model: Model, rho0: C, t: float, steps: int, out: B, work: B) -> None`

`evolve_rk4_f32` has the same arguments and result types.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `Model` | mixed; see Model | Energy and loss model | All fields meet the Model limits above |
| `rho0` | `C` | none | Start state matrix | Exactly `d*d` finite entries |
| `t` | `float` | time | Evolution time | Finite; any sign |
| `steps` | `int` | none | Equal time steps | Whole number from 1 to 1048576 |
| `out` | `B` | see Result | Filled output list | At least `d*d` entries |
| `work` | `B` | scratch | Temporary storage | At least `5*d*d` complex entries |

**Result:** `None`. `out` holds the state at time t.
No unit for a state, spin matrix, state vector, Bloch coordinate or count.

**Errors:**

- `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named argument or enlarge the named buffer.
  This includes invalid model fields. Check `d`, `h`, `jumps`, and `rates`.
- The common Python conversion and unexpected errors are listed in [Errors](#errors).

**Example:**

```python
import pyrmathlindblad as rm

model = rm.Model(2, [0j, 0j, 0j, 1+0j], [0j, 1+0j, 0j, 0j], [1.0])
rho = [0j, 0j, 0j, 1+0j]
out = [0j] * 4
work = [0j] * 20
rm.evolve_rk4(model, rho, 1.0, 32, out, work)
print([f"{z:.6f}" for z in out])
```

```text
['0.632121+0.000000j', '0.000000+0.000000j', '0.000000+0.000000j', '0.367879+0.000000j']
```

**Method:** It uses the classical fourth-order Runge-Kutta method.

### evolve_rk4_driven

**In plain words:** Does the same as `evolve_rk4`, but the energy changes with a cosine drive. Use it for a system under a periodic field.

**Call:** `evolve_rk4_driven(model: Model, h1: C, omega: float, rho0: C, t: float, steps: int, out: B, work: B) -> None`

`evolve_rk4_driven_f32` has the same arguments and result types.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `Model` | mixed; see Model | Energy and loss model | All fields meet the Model limits above |
| `h1` | `C` | rad/time | Cosine drive matrix | Exactly `d*d` finite entries; Hermitian |
| `omega` | `float` | rad/time | Angular frequency | Finite; any sign |
| `rho0` | `C` | none | Start state matrix | Exactly `d*d` finite entries |
| `t` | `float` | time | Evolution time | Finite; any sign |
| `steps` | `int` | none | Equal time steps | Whole number from 1 to 1048576 |
| `out` | `B` | see Result | Filled output list | At least `d*d` entries |
| `work` | `B` | scratch | Temporary storage | At least `5*d*d` complex entries |

**Result:** `None`. `out` holds the state at time t.
No unit for a state, spin matrix, state vector, Bloch coordinate or count.

**Errors:**

- `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named argument or enlarge the named buffer.
  This includes invalid model fields. Check `d`, `h`, `jumps`, and `rates`.
- The common Python conversion and unexpected errors are listed in [Errors](#errors).

**Example:**

```python
import pyrmathlindblad as rm

model = rm.Model(2, [0j, 0j, 0j, 1+0j], [0j, 1+0j, 0j, 0j], [1.0])
rho = [0j, 0j, 0j, 1+0j]
out = [0j] * 4
work = [0j] * 20
rm.evolve_rk4_driven(model, [0j, 0.25+0j, 0.25+0j, 0j], 1.0, rho, 1.0, 32, out, work)
print([f"{z:.6f}" for z in out])
```

```text
['0.642970+0.000000j', '0.033260-0.026981j', '0.033260+0.026981j', '0.357030+0.000000j']
```

**Method:** It uses the fourth-order Runge-Kutta method with the energy H + cos(omega s) H1.

### steady_state

**In plain words:** Tells you the state that the system reaches after a long time. Use it to see the end point without a time loop.

**Call:** `steady_state(model: Model, out: B, work: B) -> None`

`steady_state_f32` has the same arguments and result types.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `Model` | mixed; see Model | Energy and loss model | All fields meet the Model limits above |
| `out` | `B` | see Result | Filled output list | At least `d*d` entries |
| `work` | `B` | scratch | Temporary storage | At least `d**4+d*d` complex entries |

**Result:** `None`. `out` holds the steady state, with trace 1.
No unit for a state, spin matrix, state vector, Bloch coordinate or count.

**Errors:**

- `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named argument or enlarge the named buffer.
  This includes invalid model fields. Check `d`, `h`, `jumps`, and `rates`.
- `NoValueError` (`ArithmeticError`): A pivot is too small to find a unique steady state. Check that the loss channels select one steady state.
- The common Python conversion and unexpected errors are listed in [Errors](#errors).

**Example:**

```python
import pyrmathlindblad as rm

model = rm.Model(2, [0j, 0j, 0j, 1+0j], [0j, 1+0j, 0j, 0j], [1.0])
out = [0j] * 4
work = [0j] * 20
rm.steady_state(model, out, work)
print([f"{z:.6f}" for z in out])
```

```text
['1.000000+0.000000j', '0.000000-0.000000j', '-0.000000-0.000000j', '-0.000000-0.000000j']
```

**Method:** It solves the Liouvillian equation with the trace row by Gaussian elimination.

### no_jump_evolve

**In plain words:** Tells you how a state evolves while no jump happens, and how likely that is.

**Call:** `no_jump_evolve(model: Model, psi: C, t: float, out: B, work: B) -> float`

`no_jump_evolve_f32` has the same arguments and result types.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `Model` | mixed; see Model | Energy and loss model | All fields meet the Model limits above |
| `psi` | `C` | none | State vector | Exactly `d` finite entries |
| `t` | `float` | time | Evolution time | Finite; at least 0 |
| `out` | `B` | see Result | Filled output list | At least `d` entries |
| `work` | `B` | scratch | Temporary storage | At least `4*d*d` complex entries |

**Result:** `float`. `out` holds the vector, not scaled. The function returns its squared length: the chance of no jump up to time t.
The vector and return value have no unit. The return value is a probability when the input has length 1.

**Errors:**

- `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named argument or enlarge the named buffer.
  This includes invalid model fields. Check `d`, `h`, `jumps`, and `rates`.
- `NoValueError` (`ArithmeticError`): The matrix exponential overflows. Reduce the time or delay, or reduce the model scale.
- The common Python conversion and unexpected errors are listed in [Errors](#errors).

**Example:**

```python
import pyrmathlindblad as rm

model = rm.Model(2, [0j, 0j, 0j, 1+0j], [0j, 1+0j, 0j, 0j], [1.0])
out = [0j] * 2
work = [0j] * 16
result = rm.no_jump_evolve(model, [0j, 1+0j], 1.0, out, work)
print(f"{result:.6f}")
print([f"{z:.6f}" for z in out])
```

```text
0.367879
['0.000000+0.000000j', '0.327710-0.510378j']
```

**Method:** It applies exp(-i H_eff t) to the vector.

### jump_trajectory

**In plain words:** Follows one random history of the system up to time t. You give the random numbers.

**Call:** `jump_trajectory(model: Model, psi0: C, t: float, uniforms: Sequence[float], out: B, work: B) -> int`

`jump_trajectory_f32` has the same arguments and result types.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `Model` | mixed; see Model | Energy and loss model | All fields meet the Model limits above |
| `psi0` | `C` | none | Start state vector | Exactly `d` finite entries |
| `t` | `float` | time | Evolution time | Finite; at least 0 |
| `uniforms` | `Sequence[float]` | none | Caller random numbers | Finite; strictly between 0 and 1; enough for the whole path |
| `out` | `B` | see Result | Filled output list | At least `d` entries |
| `work` | `B` | scratch | Temporary storage | At least `5*d*d` complex entries |

**Result:** `int`. `out` holds the vector at time t, with length 1. The function returns the number of jumps.
No unit for a state, spin matrix, state vector, Bloch coordinate or count.

**Errors:**

- `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named argument or enlarge the named buffer.
  This includes invalid model fields. Check `d`, `h`, `jumps`, and `rates`.
- `NoValueError` (`ArithmeticError`): A vector is zero, the random numbers run out, no channel can be selected, the exponential overflows, or the jump count reaches 4096. Supply a nonzero start vector and more random numbers; reduce the time or check the model.
- The common Python conversion and unexpected errors are listed in [Errors](#errors).

**Example:**

```python
import pyrmathlindblad as rm

model = rm.Model(2, [0j, 0j, 0j, 1+0j], [0j, 1+0j, 0j, 0j], [1.0])
out = [0j] * 2
work = [0j] * 20
result = rm.jump_trajectory(model, [0j, 1+0j], 1.0, [0.8, 0.5, 0.5, 0.5], out, work)
print(f"{result:.6f}")
print([f"{z:.6f}" for z in out])
```

```text
1.000000
['0.975207-0.221296j', '0.000000+0.000000j']
```

**Method:** It finds each waiting time by bisection and picks the channel from the second random number.

### qubit_relaxation

**In plain words:** Tells you how a free qubit decays and loses its phase over time.

**Call:** `qubit_relaxation(gamma1: float, gamma_phi: float, omega: float, rho0: C, t: float, out: B) -> None`

`qubit_relaxation_f32` has the same arguments and result types.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gamma1` | `float` | 1/time | Decay rate | Finite; at least 0 |
| `gamma_phi` | `float` | 1/time | Dephasing rate | Finite; at least 0 |
| `omega` | `float` | rad/time | Angular frequency | Finite; any sign |
| `rho0` | `C` | none | Start state matrix | Exactly `4` finite entries; Hermitian |
| `t` | `float` | time | Evolution time | Finite; at least 0 |
| `out` | `B` | see Result | Filled output list | At least `4` entries |

**Result:** `None`. `out` holds the state at time t.
No unit for a state, spin matrix, state vector, Bloch coordinate or count.

**Errors:**

- `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named argument or enlarge the named buffer.
- The common Python conversion and unexpected errors are listed in [Errors](#errors).

**Example:**

```python
import pyrmathlindblad as rm

rho = [0j, 0j, 0j, 1+0j]
out = [0j] * 4
rm.qubit_relaxation(1.0, 0.1, 1.0, rho, 1.0, out)
print([f"{z:.6f}" for z in out])
```

```text
['0.632121+0.000000j', '0.000000-0.000000j', '0.000000+0.000000j', '0.367879+0.000000j']
```

**Method:** It uses the closed formulas with exp(-gamma1 t) and exp(-gamma2 t).

### driven_qubit_steady_state

**In plain words:** Tells you the state that a qubit reaches under a steady drive with loss.

**Call:** `driven_qubit_steady_state(omega_rabi: float, detuning: float, gamma1: float, gamma_phi: float, out: B) -> None`

`driven_qubit_steady_state_f32` has the same arguments and result types.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `omega_rabi` | `float` | rad/time | Drive strength | Finite; any sign |
| `detuning` | `float` | rad/time | Drive minus qubit frequency | Finite; any sign |
| `gamma1` | `float` | 1/time | Decay rate | Finite; greater than 0 |
| `gamma_phi` | `float` | 1/time | Dephasing rate | Finite; at least 0 |
| `out` | `B` | see Result | Filled output list | At least `4` entries |

**Result:** `None`. `out` holds the steady state.
No unit for a state, spin matrix, state vector, Bloch coordinate or count.

**Errors:**

- `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named argument or enlarge the named buffer.
- The common Python conversion and unexpected errors are listed in [Errors](#errors).

**Example:**

```python
import pyrmathlindblad as rm

out = [0j] * 4
rm.driven_qubit_steady_state(0.5, 0.25, 1.0, 0.1, out)
print([f"{z:.6f}" for z in out])
```

```text
['0.868996+0.000000j', '-0.109170+0.262009j', '-0.109170-0.262009j', '0.131004+0.000000j']
```

**Method:** It uses the closed solution of the optical Bloch equations.

### qubit_thermal_relaxation

**In plain words:** Tells you how a qubit in a warm bath moves to heat balance.

**Call:** `qubit_thermal_relaxation(gamma1: float, nbar: float, gamma_phi: float, omega: float, rho0: C, t: float, out: B) -> None`

`qubit_thermal_relaxation_f32` has the same arguments and result types.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gamma1` | `float` | 1/time | Decay rate | Finite; at least 0 |
| `nbar` | `float` | none | Mean number of bath or mode quanta | Finite; at least 0 |
| `gamma_phi` | `float` | 1/time | Dephasing rate | Finite; at least 0 |
| `omega` | `float` | rad/time | Angular frequency | Finite; any sign |
| `rho0` | `C` | none | Start state matrix | Exactly `4` finite entries; Hermitian |
| `t` | `float` | time | Evolution time | Finite; at least 0 |
| `out` | `B` | see Result | Filled output list | At least `4` entries |

**Result:** `None`. `out` holds the state at time t.
No unit for a state, spin matrix, state vector, Bloch coordinate or count.

**Errors:**

- `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named argument or enlarge the named buffer.
- `NoValueError` (`ArithmeticError`): The combined rate or a result is not finite. Reduce the rate, bath population or time scale.
- The common Python conversion and unexpected errors are listed in [Errors](#errors).

**Example:**

```python
import pyrmathlindblad as rm

rho = [0j, 0j, 0j, 1+0j]
out = [0j] * 4
rm.qubit_thermal_relaxation(1.0, 0.5, 0.1, 1.0, rho, 1.0, out)
print([f"{z:.6f}" for z in out])
```

```text
['0.648499+0.000000j', '0.000000-0.000000j', '0.000000+0.000000j', '0.351501+0.000000j']
```

**Method:** It uses the closed formulas with the total rate gamma1 (2 nbar + 1).

### bloch_vector

**In plain words:** Turns a qubit state into three coordinates on a ball. Use it to draw the state.

**Call:** `bloch_vector(rho: C, out: R) -> None`

`bloch_vector_f32` has the same arguments and result types.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rho` | `C` | none | State matrix | Exactly `4` finite entries; Hermitian |
| `out` | `R` | see Result | Filled output list | At least `3` entries |

**Result:** `None`. `out` holds x, y and z.
No unit for a state, spin matrix, state vector, Bloch coordinate or count.

**Errors:**

- `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named argument or enlarge the named buffer.
- The common Python conversion and unexpected errors are listed in [Errors](#errors).

**Example:**

```python
import pyrmathlindblad as rm

rho = [0j, 0j, 0j, 1+0j]
out = [0.0] * 3
rm.bloch_vector(rho, out)
print([round(x, 6) for x in out])
```

```text
[0.0, 0.0, 1.0]
```

**Method:** It takes x = 2 Re r10, y = 2 Im r10 and z = r11 - r00.

### bloch_state

**In plain words:** Turns three ball coordinates into a qubit state. It is the reverse of `bloch_vector`.

**Call:** `bloch_state(x: float, y: float, z: float, out: B) -> None`

`bloch_state_f32` has the same arguments and result types.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `float` | none | Bloch x coordinate | Finite |
| `y` | `float` | none | Bloch y coordinate | Finite |
| `z` | `float` | none | Bloch z coordinate | Finite |
| `out` | `B` | see Result | Filled output list | At least `4` entries |

**Result:** `None`. `out` holds the state.
No unit for a state, spin matrix, state vector, Bloch coordinate or count.

**Errors:**

- `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named argument or enlarge the named buffer.
- The common Python conversion and unexpected errors are listed in [Errors](#errors).

**Example:**

```python
import pyrmathlindblad as rm

out = [0j] * 4
rm.bloch_state(0.2, 0.4, -0.5, out)
print([f"{z:.6f}" for z in out])
```

```text
['0.750000+0.000000j', '0.100000-0.200000j', '0.100000+0.200000j', '0.250000+0.000000j']
```

**Method:** It puts (1-z)/2 and (1+z)/2 on the diagonal and (x + i y)/2 below it.

## Errors

A failed numerical call raises a subclass of `LindbladError` (`Exception`).
Catch a specific class when you can correct the input.
The function sections give the causes of the first two classes.

| Exception | Built-in base class | Cause and correction |
|---|---|---|
| `InvalidInputError` | `ValueError` | An argument is invalid. Correct its value, length or matrix form. |
| `NoValueError` | `ArithmeticError` | No numerical result was found. Follow the function's correction above. |
| `NullPointerError` | `ValueError` | Required data is missing. Use valid Python sequences; report this if it persists. |
| `PanicError` | `ArithmeticError` | An unexpected calculation failure occurred. Report the call and inputs. |
| `UnknownError` | `ArithmeticError` | An unknown failure occurred. Report the call and inputs. |

Ordinary Python errors can also occur in every call.
`TypeError` means an argument has the wrong type or the call has the wrong arguments.
Use the signature and the types in its table.
`ValueError` or `OverflowError` can occur when a value cannot be converted.
Use non-negative Python integers for dimensions, step counts and indices.
Use values that fit the selected number type.
`LibraryNotFoundError` (`OSError`) means the package cannot load its calculation component.
Reinstall the wheel for your platform. See the [Python guide](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/python.md) for setup details.

Read these fields on a `LindbladError`:

| Field | Type | Meaning |
|---|---|---|
| `status` | `int` | Numeric failure code |
| `kind` | `Kind` | Failure category: `INVALID_INPUT`, `NO_VALUE`, `NULL_POINTER`, `PANIC`, or `UNKNOWN_ERROR` |
| `kind_name` | `str` | Text name of the category |
| `name` | `str` | Argument name, or an empty string when no argument is named |
| `reason` | `str` | Cause of the failure |
| `position` | `int` or `None` | Argument position, starting at zero, when available |
| `expected`, `found` | `int`, when present | Required and supplied sizes or counts |
| `index` | `int`, when present | Position of a bad entry |
| `expected_value`, `found_value` | `float`, when present | Required and supplied numeric values |

Use `getattr` for optional fields:

```python
import pyrmathlindblad as rm

try:
    rm.destroy(2, [])
except rm.LindbladError as error:
    print(error.kind_name, error.name)
    print(error.reason)
    print("sizes:", getattr(error, "expected", None), getattr(error, "found", None))
    print("argument position:", error.position)
```

```text
invalid_input out
is too short
sizes: None None
argument position: 1
```

## Number types

Float and complex arguments are Python `float` and `complex`.
The usual functions calculate with 64-bit floating point numbers (f64).
The `_f32` forms round inputs to 32-bit floating point numbers (f32).
They return those values exactly as Python floats and complex components.
The smaller format has less precision and a smaller range.
For example, `epsilon` is `2**-52` for f64 and `2**-23` for f32.
It measures the spacing of numbers near 1.
For `evolve_adaptive`, the minimum `tol` is about `1.42e-14` for f64 and `7.63e-6` for f32.
Dimensions, steps and channel indices are non-negative Python integers.
No NumPy array or NumPy installation is required.

## Accuracy

The calculations were compared with mpmath calculations at 60 decimal digits.
A second independent high-precision calculation checked those reference values.
NumPy and SciPy calculations at 64-bit precision gave another comparison.
Other tests checked properties such as trace 1 and agreement between number types.
The Python calls were also checked against the core results, bit for bit.

The [validation report](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/validation-report.json)
gives the measured errors for 25 core functions in both number types.
It does not give a largest error for all 41 functions.
An error is the largest difference in any output entry.
The report divides it by `epsilon * scale`.
The scale is at least 1 and accounts for the reference values and the size of the calculation terms.
The largest reported error is `1651601581018.551` in these units for f64,
and `3076.383` for f32. Both occur in adaptive evolution.
These are scaled errors, not absolute errors or numbers of wrong digits.
Each function has its own bound, `k * epsilon * scale`.
All reported errors meet those bounds.
The adaptive bound includes time step error. Fixed-step Runge-Kutta comparisons use the same discrete method.
Reduce the step size or tolerance to check the time step error for your problem.
The adaptive tolerance controls the local estimate; it does not guarantee a final error.

## Release notes

**Unreleased**

- Function additions listed in the full changelog cover spin matrices, eigenvalues and eigenvectors,
  entropy, state distance and fidelity, driven evolution, correlations, thermal qubit relaxation,
  and Bloch vectors. The function sections above describe the Python forms.
- Expanded Python user documentation.

**0.1.1 — 2026-12-11**

- `pyrmathlindblad` 0.1.1 is available on PyPI.

Read the [full changelog](https://github.com/ricemath/ricemath-lindblad/blob/main/CHANGELOG.md).

## Help

Ask a question or report a problem on the
[issues page](https://github.com/ricemath/ricemath-lindblad/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-lindblad/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-lindblad/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
