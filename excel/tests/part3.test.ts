import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load } from "../../wasm/js/lindblad.js";
import type { Model } from "../../wasm/js/lindblad.js";
import { engine, setEngine } from "../src/engine.ts";
import * as f from "../src/functions.ts";
import { bits } from "./lib/fixtures.ts";

const wasm = process.env.RICEMATH_LINDBLAD_WASM;
assert.ok(wasm, "RICEMATH_LINDBLAD_WASM must name the built module");
setEngine(await load(readFileSync(wasm)));

const lower = [0, 0, 1, 0, 0, 0, 0, 0];
const modelA: Model = { d: 2, h: [-0.5, 0, 0, 0, 0, 0, 0.5, 0], jumps: lower, rates: [0.25] };
const modelB: Model = { d: 2, h: [0, 0, 0.25, 0, 0.25, 0, 0, 0], jumps: lower, rates: [0.5] };
const rhoA = [0.75, 0, 0.125, 0.0625, 0.125, -0.0625, 0.25, 0];
const rhoB = [0.5, 0, 0, 0, 0, 0, 0.5, 0];
const ket = [0.6, 0, 0, 0.8];
const col = (v: ArrayLike<number>): number[][] => Array.from(v, (x) => [x]);
const rows = (v: number[][]): number[][] => v.map((r) => r.map((x) => x));
const rng = (v: number[]): number[][] => col(v);
function same(actual: number[][], expected: ArrayLike<number>): void {
  assert.equal(bits(actual.flat()), bits(Array.from(expected)));
}
function fails(fn: () => unknown, code: string): void {
  assert.throws(
    fn,
    (e: unknown): boolean => e instanceof Error && e.message.startsWith(code),
    code,
  );
}

await test("Given valid inputs, when operator functions run, then bits equal the wrapper", (): void => {
  const w = engine().f64;
  for (const d of [2, 5]) {
    same(f.spin_raise(d), w.spinRaise(d));
    same(f.spin_lower(d), w.spinLower(d));
    same(f.spin_x(d), w.spinX(d));
    same(f.spin_y(d), w.spinY(d));
  }
  fails(() => f.spin_x(0), "#NUM!");
});
await test("Given valid inputs, when propagate functions run, then bits equal the wrapper", (): void => {
  const w = engine().f64;
  const id = [1, 0, 0, 0, 0, 0, 1, 0];
  for (const [m, rho, t] of [
    [modelA, rhoA, 1.5],
    [modelB, rhoB, 0.5],
  ] as const) {
    same(f.propagator(m, t), w.propagator(m, t));
    same(f.evolve_exact(m, rng(rho), t), w.evolveExact(m, rho, t));
    const c = w.twoTimeCorrelation(m, id, lower, rho, t);
    same(f.two_time_correlation(m, rng(id), rng(lower), rng(rho), t), [c.re, c.im]);
    same(
      f.correlation_series(m, rng(id), rng(lower), rng(rho), 0.5, 4),
      w.correlationSeries(m, id, lower, rho, 0.5, 4),
    );
  }
  fails(() => f.evolve_exact(modelA, [[1, 0]], 1), "#NUM!");
});
await test("Given valid inputs, when qubit functions run, then bits equal the wrapper", (): void => {
  const w = engine().f64;
  same(f.qubit_relaxation(0.5, 0.25, 1, rng(rhoA), 2), w.qubitRelaxation(0.5, 0.25, 1, rhoA, 2));
  same(f.qubit_relaxation(1, 0, 3, rng(rhoB), 0.5), w.qubitRelaxation(1, 0, 3, rhoB, 0.5));
  same(f.driven_qubit_steady_state(1, 0, 1, 0), w.drivenQubitSteadyState(1, 0, 1, 0));
  same(f.driven_qubit_steady_state(2, 0.5, 1, 0.25), w.drivenQubitSteadyState(2, 0.5, 1, 0.25));
  same(
    f.qubit_thermal_relaxation(0.5, 0.25, 0.125, 1, rng(rhoA), 2),
    w.qubitThermalRelaxation(0.5, 0.25, 0.125, 1, rhoA, 2),
  );
  same(
    f.qubit_thermal_relaxation(1, 0, 0, 2, rng(rhoB), 1),
    w.qubitThermalRelaxation(1, 0, 0, 2, rhoB, 1),
  );
  same(f.bloch_vector(rng(rhoA)), w.blochVector(rhoA));
  same(f.bloch_vector(rng(rhoB)), w.blochVector(rhoB));
  same(f.bloch_state(0.25, 0.5, -0.5), w.blochState(0.25, 0.5, -0.5));
  same(f.bloch_state(0, 0, 1), w.blochState(0, 0, 1));
  fails(() => f.qubit_relaxation(-1, 0, 1, rng(rhoA), 1), "#NUM!");
});
await test("Given valid inputs, when rk4 and steady functions run, then bits equal the wrapper", (): void => {
  const w = engine().f64;
  const h1 = [0, 0, 0.25, 0, 0.25, 0, 0, 0];
  for (const [m, rho, steps] of [
    [modelA, rhoA, 8],
    [modelB, rhoB, 3],
  ] as const) {
    same(f.evolve_rk4(m, rng(rho), 1, steps), w.evolveRk4(m, rho, 1, steps));
    same(
      f.evolve_rk4_driven(m, rng(h1), 1.5, rng(rho), 1, steps),
      w.evolveRk4Driven(m, h1, 1.5, rho, 1, steps),
    );
    same(f.steady_state(m), w.steadyState(m));
  }
  fails(() => f.evolve_rk4(modelA, rng(rhoA), 1, 0), "#NUM!");
  fails(() => f.steady_state({ ...modelA, rates: [-1] }), "#NUM!");
});
await test("Given valid inputs, when trajectory functions run, then bits equal the wrapper", (): void => {
  const w = engine().f64;
  for (const [m, t, u] of [
    [modelA, 1.5, [0.5, 0.25]],
    [modelB, 3, [0.375, 0.75, 0.125]],
  ] as const) {
    const n = w.noJumpEvolve(m, ket, t);
    same(f.no_jump_evolve(m, rng(ket), t), [n.survival, ...n.out]);
    const j = w.jumpTrajectory(m, ket, t, u);
    same(f.jump_trajectory(m, rng(ket), t, rows(col(u))), [j.count, ...j.out]);
  }
  fails(() => f.no_jump_evolve(modelA, [[1, 0]], 1), "#NUM!");
});
