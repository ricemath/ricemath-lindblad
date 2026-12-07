import { load } from "../../wasm/js/lindblad.js";
import { setEngine, setErrorFactory } from "./engine.ts";
import * as f from "./functions.ts";

declare const Office: { onReady(callback: () => Promise<void>): void };
declare const CustomFunctions: {
  associate(id: string, implementation: (typeof f)[keyof typeof f]): void;
  Error: new (code: string, message: string) => Error;
  ErrorCode: { invalidNumber: string; notAvailable: string; invalidValue: string };
};

export const associations = {
  COMPLEX_EXPM: f.complex_expm,
  LINDBLAD_RHS: f.lindblad_rhs,
  LIOUVILLIAN: f.liouvillian,
  EFFECTIVE_HAMILTONIAN: f.effective_hamiltonian,
  EVOLVE_ADAPTIVE: f.evolve_adaptive,
  NORMALIZE_KET: f.normalize_ket,
  JUMP_PROBABILITIES: f.jump_probabilities,
  APPLY_JUMP: f.apply_jump,
  EXPECTATION: f.expectation,
  TRACE_OF: f.trace_of,
  HERMITICITY_DEFECT: f.hermiticity_defect,
  PURITY_OF: f.purity_of,
  HERMITIAN_EIGENVALUES: f.hermitian_eigenvalues,
  VON_NEUMANN_ENTROPY: f.von_neumann_entropy,
  TRACE_DISTANCE: f.trace_distance,
  STATE_FIDELITY: f.state_fidelity,
  HERMITIAN_EIGENSYSTEM: f.hermitian_eigensystem,
  DESTROY: f.destroy,
  CREATE: f.create,
  NUMBER_OPERATOR: f.number_operator,
  SPIN_Z: f.spin_z,
  THERMAL_STATE: f.thermal_state,
  COHERENT_KET: f.coherent_ket,
  SPIN_RAISE: f.spin_raise,
  SPIN_LOWER: f.spin_lower,
  SPIN_X: f.spin_x,
  SPIN_Y: f.spin_y,
  PROPAGATOR: f.propagator,
  EVOLVE_EXACT: f.evolve_exact,
  TWO_TIME_CORRELATION: f.two_time_correlation,
  CORRELATION_SERIES: f.correlation_series,
  EVOLVE_RK4: f.evolve_rk4,
  EVOLVE_RK4_DRIVEN: f.evolve_rk4_driven,
  STEADY_STATE: f.steady_state,
  NO_JUMP_EVOLVE: f.no_jump_evolve,
  JUMP_TRAJECTORY: f.jump_trajectory,
  QUBIT_RELAXATION: f.qubit_relaxation,
  DRIVEN_QUBIT_STEADY_STATE: f.driven_qubit_steady_state,
  QUBIT_THERMAL_RELAXATION: f.qubit_thermal_relaxation,
  BLOCH_VECTOR: f.bloch_vector,
  BLOCH_STATE: f.bloch_state,
};

Office.onReady(async (): Promise<void> => {
  const response = await fetch(new URL("./ricemath_lindblad_wasm.wasm", import.meta.url));
  if (!response.ok) throw new Error(`Wasm fetch failed: ${String(response.status)}`);
  setEngine(await load(await response.arrayBuffer()));
  setErrorFactory((code, message): Error => {
    const codes = {
      "#NUM!": CustomFunctions.ErrorCode.invalidNumber,
      "#N/A": CustomFunctions.ErrorCode.notAvailable,
      "#VALUE!": CustomFunctions.ErrorCode.invalidValue,
    };
    return new CustomFunctions.Error(codes[code], message);
  });
  for (const [id, implementation] of Object.entries(associations)) {
    CustomFunctions.associate(id, implementation);
  }
});
