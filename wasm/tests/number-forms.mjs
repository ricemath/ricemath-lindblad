// Given table forms, require every supported name, example and checked conversion.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { load, LindbladError } from '../js/lindblad.js';

const bytes = readFileSync(process.env.RICEMATH_LINDBLAD_WASM ?? 'target/wasm/ricemath_lindblad_wasm.wasm');
const m = await load(bytes);
const root = new URL('../../', import.meta.url);
const source = readFileSync(new URL('wasm/js/lindblad.js', root), 'utf8');
const page = readFileSync(new URL('wasm/js/README.md', root), 'utf8');
const lines = readFileSync(new URL('docs/number-forms.tsv', root), 'utf8').trimEnd().split('\n');
const columns = lines.shift().split('\t');
const rows = lines.map(line => Object.fromEntries(line.split('\t').map((v, i) => [columns[i], v])));
const members = [...source.matchAll(/\['(\w+)', '(\w+)', \[([^\]]*)\], '(\w+)'\]/g)]
  .map(([, member, name, args]) => ({ member, name, args: [...args.matchAll(/'(\w+)'/g)].map(x => x[1]) }));
const counts = new Set(['n', 'd', 'which', 'steps', 'samples']);
const scalarNames = new Set(['t', 'tol', 'tau', 'dtau', 'omega', 'nbar', 'gamma1', 'gamma_phi', 'omega_rabi', 'detuning', 'x', 'y', 'z']);
const model = { d: 2, h: [0, 0, 0, 0, 0, 0, 0, 0], jumps: [], rates: [] };
const rho = [1, 0, 0, 0, 0, 0, 0, 0];
const fallback = { model, n: 2, d: 2, a: rho, b: rho, op: rho, rho, rho0: rho,
  sigma: rho, psi: [1, 0, 0, 0], psi0: [1, 0, 0, 0], h1: model.h,
  uniforms: [0.5], alpha: { re: 0.5, im: 0 }, which: 0, steps: 4, samples: 4,
  t: 0.5, tol: 0.0001, tau: 0.5, dtau: 0.5, omega: 0.5, nbar: 0.5,
  gamma1: 1, gamma_phi: 0.5, omega_rabi: 0.5, detuning: 0.5, x: 0.5, y: 0, z: -0.5 };

// Split the table's Rust example syntax without splitting nested arguments or arrays.
function split(text) {
  let depth = 0, start = 0;
  const parts = [];
  for (let i = 0; i < text.length; i++) {
    if ('([{'.includes(text[i])) depth++;
    if (')]}'.includes(text[i])) depth--;
    if (text[i] === ',' && depth === 0) { parts.push(text.slice(start, i).trim()); start = i + 1; }
  }
  if (text.slice(start).trim()) parts.push(text.slice(start).trim());
  return parts;
}
function expression(text) {
  text = text.replace(/^&(?:mut )?/, '').replaceAll('::<f64>', '');
  if (text.startsWith('Model::new(')) {
    const [d, h, jumps, rates] = split(text.slice(11, -10)).map(expression);
    return { d, h, jumps, rates };
  }
  if (text.startsWith('[')) {
    const repeated = text.slice(1, -1).split(';');
    if (repeated.length === 2) return Array.from({ length: Number(repeated[1]) }, () => expression(repeated[0])).flat();
    return split(text.slice(1, -1)).map(expression).flat();
  }
  if (text === 'Complex::zero()') return [0, 0];
  if (text === 'Complex::one()') return [1, 0];
  if (text.startsWith('Complex::real(')) return [Number(text.slice(14, -1)), 0];
  assert.ok(Number.isFinite(Number(text)), `unsupported example expression ${text}`);
  return Number(text);
}
function example(row, entry) {
  if (!row.example) return entry.args.map(n => fallback[n]);
  const values = split(row.example).slice(0, entry.args.length).map(expression);
  if (entry.name === 'correlation_series') values[values.length - 1] = values.at(-1).length / 2;
  return values;
}
function exact(value) {
  // Table examples are terminating decimal numbers: recover their stated rational values.
  const text = String(value), places = text.includes('.') ? text.length - text.indexOf('.') - 1 : 0;
  return { num: BigInt(text.replace('.', '')), den: 10n ** BigInt(places) };
}
function round(value) {
  if (typeof value === 'number') return Math.fround(value);
  if (Array.isArray(value)) return value.map(round);
  return Object.fromEntries(Object.entries(value).map(([k, v]) => [k, k === 'd' ? v : round(v)]));
}

function outcome(call) {
  try { return call(); }
  catch (error) {
    assert.ok(error instanceof LindbladError);
    return { status: error.status, input: error.input, reason: error.reason };
  }
}

// Reuse each table example in both precision objects; require absent operations to have a page reason.
for (const row of rows) {
  const entry = members.find(x => x.name === row.function);
  if (!entry) {
    test(`${row.function}: documented ABI exclusion`, () => assert.ok(page.includes('`' + row.function + '`')));
    continue;
  }
  const values = example(row, entry);
  if (entry.name === 'steady_state') values[0] = {
    ...model, jumps: [0, 0, 1, 0, 0, 0, 0, 0], rates: [1],
  };
  if (entry.name === 'apply_jump') values[2] = [0, 0, 1, 0];
  if (entry.name === 'apply_jump') values[0] = {
    ...model, jumps: [0, 0, 1, 0, 0, 0, 0, 0], rates: [1],
  };
  for (const [type, functions] of Object.entries({ f64: m.f64, f32: m.f32 })) {
    for (const [column, suffix] of [['f32', 'F32'], ['ratio', 'Ratio'], ['integer', 'I64']]) {
      const name = entry.member + suffix;
      test(`${type}.${name}: table coverage and example`, () => {
        if (row[column] === '-') {
          assert.equal(name in functions, false, `${name}: table forbids this form`);
          return;
        }
        assert.equal(typeof functions[name], 'function', `missing ${name}`);
        if (suffix === 'F32') {
          const rounded = values.map((v, i) => counts.has(entry.args[i]) ? v : round(v));
          assert.deepEqual(functions[name](...values), m.f32[entry.member](...rounded));
        } else {
          // I64 has integral inputs; Ratio also proves mixed integer/ratio arguments when possible.
          const plain = suffix === 'I64' ? values.map((v, i) => scalarNames.has(entry.args[i]) ? Math.trunc(v) : v) : values;
          const args = plain.map((v, i) => scalarNames.has(entry.args[i])
            ? (Number.isInteger(v) ? BigInt(v) : exact(v)) : v);
          // An integral adaptive tolerance is outside the plain API's valid interval;
          // its I64 form must preserve that observable validation error.
          assert.deepEqual(outcome(() => functions[name](...args)), outcome(() => functions[entry.member](...plain)));
        }
      });
    }
  }
}

test('all rounded ratio forms reject invalid integers and zero denominators', () => {
  for (const entry of members) {
    const row = rows.find(r => r.function === entry.name);
    if (row.ratio === '-') continue;
    const values = example(row, entry);
    const args = values.map((v, i) => scalarNames.has(entry.args[i]) ? exact(v) : v);
    const index = entry.args.findIndex(n => scalarNames.has(n));
    for (const functions of [m.f64, m.f32]) {
      for (const invalid of [9007199254740993n, 1n << 63n, -(1n << 63n) - 1n,
        { num: 1n, den: 0n }, { num: 9007199254740993n, den: 1n },
        { num: 1n << 63n, den: 1n }, { num: 1n, den: -(1n << 63n) - 1n },
        { num: 1, den: 2n }, 1, null]) {
        const bad = [...args]; bad[index] = invalid;
        assert.throws(() => functions[entry.member + 'Ratio'](...bad), LindbladError, entry.member);
      }
      const ints = values.map((v, i) => scalarNames.has(entry.args[i]) ? BigInt(Math.trunc(v)) : v);
      ints[index] = 9007199254740993n;
      assert.throws(() => functions[entry.member + 'I64'](...ints), LindbladError);
    }
  }
});

test('F32 rounds scalar, complex, buffer and model inputs and rejects overflow', () => {
  assert.deepEqual(m.f64.blochStateF32(0.1, 0.2, -0.3), m.f32.blochState(Math.fround(0.1), Math.fround(0.2), Math.fround(-0.3)));
  assert.deepEqual(m.f64.coherentKetF32(2, { re: 0.1, im: 0.2 }), m.f32.coherentKet(2, { re: Math.fround(0.1), im: Math.fround(0.2) }));
  for (const value of [3.5e38, -3.5e38]) {
    assert.throws(() => m.f64.thermalStateF32(2, value), LindbladError);
    assert.throws(() => m.f64.traceOfF32(1, [value, 0]), LindbladError);
    assert.throws(() => m.f64.liouvillianF32({ ...model, rates: [value] }), LindbladError);
  }
  assert.equal(typeof m.f64.purityOfF32(2, rho), 'number');
  assert.equal(Math.fround(m.f64.purityOfF32(2, rho)), m.f64.purityOfF32(2, rho));
});

test('ratio rounds once, accepts signed limits, and preserves representable wide integers', () => {
  // This ratio exposes double rounding if its parts first become JavaScript numbers.
  const n = (1n << 62n) + 513n, d = (1n << 62n) + 1n;
  const nearest = 1;
  assert.deepEqual(m.f64.thermalStateRatio(2, { num: n, den: d }), m.f64.thermalState(2, nearest));
  assert.deepEqual(m.f64.thermalStateRatio(2, { num: -n, den: -d }), m.f64.thermalState(2, nearest));
  for (const [num, expected] of [[(1n << 53n) + 1n, 1], [(1n << 53n) + 3n, 1 + 2 ** -51]]) {
    assert.deepEqual(m.f64.thermalStateRatio(2, { num, den: 1n << 53n }), m.f64.thermalState(2, expected));
  }
  assert.deepEqual(m.f64.thermalStateRatio(2, { num: -1n, den: -(1n << 63n) }), m.f64.thermalState(2, 2 ** -63));
  assert.deepEqual(m.f64.thermalStateRatio(2, 1n << 60n), m.f64.thermalState(2, 2 ** 60));
  assert.deepEqual(m.f64.thermalStateRatio(2, { num: -(1n << 63n), den: -(1n << 63n) }), m.f64.thermalState(2, 1));
  assert.deepEqual(m.f64.thermalStateRatio(2, { num: 0n, den: (1n << 63n) - 1n }), m.f64.thermalState(2, 0));
});

test('number-type page examples show their actual outputs', () => {
  const section = page.split('## Number types\n')[1].split('## Accuracy')[0];
  const examples = [...section.matchAll(/console\.log\((.*)\); \/\/ -> (.*)/g)];
  assert.equal(examples.length, 3);
  for (const [, expression, expected] of examples) {
    assert.equal(String(Function('m', 'return ' + expression)(m)), expected);
  }
});
