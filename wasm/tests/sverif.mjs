// SVERIF D5.5, D5.6 and D5.12: wasm contract checks on fresh inputs in both precisions.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { load, LindbladError, STATUS } from '../js/lindblad.js';

const m = await load(readFileSync(process.argv[2] ?? 'target/wasm/ricemath_lindblad_wasm.wasm'));
assert.equal(m.functionNames.length, 41, 'function inventory');
assert.equal(new Set(m.functionNames).size, 41, 'function names are unique');
assert.ok(m.version.length > 0);
assert.deepEqual(Object.keys(STATUS), ['OK', 'INVALID_INPUT', 'NO_VALUE', 'NULL_POINTER', 'PANIC', 'UNKNOWN_ERROR', 'BAD_CALL']);
for (const precision of [m.f64, m.f32]) {
  assert.equal(typeof precision.call, 'function');
  for (const name of ['thermalState', 'traceOf', 'purityOf', 'complexExpm', 'destroy']) {
    assert.equal(typeof precision[name], 'function', name);
  }
}

// Fresh shared input: the f32 and f64 shapes agree and values agree to single precision.
const rho64 = m.f64.thermalState(3, 0.7);
const rho32 = m.f32.thermalState(3, 0.7);
assert.equal(rho64.length, 18);
assert.equal(rho32.length, 18);
for (let i = 0; i < 18; i += 1) assert.ok(Math.abs(rho64[i] - rho32[i]) < 1e-6, `element ${i}`);
const tr = m.f64.traceOf(3, rho64);
assert.ok(Math.abs(tr.re - 1) < 1e-14 && Math.abs(tr.im) < 1e-14);
const tr32 = m.f32.traceOf(3, rho32);
assert.ok(Math.abs(tr32.re - 1) < 1e-6);
const purity = m.f64.purityOf(3, rho64);
assert.ok(purity > 1 / 3 && purity < 1);
assert.ok(Math.abs(purity - m.f32.purityOf(3, rho32)) < 1e-6);
for (const i of [0, 1, 2]) assert.ok(rho64[i * 8] > 0 && rho64[i * 8 + 1] === 0, 'diagonal sign');

// Error status, name and detail lifecycle.
assert.throws(() => m.f64.thermalState(0, 0.7), error => {
  assert.ok(error instanceof LindbladError);
  assert.equal(error.status & 255, STATUS.INVALID_INPUT);
  assert.equal(error.code, 'invalid_input');
  assert.equal(error.detail.field, 'd');
  assert.ok(error.reason.length > 0);
  assert.equal(error.detail.code, 257);
  return true;
});
assert.throws(() => m.f64.call('no_such_function', []), error => error instanceof LindbladError && error.status === STATUS.BAD_CALL);
assert.throws(() => m.f64.traceOf(3, rho64.slice(0, 16)), error => error instanceof LindbladError && (error.status & 255) === STATUS.INVALID_INPUT);
// A success after an error returns a clean result.
assert.equal(m.f64.traceOf(3, rho64).re, tr.re);
console.log('sverif wasm contract checks passed');
