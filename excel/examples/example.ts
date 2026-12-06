import { readFileSync } from "node:fs";
import { load } from "../../wasm/js/lindblad.js";
import { setEngine } from "../src/engine.ts";
import * as f from "../src/functions.ts";

function show(value: number): string {
  return String(Number(value.toPrecision(12)));
}

function cells(result: number | number[][]): string {
  if (typeof result === "number") return show(result);
  return result.map((line): string => line.map(show).join(" ")).join(" | ");
}

function row(formula: string, evaluate: () => number | number[][]): string {
  let shown: string;
  try {
    shown = cells(evaluate());
  } catch (error: unknown) {
    shown = error instanceof Error ? error.message : String(error);
  }
  return `${formula.padEnd(56)} ${shown}`;
}

const path = process.argv[2];
if (!path) throw new Error("usage: example.ts <module.wasm>");
setEngine(await load(readFileSync(path)));

const thermal = f.thermal_state(2, 0.5);
const other = f.thermal_state(2, 1);
const lines = [
  row("=LINDBLAD.PURITY_OF(2, THERMAL_STATE(2, 0.5))", () => f.purity_of(2, thermal)),
  row("=LINDBLAD.VON_NEUMANN_ENTROPY(2, THERMAL_STATE(2, 0.5))", () =>
    f.von_neumann_entropy(2, thermal),
  ),
  row("=LINDBLAD.TRACE_DISTANCE(2, THERMAL_STATE(2, 0.5), ...)", () =>
    f.trace_distance(2, thermal, other),
  ),
  row("=LINDBLAD.HERMITIAN_EIGENVALUES(2, SPIN_X(2))", () =>
    f.hermitian_eigenvalues(2, f.spin_x(2)),
  ),
  row("=LINDBLAD.QUBIT_RELAXATION(0.5, 0.25, 1, ..., 2)", () =>
    f.qubit_relaxation(0.5, 0.25, 1, [[0], [0], [0], [0], [0], [0], [1], [0]], 2),
  ),
  row("=LINDBLAD.THERMAL_STATE(0, 0.5)", () => f.thermal_state(0, 0.5)),
  row("=LINDBLAD.PURITY_OF(2, A1)", () => f.purity_of(2, [[1]])),
];
console.log(lines.join("\n"));
