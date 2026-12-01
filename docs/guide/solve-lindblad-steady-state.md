# Solve a Lindblad steady state by Gaussian elimination

Find the steady state `rho_ss` of a Lindblad master equation (the stationary density matrix with `S vec(rho) = 0` and `Tr rho = 1`, also called the nonequilibrium steady state) in Rust, with `steady_state`.

## Find the steady state of a resonantly driven, decaying qubit

The qubit has `H = (1/2) sigma_x` and decays at rate one. The result is compared with the closed form of `driven_qubit_steady_state`. The excited population is `1/3`.

```rust
use ricemath_lindblad::{Complex, Model, driven_qubit_steady_state, steady_state};
use std::io::Write;
let z = Complex::<f64>::zero();
let half = Complex::real(0.5);
let h = [z, half, half, z];
let lower = [z, Complex::one(), z, z];
let model = Model::new(2, &h, &lower, &[1.0])?;
let (mut rho, mut closed) = ([z; 4], [z; 4]);
steady_state(&model, &mut rho, &mut [z; 20])?;
driven_qubit_steady_state(1.0, 0.0, 1.0, 0.0, &mut closed)?;
let pe = rho[3].re;
writeln!(std::io::stdout(), "excited population {pe}")?;
assert!((rho[0].re + rho[3].re - 1.0).abs() < 1e-12);
assert!(
    rho.iter()
        .zip(closed.iter())
        .all(|(a, b)| (a.re - b.re).abs() < 1e-12 && (a.im - b.im).abs() < 1e-12)
);
Ok::<(), Box<dyn core::error::Error>>(())
```

## Inputs

| Name | Unit | Valid range | Outside the range |
|---|---|---|---|
| `model` | `H`, rates: `U` | as `Model::new`, `d` in `1..=16` | `InvalidInput` from `Model::new` |
| `out` | dimensionless | at least `d*d` entries | `InvalidInput` `out` |
| `work` | none | at least `d^4 + d*d` entries | `InvalidInput` `work` |

The function writes the trace-one `rho` into `out`. The method is Gaussian elimination with partial pivoting on the Liouvillian with one row replaced by the trace condition.

## Handle errors

`NoValue` means the pivot is singular or numerically tiny. This happens when the steady state is not unique, for example pure dephasing, where every diagonal state is steady.

## Accuracy

From [the validation report](../validation-report.json): 18 rows per type, 8 with an error bound `k = 32`. The worst error is 0.512 `epsilon * scale` for `f32` and 1.250 for `f64`. These are fixture results, not a uniform accuracy guarantee.

## Pitfalls

- A system with several steady states gives `NoValue`, not one of them.
- The work slice grows with `d^4`: `d = 16` needs 65,792 entries.
- Do not use a time-propagation result as a steady state unless it has converged.

## Related

- [Evolve a density matrix](evolve-density-matrix.md)
- [Compute qubit relaxation and optical Bloch steady states](compute-qubit-relaxation.md)
- Method, input rules and citations: [spec/steady.yaml](../../spec/steady.yaml)
