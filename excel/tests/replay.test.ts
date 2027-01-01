import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load } from "../../wasm/js/lindblad.js";
import type { Model } from "../../wasm/js/lindblad.js";
import { engine, setEngine } from "../src/engine.ts";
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
  spin_raise: (a) => f.spin_raise(a.n()),
  spin_lower: (a) => f.spin_lower(a.n()),
  spin_x: (a) => f.spin_x(a.n()),
  spin_y: (a) => f.spin_y(a.n()),
  propagator: (a) => f.propagator(a.model(), a.n()),
  evolve_exact: (a) => f.evolve_exact(a.model(), a.range(), a.n()),
  two_time_correlation: (a) =>
    f.two_time_correlation(a.model(), a.range(), a.range(), a.range(), a.n()),
  correlation_series: (a) =>
    f.correlation_series(a.model(), a.range(), a.range(), a.range(), a.n(), a.n()),
  evolve_rk4: (a) => f.evolve_rk4(a.model(), a.range(), a.n(), a.n()),
  evolve_rk4_driven: (a) =>
    f.evolve_rk4_driven(a.model(), a.range(), a.n(), a.range(), a.n(), a.n()),
  steady_state: (a) => f.steady_state(a.model()),
  no_jump_evolve: (a) => f.no_jump_evolve(a.model(), a.range(), a.n()),
  jump_trajectory: (a) => f.jump_trajectory(a.model(), a.range(), a.n(), a.rest()),
  qubit_relaxation: (a) => f.qubit_relaxation(a.n(), a.n(), a.n(), a.range(), a.n()),
  driven_qubit_steady_state: (a) => f.driven_qubit_steady_state(a.n(), a.n(), a.n(), a.n()),
  qubit_thermal_relaxation: (a) =>
    f.qubit_thermal_relaxation(a.n(), a.n(), a.n(), a.n(), a.range(), a.n()),
  bloch_vector: (a) => f.bloch_vector(a.rest()),
  bloch_state: (a) => f.bloch_state(a.n(), a.n(), a.n()),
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
          "two_time_correlation",
          "no_jump_evolve",
          "jump_trajectory",
        ].includes(name);
        assert.ok(struct ? value.length === 1 : value.every((r): boolean => r.length === 1), id);
      }
      assert.equal(bits(typeof value === "number" ? [value] : value.flat()), expected, id);
    }
    replayed++;
  }
  assert.equal(seen.size, [...files.values()].flat().length);
  assert.equal(files.size, 14);
  assert.equal(Object.keys(bound).length, Object.keys(f).length);
  assert.equal(unbound, 0, "every f64 row needs a bound custom function");
  assert.deepEqual(decode("-"), []);
  assert.ok(replayed > 0);
  console.log(
    `Excel replay: ${String(replayed)} f64 rows with equal bits/errors; ${String(unbound)} unbound rows`,
  );
});
await test("Given the wrapper f64 members, when custom functions are listed, then each member has one", (): void => {
  const table: Record<string, unknown> = { ...f };
  for (const member of Object.keys(engine().f64)) {
    if (member === "call") continue;
    // Excel cells cannot carry bigint ratios; precision forms use its existing number functions.
    if (/(F32|Ratio|I64)$/.test(member)) {
      const plain = member.replace(/(F32|Ratio|I64)$/, "");
      const name = plain.replace(/[A-Z]/g, (c): string => `_${c.toLowerCase()}`);
      assert.equal(typeof table[name], "function", `no plain custom function for ${member}`);
      assert.ok(name in bound, `plain custom function ${name} is not replayed`);
      continue;
    }
    const name = member.replace(/[A-Z]/g, (c): string => `_${c.toLowerCase()}`);
    assert.equal(typeof table[name], "function", `no custom function for member ${member}`);
    assert.ok(name in bound, `custom function ${name} is not replayed`);
  }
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
