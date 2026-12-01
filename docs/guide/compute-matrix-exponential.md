# Compute a complex matrix exponential by scaling and squaring

Compute `exp(t A)` (expm) of a general complex `n x n` matrix in Rust, by the scaling and squaring method with a Taylor polynomial (see Moler and Van Loan; Higham).

## Compute a rotation matrix as exp(t A)

`A = [[0, -1], [1, 0]]` is in radians per second and `t` is a quarter turn in seconds. `t A` is dimensionless.

```rust
use ricemath_lindblad::{Complex, complex_expm};
use std::io::Write;
let z = Complex::<f64>::zero();
let one = Complex::one();
let a = [z, -one, one, z];
let t = core::f64::consts::FRAC_PI_2;
let (mut out, mut work) = ([z; 4], [z; 8]);
complex_expm(2, &a, t, &mut out, &mut work)?;
let [cos, minus_sin, sin, _] = out;
let (c, m, s) = (cos.re, minus_sin.re, sin.re);
writeln!(std::io::stdout(), "cos {c}, -sin {m}, sin {s}")?;
assert!(cos.re.abs() < 1e-14);
assert!((minus_sin.re + 1.0).abs() < 1e-14 && (sin.re - 1.0).abs() < 1e-14);
Ok::<(), Box<dyn core::error::Error>>(())
```

## Inputs

| Name | Unit | Valid range | Outside the range |
|---|---|---|---|
| `n` | matrix order | `1..=256` (`MAX_SUPER`) | `InvalidInput` `n` |
| `a` | `U` (inverse time) | exactly `n*n` finite entries, row-major | `InvalidInput` `a` |
| `t` | `U^-1` | finite; negative is allowed | `InvalidInput` `t` |
| `out` | dimensionless | at least `n*n` entries | `InvalidInput` `out` |
| `work` | scratch | at least `2*n*n` entries | `InvalidInput` `work` |

## Handle errors

`complex_expm` returns `Result<(), Error>`. `Error::InvalidInput { name, reason }` names the first bad argument. `Error::NoValue { reason }` means that the norm of `t A` or the exponential overflowed: reduce `t`, or use `f64` if the values are too large for `f32`.

## Accuracy

From [the validation report](../validation-report.json). A row bound is `error <= k * epsilon * scale`; the worst error is in units of `epsilon * scale`. These are fixture results. The bound for your matrix is not guaranteed: non-normal matrices with large cancellation are hard cases.

| Type | Rows (error rows) | Largest `k` | Worst error |
|---|---|---|---|
| `f32` | 22 (6) | 1024 | 118.360 |
| `f64` | 22 (6) | 2048 | 170.500 |

## Pitfalls

- `exp(t A)` is not the entry-wise exponential of the entries.
- Units of `A` and `t` must cancel. Do not mix hertz with radians per second.
- The input matrix is row-major. A column-major matrix gives the exponential of the transpose.
- The content of `work` after the call is not specified.
- Method: `t A` is halved `s` times to a 1-norm bound of at most 1/2; a Taylor polynomial (degree 16 in `f64`, 8 in `f32`) is then squared `s` times.
- For a Lindblad model, use `propagator` or `evolve_exact`; they build the Liouvillian for you.

## Related

- [Build a Liouvillian](build-lindblad-generator.md)
- Functions: `propagator`, `evolve_exact`
- Method, input rules and citations: [spec/expm.yaml](../../spec/expm.yaml)
