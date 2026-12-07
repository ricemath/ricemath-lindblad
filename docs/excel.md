# Excel add-in (Office.js custom functions)

The folder `excel/` holds an Excel add-in with custom functions in the namespace `LINDBLAD`. Each
function calls the WebAssembly module of `wasm/` (see `docs/wasm.md`) through its JavaScript wrapper.
Only double precision (`f64`) is available. The add-in is not published.

## Status

Nothing is published: no AppSource entry and no npm package. The XLL chain (a native add-in for
desktop Excel) follows in later rows. The Office.js add-in is built and checked by `tools/gate.sh`
without Excel.

## Functions

The add-in has 41 functions, one for each numerical operation. Excel names are `LINDBLAD.<ID>`. A
matrix argument is a cell range of real numbers: a complex matrix has interleaved real and imaginary
parts, row by row, as a column or a row. A model argument is a record of `d`, `h`, `jumps` and
`rates` (see the argument text). Units follow the Hamiltonian units with hbar = 1. The Rust column
names the function of the crate `ricemath_lindblad` that does the work.

| Excel name | Arguments (units and ranges) | Rust function |
| ---------- | ---------------------------- | ------------- |
| `LINDBLAD.COMPLEX_EXPM` | `n`: Matrix dimension, unitless integer in 1..256.<br>`a`: Exactly n*n finite complex entries, interleaved real/imaginary, row by row; t*A is dimensionless.<br>`t`: Finite scalar, including negative values; inverse units of A. | `expm::complex_expm` |
| `LINDBLAD.LINDBLAD_RHS` | `model`: Model with integer d in 1..16, finite Hermitian h, finite jumps and nonnegative finite rates; h and rates in inverse time units (hbar=1).<br>`rho`: Exactly d*d finite complex entries, interleaved real/imaginary, row by row; state units. | `generator::lindblad_rhs` |
| `LINDBLAD.LIOUVILLIAN` | `model`: Model with integer d in 1..16, finite Hermitian h, finite jumps and nonnegative finite rates; h and rates in inverse time units (hbar=1). | `generator::liouvillian` |
| `LINDBLAD.EFFECTIVE_HAMILTONIAN` | `model`: Model with integer d in 1..16, finite Hermitian h, finite jumps and nonnegative finite rates; h and rates in inverse time units (hbar=1). | `generator::effective_hamiltonian` |
| `LINDBLAD.EVOLVE_ADAPTIVE` | `model`: Checked model: d in 1..16, finite Hermitian h, finite jumps, finite rates >= 0; h and rates in inverse time units.<br>`rho0`: Dimensionless; exactly d*d finite complex entries, interleaved real/imaginary, row by row.<br>`t`: Finite time >= 0, inverse Hamiltonian/rate units (hbar=1).<br>`tol`: Dimensionless finite local tolerance in 64*2^-52..1/16. | `adaptive::evolve_adaptive` |
| `LINDBLAD.NORMALIZE_KET` | `d`: Dimension, unitless integer in 1..16.<br>`psi`: Exactly d finite dimensionless complex amplitudes, interleaved real/imaginary, row by row. | `jumps::normalize_ket` |
| `LINDBLAD.JUMP_PROBABILITIES` | `model`: Checked model: d in 1..16, finite Hermitian h, finite jumps, finite rates >= 0; h and rates in inverse time units.<br>`psi`: Exactly d finite dimensionless complex amplitudes, interleaved real/imaginary, row by row. | `jumps::jump_probabilities` |
| `LINDBLAD.APPLY_JUMP` | `model`: Checked model: d in 1..16, finite Hermitian h, finite jumps, finite rates >= 0; h and rates in inverse time units.<br>`which`: Unitless integer index in 0..jump count minus one.<br>`psi`: Exactly d finite dimensionless complex amplitudes, interleaved real/imaginary, row by row. | `jumps::apply_jump` |
| `LINDBLAD.EXPECTATION` | `d`: Dimension, unitless integer in 1..16.<br>`op`: Observable units; exactly d*d finite complex entries, interleaved real/imaginary, row by row.<br>`rho`: Dimensionless; exactly d*d finite complex entries, interleaved real/imaginary, row by row. | `observe::expectation` |
| `LINDBLAD.TRACE_OF` | `d`: Dimension, unitless integer in 1..16.<br>`a`: Matrix units; exactly d*d finite complex entries, interleaved real/imaginary, row by row. | `observe::trace_of` |
| `LINDBLAD.HERMITICITY_DEFECT` | `d`: Dimension, unitless integer in 1..16.<br>`a`: Matrix units; exactly d*d finite complex entries, interleaved real/imaginary, row by row. | `observe::hermiticity_defect` |
| `LINDBLAD.PURITY_OF` | `d`: Dimension, unitless integer in 1..16.<br>`rho`: Dimensionless; exactly d*d finite complex entries, interleaved real/imaginary, row by row. | `observe::purity_of` |
| `LINDBLAD.HERMITIAN_EIGENVALUES` | `d`: Dimension, unitless integer in 1..16.<br>`a`: Matrix units, Hermitian; exactly d*d finite complex entries, interleaved real/imaginary, row by row. | `observe::hermitian_eigenvalues` |
| `LINDBLAD.VON_NEUMANN_ENTROPY` | `d`: Dimension, unitless integer in 1..16.<br>`rho`: Dimensionless, Hermitian; exactly d*d finite complex entries, interleaved real/imaginary, row by row. | `observe::von_neumann_entropy` |
| `LINDBLAD.TRACE_DISTANCE` | `d`: Dimension, unitless integer in 1..16.<br>`rho`: Dimensionless, Hermitian; exactly d*d finite complex entries, interleaved real/imaginary, row by row.<br>`sigma`: Dimensionless, Hermitian; exactly d*d finite complex entries, interleaved real/imaginary, row by row. | `observe::trace_distance` |
| `LINDBLAD.STATE_FIDELITY` | `d`: Dimension, unitless integer in 1..16.<br>`rho`: Dimensionless, Hermitian; exactly d*d finite complex entries, interleaved real/imaginary, row by row.<br>`sigma`: Dimensionless, Hermitian; exactly d*d finite complex entries, interleaved real/imaginary, row by row. | `observe::state_fidelity` |
| `LINDBLAD.HERMITIAN_EIGENSYSTEM` | `d`: Dimension, unitless integer in 1..16.<br>`a`: Matrix units, Hermitian; exactly d*d finite complex entries, interleaved real/imaginary, row by row. | `observe::hermitian_eigensystem` |
| `LINDBLAD.DESTROY` | `d`: Dimension, unitless integer in 1..16. | `operators::destroy` |
| `LINDBLAD.CREATE` | `d`: Dimension, unitless integer in 1..16. | `operators::create` |
| `LINDBLAD.NUMBER_OPERATOR` | `d`: Dimension, unitless integer in 1..16. | `operators::number_operator` |
| `LINDBLAD.SPIN_Z` | `d`: Dimension, unitless integer in 1..16. | `operators::spin_z` |
| `LINDBLAD.THERMAL_STATE` | `d`: Dimension, unitless integer in 1..16.<br>`nbar`: Dimensionless finite mean occupation >= 0. | `operators::thermal_state` |
| `LINDBLAD.COHERENT_KET` | `d`: Dimension, unitless integer in 1..16.<br>`alpha`: Dimensionless finite complex amplitude {re, im}, modulus <= 64. | `operators::coherent_ket` |
| `LINDBLAD.SPIN_RAISE` | `d`: Dimension, unitless integer in 1..16. | `operators::spin_raise` |
| `LINDBLAD.SPIN_LOWER` | `d`: Dimension, unitless integer in 1..16. | `operators::spin_lower` |
| `LINDBLAD.SPIN_X` | `d`: Dimension, unitless integer in 1..16. | `operators::spin_x` |
| `LINDBLAD.SPIN_Y` | `d`: Dimension, unitless integer in 1..16. | `operators::spin_y` |
| `LINDBLAD.PROPAGATOR` | `model`: Checked model: d in 1..16, finite Hermitian h, finite jumps, finite rates >= 0; h and rates in inverse time units.<br>`t`: Finite time, inverse Hamiltonian/rate units (hbar=1). | `propagate::propagator` |
| `LINDBLAD.EVOLVE_EXACT` | `model`: Checked model: d in 1..16, finite Hermitian h, finite jumps, finite rates >= 0; h and rates in inverse time units.<br>`rho0`: Dimensionless; exactly d*d finite complex entries, interleaved real/imaginary, row by row.<br>`t`: Finite time, inverse Hamiltonian/rate units (hbar=1). | `propagate::evolve_exact` |
| `LINDBLAD.TWO_TIME_CORRELATION` | `model`: Checked model: d in 1..16, finite Hermitian h, finite jumps, finite rates >= 0; h and rates in inverse time units.<br>`a`: Observable units; exactly d*d finite complex entries, interleaved real/imaginary, row by row.<br>`b`: Operator units; exactly d*d finite complex entries, interleaved real/imaginary, row by row.<br>`rho`: Dimensionless; exactly d*d finite complex entries, interleaved real/imaginary, row by row.<br>`tau`: Finite delay >= 0, inverse Hamiltonian/rate units (hbar=1). | `propagate::two_time_correlation` |
| `LINDBLAD.CORRELATION_SERIES` | `model`: Checked model: d in 1..16, finite Hermitian h, finite jumps, finite rates >= 0; h and rates in inverse time units.<br>`a`: Observable units; exactly d*d finite complex entries, interleaved real/imaginary, row by row.<br>`b`: Operator units; exactly d*d finite complex entries, interleaved real/imaginary, row by row.<br>`rho`: Dimensionless; exactly d*d finite complex entries, interleaved real/imaginary, row by row.<br>`dtau`: Finite spacing >= 0, inverse Hamiltonian/rate units (hbar=1).<br>`samples`: Number of samples, unitless integer >= 1. | `propagate::correlation_series` |
| `LINDBLAD.EVOLVE_RK4` | `model`: Checked model: d in 1..16, finite Hermitian h, finite jumps, finite rates >= 0; h and rates in inverse time units.<br>`rho0`: Dimensionless; exactly d*d finite complex entries, interleaved real/imaginary, row by row.<br>`t`: Finite time, inverse Hamiltonian/rate units (hbar=1).<br>`steps`: Number of steps, unitless integer >= 1. | `rk4::evolve_rk4` |
| `LINDBLAD.EVOLVE_RK4_DRIVEN` | `model`: Checked model: d in 1..16, finite Hermitian h, finite jumps, finite rates >= 0; h and rates in inverse time units.<br>`h1`: Inverse time units; exactly d*d finite complex entries, interleaved real/imaginary, row by row.<br>`omega`: Finite drive angular frequency, inverse time units.<br>`rho0`: Dimensionless; exactly d*d finite complex entries, interleaved real/imaginary, row by row.<br>`t`: Finite time, inverse Hamiltonian/rate units (hbar=1).<br>`steps`: Number of steps, unitless integer >= 1. | `rk4::evolve_rk4_driven` |
| `LINDBLAD.STEADY_STATE` | `model`: Checked model: d in 1..16, finite Hermitian h, finite jumps, finite rates >= 0; h and rates in inverse time units. | `steady::steady_state` |
| `LINDBLAD.NO_JUMP_EVOLVE` | `model`: Checked model: d in 1..16, finite Hermitian h, finite jumps, finite rates >= 0; h and rates in inverse time units.<br>`psi`: Dimensionless; exactly d finite complex amplitudes, interleaved real/imaginary, row by row.<br>`t`: Finite time >= 0, inverse Hamiltonian/rate units (hbar=1). | `trajectory::no_jump_evolve` |
| `LINDBLAD.JUMP_TRAJECTORY` | `model`: Checked model: d in 1..16, finite Hermitian h, finite jumps, finite rates >= 0; h and rates in inverse time units.<br>`psi0`: Dimensionless; exactly d finite complex amplitudes, interleaved real/imaginary, row by row.<br>`t`: Finite time >= 0, inverse Hamiltonian/rate units (hbar=1).<br>`uniforms`: Unitless numbers in [0,1), a column or row. | `trajectory::jump_trajectory` |
| `LINDBLAD.QUBIT_RELAXATION` | `gamma1`: Finite relaxation rate >= 0, inverse time units.<br>`gamma_phi`: Finite dephasing rate >= 0, inverse time units.<br>`omega`: Finite qubit angular frequency, inverse time units.<br>`rho0`: Dimensionless 2x2 state; exactly 4 complex entries, interleaved real/imaginary, row by row.<br>`t`: Finite time >= 0, inverse rate units. | `qubit::qubit_relaxation` |
| `LINDBLAD.DRIVEN_QUBIT_STEADY_STATE` | `omega_rabi`: Finite Rabi frequency, inverse time units.<br>`detuning`: Finite detuning, inverse time units.<br>`gamma1`: Finite relaxation rate >= 0, inverse time units.<br>`gamma_phi`: Finite dephasing rate >= 0, inverse time units. | `qubit::driven_qubit_steady_state` |
| `LINDBLAD.QUBIT_THERMAL_RELAXATION` | `gamma1`: Finite relaxation rate >= 0, inverse time units.<br>`nbar`: Dimensionless finite mean bath occupation >= 0.<br>`gamma_phi`: Finite dephasing rate >= 0, inverse time units.<br>`omega`: Finite qubit angular frequency, inverse time units.<br>`rho0`: Dimensionless 2x2 state; exactly 4 complex entries, interleaved real/imaginary, row by row.<br>`t`: Finite time >= 0, inverse rate units. | `qubit::qubit_thermal_relaxation` |
| `LINDBLAD.BLOCH_VECTOR` | `rho`: Dimensionless 2x2 state; exactly 4 complex entries, interleaved real/imaginary, row by row. | `qubit::bloch_vector` |
| `LINDBLAD.BLOCH_STATE` | `x`: Dimensionless finite Bloch x component.<br>`y`: Dimensionless finite Bloch y component.<br>`z`: Dimensionless finite Bloch z component. | `qubit::bloch_state` |

## Errors

A wrapper error becomes an Excel error. The message is the hover text of the cell.

| Cause | Excel error | Message form |
| ----- | ----------- | ------------ |
| Status `invalid_input` or `no_value` of the module | `#NUM!` | `<input>: <reason>` |
| Any other status of the module (for example a bad buffer) | `#VALUE!` | `<input>: <reason>` |
| A dimension or count outside its range, found before the call | `#NUM!` | `<name>: must be an integer in 1..<max>` |

An error that is not a `LindbladError` is not changed.

## How it works

- `excel/src/functions.html` is the shared runtime page. It loads the module once, calls
  `setEngine` and associates every function with its Excel id.
- `excel/generated/functions.json` is made from the JSDoc of `excel/src/functions.ts` by
  `node excel/tools/addin.mjs functions-json`. The gate checks that it is current.
- `excel/src/engine.ts` holds the engine and the error mapping.
- The Rust code is the same code as in `docs/wasm.md`: the crate `ricemath_lindblad`, the C ABI of
  `capi/` and the module of `wasm/`.

## Build and sideload

These steps are owner steps. The gate does not run them.

1. Build the add-in: `node excel/tools/addin.mjs build target/excel/dist`.
2. Serve `target/excel/dist` over HTTPS on `localhost:3000`.
3. In Excel, use Insert > Add-ins > Upload My Add-in and choose the manifest.

The URLs in `excel/manifest.xml` are placeholders. The online `office-addin-manifest validate` is an
owner check; the gate runs only the offline check `node excel/tools/addin.mjs check-manifest`.

## Lint and tests

The gate has these Excel steps: the `functions.json` check, `tsc --strict --noEmit`, `eslint`
(typescript-eslint strict) with `prettier --check`, the manifest check, the tests of
`excel/tests/*.test.ts` over the module (`node:test`, no Excel needed), and the add-in build.

The host tools are in the prefix `~/.local/share/ricemath-js-tools`:

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
```

A lint exception is one line in this form, with a rule and a reason:

```ts
// eslint-disable-next-line <rule> -- <reason>
```

## Example

[example.ts](../excel/examples/example.ts) loads the module from its first argument, calls
`setEngine` and prints the value that a cell shows for each formula, with 12 significant digits.
The two last lines are error cells: `#NUM!` and `#VALUE!` with their hover messages. Run it from the
repository root:

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm/ricemath_lindblad_wasm.wasm
```

The test `excel/tests/docs.test.ts` compares the output with the block below and the source with
the `ts` block.

<!-- expected output of excel/examples/example.ts -->
```text
=LINDBLAD.PURITY_OF(2, THERMAL_STATE(2, 0.5))            0.625
=LINDBLAD.VON_NEUMANN_ENTROPY(2, THERMAL_STATE(2, 0.5))  0.562335144619
=LINDBLAD.TRACE_DISTANCE(2, THERMAL_STATE(2, 0.5), ...)  0.0833333333333
=LINDBLAD.HERMITIAN_EIGENVALUES(2, SPIN_X(2))            -0.5 | 0.5
=LINDBLAD.QUBIT_RELAXATION(0.5, 0.25, 1, ..., 2)         0.632120558829 | 0 | 0 | 0 | 0 | 0 | 0.367879441171 | 0
=LINDBLAD.THERMAL_STATE(0, 0.5)                          #NUM!: d: must be an integer in 1..16
=LINDBLAD.PURITY_OF(2, A1)                               #VALUE!: invalid buffer
```

```ts
import { readFileSync } from "node:fs";
import { load } from "../../wasm/js/lindblad.js";
import { setEngine } from "../src/engine.ts";
import * as f from "../src/functions.ts";

function show(value: number): string {
  return String(Number(value.toPrecision(12)));
}

function cells(result: number | number[][]): string {
  if (typeof result === "number") return show(result);
  return result.map((line): string => line.map(show).join(" ")).join(" | ");
}

function row(formula: string, evaluate: () => number | number[][]): string {
  let shown: string;
  try {
    shown = cells(evaluate());
  } catch (error: unknown) {
    shown = error instanceof Error ? error.message : String(error);
  }
  return `${formula.padEnd(56)} ${shown}`;
}

const path = process.argv[2];
if (!path) throw new Error("usage: example.ts <module.wasm>");
setEngine(await load(readFileSync(path)));

const thermal = f.thermal_state(2, 0.5);
const other = f.thermal_state(2, 1);
const lines = [
  row("=LINDBLAD.PURITY_OF(2, THERMAL_STATE(2, 0.5))", () => f.purity_of(2, thermal)),
  row("=LINDBLAD.VON_NEUMANN_ENTROPY(2, THERMAL_STATE(2, 0.5))", () =>
    f.von_neumann_entropy(2, thermal),
  ),
  row("=LINDBLAD.TRACE_DISTANCE(2, THERMAL_STATE(2, 0.5), ...)", () =>
    f.trace_distance(2, thermal, other),
  ),
  row("=LINDBLAD.HERMITIAN_EIGENVALUES(2, SPIN_X(2))", () =>
    f.hermitian_eigenvalues(2, f.spin_x(2)),
  ),
  row("=LINDBLAD.QUBIT_RELAXATION(0.5, 0.25, 1, ..., 2)", () =>
    f.qubit_relaxation(0.5, 0.25, 1, [[0], [0], [0], [0], [0], [0], [1], [0]], 2),
  ),
  row("=LINDBLAD.THERMAL_STATE(0, 0.5)", () => f.thermal_state(0, 0.5)),
  row("=LINDBLAD.PURITY_OF(2, A1)", () => f.purity_of(2, [[1]])),
];
console.log(lines.join("\n"));
```
