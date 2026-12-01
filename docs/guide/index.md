# Guide: how to solve the Lindblad master equation with ricemath-lindblad

Each page answers one task with a runnable Rust example, input ranges, errors and accuracy.

## Pages

- [Build a Lindblad generator, Liouvillian and effective Hamiltonian](build-lindblad-generator.md): build the right-hand side, the superoperator and `H_eff` from `H` and jump operators.
- [Build ladder operators, thermal states and coherent states](build-oscillator-states.md): build `a`, `a†`, the number operator, thermal and coherent states in a truncated Fock basis.
- [Compute expectation values, purity and Hermiticity defect](compute-expectation-values.md): compute `Tr(A rho)`, `Tr(rho^2)`, the trace and the Hermiticity defect.
- [Compute a complex matrix exponential by scaling and squaring](compute-matrix-exponential.md): compute `exp(t A)` for a complex matrix.
- [Evolve a density matrix by a propagator, RK4 or Dormand-Prince](evolve-density-matrix.md): compute `rho(t)` with three methods.
- [Solve a steady state by Gaussian elimination](solve-lindblad-steady-state.md): find the stationary `rho` with trace one.
- [Compute qubit relaxation and optical Bloch steady states](compute-qubit-relaxation.md): closed forms for T1, T2 decay and a driven two-level atom.
- [Simulate quantum jump trajectories (Monte Carlo wave functions)](simulate-quantum-jump-trajectories.md): run one trajectory with your own uniforms.

## Which function do I need?

| Question or synonym | Function | Page |
|---|---|---|
| Right-hand side of the master equation, `d rho/dt` | `lindblad_rhs` | [generator](build-lindblad-generator.md) |
| Liouvillian, superoperator, vectorized generator | `liouvillian` | [generator](build-lindblad-generator.md) |
| Non-Hermitian Hamiltonian, effective Hamiltonian | `effective_hamiltonian` | [generator](build-lindblad-generator.md) |
| Annihilation, creation, lowering, raising, number operator | `destroy`, `create`, `number_operator` | [oscillator states](build-oscillator-states.md) |
| Thermal state, Gibbs state, Bose-Einstein occupation | `thermal_state` | [oscillator states](build-oscillator-states.md) |
| Coherent state, displaced vacuum | `coherent_ket` | [oscillator states](build-oscillator-states.md) |
| Expectation value, population, `Tr(A rho)` | `expectation` | [expectation values](compute-expectation-values.md) |
| Trace, purity, Hermiticity check | `trace_of`, `purity_of`, `hermiticity_defect` | [expectation values](compute-expectation-values.md) |
| Matrix exponential, `expm`, `exp(t A)` | `complex_expm` | [matrix exponential](compute-matrix-exponential.md) |
| Propagator `exp(S t)` | `propagator` | [evolve](evolve-density-matrix.md) |
| Time evolution, `rho(t)`, exact solution | `evolve_exact` | [evolve](evolve-density-matrix.md) |
| Runge-Kutta 4, RK4, fixed step | `evolve_rk4` | [evolve](evolve-density-matrix.md) |
| Dormand-Prince, adaptive step, RK45 | `evolve_adaptive` | [evolve](evolve-density-matrix.md) |
| Steady state, stationary state, NESS | `steady_state` | [steady state](solve-lindblad-steady-state.md) |
| T1, T2, dephasing, spontaneous decay of a qubit | `qubit_relaxation` | [qubit relaxation](compute-qubit-relaxation.md) |
| Optical Bloch equations, driven two-level atom, resonance fluorescence | `driven_qubit_steady_state` | [qubit relaxation](compute-qubit-relaxation.md) |
| Quantum jumps, Monte Carlo wave function, stochastic wave function | `jump_trajectory` | [trajectories](simulate-quantum-jump-trajectories.md) |
| Survival probability, no-jump evolution | `no_jump_evolve` | [trajectories](simulate-quantum-jump-trajectories.md) |
| Jump rates, jump operator applied to a ket, normalize a ket | `jump_probabilities`, `apply_jump`, `normalize_ket` | [trajectories](simulate-quantum-jump-trajectories.md) |

## Pages still to write

None. Every task group in the [README](../../README.md) has a page.
