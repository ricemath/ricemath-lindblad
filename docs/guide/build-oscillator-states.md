# Build ladder operators, thermal states and coherent states

Build the annihilation (lowering) and creation (raising) operators, the number operator, a thermal density matrix and a coherent state ket of a harmonic oscillator truncated to the Fock states `|0>` to `|d-1>`, in Rust.

## Build operators and states on a truncated Fock basis

All results are dimensionless. `nbar` is the thermal occupation parameter and `alpha` the complex coherent amplitude.

```rust
use ricemath_lindblad::{
    Complex, coherent_ket, create, destroy, number_operator, thermal_state,
};
use std::io::Write;
let z = Complex::<f64>::zero();
let (mut a, mut adag, mut n) = ([z; 16], [z; 16], [z; 16]);
destroy(4, &mut a)?;
create(4, &mut adag)?;
number_operator(4, &mut n)?;
let mut rho = [z; 16];
thermal_state(4, 0.5, &mut rho)?;
let mut ket = [z; 4];
coherent_ket(4, Complex::new(0.5, 0.0), &mut ket)?;
let [p0, ..] = rho;
let [c0, c1, ..] = ket;
let norm: f64 = ket.iter().map(|c| c.norm_sqr()).sum();
writeln!(std::io::stdout(), "thermal p0 = {}", p0.re)?;
let ratio = c1.re / c0.re;
writeln!(std::io::stdout(), "c1/c0 = {ratio}, norm = {norm}")?;
assert!(a.get(1).is_some_and(|v| (v.re - 1.0).abs() < 1e-15));
assert!(adag.get(4).is_some_and(|v| (v.re - 1.0).abs() < 1e-15));
assert!(n.get(15).is_some_and(|v| (v.re - 3.0).abs() < 1e-15));
assert!((p0.re - 0.675).abs() < 1e-15);
assert!((c1.re / c0.re - 0.5).abs() < 1e-15 && (norm - 1.0).abs() < 1e-14);
Ok::<(), Box<dyn core::error::Error>>(())
```

## Inputs

| Name | Unit | Valid range | Outside the range |
|---|---|---|---|
| `d` | levels | `1..=16` (`MAX_DIM`) | `InvalidInput` `d` |
| `nbar` | dimensionless | finite, `>= 0`; 0 gives the vacuum | `InvalidInput` `nbar` |
| `alpha` | dimensionless | finite, `abs(alpha) <= 64`; 0 gives the vacuum | `InvalidInput` `alpha` |
| `out` | result | `d*d` entries; `d` for `coherent_ket` | `InvalidInput` `out` |

## Handle errors

Each function returns `Result<(), Error>`. `Error::InvalidInput { name, reason }` names the first bad argument, checked in argument order.

## Accuracy

From [the validation report](../validation-report.json). A row bound is `error <= k * epsilon * scale`; the worst error is in units of `epsilon * scale`.

| Function | Rows per type (error rows) | `k` | Worst `f32` | Worst `f64` |
|---|---|---|---|---|
| `destroy` | 8 (2) | 32 | 0.283 | 0.000 |
| `create` | 8 (2) | 32 | 0.283 | 0.000 |
| `number_operator` | 8 (2) | 32 | 0.000 | 0.000 |
| `thermal_state` | 26 (3) | 32 | 0.600 | 0.500 |
| `coherent_ket` | 22 (3) | 32 | 1.365 | 0.875 |

These are fixture results. They do not measure the error of truncating the infinite Fock basis.

## Pitfalls

- `nbar` is an occupation, not a temperature. Convert a temperature to `nbar` yourself.
- Thermal and coherent states are renormalized over the `d` kept levels, so the mean photon (or phonon) number can differ from `nbar` or `abs(alpha)^2`.
- The commutator `[a, a†]` is not the identity at the highest level.
- `coherent_ket` returns a ket of length `d`, not a density matrix. Form `rho[i*d + j] = c_i conj(c_j)` yourself.
- With `d = 1` the three operators are zero.
- `f32` supports amplitudes up to 64 through scaled normalization; use `f64` for smaller rounding error.

## Related

- [Compute expectation values and purity](compute-expectation-values.md)
- [Build a Lindblad generator](build-lindblad-generator.md)
- Method, input rules and citations: [spec/operators.yaml](../../spec/operators.yaml)
