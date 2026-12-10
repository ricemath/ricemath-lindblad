# lindblad

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/lindblad.svg)](https://pkg.go.dev/ricemath.com/lindblad)

The package `lindblad` calculates the Lindblad master equation for small open quantum systems. It is a port of the Rust crate in the repository https://github.com/ricemath/ricemath-lindblad. It uses the Go standard library only.

## Install

```sh
go get ricemath.com/lindblad@latest
```

Use Go 1.24 or later. The package needs no cgo and no other module. See [INSTALL.md](INSTALL.md).

## Example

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

## Functions

| Name | Use |
|---|---|
| `EvolveAdaptive` | Evolve a density matrix with an adaptive step. |
| `EvolveRk4`, `EvolveRk4Driven` | Evolve with fixed-step RK4. |
| `EvolveExact`, `Propagator` | Evolve with the exact propagator. |
| `ComplexExpm` | Matrix exponential of a complex matrix. |
| `RHS`, `Liouvillian`, `EffectiveHamiltonian` | Build the generator. |
| `SteadyState` | Find the steady state. |
| `NoJumpEvolve`, `JumpTrajectory` | Make jump trajectories. |
| `JumpProbabilities`, `ApplyJump`, `NormalizeKet` | Jump primitives. |
| `Expectation`, `TraceOf`, `HermiticityDefect`, `PurityOf` | Observations. |
| `HermitianEigenvalues`, `HermitianEigensystem` | Eigenvalues and eigenvectors. |
| `VonNeumannEntropy`, `TraceDistance`, `StateFidelity` | State measures. |
| `TwoTimeCorrelation`, `CorrelationSeries` | Correlations. |
| `Destroy`, `Create`, `NumberOperator`, `ThermalState`, `CoherentKet` | Oscillator operators and states. |
| `SpinZ`, `SpinRaise`, `SpinLower`, `SpinX`, `SpinY` | Spin operators. |
| `QubitRelaxation`, `DrivenQubitSteadyState`, `QubitThermalRelaxation` | Qubit closed forms. |
| `BlochVector`, `BlochState` | Bloch coordinates. |
| `Float`, `Complex`, `Model`, `NewModel` | Types and model constructor. |

## Errors

Each function returns an error. `ErrInvalidInput` and `ErrNoValue` are the two categories. Use `errors.Is` to test a category. Use `errors.As` with `*lindblad.InvalidInputError` or `*lindblad.NoValueError` to read the details.

## Accuracy

The Go tests hold every fixture result within the tolerance of its row. The bounds are the same as in the Rust tests. These bounds validate the supplied cases. They are not a uniform accuracy guarantee. Go results can differ from Rust results in the last bits.

## Versions

Each release is a git tag of the form `go/vX.Y.Z`. The version is the version of the Rust crate. Version 0 makes no stability promise. See [CHANGELOG.md](CHANGELOG.md).

## Documentation

- https://pkg.go.dev/ricemath.com/lindblad
- https://github.com/ricemath/ricemath-lindblad/blob/HEAD/docs/go.md

## Licence

MIT OR Apache-2.0. See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).
