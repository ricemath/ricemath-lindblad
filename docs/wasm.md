# WebAssembly module and JavaScript wrapper

The workspace member `wasm/` (crate `ricemath-lindblad-wasm`, not published) builds a WebAssembly
module with a plain C ABI: no wasm-bindgen and no import. It uses the core crate and the detail
record of the C library `capi/` (see `docs/c-api.md`).

## Status

| Part | Content | Status |
| ---- | ------- | ------ |
| 1 | Module, call exports, calls of 17 functions (numbers 0 to 16) | done |
| 2 | Calls of the other 24 functions (numbers 17 to 40) | done |
| 3 | JavaScript wrapper | done |
| 4 | Gate step: types check and fixture replay | done |
| 5 | This document in full, and the example | done |

## Install from npm

The module and the wrapper are on npm as `@ricemath/lindblad`:

```sh
npm install @ricemath/lindblad
```

Use Node 22 or later. The package is an ES module only. The npm page is
https://www.npmjs.com/package/@ricemath/lindblad. The text below tells how to build from source.

## Build

The owner installs the target once with `rustup target add wasm32-unknown-unknown`.
From the repository root, build the module:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-lindblad-wasm --target wasm32-unknown-unknown
```

The output is `target/wasm32-unknown-unknown/release/ricemath_lindblad_wasm.wasm`.
The gate copies it to `target/wasm/ricemath_lindblad_wasm.wasm`.

## Use from Node

Use Node 22 or later. Read the module bytes and pass them to `load`; paths below
are relative to the repository root:

```js
import { readFileSync } from 'node:fs';
import { load } from './wasm/js/lindblad.js';
const m = await load(readFileSync('target/wasm32-unknown-unknown/release/ricemath_lindblad_wasm.wasm'));
const rho = m.f64.thermalState(2, 0.5);
console.log(m.f64.traceOf(2, rho));
```

Use `m.f32` for single precision. The wrapper members and return shapes are
listed below; [example.mjs](../wasm/js/example.mjs) shows values and error handling.

## Rules

- Use one instance per thread or worker. The module reuses argument, result and
  error storage; do not share an instance between concurrent calls.
- The WebAssembly import list is empty (`WebAssembly.Module.imports(module)` returns
  `[]`): no WASI, JavaScript imports or wasm-bindgen runtime is required.
- Every ABI float slot is f64. The f32 entry rounds inputs to f32 in the module,
  computes in f32 and promotes results to f64; wrapper buffers are Float64Arrays.
- An argument list has at most 16777216 values. Counts and indices must be integer
  values in that range; core input limits still apply (for example, `d <= 16`).
- A panic traps as a `WebAssembly.RuntimeError`. Ordinary input and numerical
  errors throw `LindbladError` with status, code, input and reason.
- The JavaScript package is `@ricemath/lindblad` and has no dependencies.
  `wasm/build-npm.sh` puts the module next to the wrapper, and `load()` with no
  argument loads it; `.github/workflows/npm.yml` publishes it on an `npm-v*` tag.

## Tests and proof of equal bits

Run `nice -n 10 tools/gate.sh`. Its WebAssembly step builds the module offline, copies it
to `target/wasm/`, checks declarations with `wasm/tests/check-types.mjs`, and compares native
fixture results with Node through `wasm/tests/replay.mjs`. It prints `SKIPPED:` when Node
or the `wasm32-unknown-unknown` target is absent.

The native example `wasm/examples/fixture_results.rs` includes all fourteen fixture files
and emits 1,109 rows: 381 per precision for values, 28 for correlation, 16 for driven,
36 for entropy, 26 for fidelity, 40 for spin, and 27/28 for thermal qubit f64/f32.
Each tab-separated `R` line contains precision, function number, unique file/row/function/case
id, argument bits, result bits, status and detail field (`-` means empty). Float lists use
semicolon-separated, sixteen-digit hexadecimal f64 bit patterns, including promoted f32
values and NaNs. The final `END <count>` checks completeness. A bad call, unexpected success,
wrong error kind or wrong field fails the native example.

The 36 caller-buffer error rows listed in the replay script are checked natively with their
fixture buffer sizes. Every row also goes through the numbered ABI with internally sized
buffers; those 36 calls check the resulting success bits. No ABI or fixture changes are needed.
Node rejects imports, missing function coverage in either precision, duplicate row ids,
count differences and any status, detail-field or bit difference. It prints at most twenty
fixture differences. Three named wrapper members are compared with `call` in both precisions.
The type check compares runtime value exports and `Functions` members with declarations,
and requires a package with no `private` key and no dependencies.

## Module ABI

Every float argument and result is an f64. The f32 call rounds each float argument to f32 and gives
the f32 results as f64. An integer wider than 53 bits travels as its bit pattern in an f64 slot
(`f64::from_bits`); the wrapper gives `BigInt` for it. A count or an index is an f64 with an integer
value from 0 to 16777216.

Exports (an address is a 32-bit offset into the linear memory):

| Export | Meaning |
| ------ | ------- |
| `rm_lindblad_wasm_args(count) -> u32` | Set the argument list to `count` zeros; return its address (0 if `count` is above 16777216). Call it again before each call; it can move the list. |
| `rm_lindblad_wasm_call(function) -> i32` | Run the function with f64; return the status. |
| `rm_lindblad_wasm_call_f32(function) -> i32` | Run the function with f32 arguments; return the status. |
| `rm_lindblad_wasm_result_ptr() -> u32`, `rm_lindblad_wasm_result_len() -> u32` | Address and f64 count of the result list. Empty after an error. |
| `rm_lindblad_wasm_error_ptr() -> u32` | Address of the detail record of the last call (layout of `RmLindbladErrorDetail` in `docs/c-api.md`). |
| `rm_lindblad_wasm_function_count() -> u32`, `rm_lindblad_wasm_function_name(function) -> u32` | Number of functions (41) and the address of a name (0 for an unknown number). |
| `rm_lindblad_wasm_status_name(status) -> u32` | Address of the kind name of a status; `bad_call` for 100. |
| `rm_lindblad_wasm_version() -> u32` | Address of the version text. |

Call order: `args(count)`, write the `count` values, `call` or `call_f32`, check the status, read the
result list (`result_ptr`, `result_len`) and, after an error, the detail record. The call ends the
use of earlier addresses of the result list.

Status: 0 for success; the C code of a core error (low byte the kind, the rest the position of the
argument in the C function, see `docs/c-api.md`); 100 (`RM_LINDBLAD_WASM_BAD_CALL`) for a wrong
count, an unknown function number or a list of more than 16777216 values. All function numbers 0 to 40 are implemented.

Record layout: the detail record is `RmLindbladErrorDetail` of the C library (`code` at 0, `set` at
4, `expected` at 8, `found` at 16, `index` at 24, `expected_value` at 32, `found_value` at 40,
`field` at 48, `reason` at 80). After a call with status 100 only `code` and `reason` are set.

Argument layout: the arguments in the order of the Rust function. A slice that has another argument
after it has a count in front of it (a complex slice counts complex numbers); a slice at the end is
the rest of the list. A complex number is two f64 (`re`, `im`). A model is `d`, then `h`, `jumps`
and `rates` each as a count and the values. The result list is the return value (a complex number is
`re`, `im`), then the buffers in the order of the parameters; a failed call has an empty list.

| No. | Function | Arguments | Result |
| --- | -------- | --------- | ------ |
| 0 | `complex_expm` | `n`, count, `a`, `t` | `out` (n² complex) |
| 1 | `lindblad_rhs` | model, `rho` | `out` (d² complex) |
| 2 | `liouvillian` | model | `out` (d⁴ complex) |
| 3 | `effective_hamiltonian` | model | `out` (d² complex) |
| 4 | `evolve_adaptive` | model, count, `rho0`, `t`, `tol` | steps, `out` (d² complex) |
| 5 | `normalize_ket` | `d`, `psi` | norm, `out` (d complex) |
| 6 | `jump_probabilities` | model, `psi` | total, rates (one per jump) |
| 7 | `apply_jump` | model, `which`, `psi` | `out` (d complex) |
| 8 | `expectation` | `d`, count, `op`, `rho` | `re`, `im` |
| 9 | `trace_of` | `d`, `a` | `re`, `im` |
| 10 | `hermiticity_defect` | `d`, `a` | value |
| 11 | `purity_of` | `d`, `rho` | value |
| 12 | `hermitian_eigenvalues` | `d`, `a` | d values |
| 13 | `von_neumann_entropy` | `d`, `rho` | value |
| 14 | `trace_distance` | `d`, count, `rho`, `sigma` | value |
| 15 | `hermitian_eigensystem` | `d`, `a` | d values, d² complex vectors (columns) |
| 16 | `state_fidelity` | `d`, count, `rho`, `sigma` | value |
| 17 | `destroy` | `d` | d² complex |
| 18 | `create` | `d` | d² complex |
| 19 | `number_operator` | `d` | d² complex |
| 20 | `thermal_state` | `d`, `nbar` | d² complex |
| 21 | `coherent_ket` | `d`, `alpha.re`, `alpha.im` | d complex |
| 22 | `spin_z` | `d` | d² complex |
| 23 | `spin_raise` | `d` | d² complex |
| 24 | `spin_lower` | `d` | d² complex |
| 25 | `spin_x` | `d` | d² complex |
| 26 | `spin_y` | `d` | d² complex |
| 27 | `propagator` | model, `t` | d⁴ complex |
| 28 | `evolve_exact` | model, count, `rho0`, `t` | d² complex |
| 29 | `two_time_correlation` | model, count, `a`, count, `b`, count, `rho`, `tau` | `re`, `im` |
| 30 | `correlation_series` | model, count, `a`, count, `b`, count, `rho`, `dtau`, samples | samples complex |
| 31 | `evolve_rk4` | model, count, `rho0`, `t`, `steps` | d² complex |
| 32 | `evolve_rk4_driven` | model, count, `h1`, `omega`, count, `rho0`, `t`, `steps` | d² complex |
| 33 | `steady_state` | model | d² complex |
| 34 | `no_jump_evolve` | model, count, `psi`, `t` | survival probability, d complex |
| 35 | `jump_trajectory` | model, count, `psi0`, `t`, `uniforms` | jump count, d complex |
| 36 | `qubit_relaxation` | `gamma1`, `gamma_phi`, `omega`, count, `rho0`, `t` | 4 complex |
| 37 | `driven_qubit_steady_state` | `omega_rabi`, `detuning`, `gamma1`, `gamma_phi` | 4 complex |
| 38 | `qubit_thermal_relaxation` | `gamma1`, `nbar`, `gamma_phi`, `omega`, count, `rho0`, `t` | 4 complex |
| 39 | `bloch_vector` | `rho` | 3 real values (x, y, z) |
| 40 | `bloch_state` | `x`, `y`, `z` | 4 complex |

Work buffers (`work`) and buffer lengths are not arguments; the module sizes them from `d`.
For `correlation_series`, `samples` is an integer count from 0 to 16777216; the core rejects zero.
The delays are 0, `dtau`, …, `(samples - 1) dtau`. The final `uniforms` list is real.

## JavaScript wrapper

`wasm/js/lindblad.js` is an ES module for Node 22 and browsers. It exports frozen `STATUS`
(C error kinds and `BAD_CALL: 100`), `LindbladError`, and async `load(source)`. Supply an
`ArrayBuffer`, a typed-array view (only its byte range is used), or a compiled
`WebAssembly.Module`. Loading does no network access. See Build above for the cargo command.

`load` returns exactly `version`, `exports` (the raw WebAssembly exports), `functionNames`,
`f64`, and `f32`. Each precision object has `call(name, args)` for the flat ABI above and
the members below. Numbers are resolved from `functionNames`, never hard-coded.
Arguments follow the ABI table, omitting explicit counts. `model` is `{d, h, jumps, rates}`;
`alpha` is `{re, im}`. Buffers are arrays, Float32Arrays or Float64Arrays, with complex
entries interleaved as real then imaginary. Both precisions return copied Float64Arrays;
the f32 computations and rounding occur in the module. Copies survive later calls and
memory growth. Raw `call` returns the complete flat result.

| Members | Module functions (same order) |
| ------- | ----------------------------- |
| `complexExpm`, `lindbladRhs`, `liouvillian` | `complex_expm`, `lindblad_rhs`, `liouvillian` |
| `effectiveHamiltonian`, `evolveAdaptive`, `normalizeKet` | `effective_hamiltonian`, `evolve_adaptive`, `normalize_ket` |
| `jumpProbabilities`, `applyJump`, `expectation`, `traceOf` | `jump_probabilities`, `apply_jump`, `expectation`, `trace_of` |
| `hermiticityDefect`, `purityOf`, `hermitianEigenvalues` | `hermiticity_defect`, `purity_of`, `hermitian_eigenvalues` |
| `vonNeumannEntropy`, `traceDistance`, `hermitianEigensystem`, `stateFidelity` | `von_neumann_entropy`, `trace_distance`, `hermitian_eigensystem`, `state_fidelity` |
| `destroy`, `create`, `numberOperator`, `thermalState`, `coherentKet` | `destroy`, `create`, `number_operator`, `thermal_state`, `coherent_ket` |
| `spinZ`, `spinRaise`, `spinLower`, `spinX`, `spinY` | `spin_z`, `spin_raise`, `spin_lower`, `spin_x`, `spin_y` |
| `propagator`, `evolveExact`, `twoTimeCorrelation`, `correlationSeries` | `propagator`, `evolve_exact`, `two_time_correlation`, `correlation_series` |
| `evolveRk4`, `evolveRk4Driven`, `steadyState` | `evolve_rk4`, `evolve_rk4_driven`, `steady_state` |
| `noJumpEvolve`, `jumpTrajectory`, `qubitRelaxation` | `no_jump_evolve`, `jump_trajectory`, `qubit_relaxation` |
| `drivenQubitSteadyState`, `qubitThermalRelaxation`, `blochVector`, `blochState` | `driven_qubit_steady_state`, `qubit_thermal_relaxation`, `bloch_vector`, `bloch_state` |

Complex scalar results are frozen `{re, im}` objects, matching Rust `Complex`. Real scalars
are numbers. Eigenpairs return frozen `{values, vectors}`. Functions with a scalar and an
output buffer return frozen `{steps, out}`, `{norm, out}`, `{total, out}`, `{survival, out}`,
or `{count, out}` respectively. Buffer contents remain writable. The hand-written
`lindblad.d.ts` declares every member and exports result types without runtime exports.

`LindbladError` extends `Error`: `status` is the full C return code, `code` its kind name,
`input` the detail field, and `reason` the explanation. Its frozen `detail` retains the
C record's field names, presence bits and numeric values (`expected`, `found`, `index`
are BigInt). Unknown names throw status 100 before any module call.

### Wrapper checks

This Node example also checks the value, error and declaration criteria. Run from the root;
the assertions compare named results with the core module, without reference fixtures:

```js
// node --input-type=module <<'JS'
import { readFileSync } from 'node:fs';
import assert from 'node:assert/strict';
import { load, LindbladError, STATUS } from './wasm/js/lindblad.js';
const bytes = readFileSync('target/wasm32-unknown-unknown/release/ricemath_lindblad_wasm.wasm');
const m = await load(bytes);
assert.deepEqual(Object.keys(m).sort(), ['exports', 'f32', 'f64', 'functionNames', 'version']);
for (const f of [m.f64, m.f32]) {
  const rho = f.thermalState(2, 0);
  const trace = f.traceOf(2, rho);
  assert.deepEqual([...rho], [...f.call('thermal_state', [2, 0])]);
  assert.deepEqual([trace.re, trace.im], [...f.call('trace_of', [2, ...rho])]);
  assert.ok(Object.isFrozen(trace));
  assert.throws(() => f.destroy(0), e => e instanceof LindbladError &&
    e.status === (256 | STATUS.INVALID_INPUT) && e.code === 'invalid_input' && e.input === 'd');
  assert.throws(() => f.call('absent', []), e => e instanceof LindbladError && e.status === 100);
}
const declarations = readFileSync('wasm/js/lindblad.d.ts', 'utf8');
const body = declarations.split('export interface Functions {')[1].split('\n}')[0];
const names = [...body.matchAll(/^  (\w+)\(/gm)].map(match => match[1]).sort();
assert.deepEqual(names, Object.keys(m.f64).sort());
const padded = new Uint8Array(bytes.length + 16);
padded.set(bytes, 8);
assert.equal((await load(padded.subarray(8, -8))).version, m.version);
assert.equal((await load(bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.byteLength))).version, m.version);
assert.equal((await load(await WebAssembly.compile(bytes))).version, m.version);
const saved = m.f64.destroy(2);
m.exports.memory.grow(1);
assert.deepEqual([...m.f64.destroy(2)], [...saved]);
// Given each declared signature, compare its packed call and decoded result with the ABI.
const model = { d: 2, h: [0,0,0,0,0,0,0,0], jumps: [0,0,1,0,0,0,0,0], rates: [1] };
const rho = [1,0,0,0,0,0,0,0], psi = [0,0,1,0];
const inputs = { model, d: 2, n: 2, a: rho, b: rho, op: rho, h1: model.h,
  rho, rho0: rho, sigma: rho, psi, psi0: psi, uniforms: [0.5], alpha: { re: 0.2, im: 0.1 },
  t: 0.1, tau: 0.1, dtau: 0.1, tol: 0.001, steps: 2, samples: 2, which: 0,
  gamma1: 1, gamma_phi: 0.1, omega: 0.2, omega_rabi: 0.5, detuning: 0.1, nbar: 0.2, x: 0, y: 0, z: -1 };
for (const f of [m.f64, m.f32]) for (const match of body.matchAll(/^  (\w+)\(([^)]*)\)/gm)) {
  const [, member, signature] = match;
  if (member === 'call') continue;
  const parameters = signature.split(', ').map(p => p.split(':')[0]);
  const args = parameters.map(p => inputs[p]), raw = [];
  parameters.forEach((p, i) => {
    const v = args[i];
    if (p === 'model') raw.push(v.d, v.h.length/2, ...v.h, v.jumps.length/2, ...v.jumps, v.rates.length, ...v.rates);
    else if (p === 'alpha') raw.push(v.re, v.im);
    else if (Array.isArray(v)) { if (i + 1 < args.length) raw.push(v.length/2); raw.push(...v); }
    else raw.push(v);
  });
  const result = f[member](...args);
  const flat = typeof result === 'number' ? [result] : result instanceof Float64Array ? [...result]
    : 're' in result ? [result.re, result.im] : 'values' in result ? [...result.values, ...result.vectors]
    : [result[Object.keys(result).find(k => k !== 'out')], ...result.out];
  assert.deepEqual(flat, [...f.call(member.replace(/[A-Z]/g, c => '_' + c.toLowerCase()), raw)], member);
}
const resultPtr = m.exports.rm_lindblad_wasm_result_ptr();
const resultLen = m.exports.rm_lindblad_wasm_result_len();
const before = [...new Float64Array(m.exports.memory.buffer, resultPtr, resultLen)];
assert.throws(() => m.f64.call('toString', []), e => e instanceof LindbladError && e.status === 100);
assert.deepEqual([...new Float64Array(m.exports.memory.buffer, resultPtr, resultLen)], before);
assert.throws(() => m.f64.destroy(2, 3), e => e instanceof LindbladError && e.status === 100);
assert.throws(() => m.f64.call('destroy', []), e => e instanceof LindbladError && e.status === 100);
assert.throws(() => m.f64.traceOf(2, [1]), e => e instanceof LindbladError && e.status === 100);
const memorySize = m.exports.memory.buffer.byteLength;
assert.throws(() => m.f64.call('destroy', new Float64Array(1048576)), e => e instanceof LindbladError && e.status === 100);
assert.ok(m.exports.memory.buffer.byteLength > memorySize);
assert.deepEqual([...m.f64.destroy(2)], [...saved]);
assert.throws(() => m.f64.steadyState({ ...model, jumps: [], rates: [] }), e => e instanceof LindbladError && e.status === 2);
console.log('all 41 members in both precisions: OK');
console.log('trace', m.f64.traceOf(2, m.f64.thermalState(2, 0)));
console.log('wrapper values, errors, declarations, source forms and memory growth: OK');
// JS
```

## Example

[example.mjs](../wasm/js/example.mjs) calls oscillator, observation, jump,
exponential and qubit members, then reports an invalid dimension. Every printed
number comes from the module, including the f32 result promoted to f64.
Run it from the repository root after the build above:

```sh
node wasm/js/example.mjs target/wasm32-unknown-unknown/release/ricemath_lindblad_wasm.wasm
```

Given Node and the target, the example step in `tools/gate.sh` compares its output
with the block below. Given one changed number in the block, that step fails.
Without Node or the target, it reports `SKIPPED` under the same conditions as the
fixture replay step.

<!-- expected output of wasm/js/example.mjs -->
```text
destroy_f32: 1.4142135381698608
purity: 0.625
normalize: norm = 5, ket = (0.6, 0.8)
expm: 0.36787944117144233
relaxation: excited = 0.09196986029286058
error: status = 257, code = invalid_input, input = d, reason = is outside its range
```
