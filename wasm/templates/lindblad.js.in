/** Plain WebAssembly binding. Complex buffers contain interleaved real/imaginary values. */
/** @typedef {import('./lindblad.d.ts').Functions} Functions */
/** @typedef {import('./lindblad.d.ts').ErrorDetail} ErrorDetail */
/** @typedef {import('./lindblad.d.ts').Model} Model */
/** @typedef {import('./lindblad.d.ts').Complex} Complex */
/** @typedef {import('./lindblad.d.ts').RealBuffer} RealBuffer */
export const STATUS = Object.freeze({ OK: 0, INVALID_INPUT: 1, NO_VALUE: 2,
  NULL_POINTER: 3, PANIC: 4, UNKNOWN_ERROR: 5, BAD_CALL: 100 });

export class LindbladError extends Error {
  /** @param {number} status @param {string} code @param {ErrorDetail} detail */
  constructor(status, code, detail) {
    super(`${code}: ${detail.field ? detail.field + ': ' : ''}${detail.reason}`);
    this.name = 'LindbladError';
    this.status = status;
    this.code = code;
    this.input = detail.field;
    this.reason = detail.reason;
    this.detail = detail;
  }
}

// Member, module function name, positional argument names, result shape. No function numbers.
/** @type {Array<[string, string, string[], string]>} */
const members = [
  ['complexExpm', 'complex_expm', ['n', 'a', 't'], 'buffer'],
  ['lindbladRhs', 'lindblad_rhs', ['model', 'rho'], 'buffer'],
  ['liouvillian', 'liouvillian', ['model'], 'buffer'],
  ['effectiveHamiltonian', 'effective_hamiltonian', ['model'], 'buffer'],
  ['evolveAdaptive', 'evolve_adaptive', ['model', 'rho0', 't', 'tol'], 'steps'],
  ['normalizeKet', 'normalize_ket', ['d', 'psi'], 'norm'],
  ['jumpProbabilities', 'jump_probabilities', ['model', 'psi'], 'total'],
  ['applyJump', 'apply_jump', ['model', 'which', 'psi'], 'buffer'],
  ['expectation', 'expectation', ['d', 'op', 'rho'], 'complex'],
  ['traceOf', 'trace_of', ['d', 'a'], 'complex'],
  ['hermiticityDefect', 'hermiticity_defect', ['d', 'a'], 'scalar'],
  ['purityOf', 'purity_of', ['d', 'rho'], 'scalar'],
  ['hermitianEigenvalues', 'hermitian_eigenvalues', ['d', 'a'], 'buffer'],
  ['vonNeumannEntropy', 'von_neumann_entropy', ['d', 'rho'], 'scalar'],
  ['traceDistance', 'trace_distance', ['d', 'rho', 'sigma'], 'scalar'],
  ['hermitianEigensystem', 'hermitian_eigensystem', ['d', 'a'], 'eigen'],
  ['stateFidelity', 'state_fidelity', ['d', 'rho', 'sigma'], 'scalar'],
  ['destroy', 'destroy', ['d'], 'buffer'],
  ['create', 'create', ['d'], 'buffer'],
  ['numberOperator', 'number_operator', ['d'], 'buffer'],
  ['thermalState', 'thermal_state', ['d', 'nbar'], 'buffer'],
  ['coherentKet', 'coherent_ket', ['d', 'alpha'], 'buffer'],
  ['spinZ', 'spin_z', ['d'], 'buffer'],
  ['spinRaise', 'spin_raise', ['d'], 'buffer'],
  ['spinLower', 'spin_lower', ['d'], 'buffer'],
  ['spinX', 'spin_x', ['d'], 'buffer'],
  ['spinY', 'spin_y', ['d'], 'buffer'],
  ['propagator', 'propagator', ['model', 't'], 'buffer'],
  ['evolveExact', 'evolve_exact', ['model', 'rho0', 't'], 'buffer'],
  ['twoTimeCorrelation', 'two_time_correlation', ['model', 'a', 'b', 'rho', 'tau'], 'complex'],
  ['correlationSeries', 'correlation_series', ['model', 'a', 'b', 'rho', 'dtau', 'samples'], 'buffer'],
  ['evolveRk4', 'evolve_rk4', ['model', 'rho0', 't', 'steps'], 'buffer'],
  ['evolveRk4Driven', 'evolve_rk4_driven', ['model', 'h1', 'omega', 'rho0', 't', 'steps'], 'buffer'],
  ['steadyState', 'steady_state', ['model'], 'buffer'],
  ['noJumpEvolve', 'no_jump_evolve', ['model', 'psi', 't'], 'survival'],
  ['jumpTrajectory', 'jump_trajectory', ['model', 'psi0', 't', 'uniforms'], 'count'],
  ['qubitRelaxation', 'qubit_relaxation', ['gamma1', 'gamma_phi', 'omega', 'rho0', 't'], 'buffer'],
  ['drivenQubitSteadyState', 'driven_qubit_steady_state', ['omega_rabi', 'detuning', 'gamma1', 'gamma_phi'], 'buffer'],
  ['qubitThermalRelaxation', 'qubit_thermal_relaxation', ['gamma1', 'nbar', 'gamma_phi', 'omega', 'rho0', 't'], 'buffer'],
  ['blochVector', 'bloch_vector', ['rho'], 'buffer'],
  ['blochState', 'bloch_state', ['x', 'y', 'z'], 'buffer'],
];

/** @param {string} reason @returns {never} */
function bad(reason) {
  throw new LindbladError(STATUS.BAD_CALL, 'bad_call', Object.freeze({
    code: STATUS.BAD_CALL, set: 0, expected: 0n, found: 0n, index: 0n,
    expected_value: 0, found_value: 0, field: '', reason,
  }));
}

/** @param {string[]} names @param {unknown[]} args @returns {number[]} */
function pack(names, args) {
  if (args.length !== names.length) bad('wrong argument count');
  /** @type {number[]} */
  const out = [];
  /** @param {RealBuffer} a @param {boolean} counted @param {boolean} complex */
  const block = (a, counted, complex) => {
    if (!a || typeof a.length !== 'number' || (complex && a.length % 2)) bad('invalid buffer');
    if (counted) out.push(a.length / (complex ? 2 : 1));
    for (const value of a) out.push(value);
  };
  names.forEach((name, i) => {
    const value = args[i];
    if (name === 'model') {
      const m = /** @type {Model} */ (value);
      out.push(m.d);
      block(m.h, true, true); block(m.jumps, true, true); block(m.rates, true, false);
    } else if (name === 'alpha') {
      const z = /** @type {Complex} */ (value);
      out.push(z.re, z.im);
    } else if (['a', 'b', 'op', 'rho', 'sigma', 'rho0', 'psi', 'psi0', 'h1', 'uniforms'].includes(name)) {
      block(/** @type {RealBuffer} */ (value), i < names.length - 1, name !== 'uniforms');
    } else {
      out.push(/** @type {number} */ (value));
    }
  });
  return out;
}

/** File name of the module that the npm package ships next to this file. */
export const WASM_FILE = 'lindblad.wasm';

/** Read the packaged module: node:fs in Node (file: URL), fetch in a browser.
 * @returns {Promise<ArrayBuffer | ArrayBufferView>}
 */
async function packaged() {
  const url = new URL(WASM_FILE, import.meta.url);
  if (url.protocol === 'file:') {
    // Specifiers in variables keep the type check free of @types/node; the wrapper has no dependency.
    const fsName = 'node:fs/promises', urlName = 'node:url';
    const { readFile } = await import(fsName);
    const { fileURLToPath } = await import(urlName);
    return /** @type {Uint8Array} */ (await readFile(fileURLToPath(url)));
  }
  const response = await fetch(url);
  if (!response.ok) bad(`cannot fetch ${url.href}: ${response.status}`);
  return response.arrayBuffer();
}

/** Instantiate caller-supplied bytes or a compiled module; with no argument, the packaged module.
 * @param {ArrayBuffer | ArrayBufferView | WebAssembly.Module} [given]
 */
export async function load(given) {
  const source = given ?? await packaged();
  /** @type {WebAssembly.Module} */
  let module;
  if (/** @type {unknown} */ (source) instanceof WebAssembly.Module) {
    module = /** @type {WebAssembly.Module} */ (source);
  } else {
    const raw = /** @type {{buffer?: ArrayBuffer, byteOffset?: number, byteLength?: number}} */ (source);
    module = await WebAssembly.compile(/** @type {unknown} */ (source) instanceof ArrayBuffer
      ? /** @type {ArrayBuffer} */ (source)
      : new Uint8Array(/** @type {ArrayBuffer} */ (raw.buffer), raw.byteOffset, raw.byteLength));
  }
  const instantiated = await WebAssembly.instantiate(module);
  const exports = instantiated.exports;
  const memory = /** @type {WebAssembly.Memory} */ (exports['memory']);
  /** @param {string} name @param {...number} args @returns {number} */
  const invoke = (name, ...args) => {
    const fn = /** @type {(...a: number[]) => number} */ (exports[`rm_lindblad_wasm_${name}`]);
    return fn(...args);
  };
  /** @param {number} ptr @param {number} [max] */
  const text = (ptr, max = memory.buffer.byteLength - ptr) => {
    const bytes = new Uint8Array(memory.buffer, ptr, max);
    const end = bytes.indexOf(0);
    return new TextDecoder().decode(bytes.subarray(0, end < 0 ? max : end));
  };
  const version = text(invoke('version'));
  const functionNames = Object.freeze(Array.from({ length: invoke('function_count') },
    (_, i) => text(invoke('function_name', i))));
  /** @param {boolean} single @returns {Functions} */
  const precision = single => {
    /** @param {string} name @param {RealBuffer} args */
    const call = (name, args) => {
      const number = functionNames.indexOf(name);
      if (number < 0) bad(`unknown function: ${name}`);
      if (!Number.isInteger(args.length) || args.length < 0 || args.length > 16777216) bad('invalid argument count');
      // Copy before args(): the caller may supply a view into the module memory.
      const input = Float64Array.from(args);
      const ptr = invoke('args', input.length);
      new Float64Array(memory.buffer, ptr, input.length).set(input);
      const status = invoke(single ? 'call_f32' : 'call', number);
      if (status !== STATUS.OK) {
        const p = invoke('error_ptr');
        const view = new DataView(memory.buffer, p, 208);
        const detail = Object.freeze({ code: view.getInt32(0, true), set: view.getUint32(4, true),
          expected: view.getBigUint64(8, true), found: view.getBigUint64(16, true), index: view.getBigUint64(24, true),
          expected_value: view.getFloat64(32, true), found_value: view.getFloat64(40, true),
          field: text(p + 48, 32), reason: text(p + 80, 128) });
        throw new LindbladError(status, text(invoke('status_name', status)), detail);
      }
      const resultPtr = invoke('result_ptr');
      const length = invoke('result_len');
      return new Float64Array(memory.buffer, resultPtr, length).slice();
    };
    const named = members.map(([member, name, names, shape]) => [member,
      /** @param {...unknown} args */
      (...args) => {
        const out = call(name, pack(names, args));
        if (shape === 'scalar') return out[0];
        if (shape === 'complex') return Object.freeze({ re: out[0], im: out[1] });
        if (shape === 'eigen') {
          const d = /** @type {number} */ (args[0]);
          return Object.freeze({ values: out.slice(0, d), vectors: out.slice(d) });
        }
        if (['steps', 'norm', 'total', 'survival', 'count'].includes(shape)) {
          return Object.freeze({ [shape]: out[0], out: out.slice(1) });
        }
        return out;
      }]);
    return /** @type {Functions} */ (Object.freeze(Object.fromEntries([['call', call], ...named])));
  };
  return Object.freeze({ version, exports, functionNames, f64: precision(false), f32: precision(true) });
}
