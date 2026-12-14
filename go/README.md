# lindblad, for Go

**Languages:** [Rust](https://github.com/ricemath/ricemath-lindblad/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-lindblad/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-lindblad/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-lindblad/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#vb)

This library helps you work out how a small quantum system changes when it is not alone. Such a system leaks energy to its surroundings. For example, an atom in an excited state sends out light and falls to its ground state. The library takes a description of the system and gives you the state at a later time, or the state it settles into at the end. It also gives you a way to follow one random history of the system. Physicists, students and engineers who build quantum devices use it. A concrete example: you give it a two-level atom that decays at the rate 1. It tells you that after one unit of time the chance to find the atom still excited is about 0.37. The library works for `f32` and `f64` numbers. It uses no heap memory, and it has no other dependency.

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/lindblad.svg)](https://pkg.go.dev/ricemath.com/lindblad)

## Install

The package is not released yet, so `go get` does not work today. Build it from a checkout of the repository:

```sh
git clone https://github.com/ricemath/ricemath-lindblad
cd ricemath-lindblad/go
go build ./...
go test ./...
```

To use the package in your own program, add a `replace` line to the `go.mod` of your program. It must point to the `go` folder of the checkout:

```text
require ricemath.com/lindblad v0.0.0
replace ricemath.com/lindblad => ../ricemath-lindblad/go
```

- Go version: 1.24 or later.
- Platforms: any platform that Go supports. The package needs no cgo and no other module. Builds were checked for linux/amd64, linux/arm64, linux/s390x, darwin/arm64, windows/amd64 and js/wasm.
- Import line: `import "ricemath.com/lindblad"`. The package name is `lindblad`.
- More steps: [INSTALL.md](https://github.com/ricemath/ricemath-lindblad/blob/main/go/INSTALL.md).

## Quick start

A program that gets a result:

```go
package main

import (
	"fmt"

	"ricemath.com/lindblad"
)

func main() {
	a := []lindblad.Complex[float64]{{Re: 0.7113844752311707, Im: -0.48732098937034607}}
	out := make([]lindblad.Complex[float64], 1)
	work := make([]lindblad.Complex[float64], 2)
	if err := lindblad.ComplexExpm(1, a, 1.0, out, work); err != nil {
		panic(err)
	}
	fmt.Printf("exp(t A): %.10g %.10g\n", out[0].Re, out[0].Im)
}
```

```text
exp(t A): 1.799705282 -0.9537571467
```

A program that shows an error. A model with `d` equal to 0 is not valid:

```go
package main

import (
	"errors"
	"fmt"

	"ricemath.com/lindblad"
)

func main() {
	_, err := lindblad.NewModel[float64](0, nil, nil, nil)
	fmt.Printf("invalid input: %t\n", errors.Is(err, lindblad.ErrInvalidInput))
	var detail *lindblad.InvalidInputError
	if errors.As(err, &detail) {
		fmt.Printf("argument: %s; reason: %s\n", detail.Name, detail.Reason)
	}
	fmt.Printf("error: %v\n", err)
}
```

```text
invalid input: true
argument: d; reason: is outside its range
error: invalid input d: is outside its range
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

Each function has one section. Matrices are slices of `Complex[T]`, stored row by row. You give the output slice and the work slice. The length of a slice is a count of complex entries.

Not in this language: lindblad_rhs

In Go, the function `lindblad_rhs` has the name `RHS`.

| Function | What it does |
|---|---|
| [`NewModel`](#newmodel) | Packs the energy matrix, the loss channels and their rates into one checked object. |
| [`RHS`](#rhs) | Tells you how fast each entry of a state changes right now. |
| [`Liouvillian`](#liouvillian) | Builds one big matrix that does the same job as the rule above. |
| [`EffectiveHamiltonian`](#effectivehamiltonian) | Gives the energy matrix with the losses added as a decay. |
| [`Destroy`](#destroy) | Builds the matrix that removes one quantum from a mode. |
| [`Create`](#create) | Builds the matrix that adds one quantum to a mode. |
| [`NumberOperator`](#numberoperator) | Builds the matrix that counts the quanta. |
| [`ThermalState`](#thermalstate) | Builds the state of a mode in heat balance. |
| [`CoherentKet`](#coherentket) | Builds the state of a mode that acts most like a classical wave. |
| [`SpinZ`](#spinz) | Builds the spin matrix for the z direction, for spin j = (d-1)/2. |
| [`SpinRaise`](#spinraise) | Builds the spin matrix that raises the spin value by one step. |
| [`SpinLower`](#spinlower) | Builds the spin matrix that lowers the spin value by one step. |
| [`SpinX`](#spinx) | Builds the spin matrix for the x direction. |
| [`SpinY`](#spiny) | Builds the spin matrix for the y direction. |
| [`Expectation`](#expectation) | Tells you the average value that a measurement gives on a state. |
| [`TraceOf`](#traceof) | Tells you the total of the diagonal. |
| [`HermiticityDefect`](#hermiticitydefect) | Tells you how far a matrix is from being Hermitian. |
| [`PurityOf`](#purityof) | Tells you if a state is pure or mixed. |
| [`HermitianEigenvalues`](#hermitianeigenvalues) | Gives the basic energy-like numbers of a Hermitian matrix, smallest first. |
| [`HermitianEigensystem`](#hermitianeigensystem) | Gives the eigenvalues and the matching eigenvectors of a Hermitian matrix. |
| [`VonNeumannEntropy`](#vonneumannentropy) | Tells you how mixed a state is, in one number. |
| [`TraceDistance`](#tracedistance) | Tells you how well you can tell two states apart. |
| [`StateFidelity`](#statefidelity) | Tells you how close two states are. |
| [`ComplexExpm`](#complexexpm) | Computes e to the power of a matrix times a number. |
| [`Propagator`](#propagator) | Builds the matrix that moves any state forward by a time t. |
| [`EvolveExact`](#evolveexact) | Gives the state after a time t, with no step error. |
| [`EvolveRk4`](#evolverk4) | Gives the state after a time t, by a fixed number of equal steps. |
| [`EvolveRk4Driven`](#evolverk4driven) | Does the same as `evolve_rk4`, but the energy changes with a cosine drive. |
| [`EvolveAdaptive`](#evolveadaptive) | Gives the state after a time t, and picks the step size for you to meet an error limit. |
| [`SteadyState`](#steadystate) | Tells you the state that the system reaches after a long time. |
| [`TwoTimeCorrelation`](#twotimecorrelation) | Tells you how a measurement now relates to a measurement after a delay. |
| [`CorrelationSeries`](#correlationseries) | Does the same for many equally spaced delays. |
| [`QubitRelaxation`](#qubitrelaxation) | Tells you how a free qubit decays and loses its phase over time. |
| [`QubitThermalRelaxation`](#qubitthermalrelaxation) | Tells you how a qubit in a warm bath moves to heat balance. |
| [`DrivenQubitSteadyState`](#drivenqubitsteadystate) | Tells you the state that a qubit reaches under a steady drive with loss. |
| [`BlochVector`](#blochvector) | Turns a qubit state into three coordinates on a ball. |
| [`BlochState`](#blochstate) | Turns three ball coordinates into a qubit state. |
| [`NormalizeKet`](#normalizeket) | Scales a state vector so its length is 1. |
| [`JumpProbabilities`](#jumpprobabilities) | Tells you how likely each loss channel is to fire now. |
| [`ApplyJump`](#applyjump) | Gives the state right after one loss channel fired. |
| [`NoJumpEvolve`](#nojumpevolve) | Tells you how a state evolves while no jump happens, and how likely that is. |
| [`JumpTrajectory`](#jumptrajectory) | Follows one random history of the system up to time t. |

### `NewModel`

**In plain words:** Packs the energy matrix, the loss channels and their rates into one checked object. You need it before you evolve a state or look for a steady state.

- **Call:**

```go
func NewModel[T Float](d int, h, jumps []Complex[T], rates []T) (Model[T], error)
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `int` | none (count) | matrix size (a count, no unit) | a whole number from 1 to 16 |
| `h` | `[]Complex[T]` | radians per time | the energy matrix | `d*d` complex numbers, row by row, in angular frequency units (rad per unit time); it must be Hermitian (see Words to know) |
| `jumps` | `[]Complex[T]` | none | all jump matrices one after the other | `rates.len()*d*d` complex numbers, no unit |
| `rates` | `[]T` | 1 per time | one rate for each jump matrix | in 1 per unit time, each at least 0 |

- **Result:** A model that borrows your slices. The function also returns an `error`.

- **Errors:** It fails when: `d` is 0 or above 16; `h` is not Hermitian or has a NaN or infinite entry; a jump entry is NaN or infinite; a rate is negative or not finite. The error is a `*lindblad.InvalidInputError` (it matches `ErrInvalidInput`) or a `*lindblad.NoValueError` (it matches `ErrNoValue`). Correct the input that the error names.

- **Single precision:** call `lindblad.NewModel` with `float32` data. The type parameter `T` becomes `float32`.

- **Example:**

```go
type C = lindblad.Complex[float64]
z := func(re, im float64) C { return C{Re: re, Im: im} }
jumps := []C{z(0, 0), z(1, 0), z(0, 0), z(0, 0)}
m, err := lindblad.NewModel(2, make([]C, 4), jumps, []float64{1})
if err != nil {
	panic(err)
}
fmt.Printf("%d %d\n", m.Dim(), m.JumpCount())
```

```text
2 1
```

- **Method:** It checks each input and stores the slices; it copies nothing.

### `RHS`

**In plain words:** Tells you how fast each entry of a state changes right now. Use it when you write your own time-step loop.

- **Call:**

```go
func RHS[T Float](model *Model[T], rho, out, work []Complex[T]) error
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `*Model[T]` | none | the model | finite numbers only |
| `rho` | `[]Complex[T]` | none | the state | `d*d` complex numbers, trace 1 in normal use, all finite |
| `out` | `[]Complex[T]` | none | room for `d*d` results | finite numbers only |
| `work` | `[]Complex[T]` | none | scratch space of complex numbers (at least the size the function needs; a shorter slice gives an error) | finite numbers only |

- **Result:** `out` holds the rate of change of `rho`, per unit time. The function returns only an `error`.

- **Errors:** It fails when: An input has a NaN or infinite entry, or `out` or `work` is too short. The error is a `*lindblad.InvalidInputError` (it matches `ErrInvalidInput`) or a `*lindblad.NoValueError` (it matches `ErrNoValue`). Correct the input that the error names.

- **Single precision:** call `lindblad.RHS` with `float32` data. The type parameter `T` becomes `float32`.

- **Example:**

```go
type C = lindblad.Complex[float64]
z := func(re, im float64) C { return C{Re: re, Im: im} }
m, err := lindblad.NewModel(2, make([]C, 4), []C{z(0, 0), z(1, 0), z(0, 0), z(0, 0)}, []float64{1})
if err != nil {
	panic(err)
}
rho := []C{z(0, 0), z(0, 0), z(0, 0), z(1, 0)}
out := make([]C, 4)
work := make([]C, 256)
if err := lindblad.RHS(&m, rho, out, work); err != nil {
	panic(err)
}
fmt.Printf("%.4f %.4f\n", out[0].Re, out[3].Re)
```

```text
1.0000 -1.0000
```

- **Method:** It adds the energy term and one loss term for each jump matrix.

### `Liouvillian`

**In plain words:** Builds one big matrix that does the same job as the rule above. Use it when you want to study the rule with linear algebra.

- **Call:**

```go
func Liouvillian[T Float](model *Model[T], out, work []Complex[T]) error
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `*Model[T]` | none | the model | finite numbers only |
| `out` | `[]Complex[T]` | none | room for `d^2 * d^2` complex numbers | finite numbers only |
| `work` | `[]Complex[T]` | none | scratch space | finite numbers only |

- **Result:** The Liouvillian matrix, row by row, for the row-by-row layout of the state. The function returns only an `error`.

- **Errors:** It fails when: `out` or `work` is too short. The error is a `*lindblad.InvalidInputError` (it matches `ErrInvalidInput`) or a `*lindblad.NoValueError` (it matches `ErrNoValue`). Correct the input that the error names.

- **Single precision:** call `lindblad.Liouvillian` with `float32` data. The type parameter `T` becomes `float32`.

- **Example:**

```go
type C = lindblad.Complex[float64]
z := func(re, im float64) C { return C{Re: re, Im: im} }
m, err := lindblad.NewModel(2, make([]C, 4), []C{z(0, 0), z(1, 0), z(0, 0), z(0, 0)}, []float64{1})
if err != nil {
	panic(err)
}
out := make([]C, 16)
work := make([]C, 256)
if err := lindblad.Liouvillian(&m, out, work); err != nil {
	panic(err)
}
fmt.Printf("%.4f %.4f %.4f\n", out[0].Re, out[5].Re, out[15].Re)
```

```text
0.0000 -0.5000 -1.0000
```

- **Method:** It sums the Kronecker products (see Words to know) of the energy and jump matrices.

### `EffectiveHamiltonian`

**In plain words:** Gives the energy matrix with the losses added as a decay. Use it for quantum jump work.

- **Call:**

```go
func EffectiveHamiltonian[T Float](model *Model[T], out []Complex[T]) error
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `*Model[T]` | none | the model | finite numbers only |
| `out` | `[]Complex[T]` | none | room for `d*d` complex numbers | finite numbers only |

- **Result:** The effective energy matrix (not Hermitian when a rate is above 0). The function returns only an `error`.

- **Errors:** It fails when: `out` is too short. The error is a `*lindblad.InvalidInputError` (it matches `ErrInvalidInput`) or a `*lindblad.NoValueError` (it matches `ErrNoValue`). Correct the input that the error names.

- **Single precision:** call `lindblad.EffectiveHamiltonian` with `float32` data. The type parameter `T` becomes `float32`.

- **Example:**

```go
type C = lindblad.Complex[float64]
z := func(re, im float64) C { return C{Re: re, Im: im} }
m, err := lindblad.NewModel(2, make([]C, 4), []C{z(0, 0), z(1, 0), z(0, 0), z(0, 0)}, []float64{1})
if err != nil {
	panic(err)
}
out := make([]C, 4)
if err := lindblad.EffectiveHamiltonian(&m, out); err != nil {
	panic(err)
}
fmt.Printf("%.4f %.4f\n", out[3].Re, out[3].Im)
```

```text
0.0000 -0.5000
```

- **Method:** It subtracts half of i times each rate times jump-dagger-jump from the energy matrix.

### `Destroy`

**In plain words:** Builds the matrix that removes one quantum from a mode. Use it as a loss channel or to build other operators.

- **Call:**

```go
func Destroy[T Float](d int, out []Complex[T]) error
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `int` | none (count) | matrix size (a count, no unit) | a whole number from 1 to 16 |
| `out` | `[]Complex[T]` | none | room for `d*d` complex numbers | finite numbers only |

- **Result:** `out` holds the matrix, row by row. The function returns only an `error`.

- **Errors:** It fails when: `d` is 0 or above 16, or `out` is too short. The error is a `*lindblad.InvalidInputError` (it matches `ErrInvalidInput`) or a `*lindblad.NoValueError` (it matches `ErrNoValue`). Correct the input that the error names.

- **Single precision:** call `lindblad.Destroy` with `float32` data. The type parameter `T` becomes `float32`.

- **Example:**

```go
type C = lindblad.Complex[float64]
out := make([]C, 9)
if err := lindblad.Destroy(3, out); err != nil {
	panic(err)
}
fmt.Printf("%.4f\n", out[1].Re)
```

```text
1.0000
```

- **Method:** It puts the square root of n on the line just above the diagonal.

### `Create`

**In plain words:** Builds the matrix that adds one quantum to a mode. Use it with `destroy` to build drive terms.

- **Call:**

```go
func Create[T Float](d int, out []Complex[T]) error
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `int` | none (count) | matrix size (a count, no unit) | a whole number from 1 to 16 |
| `out` | `[]Complex[T]` | none | room for `d*d` complex numbers | finite numbers only |

- **Result:** `out` holds the matrix, row by row. The function returns only an `error`.

- **Errors:** It fails when: `d` is 0 or above 16, or `out` is too short. The error is a `*lindblad.InvalidInputError` (it matches `ErrInvalidInput`) or a `*lindblad.NoValueError` (it matches `ErrNoValue`). Correct the input that the error names.

- **Single precision:** call `lindblad.Create` with `float32` data. The type parameter `T` becomes `float32`.

- **Example:**

```go
type C = lindblad.Complex[float64]
out := make([]C, 9)
if err := lindblad.Create(3, out); err != nil {
	panic(err)
}
fmt.Printf("%.4f\n", out[3].Re)
```

```text
1.0000
```

- **Method:** It puts the square root of n on the line just below the diagonal.

### `NumberOperator`

**In plain words:** Builds the matrix that counts the quanta. Use it to read the mean number of quanta with `expectation`.

- **Call:**

```go
func NumberOperator[T Float](d int, out []Complex[T]) error
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `int` | none (count) | matrix size (a count, no unit) | a whole number from 1 to 16 |
| `out` | `[]Complex[T]` | none | room for `d*d` complex numbers | finite numbers only |

- **Result:** `out` holds the matrix, row by row. The function returns only an `error`.

- **Errors:** It fails when: `d` is 0 or above 16, or `out` is too short. The error is a `*lindblad.InvalidInputError` (it matches `ErrInvalidInput`) or a `*lindblad.NoValueError` (it matches `ErrNoValue`). Correct the input that the error names.

- **Single precision:** call `lindblad.NumberOperator` with `float32` data. The type parameter `T` becomes `float32`.

- **Example:**

```go
type C = lindblad.Complex[float64]
out := make([]C, 9)
if err := lindblad.NumberOperator(3, out); err != nil {
	panic(err)
}
fmt.Printf("%.4f\n", out[8].Re)
```

```text
2.0000
```

- **Method:** It puts 0, 1, 2 and so on on the diagonal.

### `ThermalState`

**In plain words:** Builds the state of a mode in heat balance. Use it as a start state, or to compare with a steady state.

- **Call:**

```go
func ThermalState[T Float](d int, nbar T, out []Complex[T]) error
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `int` | none (count) | matrix size (a count, no unit) | a whole number from 1 to 16 |
| `nbar` | `T` | none (mean count) | the mean number of quanta (no unit) | finite, at least 0 |
| `out` | `[]Complex[T]` | none | room for `d*d` complex numbers | finite numbers only |

- **Result:** `out` holds a diagonal matrix with trace 1. The function returns only an `error`.

- **Errors:** It fails when: `d` is 0 or above 16, `nbar` is negative or not finite, or `out` is too short. The error is a `*lindblad.InvalidInputError` (it matches `ErrInvalidInput`) or a `*lindblad.NoValueError` (it matches `ErrNoValue`). Correct the input that the error names.

- **Single precision:** call `lindblad.ThermalState` with `float32` data. The type parameter `T` becomes `float32`.

- **Example:**

```go
type C = lindblad.Complex[float64]
out := make([]C, 4)
if err := lindblad.ThermalState(2, 1.0, out); err != nil {
	panic(err)
}
fmt.Printf("%.4f %.4f\n", out[0].Re, out[3].Re)
```

```text
0.6667 0.3333
```

- **Method:** It uses weights q^n with q = nbar/(1+nbar) and scales them to sum 1.

### `CoherentKet`

**In plain words:** Builds the state of a mode that acts most like a classical wave. Use it as a start state.

- **Call:**

```go
func CoherentKet[T Float](d int, alpha Complex[T], out []Complex[T]) error
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `int` | none (count) | matrix size (a count, no unit) | a whole number from 1 to 16 |
| `alpha` | `Complex[T]` | none | a complex number | finite, with size at most 64 |
| `out` | `[]Complex[T]` | none | room for `d` complex numbers | finite numbers only |

- **Result:** `out` holds a vector with length 1. The function returns only an `error`.

- **Errors:** It fails when: `d` is 0 or above 16, `alpha` is not finite or larger than 64, or `out` is too short. The error is a `*lindblad.InvalidInputError` (it matches `ErrInvalidInput`) or a `*lindblad.NoValueError` (it matches `ErrNoValue`). Correct the input that the error names.

- **Single precision:** call `lindblad.CoherentKet` with `float32` data. The type parameter `T` becomes `float32`.

- **Example:**

```go
type C = lindblad.Complex[float64]
z := func(re, im float64) C { return C{Re: re, Im: im} }
out := make([]C, 3)
if err := lindblad.CoherentKet(3, z(1, 0), out); err != nil {
	panic(err)
}
fmt.Printf("%.4f %.4f %.4f\n", out[0].Re, out[1].Re, out[2].Re)
```

```text
0.6325 0.6325 0.4472
```

- **Method:** It uses alpha^n / sqrt(n!) and scales the vector to length 1 over the `d` levels.

### `SpinZ`

**In plain words:** Builds the spin matrix for the z direction, for spin j = (d-1)/2. Use it as an energy term in a magnetic field.

- **Call:**

```go
func SpinZ[T Float](d int, out []Complex[T]) error
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `int` | none (count) | matrix size (a count, no unit) | a whole number from 1 to 16 |
| `out` | `[]Complex[T]` | none | room for `d*d` complex numbers | finite numbers only |

- **Result:** `out` holds the matrix, row by row. The function returns only an `error`.

- **Errors:** It fails when: `d` is 0 or above 16, or `out` is too short. The error is a `*lindblad.InvalidInputError` (it matches `ErrInvalidInput`) or a `*lindblad.NoValueError` (it matches `ErrNoValue`). Correct the input that the error names.

- **Single precision:** call `lindblad.SpinZ` with `float32` data. The type parameter `T` becomes `float32`.

- **Example:**

```go
type C = lindblad.Complex[float64]
out := make([]C, 4)
if err := lindblad.SpinZ(2, out); err != nil {
	panic(err)
}
fmt.Printf("%.4f\n", out[0].Re)
```

```text
-0.5000
```

- **Method:** It puts the values from -j to +j on the diagonal.

### `SpinRaise`

**In plain words:** Builds the spin matrix that raises the spin value by one step. Use it to build `spin_x` and `spin_y`, or as a drive.

- **Call:**

```go
func SpinRaise[T Float](d int, out []Complex[T]) error
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `int` | none (count) | matrix size (a count, no unit) | a whole number from 1 to 16 |
| `out` | `[]Complex[T]` | none | room for `d*d` complex numbers | finite numbers only |

- **Result:** `out` holds the matrix, row by row. The function returns only an `error`.

- **Errors:** It fails when: `d` is 0 or above 16, or `out` is too short. The error is a `*lindblad.InvalidInputError` (it matches `ErrInvalidInput`) or a `*lindblad.NoValueError` (it matches `ErrNoValue`). Correct the input that the error names.

- **Single precision:** call `lindblad.SpinRaise` with `float32` data. The type parameter `T` becomes `float32`.

- **Example:**

```go
type C = lindblad.Complex[float64]
out := make([]C, 4)
if err := lindblad.SpinRaise(2, out); err != nil {
	panic(err)
}
fmt.Printf("%.4f\n", out[1].Re)
```

```text
0.0000
```

- **Method:** It fills the line below the diagonal with sqrt((k+1)(d-1-k)).

### `SpinLower`

**In plain words:** Builds the spin matrix that lowers the spin value by one step. Use it as a loss channel for a spin.

- **Call:**

```go
func SpinLower[T Float](d int, out []Complex[T]) error
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `int` | none (count) | matrix size (a count, no unit) | a whole number from 1 to 16 |
| `out` | `[]Complex[T]` | none | room for `d*d` complex numbers | finite numbers only |

- **Result:** `out` holds the matrix, row by row. The function returns only an `error`.

- **Errors:** It fails when: `d` is 0 or above 16, or `out` is too short. The error is a `*lindblad.InvalidInputError` (it matches `ErrInvalidInput`) or a `*lindblad.NoValueError` (it matches `ErrNoValue`). Correct the input that the error names.

- **Single precision:** call `lindblad.SpinLower` with `float32` data. The type parameter `T` becomes `float32`.

- **Example:**

```go
type C = lindblad.Complex[float64]
out := make([]C, 4)
if err := lindblad.SpinLower(2, out); err != nil {
	panic(err)
}
fmt.Printf("%.4f\n", out[2].Re)
```

```text
0.0000
```

- **Method:** It is the transpose of `spin_raise`.

### `SpinX`

**In plain words:** Builds the spin matrix for the x direction. Use it as a drive term.

- **Call:**

```go
func SpinX[T Float](d int, out []Complex[T]) error
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `int` | none (count) | matrix size (a count, no unit) | a whole number from 1 to 16 |
| `out` | `[]Complex[T]` | none | room for `d*d` complex numbers | finite numbers only |

- **Result:** `out` holds the matrix, row by row. The function returns only an `error`.

- **Errors:** It fails when: `d` is 0 or above 16, or `out` is too short. The error is a `*lindblad.InvalidInputError` (it matches `ErrInvalidInput`) or a `*lindblad.NoValueError` (it matches `ErrNoValue`). Correct the input that the error names.

- **Single precision:** call `lindblad.SpinX` with `float32` data. The type parameter `T` becomes `float32`.

- **Example:**

```go
type C = lindblad.Complex[float64]
out := make([]C, 4)
if err := lindblad.SpinX(2, out); err != nil {
	panic(err)
}
fmt.Printf("%.4f\n", out[1].Re)
```

```text
0.5000
```

- **Method:** It is half of the sum of `spin_raise` and `spin_lower`.

### `SpinY`

**In plain words:** Builds the spin matrix for the y direction. Use it as a drive term.

- **Call:**

```go
func SpinY[T Float](d int, out []Complex[T]) error
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `int` | none (count) | matrix size (a count, no unit) | a whole number from 1 to 16 |
| `out` | `[]Complex[T]` | none | room for `d*d` complex numbers | finite numbers only |

- **Result:** `out` holds the matrix, row by row. The function returns only an `error`.

- **Errors:** It fails when: `d` is 0 or above 16, or `out` is too short. The error is a `*lindblad.InvalidInputError` (it matches `ErrInvalidInput`) or a `*lindblad.NoValueError` (it matches `ErrNoValue`). Correct the input that the error names.

- **Single precision:** call `lindblad.SpinY` with `float32` data. The type parameter `T` becomes `float32`.

- **Example:**

```go
type C = lindblad.Complex[float64]
out := make([]C, 4)
if err := lindblad.SpinY(2, out); err != nil {
	panic(err)
}
fmt.Printf("%.4f\n", out[1].Im)
```

```text
0.5000
```

- **Method:** It is the difference of `spin_raise` and `spin_lower`, divided by 2i.

### `Expectation`

**In plain words:** Tells you the average value that a measurement gives on a state. Use it to read out a number such as the mean energy.

- **Call:**

```go
func Expectation[T Float](d int, op, rho []Complex[T]) (Complex[T], error)
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `int` | none (count) | matrix size (a count, no unit) | a whole number from 1 to 16 |
| `op` | `[]Complex[T]` | none | the measurement matrix | `d*d` complex numbers |
| `rho` | `[]Complex[T]` | none | the state | `d*d` complex numbers |

- **Result:** One complex number, Tr(op rho). For a Hermitian `op` the imaginary part is near 0. The function also returns an `error`.

- **Errors:** It fails when: `d` is 0 or above 16, or an entry is NaN or infinite. The error is a `*lindblad.InvalidInputError` (it matches `ErrInvalidInput`) or a `*lindblad.NoValueError` (it matches `ErrNoValue`). Correct the input that the error names.

- **Single precision:** call `lindblad.Expectation` with `float32` data. The type parameter `T` becomes `float32`.

- **Example:**

```go
type C = lindblad.Complex[float64]
z := func(re, im float64) C { return C{Re: re, Im: im} }
op := []C{z(1, 0), z(0, 0), z(0, 0), z(-1, 0)}
rho := []C{z(0, 0), z(0, 0), z(0, 0), z(1, 0)}
v, err := lindblad.Expectation(2, op, rho)
if err != nil {
	panic(err)
}
fmt.Printf("%.4f %.4f\n", v.Re, v.Im)
```

```text
-1.0000 0.0000
```

- **Method:** It sums op[i][j] times rho[j][i].

### `TraceOf`

**In plain words:** Tells you the total of the diagonal. Use it to check that a state still has total 1.

- **Call:**

```go
func TraceOf[T Float](d int, a []Complex[T]) (Complex[T], error)
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `int` | none (count) | matrix size (a count, no unit) | a whole number from 1 to 16 |
| `a` | `[]Complex[T]` | none | a matrix | `d*d` complex numbers |

- **Result:** One complex number. The function also returns an `error`.

- **Errors:** It fails when: `d` is 0 or above 16, or an entry is NaN or infinite. The error is a `*lindblad.InvalidInputError` (it matches `ErrInvalidInput`) or a `*lindblad.NoValueError` (it matches `ErrNoValue`). Correct the input that the error names.

- **Single precision:** call `lindblad.TraceOf` with `float32` data. The type parameter `T` becomes `float32`.

- **Example:**

```go
type C = lindblad.Complex[float64]
z := func(re, im float64) C { return C{Re: re, Im: im} }
rho := []C{z(0, 0), z(0, 0), z(0, 0), z(1, 0)}
v, err := lindblad.TraceOf(2, rho)
if err != nil {
	panic(err)
}
fmt.Printf("%.4f %.4f\n", v.Re, v.Im)
```

```text
1.0000 0.0000
```

- **Method:** It sums the diagonal.

### `HermiticityDefect`

**In plain words:** Tells you how far a matrix is from being Hermitian. Use it to find rounding damage in a state.

- **Call:**

```go
func HermiticityDefect[T Float](d int, a []Complex[T]) (T, error)
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `int` | none (count) | matrix size (a count, no unit) | a whole number from 1 to 16 |
| `a` | `[]Complex[T]` | none | a matrix | `d*d` complex numbers |

- **Result:** A real number at least 0; 0 means Hermitian. The function also returns an `error`.

- **Errors:** It fails when: `d` is 0 or above 16, or an entry is NaN or infinite. The error is a `*lindblad.InvalidInputError` (it matches `ErrInvalidInput`) or a `*lindblad.NoValueError` (it matches `ErrNoValue`). Correct the input that the error names.

- **Single precision:** call `lindblad.HermiticityDefect` with `float32` data. The type parameter `T` becomes `float32`.

- **Example:**

```go
type C = lindblad.Complex[float64]
z := func(re, im float64) C { return C{Re: re, Im: im} }
a := []C{z(0, 0), z(1, 0), z(0, 0), z(0, 0)}
v, err := lindblad.HermiticityDefect(2, a)
if err != nil {
	panic(err)
}
fmt.Printf("%.4f\n", v)
```

```text
1.0000
```

- **Method:** It takes the largest size of a[i][j] minus the conjugate of a[j][i].

### `PurityOf`

**In plain words:** Tells you if a state is pure or mixed. 1 means pure; a lower number means more mixed.

- **Call:**

```go
func PurityOf[T Float](d int, rho []Complex[T]) (T, error)
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `int` | none (count) | matrix size (a count, no unit) | a whole number from 1 to 16 |
| `rho` | `[]Complex[T]` | none | the state | `d*d` complex numbers |

- **Result:** A real number, 1/d to 1 for a true state. The function also returns an `error`.

- **Errors:** It fails when: `d` is 0 or above 16, or an entry is NaN or infinite. The error is a `*lindblad.InvalidInputError` (it matches `ErrInvalidInput`) or a `*lindblad.NoValueError` (it matches `ErrNoValue`). Correct the input that the error names.

- **Single precision:** call `lindblad.PurityOf` with `float32` data. The type parameter `T` becomes `float32`.

- **Example:**

```go
type C = lindblad.Complex[float64]
z := func(re, im float64) C { return C{Re: re, Im: im} }
mix := []C{z(0.5, 0), z(0, 0), z(0, 0), z(0.5, 0)}
v, err := lindblad.PurityOf(2, mix)
if err != nil {
	panic(err)
}
fmt.Printf("%.4f\n", v)
```

```text
0.5000
```

- **Method:** It sums rho[i][j] times rho[j][i] and takes the real part.

### `HermitianEigenvalues`

**In plain words:** Gives the basic energy-like numbers of a Hermitian matrix, smallest first. Use it to see the spectrum.

- **Call:**

```go
func HermitianEigenvalues[T Float](d int, a []Complex[T], out []T, work []Complex[T]) error
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `int` | none (count) | matrix size (a count, no unit) | a whole number from 1 to 16 |
| `a` | `[]Complex[T]` | none | a Hermitian matrix | `d*d` complex numbers |
| `out` | `[]T` | none | room for `d` real numbers | finite numbers only |
| `work` | `[]Complex[T]` | none | scratch space of `d*d` complex numbers | finite numbers only |

- **Result:** `out` holds the eigenvalues in rising order. The function returns only an `error`.

- **Errors:** It fails when: `d` is 0 or above 16; `a` is not Hermitian or has a NaN or infinite entry; a slice is too short; the method does not converge. The error is a `*lindblad.InvalidInputError` (it matches `ErrInvalidInput`) or a `*lindblad.NoValueError` (it matches `ErrNoValue`). Correct the input that the error names.

- **Single precision:** call `lindblad.HermitianEigenvalues` with `float32` data. The type parameter `T` becomes `float32`.

- **Example:**

```go
type C = lindblad.Complex[float64]
z := func(re, im float64) C { return C{Re: re, Im: im} }
a := []C{z(2, 0), z(1, 0), z(1, 0), z(2, 0)}
out := make([]float64, 2)
work := make([]C, 64)
if err := lindblad.HermitianEigenvalues(2, a, out, work); err != nil {
	panic(err)
}
fmt.Printf("%.4f %.4f\n", out[0], out[1])
```

```text
1.0000 3.0000
```

- **Method:** It uses the cyclic Jacobi method with at most 64 sweeps.

### `HermitianEigensystem`

**In plain words:** Gives the eigenvalues and the matching eigenvectors of a Hermitian matrix. Use it when you need the directions too.

- **Call:**

```go
func HermitianEigensystem[T Float](d int, a []Complex[T], values []T, vectors, work []Complex[T]) error
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `int` | none (count) | matrix size (a count, no unit) | a whole number from 1 to 16 |
| `a` | `[]Complex[T]` | none | a Hermitian matrix | `d*d` complex numbers |
| `values` | `[]T` | none | room for `d` real numbers | finite numbers only |
| `vectors` | `[]Complex[T]` | none | room for `d*d` complex numbers | finite numbers only |
| `work` | `[]Complex[T]` | none | scratch space of `d*d` complex numbers | finite numbers only |

- **Result:** `values` in rising order; column k of `vectors` belongs to value k. The function returns only an `error`.

- **Errors:** It fails when: The same causes as `hermitian_eigenvalues`, or `vectors` is too short. The error is a `*lindblad.InvalidInputError` (it matches `ErrInvalidInput`) or a `*lindblad.NoValueError` (it matches `ErrNoValue`). Correct the input that the error names.

- **Single precision:** call `lindblad.HermitianEigensystem` with `float32` data. The type parameter `T` becomes `float32`.

- **Example:**

```go
type C = lindblad.Complex[float64]
z := func(re, im float64) C { return C{Re: re, Im: im} }
a := []C{z(2, 0), z(1, 0), z(1, 0), z(2, 0)}
values := make([]float64, 2)
vectors := make([]C, 4)
work := make([]C, 64)
if err := lindblad.HermitianEigensystem(2, a, values, vectors, work); err != nil {
	panic(err)
}
fmt.Printf("%.4f %.4f %.4f %.4f\n", values[0], values[1], vectors[0].Re, vectors[1].Re)
```

```text
1.0000 3.0000 0.7071 0.7071
```

- **Method:** It uses the cyclic Jacobi method and keeps the rotations.

### `VonNeumannEntropy`

**In plain words:** Tells you how mixed a state is, in one number. 0 means pure; larger means more mixed.

- **Call:**

```go
func VonNeumannEntropy[T Float](d int, rho, work []Complex[T]) (T, error)
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `int` | none (count) | matrix size (a count, no unit) | a whole number from 1 to 16 |
| `rho` | `[]Complex[T]` | none | the state | Hermitian, `d*d` complex numbers |
| `work` | `[]Complex[T]` | none | scratch space of `d*d + d` complex numbers | finite numbers only |

- **Result:** A real number from 0 to ln(d), in natural units. The function also returns an `error`.

- **Errors:** It fails when: `d` is 0 or above 16; `rho` is not Hermitian or has a NaN or infinite entry; `work` is too short; the method does not converge. The error is a `*lindblad.InvalidInputError` (it matches `ErrInvalidInput`) or a `*lindblad.NoValueError` (it matches `ErrNoValue`). Correct the input that the error names.

- **Single precision:** call `lindblad.VonNeumannEntropy` with `float32` data. The type parameter `T` becomes `float32`.

- **Example:**

```go
type C = lindblad.Complex[float64]
z := func(re, im float64) C { return C{Re: re, Im: im} }
mix := []C{z(0.5, 0), z(0, 0), z(0, 0), z(0.5, 0)}
work := make([]C, 64)
v, err := lindblad.VonNeumannEntropy(2, mix, work)
if err != nil {
	panic(err)
}
fmt.Printf("%.4f\n", v)
```

```text
0.6931
```

- **Method:** It finds the eigenvalues and sums minus lambda times ln(lambda).

### `TraceDistance`

**In plain words:** Tells you how well you can tell two states apart. 0 means equal; 1 means fully different.

- **Call:**

```go
func TraceDistance[T Float](d int, rho, sigma, work []Complex[T]) (T, error)
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `int` | none (count) | matrix size (a count, no unit) | a whole number from 1 to 16 |
| `rho` | `[]Complex[T]` | none |  | `sigma`: two Hermitian states, `d*d` complex numbers each |
| `work` | `[]Complex[T]` | none | scratch space of `d*d + d` complex numbers | finite numbers only |

- **Result:** A real number from 0 to 1 for true states. The function also returns an `error`.

- **Errors:** It fails when: `d` is 0 or above 16; an input is not Hermitian or has a NaN or infinite entry; `work` is too short; the method does not converge. The error is a `*lindblad.InvalidInputError` (it matches `ErrInvalidInput`) or a `*lindblad.NoValueError` (it matches `ErrNoValue`). Correct the input that the error names.

- **Single precision:** call `lindblad.TraceDistance` with `float32` data. The type parameter `T` becomes `float32`.

- **Example:**

```go
type C = lindblad.Complex[float64]
z := func(re, im float64) C { return C{Re: re, Im: im} }
rho := []C{z(0, 0), z(0, 0), z(0, 0), z(1, 0)}
sigma := []C{z(1, 0), z(0, 0), z(0, 0), z(0, 0)}
work := make([]C, 64)
v, err := lindblad.TraceDistance(2, rho, sigma, work)
if err != nil {
	panic(err)
}
fmt.Printf("%.4f\n", v)
```

```text
1.0000
```

- **Method:** It takes half of the sum of the sizes of the eigenvalues of rho minus sigma.

### `StateFidelity`

**In plain words:** Tells you how close two states are. 1 means equal; 0 means fully different.

- **Call:**

```go
func StateFidelity[T Float](d int, rho, sigma, work []Complex[T]) (T, error)
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `int` | none (count) | matrix size (a count, no unit) | a whole number from 1 to 16 |
| `rho` | `[]Complex[T]` | none |  | `sigma`: two Hermitian states, `d*d` complex numbers each |
| `work` | `[]Complex[T]` | none | scratch space of `4*d*d` complex numbers | finite numbers only |

- **Result:** A real number from 0 to 1 for true states (the squared Uhlmann fidelity). The function also returns an `error`.

- **Errors:** It fails when: `d` is 0 or above 16; an input is not Hermitian or has a NaN or infinite entry; `work` is too short; the method does not converge. The error is a `*lindblad.InvalidInputError` (it matches `ErrInvalidInput`) or a `*lindblad.NoValueError` (it matches `ErrNoValue`). Correct the input that the error names.

- **Single precision:** call `lindblad.StateFidelity` with `float32` data. The type parameter `T` becomes `float32`.

- **Example:**

```go
type C = lindblad.Complex[float64]
z := func(re, im float64) C { return C{Re: re, Im: im} }
rho := []C{z(0, 0), z(0, 0), z(0, 0), z(1, 0)}
mix := []C{z(0.5, 0), z(0, 0), z(0, 0), z(0.5, 0)}
work := make([]C, 64)
v, err := lindblad.StateFidelity(2, rho, mix, work)
if err != nil {
	panic(err)
}
fmt.Printf("%.4f\n", v)
```

```text
0.5000
```

- **Method:** It computes the square of the sum of the square roots of the eigenvalues of sqrt(rho) sigma sqrt(rho).

### `ComplexExpm`

**In plain words:** Computes e to the power of a matrix times a number. Use it for exact evolution or for your own linear systems.

- **Call:**

```go
func ComplexExpm[T Float](n int, a []Complex[T], t T, out, work []Complex[T]) error
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | none (count) | matrix size | a whole number from 1 to 256 |
| `a` | `[]Complex[T]` | none | a matrix | `n*n` complex numbers, all finite |
| `t` | `T` | time | a real number | finite, any sign |
| `out` | `[]Complex[T]` | none | room for `n*n` complex numbers | finite numbers only |
| `work` | `[]Complex[T]` | none | scratch space (at least the size the function needs; a shorter slice gives an error) | finite numbers only |

- **Result:** `out` holds exp(t a). The function returns only an `error`.

- **Errors:** It fails when: `n` is 0 or above 256; `a` or `t` is not finite; a slice is too short; the size of t a or of the result overflows. The error is a `*lindblad.InvalidInputError` (it matches `ErrInvalidInput`) or a `*lindblad.NoValueError` (it matches `ErrNoValue`). Correct the input that the error names.

- **Single precision:** call `lindblad.ComplexExpm` with `float32` data. The type parameter `T` becomes `float32`.

- **Example:**

```go
type C = lindblad.Complex[float64]
z := func(re, im float64) C { return C{Re: re, Im: im} }
a := []C{z(0, 0), z(1, 0), z(0, 0), z(0, 0)}
out := make([]C, 4)
work := make([]C, 256)
if err := lindblad.ComplexExpm(2, a, 1.0, out, work); err != nil {
	panic(err)
}
fmt.Printf("%.4f %.4f %.4f\n", out[0].Re, out[1].Re, out[3].Re)
```

```text
1.0000 1.0000 1.0000
```

- **Method:** It scales the matrix down, sums a Taylor polynomial and squares the result back.

### `Propagator`

**In plain words:** Builds the matrix that moves any state forward by a time t. Use it when you move many states by the same time.

- **Call:**

```go
func Propagator[T Float](model *Model[T], t T, out, work []Complex[T]) error
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `*Model[T]` | none | the model | finite numbers only |
| `t` | `T` | time | time | finite, any sign |
| `out` | `[]Complex[T]` | none | room for `d^2 * d^2` complex numbers | finite numbers only |
| `work` | `[]Complex[T]` | none | scratch space | finite numbers only |

- **Result:** The matrix exp(S t) of the Liouvillian S. The function returns only an `error`.

- **Errors:** It fails when: `t` is not finite; a slice is too short; the result overflows. The error is a `*lindblad.InvalidInputError` (it matches `ErrInvalidInput`) or a `*lindblad.NoValueError` (it matches `ErrNoValue`). Correct the input that the error names.

- **Single precision:** call `lindblad.Propagator` with `float32` data. The type parameter `T` becomes `float32`.

- **Example:**

```go
type C = lindblad.Complex[float64]
z := func(re, im float64) C { return C{Re: re, Im: im} }
m, err := lindblad.NewModel(2, make([]C, 4), []C{z(0, 0), z(1, 0), z(0, 0), z(0, 0)}, []float64{1})
if err != nil {
	panic(err)
}
out := make([]C, 16)
work := make([]C, 256)
if err := lindblad.Propagator(&m, 1.0, out, work); err != nil {
	panic(err)
}
fmt.Printf("%.4f %.4f\n", out[0].Re, out[15].Re)
```

```text
1.0000 0.3679
```

- **Method:** It takes the matrix exponential of the Liouvillian times t.

### `EvolveExact`

**In plain words:** Gives the state after a time t, with no step error. Use it for small systems when you want the best answer.

- **Call:**

```go
func EvolveExact[T Float](model *Model[T], rho0 []Complex[T], t T, out, work []Complex[T]) error
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `*Model[T]` | none | the model | finite numbers only |
| `rho0` | `[]Complex[T]` | none | the start state | `d*d` complex numbers, all finite |
| `t` | `T` | time | time | finite, any sign |
| `out` | `[]Complex[T]` | none | room for `d*d` complex numbers | finite numbers only |
| `work` | `[]Complex[T]` | none | scratch space | finite numbers only |

- **Result:** `out` holds the state at time t. The function returns only an `error`.

- **Errors:** It fails when: `rho0` or `t` is not finite; a slice is too short; the result overflows. The error is a `*lindblad.InvalidInputError` (it matches `ErrInvalidInput`) or a `*lindblad.NoValueError` (it matches `ErrNoValue`). Correct the input that the error names.

- **Single precision:** call `lindblad.EvolveExact` with `float32` data. The type parameter `T` becomes `float32`.

- **Example:**

```go
type C = lindblad.Complex[float64]
z := func(re, im float64) C { return C{Re: re, Im: im} }
m, err := lindblad.NewModel(2, make([]C, 4), []C{z(0, 0), z(1, 0), z(0, 0), z(0, 0)}, []float64{1})
if err != nil {
	panic(err)
}
rho := []C{z(0, 0), z(0, 0), z(0, 0), z(1, 0)}
out := make([]C, 4)
work := make([]C, 256)
if err := lindblad.EvolveExact(&m, rho, 1.0, out, work); err != nil {
	panic(err)
}
fmt.Printf("%.4f %.4f\n", out[0].Re, out[3].Re)
```

```text
0.6321 0.3679
```

- **Method:** It applies the propagator to the start state.

### `EvolveRk4`

**In plain words:** Gives the state after a time t, by a fixed number of equal steps. Use it when you want a fast, simple answer and know the step size is small enough.

- **Call:**

```go
func EvolveRk4[T Float](model *Model[T], rho0 []Complex[T], t T, steps int, out, work []Complex[T]) error
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `*Model[T]` | none | the model | finite numbers only |
| `rho0` | `[]Complex[T]` | none | the start state | `d*d` complex numbers |
| `t` | `T` | time | time | finite |
| `steps` | `int` | none (count) | number of steps | a whole number from 1 to 1048576 |
| `out` | `[]Complex[T]` | none | room for `d*d` complex numbers | finite numbers only |
| `work` | `[]Complex[T]` | none | scratch space of `5*d*d` complex numbers | finite numbers only |

- **Result:** `out` holds the state at time t. The function returns only an `error`.

- **Errors:** It fails when: `rho0` or `t` is not finite; `steps` is 0 or above 1048576; a slice is too short. The error is a `*lindblad.InvalidInputError` (it matches `ErrInvalidInput`) or a `*lindblad.NoValueError` (it matches `ErrNoValue`). Correct the input that the error names.

- **Single precision:** call `lindblad.EvolveRk4` with `float32` data. The type parameter `T` becomes `float32`.

- **Example:**

```go
type C = lindblad.Complex[float64]
z := func(re, im float64) C { return C{Re: re, Im: im} }
m, err := lindblad.NewModel(2, make([]C, 4), []C{z(0, 0), z(1, 0), z(0, 0), z(0, 0)}, []float64{1})
if err != nil {
	panic(err)
}
rho := []C{z(0, 0), z(0, 0), z(0, 0), z(1, 0)}
out := make([]C, 4)
work := make([]C, 256)
if err := lindblad.EvolveRk4(&m, rho, 1.0, 100, out, work); err != nil {
	panic(err)
}
fmt.Printf("%.4f %.4f\n", out[0].Re, out[3].Re)
```

```text
0.6321 0.3679
```

- **Method:** It uses the classical fourth-order Runge-Kutta method.

### `EvolveRk4Driven`

**In plain words:** Does the same as `evolve_rk4`, but the energy changes with a cosine drive. Use it for a system under a periodic field.

- **Call:**

```go
func EvolveRk4Driven[T Float](model *Model[T], h1 []Complex[T], omega T, rho0 []Complex[T], t T, steps int, out, work []Complex[T]) error
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `*Model[T]` | none | the model | finite numbers only |
| `h1` | `[]Complex[T]` | radians per time | the drive matrix | Hermitian, `d*d` complex numbers, same unit as `h` |
| `omega` | `T` | radians per time | drive angular frequency | rad per unit time, finite, any sign |
| `rho0` | `[]Complex[T]` | none | the start state | `d*d` complex numbers |
| `t` | `T` | time | time | finite |
| `steps` | `int` | none (count) | whole number from 1 to 1048576 | finite numbers only |
| `out` | `[]Complex[T]` | none | room for `d*d` complex numbers | finite numbers only |
| `work` | `[]Complex[T]` | none | scratch space of `5*d*d` complex numbers | finite numbers only |

- **Result:** `out` holds the state at time t. The function returns only an `error`.

- **Errors:** It fails when: `h1` is not Hermitian; `omega`, `rho0` or `t` is not finite; `steps` is out of range; a slice is too short. The error is a `*lindblad.InvalidInputError` (it matches `ErrInvalidInput`) or a `*lindblad.NoValueError` (it matches `ErrNoValue`). Correct the input that the error names.

- **Single precision:** call `lindblad.EvolveRk4Driven` with `float32` data. The type parameter `T` becomes `float32`.

- **Example:**

```go
type C = lindblad.Complex[float64]
z := func(re, im float64) C { return C{Re: re, Im: im} }
m, err := lindblad.NewModel(2, make([]C, 4), []C{z(0, 0), z(1, 0), z(0, 0), z(0, 0)}, []float64{1})
if err != nil {
	panic(err)
}
h1 := []C{z(0, 0), z(1, 0), z(1, 0), z(0, 0)}
rho := []C{z(0, 0), z(0, 0), z(0, 0), z(1, 0)}
out := make([]C, 4)
work := make([]C, 256)
if err := lindblad.EvolveRk4Driven(&m, h1, 2.0, rho, 1.0, 200, out, work); err != nil {
	panic(err)
}
fmt.Printf("%.4f %.4f\n", out[0].Re, out[3].Re)
```

```text
0.6935 0.3065
```

- **Method:** It uses the fourth-order Runge-Kutta method with the energy H + cos(omega s) H1.

### `EvolveAdaptive`

**In plain words:** Gives the state after a time t, and picks the step size for you to meet an error limit. Use it when you do not know a good step size.

- **Call:**

```go
func EvolveAdaptive[T Float](model *Model[T], rho0 []Complex[T], t, tol T, out, work []Complex[T]) (int, error)
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `*Model[T]` | none | the model | finite numbers only |
| `rho0` | `[]Complex[T]` | none | the start state | `d*d` complex numbers |
| `t` | `T` | time | time | finite, at least 0 |
| `tol` | `T` | none (error size) | the error limit | relative, finite, from 64 times the machine precision to 1/16 |
| `out` | `[]Complex[T]` | none | room for `d*d` complex numbers | finite numbers only |
| `work` | `[]Complex[T]` | none | scratch space | finite numbers only |

- **Result:** `out` holds the state at time t. The function returns the number of accepted steps. The function also returns an `error`.

- **Errors:** It fails when: `t` is negative; `tol` is out of range; `rho0` is not finite; a slice is too short; the method needs more than 100000 attempts. The error is a `*lindblad.InvalidInputError` (it matches `ErrInvalidInput`) or a `*lindblad.NoValueError` (it matches `ErrNoValue`). Correct the input that the error names.

- **Single precision:** call `lindblad.EvolveAdaptive` with `float32` data. The type parameter `T` becomes `float32`.

- **Example:**

```go
type C = lindblad.Complex[float64]
z := func(re, im float64) C { return C{Re: re, Im: im} }
m, err := lindblad.NewModel(2, make([]C, 4), []C{z(0, 0), z(1, 0), z(0, 0), z(0, 0)}, []float64{1})
if err != nil {
	panic(err)
}
rho := []C{z(0, 0), z(0, 0), z(0, 0), z(1, 0)}
out := make([]C, 4)
work := make([]C, 256)
steps, err := lindblad.EvolveAdaptive(&m, rho, 1.0, 1e-9, out, work)
if err != nil {
	panic(err)
}
fmt.Printf("%.4f %d\n", out[3].Re, steps)
```

```text
0.3679 17
```

- **Method:** It uses the Dormand-Prince 5(4) pair and changes the step size from the error estimate.

### `SteadyState`

**In plain words:** Tells you the state that the system reaches after a long time. Use it to see the end point without a time loop.

- **Call:**

```go
func SteadyState[T Float](model *Model[T], out, work []Complex[T]) error
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `*Model[T]` | none | the model | finite numbers only |
| `out` | `[]Complex[T]` | none | room for `d*d` complex numbers | finite numbers only |
| `work` | `[]Complex[T]` | none | scratch space | finite numbers only |

- **Result:** `out` holds the steady state, with trace 1. The function returns only an `error`.

- **Errors:** It fails when: A slice is too short, or the steady state is not unique (for example a model with no loss). The error is a `*lindblad.InvalidInputError` (it matches `ErrInvalidInput`) or a `*lindblad.NoValueError` (it matches `ErrNoValue`). Correct the input that the error names.

- **Single precision:** call `lindblad.SteadyState` with `float32` data. The type parameter `T` becomes `float32`.

- **Example:**

```go
type C = lindblad.Complex[float64]
z := func(re, im float64) C { return C{Re: re, Im: im} }
m, err := lindblad.NewModel(2, make([]C, 4), []C{z(0, 0), z(1, 0), z(0, 0), z(0, 0)}, []float64{1})
if err != nil {
	panic(err)
}
out := make([]C, 4)
work := make([]C, 256)
if err := lindblad.SteadyState(&m, out, work); err != nil {
	panic(err)
}
fmt.Printf("%.4f %.4f\n", out[0].Re, out[3].Re)
```

```text
1.0000 -0.0000
```

- **Method:** It solves the Liouvillian equation with the trace row by Gaussian elimination.

### `TwoTimeCorrelation`

**In plain words:** Tells you how a measurement now relates to a measurement after a delay. Use it for spectra and decay times.

- **Call:**

```go
func TwoTimeCorrelation[T Float](model *Model[T], a, b, rho []Complex[T], tau T, work []Complex[T]) (Complex[T], error)
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `*Model[T]` | none | the model | finite numbers only |
| `a` | `[]Complex[T]` | none |  | `b`: two measurement matrices, `d*d` complex numbers each |
| `rho` | `[]Complex[T]` | none | the state | `d*d` complex numbers |
| `tau` | `T` | time | the delay | finite, at least 0 |
| `work` | `[]Complex[T]` | none | scratch space of `4*d^4 + 2*d^2` complex numbers | finite numbers only |

- **Result:** One complex number, C(tau). The function also returns an `error`.

- **Errors:** It fails when: An input is not finite; `tau` is negative; `work` is too short; the exponential overflows. The error is a `*lindblad.InvalidInputError` (it matches `ErrInvalidInput`) or a `*lindblad.NoValueError` (it matches `ErrNoValue`). Correct the input that the error names.

- **Single precision:** call `lindblad.TwoTimeCorrelation` with `float32` data. The type parameter `T` becomes `float32`.

- **Example:**

```go
type C = lindblad.Complex[float64]
z := func(re, im float64) C { return C{Re: re, Im: im} }
m, err := lindblad.NewModel(2, make([]C, 4), []C{z(0, 0), z(1, 0), z(0, 0), z(0, 0)}, []float64{1})
if err != nil {
	panic(err)
}
a := []C{z(0, 0), z(1, 0), z(0, 0), z(0, 0)}
b := []C{z(0, 0), z(0, 0), z(1, 0), z(0, 0)}
rho := []C{z(0, 0), z(0, 0), z(0, 0), z(1, 0)}
work := make([]C, 256)
v, err := lindblad.TwoTimeCorrelation(&m, b, a, rho, 0.5, work)
if err != nil {
	panic(err)
}
fmt.Printf("%.4f %.4f\n", v.Re, v.Im)
```

```text
0.7788 0.0000
```

- **Method:** It uses the quantum regression rule with the propagator.

### `CorrelationSeries`

**In plain words:** Does the same for many equally spaced delays. Use it to draw a whole curve.

- **Call:**

```go
func CorrelationSeries[T Float](model *Model[T], a, b, rho []Complex[T], dtau T, out, work []Complex[T]) error
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `*Model[T]` | none | the model | finite numbers only |
| `a` | `[]Complex[T]` | none |  | `b`: two measurement matrices, `d*d` complex numbers each |
| `rho` | `[]Complex[T]` | none | the state | `d*d` complex numbers |
| `dtau` | `T` | time | the gap between delays | finite, at least 0 |
| `out` | `[]Complex[T]` | none | room for one complex number for each delay | it must hold at least 1 |
| `work` | `[]Complex[T]` | none | scratch space of `4*d^4 + 2*d^2` complex numbers | finite numbers only |

- **Result:** `out[m]` holds C(m times dtau). The function returns only an `error`.

- **Errors:** It fails when: An input is not finite; `dtau` is negative; `out` is empty; `work` is too short; the exponential overflows. The error is a `*lindblad.InvalidInputError` (it matches `ErrInvalidInput`) or a `*lindblad.NoValueError` (it matches `ErrNoValue`). Correct the input that the error names.

- **Single precision:** call `lindblad.CorrelationSeries` with `float32` data. The type parameter `T` becomes `float32`.

- **Example:**

```go
type C = lindblad.Complex[float64]
z := func(re, im float64) C { return C{Re: re, Im: im} }
m, err := lindblad.NewModel(2, make([]C, 4), []C{z(0, 0), z(1, 0), z(0, 0), z(0, 0)}, []float64{1})
if err != nil {
	panic(err)
}
a := []C{z(0, 0), z(1, 0), z(0, 0), z(0, 0)}
b := []C{z(0, 0), z(0, 0), z(1, 0), z(0, 0)}
rho := []C{z(0, 0), z(0, 0), z(0, 0), z(1, 0)}
out := make([]C, 3)
work := make([]C, 256)
if err := lindblad.CorrelationSeries(&m, b, a, rho, 0.5, out, work); err != nil {
	panic(err)
}
fmt.Printf("%.4f %.4f %.4f\n", out[0].Re, out[1].Re, out[2].Re)
```

```text
1.0000 0.7788 0.6065
```

- **Method:** It computes the propagator for `dtau` once and applies it again for each next delay.

### `QubitRelaxation`

**In plain words:** Tells you how a free qubit decays and loses its phase over time.

- **Call:**

```go
func QubitRelaxation[T Float](gamma1, gammaPhi, omega T, rho0 []Complex[T], t T, out []Complex[T]) error
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gamma1` | `T` | 1 per time | decay rate | 1 per unit time, at least 0 |
| `gamma_phi` | `T` | 1 per time | dephasing rate | 1 per unit time, at least 0 |
| `omega` | `T` | radians per time | qubit angular frequency | rad per unit time, finite |
| `rho0` | `[]Complex[T]` | none | the start state | 4 complex numbers, Hermitian |
| `t` | `T` | time | time | finite, at least 0 |
| `out` | `[]Complex[T]` | none | room for 4 complex numbers | finite numbers only |

- **Result:** `out` holds the state at time t. The function returns only an `error`.

- **Errors:** It fails when: A rate is negative, `omega` or `t` is not finite or negative, `rho0` is not Hermitian, or `out` is too short. The error is a `*lindblad.InvalidInputError` (it matches `ErrInvalidInput`) or a `*lindblad.NoValueError` (it matches `ErrNoValue`). Correct the input that the error names.

- **Single precision:** call `lindblad.QubitRelaxation` with `float32` data. The type parameter `T` becomes `float32`.

- **Example:**

```go
type C = lindblad.Complex[float64]
z := func(re, im float64) C { return C{Re: re, Im: im} }
rho := []C{z(0, 0), z(0, 0), z(0, 0), z(1, 0)}
out := make([]C, 4)
if err := lindblad.QubitRelaxation(1.0, 0.5, 2.0, rho, 1.0, out); err != nil {
	panic(err)
}
fmt.Printf("%.4f %.4f\n", out[0].Re, out[3].Re)
```

```text
0.6321 0.3679
```

- **Method:** It uses the closed formulas with exp(-gamma1 t) and exp(-gamma2 t).

### `QubitThermalRelaxation`

**In plain words:** Tells you how a qubit in a warm bath moves to heat balance.

- **Call:**

```go
func QubitThermalRelaxation[T Float](gamma1, nbar, gammaPhi, omega T, rho0 []Complex[T], t T, out []Complex[T]) error
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gamma1` | `T` | 1 per time | decay rate | 1 per unit time, at least 0 |
| `nbar` | `T` | none (mean count) | mean number of bath quanta | at least 0 |
| `gamma_phi` | `T` | 1 per time | dephasing rate | at least 0 |
| `omega` | `T` | radians per time | angular frequency | finite |
| `rho0` | `[]Complex[T]` | none | the start state | 4 complex numbers, Hermitian |
| `t` | `T` | time | time | finite, at least 0 |
| `out` | `[]Complex[T]` | none | room for 4 complex numbers | finite numbers only |

- **Result:** `out` holds the state at time t. The function returns only an `error`.

- **Errors:** It fails when: A rate or `nbar` is negative; `omega` or `t` is not finite; `rho0` is not Hermitian; `out` is too short; a result is not finite. The error is a `*lindblad.InvalidInputError` (it matches `ErrInvalidInput`) or a `*lindblad.NoValueError` (it matches `ErrNoValue`). Correct the input that the error names.

- **Single precision:** call `lindblad.QubitThermalRelaxation` with `float32` data. The type parameter `T` becomes `float32`.

- **Example:**

```go
type C = lindblad.Complex[float64]
z := func(re, im float64) C { return C{Re: re, Im: im} }
rho := []C{z(0, 0), z(0, 0), z(0, 0), z(1, 0)}
out := make([]C, 4)
if err := lindblad.QubitThermalRelaxation(1.0, 0.5, 0.2, 2.0, rho, 1.0, out); err != nil {
	panic(err)
}
fmt.Printf("%.4f %.4f\n", out[0].Re, out[3].Re)
```

```text
0.6485 0.3515
```

- **Method:** It uses the closed formulas with the total rate gamma1 (2 nbar + 1).

### `DrivenQubitSteadyState`

**In plain words:** Tells you the state that a qubit reaches under a steady drive with loss.

- **Call:**

```go
func DrivenQubitSteadyState[T Float](omegaRabi, detuning, gamma1, gammaPhi T, out []Complex[T]) error
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `omega_rabi` | `T` | radians per time | drive strength | rad per unit time, finite |
| `detuning` | `T` | radians per time | drive minus qubit frequency | rad per unit time, finite |
| `gamma1` | `T` | 1 per time | decay rate | above 0 |
| `gamma_phi` | `T` | 1 per time | dephasing rate | at least 0 |
| `out` | `[]Complex[T]` | none | room for 4 complex numbers | finite numbers only |

- **Result:** `out` holds the steady state. The function returns only an `error`.

- **Errors:** It fails when: `gamma1` is 0 or negative; `gamma_phi` is negative; an input is not finite; `out` is too short. The error is a `*lindblad.InvalidInputError` (it matches `ErrInvalidInput`) or a `*lindblad.NoValueError` (it matches `ErrNoValue`). Correct the input that the error names.

- **Single precision:** call `lindblad.DrivenQubitSteadyState` with `float32` data. The type parameter `T` becomes `float32`.

- **Example:**

```go
type C = lindblad.Complex[float64]
out := make([]C, 4)
if err := lindblad.DrivenQubitSteadyState(1.0, 0.0, 1.0, 0.0, out); err != nil {
	panic(err)
}
fmt.Printf("%.4f %.4f\n", out[0].Re, out[3].Re)
```

```text
0.6667 0.3333
```

- **Method:** It uses the closed solution of the optical Bloch equations.

### `BlochVector`

**In plain words:** Turns a qubit state into three coordinates on a ball. Use it to draw the state.

- **Call:**

```go
func BlochVector[T Float](rho []Complex[T], out []T) error
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rho` | `[]Complex[T]` | none | the state | 4 complex numbers, Hermitian |
| `out` | `[]T` | none | room for 3 real numbers | finite numbers only |

- **Result:** `out` holds x, y and z. The function returns only an `error`.

- **Errors:** It fails when: `rho` is not Hermitian or not finite, or `out` is too short. The error is a `*lindblad.InvalidInputError` (it matches `ErrInvalidInput`) or a `*lindblad.NoValueError` (it matches `ErrNoValue`). Correct the input that the error names.

- **Single precision:** call `lindblad.BlochVector` with `float32` data. The type parameter `T` becomes `float32`.

- **Example:**

```go
type C = lindblad.Complex[float64]
z := func(re, im float64) C { return C{Re: re, Im: im} }
rho := []C{z(0, 0), z(0, 0), z(0, 0), z(1, 0)}
out := make([]float64, 3)
if err := lindblad.BlochVector(rho, out); err != nil {
	panic(err)
}
fmt.Printf("%.4f %.4f %.4f\n", out[0], out[1], out[2])
```

```text
0.0000 0.0000 1.0000
```

- **Method:** It takes x = 2 Re r10, y = 2 Im r10 and z = r11 - r00.

### `BlochState`

**In plain words:** Turns three ball coordinates into a qubit state. It is the reverse of `bloch_vector`.

- **Call:**

```go
func BlochState[T Float](x, y, z T, out []Complex[T]) error
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | none |  | `y`, `z`: the coordinates, finite |
| `out` | `[]Complex[T]` | none | room for 4 complex numbers | finite numbers only |

- **Result:** `out` holds the state. The function returns only an `error`.

- **Errors:** It fails when: A coordinate is not finite, or `out` is too short. The error is a `*lindblad.InvalidInputError` (it matches `ErrInvalidInput`) or a `*lindblad.NoValueError` (it matches `ErrNoValue`). Correct the input that the error names.

- **Single precision:** call `lindblad.BlochState` with `float32` data. The type parameter `T` becomes `float32`.

- **Example:**

```go
type C = lindblad.Complex[float64]
out := make([]C, 4)
if err := lindblad.BlochState(0.0, 0.0, 1.0, out); err != nil {
	panic(err)
}
fmt.Printf("%.4f %.4f\n", out[0].Re, out[3].Re)
```

```text
0.0000 1.0000
```

- **Method:** It puts (1-z)/2 and (1+z)/2 on the diagonal and (x + i y)/2 below it.

### `NormalizeKet`

**In plain words:** Scales a state vector so its length is 1.

- **Call:**

```go
func NormalizeKet[T Float](d int, psi, out []Complex[T]) (T, error)
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `int` | none (count) | matrix size (a count, no unit) | a whole number from 1 to 16 |
| `psi` | `[]Complex[T]` | none | a vector | `d` complex numbers, finite |
| `out` | `[]Complex[T]` | none | room for `d` complex numbers | finite numbers only |

- **Result:** `out` holds the scaled vector. The function returns the old length. The function also returns an `error`.

- **Errors:** It fails when: `d` is out of range; `psi` is not finite; `out` is too short; `psi` is the zero vector. The error is a `*lindblad.InvalidInputError` (it matches `ErrInvalidInput`) or a `*lindblad.NoValueError` (it matches `ErrNoValue`). Correct the input that the error names.

- **Single precision:** call `lindblad.NormalizeKet` with `float32` data. The type parameter `T` becomes `float32`.

- **Example:**

```go
type C = lindblad.Complex[float64]
z := func(re, im float64) C { return C{Re: re, Im: im} }
psi := []C{z(3, 0), z(0, 4)}
out := make([]C, 2)
norm, err := lindblad.NormalizeKet(2, psi, out)
if err != nil {
	panic(err)
}
fmt.Printf("%.4f %.4f %.4f\n", norm, out[0].Re, out[1].Im)
```

```text
5.0000 0.6000 0.8000
```

- **Method:** It divides the vector by its length.

### `JumpProbabilities`

**In plain words:** Tells you how likely each loss channel is to fire now.

- **Call:**

```go
func JumpProbabilities[T Float](model *Model[T], psi []Complex[T], out []T) (T, error)
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `*Model[T]` | none | the model | finite numbers only |
| `psi` | `[]Complex[T]` | none | a state vector | `d` complex numbers |
| `out` | `[]T` | none | room for one real number for each jump matrix | finite numbers only |

- **Result:** `out[k]` is the rate of channel k, in 1 per unit time. The function returns the total. The function also returns an `error`.

- **Errors:** It fails when: `psi` is not finite, or `out` is too short. The error is a `*lindblad.InvalidInputError` (it matches `ErrInvalidInput`) or a `*lindblad.NoValueError` (it matches `ErrNoValue`). Correct the input that the error names.

- **Single precision:** call `lindblad.JumpProbabilities` with `float32` data. The type parameter `T` becomes `float32`.

- **Example:**

```go
type C = lindblad.Complex[float64]
z := func(re, im float64) C { return C{Re: re, Im: im} }
m, err := lindblad.NewModel(2, make([]C, 4), []C{z(0, 0), z(1, 0), z(0, 0), z(0, 0)}, []float64{1})
if err != nil {
	panic(err)
}
psi := []C{z(0, 0), z(1, 0)}
out := make([]float64, 1)
total, err := lindblad.JumpProbabilities(&m, psi, out)
if err != nil {
	panic(err)
}
fmt.Printf("%.4f %.4f\n", total, out[0])
```

```text
1.0000 1.0000
```

- **Method:** It takes rate k times the squared length of jump matrix k applied to `psi`.

### `ApplyJump`

**In plain words:** Gives the state right after one loss channel fired.

- **Call:**

```go
func ApplyJump[T Float](model *Model[T], which int, psi, out []Complex[T]) error
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `*Model[T]` | none | the model | finite numbers only |
| `which` | `int` | none (index from 0) | the channel number | below `jump_count` |
| `psi` | `[]Complex[T]` | none | a state vector | `d` complex numbers |
| `out` | `[]Complex[T]` | none | room for `d` complex numbers | finite numbers only |

- **Result:** `out` holds the new vector with length 1. The function returns only an `error`.

- **Errors:** It fails when: `which` is too large; `psi` is not finite; `out` is too short; the channel gives the zero vector. The error is a `*lindblad.InvalidInputError` (it matches `ErrInvalidInput`) or a `*lindblad.NoValueError` (it matches `ErrNoValue`). Correct the input that the error names.

- **Single precision:** call `lindblad.ApplyJump` with `float32` data. The type parameter `T` becomes `float32`.

- **Example:**

```go
type C = lindblad.Complex[float64]
z := func(re, im float64) C { return C{Re: re, Im: im} }
m, err := lindblad.NewModel(2, make([]C, 4), []C{z(0, 0), z(1, 0), z(0, 0), z(0, 0)}, []float64{1})
if err != nil {
	panic(err)
}
psi := []C{z(0, 0), z(1, 0)}
out := make([]C, 2)
if err := lindblad.ApplyJump(&m, 0, psi, out); err != nil {
	panic(err)
}
fmt.Printf("%.4f %.4f\n", out[0].Re, out[1].Re)
```

```text
1.0000 0.0000
```

- **Method:** It applies the jump matrix and scales the result to length 1.

### `NoJumpEvolve`

**In plain words:** Tells you how a state evolves while no jump happens, and how likely that is.

- **Call:**

```go
func NoJumpEvolve[T Float](model *Model[T], psi []Complex[T], t T, out, work []Complex[T]) (T, error)
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `*Model[T]` | none | the model | finite numbers only |
| `psi` | `[]Complex[T]` | none | a state vector | `d` complex numbers |
| `t` | `T` | time | time | finite, at least 0 |
| `out` | `[]Complex[T]` | none | room for `d` complex numbers | finite numbers only |
| `work` | `[]Complex[T]` | none | scratch space | finite numbers only |

- **Result:** `out` holds the vector, not scaled. The function returns its squared length: the chance of no jump up to time t. The function also returns an `error`.

- **Errors:** It fails when: `psi` or `t` is not finite; `t` is negative; a slice is too short. The error is a `*lindblad.InvalidInputError` (it matches `ErrInvalidInput`) or a `*lindblad.NoValueError` (it matches `ErrNoValue`). Correct the input that the error names.

- **Single precision:** call `lindblad.NoJumpEvolve` with `float32` data. The type parameter `T` becomes `float32`.

- **Example:**

```go
type C = lindblad.Complex[float64]
z := func(re, im float64) C { return C{Re: re, Im: im} }
m, err := lindblad.NewModel(2, make([]C, 4), []C{z(0, 0), z(1, 0), z(0, 0), z(0, 0)}, []float64{1})
if err != nil {
	panic(err)
}
psi := []C{z(0, 0), z(1, 0)}
out := make([]C, 2)
work := make([]C, 256)
survival, err := lindblad.NoJumpEvolve(&m, psi, 1.0, out, work)
if err != nil {
	panic(err)
}
fmt.Printf("%.4f %.4f\n", survival, out[1].Re)
```

```text
0.3679 0.6065
```

- **Method:** It applies exp(-i H_eff t) to the vector.

### `JumpTrajectory`

**In plain words:** Follows one random history of the system up to time t. You give the random numbers.

- **Call:**

```go
func JumpTrajectory[T Float](model *Model[T], psi0 []Complex[T], t T, uniforms []T, out, work []Complex[T]) (int, error)
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `*Model[T]` | none | the model | finite numbers only |
| `psi0` | `[]Complex[T]` | none | the start vector | `d` complex numbers |
| `t` | `T` | time | time | finite, at least 0 |
| `uniforms` | `[]T` | none (0 to 1) | random numbers | each above 0 and below 1; use two for each jump and the list must be long enough |
| `out` | `[]Complex[T]` | none | room for `d` complex numbers | finite numbers only |
| `work` | `[]Complex[T]` | none | scratch space | finite numbers only |

- **Result:** `out` holds the vector at time t, with length 1. The function returns the number of jumps. The function also returns an `error`.

- **Errors:** It fails when: An input is not valid; a slice is too short; `psi0` is the zero vector; the random numbers run out; there are more than 4096 jumps. The error is a `*lindblad.InvalidInputError` (it matches `ErrInvalidInput`) or a `*lindblad.NoValueError` (it matches `ErrNoValue`). Correct the input that the error names.

- **Single precision:** call `lindblad.JumpTrajectory` with `float32` data. The type parameter `T` becomes `float32`.

- **Example:**

```go
type C = lindblad.Complex[float64]
z := func(re, im float64) C { return C{Re: re, Im: im} }
m, err := lindblad.NewModel(2, make([]C, 4), []C{z(0, 0), z(1, 0), z(0, 0), z(0, 0)}, []float64{1})
if err != nil {
	panic(err)
}
psi := []C{z(0, 0), z(1, 0)}
uniforms := []float64{0.5, 0.5, 0.5, 0.5, 0.5, 0.5, 0.5, 0.5}
out := make([]C, 2)
work := make([]C, 256)
count, err := lindblad.JumpTrajectory(&m, psi, 2.0, uniforms, out, work)
if err != nil {
	panic(err)
}
fmt.Printf("%d\n", count)
```

```text
1
```

- **Method:** It finds each waiting time by bisection and picks the channel from the second random number.

## Errors

Each function returns an `error`. The value is `nil` when the call works.

- `lindblad.ErrInvalidInput`: an argument is not valid. For example, a slice is too short, a size is out of range, or a number is NaN.
- `lindblad.ErrNoValue`: the arguments are valid, but no finite or unique result exists. For example, the steady state is not unique.
- `*lindblad.InvalidInputError` has the fields `Name` (the argument) and `Reason` (the cause).
- `*lindblad.NoValueError` has the field `Reason`.

Test a category with `errors.Is`. Read the details with `errors.As`:

```go
if errors.Is(err, lindblad.ErrInvalidInput) {
	var detail *lindblad.InvalidInputError
	if errors.As(err, &detail) {
		fmt.Println(detail.Name, detail.Reason)
	}
}
```

## Number types

- `Float` is the type set `float32 | float64`. Each function is generic over it. Go infers the type from your slices.
- `Complex[T]` is a struct with the fields `Re` and `Im`, both of type `T`. Make one with `lindblad.NewComplex`.
- `Model[T]` holds the energy matrix, the jump matrices and the rates. Make it with `NewModel`. It has the methods `Dim`, `JumpCount`, `Hamiltonian`, `Jump` and `Rate`.
- Single precision (`float32`) has about 7 digits. Double precision (`float64`) has about 16 digits.

## Accuracy

The library was compared with an independent calculation at high precision (60 digits). The comparison used many cases for each function, in `float64` and in `float32`. A result passes when its largest error is at most `k` times `eps * scale`. Here `eps` is the rounding unit of the number type, and `scale` is the size of the values in the case. The largest error that was found, in units of `eps * scale`, is 1651601581018.6 for `float64` and 3076.4 for `float32`. These checks cover the cases that were tried. They are not a promise for every input. Results from Go can differ from results of the other languages in the last bits.

## Release notes

Newest first. The notes show only what a Go user can see. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-lindblad/blob/main/CHANGELOG.md).

- **Unreleased:** The Go package `ricemath.com/lindblad` has all 41 functions, in `float64` and `float32`. It has no release yet, so `go get` does not work. Build it from a checkout.
- The Rust crate `ricemath-lindblad` 0.1.1 and 0.1.0 are on crates.io. They are not part of the Go package.

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-lindblad/issues).

## Technical notes

- The Go package is a port of the Rust crate. It uses the Go standard library only.
- Each release will be a git tag of the form `go/vX.Y.Z`. Version 0 makes no stability promise.
- The Go tests replay stored cases within the tolerance of each case. See [docs/go.md](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/go.md) for the build checks and the document tests.
- This page is checked by `go/readme_examples_test.go`: it runs each example and compares the output with the block after it.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-lindblad/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-lindblad/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
