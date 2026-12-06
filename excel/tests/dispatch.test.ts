import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { LindbladError, load, STATUS } from "../../wasm/js/lindblad.js";
import type { Model } from "../../wasm/js/lindblad.js";
import { call, engine, setEngine, setErrorFactory } from "../src/engine.ts";
import {
  complex_expm,
  effective_hamiltonian,
  lindblad_rhs,
  liouvillian,
} from "../src/functions.ts";

await test("engine requires initialization", (): void => {
  assert.throws((): unknown => engine(), /engine.*initialized/);
});
const path = process.env.RICEMATH_LINDBLAD_WASM;
assert.ok(path, "RICEMATH_LINDBLAD_WASM must name the built module");
const module = await load(readFileSync(path));
setEngine(module);
const model: Model = {
  d: 2,
  h: [1, 0, 0, 0, 0, 0, -1, 0],
  jumps: [0, 0, 1, 0, 0, 0, 0, 0],
  rates: [0.5],
};
const rho = [
  [0, 0, 0, 0],
  [0, 0, 1, 0],
];
function bits(values: number[]): BigUint64Array {
  return new BigUint64Array(Float64Array.from(values).buffer);
}
await test("four custom functions preserve wrapper f64 bits", (): void => {
  for (const [actual, expected] of [
    [complex_expm(2, rho, -0.25), module.f64.complexExpm(2, rho.flat(), -0.25)],
    [lindblad_rhs(model, rho), module.f64.lindbladRhs(model, rho.flat())],
    [liouvillian(model), module.f64.liouvillian(model)],
    [effective_hamiltonian(model), module.f64.effectiveHamiltonian(model)],
  ] as const) {
    assert.deepEqual(bits(actual.flat()), bits(Array.from(expected)));
    assert.ok(actual.every((row: number[]): boolean => row.length === 1));
  }
});
await test("invalid inputs map to NUM and name the input", (): void => {
  for (const n of [0, 257, 1.5, NaN, Infinity]) {
    assert.throws((): unknown => complex_expm(n, rho, 1), /#NUM!.*n/);
  }
  assert.throws((): unknown => lindblad_rhs(model, [[NaN, 0, 0, 0, 0, 0, 0, 0]]), /#NUM!.*rho/);
});
await test("numerical errors, other binding errors, and foreign exceptions", (): void => {
  assert.throws((): unknown => complex_expm(1, [[1e308, 0]], 1e308), /#NUM!/);
  const detail = {
    code: 0,
    set: 0,
    expected: 0n,
    found: 0n,
    index: 0n,
    expected_value: 0,
    found_value: 0,
    field: "a",
    reason: "failure",
  };
  assert.throws(
    (): unknown =>
      call((): never => {
        throw new LindbladError(STATUS.BAD_CALL, "bad_call", detail);
      }),
    /#VALUE!.*a/,
  );
  const foreign = new Error("foreign");
  assert.throws(
    (): unknown =>
      call((): never => {
        throw foreign;
      }),
    (error: unknown): boolean => error === foreign,
  );
  setErrorFactory((code: string, message: string): Error => new Error(`Excel ${code}: ${message}`));
  assert.throws((): unknown => complex_expm(0, [], 0), /Excel #NUM!.*n/);
});
