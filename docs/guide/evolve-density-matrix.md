# Evolve a density matrix by a propagator, RK4 or Dormand-Prince

Solve the Lindblad master equation for `rho(t)` in Rust by the exact propagator `exp(S t)`, by fixed-step Runge-Kutta 4 (RK4) or by the adaptive Dormand-Prince 5(4) (RK45) method.

## Evolve a decaying qubit three ways

Decay rate 1 per microsecond, time 1 microsecond. The excited population is `exp(-1)`.

```rust
use ricemath_lindblad::{Complex, Model, evolve_adaptive, evolve_exact, evolve_rk4};
use std::io::Write;
let z = Complex::<f64>::zero();
let h = [z; 4];
let lower = [z, Complex::one(), z, z];
let rates = [1.0];
let model = Model::new(2, &h, &lower, &rates)?;
let rho0 = [z, z, z, Complex::one()];
let (mut exact, mut fixed, mut adaptive) = ([z; 4], [z; 4], [z; 4]);
evolve_exact(&model, &rho0, 1.0, &mut exact, &mut [z; 64])?;
evolve_rk4(&model, &rho0, 1.0, 64, &mut fixed, &mut [z; 20])?;
let accepted = evolve_adaptive(&model, &rho0, 1.0, 1e-10, &mut adaptive, &mut [z; 48])?;
let ([.., e], [.., f], [.., g]) = (exact, fixed, adaptive);
let (a, b, c) = (e.re, f.re, g.re);
writeln!(std::io::stdout(), "exact {a}, RK4 {b}, RK45 {c}")?;
writeln!(std::io::stdout(), "accepted steps: {accepted}")?;
let expected = (-1.0_f64).exp();
assert!((e.re - expected).abs() < 1e-12);
assert!((f.re - expected).abs() < 1e-8 && (g.re - expected).abs() < 1e-8);
Ok::<(), Box<dyn core::error::Error>>(())
```

## Choose a method

`evolve_exact` uses the matrix exponential. `evolve_rk4` has a fixed cost. `evolve_adaptive` chooses step sizes from `tol`.
`propagator` writes `exp(S t)` itself (`d^4` output, `3*d^4` work).

## Inputs

| Name | Unit | Valid range | Outside the range |
|---|---|---|---|
| `model` | `H`, rates in `U` | checked by `Model::new`; `d <= 16` | `Model::new` errors |
| `rho0` | dimensionless | exactly `d*d` finite entries | `InvalidInput` `rho0` |
| `t` | `U^-1` | finite; `>= 0` for `evolve_adaptive` | `InvalidInput` `t` |
| `steps` | count | `1..=1_048_576` | `InvalidInput` `steps` |
| `tol` | dimensionless | `[64*epsilon, 1/16]` | `InvalidInput` `tol` |
| `out` | result | `d*d` entries | `InvalidInput` `out` |
| `work` | scratch | `4*d^4` exact; `5*d*d` RK4; `12*d*d` adaptive | `InvalidInput` `work` |

## Handle errors

`Error::InvalidInput { name, reason }` names the first bad argument.
`Error::NoValue` means that the exponential overflowed (`evolve_exact`, `propagator`) or that `evolve_adaptive` reached 100,000 attempted steps.

## Accuracy

From [the validation report](../validation-report.json). A row bound is `error <= k * epsilon * scale`; the worst error is in units of `epsilon * scale`.

| Function | Rows per type (error rows) | `k` (`f32` / `f64`) | Worst `f32` | Worst `f64` |
|---|---|---|---|---|
| `propagator` | 13 (7) | 64 / 32 | 5.473 | 2.500 |
| `evolve_exact` | 14 (8) | 16384 / 32768 | 1599.748 | 2775.000 |
| `evolve_rk4` | 17 (9) | 32 / 32 | 1.264 | 2.500 |
| `evolve_adaptive` | 19 (10) | 32768 / 17592186044416 | 3076.383 | 1651601581018.551 |

The RK4 numbers compare with the discrete RK4 method: they exclude time-discretization error.
The adaptive numbers compare with exact evolution at the supplied tolerance, so they are large in units of `epsilon`.

## Pitfalls

- Too few RK4 steps give an inaccurate or unstable result with no error. Double `steps` and compare.
- `tol` controls the local error of a step, not the error at time `t`.
- The smallest `tol` depends on the float type: `64*epsilon` is much larger for `f32`.
- `rho0` is not checked for Hermiticity, positivity or trace one; check the output with the observation functions.
- Times and rates must use matching units.

## Related

- [Build a Lindblad generator](build-lindblad-generator.md)
- [Compute expectation values](compute-expectation-values.md)
- [Compute a matrix exponential](compute-matrix-exponential.md)
- Specs: [propagate](../../spec/propagate.yaml), [rk4](../../spec/rk4.yaml), [adaptive](../../spec/adaptive.yaml)
