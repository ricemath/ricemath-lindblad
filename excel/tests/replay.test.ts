import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load } from "../../wasm/js/lindblad.js";
import type { Model } from "../../wasm/js/lindblad.js";
import { setEngine } from "../src/engine.ts";
import * as f from "../src/functions.ts";
import { bits, decode, fixtures, results } from "./lib/fixtures.ts";

class Args {
  private values: number[];
  constructor(values: number[]) {
    this.values = values;
  }
  n(): number {
    const n = this.values.shift();
    assert.ok(n !== undefined);
    return n;
  }
  range(): number[][] {
    return [this.values.splice(0, 2 * this.n())];
  }
  rest(): number[][] {
    return this.values.splice(0).map((x) => [x]);
  }
  model(): Model {
    const d = this.n(),
      h = this.range().flat(),
      jumps = this.range().flat();
    return { d, h, jumps, rates: this.values.splice(0, this.n()) };
  }
}
const bound: Record<string, (a: Args) => number | number[][]> = {
  complex_expm: (a) => f.complex_expm(a.n(), a.range(), a.n()),
  lindblad_rhs: (a) => f.lindblad_rhs(a.model(), a.rest()),
  liouvillian: (a) => f.liouvillian(a.model()),
  effective_hamiltonian: (a) => f.effective_hamiltonian(a.model()),
  evolve_adaptive: (a) => f.evolve_adaptive(a.model(), a.range(), a.n(), a.n()),
  normalize_ket: (a) => f.normalize_ket(a.n(), a.rest()),
  jump_probabilities: (a) => f.jump_probabilities(a.model(), a.rest()),
  apply_jump: (a) => f.apply_jump(a.model(), a.n(), a.rest()),
  expectation: (a) => f.expectation(a.n(), a.range(), a.rest()),
  trace_of: (a) => f.trace_of(a.n(), a.rest()),
  hermiticity_defect: (a) => f.hermiticity_defect(a.n(), a.rest()),
  purity_of: (a) => f.purity_of(a.n(), a.rest()),
  hermitian_eigenvalues: (a) => f.hermitian_eigenvalues(a.n(), a.rest()),
  von_neumann_entropy: (a) => f.von_neumann_entropy(a.n(), a.rest()),
  trace_distance: (a) => f.trace_distance(a.n(), a.range(), a.rest()),
  hermitian_eigensystem: (a) => f.hermitian_eigensystem(a.n(), a.rest()),
  state_fidelity: (a) => f.state_fidelity(a.n(), a.range(), a.rest()),
  destroy: (a) => f.destroy(a.n()),
  create: (a) => f.create(a.n()),
  number_operator: (a) => f.number_operator(a.n()),
  thermal_state: (a) => f.thermal_state(a.n(), a.n()),
  coherent_ket: (a) => f.coherent_ket(a.n(), { re: a.n(), im: a.n() }),
  spin_z: (a) => f.spin_z(a.n()),
};
const rows = results();
const wasm = process.env.RICEMATH_LINDBLAD_WASM;
assert.ok(wasm, "RICEMATH_LINDBLAD_WASM must name the built module");
setEngine(await load(readFileSync(wasm)));
await test("Given native results, when bound Excel functions run, then bits and mapped errors agree", (): void => {
  const seen = new Set<string>(),
    files = new Map<string, Record<string, string>[]>();
  let replayed = 0,
    unbound = 0;
  for (const row of rows) {
    const [, precision, , id = "", args = "", expected = "", status = "", field = ""] = row;
    assert.ok(!seen.has(id), `duplicate ${id}`);
    seen.add(id);
    const [file = "", index = "", name = ""] = id.split(":");
    const table = files.get(file) ?? fixtures(file);
    files.set(file, table);
    assert.equal(table[Number(index) - 1]?.function, name, id);
    if (precision !== "f64") continue;
    const invoke = bound[name];
    if (!invoke) {
      unbound++;
      continue;
    }
    if (Number(status)) {
      const code = [1, 2].includes(Number(status) & 255) ? "#NUM!" : "#VALUE!";
      assert.throws(
        (): unknown => invoke(new Args(decode(args))),
        (error: unknown): boolean =>
          error instanceof Error &&
          error.message.startsWith(code) &&
          (field === "-" || error.message.includes(`${field}:`)),
        id,
      );
    } else {
      const value = invoke(new Args(decode(args)));
      if (Array.isArray(value)) {
        const struct = [
          "evolve_adaptive",
          "normalize_ket",
          "jump_probabilities",
          "expectation",
          "trace_of",
          "hermitian_eigensystem",
        ].includes(name);
        assert.ok(struct ? value.length === 1 : value.every((r): boolean => r.length === 1), id);
      }
      assert.equal(bits(typeof value === "number" ? [value] : value.flat()), expected, id);
    }
    replayed++;
  }
  assert.equal(
    seen.size,
    [...files.values()].reduce((n, table): number => n + table.length, 0),
  );
  assert.equal(files.size, 14);
  assert.equal(Object.keys(bound).length, Object.keys(f).length);
  assert.deepEqual(decode("-"), []);
  assert.ok(replayed > 0);
  console.log(
    `Excel replay: ${String(replayed)} f64 rows with equal bits/errors; ${String(unbound)} unbound rows`,
  );
});

await test("Given invalid integer arguments, when functions run, then Excel receives NUM", (): void => {
  for (const value of [NaN, Infinity, -Infinity, 1.5, 0, 17]) {
    assert.throws((): unknown => f.destroy(value), /#NUM!.*d/);
  }
  for (const which of [NaN, Infinity, -1, -Number.MIN_VALUE, Number.MIN_VALUE, -0.5, 0.5, 1]) {
    assert.throws(
      (): unknown => f.apply_jump({ d: 1, h: [0, 0], jumps: [1, 0], rates: [1] }, which, [[1, 0]]),
      /#NUM!.*which/,
    );
  }
});
