# @ricemath/lindblad

This package solves the Lindblad master equation for small dense open quantum systems.
It is the library ricemath-lindblad as a WebAssembly module (`lindblad.wasm`) with a plain JavaScript wrapper.
The wrapper computes nothing. Every number comes from the packaged `.wasm` file.

## Install

```sh
npm install @ricemath/lindblad
```

Use Node 22 or later. The package is an ES module only.

## Example (Node)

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

## Example (browser)

In a browser, `load()` fetches `lindblad.wasm` from the folder of `lindblad.js`.
A bundler can move the `.wasm` file. Then fetch the file yourself and pass the bytes.
You can also pass a compiled `WebAssembly.Module`.

```js
import { load } from '@ricemath/lindblad';

const bytes = await (await fetch('/assets/lindblad.wasm')).arrayBuffer();
const m = await load(bytes); // or load(await WebAssembly.compile(bytes))
```

## Functions

`load()` returns `version`, `exports`, `functionNames`, `f64` and `f32`.
Use `f64` for double precision and `f32` for single precision.
Each precision object has `call(name, args)` and these members:

| Members | Use |
| ------- | --- |
| `complexExpm`, `lindbladRhs`, `liouvillian`, `effectiveHamiltonian` | Matrix exponential, right side of the equation, Liouvillian, effective Hamiltonian |
| `evolveExact`, `propagator`, `evolveRk4`, `evolveRk4Driven`, `evolveAdaptive`, `steadyState` | Time evolution and steady state |
| `twoTimeCorrelation`, `correlationSeries` | Two-time correlations |
| `normalizeKet`, `jumpProbabilities`, `applyJump`, `noJumpEvolve`, `jumpTrajectory` | Quantum jump trajectories |
| `expectation`, `traceOf`, `hermiticityDefect`, `purityOf` | Observations of a density matrix |
| `hermitianEigenvalues`, `hermitianEigensystem`, `vonNeumannEntropy`, `traceDistance`, `stateFidelity` | Eigenvalues, entropy, distance and fidelity |
| `destroy`, `create`, `numberOperator`, `thermalState`, `coherentKet` | Oscillator operators and states |
| `spinZ`, `spinRaise`, `spinLower`, `spinX`, `spinY` | Spin operators |
| `qubitRelaxation`, `drivenQubitSteadyState`, `qubitThermalRelaxation`, `blochVector`, `blochState` | Qubit helpers |

A `model` is `{ d, h, jumps, rates }`. Complex buffers hold the real part and then the imaginary part of each entry.
The file `lindblad.d.ts` declares every member.

## Errors

A failed call throws `LindbladError`, a subclass of `Error`.
It has `status` (the full C return code), `code` (the name of the error kind), `input` (the name of the bad input) and `reason`.
Its `detail` object keeps the fields of the C error record.
`STATUS` holds the kinds: `OK`, `INVALID_INPUT`, `NO_VALUE`, `NULL_POINTER`, `PANIC`, `UNKNOWN_ERROR` and `BAD_CALL`.
An unknown function name gives status 100 (`BAD_CALL`) before any module call.

## Numbers and accuracy

Every number is a JavaScript number.
Both precisions return copied `Float64Array` values. The `f32` computations and rounding happen in the module.
All formulas use `hbar = 1`. Times and rates use one consistent unit chosen by you.
The tests compare the results with recorded fixtures bit for bit.
The fixture results give no uniform physical accuracy guarantee.
Each function has an error bound in units of machine epsilon in the validation report of the repository.

## Documentation

The functions, the buffer layout and the errors:
[docs/wasm.md](https://github.com/ricemath/ricemath-lindblad/blob/HEAD/docs/wasm.md).

## Licence

MIT OR Apache-2.0, at your option: see `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`.
