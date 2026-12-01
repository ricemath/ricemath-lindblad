# Compute qubit relaxation (T1, T2) and optical Bloch steady states

Compute the time evolution of a two-level system (qubit) with energy relaxation rate `gamma1` (`1/T1`) and pure dephasing rate `gamma_phi`, and the steady state of a driven two-level atom (optical Bloch equations), in closed form in Rust.

## Compute the decay of an excited qubit

The basis is ground then excited. With `gamma1 = 1`, no dephasing and no detuning, the excited population at `t = 1` is `exp(-1)`.

```rust
use ricemath_lindblad::{Complex, qubit_relaxation};
use std::io::Write;
let z = Complex::<f64>::zero();
let rho0 = [z, z, z, Complex::one()];
let mut rho = [z; 4];
qubit_relaxation(1.0, 0.0, 0.0, &rho0, 1.0, &mut rho)?;
let pe = rho[3].re;
writeln!(std::io::stdout(), "excited population {pe}")?;
assert!((pe - (-1.0_f64).exp()).abs() < 1e-14);
Ok::<(), Box<dyn core::error::Error>>(())
```

## Model and inputs

The model of `qubit_relaxation` is `H = (omega/2) sigma_z`, a jump `sigma_-` at rate `gamma1` and a jump `sigma_z` at rate `gamma_phi/2`. The coherence decays at `gamma2 = gamma1/2 + gamma_phi`. `driven_qubit_steady_state(omega_rabi, detuning, gamma1, gamma_phi, out)` uses `H = (detuning/2) sigma_z + (omega_rabi/2) sigma_x` with the same jumps.

| Name | Unit | Valid range | Outside the range |
|---|---|---|---|
| `gamma1`, `gamma_phi` | `U` | finite, `>= 0` | `InvalidInput` |
| `gamma1` (steady state) | `U` | finite, `> 0` | `InvalidInput` `gamma1` |
| `omega`, `omega_rabi`, `detuning` | `U` | finite | `InvalidInput` |
| `rho0` | dimensionless | Hermitian 2 x 2, finite | `InvalidInput` `rho0` |
| `t` | `U^-1` | finite, `>= 0` | `InvalidInput` `t` |
| `out` | dimensionless | at least 4 entries | `InvalidInput` `out` |

`U` is the inverse-time unit of your problem. Neither function needs a work slice.

## Handle errors

Each function returns `Result<(), Error>`. `InvalidInput { name, reason }` names the first bad argument, in argument order.

## Accuracy

From [the validation report](../validation-report.json): the error bound is `k = 32` for both functions and both types. The worst error in units of `epsilon * scale` is below.

| Function | Rows per type (error rows) | Worst `f32` | Worst `f64` |
|---|---|---|---|
| `qubit_relaxation` | 13 (5) | 0.288 | 0.125 |
| `driven_qubit_steady_state` | 12 (4) | 0.205 | 0.500 |

## Pitfalls

- `gamma_phi` is the pure dephasing rate, not `1/T2`. Use `gamma_phi = 1/T2 - 1/(2 T1)`.
- `driven_qubit_steady_state` needs `gamma1 > 0`; with `gamma1 = 0` use [steady_state](solve-lindblad-steady-state.md) and check for `NoValue`.
- `rho0` must be Hermitian within the specified rounding bound.

## Related

- [Evolve a density matrix](evolve-density-matrix.md)
- [Solve a steady state](solve-lindblad-steady-state.md)
- Method, input rules and citations: [spec/qubit.yaml](../../spec/qubit.yaml)
