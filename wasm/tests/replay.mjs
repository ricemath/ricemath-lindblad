// Given the native R stream, require identical status, detail field and every result bit.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { load, LindbladError } from '../js/lindblad.js';
const module = await WebAssembly.compile(readFileSync(process.argv[3] ?? 'target/wasm/ricemath_lindblad_wasm.wasm'));
assert.deepEqual(WebAssembly.Module.imports(module), [], 'module must have no imports');
const m = await load(module);
const view = new DataView(new ArrayBuffer(8));
const decode = text => text === '-' ? [] : text.split(';').map(hex => {
  assert.match(hex, /^[0-9a-f]{16}$/);
  view.setBigUint64(0, BigInt(`0x${hex}`), true);
  return view.getFloat64(0, true);
});
const bits = values => values.length ? Array.from(values, value => {
  view.setFloat64(0, value, true);
  return view.getBigUint64(0, true).toString(16).padStart(16, '0');
}).join(';') : '-';
// These 18 ids in each precision test caller-sized buffer errors only on native Rust.
// All 36 rows are also replayed with the ABI's internally sized buffers.
const nativeOnly = [
  'correlation:27:correlation_series:out', 'correlation:28:two_time_correlation:work',
  'driven:15:evolve_rk4_driven:out', 'driven:16:evolve_rk4_driven:work',
  'entropy:31:hermitian_eigenvalues:error', 'entropy:32:hermitian_eigenvalues:error',
  'entropy:34:von_neumann_entropy:error', 'entropy:36:trace_distance:error',
  'fidelity:21:hermitian_eigensystem:error', 'fidelity:22:hermitian_eigensystem:error',
  'fidelity:23:hermitian_eigensystem:error', 'fidelity:26:state_fidelity:error',
  'qubit_thermal:27:qubit_thermal_relaxation:26',
  'spin:8:spin_z:out', 'spin:16:spin_raise:out', 'spin:24:spin_lower:out',
  'spin:32:spin_x:out', 'spin:40:spin_y:out',
].flatMap(id => [id, id.replace(':', '_f32:')]);
assert.equal(nativeOnly.length, 36);
const text = readFileSync(process.argv[2] ?? 'target/wasm/fixture_results.tsv', 'utf8').trimEnd().split('\n');
const end = text.pop();
assert.match(end, /^END \d+$/);
assert.equal(text.length, Number(end.slice(4)), 'END count');
const seen = new Set(), functions = { f32: new Set(), f64: new Set() };
let differences = 0;
for (const line of text) {
  const columns = line.split('\t');
  assert.equal(columns.length, 8);
  const [tag, type, number, id, args, expected, status, field] = columns;
  assert.equal(tag, 'R');
  assert.ok(type === 'f32' || type === 'f64');
  assert.ok(/^\d+$/.test(number) && Number(number) < m.functionNames.length);
  assert.ok(!seen.has(id), `duplicate ${id}`);
  seen.add(id); functions[type].add(Number(number));
  let out = [], gotStatus = 0, gotField = '-';
  try { out = m[type].call(m.functionNames[Number(number)], decode(args)); }
  catch (error) {
    if (!(error instanceof LindbladError)) throw error;
    gotStatus = error.status; gotField = error.detail.field || '-';
  }
  if (bits(out) !== expected || gotStatus !== Number(status) || gotField !== field) {
    if (differences++ < 20) console.error(`${id}: status ${gotStatus}/${status}, field ${gotField}/${field}, bits ${bits(out)}/${expected}`);
  }
}
for (const id of nativeOnly) assert.ok(seen.has(id), `missing native-only row ${id}`);
for (const type of ['f64', 'f32']) {
  assert.equal(functions[type].size, m.functionNames.length, `${type}: missing function`);
  const f = m[type];
  const rho = f.thermalState(2, 0.5);
  assert.equal(bits(rho), bits(f.call('thermal_state', [2, 0.5])));
  const trace = f.traceOf(2, rho);
  assert.equal(bits([trace.re, trace.im]), bits(f.call('trace_of', [2, ...rho])));
  const ket = f.normalizeKet(2, [1, 0, 0, 1]);
  assert.equal(bits([ket.norm, ...ket.out]), bits(f.call('normalize_ket', [2, 1, 0, 0, 1])));
}
assert.equal(differences, 0, `${differences} fixture differences`);
console.log(`wasm replay: ${text.length} fixture rows with equal bits`);
