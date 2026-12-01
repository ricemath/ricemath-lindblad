# Evolve a density matrix by a propagator, Runge-Kutta 4 or Dormand-Prince

Evolve a density matrix `rho(t)` under the Lindblad master equation (open quantum system, `hbar = 1`) in Rust, with `evolve_exact` (matrix exponential propagator), `evolve_rk4` (classical Runge-Kutta 4, fixed step) or `evolve_adaptive` (Dormand-Prince 5(4), adaptive step).

## Evolve a decaying qubit with all three methods

The qubit starts excited and decays at rate one. The excited population at `t = 1` is `exp(-1)`. The basis is ground then excited.

```rust
use ricemath_lindblad::{Complex, Model, evolve_adaptive, evolve_exact, evolve_rk4};
use std::io::Write;
let z = Complex::<f64>::zero();
let lower = [z, Complex::one(), z, z];
let h = [z; 4];
let model = Model::new(2, &h, &lower, &[1.0])?;
let rho0 = [z, z, z, Complex::one()];
let (mut exact, mut rk4, mut adaptive) = ([z; 4], [z; 4], [z; 4]);
evolve_exact(&model, &rho0, 1.0, &mut exact, &mut [z; 64])?;
evolve_rk4(&model, &rho0, 1.0, 200, &mut rk4, &mut [z; 20])?;
let accepted = evolve_adaptive(&model, &rho0, 1.0, 1e-10, &mut adaptive, &mut [z; 48])?;
let want = (-1.0_f64).exp();
let pops = [exact[3].re, rk4[3].re, adaptive[3].re];
writeln!(std::io::stdout(), "excited population {pops:?}, steps {accepted}")?;
assert!(pops.iter().all(|p| (p - want).abs() < 1e-8));
Ok::<(), Box<dyn core::error::Error>>(())
```

## Choose a method

| Function | Method | Time `t` | Extra input | Output slice | Work slice (entries) |
|---|---|---|---|---|---|
| `evolve_exact` | `exp(S t)` applied to `rho0` | any finite | none | `d*d` | `4 d^4` |
| `evolve_rk4` | Runge-Kutta 4, `steps` equal steps | any finite | `steps` in `1..=1_048_576` | `d*d` | `5 d*d` |
| `evolve_adaptive` | Dormand-Prince 5(4), step control | finite, `>= 0` | `tol` in `[64*epsilon, 1/16]` | `d*d` | `12 d*d` |

`S` is the Liouvillian. `evolve_adaptive` returns the number of accepted steps. Time has units `U^-1` when `H` and rates have units `U`. Use `propagator` to get `exp(S t)` itself.

## Handle errors

Each function returns `Result<_, Error>`. `InvalidInput { name, reason }` names the first bad argument: a wrong `rho0` length, a non-finite entry, a bad `t`, `steps` or `tol`, or a short `out` or `work` slice. `NoValue` means `evolve_exact` overflowed in the exponential, or `evolve_adaptive` reached its limit of 100,000 attempted steps.

## Accuracy

From [the validation report](../validation-report.json). A row bound is `error <= k * epsilon * scale`; the worst error is in units of `epsilon * scale`. These are fixture results, not a uniform accuracy guarantee. `evolve_rk4` is compared with the same RK4 steps in high precision, so the bound covers rounding only; the method error of RK4 depends on `steps`. `evolve_adaptive` is compared with the exact `rho(t)`.

| Function | Rows per type (error rows) | `k` `f32` | `k` `f64` | Worst `f32` | Worst `f64` |
|---|---|---|---|---|---|
| `evolve_exact` | 14 (8) | 16384 | 32768 | 1599.748 | 2775.000 |
| `evolve_rk4` | 17 (9) | 32 | 32 | 1.264 | 2.500 |
| `evolve_adaptive` | 19 (10) | 32768 | 17592186044416 | 3076.383 | 1651601581018.551 |

## Pitfalls

- `tol` controls the local error, not the final error. In `f32` the lower bound `64*epsilon` is coarse: use `f64` for tight tolerances.
- `evolve_rk4` is an approximation: raise `steps` to reduce the method error.
- No function checks that the result keeps trace one or positivity.

## Related

- [Build a Lindblad generator](build-lindblad-generator.md)
- [Compute a matrix exponential](compute-matrix-exponential.md)
- [Solve a steady state](solve-lindblad-steady-state.md)
- Method, input rules and citations: [spec/propagate.yaml](../../spec/propagate.yaml), [spec/rk4.yaml](../../spec/rk4.yaml), [spec/adaptive.yaml](../../spec/adaptive.yaml)
