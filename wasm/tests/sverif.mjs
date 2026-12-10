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
// D5.5, D5.6, D5.11, D5.12: all 41 members and error details against the core results of tests/sverif.rs.
// Layout letters: i integer, r real, z complex, c counted complex, v rest complex, u rest real, m model.
const LAYOUT = { complex_expm: 'icr', lindblad_rhs: 'mv', liouvillian: 'm', effective_hamiltonian: 'm',
  evolve_adaptive: 'mcrr', normalize_ket: 'iv', jump_probabilities: 'mv', apply_jump: 'miv', expectation: 'icv',
  trace_of: 'iv', hermiticity_defect: 'iv', purity_of: 'iv', hermitian_eigenvalues: 'iv',
  von_neumann_entropy: 'iv', trace_distance: 'icv', hermitian_eigensystem: 'iv', state_fidelity: 'icv',
  destroy: 'i', create: 'i', number_operator: 'i', thermal_state: 'ir', coherent_ket: 'iz', spin_z: 'i',
  spin_raise: 'i', spin_lower: 'i', spin_x: 'i', spin_y: 'i', propagator: 'mr', evolve_exact: 'mcr',
  two_time_correlation: 'mcccr', correlation_series: 'mcccri', evolve_rk4: 'mcri', evolve_rk4_driven: 'mcrcri',
  steady_state: 'm', no_jump_evolve: 'mcr', jump_trajectory: 'mcru', qubit_relaxation: 'rrrcr',
  driven_qubit_steady_state: 'rrrr', qubit_thermal_relaxation: 'rrrrcr', bloch_vector: 'v', bloch_state: 'rrr' };
assert.deepEqual([...m.functionNames].sort(), Object.keys(LAYOUT).sort());

const decode = text => text === '-' ? [] : text.split(';').map(word => Buffer.from(word, 'hex').readDoubleBE(0));
function memberArgs(layout, data) {
  let at = 0;
  const take = count => data.slice(at, at += count);
  const one = kind => {
    if (kind === 'i' || kind === 'r') return take(1)[0];
    if (kind === 'z') { const [re, im] = take(2); return { re, im }; }
    if (kind === 'c') return take(2 * take(1)[0]);
    if (kind === 'm') {
      const d = take(1)[0], h = one('c'), jumps = one('c'), rates = take(take(1)[0]);
      return { d, h, jumps, rates };
    }
    return take(data.length - at);
  };
  return [...layout].map(one);
}
const flatten = result => {
  if (typeof result === 'number') return [result];
  if (ArrayBuffer.isView(result)) return [...result];
  if ('re' in result) return [result.re, result.im];
  if ('values' in result) return [...result.values, ...result.vectors];
  const [head] = Object.keys(result).filter(key => key !== 'out');
  return [result[head], ...result.out];
};
const rows = readFileSync('target/sverif/core.tsv', 'utf8').trimEnd().split('\n').map(line => line.split('\t'));
const witnessed = new Set();
for (const [precision, name, args, kind, field, reason, values] of rows) {
  const member = name.replace(/_(\w)/g, (_, c) => c.toUpperCase());
  const input = decode(args);
  const calls = [() => m[precision].call(name, input), () => m[precision][member](...memberArgs(LAYOUT[name], input))];
  for (const run of calls) {
    if (kind === '0') {
      assert.deepEqual(flatten(run()), decode(values), `${precision} ${name}`);
    } else {
      assert.throws(run, error => {
        assert.ok(error instanceof LindbladError, name);
        assert.equal(error.status & 255, Number(kind), name);
        assert.equal(error.code, kind === '1' ? 'invalid_input' : 'no_value', name);
        assert.equal(error.input, field === '-' ? '' : field, name);
        assert.equal(error.reason, reason, name);
        assert.equal(error.detail.code, error.status, name);
        assert.equal(error.detail.field, error.input, name);
        return true;
      }, `${precision} ${name}`);
    }
  }
  witnessed.add(`${precision} ${name} ${kind === '0' ? 'value' : 'error'}`);
}
assert.equal(witnessed.size, 164, 'a value and an error witness for 41 functions in 2 precisions');
assert.deepEqual(Object.values(STATUS), [0, 1, 2, 3, 4, 5, 100]);
console.log('sverif wasm contract checks passed');
