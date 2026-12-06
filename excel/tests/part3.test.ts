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
function same(actual: number[][], expected: ArrayLike<number>): void {
  assert.equal(bits(actual.flat()), bits(Array.from(expected)));
}
const fails = (fn: () => unknown): void => {
  assert.throws(fn, /^(Error: )?#NUM!/);
};

const T = "Given valid inputs, when %s functions run, then bits equal the wrapper";
const W = (): ReturnType<typeof engine>["f64"] => engine().f64;
await test(T.replace("%s", "operator"), (): void => {
  const w = W();
  for (const d of [2, 5]) {
    same(f.spin_raise(d), w.spinRaise(d));
    same(f.spin_lower(d), w.spinLower(d));
    same(f.spin_x(d), w.spinX(d));
    same(f.spin_y(d), w.spinY(d));
  }
  fails(() => f.spin_x(0));
});
await test(T.replace("%s", "propagate"), (): void => {
  const w = W();
  const id = [1, 0, 0, 0, 0, 0, 1, 0];
  for (const [m, rho, t] of [
    [modelA, rhoA, 1.5],
    [modelB, rhoB, 0.5],
  ] as const) {
    same(f.propagator(m, t), w.propagator(m, t));
    same(f.evolve_exact(m, col(rho), t), w.evolveExact(m, rho, t));
    const c = w.twoTimeCorrelation(m, id, lower, rho, t);
    same(f.two_time_correlation(m, col(id), col(lower), col(rho), t), [c.re, c.im]);
    const s = f.correlation_series(m, col(id), col(lower), col(rho), 0.5, 4);
    same(s, w.correlationSeries(m, id, lower, rho, 0.5, 4));
  }
  fails(() => f.evolve_exact(modelA, [[1, 0]], 1));
});
await test(T.replace("%s", "qubit"), (): void => {
  const w = W();
  for (const [r, t] of [
    [rhoA, 2],
    [rhoB, 0.5],
  ] as const) {
    same(f.qubit_relaxation(0.5, 0.25, 1, col(r), t), w.qubitRelaxation(0.5, 0.25, 1, r, t));
    const g = f.qubit_thermal_relaxation(0.5, 0.25, 0.125, 1, col(r), t);
    same(g, w.qubitThermalRelaxation(0.5, 0.25, 0.125, 1, r, t));
    same(f.bloch_vector(col(r)), w.blochVector(r));
  }
  same(f.driven_qubit_steady_state(1, 0, 1, 0), w.drivenQubitSteadyState(1, 0, 1, 0));
  same(f.driven_qubit_steady_state(2, 0.5, 1, 0.25), w.drivenQubitSteadyState(2, 0.5, 1, 0.25));
  same(f.bloch_state(0.25, 0.5, -0.5), w.blochState(0.25, 0.5, -0.5));
  same(f.bloch_state(0, 0, 1), w.blochState(0, 0, 1));
  fails(() => f.qubit_relaxation(-1, 0, 1, col(rhoA), 1));
});
await test(T.replace("%s", "rk4 and steady"), (): void => {
  const w = W();
  const h1 = [0, 0, 0.25, 0, 0.25, 0, 0, 0];
  for (const [m, rho, steps] of [
    [modelA, rhoA, 8],
    [modelB, rhoB, 3],
  ] as const) {
    same(f.evolve_rk4(m, col(rho), 1, steps), w.evolveRk4(m, rho, 1, steps));
    const d = f.evolve_rk4_driven(m, col(h1), 1.5, col(rho), 1, steps);
    same(d, w.evolveRk4Driven(m, h1, 1.5, rho, 1, steps));
    same(f.steady_state(m), w.steadyState(m));
  }
  fails(() => f.evolve_rk4(modelA, col(rhoA), 1, 0));
  fails(() => f.steady_state({ ...modelA, rates: [-1] }));
});
await test(T.replace("%s", "trajectory"), (): void => {
  const w = W();
  for (const [m, t, u] of [
    [modelA, 1.5, [0.5, 0.25]],
    [modelB, 3, [0.375, 0.75, 0.125]],
  ] as const) {
    const n = w.noJumpEvolve(m, ket, t);
    same(f.no_jump_evolve(m, col(ket), t), [n.survival, ...n.out]);
    const j = w.jumpTrajectory(m, ket, t, u);
    same(f.jump_trajectory(m, col(ket), t, col(u)), [j.count, ...j.out]);
  }
  fails(() => f.no_jump_evolve(modelA, [[1, 0]], 1));
});
