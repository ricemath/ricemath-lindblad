// Given table forms, require generated names and checked number conversions.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { load } from '../js/lindblad.js';

const bytes = readFileSync(process.env.RICEMATH_LINDBLAD_WASM ?? 'target/wasm/ricemath_lindblad_wasm.wasm');
const m = await load(bytes);
test('rounded ratio rejects an integer above double precision', () => {
  assert.equal(typeof m.f64.thermalStateRatio, 'function');
  assert.throws(() => m.f64.thermalStateRatio(2, 9007199254740993n));
});
