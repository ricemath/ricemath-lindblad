# Compute expectation values, purity and Hermiticity defect

Compute the expectation value `<A> = Tr(A rho)` of an observable, the trace, the purity `Tr(rho^2)` and the Hermiticity defect `max abs(a_ij - conj(a_ji))` of a density matrix in Rust.

## Compute the excited population and purity of a qubit state

The basis is ground then excited. The observable here is the excited-state projector, so its expectation is a population.

```rust
use ricemath_lindblad::{Complex, expectation, hermiticity_defect, purity_of, trace_of};
use std::io::Write;
let z = Complex::<f64>::zero();
let projector = [z, z, z, Complex::one()];
let quarter = Complex::real(0.25);
let rho = [Complex::real(0.75), quarter, quarter, quarter];
let population = expectation(2, &projector, &rho)?;
let trace = trace_of(2, &rho)?;
let purity = purity_of(2, &rho)?;
let defect = hermiticity_defect(2, &rho)?;
let (pe, tr) = (population.re, trace.re);
writeln!(std::io::stdout(), "<P_e> = {pe}, trace = {tr}")?;
writeln!(std::io::stdout(), "purity = {purity}, defect = {defect}")?;
assert!((population.re - 0.25).abs() < 1e-15);
assert!((trace.re - 1.0).abs() < 1e-15);
assert!((purity - 0.75).abs() < 1e-15 && defect < 1e-15);
Ok::<(), Box<dyn core::error::Error>>(())
```

## Inputs

Matrices are row-major. The functions return the value; they take no output or work slice.

| Name | Unit | Valid range | Outside the range |
|---|---|---|---|
| `d` | levels | `1..=16` (`MAX_DIM`) | `InvalidInput` `d` |
| `op` | observable units | exactly `d*d` finite entries | `InvalidInput` `op` |
| `rho` | dimensionless | exactly `d*d` finite entries | `InvalidInput` `rho` |
| `a` (`trace_of`, `hermiticity_defect`) | matrix units | exactly `d*d` finite entries | `InvalidInput` `a` |

Results: `expectation` returns a complex number in the units of `op`; `trace_of` a complex number and `hermiticity_defect` a real number in the units of `a`; `purity_of` a real number, dimensionless for a state.

## Handle errors

Each function returns `Result<value, Error>`. `Error::InvalidInput { name, reason }` names the first bad argument.
A slice that is longer than `d*d` is an error for these inputs.

## Accuracy

From [the validation report](../validation-report.json). A row bound is `error <= k * epsilon * scale`; the worst error is in units of `epsilon * scale`.

| Function | Rows per type (error rows) | `k` | Worst `f32` | Worst `f64` |
|---|---|---|---|---|
| `expectation` | 16 (3) | 32 | 0.351 | 0.171 |
| `trace_of` | 12 (3) | 32 | 0.388 | 0.000 |
| `purity_of` | 12 (3) | 32 | 0.630 | 0.282 |
| `hermiticity_defect` | 12 (3) | 32 | 0.210 | 0.000 |

These are fixture results, not a uniform physical accuracy guarantee.

## Pitfalls

- No function checks that `rho` is Hermitian, positive or of trace one. Check these yourself.
- `expectation` returns a complex value. A large imaginary part for a Hermitian observable points to a non-Hermitian input.
- `purity_of` returns only the real part of `Tr(rho^2)`.
- `purity_of` does not divide by the trace: normalize first if the trace is not one.
- Compare results with a tolerance that suits the float type; `f32` has fewer digits than `f64`.

## Related

- [Build a Lindblad generator](build-lindblad-generator.md)
- [Build oscillator states](build-oscillator-states.md)
- Method, input rules and citations: [spec/observe.yaml](../../spec/observe.yaml)
