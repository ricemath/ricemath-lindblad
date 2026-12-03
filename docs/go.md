# Pure Go package lindblad

## Status

The Go port covers every public Rust function. It is not published.

| Part | Content | Status |
|---|---|---|
| 1 | Module, float type set, errors, fixture reader | done |
| 2 | Complex arithmetic and model | done |
| 3 | Oscillator and spin operators | done |
| 4 | Observations and qubit closed forms | done |
| 5 | Matrix exponential and exact propagation | done |
| 6 | Generator, adaptive evolution, jump primitives | done |
| 7 | RK4, steady state, trajectories, API coverage | done |
| 8 | Document, checked examples, README link | done |

## Use

Use Go 1.24 or newer. The module path is
`github.com/ricemath/ricemath-lindblad-rust/go`; the package is `lindblad`.
It uses the Go standard library only, with no third-party module.

Use a local clone because the module is not published. In your own module,
add the following lines to `go.mod`, replacing the local path with your clone:

```go
require github.com/ricemath/ricemath-lindblad-rust/go v0.0.0

replace github.com/ricemath/ricemath-lindblad-rust/go => ../ricemath-lindblad-rust/go
```

Import it with:

```go
import lindblad "github.com/ricemath/ricemath-lindblad-rust/go"
```

Allocate the output and workspace slices before calling a function. Check its
error before using its result. `NewModel` borrows its input slices; keep those
slices unchanged while using the model. See the comments in `go/*.go` for each
function's checks and required workspace length.

## API

`Float` is the type set `~float32 | ~float64`. Generic functions and
`Complex[T]` and `Model[T]` support both `float32` and `float64`, including
user-defined types with those underlying types. Use one type consistently
for the model, matrices, rates, times, and tolerances.

Matrices are row-major `[]Complex[T]`, with exactly `d*d` input entries;
kets have `d` entries. Jump operators are consecutive `d*d` blocks.
The dimension is between 1 and 16. `ComplexExpm` accepts sizes up to 256.
The qubit basis is ground then excited; oscillator index n denotes Fock state
|n>. Spin operators use ascending magnetic order.

Units use `hbar = 1`. States, kets, jump operators, occupations, spin operators,
and Bloch coordinates are dimensionless. Hamiltonians, angular frequencies,
and rates share an inverse-time unit; times use its inverse. The package
converts no units. Expectations have the operator's units, eigenvalues have
the matrix's units, and correlations have the product of the operator units.
Entropy is in nats. `JumpProbabilities` returns rates, not time-step probabilities.

| Rust function | Go function |
|---|---|
| `evolve_adaptive` | `EvolveAdaptive` |
| `complex_expm` | `ComplexExpm` |
| `lindblad_rhs` | `RHS` |
| `liouvillian` | `Liouvillian` |
| `effective_hamiltonian` | `EffectiveHamiltonian` |
| `normalize_ket` | `NormalizeKet` |
| `jump_probabilities` | `JumpProbabilities` |
| `apply_jump` | `ApplyJump` |
| `expectation` | `Expectation` |
| `trace_of` | `TraceOf` |
| `hermiticity_defect` | `HermiticityDefect` |
| `purity_of` | `PurityOf` |
| `hermitian_eigenvalues` | `HermitianEigenvalues` |
| `von_neumann_entropy` | `VonNeumannEntropy` |
| `trace_distance` | `TraceDistance` |
| `hermitian_eigensystem` | `HermitianEigensystem` |
| `state_fidelity` | `StateFidelity` |
| `destroy` | `Destroy` |
| `create` | `Create` |
| `number_operator` | `NumberOperator` |
| `thermal_state` | `ThermalState` |
| `coherent_ket` | `CoherentKet` |
| `spin_z` | `SpinZ` |
| `spin_raise` | `SpinRaise` |
| `spin_lower` | `SpinLower` |
| `spin_x` | `SpinX` |
| `spin_y` | `SpinY` |
| `propagator` | `Propagator` |
| `evolve_exact` | `EvolveExact` |
| `two_time_correlation` | `TwoTimeCorrelation` |
| `correlation_series` | `CorrelationSeries` |
| `qubit_relaxation` | `QubitRelaxation` |
| `driven_qubit_steady_state` | `DrivenQubitSteadyState` |
| `qubit_thermal_relaxation` | `QubitThermalRelaxation` |
| `bloch_vector` | `BlochVector` |
| `bloch_state` | `BlochState` |
| `evolve_rk4` | `EvolveRk4` |
| `evolve_rk4_driven` | `EvolveRk4Driven` |
| `steady_state` | `SteadyState` |
| `no_jump_evolve` | `NoJumpEvolve` |
| `jump_trajectory` | `JumpTrajectory` |

| Rust type or variant | Go name |
|---|---|
| `Float` | `Float` type set |
| `Complex<T>` | `Complex[T]`, fields `Re`, `Im` |
| `Model<'a, T>` | `Model[T]` |
| `Error` | `error`, with the concrete pointer types below |
| `Error::InvalidInput { name, reason }` | `*InvalidInputError`, fields `Name`, `Reason`; sentinel `ErrInvalidInput` |
| `Error::NoValue { reason }` | `*NoValueError`, field `Reason`; sentinel `ErrNoValue` |

| Rust constructor or method | Go name |
|---|---|
| `Complex::new`, `real`, `zero`, `one` | `NewComplex`, `ComplexReal`, `ComplexZero`, `ComplexOne` |
| `Complex::conj`, `norm_sqr`, `abs` | `Complex.Conj`, `Complex.NormSqr`, `Complex.Abs` |
| `Complex::scale`, `div_real`, `mul_neg_i` | `Complex.Scale`, `Complex.DivReal`, `Complex.MulNegI` |
| `Complex::max_part`, `is_finite` | `Complex.MaxPart`, `Complex.IsFinite` |
| Complex `+`, `-`, unary `-`, `*`, `/` | `Complex.Add`, `Complex.Sub`, `Complex.Neg`, `Complex.Mul`, `Complex.Div` |
| `Model::new` | `NewModel` |
| `Model::dim`, `jump_count`, `hamiltonian`, `jump`, `rate` | `Model.Dim`, `Model.JumpCount`, `Model.Hamiltonian`, `Model.Jump`, `Model.Rate` |

Rust's `Float` arithmetic helpers are internal Go functions, not methods on
`Float`. Rust's `MAX_DIM` and `MAX_SUPER` correspond to the internal Go limits
16 and 256. Go's `Version` is the library version.

## Errors

The two sentinels are `ErrInvalidInput` and `ErrNoValue`. Use
`errors.Is(err, lindblad.ErrInvalidInput)` or
`errors.Is(err, lindblad.ErrNoValue)` to test the category, including wrapped
errors. Use `errors.As` with a `*lindblad.InvalidInputError` or
`*lindblad.NoValueError` target to read details.

`InvalidInputError` reports the first invalid argument in check order.
`NoValueError` reports valid inputs with no finite or unique result: for
example a zero ket to normalize, a nonunique steady state, exponential
overflow, a spectral iteration limit, or exhausted trajectory uniforms.

The error texts preserve the Rust `Display` forms:

```text
invalid input {name}: {reason}
no value: {reason}
```

For example, a zero dimension produces
`invalid input d: is outside its range`. `Name` and `Reason` are strings;
the error example below shows both category checking and detail extraction.

## Results and bits

The Go functions follow the steps of the Rust code. Go's `math` transcendental
functions are not the Rust `libm` algorithms. The Go port computes the
`float32` transcendental functions in `float64` and converts back to `float32`.
Go results can therefore differ from Rust results in the last bits; they are
not bit-identical to Rust results.

The Go tests hold every fixture result within that row's tolerance, with the
same bounds as the Rust tests: maximum component error is at most
`k * epsilon * scale`, with `k` and `scale` from the fixture row. Route X adds
the stored difference between the independent reference and the oracle.
These bounds validate the supplied cases; they are not a uniform accuracy
guarantee. RK4's oracle measures the discrete method, while adaptive fixtures
compare with exact evolution at the requested tolerance.

Products that feed a sum are written `T(x*y) + z`. The explicit conversion
rounds the product, so no architecture fuses it with the addition into an FMA
(fused multiply-add).

## Tests

Run the project gate from the repository root with `tools/gate.sh`.
Go replays the shared `tests/fixtures/values.tsv` and `values_f32.tsv`, plus
`tests/data/spin.tsv`, `qubit_thermal.tsv`, `entropy.tsv`, `fidelity.tsv`,
and `driven.tsv`, each with its `_f32.tsv` counterpart.
Fixture headers define the routes and bounds; fixture values come from the
oracle generators, never hand edits.

The gate checks that `go/go.sum` is absent and `go/go.mod` has no `require`.
It runs these Go checks (formatters and extra linters run when installed):

```sh
gofumpt -l go
goimports -l go
cd go
go build ./...
go vet ./...
staticcheck ./...
golangci-lint run ./...  # Uses go/.golangci.yml from this directory.
CGO_ENABLED=1 go test -race -count=1 ./...
CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
    CGO_ENABLED=0 GOOS=${pair%/*} GOARCH=${pair#*/} go build ./...
done
CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...
```

The race detector needs a C compiler. Without one, the gate runs tests and
benchmarks with `CGO_ENABLED=0`. The five cross builds include big-endian
linux/s390x. Formatter checks must print nothing.

`go test -race -run 'Example|Docs' -v ./...` from `go/` checks all five examples
and both document tests. `TestDocsGoHoldsTheExample` keeps the two marked
snippets and their output equal to this document, reporting the document
line for changed output. `TestDocsGoNamesEveryFunction` checks all 41 Go
function names against `TestEveryRustFunctionHasAGoFunction`'s coverage map.
The examples use the first successful fixture row for each function; the
error example uses the first `lindblad_rhs` error row, rejected by `NewModel`.
`ExampleRHS` demonstrates the Go name of Rust's `lindblad_rhs`.

## Example

These snippets are function bodies. Import `fmt` and `lindblad` as above;
add `errors` for the error example. The complete runnable versions are in
[`go/example_test.go`](../go/example_test.go).

Compute a one-by-one complex matrix exponential:

```go
a := []lindblad.Complex[float64]{{Re: 0.7113844752311707, Im: -0.48732098937034607}}
out := make([]lindblad.Complex[float64], 1)
work := make([]lindblad.Complex[float64], 2)
if err := lindblad.ComplexExpm(1, a, 1.0, out, work); err != nil {
	panic(err)
}
fmt.Printf("exp(t A): %.10g %.10g\n", out[0].Re, out[0].Im)
```

Inspect an invalid dimension:

```go
_, err := lindblad.NewModel[float64](0, nil, nil, nil)
fmt.Printf("invalid input: %t\n", errors.Is(err, lindblad.ErrInvalidInput))
var detail *lindblad.InvalidInputError
if errors.As(err, &detail) {
	fmt.Printf("argument: %s; reason: %s\n", detail.Name, detail.Reason)
}
fmt.Printf("error: %v\n", err)
```

The output of the two snippets, in order:

<!-- expected output of go/example_test.go -->

```text
exp(t A): 1.799705282 -0.9537571467
invalid input: true
argument: d; reason: is outside its range
error: invalid input d: is outside its range
```
