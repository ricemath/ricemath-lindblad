# Build a Lindblad generator, Liouvillian and effective Hamiltonian

Compute the right side of the Lindblad (GKSL) master equation `d rho/dt`, its Liouvillian superoperator matrix and the effective non-Hermitian Hamiltonian in Rust, with `hbar = 1`.
`d rho/dt = -i [H, rho] + sum_k gamma_k (L_k rho L_k† - (1/2){L_k† L_k, rho})` (Lindblad; Gorini, Kossakowski and Sudarshan).

## Compute all three for a decaying qubit

The basis is ground then excited. The decay rate is 2 per microsecond, so every result is per microsecond.

```rust
use ricemath_lindblad::{Complex, Model, effective_hamiltonian, lindblad_rhs, liouvillian};
use std::io::Write;
let z = Complex::<f64>::zero();
let h = [z; 4];
let lower = [z, Complex::one(), z, z];
let rates = [2.0];
let model = Model::new(2, &h, &lower, &rates)?;
let excited = [z, z, z, Complex::one()];
let (mut drho, mut s, mut heff) = ([z; 4], [z; 16], [z; 4]);
lindblad_rhs(&model, &excited, &mut drho, &mut [z; 8])?;
liouvillian(&model, &mut s, &mut [z; 4])?;
effective_hamiltonian(&model, &mut heff)?;
let [gg, _, _, ee] = drho;
let [.., s_last] = s;
let [.., h_ee] = heff;
let (dg, de, s15, he) = (gg.re, ee.re, s_last.re, h_ee.im);
writeln!(std::io::stdout(), "d rho/dt: gg {dg}, ee {de}")?;
writeln!(std::io::stdout(), "S[15] {s15}, Im H_eff {he}")?;
assert!((gg.re - 2.0).abs() < 1e-15 && (ee.re + 2.0).abs() < 1e-15);
assert!((s_last.re + 2.0).abs() < 1e-15 && (h_ee.im + 1.0).abs() < 1e-15);
Ok::<(), Box<dyn core::error::Error>>(())
```

## Inputs

`U` is your inverse-time unit. Matrices are row-major. `Model::new` checks the model once.

| Name | Unit | Valid range | Outside the range |
|---|---|---|---|
| `d` | levels | `1..=16` (`MAX_DIM`) | `InvalidInput` `d` |
| `h` | `U` | `d*d` finite entries, Hermitian within `64 eps` times the largest part | `InvalidInput` `h` |
| `jumps` | dimensionless | `rates.len()*d*d` finite entries | `InvalidInput` `jumps` |
| `rates` | `U` | finite, `>= 0`; empty means a closed system | `InvalidInput` `rates` |
| `rho` | dimensionless | `d*d` finite entries; any complex matrix | `InvalidInput` `rho` |
| `out` | result | `d*d` entries; `d^4` for `liouvillian` | `InvalidInput` `out` |
| `work` | scratch | `2*d*d` for `lindblad_rhs`; `d*d` for `liouvillian` | `InvalidInput` `work` |

## Handle errors

All three return `Result<(), Error>`. `Error::InvalidInput { name, reason }` names the first bad argument.
Use `?`, or match on `name` to report which input to fix.

## Accuracy

From [the validation report](../validation-report.json). A row bound is `error <= k * epsilon * scale`; the worst error is in units of `epsilon * scale`.

| Function | Rows per type (error rows) | `k` | Worst `f32` | Worst `f64` |
|---|---|---|---|---|
| `lindblad_rhs` | 23 (8) | 32 | 0.318 | 0.144 |
| `liouvillian` | 16 (6) | 32 | 0.343 | 0.128 |
| `effective_hamiltonian` | 18 (6) | 32 | 0.116 | 0.201 |

These are fixture results, not a uniform physical accuracy guarantee.

## Pitfalls

- `H`, rates and time must share one unit system. A frequency in hertz is not an angular frequency: multiply by `2 pi` yourself.
- Do not put `sqrt(gamma)` inside `L` and also pass `gamma` as the rate.
- Only the lower triangle and the real diagonal of `H` are read.
- The Liouvillian uses row-major vectorization: `vec(rho)[i*d + j] = rho[i][j]`.
- `jumps` holds the operators one `d*d` block after another, in the order of `rates`.

## Related

- [Evolve a density matrix](evolve-density-matrix.md)
- [Solve a steady state](solve-lindblad-steady-state.md)
- [Build ladder operators and oscillator states](build-oscillator-states.md)
- Method, input rules and citations: [spec/generator.yaml](../../spec/generator.yaml)
