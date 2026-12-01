# Solve a Lindblad steady state by Gaussian elimination

Find the steady state (stationary density matrix) of the Lindblad master equation in Rust: the `rho` with `L(rho) = 0` and `Tr rho = 1`, solved by Gaussian elimination with partial pivoting on the Liouvillian.

## Solve a driven, damped qubit

On resonance with Rabi frequency 1 and decay rate 1 (both in rad per microsecond and per microsecond), `H = (Omega/2) sigma_x` and the excited population is 1/3.

```rust
use ricemath_lindblad::{Complex, Model, steady_state};
use std::io::Write;
let z = Complex::<f64>::zero();
let half = Complex::real(0.5);
let h = [z, half, half, z];
let lower = [z, Complex::one(), z, z];
let rates = [1.0];
let model = Model::new(2, &h, &lower, &rates)?;
let (mut rho, mut work) = ([z; 4], [z; 20]);
steady_state(&model, &mut rho, &mut work)?;
let [ground, .., excited] = rho;
let (pg, pe) = (ground.re, excited.re);
writeln!(std::io::stdout(), "rho_gg = {pg}, rho_ee = {pe}")?;
assert!((excited.re - 1.0 / 3.0).abs() < 1e-14);
assert!((ground.re + excited.re - 1.0).abs() < 1e-14);
Ok::<(), Box<dyn core::error::Error>>(())
```

## Inputs

| Name | Unit | Valid range | Outside the range |
|---|---|---|---|
| `model` | `H`, rates in `U` | checked by `Model::new`: `d` in `1..=16`, Hermitian `H`, rates `>= 0` | `Model::new` errors |
| `out` | dimensionless | at least `d*d` entries | `InvalidInput` `out` |
| `work` | scratch | at least `d^4 + d*d` entries | `InvalidInput` `work` |

The output is a row-major `d x d` matrix.

## Handle errors

`steady_state` returns `Result<(), Error>`.
`Error::NoValue` means that a pivot was at or below `d*d * eps * max(abs(re) + abs(im))`:
the steady state is not unique, or this float type cannot resolve it.
Pure dephasing and closed systems are examples with no unique steady state.
Add the missing physical decay channel, or use `f64`.

## Accuracy

From [the validation report](../validation-report.json). A row bound is `error <= k * epsilon * scale`; the worst error is in units of `epsilon * scale`.

| Type | Rows (error rows) | `k` | Worst error |
|---|---|---|---|
| `f32` | 18 (8) | 32 | 0.512 |
| `f64` | 18 (8) | 32 | 1.250 |

These are fixture results, not a uniform physical accuracy guarantee.

## Pitfalls

- Rates that differ by many orders of magnitude can fall below the pivot threshold in `f32`.
- The Rabi frequency appears in `H` as `Omega/2`; do not omit the factor of one half.
- `H` and the rates must share one unit system.
- The result is not checked for positivity. Check it with `purity_of` or `hermiticity_defect`.
- The work slice grows as `d^4`: for `d = 16` it needs 65,792 complex entries.
- `driven_qubit_steady_state` gives the closed form for one driven qubit.

## Related

- [Build a Lindblad generator](build-lindblad-generator.md)
- [Evolve a density matrix](evolve-density-matrix.md)
- [Compute expectation values](compute-expectation-values.md)
- Method, input rules and citations: [spec/steady.yaml](../../spec/steady.yaml)
