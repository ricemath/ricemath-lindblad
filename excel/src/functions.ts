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
/** Construct the spin raising operator J+, j=(d-1)/2.
 * @customfunction SPIN_RAISE
 * @param d Dimension, unitless integer in 1..16.
 * @returns Dimensionless interleaved row-major matrix as a column.
 */
export function spin_raise(d: number): number[][] {
  return call(() => column(engine().f64.spinRaise(integer(d, "d", 16))));
}
/** Construct the spin lowering operator J-, j=(d-1)/2.
 * @customfunction SPIN_LOWER
 * @param d Dimension, unitless integer in 1..16.
 * @returns Dimensionless interleaved row-major matrix as a column.
 */
export function spin_lower(d: number): number[][] {
  return call(() => column(engine().f64.spinLower(integer(d, "d", 16))));
}
/** Construct J_x, j=(d-1)/2.
 * @customfunction SPIN_X
 * @param d Dimension, unitless integer in 1..16.
 * @returns Dimensionless interleaved row-major matrix as a column.
 */
export function spin_x(d: number): number[][] {
  return call(() => column(engine().f64.spinX(integer(d, "d", 16))));
}
/** Construct J_y, j=(d-1)/2.
 * @customfunction SPIN_Y
 * @param d Dimension, unitless integer in 1..16.
 * @returns Dimensionless interleaved row-major matrix as a column.
 */
export function spin_y(d: number): number[][] {
  return call(() => column(engine().f64.spinY(integer(d, "d", 16))));
}
/** Build the exact propagator exp(t L) of the Liouvillian.
 * @customfunction PROPAGATOR
 * @param model Checked model: d in 1..16, finite Hermitian h, finite jumps, finite rates >= 0; h and rates in inverse time units.
 * @param t Finite time, inverse Hamiltonian/rate units (hbar=1).
 * @returns d^4 dimensionless interleaved complex entries as a column.
 */
export function propagator(model: Model, t: number): number[][] {
  return call(() => column(engine().f64.propagator(checked(model), t)));
}
/** Evolve a density matrix exactly with the propagator.
 * @customfunction EVOLVE_EXACT
 * @param model Checked model: d in 1..16, finite Hermitian h, finite jumps, finite rates >= 0; h and rates in inverse time units.
 * @param rho0 Dimensionless; exactly d*d finite complex entries, interleaved real/imaginary, row by row.
 * @param t Finite time, inverse Hamiltonian/rate units (hbar=1).
 * @returns Dimensionless interleaved state entries as a column.
 */
export function evolve_exact(model: Model, rho0: number[][], t: number): number[][] {
  return call(() => column(engine().f64.evolveExact(checked(model), rho0.flat(), t)));
}
/** Compute the two-time correlation Tr(A e^(tau L)(B rho)).
 * @customfunction TWO_TIME_CORRELATION
 * @param model Checked model: d in 1..16, finite Hermitian h, finite jumps, finite rates >= 0; h and rates in inverse time units.
 * @param a Observable units; exactly d*d finite complex entries, interleaved real/imaginary, row by row.
 * @param b Operator units; exactly d*d finite complex entries, interleaved real/imaginary, row by row.
 * @param rho Dimensionless; exactly d*d finite complex entries, interleaved real/imaginary, row by row.
 * @param tau Finite delay >= 0, inverse Hamiltonian/rate units (hbar=1).
 * @returns One row: real, imaginary; units of a times units of b.
 */
export function two_time_correlation(
  model: Model,
  a: number[][],
  b: number[][],
  rho: number[][],
  tau: number,
): number[][] {
  return call(() => {
    const r = engine().f64.twoTimeCorrelation(checked(model), a.flat(), b.flat(), rho.flat(), tau);
    return [[r.re, r.im]];
  });
}
/** Sample the two-time correlation at tau = 0, dtau, 2 dtau, ...
 * @customfunction CORRELATION_SERIES
 * @param model Checked model: d in 1..16, finite Hermitian h, finite jumps, finite rates >= 0; h and rates in inverse time units.
 * @param a Observable units; exactly d*d finite complex entries, interleaved real/imaginary, row by row.
 * @param b Operator units; exactly d*d finite complex entries, interleaved real/imaginary, row by row.
 * @param rho Dimensionless; exactly d*d finite complex entries, interleaved real/imaginary, row by row.
 * @param dtau Finite spacing >= 0, inverse Hamiltonian/rate units (hbar=1).
 * @param samples Number of samples, unitless integer >= 1.
 * @returns Interleaved complex samples as a column, units of a times units of b.
 */
export function correlation_series(
  model: Model,
  a: number[][],
  b: number[][],
  rho: number[][],
  dtau: number,
  samples: number,
): number[][] {
  return call(() =>
    column(
      engine().f64.correlationSeries(
        checked(model),
        a.flat(),
        b.flat(),
        rho.flat(),
        dtau,
        integer(samples, "samples", 2 ** 30),
      ),
    ),
  );
}
/** Evolve a density matrix with fixed-step Runge-Kutta 4.
 * @customfunction EVOLVE_RK4
 * @param model Checked model: d in 1..16, finite Hermitian h, finite jumps, finite rates >= 0; h and rates in inverse time units.
 * @param rho0 Dimensionless; exactly d*d finite complex entries, interleaved real/imaginary, row by row.
 * @param t Finite time, inverse Hamiltonian/rate units (hbar=1).
 * @param steps Number of steps, unitless integer >= 1.
 * @returns Dimensionless interleaved state entries as a column.
 */
export function evolve_rk4(model: Model, rho0: number[][], t: number, steps: number): number[][] {
  return call(() =>
    column(
      engine().f64.evolveRk4(checked(model), rho0.flat(), t, integer(steps, "steps", 2 ** 30)),
    ),
  );
}
/** Evolve with fixed-step Runge-Kutta 4 and a drive h1 cos(omega t).
 * @customfunction EVOLVE_RK4_DRIVEN
 * @param model Checked model: d in 1..16, finite Hermitian h, finite jumps, finite rates >= 0; h and rates in inverse time units.
 * @param h1 Inverse time units; exactly d*d finite complex entries, interleaved real/imaginary, row by row.
 * @param omega Finite drive angular frequency, inverse time units.
 * @param rho0 Dimensionless; exactly d*d finite complex entries, interleaved real/imaginary, row by row.
 * @param t Finite time, inverse Hamiltonian/rate units (hbar=1).
 * @param steps Number of steps, unitless integer >= 1.
 * @returns Dimensionless interleaved state entries as a column.
 */
export function evolve_rk4_driven(
  model: Model,
  h1: number[][],
  omega: number,
  rho0: number[][],
  t: number,
  steps: number,
): number[][] {
  return call(() =>
    column(
      engine().f64.evolveRk4Driven(
        checked(model),
        h1.flat(),
        omega,
        rho0.flat(),
        t,
        integer(steps, "steps", 2 ** 30),
      ),
    ),
  );
}
/** Find the steady state of the Liouvillian.
 * @customfunction STEADY_STATE
 * @param model Checked model: d in 1..16, finite Hermitian h, finite jumps, finite rates >= 0; h and rates in inverse time units.
 * @returns Dimensionless interleaved unit-trace state as a column.
 */
export function steady_state(model: Model): number[][] {
  return call(() => column(engine().f64.steadyState(checked(model))));
}
/** Evolve a ket under the no-jump effective Hamiltonian.
 * @customfunction NO_JUMP_EVOLVE
 * @param model Checked model: d in 1..16, finite Hermitian h, finite jumps, finite rates >= 0; h and rates in inverse time units.
 * @param psi Dimensionless; exactly d finite complex amplitudes, interleaved real/imaginary, row by row.
 * @param t Finite time >= 0, inverse Hamiltonian/rate units (hbar=1).
 * @returns One row: survival probability, then the dimensionless interleaved ket.
 */
export function no_jump_evolve(model: Model, psi: number[][], t: number): number[][] {
  return call(() => {
    const r = engine().f64.noJumpEvolve(checked(model), psi.flat(), t);
    return [[r.survival, ...r.out]];
  });
}
/** Run one quantum-jump trajectory driven by uniform random numbers.
 * @customfunction JUMP_TRAJECTORY
 * @param model Checked model: d in 1..16, finite Hermitian h, finite jumps, finite rates >= 0; h and rates in inverse time units.
 * @param psi0 Dimensionless; exactly d finite complex amplitudes, interleaved real/imaginary, row by row.
 * @param t Finite time >= 0, inverse Hamiltonian/rate units (hbar=1).
 * @param uniforms Unitless numbers in [0,1), a column or row.
 * @returns One row: jump count, then the dimensionless interleaved ket.
 */
export function jump_trajectory(
  model: Model,
  psi0: number[][],
  t: number,
  uniforms: number[][],
): number[][] {
  return call(() => {
    const r = engine().f64.jumpTrajectory(checked(model), psi0.flat(), t, uniforms.flat());
    return [[r.count, ...r.out]];
  });
}
/** Evolve a qubit with amplitude and phase damping.
 * @customfunction QUBIT_RELAXATION
 * @param gamma1 Finite relaxation rate >= 0, inverse time units.
 * @param gamma_phi Finite dephasing rate >= 0, inverse time units.
 * @param omega Finite qubit angular frequency, inverse time units.
 * @param rho0 Dimensionless 2x2 state; exactly 4 complex entries, interleaved real/imaginary, row by row.
 * @param t Finite time >= 0, inverse rate units.
 * @returns Dimensionless interleaved state entries as a column.
 */
export function qubit_relaxation(
  gamma1: number,
  gamma_phi: number,
  omega: number,
  rho0: number[][],
  t: number,
): number[][] {
  return call(() =>
    column(engine().f64.qubitRelaxation(gamma1, gamma_phi, omega, rho0.flat(), t)),
  );
}
/** Compute the steady state of a driven, damped qubit.
 * @customfunction DRIVEN_QUBIT_STEADY_STATE
 * @param omega_rabi Finite Rabi frequency, inverse time units.
 * @param detuning Finite detuning, inverse time units.
 * @param gamma1 Finite relaxation rate >= 0, inverse time units.
 * @param gamma_phi Finite dephasing rate >= 0, inverse time units.
 * @returns Dimensionless interleaved unit-trace state as a column.
 */
export function driven_qubit_steady_state(
  omega_rabi: number,
  detuning: number,
  gamma1: number,
  gamma_phi: number,
): number[][] {
  return call(() =>
    column(engine().f64.drivenQubitSteadyState(omega_rabi, detuning, gamma1, gamma_phi)),
  );
}
/** Evolve a qubit with thermal-bath relaxation.
 * @customfunction QUBIT_THERMAL_RELAXATION
 * @param gamma1 Finite relaxation rate >= 0, inverse time units.
 * @param nbar Dimensionless finite mean bath occupation >= 0.
 * @param gamma_phi Finite dephasing rate >= 0, inverse time units.
 * @param omega Finite qubit angular frequency, inverse time units.
 * @param rho0 Dimensionless 2x2 state; exactly 4 complex entries, interleaved real/imaginary, row by row.
 * @param t Finite time >= 0, inverse rate units.
 * @returns Dimensionless interleaved state entries as a column.
 */
export function qubit_thermal_relaxation(
  gamma1: number,
  nbar: number,
  gamma_phi: number,
  omega: number,
  rho0: number[][],
  t: number,
): number[][] {
  return call(() =>
    column(engine().f64.qubitThermalRelaxation(gamma1, nbar, gamma_phi, omega, rho0.flat(), t)),
  );
}
/** Convert a qubit state to its Bloch vector (x, y, z).
 * @customfunction BLOCH_VECTOR
 * @param rho Dimensionless 2x2 state; exactly 4 complex entries, interleaved real/imaginary, row by row.
 * @returns Dimensionless x, y, z as a column.
 */
export function bloch_vector(rho: number[][]): number[][] {
  return call(() => column(engine().f64.blochVector(rho.flat())));
}
/** Convert a Bloch vector to a qubit state.
 * @customfunction BLOCH_STATE
 * @param x Dimensionless finite Bloch x component.
 * @param y Dimensionless finite Bloch y component.
 * @param z Dimensionless finite Bloch z component.
 * @returns Dimensionless interleaved 2x2 state as a column.
 */
export function bloch_state(x: number, y: number, z: number): number[][] {
  return call(() => column(engine().f64.blochState(x, y, z)));
}
