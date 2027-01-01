/** All complex buffers use interleaved real and imaginary components, in row-major order. */
export type RealBuffer = readonly number[] | Float32Array | Float64Array;
export type Complex = Readonly<{ re: number; im: number }>;
export type Model = Readonly<{ d: number; h: RealBuffer; jumps: RealBuffer; rates: RealBuffer }>;
export type EigenResult = Readonly<{ values: Float64Array; vectors: Float64Array }>;
export type AdaptiveResult = Readonly<{ steps: number; out: Float64Array }>;
export type NormalizeResult = Readonly<{ norm: number; out: Float64Array }>;
export type ProbabilitiesResult = Readonly<{ total: number; out: Float64Array }>;
export type NoJumpResult = Readonly<{ survival: number; out: Float64Array }>;
export type TrajectoryResult = Readonly<{ count: number; out: Float64Array }>;
export type ErrorDetail = Readonly<{
  code: number; set: number; expected: bigint; found: bigint; index: bigint;
  expected_value: number; found_value: number; field: string; reason: string;
}>;
export declare const STATUS: Readonly<{
  OK: 0; INVALID_INPUT: 1; NO_VALUE: 2; NULL_POINTER: 3; PANIC: 4; UNKNOWN_ERROR: 5; BAD_CALL: 100;
}>;
export declare class LindbladError extends Error {
  constructor(status: number, code: string, detail: ErrorDetail);
  status: number;
  code: string;
  input: string;
  reason: string;
  detail: ErrorDetail;
}
export interface Functions {
  call(name: string, args: RealBuffer): Float64Array;
  complexExpm(n: number, a: RealBuffer, t: number): Float64Array;
  lindbladRhs(model: Model, rho: RealBuffer): Float64Array;
  liouvillian(model: Model): Float64Array;
  effectiveHamiltonian(model: Model): Float64Array;
  evolveAdaptive(model: Model, rho0: RealBuffer, t: number, tol: number): AdaptiveResult;
  normalizeKet(d: number, psi: RealBuffer): NormalizeResult;
  jumpProbabilities(model: Model, psi: RealBuffer): ProbabilitiesResult;
  applyJump(model: Model, which: number, psi: RealBuffer): Float64Array;
  expectation(d: number, op: RealBuffer, rho: RealBuffer): Complex;
  traceOf(d: number, a: RealBuffer): Complex;
  hermiticityDefect(d: number, a: RealBuffer): number;
  purityOf(d: number, rho: RealBuffer): number;
  hermitianEigenvalues(d: number, a: RealBuffer): Float64Array;
  vonNeumannEntropy(d: number, rho: RealBuffer): number;
  traceDistance(d: number, rho: RealBuffer, sigma: RealBuffer): number;
  hermitianEigensystem(d: number, a: RealBuffer): EigenResult;
  stateFidelity(d: number, rho: RealBuffer, sigma: RealBuffer): number;
  destroy(d: number): Float64Array;
  create(d: number): Float64Array;
  numberOperator(d: number): Float64Array;
  thermalState(d: number, nbar: number): Float64Array;
  coherentKet(d: number, alpha: Complex): Float64Array;
  spinZ(d: number): Float64Array;
  spinRaise(d: number): Float64Array;
  spinLower(d: number): Float64Array;
  spinX(d: number): Float64Array;
  spinY(d: number): Float64Array;
  propagator(model: Model, t: number): Float64Array;
  evolveExact(model: Model, rho0: RealBuffer, t: number): Float64Array;
  twoTimeCorrelation(model: Model, a: RealBuffer, b: RealBuffer, rho: RealBuffer, tau: number): Complex;
  correlationSeries(model: Model, a: RealBuffer, b: RealBuffer, rho: RealBuffer, dtau: number, samples: number): Float64Array;
  evolveRk4(model: Model, rho0: RealBuffer, t: number, steps: number): Float64Array;
  evolveRk4Driven(model: Model, h1: RealBuffer, omega: number, rho0: RealBuffer, t: number, steps: number): Float64Array;
  steadyState(model: Model): Float64Array;
  noJumpEvolve(model: Model, psi: RealBuffer, t: number): NoJumpResult;
  jumpTrajectory(model: Model, psi0: RealBuffer, t: number, uniforms: RealBuffer): TrajectoryResult;
  qubitRelaxation(gamma1: number, gamma_phi: number, omega: number, rho0: RealBuffer, t: number): Float64Array;
  drivenQubitSteadyState(omega_rabi: number, detuning: number, gamma1: number, gamma_phi: number): Float64Array;
  qubitThermalRelaxation(gamma1: number, nbar: number, gamma_phi: number, omega: number, rho0: RealBuffer, t: number): Float64Array;
  blochVector(rho: RealBuffer): Float64Array;
  blochState(x: number, y: number, z: number): Float64Array;
}
export type LindbladModule = Readonly<{
  version: string; exports: WebAssembly.Exports; functionNames: readonly string[];
  f64: Readonly<Functions>; f32: Readonly<Functions>;
}>;
/** File name of the module that the npm package ships next to lindblad.js. */
export declare const WASM_FILE: 'lindblad.wasm';
/** With no argument, loads the packaged lindblad.wasm (node:fs in Node, fetch in a browser). */
export declare function load(source?: ArrayBuffer | ArrayBufferView | WebAssembly.Module): Promise<LindbladModule>;
