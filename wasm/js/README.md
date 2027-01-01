# @ricemath/lindblad, for JavaScript and TypeScript

**Languages:** [Rust](https://github.com/ricemath/ricemath-lindblad/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-lindblad/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-lindblad/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-lindblad/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-lindblad/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-lindblad/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#ada) | [Kotlin](https://github.com/ricemath/ricemath-lindblad/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-lindblad/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-lindblad/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-lindblad/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-lindblad/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-lindblad/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-lindblad/blob/main/cobol/README.md)

This library helps you work out how a small quantum system changes when it is not alone. Such a system leaks energy to its surroundings. For example, an atom in an excited state sends out light and falls to its ground state. The library takes a description of the system and gives you the state at a later time, or the state it settles into at the end. It also gives you a way to follow one random history of the system. Physicists, students and engineers who build quantum devices use it. A concrete example: you give it a two-level atom that decays at the rate 1. It tells you that after one unit of time the chance to find the atom still excited is about 0.37. The library works for `f32` and `f64` numbers. It uses no heap memory, and it has no other dependency.

This package is the library `ricemath-lindblad` as a WebAssembly module (`lindblad.wasm`) with a plain JavaScript wrapper. The wrapper converts number types and copies results. Every library function is evaluated by the packaged `.wasm` file. The package has type declarations for TypeScript.

## Install

```sh
npm install @ricemath/lindblad
```

- `@ricemath/lindblad` is available on npm.
- Node 22 or later. A browser that runs WebAssembly also works.
- The package is an ES module only. It has no native part, so it runs on every platform that has Node 22 or a modern browser.
- Import line: `import { load, LindbladError } from '@ricemath/lindblad';`

## Quick start

Node: this program gets a result, then shows an error.

```js
import { load, LindbladError } from '@ricemath/lindblad';

const m = await load(); // no argument: loads the packaged lindblad.wasm
const rho = [0.75, 0, 0, 0, 0, 0, 0.25, 0]; // 2x2 density matrix, interleaved re/im
console.log(`purity: ${m.f64.purityOf(2, rho)}`);
// -> purity: 0.625
const ket = m.f64.normalizeKet(2, [3, 0, 4, 0]);
console.log(`normalize: norm = ${ket.norm}, ket = (${ket.out[0]}, ${ket.out[2]})`);
// -> normalize: norm = 5, ket = (0.6, 0.8)
try {
  m.f64.destroy(0);
} catch (error) {
  if (!(error instanceof LindbladError)) throw error;
  console.log(`error: code = ${error.code}, input = ${error.input}`);
  // -> error: code = invalid_input, input = d
}
```

Browser: `load()` fetches `lindblad.wasm` from the folder of `lindblad.js`. A bundler can move the `.wasm` file. Then fetch the file yourself and pass the bytes. You can also pass a compiled `WebAssembly.Module`.

```js
import { load } from '@ricemath/lindblad';

const bytes = await (await fetch('/assets/lindblad.wasm')).arrayBuffer();
const m = await load(bytes); // or load(await WebAssembly.compile(bytes))
```

## Functions

`load()` returns an object with `version`, `exports`, `functionNames`, `f64` and `f32`. Use `f64` for double precision and `f32` for single precision. Each precision object has the members below and `call(name, args)`. The file `lindblad.d.ts` declares every member.

A **model** is the object `{ d, h, jumps, rates }`. A complex buffer holds the real part and then the imaginary part of each entry, row by row. The type `RealBuffer` is an array of numbers, a `Float32Array` or a `Float64Array`.

Each example below uses this set-up. The examples print the result with `console.log`.

```js setup
import { load } from '@ricemath/lindblad';
const m = await load();
// A two-level system: energy 1 on level 1, one jump matrix (1 -> 0) with rate 0.5.
const model = { d: 2, h: [0, 0, 0, 0, 0, 0, 1, 0], jumps: [0, 0, 1, 0, 0, 0, 0, 0], rates: [0.5] };
const rho = [0.75, 0, 0, 0, 0, 0, 0.25, 0]; // diag(0.75, 0.25)
const psi = [0, 0, 1, 0]; // the ket |1>
const lower = [0, 0, 1, 0, 0, 0, 0, 0];
const raise = [0, 0, 0, 0, 1, 0, 0, 0];
```

| Members | Use |
| ------- | --- |
| [`complexExpm`](#complexexpm), [`lindbladRhs`](#lindbladrhs), [`liouvillian`](#liouvillian), [`effectiveHamiltonian`](#effectivehamiltonian) | Matrix exponential, right side of the equation, Liouvillian, effective Hamiltonian |
| [`evolveExact`](#evolveexact), [`propagator`](#propagator), [`evolveRk4`](#evolverk4), [`evolveRk4Driven`](#evolverk4driven), [`evolveAdaptive`](#evolveadaptive), [`steadyState`](#steadystate) | Time evolution and steady state |
| [`twoTimeCorrelation`](#twotimecorrelation), [`correlationSeries`](#correlationseries) | Two-time correlations |
| [`normalizeKet`](#normalizeket), [`jumpProbabilities`](#jumpprobabilities), [`applyJump`](#applyjump), [`noJumpEvolve`](#nojumpevolve), [`jumpTrajectory`](#jumptrajectory) | Quantum jump trajectories |
| [`expectation`](#expectation), [`traceOf`](#traceof), [`hermiticityDefect`](#hermiticitydefect), [`purityOf`](#purityof) | Observations of a density matrix |
| [`hermitianEigenvalues`](#hermitianeigenvalues), [`hermitianEigensystem`](#hermitianeigensystem), [`vonNeumannEntropy`](#vonneumannentropy), [`traceDistance`](#tracedistance), [`stateFidelity`](#statefidelity) | Eigenvalues, entropy, distance and fidelity |
| [`destroy`](#destroy), [`create`](#create), [`numberOperator`](#numberoperator), [`thermalState`](#thermalstate), [`coherentKet`](#coherentket) | Oscillator operators and states |
| [`spinZ`](#spinz), [`spinRaise`](#spinraise), [`spinLower`](#spinlower), [`spinX`](#spinx), [`spinY`](#spiny) | Spin operators |
| [`qubitRelaxation`](#qubitrelaxation), [`drivenQubitSteadyState`](#drivenqubitsteadystate), [`qubitThermalRelaxation`](#qubitthermalrelaxation), [`blochVector`](#blochvector), [`blochState`](#blochstate) | Qubit helpers |

### `lindbladRhs`

**In plain words:** Tells you how fast each entry of a state changes right now. Use it when you write your own time-step loop.

- **Call:** `m.f64.lindbladRhs(model, rho)` returns a `Float64Array`.
  - TypeScript: `lindbladRhs(model: Model, rho: RealBuffer): Float64Array`
  - Single precision: `m.f32.lindbladRhs(model, rho)`. The arguments and the result type are the same. The module computes in single precision, then the wrapper returns the values as `Float64Array` or number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `model.d` | `number` | none | matrix size (a count, no unit), a whole number from 1 to 16 | a whole number from 1 to 16 |
  | `model.h` | `RealBuffer` | time, or 1 per time (one unit that you choose) | the energy matrix, `d*d` complex numbers, row by row, in angular frequency units (rad per unit time); it must be Hermitian (see Words to know) | must be Hermitian (see Words to know) |
  | `model.jumps` | `RealBuffer` | none | all jump matrices one after the other, `rates.len()*d*d` complex numbers, no unit | none beyond the meaning |
  | `model.rates` | `RealBuffer` | 1 per unit time | one rate for each jump matrix, in 1 per unit time, each at least 0 | each at least 0 |
  | `rho` | `number[] or typed array` | none | the state, `d*d` complex numbers, trace 1 in normal use, all finite | finite |

- **Result:** a `Float64Array`. `out` holds the rate of change of `rho`, per unit time. The wrapper makes the C buffers `out` and `work` and the lengths for you.
- **Errors:** The call throws `LindbladError` when: An input has a NaN or infinite entry, or `out` or `work` is too short. The error `input` names the bad input, and `reason` tells why. Correct that input and call again. Single precision gives the same errors.
- **Example:**

  ```js
  console.log(m.f64.lindbladRhs(model, rho).join(' '));
  ```

  Printed result:

  ```text
  0.125 0 0 0 0 0 -0.125 0
  ```
- **Method:** It adds the energy term and one loss term for each jump matrix.

### `liouvillian`

**In plain words:** Builds one big matrix that does the same job as the rule above. Use it when you want to study the rule with linear algebra.

- **Call:** `m.f64.liouvillian(model)` returns a `Float64Array`.
  - TypeScript: `liouvillian(model: Model): Float64Array`
  - Single precision: `m.f32.liouvillian(model)`. The arguments and the result type are the same. The module computes in single precision, then the wrapper returns the values as `Float64Array` or number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `model.d` | `number` | none | matrix size (a count, no unit), a whole number from 1 to 16 | a whole number from 1 to 16 |
  | `model.h` | `RealBuffer` | time, or 1 per time (one unit that you choose) | the energy matrix, `d*d` complex numbers, row by row, in angular frequency units (rad per unit time); it must be Hermitian (see Words to know) | must be Hermitian (see Words to know) |
  | `model.jumps` | `RealBuffer` | none | all jump matrices one after the other, `rates.len()*d*d` complex numbers, no unit | none beyond the meaning |
  | `model.rates` | `RealBuffer` | 1 per unit time | one rate for each jump matrix, in 1 per unit time, each at least 0 | each at least 0 |

- **Result:** a `Float64Array`. The Liouvillian matrix, row by row, for the row-by-row layout of the state. The wrapper makes the C buffers `out` and `work` and the lengths for you.
- **Errors:** The call throws `LindbladError` when: `out` or `work` is too short. The error `input` names the bad input, and `reason` tells why. Correct that input and call again. Single precision gives the same errors.
- **Example:**

  ```js
  const l = m.f64.liouvillian(model);
  console.log(l.length, l.slice(0, 8).join(' '));
  ```

  Printed result:

  ```text
  32 0 0 0 0 0 0 0.5 0
  ```
- **Method:** It sums the Kronecker products (see Words to know) of the energy and jump matrices.

### `effectiveHamiltonian`

**In plain words:** Gives the energy matrix with the losses added as a decay. Use it for quantum jump work.

- **Call:** `m.f64.effectiveHamiltonian(model)` returns a `Float64Array`.
  - TypeScript: `effectiveHamiltonian(model: Model): Float64Array`
  - Single precision: `m.f32.effectiveHamiltonian(model)`. The arguments and the result type are the same. The module computes in single precision, then the wrapper returns the values as `Float64Array` or number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `model.d` | `number` | none | matrix size (a count, no unit), a whole number from 1 to 16 | a whole number from 1 to 16 |
  | `model.h` | `RealBuffer` | time, or 1 per time (one unit that you choose) | the energy matrix, `d*d` complex numbers, row by row, in angular frequency units (rad per unit time); it must be Hermitian (see Words to know) | must be Hermitian (see Words to know) |
  | `model.jumps` | `RealBuffer` | none | all jump matrices one after the other, `rates.len()*d*d` complex numbers, no unit | none beyond the meaning |
  | `model.rates` | `RealBuffer` | 1 per unit time | one rate for each jump matrix, in 1 per unit time, each at least 0 | each at least 0 |

- **Result:** a `Float64Array`. The effective energy matrix (not Hermitian when a rate is above 0). The wrapper makes the C buffers `out` and `work` and the lengths for you.
- **Errors:** The call throws `LindbladError` when: `out` is too short. The error `input` names the bad input, and `reason` tells why. Correct that input and call again. Single precision gives the same errors.
- **Example:**

  ```js
  console.log(m.f64.effectiveHamiltonian(model).join(' '));
  ```

  Printed result:

  ```text
  0 0 0 0 0 0 1 -0.25
  ```
- **Method:** It subtracts half of i times each rate times jump-dagger-jump from the energy matrix.

### `destroy`

**In plain words:** Builds the matrix that removes one quantum from a mode. Use it as a loss channel or to build other operators.

- **Call:** `m.f64.destroy(d)` returns a `Float64Array`.
  - TypeScript: `destroy(d: number): Float64Array`
  - Single precision: `m.f32.destroy(d)`. The arguments and the result type are the same. The module computes in single precision, then the wrapper returns the values as `Float64Array` or number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `d` | `number` | none | matrix size (a count, no unit), a whole number from 1 to 16 | a whole number from 1 to 16 |

- **Result:** a `Float64Array`. `out` holds the matrix, row by row. The wrapper makes the C buffers `out` and `work` and the lengths for you.
- **Errors:** The call throws `LindbladError` when: `d` is 0 or above 16, or `out` is too short. The error `input` names the bad input, and `reason` tells why. Correct that input and call again. Single precision gives the same errors.
- **Example:**

  ```js
  console.log(m.f64.destroy(3).join(' '));
  ```

  Printed result:

  ```text
  0 0 1 0 0 0 0 0 0 0 1.4142135623730951 0 0 0 0 0 0 0
  ```
- **Method:** It puts the square root of n on the line just above the diagonal.

### `create`

**In plain words:** Builds the matrix that adds one quantum to a mode. Use it with `destroy` to build drive terms.

- **Call:** `m.f64.create(d)` returns a `Float64Array`.
  - TypeScript: `create(d: number): Float64Array`
  - Single precision: `m.f32.create(d)`. The arguments and the result type are the same. The module computes in single precision, then the wrapper returns the values as `Float64Array` or number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `d` | `number` | none | matrix size (a count, no unit), a whole number from 1 to 16 | a whole number from 1 to 16 |

- **Result:** a `Float64Array`. `out` holds the matrix, row by row. The wrapper makes the C buffers `out` and `work` and the lengths for you.
- **Errors:** The call throws `LindbladError` when: `d` is 0 or above 16, or `out` is too short. The error `input` names the bad input, and `reason` tells why. Correct that input and call again. Single precision gives the same errors.
- **Example:**

  ```js
  console.log(m.f64.create(3).join(' '));
  ```

  Printed result:

  ```text
  0 0 0 0 0 0 1 0 0 0 0 0 0 0 1.4142135623730951 0 0 0
  ```
- **Method:** It puts the square root of n on the line just below the diagonal.

### `numberOperator`

**In plain words:** Builds the matrix that counts the quanta. Use it to read the mean number of quanta with `expectation`.

- **Call:** `m.f64.numberOperator(d)` returns a `Float64Array`.
  - TypeScript: `numberOperator(d: number): Float64Array`
  - Single precision: `m.f32.numberOperator(d)`. The arguments and the result type are the same. The module computes in single precision, then the wrapper returns the values as `Float64Array` or number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `d` | `number` | none | matrix size (a count, no unit), a whole number from 1 to 16 | a whole number from 1 to 16 |

- **Result:** a `Float64Array`. `out` holds the matrix, row by row. The wrapper makes the C buffers `out` and `work` and the lengths for you.
- **Errors:** The call throws `LindbladError` when: `d` is 0 or above 16, or `out` is too short. The error `input` names the bad input, and `reason` tells why. Correct that input and call again. Single precision gives the same errors.
- **Example:**

  ```js
  console.log(m.f64.numberOperator(3).join(' '));
  ```

  Printed result:

  ```text
  0 0 0 0 0 0 0 0 1 0 0 0 0 0 0 0 2 0
  ```
- **Method:** It puts 0, 1, 2 and so on on the diagonal.

### `thermalState`

**In plain words:** Builds the state of a mode in heat balance. Use it as a start state, or to compare with a steady state.

- **Call:** `m.f64.thermalState(d, nbar)` returns a `Float64Array`.
  - TypeScript: `thermalState(d: number, nbar: number): Float64Array`
  - Single precision: `m.f32.thermalState(d, nbar)`. The arguments and the result type are the same. The module computes in single precision, then the wrapper returns the values as `Float64Array` or number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `d` | `number` | none | matrix size (a count, no unit), a whole number from 1 to 16 | a whole number from 1 to 16 |
  | `nbar` | `number` | none | the mean number of quanta (no unit), finite, at least 0 | finite |

- **Result:** a `Float64Array`. `out` holds a diagonal matrix with trace 1. The wrapper makes the C buffers `out` and `work` and the lengths for you.
- **Errors:** The call throws `LindbladError` when: `d` is 0 or above 16, `nbar` is negative or not finite, or `out` is too short. The error `input` names the bad input, and `reason` tells why. Correct that input and call again. Single precision gives the same errors.
- **Example:**

  ```js
  console.log(m.f64.thermalState(2, 0.5).join(' '));
  ```

  Printed result:

  ```text
  0.75 0 0 0 0 0 0.25 0
  ```
- **Method:** It uses weights q^n with q = nbar/(1+nbar) and scales them to sum 1.

### `coherentKet`

**In plain words:** Builds the state of a mode that acts most like a classical wave. Use it as a start state.

- **Call:** `m.f64.coherentKet(d, alpha)` returns a `Float64Array`.
  - TypeScript: `coherentKet(d: number, alpha: Complex): Float64Array`
  - Single precision: `m.f32.coherentKet(d, alpha)`. The arguments and the result type are the same. The module computes in single precision, then the wrapper returns the values as `Float64Array` or number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `d` | `number` | none | matrix size (a count, no unit), a whole number from 1 to 16 | a whole number from 1 to 16 |
  | `alpha` | `{ re, im }` | none | a complex number, finite, with size at most 64 | finite |

- **Result:** a `Float64Array`. `out` holds a vector with length 1. The wrapper makes the C buffers `out` and `work` and the lengths for you.
- **Errors:** The call throws `LindbladError` when: `d` is 0 or above 16, `alpha` is not finite or larger than 64, or `out` is too short. The error `input` names the bad input, and `reason` tells why. Correct that input and call again. Single precision gives the same errors.
- **Example:**

  ```js
  console.log(m.f64.coherentKet(3, { re: 0.5, im: 0 }).join(' '));
  ```

  Printed result:

  ```text
  0.8834522085987723 0 0.44172610429938614 0 0.15617376188860604 0
  ```
- **Method:** It uses alpha^n / sqrt(n!) and scales the vector to length 1 over the `d` levels.

### `spinZ`

**In plain words:** Builds the spin matrix for the z direction, for spin j = (d-1)/2. Use it as an energy term in a magnetic field.

- **Call:** `m.f64.spinZ(d)` returns a `Float64Array`.
  - TypeScript: `spinZ(d: number): Float64Array`
  - Single precision: `m.f32.spinZ(d)`. The arguments and the result type are the same. The module computes in single precision, then the wrapper returns the values as `Float64Array` or number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `d` | `number` | none | matrix size (a count, no unit), a whole number from 1 to 16 | a whole number from 1 to 16 |

- **Result:** a `Float64Array`. `out` holds the matrix, row by row. The wrapper makes the C buffers `out` and `work` and the lengths for you.
- **Errors:** The call throws `LindbladError` when: `d` is 0 or above 16, or `out` is too short. The error `input` names the bad input, and `reason` tells why. Correct that input and call again. Single precision gives the same errors.
- **Example:**

  ```js
  console.log(m.f64.spinZ(2).join(' '));
  ```

  Printed result:

  ```text
  -0.5 0 0 0 0 0 0.5 0
  ```
- **Method:** It puts the values from -j to +j on the diagonal.

### `spinRaise`

**In plain words:** Builds the spin matrix that raises the spin value by one step. Use it to build `spin_x` and `spin_y`, or as a drive.

- **Call:** `m.f64.spinRaise(d)` returns a `Float64Array`.
  - TypeScript: `spinRaise(d: number): Float64Array`
  - Single precision: `m.f32.spinRaise(d)`. The arguments and the result type are the same. The module computes in single precision, then the wrapper returns the values as `Float64Array` or number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `d` | `number` | none | matrix size (a count, no unit), a whole number from 1 to 16 | a whole number from 1 to 16 |

- **Result:** a `Float64Array`. `out` holds the matrix, row by row. The wrapper makes the C buffers `out` and `work` and the lengths for you.
- **Errors:** The call throws `LindbladError` when: `d` is 0 or above 16, or `out` is too short. The error `input` names the bad input, and `reason` tells why. Correct that input and call again. Single precision gives the same errors.
- **Example:**

  ```js
  console.log(m.f64.spinRaise(2).join(' '));
  ```

  Printed result:

  ```text
  0 0 0 0 1 0 0 0
  ```
- **Method:** It fills the line below the diagonal with sqrt((k+1)(d-1-k)).

### `spinLower`

**In plain words:** Builds the spin matrix that lowers the spin value by one step. Use it as a loss channel for a spin.

- **Call:** `m.f64.spinLower(d)` returns a `Float64Array`.
  - TypeScript: `spinLower(d: number): Float64Array`
  - Single precision: `m.f32.spinLower(d)`. The arguments and the result type are the same. The module computes in single precision, then the wrapper returns the values as `Float64Array` or number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `d` | `number` | none | matrix size (a count, no unit), a whole number from 1 to 16 | a whole number from 1 to 16 |

- **Result:** a `Float64Array`. `out` holds the matrix, row by row. The wrapper makes the C buffers `out` and `work` and the lengths for you.
- **Errors:** The call throws `LindbladError` when: `d` is 0 or above 16, or `out` is too short. The error `input` names the bad input, and `reason` tells why. Correct that input and call again. Single precision gives the same errors.
- **Example:**

  ```js
  console.log(m.f64.spinLower(2).join(' '));
  ```

  Printed result:

  ```text
  0 0 1 0 0 0 0 0
  ```
- **Method:** It is the transpose of `spin_raise`.

### `spinX`

**In plain words:** Builds the spin matrix for the x direction. Use it as a drive term.

- **Call:** `m.f64.spinX(d)` returns a `Float64Array`.
  - TypeScript: `spinX(d: number): Float64Array`
  - Single precision: `m.f32.spinX(d)`. The arguments and the result type are the same. The module computes in single precision, then the wrapper returns the values as `Float64Array` or number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `d` | `number` | none | matrix size (a count, no unit), a whole number from 1 to 16 | a whole number from 1 to 16 |

- **Result:** a `Float64Array`. `out` holds the matrix, row by row. The wrapper makes the C buffers `out` and `work` and the lengths for you.
- **Errors:** The call throws `LindbladError` when: `d` is 0 or above 16, or `out` is too short. The error `input` names the bad input, and `reason` tells why. Correct that input and call again. Single precision gives the same errors.
- **Example:**

  ```js
  console.log(m.f64.spinX(2).join(' '));
  ```

  Printed result:

  ```text
  0 0 0.5 0 0.5 0 0 0
  ```
- **Method:** It is half of the sum of `spin_raise` and `spin_lower`.

### `spinY`

**In plain words:** Builds the spin matrix for the y direction. Use it as a drive term.

- **Call:** `m.f64.spinY(d)` returns a `Float64Array`.
  - TypeScript: `spinY(d: number): Float64Array`
  - Single precision: `m.f32.spinY(d)`. The arguments and the result type are the same. The module computes in single precision, then the wrapper returns the values as `Float64Array` or number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `d` | `number` | none | matrix size (a count, no unit), a whole number from 1 to 16 | a whole number from 1 to 16 |

- **Result:** a `Float64Array`. `out` holds the matrix, row by row. The wrapper makes the C buffers `out` and `work` and the lengths for you.
- **Errors:** The call throws `LindbladError` when: `d` is 0 or above 16, or `out` is too short. The error `input` names the bad input, and `reason` tells why. Correct that input and call again. Single precision gives the same errors.
- **Example:**

  ```js
  console.log(m.f64.spinY(2).join(' '));
  ```

  Printed result:

  ```text
  0 0 0 0.5 0 -0.5 0 0
  ```
- **Method:** It is the difference of `spin_raise` and `spin_lower`, divided by 2i.

### `expectation`

**In plain words:** Tells you the average value that a measurement gives on a state. Use it to read out a number such as the mean energy.

- **Call:** `m.f64.expectation(d, op, rho)` returns an object `{ re, im }` of two numbers.
  - TypeScript: `expectation(d: number, op: RealBuffer, rho: RealBuffer): Complex`
  - Single precision: `m.f32.expectation(d, op, rho)`. The arguments and the result type are the same. The module computes in single precision, then the wrapper returns the values as `Float64Array` or number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `d` | `number` | none | matrix size (a count, no unit), a whole number from 1 to 16 | a whole number from 1 to 16 |
  | `op` | `number[] or typed array` | none | the measurement matrix, `d*d` complex numbers | none beyond the meaning |
  | `rho` | `number[] or typed array` | none | the state, `d*d` complex numbers | none beyond the meaning |

- **Result:** an object `{ re, im }` of two numbers. One complex number, Tr(op rho). For a Hermitian `op` the imaginary part is near 0.
- **Errors:** The call throws `LindbladError` when: `d` is 0 or above 16, or an entry is NaN or infinite. The error `input` names the bad input, and `reason` tells why. Correct that input and call again. Single precision gives the same errors.
- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.expectation(2, [1, 0, 0, 0, 0, 0, -1, 0], rho)));
  ```

  Printed result:

  ```text
  {"re":0.5,"im":0}
  ```
- **Method:** It sums op[i][j] times rho[j][i].

### `traceOf`

**In plain words:** Tells you the total of the diagonal. Use it to check that a state still has total 1.

- **Call:** `m.f64.traceOf(d, a)` returns an object `{ re, im }` of two numbers.
  - TypeScript: `traceOf(d: number, a: RealBuffer): Complex`
  - Single precision: `m.f32.traceOf(d, a)`. The arguments and the result type are the same. The module computes in single precision, then the wrapper returns the values as `Float64Array` or number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `d` | `number` | none | matrix size (a count, no unit), a whole number from 1 to 16 | a whole number from 1 to 16 |
  | `a` | `number[] or typed array` | none | a matrix, `d*d` complex numbers | none beyond the meaning |

- **Result:** an object `{ re, im }` of two numbers. One complex number.
- **Errors:** The call throws `LindbladError` when: `d` is 0 or above 16, or an entry is NaN or infinite. The error `input` names the bad input, and `reason` tells why. Correct that input and call again. Single precision gives the same errors.
- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.traceOf(2, rho)));
  ```

  Printed result:

  ```text
  {"re":1,"im":0}
  ```
- **Method:** It sums the diagonal.

### `hermiticityDefect`

**In plain words:** Tells you how far a matrix is from being Hermitian. Use it to find rounding damage in a state.

- **Call:** `m.f64.hermiticityDefect(d, a)` returns a number.
  - TypeScript: `hermiticityDefect(d: number, a: RealBuffer): number`
  - Single precision: `m.f32.hermiticityDefect(d, a)`. The arguments and the result type are the same. The module computes in single precision, then the wrapper returns the values as `Float64Array` or number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `d` | `number` | none | matrix size (a count, no unit), a whole number from 1 to 16 | a whole number from 1 to 16 |
  | `a` | `number[] or typed array` | none | a matrix, `d*d` complex numbers | none beyond the meaning |

- **Result:** a number. A real number at least 0; 0 means Hermitian.
- **Errors:** The call throws `LindbladError` when: `d` is 0 or above 16, or an entry is NaN or infinite. The error `input` names the bad input, and `reason` tells why. Correct that input and call again. Single precision gives the same errors.
- **Example:**

  ```js
  console.log(m.f64.hermiticityDefect(2, [1, 0, 0, 1, 0, 0, 1, 0]));
  ```

  Printed result:

  ```text
  1
  ```
- **Method:** It takes the largest size of a[i][j] minus the conjugate of a[j][i].

### `purityOf`

**In plain words:** Tells you if a state is pure or mixed. 1 means pure; a lower number means more mixed.

- **Call:** `m.f64.purityOf(d, rho)` returns a number.
  - TypeScript: `purityOf(d: number, rho: RealBuffer): number`
  - Single precision: `m.f32.purityOf(d, rho)`. The arguments and the result type are the same. The module computes in single precision, then the wrapper returns the values as `Float64Array` or number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `d` | `number` | none | matrix size (a count, no unit), a whole number from 1 to 16 | a whole number from 1 to 16 |
  | `rho` | `number[] or typed array` | none | the state, `d*d` complex numbers | none beyond the meaning |

- **Result:** a number. A real number, 1/d to 1 for a true state.
- **Errors:** The call throws `LindbladError` when: `d` is 0 or above 16, or an entry is NaN or infinite. The error `input` names the bad input, and `reason` tells why. Correct that input and call again. Single precision gives the same errors.
- **Example:**

  ```js
  console.log(m.f64.purityOf(2, rho));
  ```

  Printed result:

  ```text
  0.625
  ```
- **Method:** It sums rho[i][j] times rho[j][i] and takes the real part.

### `hermitianEigenvalues`

**In plain words:** Gives the basic energy-like numbers of a Hermitian matrix, smallest first. Use it to see the spectrum.

- **Call:** `m.f64.hermitianEigenvalues(d, a)` returns a `Float64Array`.
  - TypeScript: `hermitianEigenvalues(d: number, a: RealBuffer): Float64Array`
  - Single precision: `m.f32.hermitianEigenvalues(d, a)`. The arguments and the result type are the same. The module computes in single precision, then the wrapper returns the values as `Float64Array` or number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `d` | `number` | none | matrix size (a count, no unit), a whole number from 1 to 16 | a whole number from 1 to 16 |
  | `a` | `number[] or typed array` | none | a Hermitian matrix, `d*d` complex numbers | none beyond the meaning |

- **Result:** a `Float64Array`. `out` holds the eigenvalues in rising order. The wrapper makes the C buffers `out` and `work` and the lengths for you.
- **Errors:** The call throws `LindbladError` when: `d` is 0 or above 16; `a` is not Hermitian or has a NaN or infinite entry; a slice is too short; the method does not converge. The error `input` names the bad input, and `reason` tells why. Correct that input and call again. Single precision gives the same errors.
- **Example:**

  ```js
  console.log(m.f64.hermitianEigenvalues(2, rho).join(' '));
  ```

  Printed result:

  ```text
  0.25 0.75
  ```
- **Method:** It uses the cyclic Jacobi method with at most 64 sweeps.

### `hermitianEigensystem`

**In plain words:** Gives the eigenvalues and the matching eigenvectors of a Hermitian matrix. Use it when you need the directions too.

- **Call:** `m.f64.hermitianEigensystem(d, a)` returns an object: `values` and `vectors` (both `Float64Array`).
  - TypeScript: `hermitianEigensystem(d: number, a: RealBuffer): EigenResult`
  - Single precision: `m.f32.hermitianEigensystem(d, a)`. The arguments and the result type are the same. The module computes in single precision, then the wrapper returns the values as `Float64Array` or number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `d` | `number` | none | matrix size (a count, no unit), a whole number from 1 to 16 | a whole number from 1 to 16 |
  | `a` | `number[] or typed array` | none | a Hermitian matrix, `d*d` complex numbers | none beyond the meaning |

- **Result:** an object: `values` and `vectors` (both `Float64Array`). `values` in rising order; column k of `vectors` belongs to value k. The wrapper makes the C buffers `out` and `work` and the lengths for you.
- **Errors:** The call throws `LindbladError` when: The same causes as `hermitian_eigenvalues`, or `vectors` is too short. The error `input` names the bad input, and `reason` tells why. Correct that input and call again. Single precision gives the same errors.
- **Example:**

  ```js
  const r = m.f64.hermitianEigensystem(2, rho);
  console.log(r.values.join(' '));
  console.log(r.vectors.join(' '));
  ```

  Printed result:

  ```text
  0.25 0.75
  0 0 1 0 1 0 0 0
  ```
- **Method:** It uses the cyclic Jacobi method and keeps the rotations.

### `vonNeumannEntropy`

**In plain words:** Tells you how mixed a state is, in one number. 0 means pure; larger means more mixed.

- **Call:** `m.f64.vonNeumannEntropy(d, rho)` returns a number.
  - TypeScript: `vonNeumannEntropy(d: number, rho: RealBuffer): number`
  - Single precision: `m.f32.vonNeumannEntropy(d, rho)`. The arguments and the result type are the same. The module computes in single precision, then the wrapper returns the values as `Float64Array` or number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `d` | `number` | none | matrix size (a count, no unit), a whole number from 1 to 16 | a whole number from 1 to 16 |
  | `rho` | `number[] or typed array` | none | the state, Hermitian, `d*d` complex numbers | none beyond the meaning |

- **Result:** a number. A real number from 0 to ln(d), in natural units. The wrapper makes the C buffers `out` and `work` and the lengths for you.
- **Errors:** The call throws `LindbladError` when: `d` is 0 or above 16; `rho` is not Hermitian or has a NaN or infinite entry; `work` is too short; the method does not converge. The error `input` names the bad input, and `reason` tells why. Correct that input and call again. Single precision gives the same errors.
- **Example:**

  ```js
  console.log(m.f64.vonNeumannEntropy(2, rho));
  ```

  Printed result:

  ```text
  0.5623351446188083
  ```
- **Method:** It finds the eigenvalues and sums minus lambda times ln(lambda).

### `traceDistance`

**In plain words:** Tells you how well you can tell two states apart. 0 means equal; 1 means fully different.

- **Call:** `m.f64.traceDistance(d, rho, sigma)` returns a number.
  - TypeScript: `traceDistance(d: number, rho: RealBuffer, sigma: RealBuffer): number`
  - Single precision: `m.f32.traceDistance(d, rho, sigma)`. The arguments and the result type are the same. The module computes in single precision, then the wrapper returns the values as `Float64Array` or number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `d` | `number` | none | matrix size (a count, no unit), a whole number from 1 to 16 | a whole number from 1 to 16 |
  | `rho` | `number[] or typed array` | none | two Hermitian states, `d*d` complex numbers each | none beyond the meaning |
  | `sigma` | `number[] or typed array` | none | two Hermitian states, `d*d` complex numbers each | none beyond the meaning |

- **Result:** a number. A real number from 0 to 1 for true states. The wrapper makes the C buffers `out` and `work` and the lengths for you.
- **Errors:** The call throws `LindbladError` when: `d` is 0 or above 16; an input is not Hermitian or has a NaN or infinite entry; `work` is too short; the method does not converge. The error `input` names the bad input, and `reason` tells why. Correct that input and call again. Single precision gives the same errors.
- **Example:**

  ```js
  console.log(m.f64.traceDistance(2, rho, [0.5, 0, 0, 0, 0, 0, 0.5, 0]));
  ```

  Printed result:

  ```text
  0.25
  ```
- **Method:** It takes half of the sum of the sizes of the eigenvalues of rho minus sigma.

### `stateFidelity`

**In plain words:** Tells you how close two states are. 1 means equal; 0 means fully different.

- **Call:** `m.f64.stateFidelity(d, rho, sigma)` returns a number.
  - TypeScript: `stateFidelity(d: number, rho: RealBuffer, sigma: RealBuffer): number`
  - Single precision: `m.f32.stateFidelity(d, rho, sigma)`. The arguments and the result type are the same. The module computes in single precision, then the wrapper returns the values as `Float64Array` or number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `d` | `number` | none | matrix size (a count, no unit), a whole number from 1 to 16 | a whole number from 1 to 16 |
  | `rho` | `number[] or typed array` | none | two Hermitian states, `d*d` complex numbers each | none beyond the meaning |
  | `sigma` | `number[] or typed array` | none | two Hermitian states, `d*d` complex numbers each | none beyond the meaning |

- **Result:** a number. A real number from 0 to 1 for true states (the squared Uhlmann fidelity). The wrapper makes the C buffers `out` and `work` and the lengths for you.
- **Errors:** The call throws `LindbladError` when: `d` is 0 or above 16; an input is not Hermitian or has a NaN or infinite entry; `work` is too short; the method does not converge. The error `input` names the bad input, and `reason` tells why. Correct that input and call again. Single precision gives the same errors.
- **Example:**

  ```js
  console.log(m.f64.stateFidelity(2, rho, [0.5, 0, 0, 0, 0, 0, 0.5, 0]));
  ```

  Printed result:

  ```text
  0.9330127018922192
  ```
- **Method:** It computes the square of the sum of the square roots of the eigenvalues of sqrt(rho) sigma sqrt(rho).

### `complexExpm`

**In plain words:** Computes e to the power of a matrix times a number. Use it for exact evolution or for your own linear systems.

- **Call:** `m.f64.complexExpm(n, a, t)` returns a `Float64Array`.
  - TypeScript: `complexExpm(n: number, a: RealBuffer, t: number): Float64Array`
  - Single precision: `m.f32.complexExpm(n, a, t)`. The arguments and the result type are the same. The module computes in single precision, then the wrapper returns the values as `Float64Array` or number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `n` | `number` | none | matrix size, a whole number from 1 to 256 | a whole number from 1 to 256 |
  | `a` | `number[] or typed array` | none | a matrix, `n*n` complex numbers, all finite | finite |
  | `t` | `number` | none | a real number, finite, any sign | finite |

- **Result:** a `Float64Array`. `out` holds exp(t a). The wrapper makes the C buffers `out` and `work` and the lengths for you.
- **Errors:** The call throws `LindbladError` when: `n` is 0 or above 256; `a` or `t` is not finite; a slice is too short; the size of t a or of the result overflows. The error `input` names the bad input, and `reason` tells why. Correct that input and call again. Single precision gives the same errors.
- **Example:**

  ```js
  console.log(m.f64.complexExpm(1, [-1, 0], 1).join(' '));
  ```

  Printed result:

  ```text
  0.36787944117144233 0
  ```
- **Method:** It scales the matrix down, sums a Taylor polynomial and squares the result back.

### `propagator`

**In plain words:** Builds the matrix that moves any state forward by a time t. Use it when you move many states by the same time.

- **Call:** `m.f64.propagator(model, t)` returns a `Float64Array`.
  - TypeScript: `propagator(model: Model, t: number): Float64Array`
  - Single precision: `m.f32.propagator(model, t)`. The arguments and the result type are the same. The module computes in single precision, then the wrapper returns the values as `Float64Array` or number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `model.d` | `number` | none | matrix size (a count, no unit), a whole number from 1 to 16 | a whole number from 1 to 16 |
  | `model.h` | `RealBuffer` | time, or 1 per time (one unit that you choose) | the energy matrix, `d*d` complex numbers, row by row, in angular frequency units (rad per unit time); it must be Hermitian (see Words to know) | must be Hermitian (see Words to know) |
  | `model.jumps` | `RealBuffer` | none | all jump matrices one after the other, `rates.len()*d*d` complex numbers, no unit | none beyond the meaning |
  | `model.rates` | `RealBuffer` | 1 per unit time | one rate for each jump matrix, in 1 per unit time, each at least 0 | each at least 0 |
  | `t` | `number` | none | time, finite, any sign | finite |

- **Result:** a `Float64Array`. The matrix exp(S t) of the Liouvillian S. The wrapper makes the C buffers `out` and `work` and the lengths for you.
- **Errors:** The call throws `LindbladError` when: `t` is not finite; a slice is too short; the result overflows. The error `input` names the bad input, and `reason` tells why. Correct that input and call again. Single precision gives the same errors.
- **Example:**

  ```js
  const p = m.f64.propagator(model, 1);
  console.log(p.length, p.slice(0, 8).join(' '));
  ```

  Printed result:

  ```text
  32 1 0 0 0 0 0 0.39346934028736663 0
  ```
- **Method:** It takes the matrix exponential of the Liouvillian times t.

### `evolveExact`

**In plain words:** Gives the state after a time t, with no step error. Use it for small systems when you want the best answer.

- **Call:** `m.f64.evolveExact(model, rho0, t)` returns a `Float64Array`.
  - TypeScript: `evolveExact(model: Model, rho0: RealBuffer, t: number): Float64Array`
  - Single precision: `m.f32.evolveExact(model, rho0, t)`. The arguments and the result type are the same. The module computes in single precision, then the wrapper returns the values as `Float64Array` or number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `model.d` | `number` | none | matrix size (a count, no unit), a whole number from 1 to 16 | a whole number from 1 to 16 |
  | `model.h` | `RealBuffer` | time, or 1 per time (one unit that you choose) | the energy matrix, `d*d` complex numbers, row by row, in angular frequency units (rad per unit time); it must be Hermitian (see Words to know) | must be Hermitian (see Words to know) |
  | `model.jumps` | `RealBuffer` | none | all jump matrices one after the other, `rates.len()*d*d` complex numbers, no unit | none beyond the meaning |
  | `model.rates` | `RealBuffer` | 1 per unit time | one rate for each jump matrix, in 1 per unit time, each at least 0 | each at least 0 |
  | `rho0` | `number[] or typed array` | none | the start state, `d*d` complex numbers, all finite | finite |
  | `t` | `number` | none | time, finite, any sign | finite |

- **Result:** a `Float64Array`. `out` holds the state at time t. The wrapper makes the C buffers `out` and `work` and the lengths for you.
- **Errors:** The call throws `LindbladError` when: `rho0` or `t` is not finite; a slice is too short; the result overflows. The error `input` names the bad input, and `reason` tells why. Correct that input and call again. Single precision gives the same errors.
- **Example:**

  ```js
  console.log(m.f64.evolveExact(model, rho, 1).join(' '));
  ```

  Printed result:

  ```text
  0.8483673350718417 0 0 0 0 0 0.1516326649281584 0
  ```
- **Method:** It applies the propagator to the start state.

### `evolveRk4`

**In plain words:** Gives the state after a time t, by a fixed number of equal steps. Use it when you want a fast, simple answer and know the step size is small enough.

- **Call:** `m.f64.evolveRk4(model, rho0, t, steps)` returns a `Float64Array`.
  - TypeScript: `evolveRk4(model: Model, rho0: RealBuffer, t: number, steps: number): Float64Array`
  - Single precision: `m.f32.evolveRk4(model, rho0, t, steps)`. The arguments and the result type are the same. The module computes in single precision, then the wrapper returns the values as `Float64Array` or number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `model.d` | `number` | none | matrix size (a count, no unit), a whole number from 1 to 16 | a whole number from 1 to 16 |
  | `model.h` | `RealBuffer` | time, or 1 per time (one unit that you choose) | the energy matrix, `d*d` complex numbers, row by row, in angular frequency units (rad per unit time); it must be Hermitian (see Words to know) | must be Hermitian (see Words to know) |
  | `model.jumps` | `RealBuffer` | none | all jump matrices one after the other, `rates.len()*d*d` complex numbers, no unit | none beyond the meaning |
  | `model.rates` | `RealBuffer` | 1 per unit time | one rate for each jump matrix, in 1 per unit time, each at least 0 | each at least 0 |
  | `rho0` | `number[] or typed array` | none | the start state, `d*d` complex numbers | none beyond the meaning |
  | `t` | `number` | none | time, finite | finite |
  | `steps` | `number` | none | number of steps, a whole number from 1 to 1048576 | a whole number from 1 to 1048576 |

- **Result:** a `Float64Array`. `out` holds the state at time t. The wrapper makes the C buffers `out` and `work` and the lengths for you.
- **Errors:** The call throws `LindbladError` when: `rho0` or `t` is not finite; `steps` is 0 or above 1048576; a slice is too short. The error `input` names the bad input, and `reason` tells why. Correct that input and call again. Single precision gives the same errors.
- **Example:**

  ```js
  console.log(m.f64.evolveRk4(model, rho, 1, 100).join(' '));
  ```

  Printed result:

  ```text
  0.8483673350714446 0 0 0 0 0 0.15163266492855484 0
  ```
- **Method:** It uses the classical fourth-order Runge-Kutta method.

### `evolveRk4Driven`

**In plain words:** Does the same as `evolve_rk4`, but the energy changes with a cosine drive. Use it for a system under a periodic field.

- **Call:** `m.f64.evolveRk4Driven(model, h1, omega, rho0, t, steps)` returns a `Float64Array`.
  - TypeScript: `evolveRk4Driven(model: Model, h1: RealBuffer, omega: number, rho0: RealBuffer, t: number, steps: number): Float64Array`
  - Single precision: `m.f32.evolveRk4Driven(model, h1, omega, rho0, t, steps)`. The arguments and the result type are the same. The module computes in single precision, then the wrapper returns the values as `Float64Array` or number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `model.d` | `number` | none | matrix size (a count, no unit), a whole number from 1 to 16 | a whole number from 1 to 16 |
  | `model.h` | `RealBuffer` | time, or 1 per time (one unit that you choose) | the energy matrix, `d*d` complex numbers, row by row, in angular frequency units (rad per unit time); it must be Hermitian (see Words to know) | must be Hermitian (see Words to know) |
  | `model.jumps` | `RealBuffer` | none | all jump matrices one after the other, `rates.len()*d*d` complex numbers, no unit | none beyond the meaning |
  | `model.rates` | `RealBuffer` | 1 per unit time | one rate for each jump matrix, in 1 per unit time, each at least 0 | each at least 0 |
  | `h1` | `number[] or typed array` | none | the drive matrix, Hermitian, `d*d` complex numbers, same unit as `h` | none beyond the meaning |
  | `omega` | `number` | time, or 1 per time (one unit that you choose) | drive angular frequency, rad per unit time, finite, any sign | finite |
  | `rho0` | `number[] or typed array` | none | the start state, `d*d` complex numbers | none beyond the meaning |
  | `t` | `number` | none | time, finite | finite |
  | `steps` | `number` | none | whole number from 1 to 1048576 | whole number from 1 to 1048576 |

- **Result:** a `Float64Array`. `out` holds the state at time t. The wrapper makes the C buffers `out` and `work` and the lengths for you.
- **Errors:** The call throws `LindbladError` when: `h1` is not Hermitian; `omega`, `rho0` or `t` is not finite; `steps` is out of range; a slice is too short. The error `input` names the bad input, and `reason` tells why. Correct that input and call again. Single precision gives the same errors.
- **Example:**

  ```js
  const h1 = [0, 0, 1, 0, 1, 0, 0, 0];
  console.log(m.f64.evolveRk4Driven(model, h1, 2, rho, 1, 200).join(' '));
  ```

  Printed result:

  ```text
  0.7768027089644078 0 -0.13047862342828145 0.12902496435836808 -0.13047862342828145 -0.12902496435836808 0.22319729103559197 0
  ```
- **Method:** It uses the fourth-order Runge-Kutta method with the energy H + cos(omega s) H1.

### `evolveAdaptive`

**In plain words:** Gives the state after a time t, and picks the step size for you to meet an error limit. Use it when you do not know a good step size.

- **Call:** `m.f64.evolveAdaptive(model, rho0, t, tol)` returns an object: `steps` (a count) and `out` (a `Float64Array`).
  - TypeScript: `evolveAdaptive(model: Model, rho0: RealBuffer, t: number, tol: number): AdaptiveResult`
  - Single precision: `m.f32.evolveAdaptive(model, rho0, t, tol)`. The arguments and the result type are the same. The module computes in single precision, then the wrapper returns the values as `Float64Array` or number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `model.d` | `number` | none | matrix size (a count, no unit), a whole number from 1 to 16 | a whole number from 1 to 16 |
  | `model.h` | `RealBuffer` | time, or 1 per time (one unit that you choose) | the energy matrix, `d*d` complex numbers, row by row, in angular frequency units (rad per unit time); it must be Hermitian (see Words to know) | must be Hermitian (see Words to know) |
  | `model.jumps` | `RealBuffer` | none | all jump matrices one after the other, `rates.len()*d*d` complex numbers, no unit | none beyond the meaning |
  | `model.rates` | `RealBuffer` | 1 per unit time | one rate for each jump matrix, in 1 per unit time, each at least 0 | each at least 0 |
  | `rho0` | `number[] or typed array` | none | the start state, `d*d` complex numbers | none beyond the meaning |
  | `t` | `number` | none | time, finite, at least 0 | finite |
  | `tol` | `number` | none | the error limit, relative, finite, from 64 times the machine precision to 1/16 | finite |

- **Result:** an object: `steps` (a count) and `out` (a `Float64Array`). `out` holds the state at time t. The function returns the number of accepted steps. The wrapper makes the C buffers `out` and `work` and the lengths for you.
- **Errors:** The call throws `LindbladError` when: `t` is negative; `tol` is out of range; `rho0` is not finite; a slice is too short; the method needs more than 100000 attempts. The error `input` names the bad input, and `reason` tells why. Correct that input and call again. Single precision gives the same errors.
- **Example:**

  ```js
  const r = m.f64.evolveAdaptive(model, rho, 1, 1e-8);
  console.log(r.steps, r.out.join(' '));
  ```

  Printed result:

  ```text
  6 0.8483673344692195 0 0 0 0 0 0.15163266553078047 0
  ```
- **Method:** It uses the Dormand-Prince 5(4) pair and changes the step size from the error estimate.

### `steadyState`

**In plain words:** Tells you the state that the system reaches after a long time. Use it to see the end point without a time loop.

- **Call:** `m.f64.steadyState(model)` returns a `Float64Array`.
  - TypeScript: `steadyState(model: Model): Float64Array`
  - Single precision: `m.f32.steadyState(model)`. The arguments and the result type are the same. The module computes in single precision, then the wrapper returns the values as `Float64Array` or number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `model.d` | `number` | none | matrix size (a count, no unit), a whole number from 1 to 16 | a whole number from 1 to 16 |
  | `model.h` | `RealBuffer` | time, or 1 per time (one unit that you choose) | the energy matrix, `d*d` complex numbers, row by row, in angular frequency units (rad per unit time); it must be Hermitian (see Words to know) | must be Hermitian (see Words to know) |
  | `model.jumps` | `RealBuffer` | none | all jump matrices one after the other, `rates.len()*d*d` complex numbers, no unit | none beyond the meaning |
  | `model.rates` | `RealBuffer` | 1 per unit time | one rate for each jump matrix, in 1 per unit time, each at least 0 | each at least 0 |

- **Result:** a `Float64Array`. `out` holds the steady state, with trace 1. The wrapper makes the C buffers `out` and `work` and the lengths for you.
- **Errors:** The call throws `LindbladError` when: A slice is too short, or the steady state is not unique (for example a model with no loss). The error `input` names the bad input, and `reason` tells why. Correct that input and call again. Single precision gives the same errors.
- **Example:**

  ```js
  console.log(m.f64.steadyState(model).join(' '));
  ```

  Printed result:

  ```text
  1 0 0 0 0 0 0 0
  ```
- **Method:** It solves the Liouvillian equation with the trace row by Gaussian elimination.

### `twoTimeCorrelation`

**In plain words:** Tells you how a measurement now relates to a measurement after a delay. Use it for spectra and decay times.

- **Call:** `m.f64.twoTimeCorrelation(model, a, b, rho, tau)` returns an object `{ re, im }` of two numbers.
  - TypeScript: `twoTimeCorrelation(model: Model, a: RealBuffer, b: RealBuffer, rho: RealBuffer, tau: number): Complex`
  - Single precision: `m.f32.twoTimeCorrelation(model, a, b, rho, tau)`. The arguments and the result type are the same. The module computes in single precision, then the wrapper returns the values as `Float64Array` or number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `model.d` | `number` | none | matrix size (a count, no unit), a whole number from 1 to 16 | a whole number from 1 to 16 |
  | `model.h` | `RealBuffer` | time, or 1 per time (one unit that you choose) | the energy matrix, `d*d` complex numbers, row by row, in angular frequency units (rad per unit time); it must be Hermitian (see Words to know) | must be Hermitian (see Words to know) |
  | `model.jumps` | `RealBuffer` | none | all jump matrices one after the other, `rates.len()*d*d` complex numbers, no unit | none beyond the meaning |
  | `model.rates` | `RealBuffer` | 1 per unit time | one rate for each jump matrix, in 1 per unit time, each at least 0 | each at least 0 |
  | `a` | `number[] or typed array` | none | two measurement matrices, `d*d` complex numbers each | none beyond the meaning |
  | `b` | `number[] or typed array` | none | two measurement matrices, `d*d` complex numbers each | none beyond the meaning |
  | `rho` | `number[] or typed array` | none | the state, `d*d` complex numbers | none beyond the meaning |
  | `tau` | `number` | none | the delay, finite, at least 0 | finite |

- **Result:** an object `{ re, im }` of two numbers. One complex number, C(tau). The wrapper makes the C buffers `out` and `work` and the lengths for you.
- **Errors:** The call throws `LindbladError` when: An input is not finite; `tau` is negative; `work` is too short; the exponential overflows. The error `input` names the bad input, and `reason` tells why. Correct that input and call again. Single precision gives the same errors.
- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.twoTimeCorrelation(model, raise, lower, rho, 0.5)));
  ```

  Printed result:

  ```text
  {"re":0.193615973157627,"im":0.10577288820954012}
  ```
- **Method:** It uses the quantum regression rule with the propagator.

### `correlationSeries`

**In plain words:** Does the same for many equally spaced delays. Use it to draw a whole curve.

- **Call:** `m.f64.correlationSeries(model, a, b, rho, dtau, samples)` returns a `Float64Array`.
  - TypeScript: `correlationSeries(model: Model, a: RealBuffer, b: RealBuffer, rho: RealBuffer, dtau: number, samples: number): Float64Array`
  - Single precision: `m.f32.correlationSeries(model, a, b, rho, dtau, samples)`. The arguments and the result type are the same. The module computes in single precision, then the wrapper returns the values as `Float64Array` or number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `model.d` | `number` | none | matrix size (a count, no unit), a whole number from 1 to 16 | a whole number from 1 to 16 |
  | `model.h` | `RealBuffer` | time, or 1 per time (one unit that you choose) | the energy matrix, `d*d` complex numbers, row by row, in angular frequency units (rad per unit time); it must be Hermitian (see Words to know) | must be Hermitian (see Words to know) |
  | `model.jumps` | `RealBuffer` | none | all jump matrices one after the other, `rates.len()*d*d` complex numbers, no unit | none beyond the meaning |
  | `model.rates` | `RealBuffer` | 1 per unit time | one rate for each jump matrix, in 1 per unit time, each at least 0 | each at least 0 |
  | `a` | `number[] or typed array` | none | two measurement matrices, `d*d` complex numbers each | none beyond the meaning |
  | `b` | `number[] or typed array` | none | two measurement matrices, `d*d` complex numbers each | none beyond the meaning |
  | `rho` | `number[] or typed array` | none | the state, `d*d` complex numbers | none beyond the meaning |
  | `dtau` | `number` | none | the gap between delays, finite, at least 0 | finite |
  | `samples` | `number` | none | the number of delays | none beyond the meaning |

- **Result:** a `Float64Array`. `out[m]` holds C(m times dtau). The wrapper makes the C buffers `out` and `work` and the lengths for you.
- **Errors:** The call throws `LindbladError` when: An input is not finite; `dtau` is negative; `out` is empty; `work` is too short; the exponential overflows. The error `input` names the bad input, and `reason` tells why. Correct that input and call again. Single precision gives the same errors.
- **Example:**

  ```js
  console.log(m.f64.correlationSeries(model, raise, lower, rho, 0.5, 3).join(' '));
  ```

  Printed result:

  ```text
  0.25 0 0.193615973157627 0.10577288820954012 0.10519696472634826 0.163834565475064
  ```
- **Method:** It computes the propagator for `dtau` once and applies it again for each next delay.

### `qubitRelaxation`

**In plain words:** Tells you how a free qubit decays and loses its phase over time.

- **Call:** `m.f64.qubitRelaxation(gamma1, gamma_phi, omega, rho0, t)` returns a `Float64Array`.
  - TypeScript: `qubitRelaxation(gamma1: number, gamma_phi: number, omega: number, rho0: RealBuffer, t: number): Float64Array`
  - Single precision: `m.f32.qubitRelaxation(gamma1, gamma_phi, omega, rho0, t)`. The arguments and the result type are the same. The module computes in single precision, then the wrapper returns the values as `Float64Array` or number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `gamma1` | `number` | time, or 1 per time (one unit that you choose) | decay rate, 1 per unit time, at least 0 | at least 0 |
  | `gamma_phi` | `number` | time, or 1 per time (one unit that you choose) | dephasing rate, 1 per unit time, at least 0 | at least 0 |
  | `omega` | `number` | time, or 1 per time (one unit that you choose) | qubit angular frequency, rad per unit time, finite | finite |
  | `rho0` | `number[] or typed array` | none | the start state, 4 complex numbers, Hermitian | none beyond the meaning |
  | `t` | `number` | none | time, finite, at least 0 | finite |

- **Result:** a `Float64Array`. `out` holds the state at time t. The wrapper makes the C buffers `out` and `work` and the lengths for you.
- **Errors:** The call throws `LindbladError` when: A rate is negative, `omega` or `t` is not finite or negative, `rho0` is not Hermitian, or `out` is too short. The error `input` names the bad input, and `reason` tells why. Correct that input and call again. Single precision gives the same errors.
- **Example:**

  ```js
  console.log(m.f64.qubitRelaxation(1, 0, 0, rho, 1).join(' '));
  ```

  Printed result:

  ```text
  0.9080301397071394 0 0 0 0 0 0.09196986029286058 0
  ```
- **Method:** It uses the closed formulas with exp(-gamma1 t) and exp(-gamma2 t).

### `qubitThermalRelaxation`

**In plain words:** Tells you how a qubit in a warm bath moves to heat balance.

- **Call:** `m.f64.qubitThermalRelaxation(gamma1, nbar, gamma_phi, omega, rho0, t)` returns a `Float64Array`.
  - TypeScript: `qubitThermalRelaxation(gamma1: number, nbar: number, gamma_phi: number, omega: number, rho0: RealBuffer, t: number): Float64Array`
  - Single precision: `m.f32.qubitThermalRelaxation(gamma1, nbar, gamma_phi, omega, rho0, t)`. The arguments and the result type are the same. The module computes in single precision, then the wrapper returns the values as `Float64Array` or number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `gamma1` | `number` | time, or 1 per time (one unit that you choose) | decay rate, 1 per unit time, at least 0 | at least 0 |
  | `nbar` | `number` | none | mean number of bath quanta, at least 0 | at least 0 |
  | `gamma_phi` | `number` | none | dephasing rate, at least 0 | at least 0 |
  | `omega` | `number` | none | angular frequency, finite | finite |
  | `rho0` | `number[] or typed array` | none | the start state, 4 complex numbers, Hermitian | none beyond the meaning |
  | `t` | `number` | none | time, finite, at least 0 | finite |

- **Result:** a `Float64Array`. `out` holds the state at time t. The wrapper makes the C buffers `out` and `work` and the lengths for you.
- **Errors:** The call throws `LindbladError` when: A rate or `nbar` is negative; `omega` or `t` is not finite; `rho0` is not Hermitian; `out` is too short; a result is not finite. The error `input` names the bad input, and `reason` tells why. Correct that input and call again. Single precision gives the same errors.
- **Example:**

  ```js
  console.log(m.f64.qubitThermalRelaxation(1, 0.5, 0, 0, rho, 1).join(' '));
  ```

  Printed result:

  ```text
  0.75 0 0 0 0 0 0.25 0
  ```
- **Method:** It uses the closed formulas with the total rate gamma1 (2 nbar + 1).

### `drivenQubitSteadyState`

**In plain words:** Tells you the state that a qubit reaches under a steady drive with loss.

- **Call:** `m.f64.drivenQubitSteadyState(omega_rabi, detuning, gamma1, gamma_phi)` returns a `Float64Array`.
  - TypeScript: `drivenQubitSteadyState(omega_rabi: number, detuning: number, gamma1: number, gamma_phi: number): Float64Array`
  - Single precision: `m.f32.drivenQubitSteadyState(omega_rabi, detuning, gamma1, gamma_phi)`. The arguments and the result type are the same. The module computes in single precision, then the wrapper returns the values as `Float64Array` or number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `omega_rabi` | `number` | time, or 1 per time (one unit that you choose) | drive strength, rad per unit time, finite | finite |
  | `detuning` | `number` | time, or 1 per time (one unit that you choose) | drive minus qubit frequency, rad per unit time, finite | finite |
  | `gamma1` | `number` | none | decay rate, above 0 | above 0 |
  | `gamma_phi` | `number` | none | dephasing rate, at least 0 | at least 0 |

- **Result:** a `Float64Array`. `out` holds the steady state. The wrapper makes the C buffers `out` and `work` and the lengths for you.
- **Errors:** The call throws `LindbladError` when: `gamma1` is 0 or negative; `gamma_phi` is negative; an input is not finite; `out` is too short. The error `input` names the bad input, and `reason` tells why. Correct that input and call again. Single precision gives the same errors.
- **Example:**

  ```js
  console.log(m.f64.drivenQubitSteadyState(1, 0, 1, 0).join(' '));
  ```

  Printed result:

  ```text
  0.6666666666666666 0 0 0.3333333333333333 0 -0.3333333333333333 0.3333333333333333 0
  ```
- **Method:** It uses the closed solution of the optical Bloch equations.

### `blochVector`

**In plain words:** Turns a qubit state into three coordinates on a ball. Use it to draw the state.

- **Call:** `m.f64.blochVector(rho)` returns a `Float64Array`.
  - TypeScript: `blochVector(rho: RealBuffer): Float64Array`
  - Single precision: `m.f32.blochVector(rho)`. The arguments and the result type are the same. The module computes in single precision, then the wrapper returns the values as `Float64Array` or number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `rho` | `number[] or typed array` | none | the state, 4 complex numbers, Hermitian | none beyond the meaning |

- **Result:** a `Float64Array`. `out` holds x, y and z. The wrapper makes the C buffers `out` and `work` and the lengths for you.
- **Errors:** The call throws `LindbladError` when: `rho` is not Hermitian or not finite, or `out` is too short. The error `input` names the bad input, and `reason` tells why. Correct that input and call again. Single precision gives the same errors.
- **Example:**

  ```js
  console.log(m.f64.blochVector(rho).join(' '));
  ```

  Printed result:

  ```text
  0 0 -0.5
  ```
- **Method:** It takes x = 2 Re r10, y = 2 Im r10 and z = r11 - r00.

### `blochState`

**In plain words:** Turns three ball coordinates into a qubit state. It is the reverse of `bloch_vector`.

- **Call:** `m.f64.blochState(x, y, z)` returns a `Float64Array`.
  - TypeScript: `blochState(x: number, y: number, z: number): Float64Array`
  - Single precision: `m.f32.blochState(x, y, z)`. The arguments and the result type are the same. The module computes in single precision, then the wrapper returns the values as `Float64Array` or number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `x` | `number` | none | the coordinates, finite | finite |
  | `y` | `number` | none | the coordinates, finite | finite |
  | `z` | `number` | none | the coordinates, finite | finite |

- **Result:** a `Float64Array`. `out` holds the state. The wrapper makes the C buffers `out` and `work` and the lengths for you.
- **Errors:** The call throws `LindbladError` when: A coordinate is not finite, or `out` is too short. The error `input` names the bad input, and `reason` tells why. Correct that input and call again. Single precision gives the same errors.
- **Example:**

  ```js
  console.log(m.f64.blochState(0, 0, 1).join(' '));
  ```

  Printed result:

  ```text
  0 0 0 0 0 0 1 0
  ```
- **Method:** It puts (1-z)/2 and (1+z)/2 on the diagonal and (x + i y)/2 below it.

### `normalizeKet`

**In plain words:** Scales a state vector so its length is 1.

- **Call:** `m.f64.normalizeKet(d, psi)` returns an object: `norm` (a number) and `out` (a `Float64Array`).
  - TypeScript: `normalizeKet(d: number, psi: RealBuffer): NormalizeResult`
  - Single precision: `m.f32.normalizeKet(d, psi)`. The arguments and the result type are the same. The module computes in single precision, then the wrapper returns the values as `Float64Array` or number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `d` | `number` | none | matrix size (a count, no unit), a whole number from 1 to 16 | a whole number from 1 to 16 |
  | `psi` | `number[] or typed array` | none | a vector, `d` complex numbers, finite | finite |

- **Result:** an object: `norm` (a number) and `out` (a `Float64Array`). `out` holds the scaled vector. The function returns the old length. The wrapper makes the C buffers `out` and `work` and the lengths for you.
- **Errors:** The call throws `LindbladError` when: `d` is out of range; `psi` is not finite; `out` is too short; `psi` is the zero vector. The error `input` names the bad input, and `reason` tells why. Correct that input and call again. Single precision gives the same errors.
- **Example:**

  ```js
  const r = m.f64.normalizeKet(2, [3, 0, 4, 0]);
  console.log(r.norm, r.out.join(' '));
  ```

  Printed result:

  ```text
  5 0.6 0 0.8 0
  ```
- **Method:** It divides the vector by its length.

### `jumpProbabilities`

**In plain words:** Tells you how likely each loss channel is to fire now.

- **Call:** `m.f64.jumpProbabilities(model, psi)` returns an object: `total` (a number) and `out` (a `Float64Array`).
  - TypeScript: `jumpProbabilities(model: Model, psi: RealBuffer): ProbabilitiesResult`
  - Single precision: `m.f32.jumpProbabilities(model, psi)`. The arguments and the result type are the same. The module computes in single precision, then the wrapper returns the values as `Float64Array` or number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `model.d` | `number` | none | matrix size (a count, no unit), a whole number from 1 to 16 | a whole number from 1 to 16 |
  | `model.h` | `RealBuffer` | time, or 1 per time (one unit that you choose) | the energy matrix, `d*d` complex numbers, row by row, in angular frequency units (rad per unit time); it must be Hermitian (see Words to know) | must be Hermitian (see Words to know) |
  | `model.jumps` | `RealBuffer` | none | all jump matrices one after the other, `rates.len()*d*d` complex numbers, no unit | none beyond the meaning |
  | `model.rates` | `RealBuffer` | 1 per unit time | one rate for each jump matrix, in 1 per unit time, each at least 0 | each at least 0 |
  | `psi` | `number[] or typed array` | none | a state vector, `d` complex numbers | none beyond the meaning |

- **Result:** an object: `total` (a number) and `out` (a `Float64Array`). `out[k]` is the rate of channel k, in 1 per unit time. The function returns the total. The wrapper makes the C buffers `out` and `work` and the lengths for you.
- **Errors:** The call throws `LindbladError` when: `psi` is not finite, or `out` is too short. The error `input` names the bad input, and `reason` tells why. Correct that input and call again. Single precision gives the same errors.
- **Example:**

  ```js
  const r = m.f64.jumpProbabilities(model, psi);
  console.log(r.total, r.out.join(' '));
  ```

  Printed result:

  ```text
  0.5 0.5
  ```
- **Method:** It takes rate k times the squared length of jump matrix k applied to `psi`.

### `applyJump`

**In plain words:** Gives the state right after one loss channel fired.

- **Call:** `m.f64.applyJump(model, which, psi)` returns a `Float64Array`.
  - TypeScript: `applyJump(model: Model, which: number, psi: RealBuffer): Float64Array`
  - Single precision: `m.f32.applyJump(model, which, psi)`. The arguments and the result type are the same. The module computes in single precision, then the wrapper returns the values as `Float64Array` or number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `model.d` | `number` | none | matrix size (a count, no unit), a whole number from 1 to 16 | a whole number from 1 to 16 |
  | `model.h` | `RealBuffer` | time, or 1 per time (one unit that you choose) | the energy matrix, `d*d` complex numbers, row by row, in angular frequency units (rad per unit time); it must be Hermitian (see Words to know) | must be Hermitian (see Words to know) |
  | `model.jumps` | `RealBuffer` | none | all jump matrices one after the other, `rates.len()*d*d` complex numbers, no unit | none beyond the meaning |
  | `model.rates` | `RealBuffer` | 1 per unit time | one rate for each jump matrix, in 1 per unit time, each at least 0 | each at least 0 |
  | `which` | `number` | none | the channel number, below `jump_count` | below `jump_count` |
  | `psi` | `number[] or typed array` | none | a state vector, `d` complex numbers | none beyond the meaning |

- **Result:** a `Float64Array`. `out` holds the new vector with length 1. The wrapper makes the C buffers `out` and `work` and the lengths for you.
- **Errors:** The call throws `LindbladError` when: `which` is too large; `psi` is not finite; `out` is too short; the channel gives the zero vector. The error `input` names the bad input, and `reason` tells why. Correct that input and call again. Single precision gives the same errors.
- **Example:**

  ```js
  console.log(m.f64.applyJump(model, 0, psi).join(' '));
  ```

  Printed result:

  ```text
  1 0 0 0
  ```
- **Method:** It applies the jump matrix and scales the result to length 1.

### `noJumpEvolve`

**In plain words:** Tells you how a state evolves while no jump happens, and how likely that is.

- **Call:** `m.f64.noJumpEvolve(model, psi, t)` returns an object: `survival` (a number) and `out` (a `Float64Array`).
  - TypeScript: `noJumpEvolve(model: Model, psi: RealBuffer, t: number): NoJumpResult`
  - Single precision: `m.f32.noJumpEvolve(model, psi, t)`. The arguments and the result type are the same. The module computes in single precision, then the wrapper returns the values as `Float64Array` or number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `model.d` | `number` | none | matrix size (a count, no unit), a whole number from 1 to 16 | a whole number from 1 to 16 |
  | `model.h` | `RealBuffer` | time, or 1 per time (one unit that you choose) | the energy matrix, `d*d` complex numbers, row by row, in angular frequency units (rad per unit time); it must be Hermitian (see Words to know) | must be Hermitian (see Words to know) |
  | `model.jumps` | `RealBuffer` | none | all jump matrices one after the other, `rates.len()*d*d` complex numbers, no unit | none beyond the meaning |
  | `model.rates` | `RealBuffer` | 1 per unit time | one rate for each jump matrix, in 1 per unit time, each at least 0 | each at least 0 |
  | `psi` | `number[] or typed array` | none | a state vector, `d` complex numbers | none beyond the meaning |
  | `t` | `number` | none | time, finite, at least 0 | finite |

- **Result:** an object: `survival` (a number) and `out` (a `Float64Array`). `out` holds the vector, not scaled. The function returns its squared length: the chance of no jump up to time t. The wrapper makes the C buffers `out` and `work` and the lengths for you.
- **Errors:** The call throws `LindbladError` when: `psi` or `t` is not finite; `t` is negative; a slice is too short. The error `input` names the bad input, and `reason` tells why. Correct that input and call again. Single precision gives the same errors.
- **Example:**

  ```js
  const r = m.f64.noJumpEvolve(model, psi, 1);
  console.log(r.survival, r.out.join(' '));
  ```

  Printed result:

  ```text
  0.6065306597126335 0 0 0.42078785890539305 -0.655338261900256
  ```
- **Method:** It applies exp(-i H_eff t) to the vector.

### `jumpTrajectory`

**In plain words:** Follows one random history of the system up to time t. You give the random numbers.

- **Call:** `m.f64.jumpTrajectory(model, psi0, t, uniforms)` returns an object: `count` (the number of jumps) and `out` (a `Float64Array`).
  - TypeScript: `jumpTrajectory(model: Model, psi0: RealBuffer, t: number, uniforms: RealBuffer): TrajectoryResult`
  - Single precision: `m.f32.jumpTrajectory(model, psi0, t, uniforms)`. The arguments and the result type are the same. The module computes in single precision, then the wrapper returns the values as `Float64Array` or number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | ---- | ---- | ---- | ------- | ------ |
  | `model.d` | `number` | none | matrix size (a count, no unit), a whole number from 1 to 16 | a whole number from 1 to 16 |
  | `model.h` | `RealBuffer` | time, or 1 per time (one unit that you choose) | the energy matrix, `d*d` complex numbers, row by row, in angular frequency units (rad per unit time); it must be Hermitian (see Words to know) | must be Hermitian (see Words to know) |
  | `model.jumps` | `RealBuffer` | none | all jump matrices one after the other, `rates.len()*d*d` complex numbers, no unit | none beyond the meaning |
  | `model.rates` | `RealBuffer` | 1 per unit time | one rate for each jump matrix, in 1 per unit time, each at least 0 | each at least 0 |
  | `psi0` | `number[] or typed array` | none | the start vector, `d` complex numbers | none beyond the meaning |
  | `t` | `number` | none | time, finite, at least 0 | finite |
  | `uniforms` | `number[] or typed array` | none | random numbers, each above 0 and below 1; use two for each jump and the list must be long enough | each above 0 and below 1 |

- **Result:** an object: `count` (the number of jumps) and `out` (a `Float64Array`). `out` holds the vector at time t, with length 1. The function returns the number of jumps. The wrapper makes the C buffers `out` and `work` and the lengths for you.
- **Errors:** The call throws `LindbladError` when: An input is not valid; a slice is too short; `psi0` is the zero vector; the random numbers run out; there are more than 4096 jumps. The error `input` names the bad input, and `reason` tells why. Correct that input and call again. Single precision gives the same errors.
- **Example:**

  ```js
  const r = m.f64.jumpTrajectory(model, psi, 4, [0.5, 0.5, 0.5, 0.5, 0.5, 0.5]);
  console.log(r.count, r.out.join(' '));
  ```

  Printed result:

  ```text
  1 0.18345697474329808 -0.9830277404112444 0 0
  ```
- **Method:** It finds each waiting time by bisection and picks the channel from the second random number.

## Errors

A failed call throws `LindbladError`, a subclass of `Error`. It has these fields:

- `status`: the full C return code.
- `code`: the name of the error kind (`invalid_input`, `no_value`, `null_pointer`, `panic`, `unknown_error` or `bad_call`).
- `input`: the name of the bad input.
- `reason`: why the input is bad.
- `detail`: an object with the fields of the C error record (`code`, `set`, `expected`, `found`, `index`, `expected_value`, `found_value`, `field` and `reason`).

`STATUS` holds the kinds: `OK`, `INVALID_INPUT`, `NO_VALUE`, `NULL_POINTER`, `PANIC`, `UNKNOWN_ERROR` and `BAD_CALL`. An unknown function name given to `call` gives status 100 (`BAD_CALL`) before any module call. A wrong input, for example a size `d` of 0, gives `invalid_input`; `no_value` means that the method found no result.

## Number types

Plain calls take JavaScript numbers. Use `m.f64` for double precision or `m.f32` for
single precision. Both return copied `Float64Array` buffers; each component of a
single-precision result is a single-precision value held in a JavaScript number.
Complex numbers use `{ re, im }` or interleaved real and imaginary buffer entries.

The ending `F32` selects single-precision computation on either object. It rounds
real inputs with `Math.fround`, including buffer and model components. Counts such
as dimensions and step counts stay integers. A finite value outside the range of
single precision gives an error.

```js
console.log(m.f64.blochStateF32(0, 0, -1)[0]); // -> 1
```

The ending `Ratio` takes each scalar real input as a signed 64-bit `bigint` or a
ratio `{ num, den }` with signed 64-bit `bigint` parts. You can mix both forms.
A ratio is rounded once to double precision before the plain call. An integer
that double precision cannot hold exactly, a zero denominator, or a part outside
the signed 64-bit range gives an error. Buffers, complex values and models keep
their plain types. The ending `I64` takes only `bigint` for these scalar inputs.
Results use the precision of the object on which you call the form. The current
number-form table has no exact ratio outputs for this binding; all results have
the plain return types. A future exact output would use `{ num, den }`.

```js
console.log(m.f64.blochStateRatio(0n, { num: 0n, den: 1n }, -1n)[0]); // -> 1
console.log(m.f64.blochStateI64(0n, 0n, -1n)[0]); // -> 1
```

All present named functions have an `F32` form. `Ratio` and `I64` exist for calls
with scalar real inputs. They do not exist for functions whose only real inputs
are inside a complex value, matrix, ket or model: the present binding carries
those as numeric buffers and structures, without exact-number scratch storage
in the library. Dimension-only calls already take integer counts. Batch functions
and batch kernels are absent from this binding because its ABI has no batch
operation or caller-owned batch scratch buffers. The table's `-` forms stay absent.

The excluded operations are `bloch_state_batch`, `bloch_vector_batch`,
`driven_qubit_steady_state_batch`, `batch_kernel` and `force_scalar_kernel`.
They need batch buffers or kernel controls which the present ABI does not expose.

All formulas use `hbar = 1`. Times and rates use one consistent unit that you choose.

## Accuracy

The tests compare the results with values recorded from an independent high-precision calculation. They also compare the module output with the Rust library bit for bit.

The validation report of the repository gives an error limit for each function, in units of machine epsilon (the smallest relative step of the number type). The largest error found is 1651601581018.6 for double precision (function `evolveAdaptive`) and 3076.4 for single precision (function `evolveAdaptive`). There is no one accuracy guarantee for all functions.

## Release notes

- The module has 41 operations in both precisions, with a checked Node example.
- `@ricemath/lindblad` is available on npm.

The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-lindblad/blob/main/CHANGELOG.md).

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-lindblad/issues).

## Technical notes

- The wrapper `lindblad.js` converts number types, copies buffers in and out of the module, and turns a failed status into a `LindbladError`. The module is the C boundary of the library, built for `wasm32-unknown-unknown`.
- The functions, the buffer layout and the errors are also in [docs/wasm.md](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/wasm.md).
- A test runs each example of this page on the built package and compares its printed result with the block after it.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-lindblad/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-lindblad/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
