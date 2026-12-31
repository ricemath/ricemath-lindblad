# Kotlin Lindblad library

**Languages:** [Rust](https://github.com/ricemath/ricemath-lindblad/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-lindblad/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-lindblad/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-lindblad/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-lindblad/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-lindblad/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#ada) | [Kotlin](https://github.com/ricemath/ricemath-lindblad/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-lindblad/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-lindblad/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-lindblad/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-lindblad/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-lindblad/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-lindblad/blob/main/cobol/README.md)

This library follows small quantum systems that exchange energy with their surroundings.
It evolves density matrices, finds steady states, and simulates quantum jumps.
It uses dense matrices with up to 16 levels. The matrix exponential accepts up to 256 rows.
All formulas use `hbar = 1`. Choose a time unit; rates and angular frequencies use its inverse.

The Kotlin package is a thin layer over the Java package. It does no calculation. It adds named
arguments, default arguments and Kotlin names for the results. Use it on the desktop or a server
JVM with Java 22 or later. It does not run on Android.

## Install

The Kotlin wrapper uses the Java package:

```kotlin
implementation("com.ricemath:ricemath-lindblad:0.1.2")
```

If the registry does not have this version, build it from the source. The steps need `kotlinc`, `javac` and `cargo`:

```sh
cargo build --release -p ricemath-lindblad-capi
mkdir -p classes
javac --release 22 -d classes java/src/main/java/com/ricemath/lindblad/*.java
kotlinc -jvm-target 22 -java-parameters -cp classes \
  kotlin/src/main/kotlin/com/ricemath/lindblad/kotlin/*.kt -d classes
```

Put `classes` on the class path of your program. Run Java with
`--enable-native-access=ALL-UNNAMED` and `-Dricemath.lindblad.lib=/absolute/path/to/library`.
The library is the file that `cargo build` made in `target/release/`. Your program also needs
`kotlin-stdlib.jar` on the class path.

## Quick start

Save this as `Example.kt`. It lets an excited qubit decay for one time unit at rate one.

```kotlin
import com.ricemath.lindblad.kotlin.purityOf
import com.ricemath.lindblad.kotlin.qubitRelaxation

fun main() {
    val rho = doubleArrayOf(0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0)
    val relaxed = DoubleArray(8)
    qubitRelaxation(gamma1 = 1.0, gammaPhi = 0.0, omega = 0.0, rho0 = rho, t = 1.0, out = relaxed)
    println("excited population: %.6f".format(java.util.Locale.ROOT, relaxed[6]))
    println("purity: %.6f".format(java.util.Locale.ROOT, purityOf(d = 2, rho = relaxed)))
}
```

Compile and run it on Linux:

```sh
kotlinc -jvm-target 22 -cp classes Example.kt -d example
java --enable-native-access=ALL-UNNAMED -Dricemath.lindblad.lib=/absolute/path/to/libricemath_lindblad_capi.so -cp classes:example:/path/to/kotlin-stdlib.jar ExampleKt
```

```text
excited population: 0.367879
purity: 0.534912
```

## Errors

A rejected native call throws the unchecked `LindbladException`. It never returns a status.
`kind()` gives `INVALID_INPUT`, `NO_VALUE`, `NULL_POINTER`, `PANIC`, or `UNKNOWN_ERROR`.
`field()` and `reason()` explain the error. `detail()` has the numeric fields of the C error.

```kotlin
import com.ricemath.lindblad.kotlin.LindbladException
import com.ricemath.lindblad.kotlin.destroy

fun main() {
    try {
        destroy(d = 0, out = DoubleArray(0))
    } catch (error: LindbladException) {
        println("${error.kind()}: ${error.field()}: ${error.reason()}")
    }
}
```

```text
INVALID_INPUT: d: is outside its range
```

## Results

Each function that makes a result array writes into the array `out` that you give.
A builder such as `destroy` or `create` has a default `out`, and returns it.
A complex result is a `Complex` (or `Complex32`) with the fields `re` and `im`.
This library has no call that gives a result with a standard deviation and a note.

## Functions

<!-- functions:begin (written by tools/gen_kotlin.py) -->

Each function has a `Double` form and a `Float` form with the same name.
They share one line. Each `work` size is in the Java page.

| Function | Inputs, with units | Result, with unit |
| --- | --- | --- |
| `version` | none | `String` |
| `errorKind` | `code` | `ErrorKind` |
| `errorKindName` | `code` | `String` |
| `complexExpm` | `n`: matrix size, a whole number from 1 to 256; `a`: a matrix, `n*n` complex numbers, all finite; `t`: a real number, finite, any sign; `out`: room for `n*n` complex numbers; `work`: scratch space (see the scratch size below) | `out` holds exp(t a). (`Unit`) |
| `lindbladRhs` | `d`, `h`, `jumps`, `rates`: the model inputs described above; `rho`: the state, `d*d` complex numbers, trace 1 in normal use, all finite; `out`: room for `d*d` results; `work`: scratch space of complex numbers (see the scratch size below) | `out` holds the rate of change of `rho`, per unit time. (`Unit`) |
| `liouvillian` | `d`, `h`, `jumps`, `rates`: the model inputs described above; `out`: room for `d^2 * d^2` complex numbers; `work`: scratch space | The Liouvillian matrix, row by row, for the row-by-row layout of the state. (`Unit`) |
| `effectiveHamiltonian` | `d`, `h`, `jumps`, `rates`: the model inputs described above; `out`: room for `d*d` complex numbers | The effective energy matrix (not Hermitian when a rate is above 0). (`Unit`) |
| `evolveAdaptive` | `d`, `h`, `jumps`, `rates`: the model inputs described above; `rho0`: the start state, `d*d` complex numbers; `t`: time, finite, at least 0; `tol`: the error limit, relative, finite, from 64 times the machine precision to 1/16; `out`: room for `d*d` complex numbers; `work`: scratch space | `out` holds the state at time t. The function returns the number of accepted steps. (`Long`) |
| `normalizeKet` | `d`: matrix size (a count, no unit), a whole number from 1 to 16; `psi`: a vector, `d` complex numbers, finite; `out`: room for `d` complex numbers | `out` holds the scaled vector. The function returns the old length. (`Double`) |
| `jumpProbabilities` | `d`, `h`, `jumps`, `rates`: the model inputs described above; `psi`: a state vector, `d` complex numbers; `out`: room for one real number for each jump matrix | `out[k]` is the rate of channel k, in 1 per unit time. The function returns the total. (`Double`) |
| `applyJump` | `d`, `h`, `jumps`, `rates`: the model inputs described above; `which`: the channel number, below `jump_count`; `psi`: a state vector, `d` complex numbers; `out`: room for `d` complex numbers | `out` holds the new vector with length 1. (`Unit`) |
| `expectation` | `d`: matrix size (a count, no unit), a whole number from 1 to 16; `op`: the measurement matrix, `d*d` complex numbers; `rho`: the state, `d*d` complex numbers | One complex number, Tr(op rho). For a Hermitian `op` the imaginary part is near 0. (`Complex`) |
| `traceOf` | `d`: matrix size (a count, no unit), a whole number from 1 to 16; `a`: a matrix, `d*d` complex numbers | One complex number. (`Complex`) |
| `hermiticityDefect` | `d`: matrix size (a count, no unit), a whole number from 1 to 16; `a`: a matrix, `d*d` complex numbers | A real number at least 0; 0 means Hermitian. (`Double`) |
| `purityOf` | `d`: matrix size (a count, no unit), a whole number from 1 to 16; `rho`: the state, `d*d` complex numbers | A real number, 1/d to 1 for a true state. (`Double`) |
| `hermitianEigenvalues` | `d`: matrix size (a count, no unit), a whole number from 1 to 16; `a`: a Hermitian matrix, `d*d` complex numbers; `out`: room for `d` real numbers; `work`: scratch space of `d*d` complex numbers | `out` holds the eigenvalues in rising order. (`Unit`) |
| `vonNeumannEntropy` | `d`: matrix size (a count, no unit), a whole number from 1 to 16; `rho`: the state, Hermitian, `d*d` complex numbers; `work`: scratch space of `d*d + d` complex numbers | A real number from 0 to ln(d), in natural units. (`Double`) |
| `traceDistance` | `d`: matrix size (a count, no unit), a whole number from 1 to 16; `rho`, `sigma`: two Hermitian states, `d*d` complex numbers each; `work`: scratch space of `d*d + d` complex numbers | A real number from 0 to 1 for true states. (`Double`) |
| `hermitianEigensystem` | `d`: matrix size (a count, no unit), a whole number from 1 to 16; `a`: a Hermitian matrix, `d*d` complex numbers; `values`: room for `d` real numbers; `vectors`: room for `d*d` complex numbers; `work`: scratch space of `d*d` complex numbers | `values` in rising order; column k of `vectors` belongs to value k. (`Unit`) |
| `stateFidelity` | `d`: matrix size (a count, no unit), a whole number from 1 to 16; `rho`, `sigma`: two Hermitian states, `d*d` complex numbers each; `work`: scratch space of `4*d*d` complex numbers | A real number from 0 to 1 for true states (the squared Uhlmann fidelity). (`Double`) |
| `destroy` | `d`: matrix size (a count, no unit), a whole number from 1 to 16; `out`: room for `d*d` complex numbers | `out` holds the matrix, row by row. (`DoubleArray`) |
| `create` | `d`: matrix size (a count, no unit), a whole number from 1 to 16; `out`: room for `d*d` complex numbers | `out` holds the matrix, row by row. (`DoubleArray`) |
| `numberOperator` | `d`: matrix size (a count, no unit), a whole number from 1 to 16; `out`: room for `d*d` complex numbers | `out` holds the matrix, row by row. (`DoubleArray`) |
| `thermalState` | `d`: matrix size (a count, no unit), a whole number from 1 to 16; `nbar`: the mean number of quanta (no unit), finite, at least 0; `out`: room for `d*d` complex numbers | `out` holds a diagonal matrix with trace 1. (`DoubleArray`) |
| `coherentKet` | `d`: matrix size (a count, no unit), a whole number from 1 to 16; `alpha`: a complex number, finite, with size at most 64; `out`: room for `d` complex numbers | `out` holds a vector with length 1. (`DoubleArray`) |
| `spinZ` | `d`: matrix size (a count, no unit), a whole number from 1 to 16; `out`: room for `d*d` complex numbers | `out` holds the matrix, row by row. (`DoubleArray`) |
| `spinRaise` | `d`: matrix size (a count, no unit), a whole number from 1 to 16; `out`: room for `d*d` complex numbers | `out` holds the matrix, row by row. (`DoubleArray`) |
| `spinLower` | `d`: matrix size (a count, no unit), a whole number from 1 to 16; `out`: room for `d*d` complex numbers | `out` holds the matrix, row by row. (`DoubleArray`) |
| `spinX` | `d`: matrix size (a count, no unit), a whole number from 1 to 16; `out`: room for `d*d` complex numbers | `out` holds the matrix, row by row. (`DoubleArray`) |
| `spinY` | `d`: matrix size (a count, no unit), a whole number from 1 to 16; `out`: room for `d*d` complex numbers | `out` holds the matrix, row by row. (`DoubleArray`) |
| `propagator` | `d`, `h`, `jumps`, `rates`: the model inputs described above; `t`: time, finite, any sign; `out`: room for `d^2 * d^2` complex numbers; `work`: scratch space | The matrix exp(S t) of the Liouvillian S. (`Unit`) |
| `evolveExact` | `d`, `h`, `jumps`, `rates`: the model inputs described above; `rho0`: the start state, `d*d` complex numbers, all finite; `t`: time, finite, any sign; `out`: room for `d*d` complex numbers; `work`: scratch space | `out` holds the state at time t. (`Unit`) |
| `twoTimeCorrelation` | `d`, `h`, `jumps`, `rates`: the model inputs described above; `a`, `b`: two measurement matrices, `d*d` complex numbers each; `rho`: the state, `d*d` complex numbers; `tau`: the delay, finite, at least 0; `work`: scratch space of `4*d^4 + 2*d^2` complex numbers | One complex number, C(tau). (`Complex`) |
| `correlationSeries` | `d`, `h`, `jumps`, `rates`: the model inputs described above; `a`, `b`: two measurement matrices, `d*d` complex numbers each; `rho`: the state, `d*d` complex numbers; `dtau`: the gap between delays, finite, at least 0; `out`: room for one complex number for each delay; it must hold at least 1; `work`: scratch space of `4*d^4 + 2*d^2` complex numbers | `out[m]` holds C(m times dtau). (`Unit`) |
| `evolveRk4` | `d`, `h`, `jumps`, `rates`: the model inputs described above; `rho0`: the start state, `d*d` complex numbers; `t`: time, finite; `steps`: number of steps, a whole number from 1 to 1048576; `out`: room for `d*d` complex numbers; `work`: scratch space of `5*d*d` complex numbers | `out` holds the state at time t. (`Unit`) |
| `evolveRk4Driven` | `d`, `h`, `jumps`, `rates`: the model inputs described above; `h1`: the drive matrix, Hermitian, `d*d` complex numbers, same unit as `h`; `omega`: drive angular frequency, rad per unit time, finite, any sign; `rho0`: the start state, `d*d` complex numbers; `t`: time, finite; `steps`: whole number from 1 to 1048576; `out`: room for `d*d` complex numbers; `work`: scratch space of `5*d*d` complex numbers | `out` holds the state at time t. (`Unit`) |
| `steadyState` | `d`, `h`, `jumps`, `rates`: the model inputs described above; `out`: room for `d*d` complex numbers; `work`: scratch space | `out` holds the steady state, with trace 1. (`Unit`) |
| `noJumpEvolve` | `d`, `h`, `jumps`, `rates`: the model inputs described above; `psi`: a state vector, `d` complex numbers; `t`: time, finite, at least 0; `out`: room for `d` complex numbers; `work`: scratch space | `out` holds the vector, not scaled. The function returns its squared length: the chance of no jump up to time t. (`Double`) |
| `jumpTrajectory` | `d`, `h`, `jumps`, `rates`: the model inputs described above; `psi0`: the start vector, `d` complex numbers; `t`: time, finite, at least 0; `uniforms`: random numbers, each above 0 and below 1; use two for each jump and the list must be long enough; `out`: room for `d` complex numbers; `work`: scratch space | `out` holds the vector at time t, with length 1. The function returns the number of jumps. (`Long`) |
| `qubitRelaxation` | `gamma1`: decay rate, 1 per unit time, at least 0; `gamma_phi`: dephasing rate, 1 per unit time, at least 0; `omega`: qubit angular frequency, rad per unit time, finite; `rho0`: the start state, 4 complex numbers, Hermitian; `t`: time, finite, at least 0; `out`: room for 4 complex numbers | `out` holds the state at time t. (`Unit`) |
| `drivenQubitSteadyState` | `omega_rabi`: drive strength, rad per unit time, finite; `detuning`: drive minus qubit frequency, rad per unit time, finite; `gamma1`: decay rate, above 0; `gamma_phi`: dephasing rate, at least 0; `out`: room for 4 complex numbers | `out` holds the steady state. (`Unit`) |
| `qubitThermalRelaxation` | `gamma1`: decay rate, 1 per unit time, at least 0; `nbar`: mean number of bath quanta, at least 0; `gamma_phi`: dephasing rate, at least 0; `omega`: angular frequency, finite; `rho0`: the start state, 4 complex numbers, Hermitian; `t`: time, finite, at least 0; `out`: room for 4 complex numbers | `out` holds the state at time t. (`Unit`) |
| `blochVector` | `rho`: the state, 4 complex numbers, Hermitian; `out`: room for 3 real numbers | `out` holds x, y and z. (`Unit`) |
| `blochState` | `x`, `y`, `z`: the coordinates, finite; `out`: room for 4 complex numbers | `out` holds the state. (`Unit`) |

### version

`version()` returns `String`.

**In plain words:** Get the native library version.

### errorKind

`errorKind(code: Int)` returns `ErrorKind`.

**In plain words:** Decode a native status kind.

### errorKindName

`errorKindName(code: Int)` returns `String`.

**In plain words:** Get the native name of a status kind.

### complexExpm

`complexExpm(n: Long, a: DoubleArray, t: Double, out: DoubleArray, work: DoubleArray)` returns `Unit`.

**In plain words:** Computes e to the power of a matrix times a number. Use it for exact evolution or for your own linear systems.

### lindbladRhs

`lindbladRhs(d: Long, h: DoubleArray, jumps: DoubleArray, rates: DoubleArray, rho: DoubleArray, out: DoubleArray, work: DoubleArray)` returns `Unit`.

**In plain words:** Tells you how fast each entry of a state changes right now. Use it when you write your own time-step loop.

### liouvillian

`liouvillian(d: Long, h: DoubleArray, jumps: DoubleArray, rates: DoubleArray, out: DoubleArray, work: DoubleArray)` returns `Unit`.

**In plain words:** Builds one big matrix that does the same job as the rule above. Use it when you want to study the rule with linear algebra.

### effectiveHamiltonian

`effectiveHamiltonian(d: Long, h: DoubleArray, jumps: DoubleArray, rates: DoubleArray, out: DoubleArray)` returns `Unit`.

**In plain words:** Gives the energy matrix with the losses added as a decay. Use it for quantum jump work.

### evolveAdaptive

`evolveAdaptive(d: Long, h: DoubleArray, jumps: DoubleArray, rates: DoubleArray, rho0: DoubleArray, t: Double, tol: Double, out: DoubleArray, work: DoubleArray)` returns `Long`.

**In plain words:** Gives the state after a time t, and picks the step size for you to meet an error limit. Use it when you do not know a good step size.

### normalizeKet

`normalizeKet(d: Long, psi: DoubleArray, out: DoubleArray)` returns `Double`.

**In plain words:** Scales a state vector so its length is 1.

### jumpProbabilities

`jumpProbabilities(d: Long, h: DoubleArray, jumps: DoubleArray, rates: DoubleArray, psi: DoubleArray, out: DoubleArray)` returns `Double`.

**In plain words:** Tells you how likely each loss channel is to fire now.

### applyJump

`applyJump(d: Long, h: DoubleArray, jumps: DoubleArray, rates: DoubleArray, which: Long, psi: DoubleArray, out: DoubleArray)` returns `Unit`.

**In plain words:** Gives the state right after one loss channel fired.

### expectation

`expectation(d: Long, op: DoubleArray, rho: DoubleArray)` returns `Complex`.

**In plain words:** Tells you the average value that a measurement gives on a state. Use it to read out a number such as the mean energy.

### traceOf

`traceOf(d: Long, a: DoubleArray)` returns `Complex`.

**In plain words:** Tells you the total of the diagonal. Use it to check that a state still has total 1.

### hermiticityDefect

`hermiticityDefect(d: Long, a: DoubleArray)` returns `Double`.

**In plain words:** Tells you how far a matrix is from being Hermitian. Use it to find rounding damage in a state.

### purityOf

`purityOf(d: Long, rho: DoubleArray)` returns `Double`.

**In plain words:** Tells you if a state is pure or mixed. 1 means pure; a lower number means more mixed.

### hermitianEigenvalues

`hermitianEigenvalues(d: Long, a: DoubleArray, out: DoubleArray, work: DoubleArray)` returns `Unit`.

**In plain words:** Gives the basic energy-like numbers of a Hermitian matrix, smallest first. Use it to see the spectrum.

### vonNeumannEntropy

`vonNeumannEntropy(d: Long, rho: DoubleArray, work: DoubleArray)` returns `Double`.

**In plain words:** Tells you how mixed a state is, in one number. 0 means pure; larger means more mixed.

### traceDistance

`traceDistance(d: Long, rho: DoubleArray, sigma: DoubleArray, work: DoubleArray)` returns `Double`.

**In plain words:** Tells you how well you can tell two states apart. 0 means equal; 1 means fully different.

### hermitianEigensystem

`hermitianEigensystem(d: Long, a: DoubleArray, work: DoubleArray, values: DoubleArray, vectors: DoubleArray)` returns `Unit`.

**In plain words:** Gives the eigenvalues and the matching eigenvectors of a Hermitian matrix. Use it when you need the directions too.

### stateFidelity

`stateFidelity(d: Long, rho: DoubleArray, sigma: DoubleArray, work: DoubleArray)` returns `Double`.

**In plain words:** Tells you how close two states are. 1 means equal; 0 means fully different.

### destroy

`destroy(d: Long, out: DoubleArray = DoubleArray((2 * d * d).toInt()))` returns `DoubleArray`.

**In plain words:** Builds the matrix that removes one quantum from a mode. Use it as a loss channel or to build other operators.

### create

`create(d: Long, out: DoubleArray = DoubleArray((2 * d * d).toInt()))` returns `DoubleArray`.

**In plain words:** Builds the matrix that adds one quantum to a mode. Use it with `destroy` to build drive terms.

### numberOperator

`numberOperator(d: Long, out: DoubleArray = DoubleArray((2 * d * d).toInt()))` returns `DoubleArray`.

**In plain words:** Builds the matrix that counts the quanta. Use it to read the mean number of quanta with `expectation`.

### thermalState

`thermalState(d: Long, nbar: Double, out: DoubleArray = DoubleArray((2 * d * d).toInt()))` returns `DoubleArray`.

**In plain words:** Builds the state of a mode in heat balance. Use it as a start state, or to compare with a steady state.

### coherentKet

`coherentKet(d: Long, alpha: Complex, out: DoubleArray = DoubleArray((2 * d).toInt()))` returns `DoubleArray`.

**In plain words:** Builds the state of a mode that acts most like a classical wave. Use it as a start state.

### spinZ

`spinZ(d: Long, out: DoubleArray = DoubleArray((2 * d * d).toInt()))` returns `DoubleArray`.

**In plain words:** Builds the spin matrix for the z direction, for spin j = (d-1)/2. Use it as an energy term in a magnetic field.

### spinRaise

`spinRaise(d: Long, out: DoubleArray = DoubleArray((2 * d * d).toInt()))` returns `DoubleArray`.

**In plain words:** Builds the spin matrix that raises the spin value by one step. Use it to build `spin_x` and `spin_y`, or as a drive.

### spinLower

`spinLower(d: Long, out: DoubleArray = DoubleArray((2 * d * d).toInt()))` returns `DoubleArray`.

**In plain words:** Builds the spin matrix that lowers the spin value by one step. Use it as a loss channel for a spin.

### spinX

`spinX(d: Long, out: DoubleArray = DoubleArray((2 * d * d).toInt()))` returns `DoubleArray`.

**In plain words:** Builds the spin matrix for the x direction. Use it as a drive term.

### spinY

`spinY(d: Long, out: DoubleArray = DoubleArray((2 * d * d).toInt()))` returns `DoubleArray`.

**In plain words:** Builds the spin matrix for the y direction. Use it as a drive term.

### propagator

`propagator(d: Long, h: DoubleArray, jumps: DoubleArray, rates: DoubleArray, t: Double, out: DoubleArray, work: DoubleArray)` returns `Unit`.

**In plain words:** Builds the matrix that moves any state forward by a time t. Use it when you move many states by the same time.

### evolveExact

`evolveExact(d: Long, h: DoubleArray, jumps: DoubleArray, rates: DoubleArray, rho0: DoubleArray, t: Double, out: DoubleArray, work: DoubleArray)` returns `Unit`.

**In plain words:** Gives the state after a time t, with no step error. Use it for small systems when you want the best answer.

### twoTimeCorrelation

`twoTimeCorrelation(d: Long, h: DoubleArray, jumps: DoubleArray, rates: DoubleArray, a: DoubleArray, b: DoubleArray, rho: DoubleArray, tau: Double, work: DoubleArray)` returns `Complex`.

**In plain words:** Tells you how a measurement now relates to a measurement after a delay. Use it for spectra and decay times.

### correlationSeries

`correlationSeries(d: Long, h: DoubleArray, jumps: DoubleArray, rates: DoubleArray, a: DoubleArray, b: DoubleArray, rho: DoubleArray, dtau: Double, out: DoubleArray, work: DoubleArray)` returns `Unit`.

**In plain words:** Does the same for many equally spaced delays. Use it to draw a whole curve.

### evolveRk4

`evolveRk4(d: Long, h: DoubleArray, jumps: DoubleArray, rates: DoubleArray, rho0: DoubleArray, t: Double, steps: Long, out: DoubleArray, work: DoubleArray)` returns `Unit`.

**In plain words:** Gives the state after a time t, by a fixed number of equal steps. Use it when you want a fast, simple answer and know the step size is small enough.

### evolveRk4Driven

`evolveRk4Driven(d: Long, h: DoubleArray, jumps: DoubleArray, rates: DoubleArray, h1: DoubleArray, omega: Double, rho0: DoubleArray, t: Double, steps: Long, out: DoubleArray, work: DoubleArray)` returns `Unit`.

**In plain words:** Does the same as `evolve_rk4`, but the energy changes with a cosine drive. Use it for a system under a periodic field.

### steadyState

`steadyState(d: Long, h: DoubleArray, jumps: DoubleArray, rates: DoubleArray, out: DoubleArray, work: DoubleArray)` returns `Unit`.

**In plain words:** Tells you the state that the system reaches after a long time. Use it to see the end point without a time loop.

### noJumpEvolve

`noJumpEvolve(d: Long, h: DoubleArray, jumps: DoubleArray, rates: DoubleArray, psi: DoubleArray, t: Double, out: DoubleArray, work: DoubleArray)` returns `Double`.

**In plain words:** Tells you how a state evolves while no jump happens, and how likely that is.

### jumpTrajectory

`jumpTrajectory(d: Long, h: DoubleArray, jumps: DoubleArray, rates: DoubleArray, psi0: DoubleArray, t: Double, uniforms: DoubleArray, out: DoubleArray, work: DoubleArray)` returns `Long`.

**In plain words:** Follows one random history of the system up to time t. You give the random numbers.

### qubitRelaxation

`qubitRelaxation(gamma1: Double, gammaPhi: Double, omega: Double, rho0: DoubleArray, t: Double, out: DoubleArray)` returns `Unit`.

**In plain words:** Tells you how a free qubit decays and loses its phase over time.

### drivenQubitSteadyState

`drivenQubitSteadyState(omegaRabi: Double, detuning: Double, gamma1: Double, gammaPhi: Double, out: DoubleArray)` returns `Unit`.

**In plain words:** Tells you the state that a qubit reaches under a steady drive with loss.

### qubitThermalRelaxation

`qubitThermalRelaxation(gamma1: Double, nbar: Double, gammaPhi: Double, omega: Double, rho0: DoubleArray, t: Double, out: DoubleArray)` returns `Unit`.

**In plain words:** Tells you how a qubit in a warm bath moves to heat balance.

### blochVector

`blochVector(rho: DoubleArray, out: DoubleArray)` returns `Unit`.

**In plain words:** Turns a qubit state into three coordinates on a ball. Use it to draw the state.

### blochState

`blochState(x: Double, y: Double, z: Double, out: DoubleArray)` returns `Unit`.

**In plain words:** Turns three ball coordinates into a qubit state. It is the reverse of `bloch_vector`.

<!-- functions:end -->

## Functions not exposed

The file `kotlin/not-in-this-package.tsv` lists each C function that this package does not call.
It has no function now.

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-lindblad/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-lindblad/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
