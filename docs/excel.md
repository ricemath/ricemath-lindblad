# ricemath-lindblad, for Excel

**Languages:** [Rust](https://github.com/ricemath/ricemath-lindblad/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-lindblad/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-lindblad/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-lindblad/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#vb)

This library helps you work out how a small quantum system changes when it is not alone. Such a system leaks energy to its surroundings. For example, an atom in an excited state sends out light and falls to its ground state. The library takes a description of the system and gives you the state at a later time, or the state it settles into at the end. It also gives you a way to follow one random history of the system. Physicists, students and engineers who build quantum devices use it. A concrete example: you give it a two-level atom that decays at the rate 1. It tells you that after one unit of time the chance to find the atom still excited is about 0.37. The library works for `f32` and `f64` numbers. It uses no heap memory, and it has no other dependency.

## Install

There are two add-ins. Choose one:

- **Office add-in** (Office.js custom functions). Choose it for functions with numeric cell or range arguments. It runs the WebAssembly module and works in Excel on the web, Mac and Windows.
- **XLL add-in** (a native file for desktop Excel on Windows). Choose it for calls without a web server. No speed comparison is available. See [docs/excel-xll.md](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/excel-xll.md).

Neither add-in is in a store or registry. Install the Office add-in from a checkout (you need Rust with `cargo`, and Node):

1. Build the add-in: `node excel/tools/addin.mjs build target/excel/dist`.
2. Serve `target/excel/dist` over HTTPS on `localhost:3000`.
3. In Excel, use Insert > Add-ins > Upload My Add-in and choose the manifest `excel/manifest.xml`.

The Office add-in needs CustomFunctionsRuntime 1.1 and SharedRuntime 1.1. The XLL needs 64-bit Windows desktop Excel. Load only one add-in in an Excel session.

Only double precision is available. After the install, type a formula such as `=LINDBLAD.PURITY_OF(...)` in a cell.

## Quick start

For a complete cell example, enter `=LINDBLAD.PURITY_OF(2, LINDBLAD.THERMAL_STATE(2, 0.5))`. The result is 0.625. To see an error, enter `=LINDBLAD.THERMAL_STATE(0, 0.5)`. It gives `#NUM!` because the dimension must be at least 1.

The checked replay below prints results from several functions. Its labels shorten nested calls and use `...` for the arrays in the program. Use the complete function examples below in a sheet. The last two lines are error cells.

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

## Functions

Excel names are `LINDBLAD.<NAME>`. A matrix argument is a cell range of real numbers: a complex matrix holds the real and imaginary parts one after the other, row by row, in a column or a row. A model argument holds `d`, `h`, `jumps` and `rates`. The add-in has 41 functions.

- [`LINDBLAD.COMPLEX_EXPM`](#complex_expm)
- [`LINDBLAD.LINDBLAD_RHS`](#lindblad_rhs)
- [`LINDBLAD.LIOUVILLIAN`](#liouvillian)
- [`LINDBLAD.EFFECTIVE_HAMILTONIAN`](#effective_hamiltonian)
- [`LINDBLAD.EVOLVE_ADAPTIVE`](#evolve_adaptive)
- [`LINDBLAD.NORMALIZE_KET`](#normalize_ket)
- [`LINDBLAD.JUMP_PROBABILITIES`](#jump_probabilities)
- [`LINDBLAD.APPLY_JUMP`](#apply_jump)
- [`LINDBLAD.EXPECTATION`](#expectation)
- [`LINDBLAD.TRACE_OF`](#trace_of)
- [`LINDBLAD.HERMITICITY_DEFECT`](#hermiticity_defect)
- [`LINDBLAD.PURITY_OF`](#purity_of)
- [`LINDBLAD.HERMITIAN_EIGENVALUES`](#hermitian_eigenvalues)
- [`LINDBLAD.VON_NEUMANN_ENTROPY`](#von_neumann_entropy)
- [`LINDBLAD.TRACE_DISTANCE`](#trace_distance)
- [`LINDBLAD.STATE_FIDELITY`](#state_fidelity)
- [`LINDBLAD.HERMITIAN_EIGENSYSTEM`](#hermitian_eigensystem)
- [`LINDBLAD.DESTROY`](#destroy)
- [`LINDBLAD.CREATE`](#create)
- [`LINDBLAD.NUMBER_OPERATOR`](#number_operator)
- [`LINDBLAD.SPIN_Z`](#spin_z)
- [`LINDBLAD.THERMAL_STATE`](#thermal_state)
- [`LINDBLAD.COHERENT_KET`](#coherent_ket)
- [`LINDBLAD.SPIN_RAISE`](#spin_raise)
- [`LINDBLAD.SPIN_LOWER`](#spin_lower)
- [`LINDBLAD.SPIN_X`](#spin_x)
- [`LINDBLAD.SPIN_Y`](#spin_y)
- [`LINDBLAD.PROPAGATOR`](#propagator)
- [`LINDBLAD.EVOLVE_EXACT`](#evolve_exact)
- [`LINDBLAD.TWO_TIME_CORRELATION`](#two_time_correlation)
- [`LINDBLAD.CORRELATION_SERIES`](#correlation_series)
- [`LINDBLAD.EVOLVE_RK4`](#evolve_rk4)
- [`LINDBLAD.EVOLVE_RK4_DRIVEN`](#evolve_rk4_driven)
- [`LINDBLAD.STEADY_STATE`](#steady_state)
- [`LINDBLAD.NO_JUMP_EVOLVE`](#no_jump_evolve)
- [`LINDBLAD.JUMP_TRAJECTORY`](#jump_trajectory)
- [`LINDBLAD.QUBIT_RELAXATION`](#qubit_relaxation)
- [`LINDBLAD.DRIVEN_QUBIT_STEADY_STATE`](#driven_qubit_steady_state)
- [`LINDBLAD.QUBIT_THERMAL_RELAXATION`](#qubit_thermal_relaxation)
- [`LINDBLAD.BLOCH_VECTOR`](#bloch_vector)
- [`LINDBLAD.BLOCH_STATE`](#bloch_state)

### `COMPLEX_EXPM`

**In plain words:** Computes e to the power of a matrix times a number. Use it for exact evolution or for your own linear systems.

- **Call:** `=LINDBLAD.COMPLEX_EXPM(n, a, t)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | number or cell | none | Matrix dimension | Matrix dimension, unitless integer in 1..256. |
  | `a` | range of cells | none | Exactly n*n finite complex entries | Exactly n*n finite complex entries, interleaved real/imaginary, row by row; t*A is dimensionless. |
  | `t` | number or cell | see limits | Finite scalar | Finite scalar, including negative values; inverse units of A. |
- **Result:** Dimensionless interleaved complex entries as a column.
- **Errors:** `#NUM!` when an input is out of range. Cause: `n` is 0 or above 256; `a` or `t` is not finite; a slice is too short; the size of t a or of the result overflows. Correct the cell that the hover text names. `#VALUE!` when a cell range has the wrong size or holds text.
- **Example:**

  ```text
  =LINDBLAD.COMPLEX_EXPM(2, {0;0;1;0;0;0;0;0}, 1)
  ```

  ```text
  1 | 0 | 1 | 0 | 0 | 0 | 1 | 0
  ```
- **Method:** It scales the matrix down, sums a Taylor polynomial and squares the result back.

### `LINDBLAD_RHS`

**In plain words:** Tells you how fast each entry of a state changes right now. Use it when you write your own time-step loop.

- **Call:** Office binding: `=LINDBLAD.LINDBLAD_RHS(model, rho)`. XLL cell: `=LINDBLAD.LINDBLAD_RHS(d, h, jumps, rates, rho)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `model` | Office JavaScript record | h and rates: 1 per time | System and loss channels | `{d, h, jumps, rates}`: integer d in 1..16; h has d*d finite Hermitian complex entries; jumps has k*d*d finite complex entries; rates has k finite nonnegative entries. h and jumps use interleaved real and imaginary parts. For an XLL cell pass these four fields as four arguments. |
  | `rho` | range of cells | see limits | Exactly d*d finite complex entries | Exactly d*d finite complex entries, interleaved real/imaginary, row by row; state units. |
- **Result:** Interleaved complex derivative as a column, in state units per time.
- **Errors:** `#NUM!` when an input is out of range. Cause: An input has a NaN or infinite entry, or `out` or `work` is too short. Correct the cell that the hover text names. `#VALUE!` when a cell range has the wrong size or holds text.
- **Example:** XLL formula; the Office binding uses the record form described above.

  ```text
  =LINDBLAD.LINDBLAD_RHS(2, {0;0;0;0;0;0;0;0}, {0;0;1;0;0;0;0;0}, {1}, {0;0;0;0;0;0;1;0})
  ```

  ```text
  1 | 0 | 0 | 0 | 0 | 0 | -1 | 0
  ```
- **Method:** It adds the energy term and one loss term for each jump matrix.

### `LIOUVILLIAN`

**In plain words:** Builds one big matrix that does the same job as the rule above. Use it when you want to study the rule with linear algebra.

- **Call:** Office binding: `=LINDBLAD.LIOUVILLIAN(model)`. XLL cell: `=LINDBLAD.LIOUVILLIAN(d, h, jumps, rates)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `model` | Office JavaScript record | h and rates: 1 per time | System and loss channels | `{d, h, jumps, rates}`: integer d in 1..16; h has d*d finite Hermitian complex entries; jumps has k*d*d finite complex entries; rates has k finite nonnegative entries. h and jumps use interleaved real and imaginary parts. For an XLL cell pass these four fields as four arguments. |
- **Result:** d^4 interleaved complex entries as a column, in inverse time units.
- **Errors:** `#NUM!` when an input is out of range. Cause: `out` or `work` is too short. Correct the cell that the hover text names. `#VALUE!` when a cell range has the wrong size or holds text.
- **Example:** XLL formula; the Office binding uses the record form described above.

  ```text
  =LINDBLAD.LIOUVILLIAN(2, {0;0;0;0;0;0;0;0}, {0;0;1;0;0;0;0;0}, {1})
  ```

  ```text
  0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | -0.5 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | -0.5 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | -1 | 0
  ```
- **Method:** It sums the Kronecker products (see Words to know) of the energy and jump matrices.

### `EFFECTIVE_HAMILTONIAN`

**In plain words:** Gives the energy matrix with the losses added as a decay. Use it for quantum jump work.

- **Call:** Office binding: `=LINDBLAD.EFFECTIVE_HAMILTONIAN(model)`. XLL cell: `=LINDBLAD.EFFECTIVE_HAMILTONIAN(d, h, jumps, rates)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `model` | Office JavaScript record | h and rates: 1 per time | System and loss channels | `{d, h, jumps, rates}`: integer d in 1..16; h has d*d finite Hermitian complex entries; jumps has k*d*d finite complex entries; rates has k finite nonnegative entries. h and jumps use interleaved real and imaginary parts. For an XLL cell pass these four fields as four arguments. |
- **Result:** d*d interleaved complex entries as a column, in inverse time units (hbar=1).
- **Errors:** `#NUM!` when an input is out of range. Cause: `out` is too short. Correct the cell that the hover text names. `#VALUE!` when a cell range has the wrong size or holds text.
- **Example:** XLL formula; the Office binding uses the record form described above.

  ```text
  =LINDBLAD.EFFECTIVE_HAMILTONIAN(2, {0;0;0;0;0;0;0;0}, {0;0;1;0;0;0;0;0}, {1})
  ```

  ```text
  0 | 0 | 0 | 0 | 0 | 0 | 0 | -0.5
  ```
- **Method:** It subtracts half of i times each rate times jump-dagger-jump from the energy matrix.

### `EVOLVE_ADAPTIVE`

**In plain words:** Gives the state after a time t, and picks the step size for you to meet an error limit. Use it when you do not know a good step size.

- **Call:** Office binding: `=LINDBLAD.EVOLVE_ADAPTIVE(model, rho0, t, tol)`. XLL cell: `=LINDBLAD.EVOLVE_ADAPTIVE(d, h, jumps, rates, rho0, t, tol)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `model` | Office JavaScript record | h and rates: 1 per time | System and loss channels | `{d, h, jumps, rates}`: integer d in 1..16; h has d*d finite Hermitian complex entries; jumps has k*d*d finite complex entries; rates has k finite nonnegative entries. h and jumps use interleaved real and imaginary parts. For an XLL cell pass these four fields as four arguments. |
  | `rho0` | range of cells | none | Dimensionless | Dimensionless; exactly d*d finite complex entries, interleaved real/imaginary, row by row. |
  | `t` | number or cell | see limits | Finite time >= 0 | Finite time >= 0, inverse Hamiltonian/rate units (hbar=1). |
  | `tol` | number or cell | none | Dimensionless finite local tolerance in 64*2^-52 | Dimensionless finite local tolerance in 64*2^-52..1/16. |
- **Result:** One row: accepted steps (unitless), then dimensionless interleaved state entries.
- **Errors:** `#NUM!` when an input is out of range. Cause: `t` is negative; `tol` is out of range; `rho0` is not finite; a slice is too short; the method needs more than 100000 attempts. Correct the cell that the hover text names. `#VALUE!` when a cell range has the wrong size or holds text.
- **Example:** XLL formula; the Office binding uses the record form described above.

  ```text
  =LINDBLAD.EVOLVE_ADAPTIVE(2, {0;0;0;0;0;0;0;0}, {0;0;1;0;0;0;0;0}, {1}, {0;0;0;0;0;0;1;0}, 1, 0.000001)
  ```

  ```text
  6 0.632120466222 0 0 0 0 0 0.367879533778 0
  ```
- **Method:** It uses the Dormand-Prince 5(4) pair and changes the step size from the error estimate.

### `NORMALIZE_KET`

**In plain words:** Scales a state vector so its length is 1.

- **Call:** `=LINDBLAD.NORMALIZE_KET(d, psi)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | number or cell | none | Dimension | Dimension, unitless integer in 1..16. |
  | `psi` | range of cells | none | Exactly d finite dimensionless complex amplitudes | Exactly d finite dimensionless complex amplitudes, interleaved real/imaginary, row by row. |
- **Result:** One row: original norm, then interleaved unit ket; all dimensionless.
- **Errors:** `#NUM!` when an input is out of range. Cause: `d` is out of range; `psi` is not finite; `out` is too short; `psi` is the zero vector. Correct the cell that the hover text names. `#VALUE!` when a cell range has the wrong size or holds text.
- **Example:**

  ```text
  =LINDBLAD.NORMALIZE_KET(2, {3;0;0;4})
  ```

  ```text
  5 0.6 0 0 0.8
  ```
- **Method:** It divides the vector by its length.

### `JUMP_PROBABILITIES`

**In plain words:** Tells you how likely each loss channel is to fire now.

- **Call:** Office binding: `=LINDBLAD.JUMP_PROBABILITIES(model, psi)`. XLL cell: `=LINDBLAD.JUMP_PROBABILITIES(d, h, jumps, rates, psi)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `model` | Office JavaScript record | h and rates: 1 per time | System and loss channels | `{d, h, jumps, rates}`: integer d in 1..16; h has d*d finite Hermitian complex entries; jumps has k*d*d finite complex entries; rates has k finite nonnegative entries. h and jumps use interleaved real and imaginary parts. For an XLL cell pass these four fields as four arguments. |
  | `psi` | range of cells | none | Exactly d finite dimensionless complex amplitudes | Exactly d finite dimensionless complex amplitudes, interleaved real/imaginary, row by row. |
- **Result:** One row: total, then per-jump rates; inverse time for a unit ket.
- **Errors:** `#NUM!` when an input is out of range. Cause: `psi` is not finite, or `out` is too short. Correct the cell that the hover text names. `#VALUE!` when a cell range has the wrong size or holds text.
- **Example:** XLL formula; the Office binding uses the record form described above.

  ```text
  =LINDBLAD.JUMP_PROBABILITIES(2, {0;0;0;0;0;0;0;0}, {0;0;1;0;0;0;0;0}, {1}, {0;0;1;0})
  ```

  ```text
  1 1
  ```
- **Method:** It takes rate k times the squared length of jump matrix k applied to `psi`.

### `APPLY_JUMP`

**In plain words:** Gives the state right after one loss channel fired.

- **Call:** Office binding: `=LINDBLAD.APPLY_JUMP(model, which, psi)`. XLL cell: `=LINDBLAD.APPLY_JUMP(d, h, jumps, rates, which, psi)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `model` | Office JavaScript record | h and rates: 1 per time | System and loss channels | `{d, h, jumps, rates}`: integer d in 1..16; h has d*d finite Hermitian complex entries; jumps has k*d*d finite complex entries; rates has k finite nonnegative entries. h and jumps use interleaved real and imaginary parts. For an XLL cell pass these four fields as four arguments. |
  | `which` | number or cell | none | Unitless integer index in 0 | Unitless integer index in 0..jump count minus one. |
  | `psi` | range of cells | none | Exactly d finite dimensionless complex amplitudes | Exactly d finite dimensionless complex amplitudes, interleaved real/imaginary, row by row. |
- **Result:** Dimensionless interleaved unit ket as a column.
- **Errors:** `#NUM!` when an input is out of range. Cause: `which` is too large; `psi` is not finite; `out` is too short; the channel gives the zero vector. Correct the cell that the hover text names. `#VALUE!` when a cell range has the wrong size or holds text.
- **Example:** XLL formula; the Office binding uses the record form described above.

  ```text
  =LINDBLAD.APPLY_JUMP(2, {0;0;0;0;0;0;0;0}, {0;0;1;0;0;0;0;0}, {1}, 0, {0;0;1;0})
  ```

  ```text
  1 | 0 | 0 | 0
  ```
- **Method:** It applies the jump matrix and scales the result to length 1.

### `EXPECTATION`

**In plain words:** Tells you the average value that a measurement gives on a state. Use it to read out a number such as the mean energy.

- **Call:** `=LINDBLAD.EXPECTATION(d, op, rho)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | number or cell | none | Dimension | Dimension, unitless integer in 1..16. |
  | `op` | range of cells | see limits | Observable units | Observable units; exactly d*d finite complex entries, interleaved real/imaginary, row by row. |
  | `rho` | range of cells | none | Dimensionless | Dimensionless; exactly d*d finite complex entries, interleaved real/imaginary, row by row. |
- **Result:** One row: real, imaginary; observable units.
- **Errors:** `#NUM!` when an input is out of range. Cause: `d` is 0 or above 16, or an entry is NaN or infinite. Correct the cell that the hover text names. `#VALUE!` when a cell range has the wrong size or holds text.
- **Example:**

  ```text
  =LINDBLAD.EXPECTATION(2, SPIN_Z(2), THERMAL_STATE(2, 0.5))
  ```

  ```text
  -0.25 0
  ```
- **Method:** It sums op[i][j] times rho[j][i].

### `TRACE_OF`

**In plain words:** Tells you the total of the diagonal. Use it to check that a state still has total 1.

- **Call:** `=LINDBLAD.TRACE_OF(d, a)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | number or cell | none | Dimension | Dimension, unitless integer in 1..16. |
  | `a` | range of cells | see limits | Matrix units | Matrix units; exactly d*d finite complex entries, interleaved real/imaginary, row by row. |
- **Result:** One row: real, imaginary; matrix units.
- **Errors:** `#NUM!` when an input is out of range. Cause: `d` is 0 or above 16, or an entry is NaN or infinite. Correct the cell that the hover text names. `#VALUE!` when a cell range has the wrong size or holds text.
- **Example:**

  ```text
  =LINDBLAD.TRACE_OF(2, THERMAL_STATE(2, 0.5))
  ```

  ```text
  1 0
  ```
- **Method:** It sums the diagonal.

### `HERMITICITY_DEFECT`

**In plain words:** Tells you how far a matrix is from being Hermitian. Use it to find rounding damage in a state.

- **Call:** `=LINDBLAD.HERMITICITY_DEFECT(d, a)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | number or cell | none | Dimension | Dimension, unitless integer in 1..16. |
  | `a` | range of cells | see limits | Matrix units | Matrix units; exactly d*d finite complex entries, interleaved real/imaginary, row by row. |
- **Result:** Hermiticity defect, in matrix units.
- **Errors:** `#NUM!` when an input is out of range. Cause: `d` is 0 or above 16, or an entry is NaN or infinite. Correct the cell that the hover text names. `#VALUE!` when a cell range has the wrong size or holds text.
- **Example:**

  ```text
  =LINDBLAD.HERMITICITY_DEFECT(2, SPIN_Y(2))
  ```

  ```text
  0
  ```
- **Method:** It takes the largest size of a[i][j] minus the conjugate of a[j][i].

### `PURITY_OF`

**In plain words:** Tells you if a state is pure or mixed. 1 means pure; a lower number means more mixed.

- **Call:** `=LINDBLAD.PURITY_OF(d, rho)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | number or cell | none | Dimension | Dimension, unitless integer in 1..16. |
  | `rho` | range of cells | none | Dimensionless | Dimensionless; exactly d*d finite complex entries, interleaved real/imaginary, row by row. |
- **Result:** Dimensionless purity.
- **Errors:** `#NUM!` when an input is out of range. Cause: `d` is 0 or above 16, or an entry is NaN or infinite. Correct the cell that the hover text names. `#VALUE!` when a cell range has the wrong size or holds text.
- **Example:**

  ```text
  =LINDBLAD.PURITY_OF(2, THERMAL_STATE(2, 0.5))
  ```

  ```text
  0.625
  ```
- **Method:** It sums rho[i][j] times rho[j][i] and takes the real part.

### `HERMITIAN_EIGENVALUES`

**In plain words:** Gives the basic energy-like numbers of a Hermitian matrix, smallest first. Use it to see the spectrum.

- **Call:** `=LINDBLAD.HERMITIAN_EIGENVALUES(d, a)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | number or cell | none | Dimension | Dimension, unitless integer in 1..16. |
  | `a` | range of cells | see limits | Matrix units | Matrix units, Hermitian; exactly d*d finite complex entries, interleaved real/imaginary, row by row. |
- **Result:** Eigenvalues as a column, in matrix units.
- **Errors:** `#NUM!` when an input is out of range. Cause: `d` is 0 or above 16; `a` is not Hermitian or has a NaN or infinite entry; a slice is too short; the method does not converge. Correct the cell that the hover text names. `#VALUE!` when a cell range has the wrong size or holds text.
- **Example:**

  ```text
  =LINDBLAD.HERMITIAN_EIGENVALUES(2, SPIN_X(2))
  ```

  ```text
  -0.5 | 0.5
  ```
- **Method:** It uses the cyclic Jacobi method with at most 64 sweeps.

### `VON_NEUMANN_ENTROPY`

**In plain words:** Tells you how mixed a state is, in one number. 0 means pure; larger means more mixed.

- **Call:** `=LINDBLAD.VON_NEUMANN_ENTROPY(d, rho)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | number or cell | none | Dimension | Dimension, unitless integer in 1..16. |
  | `rho` | range of cells | none | Dimensionless | Dimensionless, Hermitian; exactly d*d finite complex entries, interleaved real/imaginary, row by row. |
- **Result:** Dimensionless entropy in natural logarithm units.
- **Errors:** `#NUM!` when an input is out of range. Cause: `d` is 0 or above 16; `rho` is not Hermitian or has a NaN or infinite entry; `work` is too short; the method does not converge. Correct the cell that the hover text names. `#VALUE!` when a cell range has the wrong size or holds text.
- **Example:**

  ```text
  =LINDBLAD.VON_NEUMANN_ENTROPY(2, THERMAL_STATE(2, 0.5))
  ```

  ```text
  0.562335144619
  ```
- **Method:** It finds the eigenvalues and sums minus lambda times ln(lambda).

### `TRACE_DISTANCE`

**In plain words:** Tells you how well you can tell two states apart. 0 means equal; 1 means fully different.

- **Call:** `=LINDBLAD.TRACE_DISTANCE(d, rho, sigma)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | number or cell | none | Dimension | Dimension, unitless integer in 1..16. |
  | `rho` | range of cells | none | Dimensionless | Dimensionless, Hermitian; exactly d*d finite complex entries, interleaved real/imaginary, row by row. |
  | `sigma` | range of cells | none | Dimensionless | Dimensionless, Hermitian; exactly d*d finite complex entries, interleaved real/imaginary, row by row. |
- **Result:** Dimensionless distance, in [0,1] for normalized density states.
- **Errors:** `#NUM!` when an input is out of range. Cause: `d` is 0 or above 16; an input is not Hermitian or has a NaN or infinite entry; `work` is too short; the method does not converge. Correct the cell that the hover text names. `#VALUE!` when a cell range has the wrong size or holds text.
- **Example:**

  ```text
  =LINDBLAD.TRACE_DISTANCE(2, THERMAL_STATE(2, 0.5), THERMAL_STATE(2, 1))
  ```

  ```text
  0.0833333333333
  ```
- **Method:** It takes half of the sum of the sizes of the eigenvalues of rho minus sigma.

### `STATE_FIDELITY`

**In plain words:** Tells you how close two states are. 1 means equal; 0 means fully different.

- **Call:** `=LINDBLAD.STATE_FIDELITY(d, rho, sigma)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | number or cell | none | Dimension | Dimension, unitless integer in 1..16. |
  | `rho` | range of cells | none | Dimensionless | Dimensionless, Hermitian; exactly d*d finite complex entries, interleaved real/imaginary, row by row. |
  | `sigma` | range of cells | none | Dimensionless | Dimensionless, Hermitian; exactly d*d finite complex entries, interleaved real/imaginary, row by row. |
- **Result:** Dimensionless fidelity; positivity and normalization are unchecked.
- **Errors:** `#NUM!` when an input is out of range. Cause: `d` is 0 or above 16; an input is not Hermitian or has a NaN or infinite entry; `work` is too short; the method does not converge. Correct the cell that the hover text names. `#VALUE!` when a cell range has the wrong size or holds text.
- **Example:**

  ```text
  =LINDBLAD.STATE_FIDELITY(2, THERMAL_STATE(2, 0.5), THERMAL_STATE(2, 1))
  ```

  ```text
  0.991581623797
  ```
- **Method:** It computes the square of the sum of the square roots of the eigenvalues of sqrt(rho) sigma sqrt(rho).

### `HERMITIAN_EIGENSYSTEM`

**In plain words:** Gives the eigenvalues and the matching eigenvectors of a Hermitian matrix. Use it when you need the directions too.

- **Call:** `=LINDBLAD.HERMITIAN_EIGENSYSTEM(d, a)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | number or cell | none | Dimension | Dimension, unitless integer in 1..16. |
  | `a` | range of cells | see limits | Matrix units | Matrix units, Hermitian; exactly d*d finite complex entries, interleaved real/imaginary, row by row. |
- **Result:** One row: d eigenvalues (matrix units), then row-major interleaved eigenvectors (dimensionless); vectors are columns.
- **Errors:** `#NUM!` when an input is out of range. Cause: The same causes as `hermitian_eigenvalues`, or `vectors` is too short. Correct the cell that the hover text names. `#VALUE!` when a cell range has the wrong size or holds text.
- **Example:**

  ```text
  =LINDBLAD.HERMITIAN_EIGENSYSTEM(2, {0.25;0;0;0;0;0;0.75;0})
  ```

  ```text
  0.25 0.75 1 0 0 0 0 0 1 0
  ```
- **Method:** It uses the cyclic Jacobi method and keeps the rotations.

### `DESTROY`

**In plain words:** Builds the matrix that removes one quantum from a mode. Use it as a loss channel or to build other operators.

- **Call:** `=LINDBLAD.DESTROY(d)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | number or cell | none | Dimension | Dimension, unitless integer in 1..16. |
- **Result:** Dimensionless interleaved row-major matrix as a column.
- **Errors:** `#NUM!` when an input is out of range. Cause: `d` is 0 or above 16, or `out` is too short. Correct the cell that the hover text names. `#VALUE!` when a cell range has the wrong size or holds text.
- **Example:**

  ```text
  =LINDBLAD.DESTROY(2)
  ```

  ```text
  0 | 0 | 1 | 0 | 0 | 0 | 0 | 0
  ```
- **Method:** It puts the square root of n on the line just above the diagonal.

### `CREATE`

**In plain words:** Builds the matrix that adds one quantum to a mode. Use it with `destroy` to build drive terms.

- **Call:** `=LINDBLAD.CREATE(d)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | number or cell | none | Dimension | Dimension, unitless integer in 1..16. |
- **Result:** Dimensionless interleaved row-major matrix as a column.
- **Errors:** `#NUM!` when an input is out of range. Cause: `d` is 0 or above 16, or `out` is too short. Correct the cell that the hover text names. `#VALUE!` when a cell range has the wrong size or holds text.
- **Example:**

  ```text
  =LINDBLAD.CREATE(2)
  ```

  ```text
  0 | 0 | 0 | 0 | 1 | 0 | 0 | 0
  ```
- **Method:** It puts the square root of n on the line just below the diagonal.

### `NUMBER_OPERATOR`

**In plain words:** Builds the matrix that counts the quanta. Use it to read the mean number of quanta with `expectation`.

- **Call:** `=LINDBLAD.NUMBER_OPERATOR(d)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | number or cell | none | Dimension | Dimension, unitless integer in 1..16. |
- **Result:** Dimensionless interleaved row-major matrix as a column.
- **Errors:** `#NUM!` when an input is out of range. Cause: `d` is 0 or above 16, or `out` is too short. Correct the cell that the hover text names. `#VALUE!` when a cell range has the wrong size or holds text.
- **Example:**

  ```text
  =LINDBLAD.NUMBER_OPERATOR(3)
  ```

  ```text
  0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 0
  ```
- **Method:** It puts 0, 1, 2 and so on on the diagonal.

### `SPIN_Z`

**In plain words:** Builds the spin matrix for the z direction, for spin j = (d-1)/2. Use it as an energy term in a magnetic field.

- **Call:** `=LINDBLAD.SPIN_Z(d)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | number or cell | none | Dimension | Dimension, unitless integer in 1..16. |
- **Result:** Dimensionless interleaved row-major matrix as a column.
- **Errors:** `#NUM!` when an input is out of range. Cause: `d` is 0 or above 16, or `out` is too short. Correct the cell that the hover text names. `#VALUE!` when a cell range has the wrong size or holds text.
- **Example:**

  ```text
  =LINDBLAD.SPIN_Z(2)
  ```

  ```text
  -0.5 | 0 | 0 | 0 | 0 | 0 | 0.5 | 0
  ```
- **Method:** It puts the values from -j to +j on the diagonal.

### `THERMAL_STATE`

**In plain words:** Builds the state of a mode in heat balance. Use it as a start state, or to compare with a steady state.

- **Call:** `=LINDBLAD.THERMAL_STATE(d, nbar)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | number or cell | none | Dimension | Dimension, unitless integer in 1..16. |
  | `nbar` | number or cell | none | Dimensionless finite mean occupation >= 0 | Dimensionless finite mean occupation >= 0. |
- **Result:** Dimensionless interleaved row-major density matrix as a column.
- **Errors:** `#NUM!` when an input is out of range. Cause: `d` is 0 or above 16, `nbar` is negative or not finite, or `out` is too short. Correct the cell that the hover text names. `#VALUE!` when a cell range has the wrong size or holds text.
- **Example:**

  ```text
  =LINDBLAD.THERMAL_STATE(2, 0.5)
  ```

  ```text
  0.75 | 0 | 0 | 0 | 0 | 0 | 0.25 | 0
  ```
- **Method:** It uses weights q^n with q = nbar/(1+nbar) and scales them to sum 1.

### `COHERENT_KET`

**In plain words:** Builds the state of a mode that acts most like a classical wave. Use it as a start state.

- **Call:** Office binding: `=LINDBLAD.COHERENT_KET(d, alpha)` with an amplitude record. XLL cell: `=LINDBLAD.COHERENT_KET(d, alpha_re, alpha_im)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | number or cell | none | Dimension | Dimension, unitless integer in 1..16. |
  | `alpha` | Office JavaScript `{re, im}` record | none | Dimensionless finite complex amplitude {re | Dimensionless finite complex amplitude {re, im}, modulus <= 64. |
- **Result:** Dimensionless interleaved unit ket as a column.
- **Errors:** `#NUM!` when an input is out of range. Cause: `d` is 0 or above 16, `alpha` is not finite or larger than 64, or `out` is too short. Correct the cell that the hover text names. `#VALUE!` when a cell range has the wrong size or holds text.
- **Example:** XLL formula; the Office binding uses the record form described above.

  ```text
  =LINDBLAD.COHERENT_KET(2, 0, 1)
  ```

  ```text
  0.707106781187 | 0 | 0 | 0.707106781187
  ```
- **Method:** It uses alpha^n / sqrt(n!) and scales the vector to length 1 over the `d` levels.

### `SPIN_RAISE`

**In plain words:** Builds the spin matrix that raises the spin value by one step. Use it to build `spin_x` and `spin_y`, or as a drive.

- **Call:** `=LINDBLAD.SPIN_RAISE(d)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | number or cell | none | Dimension | Dimension, unitless integer in 1..16. |
- **Result:** Dimensionless interleaved row-major matrix as a column.
- **Errors:** `#NUM!` when an input is out of range. Cause: `d` is 0 or above 16, or `out` is too short. Correct the cell that the hover text names. `#VALUE!` when a cell range has the wrong size or holds text.
- **Example:**

  ```text
  =LINDBLAD.SPIN_RAISE(2)
  ```

  ```text
  0 | 0 | 0 | 0 | 1 | 0 | 0 | 0
  ```
- **Method:** It fills the line below the diagonal with sqrt((k+1)(d-1-k)).

### `SPIN_LOWER`

**In plain words:** Builds the spin matrix that lowers the spin value by one step. Use it as a loss channel for a spin.

- **Call:** `=LINDBLAD.SPIN_LOWER(d)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | number or cell | none | Dimension | Dimension, unitless integer in 1..16. |
- **Result:** Dimensionless interleaved row-major matrix as a column.
- **Errors:** `#NUM!` when an input is out of range. Cause: `d` is 0 or above 16, or `out` is too short. Correct the cell that the hover text names. `#VALUE!` when a cell range has the wrong size or holds text.
- **Example:**

  ```text
  =LINDBLAD.SPIN_LOWER(2)
  ```

  ```text
  0 | 0 | 1 | 0 | 0 | 0 | 0 | 0
  ```
- **Method:** It is the transpose of `spin_raise`.

### `SPIN_X`

**In plain words:** Builds the spin matrix for the x direction. Use it as a drive term.

- **Call:** `=LINDBLAD.SPIN_X(d)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | number or cell | none | Dimension | Dimension, unitless integer in 1..16. |
- **Result:** Dimensionless interleaved row-major matrix as a column.
- **Errors:** `#NUM!` when an input is out of range. Cause: `d` is 0 or above 16, or `out` is too short. Correct the cell that the hover text names. `#VALUE!` when a cell range has the wrong size or holds text.
- **Example:**

  ```text
  =LINDBLAD.SPIN_X(2)
  ```

  ```text
  0 | 0 | 0.5 | 0 | 0.5 | 0 | 0 | 0
  ```
- **Method:** It is half of the sum of `spin_raise` and `spin_lower`.

### `SPIN_Y`

**In plain words:** Builds the spin matrix for the y direction. Use it as a drive term.

- **Call:** `=LINDBLAD.SPIN_Y(d)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | number or cell | none | Dimension | Dimension, unitless integer in 1..16. |
- **Result:** Dimensionless interleaved row-major matrix as a column.
- **Errors:** `#NUM!` when an input is out of range. Cause: `d` is 0 or above 16, or `out` is too short. Correct the cell that the hover text names. `#VALUE!` when a cell range has the wrong size or holds text.
- **Example:**

  ```text
  =LINDBLAD.SPIN_Y(2)
  ```

  ```text
  0 | 0 | 0 | 0.5 | 0 | -0.5 | 0 | 0
  ```
- **Method:** It is the difference of `spin_raise` and `spin_lower`, divided by 2i.

### `PROPAGATOR`

**In plain words:** Builds the matrix that moves any state forward by a time t. Use it when you move many states by the same time.

- **Call:** Office binding: `=LINDBLAD.PROPAGATOR(model, t)`. XLL cell: `=LINDBLAD.PROPAGATOR(d, h, jumps, rates, t)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `model` | Office JavaScript record | h and rates: 1 per time | System and loss channels | `{d, h, jumps, rates}`: integer d in 1..16; h has d*d finite Hermitian complex entries; jumps has k*d*d finite complex entries; rates has k finite nonnegative entries. h and jumps use interleaved real and imaginary parts. For an XLL cell pass these four fields as four arguments. |
  | `t` | number or cell | see limits | Finite time | Finite time, inverse Hamiltonian/rate units (hbar=1). |
- **Result:** d^4 dimensionless interleaved complex entries as a column.
- **Errors:** `#NUM!` when an input is out of range. Cause: `t` is not finite; a slice is too short; the result overflows. Correct the cell that the hover text names. `#VALUE!` when a cell range has the wrong size or holds text.
- **Example:** XLL formula; the Office binding uses the record form described above.

  ```text
  =LINDBLAD.PROPAGATOR(2, {0;0;0;0;0;0;0;0}, {0;0;1;0;0;0;0;0}, {1}, 1)
  ```

  ```text
  1 | 0 | 0 | 0 | 0 | 0 | 0.632120558829 | 0 | 0 | 0 | 0.606530659713 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0.606530659713 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0.367879441171 | 0
  ```
- **Method:** It takes the matrix exponential of the Liouvillian times t.

### `EVOLVE_EXACT`

**In plain words:** Gives the state after a time t, with no step error. Use it for small systems when you want the best answer.

- **Call:** Office binding: `=LINDBLAD.EVOLVE_EXACT(model, rho0, t)`. XLL cell: `=LINDBLAD.EVOLVE_EXACT(d, h, jumps, rates, rho0, t)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `model` | Office JavaScript record | h and rates: 1 per time | System and loss channels | `{d, h, jumps, rates}`: integer d in 1..16; h has d*d finite Hermitian complex entries; jumps has k*d*d finite complex entries; rates has k finite nonnegative entries. h and jumps use interleaved real and imaginary parts. For an XLL cell pass these four fields as four arguments. |
  | `rho0` | range of cells | none | Dimensionless | Dimensionless; exactly d*d finite complex entries, interleaved real/imaginary, row by row. |
  | `t` | number or cell | see limits | Finite time | Finite time, inverse Hamiltonian/rate units (hbar=1). |
- **Result:** Dimensionless interleaved state entries as a column.
- **Errors:** `#NUM!` when an input is out of range. Cause: `rho0` or `t` is not finite; a slice is too short; the result overflows. Correct the cell that the hover text names. `#VALUE!` when a cell range has the wrong size or holds text.
- **Example:** XLL formula; the Office binding uses the record form described above.

  ```text
  =LINDBLAD.EVOLVE_EXACT(2, {0;0;0;0;0;0;0;0}, {0;0;1;0;0;0;0;0}, {1}, {0;0;0;0;0;0;1;0}, 1)
  ```

  ```text
  0.632120558829 | 0 | 0 | 0 | 0 | 0 | 0.367879441171 | 0
  ```
- **Method:** It applies the propagator to the start state.

### `TWO_TIME_CORRELATION`

**In plain words:** Tells you how a measurement now relates to a measurement after a delay. Use it for spectra and decay times.

- **Call:** Office binding: `=LINDBLAD.TWO_TIME_CORRELATION(model, a, b, rho, tau)`. XLL cell: `=LINDBLAD.TWO_TIME_CORRELATION(d, h, jumps, rates, a, b, rho, tau)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `model` | Office JavaScript record | h and rates: 1 per time | System and loss channels | `{d, h, jumps, rates}`: integer d in 1..16; h has d*d finite Hermitian complex entries; jumps has k*d*d finite complex entries; rates has k finite nonnegative entries. h and jumps use interleaved real and imaginary parts. For an XLL cell pass these four fields as four arguments. |
  | `a` | range of cells | see limits | Observable units | Observable units; exactly d*d finite complex entries, interleaved real/imaginary, row by row. |
  | `b` | range of cells | see limits | Operator units | Operator units; exactly d*d finite complex entries, interleaved real/imaginary, row by row. |
  | `rho` | range of cells | none | Dimensionless | Dimensionless; exactly d*d finite complex entries, interleaved real/imaginary, row by row. |
  | `tau` | number or cell | see limits | Finite delay >= 0 | Finite delay >= 0, inverse Hamiltonian/rate units (hbar=1). |
- **Result:** One row: real, imaginary; units of a times units of b.
- **Errors:** `#NUM!` when an input is out of range. Cause: An input is not finite; `tau` is negative; `work` is too short; the exponential overflows. Correct the cell that the hover text names. `#VALUE!` when a cell range has the wrong size or holds text.
- **Example:** XLL formula; the Office binding uses the record form described above.

  ```text
  =LINDBLAD.TWO_TIME_CORRELATION(2, {0;0;0;0;0;0;0;0}, {0;0;1;0;0;0;0;0}, {1}, {1;0;0;0;0;0;1;0}, {1;0;0;0;0;0;1;0}, {0;0;0;0;0;0;1;0}, 1)
  ```

  ```text
  1 0
  ```
- **Method:** It uses the quantum regression rule with the propagator.

### `CORRELATION_SERIES`

**In plain words:** Does the same for many equally spaced delays. Use it to draw a whole curve.

- **Call:** Office binding: `=LINDBLAD.CORRELATION_SERIES(model, a, b, rho, dtau, samples)`. XLL cell: `=LINDBLAD.CORRELATION_SERIES(d, h, jumps, rates, a, b, rho, dtau, samples)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `model` | Office JavaScript record | h and rates: 1 per time | System and loss channels | `{d, h, jumps, rates}`: integer d in 1..16; h has d*d finite Hermitian complex entries; jumps has k*d*d finite complex entries; rates has k finite nonnegative entries. h and jumps use interleaved real and imaginary parts. For an XLL cell pass these four fields as four arguments. |
  | `a` | range of cells | see limits | Observable units | Observable units; exactly d*d finite complex entries, interleaved real/imaginary, row by row. |
  | `b` | range of cells | see limits | Operator units | Operator units; exactly d*d finite complex entries, interleaved real/imaginary, row by row. |
  | `rho` | range of cells | none | Dimensionless | Dimensionless; exactly d*d finite complex entries, interleaved real/imaginary, row by row. |
  | `dtau` | number or cell | see limits | Finite spacing >= 0 | Finite spacing >= 0, inverse Hamiltonian/rate units (hbar=1). |
  | `samples` | number or cell | none | Number of samples | Number of samples, unitless integer >= 1. |
- **Result:** Interleaved complex samples as a column, units of a times units of b.
- **Errors:** `#NUM!` when an input is out of range. Cause: An input is not finite; `dtau` is negative; `out` is empty; `work` is too short; the exponential overflows. Correct the cell that the hover text names. `#VALUE!` when a cell range has the wrong size or holds text.
- **Example:** XLL formula; the Office binding uses the record form described above.

  ```text
  =LINDBLAD.CORRELATION_SERIES(2, {0;0;0;0;0;0;0;0}, {0;0;1;0;0;0;0;0}, {1}, {1;0;0;0;0;0;1;0}, {1;0;0;0;0;0;1;0}, {0;0;0;0;0;0;1;0}, 0.5, 3)
  ```

  ```text
  1 | 0 | 1 | 0 | 1 | 0
  ```
- **Method:** It computes the propagator for `dtau` once and applies it again for each next delay.

### `EVOLVE_RK4`

**In plain words:** Gives the state after a time t, by a fixed number of equal steps. Use it when you want a fast, simple answer and know the step size is small enough.

- **Call:** Office binding: `=LINDBLAD.EVOLVE_RK4(model, rho0, t, steps)`. XLL cell: `=LINDBLAD.EVOLVE_RK4(d, h, jumps, rates, rho0, t, steps)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `model` | Office JavaScript record | h and rates: 1 per time | System and loss channels | `{d, h, jumps, rates}`: integer d in 1..16; h has d*d finite Hermitian complex entries; jumps has k*d*d finite complex entries; rates has k finite nonnegative entries. h and jumps use interleaved real and imaginary parts. For an XLL cell pass these four fields as four arguments. |
  | `rho0` | range of cells | none | Dimensionless | Dimensionless; exactly d*d finite complex entries, interleaved real/imaginary, row by row. |
  | `t` | number or cell | see limits | Finite time | Finite time, inverse Hamiltonian/rate units (hbar=1). |
  | `steps` | number or cell | none | Number of steps | Number of steps, unitless integer >= 1. |
- **Result:** Dimensionless interleaved state entries as a column.
- **Errors:** `#NUM!` when an input is out of range. Cause: `rho0` or `t` is not finite; `steps` is 0 or above 1048576; a slice is too short. Correct the cell that the hover text names. `#VALUE!` when a cell range has the wrong size or holds text.
- **Example:** XLL formula; the Office binding uses the record form described above.

  ```text
  =LINDBLAD.EVOLVE_RK4(2, {0;0;0;0;0;0;0;0}, {0;0;1;0;0;0;0;0}, {1}, {0;0;0;0;0;0;1;0}, 1, 16)
  ```

  ```text
  0.632120509547 | 0 | 0 | 0 | 0 | 0 | 0.367879490453 | 0
  ```
- **Method:** It uses the classical fourth-order Runge-Kutta method.

### `EVOLVE_RK4_DRIVEN`

**In plain words:** Does the same as `evolve_rk4`, but the energy changes with a cosine drive. Use it for a system under a periodic field.

- **Call:** Office binding: `=LINDBLAD.EVOLVE_RK4_DRIVEN(model, h1, omega, rho0, t, steps)`. XLL cell: `=LINDBLAD.EVOLVE_RK4_DRIVEN(d, h, jumps, rates, h1, omega, rho0, t, steps)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `model` | Office JavaScript record | h and rates: 1 per time | System and loss channels | `{d, h, jumps, rates}`: integer d in 1..16; h has d*d finite Hermitian complex entries; jumps has k*d*d finite complex entries; rates has k finite nonnegative entries. h and jumps use interleaved real and imaginary parts. For an XLL cell pass these four fields as four arguments. |
  | `h1` | range of cells | inverse time | Inverse time units | Inverse time units; exactly d*d finite complex entries, interleaved real/imaginary, row by row. |
  | `omega` | number or cell | inverse time | Finite drive angular frequency | Finite drive angular frequency, inverse time units. |
  | `rho0` | range of cells | none | Dimensionless | Dimensionless; exactly d*d finite complex entries, interleaved real/imaginary, row by row. |
  | `t` | number or cell | see limits | Finite time | Finite time, inverse Hamiltonian/rate units (hbar=1). |
  | `steps` | number or cell | none | Number of steps | Number of steps, unitless integer >= 1. |
- **Result:** Dimensionless interleaved state entries as a column.
- **Errors:** `#NUM!` when an input is out of range. Cause: `h1` is not Hermitian; `omega`, `rho0` or `t` is not finite; `steps` is out of range; a slice is too short. Correct the cell that the hover text names. `#VALUE!` when a cell range has the wrong size or holds text.
- **Example:** XLL formula; the Office binding uses the record form described above.

  ```text
  =LINDBLAD.EVOLVE_RK4_DRIVEN(2, {0;0;0;0;0;0;0;0}, {0;0;1;0;0;0;0;0}, {1}, {0;0;0;0;0;0;0;0}, 1, {0;0;0;0;0;0;1;0}, 1, 16)
  ```

  ```text
  0.632120509547 | 0 | 0 | 0 | 0 | 0 | 0.367879490453 | 0
  ```
- **Method:** It uses the fourth-order Runge-Kutta method with the energy H + cos(omega s) H1.

### `STEADY_STATE`

**In plain words:** Tells you the state that the system reaches after a long time. Use it to see the end point without a time loop.

- **Call:** Office binding: `=LINDBLAD.STEADY_STATE(model)`. XLL cell: `=LINDBLAD.STEADY_STATE(d, h, jumps, rates)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `model` | Office JavaScript record | h and rates: 1 per time | System and loss channels | `{d, h, jumps, rates}`: integer d in 1..16; h has d*d finite Hermitian complex entries; jumps has k*d*d finite complex entries; rates has k finite nonnegative entries. h and jumps use interleaved real and imaginary parts. For an XLL cell pass these four fields as four arguments. |
- **Result:** Dimensionless interleaved unit-trace state as a column.
- **Errors:** `#NUM!` when an input is out of range. Cause: A slice is too short, or the steady state is not unique (for example a model with no loss). Correct the cell that the hover text names. `#VALUE!` when a cell range has the wrong size or holds text.
- **Example:** XLL formula; the Office binding uses the record form described above.

  ```text
  =LINDBLAD.STEADY_STATE(2, {0;0;0;0;0;0;0;0}, {0;0;1;0;0;0;0;0}, {1})
  ```

  ```text
  1 | 0 | 0 | 0 | 0 | 0 | 0 | 0
  ```
- **Method:** It solves the Liouvillian equation with the trace row by Gaussian elimination.

### `NO_JUMP_EVOLVE`

**In plain words:** Tells you how a state evolves while no jump happens, and how likely that is.

- **Call:** Office binding: `=LINDBLAD.NO_JUMP_EVOLVE(model, psi, t)`. XLL cell: `=LINDBLAD.NO_JUMP_EVOLVE(d, h, jumps, rates, psi, t)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `model` | Office JavaScript record | h and rates: 1 per time | System and loss channels | `{d, h, jumps, rates}`: integer d in 1..16; h has d*d finite Hermitian complex entries; jumps has k*d*d finite complex entries; rates has k finite nonnegative entries. h and jumps use interleaved real and imaginary parts. For an XLL cell pass these four fields as four arguments. |
  | `psi` | range of cells | none | Dimensionless | Dimensionless; exactly d finite complex amplitudes, interleaved real/imaginary, row by row. |
  | `t` | number or cell | see limits | Finite time >= 0 | Finite time >= 0, inverse Hamiltonian/rate units (hbar=1). |
- **Result:** One row: survival probability, then the dimensionless interleaved ket.
- **Errors:** `#NUM!` when an input is out of range. Cause: `psi` or `t` is not finite; `t` is negative; a slice is too short. Correct the cell that the hover text names. `#VALUE!` when a cell range has the wrong size or holds text.
- **Example:** XLL formula; the Office binding uses the record form described above.

  ```text
  =LINDBLAD.NO_JUMP_EVOLVE(2, {0;0;0;0;0;0;0;0}, {0;0;1;0;0;0;0;0}, {1}, {0;0;1;0}, 1)
  ```

  ```text
  0.367879441171 0 0 0.606530659713 0
  ```
- **Method:** It applies exp(-i H_eff t) to the vector.

### `JUMP_TRAJECTORY`

**In plain words:** Follows one random history of the system up to time t. You give the random numbers.

- **Call:** Office binding: `=LINDBLAD.JUMP_TRAJECTORY(model, psi0, t, uniforms)`. XLL cell: `=LINDBLAD.JUMP_TRAJECTORY(d, h, jumps, rates, psi0, t, uniforms)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `model` | Office JavaScript record | h and rates: 1 per time | System and loss channels | `{d, h, jumps, rates}`: integer d in 1..16; h has d*d finite Hermitian complex entries; jumps has k*d*d finite complex entries; rates has k finite nonnegative entries. h and jumps use interleaved real and imaginary parts. For an XLL cell pass these four fields as four arguments. |
  | `psi0` | range of cells | none | Dimensionless | Dimensionless; exactly d finite complex amplitudes, interleaved real/imaginary, row by row. |
  | `t` | number or cell | see limits | Finite time >= 0 | Finite time >= 0, inverse Hamiltonian/rate units (hbar=1). |
  | `uniforms` | number or cell | none | Unitless numbers in [0 | Unitless numbers in [0,1), a column or row. |
- **Result:** One row: jump count, then the dimensionless interleaved ket.
- **Errors:** `#NUM!` when an input is out of range. Cause: An input is not valid; a slice is too short; `psi0` is the zero vector; the random numbers run out; there are more than 4096 jumps. Correct the cell that the hover text names. `#VALUE!` when a cell range has the wrong size or holds text.
- **Example:** XLL formula; the Office binding uses the record form described above.

  ```text
  =LINDBLAD.JUMP_TRAJECTORY(2, {0;0;0;0;0;0;0;0}, {0;0;1;0;0;0;0;0}, {1}, {0;0;1;0}, 0.25, {0.5;0.5;0.5})
  ```

  ```text
  0 0 0 1 0
  ```
- **Method:** It finds each waiting time by bisection and picks the channel from the second random number.

### `QUBIT_RELAXATION`

**In plain words:** Tells you how a free qubit decays and loses its phase over time.

- **Call:** `=LINDBLAD.QUBIT_RELAXATION(gamma1, gamma_phi, omega, rho0, t)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma1` | number or cell | inverse time | Finite relaxation rate >= 0 | Finite relaxation rate >= 0, inverse time units. |
  | `gamma_phi` | number or cell | inverse time | Finite dephasing rate >= 0 | Finite dephasing rate >= 0, inverse time units. |
  | `omega` | number or cell | inverse time | Finite qubit angular frequency | Finite qubit angular frequency, inverse time units. |
  | `rho0` | range of cells | none | Dimensionless 2x2 state | Dimensionless 2x2 state; exactly 4 complex entries, interleaved real/imaginary, row by row. |
  | `t` | number or cell | see limits | Finite time >= 0 | Finite time >= 0, inverse rate units. |
- **Result:** Dimensionless interleaved state entries as a column.
- **Errors:** `#NUM!` when an input is out of range. Cause: A rate is negative, `omega` or `t` is not finite or negative, `rho0` is not Hermitian, or `out` is too short. Correct the cell that the hover text names. `#VALUE!` when a cell range has the wrong size or holds text.
- **Example:**

  ```text
  =LINDBLAD.QUBIT_RELAXATION(1, 0, 0, {0;0;0;0;0;0;1;0}, 1)
  ```

  ```text
  0.632120558829 | 0 | 0 | 0 | 0 | 0 | 0.367879441171 | 0
  ```
- **Method:** It uses the closed formulas with exp(-gamma1 t) and exp(-gamma2 t).

### `DRIVEN_QUBIT_STEADY_STATE`

**In plain words:** Tells you the state that a qubit reaches under a steady drive with loss.

- **Call:** `=LINDBLAD.DRIVEN_QUBIT_STEADY_STATE(omega_rabi, detuning, gamma1, gamma_phi)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `omega_rabi` | number or cell | inverse time | Finite Rabi frequency | Finite Rabi frequency, inverse time units. |
  | `detuning` | number or cell | inverse time | Finite detuning | Finite detuning, inverse time units. |
  | `gamma1` | number or cell | inverse time | Finite relaxation rate >= 0 | Finite relaxation rate >= 0, inverse time units. |
  | `gamma_phi` | number or cell | inverse time | Finite dephasing rate >= 0 | Finite dephasing rate >= 0, inverse time units. |
- **Result:** Dimensionless interleaved unit-trace state as a column.
- **Errors:** `#NUM!` when an input is out of range. Cause: `gamma1` is 0 or negative; `gamma_phi` is negative; an input is not finite; `out` is too short. Correct the cell that the hover text names. `#VALUE!` when a cell range has the wrong size or holds text.
- **Example:**

  ```text
  =LINDBLAD.DRIVEN_QUBIT_STEADY_STATE(1, 0, 1, 0)
  ```

  ```text
  0.666666666667 | 0 | 0 | 0.333333333333 | 0 | -0.333333333333 | 0.333333333333 | 0
  ```
- **Method:** It uses the closed solution of the optical Bloch equations.

### `QUBIT_THERMAL_RELAXATION`

**In plain words:** Tells you how a qubit in a warm bath moves to heat balance.

- **Call:** `=LINDBLAD.QUBIT_THERMAL_RELAXATION(gamma1, nbar, gamma_phi, omega, rho0, t)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma1` | number or cell | inverse time | Finite relaxation rate >= 0 | Finite relaxation rate >= 0, inverse time units. |
  | `nbar` | number or cell | none | Dimensionless finite mean bath occupation >= 0 | Dimensionless finite mean bath occupation >= 0. |
  | `gamma_phi` | number or cell | inverse time | Finite dephasing rate >= 0 | Finite dephasing rate >= 0, inverse time units. |
  | `omega` | number or cell | inverse time | Finite qubit angular frequency | Finite qubit angular frequency, inverse time units. |
  | `rho0` | range of cells | none | Dimensionless 2x2 state | Dimensionless 2x2 state; exactly 4 complex entries, interleaved real/imaginary, row by row. |
  | `t` | number or cell | see limits | Finite time >= 0 | Finite time >= 0, inverse rate units. |
- **Result:** Dimensionless interleaved state entries as a column.
- **Errors:** `#NUM!` when an input is out of range. Cause: A rate or `nbar` is negative; `omega` or `t` is not finite; `rho0` is not Hermitian; `out` is too short; a result is not finite. Correct the cell that the hover text names. `#VALUE!` when a cell range has the wrong size or holds text.
- **Example:**

  ```text
  =LINDBLAD.QUBIT_THERMAL_RELAXATION(1, 0.5, 0, 0, {0;0;0;0;0;0;1;0}, 1)
  ```

  ```text
  0.648498537573 | 0 | 0 | 0 | 0 | 0 | 0.351501462427 | 0
  ```
- **Method:** It uses the closed formulas with the total rate gamma1 (2 nbar + 1).

### `BLOCH_VECTOR`

**In plain words:** Turns a qubit state into three coordinates on a ball. Use it to draw the state.

- **Call:** `=LINDBLAD.BLOCH_VECTOR(rho)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rho` | range of cells | none | Dimensionless 2x2 state | Dimensionless 2x2 state; exactly 4 complex entries, interleaved real/imaginary, row by row. |
- **Result:** Dimensionless x, y, z as a column.
- **Errors:** `#NUM!` when an input is out of range. Cause: `rho` is not Hermitian or not finite, or `out` is too short. Correct the cell that the hover text names. `#VALUE!` when a cell range has the wrong size or holds text.
- **Example:**

  ```text
  =LINDBLAD.BLOCH_VECTOR(THERMAL_STATE(2, 0.5))
  ```

  ```text
  0 | 0 | -0.5
  ```
- **Method:** It takes x = 2 Re r10, y = 2 Im r10 and z = r11 - r00.

### `BLOCH_STATE`

**In plain words:** Turns three ball coordinates into a qubit state. It is the reverse of `bloch_vector`.

- **Call:** `=LINDBLAD.BLOCH_STATE(x, y, z)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number or cell | none | Dimensionless finite Bloch x component | Dimensionless finite Bloch x component. |
  | `y` | number or cell | none | Dimensionless finite Bloch y component | Dimensionless finite Bloch y component. |
  | `z` | number or cell | none | Dimensionless finite Bloch z component | Dimensionless finite Bloch z component. |
- **Result:** Dimensionless interleaved 2x2 state as a column.
- **Errors:** `#NUM!` when an input is out of range. Cause: A coordinate is not finite, or `out` is too short. Correct the cell that the hover text names. `#VALUE!` when a cell range has the wrong size or holds text.
- **Example:**

  ```text
  =LINDBLAD.BLOCH_STATE(0, 0, 1)
  ```

  ```text
  0 | 0 | 0 | 0 | 0 | 0 | 1 | 0
  ```
- **Method:** It puts (1-z)/2 and (1+z)/2 on the diagonal and (x + i y)/2 below it.

## Errors

A failed call shows an Excel error. The message is the hover text of the cell.

| Cause | Excel error | Message form |
| ----- | ----------- | ------------ |
| Status `invalid_input` or `no_value` of the module | `#NUM!` | `<input>: <reason>` |
| Any other status of the module (for example a bad buffer) | `#VALUE!` | `<input>: <reason>` |
| A dimension or count outside its range, found before the call | `#NUM!` | `<name>: must be an integer in 1..<max>` |

## Number types

Cells hold double-precision numbers. Single precision is not available in Excel.

Use one unit of time throughout a call. Energy matrices and rates use its inverse, with hbar = 1. The library does not convert units. A complex entry uses two cells: its real part, then its imaginary part. Matrices use row order. For example, a 2-by-2 matrix needs eight cells.

`steps` must be an integer from 1 to 1048576. XLL `samples` must be an integer from 1 to 65536. The Office binding permits sample counts from 1 to 2^30. Clear the cells where an array result will spill. The native add-in has its own limits on [docs/excel-xll.md](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/excel-xll.md).

## Accuracy

The numerical functions were compared with independent calculations at 60 decimal digits. Double-precision NumPy and SciPy calculations provide a second comparison. The bindings also replay results against the Rust library. This checks that the binding preserves values.

The largest reported f64 error is about 1.6516e+12 times epsilon times the row scale, in `evolve_adaptive`. Epsilon is `2^-52`. The row scale is at least 1 and grows with the size of the reference value and the terms in the calculation. This is a scaled error, not a relative error of every result.

The largest errors include time-step error in adaptive evolution. A smaller tolerance can reduce this error. Fixed-step evolution needs enough steps. The full measurements are in [the accuracy report](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/validation-report.json).

## Release notes

- Unreleased: Excel pages and 41 add-in functions in this repository, in double precision. There is no store or registry release.
- The Rust, Python and JavaScript releases 0.1.0 and 0.1.1 do not change these functions.

Read the full list in [CHANGELOG.md](https://github.com/ricemath/ricemath-lindblad/blob/main/CHANGELOG.md).

## Help

Report a problem on the [issues page](https://github.com/ricemath/ricemath-lindblad/issues).

## Technical notes

### Status

Nothing is published: no AppSource entry and no npm package. The Office.js add-in is built and checked by `tools/gate.sh` without Excel. The XLL page is [docs/excel-xll.md](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/excel-xll.md).

### How it works

- `excel/src/functions.html` is the shared runtime page. It loads the module once, calls
  `setEngine` and associates every function with its Excel id.
- `excel/generated/functions.json` is made from the JSDoc of `excel/src/functions.ts` by
  `node excel/tools/addin.mjs functions-json`. The gate checks that it is current.
- `excel/src/engine.ts` holds the engine and the error mapping.
- The Rust code is the same code as in `docs/wasm.md`: the crate `ricemath_lindblad`, the C ABI of
  `capi/` and the module of `wasm/`.

### Build and sideload

These steps are owner steps. The gate does not run them.

1. Build the add-in: `node excel/tools/addin.mjs build target/excel/dist`.
2. Serve `target/excel/dist` over HTTPS on `localhost:3000`.
3. In Excel, use Insert > Add-ins > Upload My Add-in and choose the manifest.

The URLs in `excel/manifest.xml` are placeholders. The online `office-addin-manifest validate` is an
owner check; the gate runs only the offline check `node excel/tools/addin.mjs check-manifest`.

### Lint and tests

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


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-lindblad/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-lindblad/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
