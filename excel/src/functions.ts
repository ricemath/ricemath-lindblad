import type { Complex, Model } from "../../wasm/js/lindblad.js";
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

function column(values: Iterable<number>): number[][] {
  return Array.from(values, (x) => [x]);
}
function checked(model: Model): Model {
  return { ...model, d: integer(model.d, "d", 16) };
}
/** Evolve a density matrix with adaptive Dormand-Prince steps.
 * @customfunction EVOLVE_ADAPTIVE
 * @param model Checked model: d in 1..16, finite Hermitian h, finite jumps, finite rates >= 0; h and rates in inverse time units.
 * @param rho0 Dimensionless; exactly d*d finite complex entries, interleaved real/imaginary, row by row.
 * @param t Finite time >= 0, inverse Hamiltonian/rate units (hbar=1).
 * @param tol Dimensionless finite local tolerance in 64*2^-52..1/16.
 * @returns One row: accepted steps (unitless), then dimensionless interleaved state entries.
 */
export function evolve_adaptive(
  model: Model,
  rho0: number[][],
  t: number,
  tol: number,
): number[][] {
  return call(() => {
    const r = engine().f64.evolveAdaptive(checked(model), rho0.flat(), t, tol);
    return [[r.steps, ...r.out]];
  });
}
/** Normalize a nonzero ket.
 * @customfunction NORMALIZE_KET
 * @param d Dimension, unitless integer in 1..16.
 * @param psi Exactly d finite dimensionless complex amplitudes, interleaved real/imaginary, row by row.
 * @returns One row: original norm, then interleaved unit ket; all dimensionless.
 */
export function normalize_ket(d: number, psi: number[][]): number[][] {
  return call(() => {
    const r = engine().f64.normalizeKet(integer(d, "d", 16), psi.flat());
    return [[r.norm, ...r.out]];
  });
}
/** Compute instantaneous jump rates without normalizing the ket.
 * @customfunction JUMP_PROBABILITIES
 * @param model Checked model: d in 1..16, finite Hermitian h, finite jumps, finite rates >= 0; h and rates in inverse time units.
 * @param psi Exactly d finite dimensionless complex amplitudes, interleaved real/imaginary, row by row.
 * @returns One row: total, then per-jump rates; inverse time for a unit ket.
 */
export function jump_probabilities(model: Model, psi: number[][]): number[][] {
  return call(() => {
    const r = engine().f64.jumpProbabilities(checked(model), psi.flat());
    return [[r.total, ...r.out]];
  });
}
/** Apply a selected jump and normalize the resulting nonzero ket.
 * @customfunction APPLY_JUMP
 * @param model Checked model: d in 1..16, finite Hermitian h, finite jumps, finite rates >= 0; h and rates in inverse time units.
 * @param which Unitless integer index in 0..jump count minus one.
 * @param psi Exactly d finite dimensionless complex amplitudes, interleaved real/imaginary, row by row.
 * @returns Dimensionless interleaved unit ket as a column.
 */
export function apply_jump(model: Model, which: number, psi: number[][]): number[][] {
  return call(() =>
    column(
      engine().f64.applyJump(
        checked(model),
        integer(Number.isInteger(which) ? which + 1 : NaN, "which", model.rates.length) - 1,
        psi.flat(),
      ),
    ),
  );
}
/** Compute Tr(op rho) without a Hermiticity check.
 * @customfunction EXPECTATION
 * @param d Dimension, unitless integer in 1..16.
 * @param op Observable units; exactly d*d finite complex entries, interleaved real/imaginary, row by row.
 * @param rho Dimensionless; exactly d*d finite complex entries, interleaved real/imaginary, row by row.
 * @returns One row: real, imaginary; observable units.
 */
export function expectation(d: number, op: number[][], rho: number[][]): number[][] {
  return call(() => {
    const r = engine().f64.expectation(integer(d, "d", 16), op.flat(), rho.flat());
    return [[r.re, r.im]];
  });
}
/** Compute the complex trace without a Hermiticity check.
 * @customfunction TRACE_OF
 * @param d Dimension, unitless integer in 1..16.
 * @param a Matrix units; exactly d*d finite complex entries, interleaved real/imaginary, row by row.
 * @returns One row: real, imaginary; matrix units.
 */
export function trace_of(d: number, a: number[][]): number[][] {
  return call(() => {
    const r = engine().f64.traceOf(integer(d, "d", 16), a.flat());
    return [[r.re, r.im]];
  });
}
/** Measure max |a_ij - conj(a_ji)|.
 * @customfunction HERMITICITY_DEFECT
 * @param d Dimension, unitless integer in 1..16.
 * @param a Matrix units; exactly d*d finite complex entries, interleaved real/imaginary, row by row.
 * @returns Hermiticity defect, in matrix units.
 */
export function hermiticity_defect(d: number, a: number[][]): number {
  return call(() => engine().f64.hermiticityDefect(integer(d, "d", 16), a.flat()));
}
/** Compute re Tr(rho rho), without normalization or positivity checks.
 * @customfunction PURITY_OF
 * @param d Dimension, unitless integer in 1..16.
 * @param rho Dimensionless; exactly d*d finite complex entries, interleaved real/imaginary, row by row.
 * @returns Dimensionless purity.
 */
export function purity_of(d: number, rho: number[][]): number {
  return call(() => engine().f64.purityOf(integer(d, "d", 16), rho.flat()));
}
/** Compute ascending Hermitian eigenvalues using the lower triangle.
 * @customfunction HERMITIAN_EIGENVALUES
 * @param d Dimension, unitless integer in 1..16.
 * @param a Matrix units, Hermitian; exactly d*d finite complex entries, interleaved real/imaginary, row by row.
 * @returns Eigenvalues as a column, in matrix units.
 */
export function hermitian_eigenvalues(d: number, a: number[][]): number[][] {
  return call(() => column(engine().f64.hermitianEigenvalues(integer(d, "d", 16), a.flat())));
}
/** Compute -sum(v ln v) for positive eigenvalues; normalization is unchecked.
 * @customfunction VON_NEUMANN_ENTROPY
 * @param d Dimension, unitless integer in 1..16.
 * @param rho Dimensionless, Hermitian; exactly d*d finite complex entries, interleaved real/imaginary, row by row.
 * @returns Dimensionless entropy in natural logarithm units.
 */
export function von_neumann_entropy(d: number, rho: number[][]): number {
  return call(() => engine().f64.vonNeumannEntropy(integer(d, "d", 16), rho.flat()));
}
/** Compute half the absolute eigenvalue sum of rho-sigma.
 * @customfunction TRACE_DISTANCE
 * @param d Dimension, unitless integer in 1..16.
 * @param rho Dimensionless, Hermitian; exactly d*d finite complex entries, interleaved real/imaginary, row by row.
 * @param sigma Dimensionless, Hermitian; exactly d*d finite complex entries, interleaved real/imaginary, row by row.
 * @returns Dimensionless distance, in [0,1] for normalized density states.
 */
export function trace_distance(d: number, rho: number[][], sigma: number[][]): number {
  return call(() => engine().f64.traceDistance(integer(d, "d", 16), rho.flat(), sigma.flat()));
}
/** Compute squared Uhlmann fidelity; negative eigenvalues are clamped.
 * @customfunction STATE_FIDELITY
 * @param d Dimension, unitless integer in 1..16.
 * @param rho Dimensionless, Hermitian; exactly d*d finite complex entries, interleaved real/imaginary, row by row.
 * @param sigma Dimensionless, Hermitian; exactly d*d finite complex entries, interleaved real/imaginary, row by row.
 * @returns Dimensionless fidelity; positivity and normalization are unchecked.
 */
export function state_fidelity(d: number, rho: number[][], sigma: number[][]): number {
  return call(() => engine().f64.stateFidelity(integer(d, "d", 16), rho.flat(), sigma.flat()));
}
/** Compute ascending eigenvalues and orthonormal eigenvectors using the lower triangle.
 * @customfunction HERMITIAN_EIGENSYSTEM
 * @param d Dimension, unitless integer in 1..16.
 * @param a Matrix units, Hermitian; exactly d*d finite complex entries, interleaved real/imaginary, row by row.
 * @returns One row: d eigenvalues (matrix units), then row-major interleaved eigenvectors (dimensionless); vectors are columns.
 */
export function hermitian_eigensystem(d: number, a: number[][]): number[][] {
  return call(() => {
    const r = engine().f64.hermitianEigensystem(integer(d, "d", 16), a.flat());
    return [[...r.values, ...r.vectors]];
  });
}
/** Construct the Fock annihilation operator.
 * @customfunction DESTROY
 * @param d Dimension, unitless integer in 1..16.
 * @returns Dimensionless interleaved row-major matrix as a column.
 */
export function destroy(d: number): number[][] {
  return call(() => column(engine().f64.destroy(integer(d, "d", 16))));
}
/** Construct the Fock creation operator.
 * @customfunction CREATE
 * @param d Dimension, unitless integer in 1..16.
 * @returns Dimensionless interleaved row-major matrix as a column.
 */
export function create(d: number): number[][] {
  return call(() => column(engine().f64.create(integer(d, "d", 16))));
}
/** Construct the occupation operator diag(0,...,d-1).
 * @customfunction NUMBER_OPERATOR
 * @param d Dimension, unitless integer in 1..16.
 * @returns Dimensionless interleaved row-major matrix as a column.
 */
export function number_operator(d: number): number[][] {
  return call(() => column(engine().f64.numberOperator(integer(d, "d", 16))));
}
/** Construct J_z in ascending magnetic order, j=(d-1)/2.
 * @customfunction SPIN_Z
 * @param d Dimension, unitless integer in 1..16.
 * @returns Dimensionless interleaved row-major matrix as a column.
 */
export function spin_z(d: number): number[][] {
  return call(() => column(engine().f64.spinZ(integer(d, "d", 16))));
}
/** Construct a thermal oscillator state normalized over d levels.
 * @customfunction THERMAL_STATE
 * @param d Dimension, unitless integer in 1..16.
 * @param nbar Dimensionless finite mean occupation >= 0.
 * @returns Dimensionless interleaved row-major density matrix as a column.
 */
export function thermal_state(d: number, nbar: number): number[][] {
  return call(() => column(engine().f64.thermalState(integer(d, "d", 16), nbar)));
}
/** Construct a coherent ket normalized over d levels.
 * @customfunction COHERENT_KET
 * @param d Dimension, unitless integer in 1..16.
 * @param alpha Dimensionless finite complex amplitude {re, im}, modulus <= 64.
 * @returns Dimensionless interleaved unit ket as a column.
 */
export function coherent_ket(d: number, alpha: Complex): number[][] {
  return call(() => column(engine().f64.coherentKet(integer(d, "d", 16), alpha)));
}
