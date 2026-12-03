# WebAssembly module and JavaScript wrapper

The workspace member `wasm/` (crate `ricemath-lindblad-wasm`, not published) builds a WebAssembly
module with a plain C ABI: no wasm-bindgen and no import. It uses the core crate and the detail
record of the C library `capi/` (see `docs/c-api.md`).

## Status

| Part | Content | Status |
| ---- | ------- | ------ |
| 1 | Module, call exports, calls of 17 functions (numbers 0 to 16) | done |
| 2 | Calls of the other 24 functions (numbers 17 to 40) | done |
| 3 | JavaScript wrapper | open |
| 4 | Gate step: types check and fixture replay | open |
| 5 | This document in full, and the example | open |

## Module ABI

Every float argument and result is an f64. The f32 call rounds each float argument to f32 and gives
the f32 results as f64. An integer wider than 53 bits travels as its bit pattern in an f64 slot
(`f64::from_bits`); the wrapper gives `BigInt` for it. A count or an index is an f64 with an integer
value from 0 to 16777216.

Exports (an address is a 32-bit offset into the linear memory):

| Export | Meaning |
| ------ | ------- |
| `rm_lindblad_wasm_args(count) -> u32` | Set the argument list to `count` zeros; return its address (0 if `count` is above 16777216). Call it again before each call; it can move the list. |
| `rm_lindblad_wasm_call(function) -> i32` | Run the function with f64; return the status. |
| `rm_lindblad_wasm_call_f32(function) -> i32` | Run the function with f32 arguments; return the status. |
| `rm_lindblad_wasm_result_ptr() -> u32`, `rm_lindblad_wasm_result_len() -> u32` | Address and f64 count of the result list. Empty after an error. |
| `rm_lindblad_wasm_error_ptr() -> u32` | Address of the detail record of the last call (layout of `RmLindbladErrorDetail` in `docs/c-api.md`). |
| `rm_lindblad_wasm_function_count() -> u32`, `rm_lindblad_wasm_function_name(function) -> u32` | Number of functions (41) and the address of a name (0 for an unknown number). |
| `rm_lindblad_wasm_status_name(status) -> u32` | Address of the kind name of a status; `bad_call` for 100. |
| `rm_lindblad_wasm_version() -> u32` | Address of the version text. |

Call order: `args(count)`, write the `count` values, `call` or `call_f32`, check the status, read the
result list (`result_ptr`, `result_len`) and, after an error, the detail record. The call ends the
use of earlier addresses of the result list.

Status: 0 for success; the C code of a core error (low byte the kind, the rest the position of the
argument in the C function, see `docs/c-api.md`); 100 (`RM_LINDBLAD_WASM_BAD_CALL`) for a wrong
count, an unknown function number or a list of more than 16777216 values. All function numbers 0 to 40 are implemented.

Record layout: the detail record is `RmLindbladErrorDetail` of the C library (`code` at 0, `set` at
4, `expected` at 8, `found` at 16, `index` at 24, `expected_value` at 32, `found_value` at 40,
`field` at 48, `reason` at 80). After a call with status 100 only `code` and `reason` are set.

Argument layout: the arguments in the order of the Rust function. A slice that has another argument
after it has a count in front of it (a complex slice counts complex numbers); a slice at the end is
the rest of the list. A complex number is two f64 (`re`, `im`). A model is `d`, then `h`, `jumps`
and `rates` each as a count and the values. The result list is the return value (a complex number is
`re`, `im`), then the buffers in the order of the parameters; a failed call has an empty list.

| No. | Function | Arguments | Result |
| --- | -------- | --------- | ------ |
| 0 | `complex_expm` | `n`, count, `a`, `t` | `out` (n² complex) |
| 1 | `lindblad_rhs` | model, `rho` | `out` (d² complex) |
| 2 | `liouvillian` | model | `out` (d⁴ complex) |
| 3 | `effective_hamiltonian` | model | `out` (d² complex) |
| 4 | `evolve_adaptive` | model, count, `rho0`, `t`, `tol` | steps, `out` (d² complex) |
| 5 | `normalize_ket` | `d`, `psi` | norm, `out` (d complex) |
| 6 | `jump_probabilities` | model, `psi` | total, rates (one per jump) |
| 7 | `apply_jump` | model, `which`, `psi` | `out` (d complex) |
| 8 | `expectation` | `d`, count, `op`, `rho` | `re`, `im` |
| 9 | `trace_of` | `d`, `a` | `re`, `im` |
| 10 | `hermiticity_defect` | `d`, `a` | value |
| 11 | `purity_of` | `d`, `rho` | value |
| 12 | `hermitian_eigenvalues` | `d`, `a` | d values |
| 13 | `von_neumann_entropy` | `d`, `rho` | value |
| 14 | `trace_distance` | `d`, count, `rho`, `sigma` | value |
| 15 | `hermitian_eigensystem` | `d`, `a` | d values, d² complex vectors (columns) |
| 16 | `state_fidelity` | `d`, count, `rho`, `sigma` | value |
| 17 | `destroy` | `d` | d² complex |
| 18 | `create` | `d` | d² complex |
| 19 | `number_operator` | `d` | d² complex |
| 20 | `thermal_state` | `d`, `nbar` | d² complex |
| 21 | `coherent_ket` | `d`, `alpha.re`, `alpha.im` | d complex |
| 22 | `spin_z` | `d` | d² complex |
| 23 | `spin_raise` | `d` | d² complex |
| 24 | `spin_lower` | `d` | d² complex |
| 25 | `spin_x` | `d` | d² complex |
| 26 | `spin_y` | `d` | d² complex |
| 27 | `propagator` | model, `t` | d⁴ complex |
| 28 | `evolve_exact` | model, count, `rho0`, `t` | d² complex |
| 29 | `two_time_correlation` | model, count, `a`, count, `b`, count, `rho`, `tau` | `re`, `im` |
| 30 | `correlation_series` | model, count, `a`, count, `b`, count, `rho`, `dtau`, samples | samples complex |
| 31 | `evolve_rk4` | model, count, `rho0`, `t`, `steps` | d² complex |
| 32 | `evolve_rk4_driven` | model, count, `h1`, `omega`, count, `rho0`, `t`, `steps` | d² complex |
| 33 | `steady_state` | model | d² complex |
| 34 | `no_jump_evolve` | model, count, `psi`, `t` | survival probability, d complex |
| 35 | `jump_trajectory` | model, count, `psi0`, `t`, `uniforms` | jump count, d complex |
| 36 | `qubit_relaxation` | `gamma1`, `gamma_phi`, `omega`, count, `rho0`, `t` | 4 complex |
| 37 | `driven_qubit_steady_state` | `omega_rabi`, `detuning`, `gamma1`, `gamma_phi` | 4 complex |
| 38 | `qubit_thermal_relaxation` | `gamma1`, `nbar`, `gamma_phi`, `omega`, count, `rho0`, `t` | 4 complex |
| 39 | `bloch_vector` | `rho` | 3 real values (x, y, z) |
| 40 | `bloch_state` | `x`, `y`, `z` | 4 complex |

Work buffers (`work`) and buffer lengths are not arguments; the module sizes them from `d`.
For `correlation_series`, `samples` is an integer count from 0 to 16777216; the core rejects zero.
The delays are 0, `dtau`, …, `(samples - 1) dtau`. The final `uniforms` list is real.
