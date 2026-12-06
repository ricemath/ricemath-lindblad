import type { Model } from "../../wasm/js/lindblad.js";
import { call, engine, integer } from "./engine.ts";

/**
 * Compute the matrix exponential exp(t A).
 * @customfunction COMPLEX_EXPM
 * @param n Matrix dimension, unitless integer in 1..256.
 * @param a Exactly n*n finite complex entries, interleaved real/imaginary, row by row; t*A is dimensionless.
 * @param t Finite scalar, including negative values; inverse units of A.
 * @returns Dimensionless interleaved complex entries as a column.
 */
export function complex_expm(n: number, a: number[][], t: number): number[][] {
  return call(() =>
    Array.from(engine().f64.complexExpm(integer(n, "n", 256), a.flat(), t), (x) => [x]),
  );
}

/**
 * Evaluate the Lindblad derivative L(rho).
 * @customfunction LINDBLAD_RHS
 * @param model Model with integer d in 1..16, finite Hermitian h, finite jumps and nonnegative finite rates; h and rates in inverse time units (hbar=1).
 * @param rho Exactly d*d finite complex entries, interleaved real/imaginary, row by row; state units.
 * @returns Interleaved complex derivative as a column, in state units per time.
 */
export function lindblad_rhs(model: Model, rho: number[][]): number[][] {
  return call(() =>
    Array.from(
      engine().f64.lindbladRhs({ ...model, d: integer(model.d, "d", 16) }, rho.flat()),
      (x) => [x],
    ),
  );
}

/**
 * Construct the row-major Liouvillian for row-major vectorization.
 * @customfunction LIOUVILLIAN
 * @param model Model with integer d in 1..16, finite Hermitian h, finite jumps and nonnegative finite rates; h and rates in inverse time units (hbar=1).
 * @returns d^4 interleaved complex entries as a column, in inverse time units.
 */
export function liouvillian(model: Model): number[][] {
  return call(() =>
    Array.from(engine().f64.liouvillian({ ...model, d: integer(model.d, "d", 16) }), (x) => [x]),
  );
}

/**
 * Construct the effective non-Hermitian Hamiltonian for quantum jumps.
 * @customfunction EFFECTIVE_HAMILTONIAN
 * @param model Model with integer d in 1..16, finite Hermitian h, finite jumps and nonnegative finite rates; h and rates in inverse time units (hbar=1).
 * @returns d*d interleaved complex entries as a column, in inverse time units (hbar=1).
 */
export function effective_hamiltonian(model: Model): number[][] {
  return call(() =>
    Array.from(
      engine().f64.effectiveHamiltonian({ ...model, d: integer(model.d, "d", 16) }),
      (x) => [x],
    ),
  );
}
