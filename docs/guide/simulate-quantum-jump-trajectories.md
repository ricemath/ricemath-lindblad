# Simulate quantum jump trajectories (Monte Carlo wave functions)

Simulate a quantum jump trajectory (Monte Carlo wave function, stochastic wave function) of an open quantum system in Rust, with `jump_trajectory`, and compute the no-jump survival probability with `no_jump_evolve`. The crate has no random number generator: you supply the uniform random numbers.

## Run one trajectory of a decaying qubit

The qubit starts excited and decays at rate one. `no_jump_evolve` returns the survival probability `exp(-1)` at `t = 1`. With all uniforms `0.5` the qubit jumps once to the ground state.

```rust
use ricemath_lindblad::{Complex, Model, jump_trajectory, no_jump_evolve};
use std::io::Write;
let z = Complex::<f64>::zero();
let lower = [z, Complex::one(), z, z];
let h = [z; 4];
let model = Model::new(2, &h, &lower, &[1.0])?;
let psi0 = [z, Complex::one()];
let mut phi = [z; 2];
let survival = no_jump_evolve(&model, &psi0, 1.0, &mut phi, &mut [z; 20])?;
let mut psi = [z; 2];
let uniforms = [0.5, 0.5, 0.5, 0.5];
let jumps = jump_trajectory(&model, &psi0, 1.0, &uniforms, &mut psi, &mut [z; 20])?;
writeln!(std::io::stdout(), "survival {survival}, jumps {jumps}")?;
assert!((survival - (-1.0_f64).exp()).abs() < 1e-12);
assert_eq!(jumps, 1);
assert!((psi[0].re - 1.0).abs() < 1e-12 && psi[1].re.abs() < 1e-12);
Ok::<(), Box<dyn core::error::Error>>(())
```

## Inputs

| Name | Unit | Valid range | Outside the range |
|---|---|---|---|
| `psi`, `psi0` | dimensionless | `d` finite entries; `psi0` not zero | `InvalidInput`; `NoValue` for zero |
| `t` | `U^-1` | finite, `>= 0` | `InvalidInput` `t` |
| `uniforms` | dimensionless | each finite, strictly between 0 and 1 | `InvalidInput` `uniforms` |
| `out` | dimensionless | at least `d` entries | `InvalidInput` `out` |
| `work` | none | `jump_trajectory`: at least `5 d*d`; `no_jump_evolve`: at least `4 d*d` | `InvalidInput` `work` |

Each waiting time takes one uniform and each jump takes one more. `jump_trajectory` returns the number of jumps and writes the normalized final ket. The average of `|psi><psi|` over many trajectories approaches `rho(t)`; you do the averaging.

## Handle errors

`NoValue` means the uniforms ran out, a ket became zero, the limit of 4096 jumps was reached, or the exponential failed. Supply more uniforms and retry.

## Accuracy

From [the validation report](../validation-report.json). The results are for fixed uniforms, so they test the arithmetic, not statistics.

| Function | Rows per type (error rows) | `k` `f32` | `k` `f64` | Worst `f32` | Worst `f64` |
|---|---|---|---|---|---|
| `no_jump_evolve` | 14 (8) | 32 | 32 | 1.673 | 2.000 |
| `jump_trajectory` | 18 (12) | 256 | 128 | 30.633 | 12.531 |

## Pitfalls

- `jump_probabilities` returns channel rates, not probabilities, despite its name.
- A single trajectory is not a density matrix. Average many trajectories with independent uniforms.
- `no_jump_evolve` returns the survival probability only for an initially normalized ket.

## Related

- [Build a Lindblad generator](build-lindblad-generator.md)
- [Evolve a density matrix](evolve-density-matrix.md)
- Method, input rules and citations: [spec/jumps.yaml](../../spec/jumps.yaml), [spec/trajectory.yaml](../../spec/trajectory.yaml)
