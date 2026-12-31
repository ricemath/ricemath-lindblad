# Visual Basic Lindblad library

**Languages:** [Rust](https://github.com/ricemath/ricemath-lindblad/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-lindblad/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-lindblad/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-lindblad/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-lindblad/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-lindblad/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#ada) | [Kotlin](https://github.com/ricemath/ricemath-lindblad/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-lindblad/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-lindblad/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-lindblad/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-lindblad/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-lindblad/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-lindblad/blob/main/cobol/README.md)

This library follows small quantum systems that exchange energy with their surroundings.
It evolves density matrices, finds steady states, and simulates quantum jumps.
It uses dense matrices with up to 16 levels. All formulas use `hbar = 1`.

This page is for VB.NET on .NET 10 or newer. Visual Basic calls the assembly `RiceMath.Lindblad` of the
page [C# and .NET](https://github.com/ricemath/ricemath-lindblad/blob/main/csharp/README.md). There is no second
wrapper. VBA in Office is not covered: use the page [Excel](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/excel.md).

## Install

```sh
dotnet add package RiceMath.Lindblad --version 0.1.2
```

If the registry does not have this version, build it from the source:

```sh
cargo build --release -p ricemath-lindblad-capi
```

Add a project reference to `csharp/src/RiceMath.Lindblad.csproj` in your `.vbproj` file:

```xml
<ItemGroup>
  <ProjectReference Include="path/to/csharp/src/RiceMath.Lindblad.csproj" />
</ItemGroup>
```

Set the environment variable `RICEMATH_LINDBLAD_LIB` to the full path of the C library file that
`cargo build` made in `target/release/`. The file is `libricemath_lindblad_capi.so` on Linux,
`libricemath_lindblad_capi.dylib` on macOS and `ricemath_lindblad_capi.dll` on Windows.

## Quick start

Save this as `Program.vb`. It lets an excited qubit decay for one time unit at rate one.
Then it shows a call that the library rejects.

```vb
Imports System
Imports System.Globalization
Imports RiceMath.Lindblad

Module Example
    Sub Main()
        Dim rho As Double() = {0, 0, 0, 0, 0, 0, 1, 0}
        Dim relaxed(7) As Double
        LindbladMath.QubitRelaxation(1.0, 0.0, 0.0, rho, 1.0, relaxed)
        Console.WriteLine("excited population: " & relaxed(6).ToString("F6", CultureInfo.InvariantCulture))
        Console.WriteLine("purity: " & LindbladMath.PurityOf(2, relaxed).ToString("F6", CultureInfo.InvariantCulture))
        Try
            LindbladMath.Destroy(17, New Double(599) {})
        Catch failure As LindbladException
            Console.WriteLine(failure.Kind.ToString() & ": " & failure.Field & ": " & failure.Reason)
        End Try
    End Sub
End Module
```

Run it with the library file named by the variable:

```sh
RICEMATH_LINDBLAD_LIB=/absolute/path/to/libricemath_lindblad_capi.so dotnet run
```

```text
excited population: 0.367879
purity: 0.534912
InvalidInput: d: is outside its range
```

## Errors

A call that the C library rejects throws `LindbladException`. A status code never comes back as a number.
`Kind` is `LindbladErrorKind.InvalidInput`, `NoValue`, `NullPointer`, `Panic` or `UnknownError`.
`Field` names the argument that failed. `Reason` tells why. Use `Try ... Catch failure As LindbladException`
and read `failure.Kind`, `failure.Field` and `failure.Reason`. The output arrays do not change.
A complex array with an odd length throws `ArgumentException` before the call.

## Results with a standard deviation

No function of this library returns a measured number with a standard deviation or a note.

## Array layout

A complex array holds real and imaginary parts in turn: `{re0, im0, re1, im1, ...}`.
Matrices are in row order. A matrix with `d*d` complex entries needs `2*d*d` array elements.
Visual Basic cannot use spans. Each method has an overload with arrays, a `Double` form and a `Single` form.
`Complex` and `Complex32` are structures with the fields `Re` and `Im`.
Large matrices need at least 16 MiB of stack. `LindbladMath.RunOnLargeStack` runs a function on a thread with 64 MiB.

## Function table

Each row names one method of `LindbladMath`. The sections below give its words, as on the page for C#.
The full signatures are on the page for C#.

| Function | Section |
| --- | --- |
| `LindbladRhs()` | [LindbladRhs](#lindbladrhs) |
| `Liouvillian()` | [Liouvillian](#liouvillian) |
| `EffectiveHamiltonian()` | [EffectiveHamiltonian](#effectivehamiltonian) |
| `Destroy()` | [Destroy](#destroy) |
| `Create()` | [Create](#create) |
| `NumberOperator()` | [NumberOperator](#numberoperator) |
| `ThermalState()` | [ThermalState](#thermalstate) |
| `CoherentKet()` | [CoherentKet](#coherentket) |
| `SpinZ()` | [SpinZ](#spinz) |
| `SpinRaise()` | [SpinRaise](#spinraise) |
| `SpinLower()` | [SpinLower](#spinlower) |
| `SpinX()` | [SpinX](#spinx) |
| `SpinY()` | [SpinY](#spiny) |
| `Expectation()` | [Expectation](#expectation) |
| `TraceOf()` | [TraceOf](#traceof) |
| `HermiticityDefect()` | [HermiticityDefect](#hermiticitydefect) |
| `PurityOf()` | [PurityOf](#purityof) |
| `HermitianEigenvalues()` | [HermitianEigenvalues](#hermitianeigenvalues) |
| `HermitianEigensystem()` | [HermitianEigensystem](#hermitianeigensystem) |
| `VonNeumannEntropy()` | [VonNeumannEntropy](#vonneumannentropy) |
| `TraceDistance()` | [TraceDistance](#tracedistance) |
| `StateFidelity()` | [StateFidelity](#statefidelity) |
| `ComplexExpm()` | [ComplexExpm](#complexexpm) |
| `Propagator()` | [Propagator](#propagator) |
| `EvolveExact()` | [EvolveExact](#evolveexact) |
| `EvolveRk4()` | [EvolveRk4](#evolverk4) |
| `EvolveRk4Driven()` | [EvolveRk4Driven](#evolverk4driven) |
| `EvolveAdaptive()` | [EvolveAdaptive](#evolveadaptive) |
| `SteadyState()` | [SteadyState](#steadystate) |
| `TwoTimeCorrelation()` | [TwoTimeCorrelation](#twotimecorrelation) |
| `CorrelationSeries()` | [CorrelationSeries](#correlationseries) |
| `QubitRelaxation()` | [QubitRelaxation](#qubitrelaxation) |
| `QubitThermalRelaxation()` | [QubitThermalRelaxation](#qubitthermalrelaxation) |
| `DrivenQubitSteadyState()` | [DrivenQubitSteadyState](#drivenqubitsteadystate) |
| `BlochVector()` | [BlochVector](#blochvector) |
| `BlochState()` | [BlochState](#blochstate) |
| `NormalizeKet()` | [NormalizeKet](#normalizeket) |
| `JumpProbabilities()` | [JumpProbabilities](#jumpprobabilities) |
| `ApplyJump()` | [ApplyJump](#applyjump) |
| `NoJumpEvolve()` | [NoJumpEvolve](#nojumpevolve) |
| `JumpTrajectory()` | [JumpTrajectory](#jumptrajectory) |

`Version()` returns the version of the C library as a `String`.

## Functions

### LindbladRhs

`LindbladMath.LindbladRhs(long d, ReadOnlySpan<double> h, ReadOnlySpan<double> jumps, ReadOnlySpan<double> rates, ReadOnlySpan<double> rho, Span<double> output, Span<double> work)`

**In plain words:** Tells you how fast each entry of a state changes right now. Use it when you write your own time-step loop.

### Liouvillian

`LindbladMath.Liouvillian(long d, ReadOnlySpan<double> h, ReadOnlySpan<double> jumps, ReadOnlySpan<double> rates, Span<double> output, Span<double> work)`

**In plain words:** Builds one big matrix that does the same job as the rule above. Use it when you want to study the rule with linear algebra.

### EffectiveHamiltonian

`LindbladMath.EffectiveHamiltonian(long d, ReadOnlySpan<double> h, ReadOnlySpan<double> jumps, ReadOnlySpan<double> rates, Span<double> output)`

**In plain words:** Gives the energy matrix with the losses added as a decay. Use it for quantum jump work.

### Destroy

`LindbladMath.Destroy(long d, Span<double> output)`

**In plain words:** Builds the matrix that removes one quantum from a mode. Use it as a loss channel or to build other operators.

### Create

`LindbladMath.Create(long d, Span<double> output)`

**In plain words:** Builds the matrix that adds one quantum to a mode. Use it with `destroy` to build drive terms.

### NumberOperator

`LindbladMath.NumberOperator(long d, Span<double> output)`

**In plain words:** Builds the matrix that counts the quanta. Use it to read the mean number of quanta with `expectation`.

### ThermalState

`LindbladMath.ThermalState(long d, double nbar, Span<double> output)`

**In plain words:** Builds the state of a mode in heat balance. Use it as a start state, or to compare with a steady state.

### CoherentKet

`LindbladMath.CoherentKet(long d, Complex alpha, Span<double> output)`

**In plain words:** Builds the state of a mode that acts most like a classical wave. Use it as a start state.

### SpinZ

`LindbladMath.SpinZ(long d, Span<double> output)`

**In plain words:** Builds the spin matrix for the z direction, for spin j = (d-1)/2. Use it as an energy term in a magnetic field.

### SpinRaise

`LindbladMath.SpinRaise(long d, Span<double> output)`

**In plain words:** Builds the spin matrix that raises the spin value by one step. Use it to build `spin_x` and `spin_y`, or as a drive.

### SpinLower

`LindbladMath.SpinLower(long d, Span<double> output)`

**In plain words:** Builds the spin matrix that lowers the spin value by one step. Use it as a loss channel for a spin.

### SpinX

`LindbladMath.SpinX(long d, Span<double> output)`

**In plain words:** Builds the spin matrix for the x direction. Use it as a drive term.

### SpinY

`LindbladMath.SpinY(long d, Span<double> output)`

**In plain words:** Builds the spin matrix for the y direction. Use it as a drive term.

### Expectation

`LindbladMath.Expectation(long d, ReadOnlySpan<double> op, ReadOnlySpan<double> rho)`

**In plain words:** Tells you the average value that a measurement gives on a state. Use it to read out a number such as the mean energy.

### TraceOf

`LindbladMath.TraceOf(long d, ReadOnlySpan<double> a)`

**In plain words:** Tells you the total of the diagonal. Use it to check that a state still has total 1.

### HermiticityDefect

`LindbladMath.HermiticityDefect(long d, ReadOnlySpan<double> a)`

**In plain words:** Tells you how far a matrix is from being Hermitian. Use it to find rounding damage in a state.

### PurityOf

`LindbladMath.PurityOf(long d, ReadOnlySpan<double> rho)`

**In plain words:** Tells you if a state is pure or mixed. 1 means pure; a lower number means more mixed.

### HermitianEigenvalues

`LindbladMath.HermitianEigenvalues(long d, ReadOnlySpan<double> a, Span<double> output, Span<double> work)`

**In plain words:** Gives the basic energy-like numbers of a Hermitian matrix, smallest first. Use it to see the spectrum.

### HermitianEigensystem

`LindbladMath.HermitianEigensystem(long d, ReadOnlySpan<double> a, Span<double> work, Span<double> values, Span<double> vectors)`

**In plain words:** Gives the eigenvalues and the matching eigenvectors of a Hermitian matrix. Use it when you need the directions too.

### VonNeumannEntropy

`LindbladMath.VonNeumannEntropy(long d, ReadOnlySpan<double> rho, Span<double> work)`

**In plain words:** Tells you how mixed a state is, in one number. 0 means pure; larger means more mixed.

### TraceDistance

`LindbladMath.TraceDistance(long d, ReadOnlySpan<double> rho, ReadOnlySpan<double> sigma, Span<double> work)`

**In plain words:** Tells you how well you can tell two states apart. 0 means equal; 1 means fully different.

### StateFidelity

`LindbladMath.StateFidelity(long d, ReadOnlySpan<double> rho, ReadOnlySpan<double> sigma, Span<double> work)`

**In plain words:** Tells you how close two states are. 1 means equal; 0 means fully different.

### ComplexExpm

`LindbladMath.ComplexExpm(long n, ReadOnlySpan<double> a, double t, Span<double> output, Span<double> work)`

**In plain words:** Computes e to the power of a matrix times a number. Use it for exact evolution or for your own linear systems.

### Propagator

`LindbladMath.Propagator(long d, ReadOnlySpan<double> h, ReadOnlySpan<double> jumps, ReadOnlySpan<double> rates, double t, Span<double> output, Span<double> work)`

**In plain words:** Builds the matrix that moves any state forward by a time t. Use it when you move many states by the same time.

### EvolveExact

`LindbladMath.EvolveExact(long d, ReadOnlySpan<double> h, ReadOnlySpan<double> jumps, ReadOnlySpan<double> rates, ReadOnlySpan<double> rho0, double t, Span<double> output, Span<double> work)`

**In plain words:** Gives the state after a time t, with no step error. Use it for small systems when you want the best answer.

### EvolveRk4

`LindbladMath.EvolveRk4(long d, ReadOnlySpan<double> h, ReadOnlySpan<double> jumps, ReadOnlySpan<double> rates, ReadOnlySpan<double> rho0, double t, long steps, Span<double> output, Span<double> work)`

**In plain words:** Gives the state after a time t, by a fixed number of equal steps. Use it when you want a fast, simple answer and know the step size is small enough.

### EvolveRk4Driven

`LindbladMath.EvolveRk4Driven(long d, ReadOnlySpan<double> h, ReadOnlySpan<double> jumps, ReadOnlySpan<double> rates, ReadOnlySpan<double> h1, double omega, ReadOnlySpan<double> rho0, double t, long steps, Span<double> output, Span<double> work)`

**In plain words:** Does the same as `evolve_rk4`, but the energy changes with a cosine drive. Use it for a system under a periodic field.

### EvolveAdaptive

`LindbladMath.EvolveAdaptive(long d, ReadOnlySpan<double> h, ReadOnlySpan<double> jumps, ReadOnlySpan<double> rates, ReadOnlySpan<double> rho0, double t, double tol, Span<double> output, Span<double> work)`

**In plain words:** Gives the state after a time t, and picks the step size for you to meet an error limit. Use it when you do not know a good step size.

### SteadyState

`LindbladMath.SteadyState(long d, ReadOnlySpan<double> h, ReadOnlySpan<double> jumps, ReadOnlySpan<double> rates, Span<double> output, Span<double> work)`

**In plain words:** Tells you the state that the system reaches after a long time. Use it to see the end point without a time loop.

### TwoTimeCorrelation

`LindbladMath.TwoTimeCorrelation(long d, ReadOnlySpan<double> h, ReadOnlySpan<double> jumps, ReadOnlySpan<double> rates, ReadOnlySpan<double> a, ReadOnlySpan<double> b, ReadOnlySpan<double> rho, double tau, Span<double> work)`

**In plain words:** Tells you how a measurement now relates to a measurement after a delay. Use it for spectra and decay times.

### CorrelationSeries

`LindbladMath.CorrelationSeries(long d, ReadOnlySpan<double> h, ReadOnlySpan<double> jumps, ReadOnlySpan<double> rates, ReadOnlySpan<double> a, ReadOnlySpan<double> b, ReadOnlySpan<double> rho, double dtau, Span<double> output, Span<double> work)`

**In plain words:** Does the same for many equally spaced delays. Use it to draw a whole curve.

### QubitRelaxation

`LindbladMath.QubitRelaxation(double gamma1, double gammaPhi, double omega, ReadOnlySpan<double> rho0, double t, Span<double> output)`

**In plain words:** Tells you how a free qubit decays and loses its phase over time.

### QubitThermalRelaxation

`LindbladMath.QubitThermalRelaxation(double gamma1, double nbar, double gammaPhi, double omega, ReadOnlySpan<double> rho0, double t, Span<double> output)`

**In plain words:** Tells you how a qubit in a warm bath moves to heat balance.

### DrivenQubitSteadyState

`LindbladMath.DrivenQubitSteadyState(double omegaRabi, double detuning, double gamma1, double gammaPhi, Span<double> output)`

**In plain words:** Tells you the state that a qubit reaches under a steady drive with loss.

### BlochVector

`LindbladMath.BlochVector(ReadOnlySpan<double> rho, Span<double> output)`

**In plain words:** Turns a qubit state into three coordinates on a ball. Use it to draw the state.

### BlochState

`LindbladMath.BlochState(double x, double y, double z, Span<double> output)`

**In plain words:** Turns three ball coordinates into a qubit state. It is the reverse of `bloch_vector`.

### NormalizeKet

`LindbladMath.NormalizeKet(long d, ReadOnlySpan<double> psi, Span<double> output)`

**In plain words:** Scales a state vector so its length is 1.

### JumpProbabilities

`LindbladMath.JumpProbabilities(long d, ReadOnlySpan<double> h, ReadOnlySpan<double> jumps, ReadOnlySpan<double> rates, ReadOnlySpan<double> psi, Span<double> output)`

**In plain words:** Tells you how likely each loss channel is to fire now.

### ApplyJump

`LindbladMath.ApplyJump(long d, ReadOnlySpan<double> h, ReadOnlySpan<double> jumps, ReadOnlySpan<double> rates, long which, ReadOnlySpan<double> psi, Span<double> output)`

**In plain words:** Gives the state right after one loss channel fired.

### NoJumpEvolve

`LindbladMath.NoJumpEvolve(long d, ReadOnlySpan<double> h, ReadOnlySpan<double> jumps, ReadOnlySpan<double> rates, ReadOnlySpan<double> psi, double t, Span<double> output, Span<double> work)`

**In plain words:** Tells you how a state evolves while no jump happens, and how likely that is.

### JumpTrajectory

`LindbladMath.JumpTrajectory(long d, ReadOnlySpan<double> h, ReadOnlySpan<double> jumps, ReadOnlySpan<double> rates, ReadOnlySpan<double> psi0, double t, ReadOnlySpan<double> uniforms, Span<double> output, Span<double> work)`

**In plain words:** Follows one random history of the system up to time t. You give the random numbers.

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-lindblad/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-lindblad/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
