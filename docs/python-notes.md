# pyrmathlindblad: notes for Python users

## Number types

A real argument is a Python `float`.
A complex argument is a Python `complex`.
A matrix or a state is a flat sequence of numbers in row-major order.
A number in a complex sequence can be a `float` or an `int`.
Dimensions, steps and channel indices are Python integers that are not negative.
A negative value or a value that is not an `int` raises `ValueError`.
Each function has a `_f32` form.
It rounds its inputs to single precision.
It gives the results as exact Python floats.
All formulas use `hbar = 1`.

```python
import pyrmathlindblad as rm

rho = [0j, 0j, 0j, 1 + 0j]
exact = [0j] * 4
single = [0j] * 4
rm.qubit_relaxation(1.0, 0.0, 0.0, rho, 1.0, exact)
rm.qubit_relaxation_f32(1.0, 0.0, 0.0, rho, 1.0, single)
print(exact[3].real, single[3].real)
```

## Sequences and buffers

An input can be a list, a tuple, an `array.array` or a `memoryview`.
An output buffer is a list that the call fills in place.
The call writes the buffer only when it succeeds.
An `array.array` also works as an output buffer for real numbers.
A tuple as an output buffer raises `TypeError`.
An output buffer that is too short raises `InvalidInputError`.
The package does not use NumPy.

```python
import array

import pyrmathlindblad as rm

rho = (0j, 0j, 0j, 1 + 0j)
bloch = array.array("d", [0.0, 0.0, 0.0])
rm.bloch_vector(rho, bloch)
print(list(bloch))
```

## Work buffers

Many functions take a `work` list.
A `work` list is scratch space.
Its length depends on the dimension.
For `steady_state` the length is at least `d**4 + d*d`.
The documents `docs/c-api.md` and `spec/` give the sizes for the other functions.
A `work` list that is too short raises `InvalidInputError`.

```python
import pyrmathlindblad as rm

model = rm.Model(2, [0j] * 4, [0j, 1 + 0j, 0j, 0j], [1.0])
steady = [0j] * 4
rm.steady_state(model, steady, [0j] * 20)
print(steady)
```

## NaN and infinity

A real input that is NaN or infinite is not valid.
The function raises `InvalidInputError`.
The error has the name of the argument in `name` and its zero-based position in `position`.

```python
import math

import pyrmathlindblad as rm

rho = [0j, 0j, 0j, 1 + 0j]
try:
    rm.qubit_relaxation(1.0, 0.0, 0.0, rho, math.nan, [0j] * 4)
except rm.InvalidInputError as error:
    print(error.name, error.position)
```

## Errors

Every failed call raises a subclass of `LindbladError`.
The class depends on the error kind of the C status.

| Rust error | C status | Python class | Also a |
|---|---|---|---|
| `InvalidInput` | 1 | `InvalidInputError` | `ValueError` |
| `NoValue` | 2 | `NoValueError` | `ArithmeticError` |
| null pointer (C library) | 3 | `NullPointerError` | `ValueError` |
| panic | 4 | `PanicError` | `ArithmeticError` |
| other error | 5 | `UnknownError` | `ArithmeticError` |

An error has the fields `status`, `kind`, `kind_name`, `name`, `reason` and `position`.
For an invalid input, `status` adds 256 times the position plus 1 to the kind.
`position` is the zero-based position of the argument, or `None`.
The fields `expected`, `found`, `index`, `expected_value` and `found_value` exist only when the C library sets them.
Python can raise `TypeError`, `ValueError` or `OverflowError` before the core runs.
These errors have no native fields.

```python
import pyrmathlindblad as rm

model = rm.Model(2, [0j] * 4, [1 + 0j, 0j, 0j, -1 + 0j], [1.0])
try:
    rm.steady_state(model, [0j] * 4, [0j] * 20)
except rm.NoValueError as error:
    print(error.kind_name, error.reason)
    print(isinstance(error, ArithmeticError))
```

## Keyword arguments

Each argument has the name of the Rust argument.
You can give an argument by position or by keyword.

```python
import pyrmathlindblad as rm

rho = [0j, 0j, 0j, 1 + 0j]
out = [0j] * 4
rm.qubit_relaxation(gamma1=1.0, gamma_phi=0.0, omega=0.0, rho0=rho, t=1.0, out=out)
print(out[3].real)
```

## The Model class

`Model(d, h, jumps, rates)` groups the dimension, the Hamiltonian, the jump matrices and the rates.
It is a frozen dataclass, so you cannot assign a field.
The sequences inside it can still change.
The package checks the model when you call a function, not when you make the model.
The dimension is at most 16.
`complex_expm` takes a matrix of order at most 256.

## Results

A function returns `None` when it writes a buffer.
A function returns a `float`, a `complex` or an `int` for a single value.
The `int` results count the accepted steps of `evolve_adaptive` and the jumps of `jump_trajectory`.

## Threads and the GIL

The compiled module releases the GIL while it runs the Rust code.
The ctypes layer calls the C library through `ctypes`, which also releases the GIL.
The C library has no state.
Use a separate output list and a separate work list for each thread.
`python/tests/test_threads.py` runs every fixture row in 8 threads.
The results are the same as the results of serial calls.

## Compiled module or ctypes layer

The wheel has a compiled pyo3 module and a ctypes layer.
The package uses the compiled module when it can import it.
Otherwise it uses the ctypes layer.
Both give the same names, error classes and results.
`pyrmathlindblad.BACKEND` names the layer in use.

```python
import pyrmathlindblad as rm

print(rm.BACKEND)
```

The value is `"pyo3"` or `"ctypes"`.
The package loads the C library in both cases.
So `RICEMATH_LINDBLAD_LIB` applies to both.

## Source package and free-threaded wheels

The workflow job `sdist` builds a source package with `maturin sdist`; it holds the Rust sources and no built library.
The compiled module keeps every C function of `capi/` through `python/pyo3/src/keep.rs`, so the ctypes layer loads the C library from the module file when it finds no `_lib/` copy.
The job `freethreaded` builds wheels for Python 3.14t with `--no-default-features --features free-threaded`, which marks the module as safe to run without the GIL.

## Differences from the Rust API

- The Python name of a function is the name of the Rust function.
- The `f64` function has the plain name. The `f32` function has the suffix `_f32`. Rust uses one generic function.
- A Rust complex number is a Python `complex`.
- A Rust slice is a Python sequence. A Rust output slice is a Python list that the call fills.
- A Rust `Model` borrows slices. A Python `Model` holds sequences.
- A Rust `Error` is an exception class of the table above.
- A Rust function returns a `Result`. A Python function raises an exception instead.
