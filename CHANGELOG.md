# Changelog

## Unreleased

- `python/`: unpublished ctypes package, equal-bit fixture and thread tests, and a checked example in [docs/python.md](docs/python.md).
- `wasm/`: unpublished WebAssembly module and private JavaScript wrapper, with 41 operations in both precisions, fixture replay and a checked Node example in [docs/wasm.md](docs/wasm.md).
- `capi/`: unpublished C library with 85 functions, caller-owned error details, replay and thread tests, and a checked C99 example in [docs/c-api.md](docs/c-api.md).

## 0.1.0

- Repository foundation: shared API, checked `Model`, offline gate, licences and lint standard v1.
- `generator`: Lindblad right side, Liouvillian matrix and effective Hamiltonian.
- `operators`: `destroy`, `create`, `number_operator`, `thermal_state`, `coherent_ket`.
- `observe`: `expectation`, `trace_of`, `hermiticity_defect`, `purity_of`.
- `expm`: `complex_expm`.
- `rk4`: `evolve_rk4`.
- `adaptive`: `evolve_adaptive`.
- `steady`: `steady_state`.
- `qubit`: `qubit_relaxation`, `driven_qubit_steady_state`.
- `jumps`: `normalize_ket`, `jump_probabilities`, `apply_jump`.
- `propagate`: `propagator`, `evolve_exact`.
- `trajectory`: `no_jump_evolve`, `jump_trajectory`.
- Validation report covers all 25 public functions with route O agreement measurements and route X checks.
