# C# and .NET Lindblad library

**Languages:** [Rust](https://github.com/ricemath/ricemath-lindblad/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-lindblad/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-lindblad/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-lindblad/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-lindblad/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-lindblad/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-lindblad/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-lindblad/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-lindblad/blob/main/cobol/README.md)

This library follows small quantum systems that exchange energy with their surroundings.
It evolves density matrices, finds steady states, and simulates quantum jumps.
It uses dense matrices with up to 16 levels. The matrix exponential accepts up to 256 rows.
All formulas use `hbar = 1`. Choose a time unit; rates and angular frequencies use its inverse.

## Install

Use .NET 10 or later. The package `RiceMath.Lindblad` is not on NuGet yet.

Until then, build it from the source. Run these steps in a checkout of the repository:

```sh
cargo build --release -p ricemath-lindblad-capi
dotnet build csharp/src/RiceMath.Lindblad.csproj
dotnet add reference csharp/src/RiceMath.Lindblad.csproj
```

Run the `dotnet add reference` command in the folder of your own project. Then set the environment variable
`RICEMATH_LINDBLAD_LIB` to the full path of the C library file that `cargo build` made in `target/release/`.

When the package is on NuGet, this command installs it:

```sh
dotnet add package RiceMath.Lindblad
```

The package will hold the C library `ricemath_lindblad_capi` for these platforms: `linux-x64`, `linux-arm64`,
`osx-x64`, `osx-arm64` and `win-x64`. It will have no library for `win-arm64`: the release does not build that
platform. On a platform that is not in the list, build the library as above and set `RICEMATH_LINDBLAD_LIB`.

The assembly looks for the C library in this order:

1. The file named by the environment variable `RICEMATH_LINDBLAD_LIB`.
2. The library that ships in the package, in `runtimes/<platform>/native/`, or next to your program.
3. The system search path.

The file is `libricemath_lindblad_capi.so` on Linux, `libricemath_lindblad_capi.dylib` on macOS and
`ricemath_lindblad_capi.dll` on Windows. When none is found, the error message names the variable and the file.

Source code is at https://github.com/ricemath/ricemath-lindblad/tree/main/csharp .

## Quick start

Save this as `Program.cs`. It lets an excited qubit decay for one time unit at rate one.

```csharp
using System.Globalization;
using RiceMath.Lindblad;

double[] rho = { 0, 0, 0, 0, 0, 0, 1, 0 };
double[] relaxed = new double[8];
LindbladMath.QubitRelaxation(1.0, 0.0, 0.0, rho, 1.0, relaxed);
Console.WriteLine(string.Create(CultureInfo.InvariantCulture, $"excited population: {relaxed[6]:F6}"));
Console.WriteLine(string.Create(CultureInfo.InvariantCulture, $"purity: {LindbladMath.PurityOf(2, relaxed):F6}"));
```

Run it with the library file named by the variable:

```sh
RICEMATH_LINDBLAD_LIB=/absolute/path/to/libricemath_lindblad_capi.so dotnet run
```

```text
excited population: 0.367879
purity: 0.534912
```

### F#

```fsharp
open RiceMath.Lindblad

let rho = [| 0.0; 0.0; 0.0; 0.0; 0.0; 0.0; 1.0; 0.0 |]
let relaxed : float[] = Array.zeroCreate 8
LindbladMath.QubitRelaxation(1.0, 0.0, 0.0, rho, 1.0, relaxed)
printfn "excited population: %.6f" relaxed.[6]
```

### Visual Basic

Visual Basic cannot use spans. Every method that takes a span has an overload that takes arrays.

```vb
Imports RiceMath.Lindblad

Module Example
    Sub Main()
        Dim rho As Double() = {0, 0, 0, 0, 0, 0, 1, 0}
        Dim relaxed(7) As Double
        LindbladMath.QubitRelaxation(1.0, 0.0, 0.0, rho, 1.0, relaxed)
        Console.WriteLine("excited population: " & relaxed(6).ToString("F6", Globalization.CultureInfo.InvariantCulture))
    End Sub
End Module
```

## Errors

A call that the C library rejects throws `LindbladException`. A status code never comes back as a number.
`Kind` is `LindbladErrorKind.InvalidInput`, `NoValue`, `NullPointer`, `Panic` or `UnknownError`.
`Field` and `Reason` explain the error. The other properties copy the C detail: `Code`, `Set`, `Expected`,
`Found`, `Index`, `ExpectedValue` and `FoundValue`. The bits 1, 2, 4, 8 and 16 of `Set` mark which of the
five numeric fields are present, in that order. The program does not stop, and the output arrays do not change.
A complex array with an odd length throws `ArgumentException` before the call.

```csharp
try
{
    LindbladMath.Destroy(17, new double[600]);
}
catch (LindbladException error)
{
    Console.WriteLine($"{error.Kind}: {error.Field}: {error.Reason}");
}
```

```text
InvalidInput: d: is outside its range
```

## Array layout and memory

A complex array holds real and imaginary parts in turn: `{re0, im0, re1, im1, ...}`.
Matrices are in row order. A matrix with `d*d` complex entries needs `2*d*d` array elements.
Jump matrices are consecutive blocks of `d*d` entries. Rates are real arrays.
The `d`, `h`, `jumps`, and `rates` arguments together describe a model:
`h` is the Hermitian Hamiltonian, `jumps` holds the loss operators, and `rates` holds their
nonnegative rates in inverse time. A Hamiltonian has units of inverse time.

Each method has a `double` form and an overload with `float` arguments and arrays.
`Complex` and `Complex32` are record structs for double and float complex numbers.
Sizes and counts use `long`. Array lengths go to C by themselves.
`output`, `values`, and `vectors` are result arrays that you own. `work` is scratch space that you own.
Input and result arguments are spans (`ReadOnlySpan<double>` and `Span<double>`, or the `float` forms),
and each of them also has an overload with arrays, for F# and Visual Basic.
The library keeps no memory after a call. Methods can run on different threads with separate arrays.
Do not change a shared array during a call.
Large matrices need at least 16 MiB of stack. `LindbladMath.RunOnLargeStack` runs a function on a thread with 64 MiB.

## Functions

The signatures below show the `double` form. Use `float` in place of `double`, and `Complex32` in place of
`Complex`, for the single precision overload. Inputs, units and results follow each signature.
Each `work` size below counts complex entries; give twice that many array elements.
Write `n = d*d` (or `n = rows*rows` for `ComplexExpm`).

### LindbladRhs

`LindbladRhs(long d, ReadOnlySpan<double> h, ReadOnlySpan<double> jumps, ReadOnlySpan<double> rates, ReadOnlySpan<double> rho, Span<double> output, Span<double> work)` returns `void`.

**In plain words:** Tells you how fast each entry of a state changes right now. Use it when you write your own time-step loop.

**Inputs:**
- `d`, `h`, `jumps`, `rates`: the model inputs described above
- `rho`: the state, `d*d` complex numbers, trace 1 in normal use, all finite
- `output`: room for `d*d` results
- `work`: scratch space of complex numbers (see the scratch size below)

**Result:** `output` holds the rate of change of `rho`, per unit time.

**It fails when:** An input has a NaN or infinite entry, or `output` or `work` is too short.

**Method:** It adds the energy term and one loss term for each jump matrix.

**Scratch:** at least `2*n` complex entries.

### Liouvillian

`Liouvillian(long d, ReadOnlySpan<double> h, ReadOnlySpan<double> jumps, ReadOnlySpan<double> rates, Span<double> output, Span<double> work)` returns `void`.

**In plain words:** Builds one big matrix that does the same job as the rule above. Use it when you want to study the rule with linear algebra.

**Inputs:**
- `d`, `h`, `jumps`, `rates`: the model inputs described above
- `output`: room for `d^2 * d^2` complex numbers
- `work`: scratch space

**Result:** The Liouvillian matrix, row by row, for the row-by-row layout of the state.

**It fails when:** `output` or `work` is too short.

**Method:** It sums the Kronecker products (see Words to know) of the energy and jump matrices.

**Scratch:** at least `n` complex entries.

### EffectiveHamiltonian

`EffectiveHamiltonian(long d, ReadOnlySpan<double> h, ReadOnlySpan<double> jumps, ReadOnlySpan<double> rates, Span<double> output)` returns `void`.

**In plain words:** Gives the energy matrix with the losses added as a decay. Use it for quantum jump work.

**Inputs:**
- `d`, `h`, `jumps`, `rates`: the model inputs described above
- `output`: room for `d*d` complex numbers

**Result:** The effective energy matrix (not Hermitian when a rate is above 0).

**It fails when:** `output` is too short.

**Method:** It subtracts half of i times each rate times jump-dagger-jump from the energy matrix.

### Destroy

`Destroy(long d, Span<double> output)` returns `void`.

**In plain words:** Builds the matrix that removes one quantum from a mode. Use it as a loss channel or to build other operators.

**Inputs:**
- `d`: matrix size (a count, no unit), a whole number from 1 to 16
- `output`: room for `d*d` complex numbers

**Result:** `output` holds the matrix, row by row.

**It fails when:** `d` is 0 or above 16, or `output` is too short.

**Method:** It puts the square root of n on the line just above the diagonal.

### Create

`Create(long d, Span<double> output)` returns `void`.

**In plain words:** Builds the matrix that adds one quantum to a mode. Use it with `destroy` to build drive terms.

**Inputs:**
- `d`: matrix size (a count, no unit), a whole number from 1 to 16
- `output`: room for `d*d` complex numbers

**Result:** `output` holds the matrix, row by row.

**It fails when:** `d` is 0 or above 16, or `output` is too short.

**Method:** It puts the square root of n on the line just below the diagonal.

### NumberOperator

`NumberOperator(long d, Span<double> output)` returns `void`.

**In plain words:** Builds the matrix that counts the quanta. Use it to read the mean number of quanta with `expectation`.

**Inputs:**
- `d`: matrix size (a count, no unit), a whole number from 1 to 16
- `output`: room for `d*d` complex numbers

**Result:** `output` holds the matrix, row by row.

**It fails when:** `d` is 0 or above 16, or `output` is too short.

**Method:** It puts 0, 1, 2 and so on on the diagonal.

### ThermalState

`ThermalState(long d, double nbar, Span<double> output)` returns `void`.

**In plain words:** Builds the state of a mode in heat balance. Use it as a start state, or to compare with a steady state.

**Inputs:**
- `d`: matrix size (a count, no unit), a whole number from 1 to 16
- `nbar`: the mean number of quanta (no unit), finite, at least 0
- `output`: room for `d*d` complex numbers

**Result:** `output` holds a diagonal matrix with trace 1.

**It fails when:** `d` is 0 or above 16, `nbar` is negative or not finite, or `output` is too short.

**Method:** It uses weights q^n with q = nbar/(1+nbar) and scales them to sum 1.

### CoherentKet

`CoherentKet(long d, Complex alpha, Span<double> output)` returns `void`.

**In plain words:** Builds the state of a mode that acts most like a classical wave. Use it as a start state.

**Inputs:**
- `d`: matrix size (a count, no unit), a whole number from 1 to 16
- `alpha`: a complex number, finite, with size at most 64
- `output`: room for `d` complex numbers

**Result:** `output` holds a vector with length 1.

**It fails when:** `d` is 0 or above 16, `alpha` is not finite or larger than 64, or `output` is too short.

**Method:** It uses alpha^n / sqrt(n!) and scales the vector to length 1 over the `d` levels.

### SpinZ

`SpinZ(long d, Span<double> output)` returns `void`.

**In plain words:** Builds the spin matrix for the z direction, for spin j = (d-1)/2. Use it as an energy term in a magnetic field.

**Inputs:**
- `d`: matrix size (a count, no unit), a whole number from 1 to 16
- `output`: room for `d*d` complex numbers

**Result:** `output` holds the matrix, row by row.

**It fails when:** `d` is 0 or above 16, or `output` is too short.

**Method:** It puts the values from -j to +j on the diagonal.

### SpinRaise

`SpinRaise(long d, Span<double> output)` returns `void`.

**In plain words:** Builds the spin matrix that raises the spin value by one step. Use it to build `spin_x` and `spin_y`, or as a drive.

**Inputs:**
- `d`: matrix size (a count, no unit), a whole number from 1 to 16
- `output`: room for `d*d` complex numbers

**Result:** `output` holds the matrix, row by row.

**It fails when:** `d` is 0 or above 16, or `output` is too short.

**Method:** It fills the line below the diagonal with sqrt((k+1)(d-1-k)).

### SpinLower

`SpinLower(long d, Span<double> output)` returns `void`.

**In plain words:** Builds the spin matrix that lowers the spin value by one step. Use it as a loss channel for a spin.

**Inputs:**
- `d`: matrix size (a count, no unit), a whole number from 1 to 16
- `output`: room for `d*d` complex numbers

**Result:** `output` holds the matrix, row by row.

**It fails when:** `d` is 0 or above 16, or `output` is too short.

**Method:** It is the transpose of `spin_raise`.

### SpinX

`SpinX(long d, Span<double> output)` returns `void`.

**In plain words:** Builds the spin matrix for the x direction. Use it as a drive term.

**Inputs:**
- `d`: matrix size (a count, no unit), a whole number from 1 to 16
- `output`: room for `d*d` complex numbers

**Result:** `output` holds the matrix, row by row.

**It fails when:** `d` is 0 or above 16, or `output` is too short.

**Method:** It is half of the sum of `spin_raise` and `spin_lower`.

### SpinY

`SpinY(long d, Span<double> output)` returns `void`.

**In plain words:** Builds the spin matrix for the y direction. Use it as a drive term.

**Inputs:**
- `d`: matrix size (a count, no unit), a whole number from 1 to 16
- `output`: room for `d*d` complex numbers

**Result:** `output` holds the matrix, row by row.

**It fails when:** `d` is 0 or above 16, or `output` is too short.

**Method:** It is the difference of `spin_raise` and `spin_lower`, divided by 2i.

### Expectation

`Expectation(long d, ReadOnlySpan<double> op, ReadOnlySpan<double> rho)` returns `Complex`.

**In plain words:** Tells you the average value that a measurement gives on a state. Use it to read out a number such as the mean energy.

**Inputs:**
- `d`: matrix size (a count, no unit), a whole number from 1 to 16
- `op`: the measurement matrix, `d*d` complex numbers
- `rho`: the state, `d*d` complex numbers

**Result:** One complex number, Tr(op rho). For a Hermitian `op` the imaginary part is near 0.

**It fails when:** `d` is 0 or above 16, or an entry is NaN or infinite.

**Method:** It sums op[i][j] times rho[j][i].

### TraceOf

`TraceOf(long d, ReadOnlySpan<double> a)` returns `Complex`.

**In plain words:** Tells you the total of the diagonal. Use it to check that a state still has total 1.

**Inputs:**
- `d`: matrix size (a count, no unit), a whole number from 1 to 16
- `a`: a matrix, `d*d` complex numbers

**Result:** One complex number.

**It fails when:** `d` is 0 or above 16, or an entry is NaN or infinite.

**Method:** It sums the diagonal.

### HermiticityDefect

`HermiticityDefect(long d, ReadOnlySpan<double> a)` returns `double`.

**In plain words:** Tells you how far a matrix is from being Hermitian. Use it to find rounding damage in a state.

**Inputs:**
- `d`: matrix size (a count, no unit), a whole number from 1 to 16
- `a`: a matrix, `d*d` complex numbers

**Result:** A real number at least 0; 0 means Hermitian.

**It fails when:** `d` is 0 or above 16, or an entry is NaN or infinite.

**Method:** It takes the largest size of a[i][j] minus the conjugate of a[j][i].

### PurityOf

`PurityOf(long d, ReadOnlySpan<double> rho)` returns `double`.

**In plain words:** Tells you if a state is pure or mixed. 1 means pure; a lower number means more mixed.

**Inputs:**
- `d`: matrix size (a count, no unit), a whole number from 1 to 16
- `rho`: the state, `d*d` complex numbers

**Result:** A real number, 1/d to 1 for a true state.

**It fails when:** `d` is 0 or above 16, or an entry is NaN or infinite.

**Method:** It sums rho[i][j] times rho[j][i] and takes the real part.

### HermitianEigenvalues

`HermitianEigenvalues(long d, ReadOnlySpan<double> a, Span<double> output, Span<double> work)` returns `void`.

**In plain words:** Gives the basic energy-like numbers of a Hermitian matrix, smallest first. Use it to see the spectrum.

**Inputs:**
- `d`: matrix size (a count, no unit), a whole number from 1 to 16
- `a`: a Hermitian matrix, `d*d` complex numbers
- `output`: room for `d` real numbers
- `work`: scratch space of `d*d` complex numbers

**Result:** `output` holds the eigenvalues in rising order.

**It fails when:** `d` is 0 or above 16; `a` is not Hermitian or has a NaN or infinite entry; a slice is too short; the method does not converge.

**Method:** It uses the cyclic Jacobi method with at most 64 sweeps.

**Scratch:** at least `n` complex entries.

### HermitianEigensystem

`HermitianEigensystem(long d, ReadOnlySpan<double> a, Span<double> work, Span<double> values, Span<double> vectors)` returns `void`.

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

**Scratch:** at least `n` complex entries.

### VonNeumannEntropy

`VonNeumannEntropy(long d, ReadOnlySpan<double> rho, Span<double> work)` returns `double`.

**In plain words:** Tells you how mixed a state is, in one number. 0 means pure; larger means more mixed.

**Inputs:**
- `d`: matrix size (a count, no unit), a whole number from 1 to 16
- `rho`: the state, Hermitian, `d*d` complex numbers
- `work`: scratch space of `d*d + d` complex numbers

**Result:** A real number from 0 to ln(d), in natural units.

**It fails when:** `d` is 0 or above 16; `rho` is not Hermitian or has a NaN or infinite entry; `work` is too short; the method does not converge.

**Method:** It finds the eigenvalues and sums minus lambda times ln(lambda).

**Scratch:** at least `n+d` complex entries.

### TraceDistance

`TraceDistance(long d, ReadOnlySpan<double> rho, ReadOnlySpan<double> sigma, Span<double> work)` returns `double`.

**In plain words:** Tells you how well you can tell two states apart. 0 means equal; 1 means fully different.

**Inputs:**
- `d`: matrix size (a count, no unit), a whole number from 1 to 16
- `rho`, `sigma`: two Hermitian states, `d*d` complex numbers each
- `work`: scratch space of `d*d + d` complex numbers

**Result:** A real number from 0 to 1 for true states.

**It fails when:** `d` is 0 or above 16; an input is not Hermitian or has a NaN or infinite entry; `work` is too short; the method does not converge.

**Method:** It takes half of the sum of the sizes of the eigenvalues of rho minus sigma.

**Scratch:** at least `n+d` complex entries.

### StateFidelity

`StateFidelity(long d, ReadOnlySpan<double> rho, ReadOnlySpan<double> sigma, Span<double> work)` returns `double`.

**In plain words:** Tells you how close two states are. 1 means equal; 0 means fully different.

**Inputs:**
- `d`: matrix size (a count, no unit), a whole number from 1 to 16
- `rho`, `sigma`: two Hermitian states, `d*d` complex numbers each
- `work`: scratch space of `4*d*d` complex numbers

**Result:** A real number from 0 to 1 for true states (the squared Uhlmann fidelity).

**It fails when:** `d` is 0 or above 16; an input is not Hermitian or has a NaN or infinite entry; `work` is too short; the method does not converge.

**Method:** It computes the square of the sum of the square roots of the eigenvalues of sqrt(rho) sigma sqrt(rho).

**Scratch:** at least `4*n` complex entries.

### ComplexExpm

`ComplexExpm(long n, ReadOnlySpan<double> a, double t, Span<double> output, Span<double> work)` returns `void`.

**In plain words:** Computes e to the power of a matrix times a number. Use it for exact evolution or for your own linear systems.

**Inputs:**
- `n`: matrix size, a whole number from 1 to 256
- `a`: a matrix, `n*n` complex numbers, all finite
- `t`: a real number, finite, any sign
- `output`: room for `n*n` complex numbers
- `work`: scratch space (see the scratch size below)

**Result:** `output` holds exp(t a).

**It fails when:** `n` is 0 or above 256; `a` or `t` is not finite; a slice is too short; the size of t a or of the result overflows.

**Method:** It scales the matrix down, sums a Taylor polynomial and squares the result back.

**Scratch:** at least `2*n` complex entries.

### Propagator

`Propagator(long d, ReadOnlySpan<double> h, ReadOnlySpan<double> jumps, ReadOnlySpan<double> rates, double t, Span<double> output, Span<double> work)` returns `void`.

**In plain words:** Builds the matrix that moves any state forward by a time t. Use it when you move many states by the same time.

**Inputs:**
- `d`, `h`, `jumps`, `rates`: the model inputs described above
- `t`: time, finite, any sign
- `output`: room for `d^2 * d^2` complex numbers
- `work`: scratch space

**Result:** The matrix exp(S t) of the Liouvillian S.

**It fails when:** `t` is not finite; a slice is too short; the result overflows.

**Method:** It takes the matrix exponential of the Liouvillian times t.

**Scratch:** at least `3*n*n` complex entries.

### EvolveExact

`EvolveExact(long d, ReadOnlySpan<double> h, ReadOnlySpan<double> jumps, ReadOnlySpan<double> rates, ReadOnlySpan<double> rho0, double t, Span<double> output, Span<double> work)` returns `void`.

**In plain words:** Gives the state after a time t, with no step error. Use it for small systems when you want the best answer.

**Inputs:**
- `d`, `h`, `jumps`, `rates`: the model inputs described above
- `rho0`: the start state, `d*d` complex numbers, all finite
- `t`: time, finite, any sign
- `output`: room for `d*d` complex numbers
- `work`: scratch space

**Result:** `output` holds the state at time t.

**It fails when:** `rho0` or `t` is not finite; a slice is too short; the result overflows.

**Method:** It applies the propagator to the start state.

**Scratch:** at least `4*n*n` complex entries.

### EvolveRk4

`EvolveRk4(long d, ReadOnlySpan<double> h, ReadOnlySpan<double> jumps, ReadOnlySpan<double> rates, ReadOnlySpan<double> rho0, double t, long steps, Span<double> output, Span<double> work)` returns `void`.

**In plain words:** Gives the state after a time t, by a fixed number of equal steps. Use it when you want a fast, simple answer and know the step size is small enough.

**Inputs:**
- `d`, `h`, `jumps`, `rates`: the model inputs described above
- `rho0`: the start state, `d*d` complex numbers
- `t`: time, finite
- `steps`: number of steps, a whole number from 1 to 1048576
- `output`: room for `d*d` complex numbers
- `work`: scratch space of `5*d*d` complex numbers

**Result:** `output` holds the state at time t.

**It fails when:** `rho0` or `t` is not finite; `steps` is 0 or above 1048576; a slice is too short.

**Method:** It uses the classical fourth-order Runge-Kutta method.

**Scratch:** at least `5*n` complex entries.

### EvolveRk4Driven

`EvolveRk4Driven(long d, ReadOnlySpan<double> h, ReadOnlySpan<double> jumps, ReadOnlySpan<double> rates, ReadOnlySpan<double> h1, double omega, ReadOnlySpan<double> rho0, double t, long steps, Span<double> output, Span<double> work)` returns `void`.

**In plain words:** Does the same as `evolve_rk4`, but the energy changes with a cosine drive. Use it for a system under a periodic field.

**Inputs:**
- `d`, `h`, `jumps`, `rates`: the model inputs described above
- `h1`: the drive matrix, Hermitian, `d*d` complex numbers, same unit as `h`
- `omega`: drive angular frequency, rad per unit time, finite, any sign
- `rho0`: the start state, `d*d` complex numbers
- `t`: time, finite
- `steps`: whole number from 1 to 1048576
- `output`: room for `d*d` complex numbers
- `work`: scratch space of `5*d*d` complex numbers

**Result:** `output` holds the state at time t.

**It fails when:** `h1` is not Hermitian; `omega`, `rho0` or `t` is not finite; `steps` is out of range; a slice is too short.

**Method:** It uses the fourth-order Runge-Kutta method with the energy H + cos(omega s) H1.

**Scratch:** at least `5*n` complex entries.

### EvolveAdaptive

`EvolveAdaptive(long d, ReadOnlySpan<double> h, ReadOnlySpan<double> jumps, ReadOnlySpan<double> rates, ReadOnlySpan<double> rho0, double t, double tol, Span<double> output, Span<double> work)` returns `long`.

**In plain words:** Gives the state after a time t, and picks the step size for you to meet an error limit. Use it when you do not know a good step size.

**Inputs:**
- `d`, `h`, `jumps`, `rates`: the model inputs described above
- `rho0`: the start state, `d*d` complex numbers
- `t`: time, finite, at least 0
- `tol`: the error limit, relative, finite, from 64 times the machine precision to 1/16
- `output`: room for `d*d` complex numbers
- `work`: scratch space

**Result:** `output` holds the state at time t. The function returns the number of accepted steps.

**It fails when:** `t` is negative; `tol` is out of range; `rho0` is not finite; a slice is too short; the method needs more than 100000 attempts.

**Method:** It uses the Dormand-Prince 5(4) pair and changes the step size from the error estimate.

**Scratch:** at least `12*n` complex entries.

### SteadyState

`SteadyState(long d, ReadOnlySpan<double> h, ReadOnlySpan<double> jumps, ReadOnlySpan<double> rates, Span<double> output, Span<double> work)` returns `void`.

**In plain words:** Tells you the state that the system reaches after a long time. Use it to see the end point without a time loop.

**Inputs:**
- `d`, `h`, `jumps`, `rates`: the model inputs described above
- `output`: room for `d*d` complex numbers
- `work`: scratch space

**Result:** `output` holds the steady state, with trace 1.

**It fails when:** A slice is too short, or the steady state is not unique (for example a model with no loss).

**Method:** It solves the Liouvillian equation with the trace row by Gaussian elimination.

**Scratch:** at least `n*n+n` complex entries.

### TwoTimeCorrelation

`TwoTimeCorrelation(long d, ReadOnlySpan<double> h, ReadOnlySpan<double> jumps, ReadOnlySpan<double> rates, ReadOnlySpan<double> a, ReadOnlySpan<double> b, ReadOnlySpan<double> rho, double tau, Span<double> work)` returns `Complex`.

**In plain words:** Tells you how a measurement now relates to a measurement after a delay. Use it for spectra and decay times.

**Inputs:**
- `d`, `h`, `jumps`, `rates`: the model inputs described above
- `a`, `b`: two measurement matrices, `d*d` complex numbers each
- `rho`: the state, `d*d` complex numbers
- `tau`: the delay, finite, at least 0
- `work`: scratch space of `4*d^4 + 2*d^2` complex numbers

**Result:** One complex number, C(tau).

**It fails when:** An input is not finite; `tau` is negative; `work` is too short; the exponential overflows.

**Method:** It uses the quantum regression rule with the propagator.

**Scratch:** at least `4*n*n+2*n` complex entries.

### CorrelationSeries

`CorrelationSeries(long d, ReadOnlySpan<double> h, ReadOnlySpan<double> jumps, ReadOnlySpan<double> rates, ReadOnlySpan<double> a, ReadOnlySpan<double> b, ReadOnlySpan<double> rho, double dtau, Span<double> output, Span<double> work)` returns `void`.

**In plain words:** Does the same for many equally spaced delays. Use it to draw a whole curve.

**Inputs:**
- `d`, `h`, `jumps`, `rates`: the model inputs described above
- `a`, `b`: two measurement matrices, `d*d` complex numbers each
- `rho`: the state, `d*d` complex numbers
- `dtau`: the gap between delays, finite, at least 0
- `output`: room for one complex number for each delay; it must hold at least 1
- `work`: scratch space of `4*d^4 + 2*d^2` complex numbers

**Result:** `out[m]` holds C(m times dtau).

**It fails when:** An input is not finite; `dtau` is negative; `output` is empty; `work` is too short; the exponential overflows.

**Method:** It computes the propagator for `dtau` once and applies it again for each next delay.

**Scratch:** at least `4*n*n+2*n` complex entries.

### QubitRelaxation

`QubitRelaxation(double gamma1, double gammaPhi, double omega, ReadOnlySpan<double> rho0, double t, Span<double> output)` returns `void`.

**In plain words:** Tells you how a free qubit decays and loses its phase over time.

**Inputs:**
- `gamma1`: decay rate, 1 per unit time, at least 0
- `gamma_phi`: dephasing rate, 1 per unit time, at least 0
- `omega`: qubit angular frequency, rad per unit time, finite
- `rho0`: the start state, 4 complex numbers, Hermitian
- `t`: time, finite, at least 0
- `output`: room for 4 complex numbers

**Result:** `output` holds the state at time t.

**It fails when:** A rate is negative, `omega` or `t` is not finite or negative, `rho0` is not Hermitian, or `output` is too short.

**Method:** It uses the closed formulas with exp(-gamma1 t) and exp(-gamma2 t).

### QubitThermalRelaxation

`QubitThermalRelaxation(double gamma1, double nbar, double gammaPhi, double omega, ReadOnlySpan<double> rho0, double t, Span<double> output)` returns `void`.

**In plain words:** Tells you how a qubit in a warm bath moves to heat balance.

**Inputs:**
- `gamma1`: decay rate, 1 per unit time, at least 0
- `nbar`: mean number of bath quanta, at least 0
- `gamma_phi`: dephasing rate, at least 0
- `omega`: angular frequency, finite
- `rho0`: the start state, 4 complex numbers, Hermitian
- `t`: time, finite, at least 0
- `output`: room for 4 complex numbers

**Result:** `output` holds the state at time t.

**It fails when:** A rate or `nbar` is negative; `omega` or `t` is not finite; `rho0` is not Hermitian; `output` is too short; a result is not finite.

**Method:** It uses the closed formulas with the total rate gamma1 (2 nbar + 1).

### DrivenQubitSteadyState

`DrivenQubitSteadyState(double omegaRabi, double detuning, double gamma1, double gammaPhi, Span<double> output)` returns `void`.

**In plain words:** Tells you the state that a qubit reaches under a steady drive with loss.

**Inputs:**
- `omega_rabi`: drive strength, rad per unit time, finite
- `detuning`: drive minus qubit frequency, rad per unit time, finite
- `gamma1`: decay rate, above 0
- `gamma_phi`: dephasing rate, at least 0
- `output`: room for 4 complex numbers

**Result:** `output` holds the steady state.

**It fails when:** `gamma1` is 0 or negative; `gamma_phi` is negative; an input is not finite; `output` is too short.

**Method:** It uses the closed solution of the optical Bloch equations.

### BlochVector

`BlochVector(ReadOnlySpan<double> rho, Span<double> output)` returns `void`.

**In plain words:** Turns a qubit state into three coordinates on a ball. Use it to draw the state.

**Inputs:**
- `rho`: the state, 4 complex numbers, Hermitian
- `output`: room for 3 real numbers

**Result:** `output` holds x, y and z.

**It fails when:** `rho` is not Hermitian or not finite, or `output` is too short.

**Method:** It takes x = 2 Re r10, y = 2 Im r10 and z = r11 - r00.

### BlochState

`BlochState(double x, double y, double z, Span<double> output)` returns `void`.

**In plain words:** Turns three ball coordinates into a qubit state. It is the reverse of `bloch_vector`.

**Inputs:**
- `x`, `y`, `z`: the coordinates, finite
- `output`: room for 4 complex numbers

**Result:** `output` holds the state.

**It fails when:** A coordinate is not finite, or `output` is too short.

**Method:** It puts (1-z)/2 and (1+z)/2 on the diagonal and (x + i y)/2 below it.

### NormalizeKet

`NormalizeKet(long d, ReadOnlySpan<double> psi, Span<double> output)` returns `double`.

**In plain words:** Scales a state vector so its length is 1.

**Inputs:**
- `d`: matrix size (a count, no unit), a whole number from 1 to 16
- `psi`: a vector, `d` complex numbers, finite
- `output`: room for `d` complex numbers

**Result:** `output` holds the scaled vector. The function returns the old length.

**It fails when:** `d` is out of range; `psi` is not finite; `output` is too short; `psi` is the zero vector.

**Method:** It divides the vector by its length.

### JumpProbabilities

`JumpProbabilities(long d, ReadOnlySpan<double> h, ReadOnlySpan<double> jumps, ReadOnlySpan<double> rates, ReadOnlySpan<double> psi, Span<double> output)` returns `double`.

**In plain words:** Tells you how likely each loss channel is to fire now.

**Inputs:**
- `d`, `h`, `jumps`, `rates`: the model inputs described above
- `psi`: a state vector, `d` complex numbers
- `output`: room for one real number for each jump matrix

**Result:** `out[k]` is the rate of channel k, in 1 per unit time. The function returns the total.

**It fails when:** `psi` is not finite, or `output` is too short.

**Method:** It takes rate k times the squared length of jump matrix k applied to `psi`.

### ApplyJump

`ApplyJump(long d, ReadOnlySpan<double> h, ReadOnlySpan<double> jumps, ReadOnlySpan<double> rates, long which, ReadOnlySpan<double> psi, Span<double> output)` returns `void`.

**In plain words:** Gives the state right after one loss channel fired.

**Inputs:**
- `d`, `h`, `jumps`, `rates`: the model inputs described above
- `which`: the channel number, below `jump_count`
- `psi`: a state vector, `d` complex numbers
- `output`: room for `d` complex numbers

**Result:** `output` holds the new vector with length 1.

**It fails when:** `which` is too large; `psi` is not finite; `output` is too short; the channel gives the zero vector.

**Method:** It applies the jump matrix and scales the result to length 1.

### NoJumpEvolve

`NoJumpEvolve(long d, ReadOnlySpan<double> h, ReadOnlySpan<double> jumps, ReadOnlySpan<double> rates, ReadOnlySpan<double> psi, double t, Span<double> output, Span<double> work)` returns `double`.

**In plain words:** Tells you how a state evolves while no jump happens, and how likely that is.

**Inputs:**
- `d`, `h`, `jumps`, `rates`: the model inputs described above
- `psi`: a state vector, `d` complex numbers
- `t`: time, finite, at least 0
- `output`: room for `d` complex numbers
- `work`: scratch space

**Result:** `output` holds the vector, not scaled. The function returns its squared length: the chance of no jump up to time t.

**It fails when:** `psi` or `t` is not finite; `t` is negative; a slice is too short.

**Method:** It applies exp(-i H_eff t) to the vector.

**Scratch:** at least `4*n` complex entries.

### JumpTrajectory

`JumpTrajectory(long d, ReadOnlySpan<double> h, ReadOnlySpan<double> jumps, ReadOnlySpan<double> rates, ReadOnlySpan<double> psi0, double t, ReadOnlySpan<double> uniforms, Span<double> output, Span<double> work)` returns `long`.

**In plain words:** Follows one random history of the system up to time t. You give the random numbers.

**Inputs:**
- `d`, `h`, `jumps`, `rates`: the model inputs described above
- `psi0`: the start vector, `d` complex numbers
- `t`: time, finite, at least 0
- `uniforms`: random numbers, each above 0 and below 1; use two for each jump and the list must be long enough
- `output`: room for `d` complex numbers
- `work`: scratch space

**Result:** `output` holds the vector at time t, with length 1. The function returns the number of jumps.

**It fails when:** An input is not valid; a slice is too short; `psi0` is the zero vector; the random numbers run out; there are more than 4096 jumps.

**Method:** It finds each waiting time by bisection and picks the channel from the second random number.

**Scratch:** at least `5*n` complex entries.

### Version

`Version()` returns the version of the C library as a `string`.

## Functions not exposed

These C functions have no method, because the library turns a status code into an exception and never gives you a number:

- `rm_lindblad_error_kind`. Reason: it decodes a status code, and the code never leaves the library; read `LindbladException.Kind`.
- `rm_lindblad_error_kind_name`. Reason: it names a status code; use `LindbladException.Kind.ToString()`.

The header has no callback function, so there is no delegate and no callback adapter to write.
All other C functions have a method in both precisions.

## Release notes

Version 0.1.2 gives the C# and .NET binding: both precisions, array overloads, structured errors and a loader.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-lindblad/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-lindblad/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
