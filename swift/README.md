# Swift Lindblad library

**Languages:** [Rust](https://github.com/ricemath/ricemath-lindblad/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-lindblad/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-lindblad/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-lindblad/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-lindblad/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-lindblad/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#ada) | [Kotlin](https://github.com/ricemath/ricemath-lindblad/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-lindblad/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-lindblad/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-lindblad/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-lindblad/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-lindblad/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-lindblad/blob/main/cobol/README.md)

This library follows small quantum systems that exchange energy with their surroundings.
It evolves density matrices, finds steady states, and simulates quantum jumps.
It uses dense matrices with up to 16 levels. The matrix exponential accepts up to 256 rows.
All formulas use `hbar = 1`. Choose a time unit; rates and angular frequencies use its inverse.

This package is for Swift 6 on Linux. The parts for iPhone and Mac are not in this release.
The package is not on a Swift package index. Use it from the source, as below.

## Install

Use Swift 6 or later on Linux, and Rust with `cargo`. The package has no dependency.
Run these steps in a checkout of the repository:

```sh
cargo build --release -p ricemath-lindblad-capi
```

This makes `target/release/libricemath_lindblad_capi.so`. Use the `swift/` folder as a path
dependency in the `Package.swift` of your program:

```swift
dependencies: [
    .package(path: "/absolute/path/to/ricemath-lindblad/swift"),
],
targets: [
    .executableTarget(
        name: "MyProgram",
        dependencies: [.product(name: "RiceMathLindblad", package: "swift")]
    ),
],
```

Tell the linker where the C library is, when you build and when you run:

```sh
swift build -Xlinker -L/absolute/path/to/ricemath-lindblad/target/release \
    -Xlinker -rpath -Xlinker /absolute/path/to/ricemath-lindblad/target/release
```

## Quick start

This program lets an excited qubit decay for one time unit at rate one. It is the program
`RiceMathLindbladExample` of the package.

```swift
import Foundation
import RiceMathLindblad

let rho: [Double] = [0, 0, 0, 0, 0, 0, 1, 0]
var relaxed = [Double](repeating: 0, count: 8)
try Lindblad.qubitRelaxation(1.0, 0.0, 0.0, rho, 1.0, &relaxed)
print(String(format: "excited population: %.6f", relaxed[6]))
print(String(format: "purity: %.6f", try Lindblad.purityOf(2, relaxed)))
```

Run it with `swift run RiceMathLindbladExample` and the linker options above. The output is:

```text
excited population: 0.367879
purity: 0.534912
```

## Errors

A rejected call throws `LindbladError`. It never returns a numeric status. `kind` is one of
`.invalidInput`, `.noValue`, `.nullPointer`, `.panic` and `.unknownError`. `field` and `reason`
explain the error. `argument` is the one-based position of the argument, or zero. The other
properties are `code`, `set`, `expected`, `found`, `index`, `expectedValue` and `foundValue`.
The bits 1, 2, 4, 8 and 16 of `set` mark which of the numeric properties are present, in that order.
An output array keeps its old values when a call throws.

```swift
do {
    var out = [Double](repeating: 0, count: 0)
    try Lindblad.destroy(0, &out)
} catch let error as LindbladError {
    print("\(error.kind): \(error.field): \(error.reason)")
}
```

```text
invalidInput: d: is outside its range
```

A complex array of odd length is also an error of kind `.invalidInput`.

## Array layout

A complex array holds the real part and the imaginary part of each entry, one after the other,
row by row. A matrix of `d` levels has `d*d` entries, so `2*d*d` numbers. Each function has a
`Double` form and a `Float` form. The `Float` form takes `[Float]`, `Float` and `Complex32`.
An output array and a `work` array are `inout`. Each `work` size counts numbers, not entries;
the section of each function names the size that it needs.
A call that gives a value back (for example `purityOf`) returns it. It does not use an array.
The package has no standard deviation or uncertainty result, so no call gives a result with a note.
Calls are safe from several threads when each thread has its own arrays.

## Functions

Each function is a static function of `Lindblad`. Every function also has a `Float` form.
Units: a `time` has the inverse unit of a `1/time`; `hbar = 1`.

<!-- functions:begin -->

| Function | Inputs and units | Result and unit | What it does |
| --- | --- | --- | --- |
| `version()` | none | text (no unit) | Return the version of the C library. |
| `errorKind(code)` | `code` (no unit) | `LindbladErrorKind` (no unit) | Return the kind of a status code. |
| `errorKindName(code)` | `code` (no unit) | text (no unit) | Return the name of the kind of a status code. |
| `complexExpm(n, a, t, out, work)` | `n` (no unit); `a` (1/time); `t` (time) | `out` (no unit) | Compute exp(t A); t has the inverse unit of A. |
| `lindbladRhs(d, h, jumps, rates, rho, out, work)` | `d` (no unit); `h` (1/time); `jumps` (no unit); `rates` (1/time); `rho` (no unit) | `out` (state per time) | Evaluate the Lindblad right-hand side for the model and state rho. |
| `liouvillian(d, h, jumps, rates, out, work)` | `d` (no unit); `h` (1/time); `jumps` (no unit); `rates` (1/time) | `out` (1/time) | Write the Liouvillian of the model; out has d^4 entries. |
| `effectiveHamiltonian(d, h, jumps, rates, out)` | `d` (no unit); `h` (1/time); `jumps` (no unit); `rates` (1/time) | `out` (1/time) | Write the effective non-Hermitian Hamiltonian of the model. |
| `evolveAdaptive(d, h, jumps, rates, rho0, t, tol, out, work)` | `d` (no unit); `h` (1/time); `jumps` (no unit); `rates` (1/time); `rho0` (no unit); `t` (time); `tol` (no unit) | `steps`, `out` (no unit) | Integrate rho0 to time t with step control; steps gets the accepted step count. |
| `normalizeKet(d, psi, out)` | `d` (no unit); `psi` (no unit) | `norm`, `out` (no unit) | Write psi / |psi| and its norm. |
| `jumpProbabilities(d, h, jumps, rates, psi, out)` | `d` (no unit); `h` (1/time); `jumps` (no unit); `rates` (1/time); `psi` (no unit) | `total`, `out` (no unit) | Write the jump rates (one per operator) and their sum. |
| `applyJump(d, h, jumps, rates, which, psi, out)` | `d` (no unit); `h` (1/time); `jumps` (no unit); `rates` (1/time); `which` (no unit); `psi` (no unit) | `out` (no unit) | Write the normalized state after jump `which`. |
| `expectation(d, op, rho)` | `d` (no unit); `op` (no unit); `rho` (no unit) | `out` (no unit) | Write Tr(op rho). |
| `traceOf(d, a)` | `d` (no unit); `a` (no unit) | `out` (no unit) | Write the trace of a. |
| `hermiticityDefect(d, a)` | `d` (no unit); `a` (no unit) | `out` (no unit) | Write the largest entry of |a - a^H|. |
| `purityOf(d, rho)` | `d` (no unit); `rho` (no unit) | `out` (no unit) | Write the purity Re Tr(rho rho). |
| `hermitianEigenvalues(d, a, out, work)` | `d` (no unit); `a` (no unit) | `out` (unit of the matrix) | Write the d ascending eigenvalues of a Hermitian matrix. |
| `vonNeumannEntropy(d, rho, work)` | `d` (no unit); `rho` (no unit) | `out` (no unit) | Write the von Neumann entropy of rho. |
| `traceDistance(d, rho, sigma, work)` | `d` (no unit); `rho` (no unit); `sigma` (no unit) | `out` (no unit) | Write the trace distance of two states. |
| `hermitianEigensystem(d, a, work, values, vectors)` | `d` (no unit); `a` (no unit) | `values`, `vectors` (values: unit of the matrix; vectors: no unit) | Write the eigenvalues and eigenvectors (columns) of a Hermitian matrix. |
| `stateFidelity(d, rho, sigma, work)` | `d` (no unit); `rho` (no unit); `sigma` (no unit) | `out` (no unit) | Write the fidelity of two states. |
| `destroy(d, out)` | `d` (no unit) | `out` (no unit) | Write the oscillator annihilation operator. |
| `create(d, out)` | `d` (no unit) | `out` (no unit) | Write the oscillator creation operator. |
| `numberOperator(d, out)` | `d` (no unit) | `out` (no unit) | Write the oscillator number operator. |
| `thermalState(d, nbar, out)` | `d` (no unit); `nbar` (no unit) | `out` (no unit) | Write a normalized truncated thermal state. |
| `coherentKet(d, alpha, out)` | `d` (no unit); `alpha` (no unit) | `out` (no unit) | Write a normalized truncated coherent ket. |
| `spinZ(d, out)` | `d` (no unit) | `out` (no unit) | Write J_z in ascending magnetic order. |
| `spinRaise(d, out)` | `d` (no unit) | `out` (no unit) | Write J_+ in ascending magnetic order. |
| `spinLower(d, out)` | `d` (no unit) | `out` (no unit) | Write J_- in ascending magnetic order. |
| `spinX(d, out)` | `d` (no unit) | `out` (no unit) | Write J_x in ascending magnetic order. |
| `spinY(d, out)` | `d` (no unit) | `out` (no unit) | Write J_y in ascending magnetic order. |
| `propagator(d, h, jumps, rates, t, out, work)` | `d` (no unit); `h` (1/time); `jumps` (no unit); `rates` (1/time); `t` (time) | `out` (no unit) | Call core propagator; scratch is caller-owned and outputs are written on success. |
| `evolveExact(d, h, jumps, rates, rho0, t, out, work)` | `d` (no unit); `h` (1/time); `jumps` (no unit); `rates` (1/time); `rho0` (no unit); `t` (time) | `out` (no unit) | Call core evolve_exact; scratch is caller-owned and outputs are written on success. |
| `twoTimeCorrelation(d, h, jumps, rates, a, b, rho, tau, work)` | `d` (no unit); `h` (1/time); `jumps` (no unit); `rates` (1/time); `a` (no unit); `b` (no unit); `rho` (no unit); `tau` (time) | `out` (no unit) | Call core two_time_correlation; scratch is caller-owned and outputs are written on success. |
| `correlationSeries(d, h, jumps, rates, a, b, rho, dtau, out, work)` | `d` (no unit); `h` (1/time); `jumps` (no unit); `rates` (1/time); `a` (no unit); `b` (no unit); `rho` (no unit); `dtau` (time) | `out` (no unit) | Call core correlation_series; scratch is caller-owned and outputs are written on success. At most 65536 samples are supported. |
| `evolveRk4(d, h, jumps, rates, rho0, t, steps, out, work)` | `d` (no unit); `h` (1/time); `jumps` (no unit); `rates` (1/time); `rho0` (no unit); `t` (time); `steps` (no unit) | `out` (no unit) | Call core evolve_rk4; scratch is caller-owned and outputs are written on success. |
| `evolveRk4Driven(d, h, jumps, rates, h1, omega, rho0, t, steps, out, work)` | `d` (no unit); `h` (1/time); `jumps` (no unit); `rates` (1/time); `h1` (1/time); `omega` (1/time); `rho0` (no unit); `t` (time); `steps` (no unit) | `out` (no unit) | Call core evolve_rk4_driven; scratch is caller-owned and outputs are written on success. |
| `steadyState(d, h, jumps, rates, out, work)` | `d` (no unit); `h` (1/time); `jumps` (no unit); `rates` (1/time) | `out` (no unit) | Call core steady_state; scratch is caller-owned and outputs are written on success. |
| `noJumpEvolve(d, h, jumps, rates, psi, t, out, work)` | `d` (no unit); `h` (1/time); `jumps` (no unit); `rates` (1/time); `psi` (no unit); `t` (time) | `survival`, `out` (no unit) | Call core no_jump_evolve; scratch is caller-owned and outputs are written on success. |
| `jumpTrajectory(d, h, jumps, rates, psi0, t, uniforms, out, work)` | `d` (no unit); `h` (1/time); `jumps` (no unit); `rates` (1/time); `psi0` (no unit); `t` (time); `uniforms` (no unit) | `count`, `out` (no unit) | Call core jump_trajectory; scratch is caller-owned and outputs are written on success. |
| `qubitRelaxation(gamma1, gammaPhi, omega, rho0, t, out)` | `gamma1` (1/time); `gammaPhi` (1/time); `omega` (1/time); `rho0` (no unit); `t` (time) | `out` (no unit) | Call core qubit_relaxation; output tails are untouched. |
| `drivenQubitSteadyState(omegaRabi, detuning, gamma1, gammaPhi, out)` | `omegaRabi` (1/time); `detuning` (1/time); `gamma1` (1/time); `gammaPhi` (1/time) | `out` (no unit) | Call core driven_qubit_steady_state; output tails are untouched. |
| `qubitThermalRelaxation(gamma1, nbar, gammaPhi, omega, rho0, t, out)` | `gamma1` (1/time); `nbar` (no unit); `gammaPhi` (1/time); `omega` (1/time); `rho0` (no unit); `t` (time) | `out` (no unit) | Call core qubit_thermal_relaxation; output tails are untouched. |
| `blochVector(rho, out)` | `rho` (no unit) | `out` (no unit) | Call core bloch_vector; output tails are untouched. |
| `blochState(x, y, z, out)` | `x` (no unit); `y` (no unit); `z` (no unit) | `out` (no unit) | Call core bloch_state; output tails are untouched. |

### complexExpm

`Lindblad.func complexExpm(_ n: Int, _ a: [Double], _ t: Double, _ out: inout [Double], _ work: inout [Double]) throws`

**In plain words:** Computes e to the power of a matrix times a number. Use it for exact evolution or for your own linear systems.

**Inputs:** `n` (no unit); `a` (1/time); `t` (time).

**Result:** `out` (no unit).

**It fails when:** the library throws `LindbladError`.

### lindbladRhs

`Lindblad.func lindbladRhs(_ d: Int, _ h: [Double], _ jumps: [Double], _ rates: [Double], _ rho: [Double], _ out: inout [Double], _ work: inout [Double]) throws`

**In plain words:** Tells you how fast each entry of a state changes right now. Use it when you write your own time-step loop.

**Inputs:** `d` (no unit); `h` (1/time); `jumps` (no unit); `rates` (1/time); `rho` (no unit).

**Result:** `out` (state per time).

**It fails when:** the library throws `LindbladError`.

### liouvillian

`Lindblad.func liouvillian(_ d: Int, _ h: [Double], _ jumps: [Double], _ rates: [Double], _ out: inout [Double], _ work: inout [Double]) throws`

**In plain words:** Builds one big matrix that does the same job as the rule above. Use it when you want to study the rule with linear algebra.

**Inputs:** `d` (no unit); `h` (1/time); `jumps` (no unit); `rates` (1/time).

**Result:** `out` (1/time).

**It fails when:** the library throws `LindbladError`.

### effectiveHamiltonian

`Lindblad.func effectiveHamiltonian(_ d: Int, _ h: [Double], _ jumps: [Double], _ rates: [Double], _ out: inout [Double]) throws`

**In plain words:** Gives the energy matrix with the losses added as a decay. Use it for quantum jump work.

**Inputs:** `d` (no unit); `h` (1/time); `jumps` (no unit); `rates` (1/time).

**Result:** `out` (1/time).

**It fails when:** the library throws `LindbladError`.

### evolveAdaptive

`Lindblad.func evolveAdaptive(_ d: Int, _ h: [Double], _ jumps: [Double], _ rates: [Double], _ rho0: [Double], _ t: Double, _ tol: Double, _ out: inout [Double], _ work: inout [Double]) throws -> Double`

**In plain words:** Gives the state after a time t, and picks the step size for you to meet an error limit. Use it when you do not know a good step size.

**Inputs:** `d` (no unit); `h` (1/time); `jumps` (no unit); `rates` (1/time); `rho0` (no unit); `t` (time); `tol` (no unit).

**Result:** `steps`, `out` (no unit).

**It fails when:** the library throws `LindbladError`.

### normalizeKet

`Lindblad.func normalizeKet(_ d: Int, _ psi: [Double], _ out: inout [Double]) throws -> Double`

**In plain words:** Scales a state vector so its length is 1.

**Inputs:** `d` (no unit); `psi` (no unit).

**Result:** `norm`, `out` (no unit).

**It fails when:** the library throws `LindbladError`.

### jumpProbabilities

`Lindblad.func jumpProbabilities(_ d: Int, _ h: [Double], _ jumps: [Double], _ rates: [Double], _ psi: [Double], _ out: inout [Double]) throws -> Double`

**In plain words:** Tells you how likely each loss channel is to fire now.

**Inputs:** `d` (no unit); `h` (1/time); `jumps` (no unit); `rates` (1/time); `psi` (no unit).

**Result:** `total`, `out` (no unit).

**It fails when:** the library throws `LindbladError`.

### applyJump

`Lindblad.func applyJump(_ d: Int, _ h: [Double], _ jumps: [Double], _ rates: [Double], _ which: Int, _ psi: [Double], _ out: inout [Double]) throws`

**In plain words:** Gives the state right after one loss channel fired.

**Inputs:** `d` (no unit); `h` (1/time); `jumps` (no unit); `rates` (1/time); `which` (no unit); `psi` (no unit).

**Result:** `out` (no unit).

**It fails when:** the library throws `LindbladError`.

### expectation

`Lindblad.func expectation(_ d: Int, _ op: [Double], _ rho: [Double]) throws -> Complex`

**In plain words:** Tells you the average value that a measurement gives on a state. Use it to read out a number such as the mean energy.

**Inputs:** `d` (no unit); `op` (no unit); `rho` (no unit).

**Result:** `out` (no unit).

**It fails when:** the library throws `LindbladError`.

### traceOf

`Lindblad.func traceOf(_ d: Int, _ a: [Double]) throws -> Complex`

**In plain words:** Tells you the total of the diagonal. Use it to check that a state still has total 1.

**Inputs:** `d` (no unit); `a` (no unit).

**Result:** `out` (no unit).

**It fails when:** the library throws `LindbladError`.

### hermiticityDefect

`Lindblad.func hermiticityDefect(_ d: Int, _ a: [Double]) throws -> Double`

**In plain words:** Tells you how far a matrix is from being Hermitian. Use it to find rounding damage in a state.

**Inputs:** `d` (no unit); `a` (no unit).

**Result:** `out` (no unit).

**It fails when:** the library throws `LindbladError`.

### purityOf

`Lindblad.func purityOf(_ d: Int, _ rho: [Double]) throws -> Double`

**In plain words:** Tells you if a state is pure or mixed. 1 means pure; a lower number means more mixed.

**Inputs:** `d` (no unit); `rho` (no unit).

**Result:** `out` (no unit).

**It fails when:** the library throws `LindbladError`.

### hermitianEigenvalues

`Lindblad.func hermitianEigenvalues(_ d: Int, _ a: [Double], _ out: inout [Double], _ work: inout [Double]) throws`

**In plain words:** Gives the basic energy-like numbers of a Hermitian matrix, smallest first. Use it to see the spectrum.

**Inputs:** `d` (no unit); `a` (no unit).

**Result:** `out` (unit of the matrix).

**It fails when:** the library throws `LindbladError`.

### vonNeumannEntropy

`Lindblad.func vonNeumannEntropy(_ d: Int, _ rho: [Double], _ work: inout [Double]) throws -> Double`

**In plain words:** Tells you how mixed a state is, in one number. 0 means pure; larger means more mixed.

**Inputs:** `d` (no unit); `rho` (no unit).

**Result:** `out` (no unit).

**It fails when:** the library throws `LindbladError`.

### traceDistance

`Lindblad.func traceDistance(_ d: Int, _ rho: [Double], _ sigma: [Double], _ work: inout [Double]) throws -> Double`

**In plain words:** Tells you how well you can tell two states apart. 0 means equal; 1 means fully different.

**Inputs:** `d` (no unit); `rho` (no unit); `sigma` (no unit).

**Result:** `out` (no unit).

**It fails when:** the library throws `LindbladError`.

### hermitianEigensystem

`Lindblad.func hermitianEigensystem(_ d: Int, _ a: [Double], _ work: inout [Double], _ values: inout [Double], _ vectors: inout [Double]) throws`

**In plain words:** Gives the eigenvalues and the matching eigenvectors of a Hermitian matrix. Use it when you need the directions too.

**Inputs:** `d` (no unit); `a` (no unit).

**Result:** `values`, `vectors` (values: unit of the matrix; vectors: no unit).

**It fails when:** the library throws `LindbladError`.

### stateFidelity

`Lindblad.func stateFidelity(_ d: Int, _ rho: [Double], _ sigma: [Double], _ work: inout [Double]) throws -> Double`

**In plain words:** Tells you how close two states are. 1 means equal; 0 means fully different.

**Inputs:** `d` (no unit); `rho` (no unit); `sigma` (no unit).

**Result:** `out` (no unit).

**It fails when:** the library throws `LindbladError`.

### destroy

`Lindblad.func destroy(_ d: Int, _ out: inout [Double]) throws`

**In plain words:** Builds the matrix that removes one quantum from a mode. Use it as a loss channel or to build other operators.

**Inputs:** `d` (no unit).

**Result:** `out` (no unit).

**It fails when:** the library throws `LindbladError`.

### create

`Lindblad.func create(_ d: Int, _ out: inout [Double]) throws`

**In plain words:** Builds the matrix that adds one quantum to a mode. Use it with `destroy` to build drive terms.

**Inputs:** `d` (no unit).

**Result:** `out` (no unit).

**It fails when:** the library throws `LindbladError`.

### numberOperator

`Lindblad.func numberOperator(_ d: Int, _ out: inout [Double]) throws`

**In plain words:** Builds the matrix that counts the quanta. Use it to read the mean number of quanta with `expectation`.

**Inputs:** `d` (no unit).

**Result:** `out` (no unit).

**It fails when:** the library throws `LindbladError`.

### thermalState

`Lindblad.func thermalState(_ d: Int, _ nbar: Double, _ out: inout [Double]) throws`

**In plain words:** Builds the state of a mode in heat balance. Use it as a start state, or to compare with a steady state.

**Inputs:** `d` (no unit); `nbar` (no unit).

**Result:** `out` (no unit).

**It fails when:** the library throws `LindbladError`.

### coherentKet

`Lindblad.func coherentKet(_ d: Int, _ alpha: Complex, _ out: inout [Double]) throws`

**In plain words:** Builds the state of a mode that acts most like a classical wave. Use it as a start state.

**Inputs:** `d` (no unit); `alpha` (no unit).

**Result:** `out` (no unit).

**It fails when:** the library throws `LindbladError`.

### spinZ

`Lindblad.func spinZ(_ d: Int, _ out: inout [Double]) throws`

**In plain words:** Builds the spin matrix for the z direction, for spin j = (d-1)/2. Use it as an energy term in a magnetic field.

**Inputs:** `d` (no unit).

**Result:** `out` (no unit).

**It fails when:** the library throws `LindbladError`.

### spinRaise

`Lindblad.func spinRaise(_ d: Int, _ out: inout [Double]) throws`

**In plain words:** Builds the spin matrix that raises the spin value by one step. Use it to build `spin_x` and `spin_y`, or as a drive.

**Inputs:** `d` (no unit).

**Result:** `out` (no unit).

**It fails when:** the library throws `LindbladError`.

### spinLower

`Lindblad.func spinLower(_ d: Int, _ out: inout [Double]) throws`

**In plain words:** Builds the spin matrix that lowers the spin value by one step. Use it as a loss channel for a spin.

**Inputs:** `d` (no unit).

**Result:** `out` (no unit).

**It fails when:** the library throws `LindbladError`.

### spinX

`Lindblad.func spinX(_ d: Int, _ out: inout [Double]) throws`

**In plain words:** Builds the spin matrix for the x direction. Use it as a drive term.

**Inputs:** `d` (no unit).

**Result:** `out` (no unit).

**It fails when:** the library throws `LindbladError`.

### spinY

`Lindblad.func spinY(_ d: Int, _ out: inout [Double]) throws`

**In plain words:** Builds the spin matrix for the y direction. Use it as a drive term.

**Inputs:** `d` (no unit).

**Result:** `out` (no unit).

**It fails when:** the library throws `LindbladError`.

### propagator

`Lindblad.func propagator(_ d: Int, _ h: [Double], _ jumps: [Double], _ rates: [Double], _ t: Double, _ out: inout [Double], _ work: inout [Double]) throws`

**In plain words:** Builds the matrix that moves any state forward by a time t. Use it when you move many states by the same time.

**Inputs:** `d` (no unit); `h` (1/time); `jumps` (no unit); `rates` (1/time); `t` (time).

**Result:** `out` (no unit).

**It fails when:** the library throws `LindbladError`.

### evolveExact

`Lindblad.func evolveExact(_ d: Int, _ h: [Double], _ jumps: [Double], _ rates: [Double], _ rho0: [Double], _ t: Double, _ out: inout [Double], _ work: inout [Double]) throws`

**In plain words:** Gives the state after a time t, with no step error. Use it for small systems when you want the best answer.

**Inputs:** `d` (no unit); `h` (1/time); `jumps` (no unit); `rates` (1/time); `rho0` (no unit); `t` (time).

**Result:** `out` (no unit).

**It fails when:** the library throws `LindbladError`.

### twoTimeCorrelation

`Lindblad.func twoTimeCorrelation(_ d: Int, _ h: [Double], _ jumps: [Double], _ rates: [Double], _ a: [Double], _ b: [Double], _ rho: [Double], _ tau: Double, _ work: inout [Double]) throws -> Complex`

**In plain words:** Tells you how a measurement now relates to a measurement after a delay. Use it for spectra and decay times.

**Inputs:** `d` (no unit); `h` (1/time); `jumps` (no unit); `rates` (1/time); `a` (no unit); `b` (no unit); `rho` (no unit); `tau` (time).

**Result:** `out` (no unit).

**It fails when:** the library throws `LindbladError`.

### correlationSeries

`Lindblad.func correlationSeries(_ d: Int, _ h: [Double], _ jumps: [Double], _ rates: [Double], _ a: [Double], _ b: [Double], _ rho: [Double], _ dtau: Double, _ out: inout [Double], _ work: inout [Double]) throws`

**In plain words:** Does the same for many equally spaced delays. Use it to draw a whole curve.

**Inputs:** `d` (no unit); `h` (1/time); `jumps` (no unit); `rates` (1/time); `a` (no unit); `b` (no unit); `rho` (no unit); `dtau` (time).

**Result:** `out` (no unit).

**It fails when:** the library throws `LindbladError`.

### evolveRk4

`Lindblad.func evolveRk4(_ d: Int, _ h: [Double], _ jumps: [Double], _ rates: [Double], _ rho0: [Double], _ t: Double, _ steps: Int, _ out: inout [Double], _ work: inout [Double]) throws`

**In plain words:** Gives the state after a time t, by a fixed number of equal steps. Use it when you want a fast, simple answer and know the step size is small enough.

**Inputs:** `d` (no unit); `h` (1/time); `jumps` (no unit); `rates` (1/time); `rho0` (no unit); `t` (time); `steps` (no unit).

**Result:** `out` (no unit).

**It fails when:** the library throws `LindbladError`.

### evolveRk4Driven

`Lindblad.func evolveRk4Driven(_ d: Int, _ h: [Double], _ jumps: [Double], _ rates: [Double], _ h1: [Double], _ omega: Double, _ rho0: [Double], _ t: Double, _ steps: Int, _ out: inout [Double], _ work: inout [Double]) throws`

**In plain words:** Does the same as `evolve_rk4`, but the energy changes with a cosine drive. Use it for a system under a periodic field.

**Inputs:** `d` (no unit); `h` (1/time); `jumps` (no unit); `rates` (1/time); `h1` (1/time); `omega` (1/time); `rho0` (no unit); `t` (time); `steps` (no unit).

**Result:** `out` (no unit).

**It fails when:** the library throws `LindbladError`.

### steadyState

`Lindblad.func steadyState(_ d: Int, _ h: [Double], _ jumps: [Double], _ rates: [Double], _ out: inout [Double], _ work: inout [Double]) throws`

**In plain words:** Tells you the state that the system reaches after a long time. Use it to see the end point without a time loop.

**Inputs:** `d` (no unit); `h` (1/time); `jumps` (no unit); `rates` (1/time).

**Result:** `out` (no unit).

**It fails when:** the library throws `LindbladError`.

### noJumpEvolve

`Lindblad.func noJumpEvolve(_ d: Int, _ h: [Double], _ jumps: [Double], _ rates: [Double], _ psi: [Double], _ t: Double, _ out: inout [Double], _ work: inout [Double]) throws -> Double`

**In plain words:** Tells you how a state evolves while no jump happens, and how likely that is.

**Inputs:** `d` (no unit); `h` (1/time); `jumps` (no unit); `rates` (1/time); `psi` (no unit); `t` (time).

**Result:** `survival`, `out` (no unit).

**It fails when:** the library throws `LindbladError`.

### jumpTrajectory

`Lindblad.func jumpTrajectory(_ d: Int, _ h: [Double], _ jumps: [Double], _ rates: [Double], _ psi0: [Double], _ t: Double, _ uniforms: [Double], _ out: inout [Double], _ work: inout [Double]) throws -> Double`

**In plain words:** Follows one random history of the system up to time t. You give the random numbers.

**Inputs:** `d` (no unit); `h` (1/time); `jumps` (no unit); `rates` (1/time); `psi0` (no unit); `t` (time); `uniforms` (no unit).

**Result:** `count`, `out` (no unit).

**It fails when:** the library throws `LindbladError`.

### qubitRelaxation

`Lindblad.func qubitRelaxation(_ gamma1: Double, _ gammaPhi: Double, _ omega: Double, _ rho0: [Double], _ t: Double, _ out: inout [Double]) throws`

**In plain words:** Tells you how a free qubit decays and loses its phase over time.

**Inputs:** `gamma1` (1/time); `gammaPhi` (1/time); `omega` (1/time); `rho0` (no unit); `t` (time).

**Result:** `out` (no unit).

**It fails when:** the library throws `LindbladError`.

### drivenQubitSteadyState

`Lindblad.func drivenQubitSteadyState(_ omegaRabi: Double, _ detuning: Double, _ gamma1: Double, _ gammaPhi: Double, _ out: inout [Double]) throws`

**In plain words:** Tells you the state that a qubit reaches under a steady drive with loss.

**Inputs:** `omegaRabi` (1/time); `detuning` (1/time); `gamma1` (1/time); `gammaPhi` (1/time).

**Result:** `out` (no unit).

**It fails when:** the library throws `LindbladError`.

### qubitThermalRelaxation

`Lindblad.func qubitThermalRelaxation(_ gamma1: Double, _ nbar: Double, _ gammaPhi: Double, _ omega: Double, _ rho0: [Double], _ t: Double, _ out: inout [Double]) throws`

**In plain words:** Tells you how a qubit in a warm bath moves to heat balance.

**Inputs:** `gamma1` (1/time); `nbar` (no unit); `gammaPhi` (1/time); `omega` (1/time); `rho0` (no unit); `t` (time).

**Result:** `out` (no unit).

**It fails when:** the library throws `LindbladError`.

### blochVector

`Lindblad.func blochVector(_ rho: [Double], _ out: inout [Double]) throws`

**In plain words:** Turns a qubit state into three coordinates on a ball. Use it to draw the state.

**Inputs:** `rho` (no unit).

**Result:** `out` (no unit).

**It fails when:** the library throws `LindbladError`.

### blochState

`Lindblad.func blochState(_ x: Double, _ y: Double, _ z: Double, _ out: inout [Double]) throws`

**In plain words:** Turns three ball coordinates into a qubit state. It is the reverse of `bloch_vector`.

**Inputs:** `x` (no unit); `y` (no unit); `z` (no unit).

**Result:** `out` (no unit).

**It fails when:** the library throws `LindbladError`.

<!-- functions:end -->

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-lindblad/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-lindblad/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
