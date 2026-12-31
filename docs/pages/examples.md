# Worked examples

These examples show common calculations for small quantum systems.

## Estimate thermal occupation in a four-level oscillator

An oscillator has four retained levels and thermal occupation `nbar = 0.5`. The state and coherent amplitude are dimensionless.

```rust
use ricemath_lindblad::{Complex, coherent_ket, thermal_state};
let mut rho = [Complex::<f64>::zero(); 16];
thermal_state(4, 0.5, &mut rho)?;
let mut ket = [Complex::<f64>::zero(); 4];
coherent_ket(4, Complex::real(0.5), &mut ket)?;
let ratio = ket[1].re / ket[0].re;
let norm: f64 = ket.iter().map(|c| c.norm_sqr()).sum();
println!("thermal p0 = {:.3}", rho[0].re);
println!("c1/c0 = {ratio:.1}, norm = {norm:.1}");
assert!((rho[0].re - 0.675).abs() < 1e-15);
assert!((ratio - 0.5).abs() < 1e-15 && (norm - 1.0).abs() < 1e-14);
Ok::<(), Box<dyn core::error::Error>>(())
```

```python
import pyrmathlindblad as rm

rho = [0j] * 16
rm.thermal_state(4, 0.5, rho)
ket = [0j] * 4
rm.coherent_ket(4, 0.5 + 0j, ket)
ratio = ket[1].real / ket[0].real
norm = sum(abs(value) ** 2 for value in ket)
print(f"thermal p0 = {rho[0].real:.3f}")
print(f"c1/c0 = {ratio:.1f}, norm = {norm:.1f}")
```

Printed result:

```text
thermal p0 = 0.675
c1/c0 = 0.5, norm = 1.0
```

The first level has probability 0.675, and the coherent ket is normalized.

## Check excited population and state purity

A two-level state has populations 0.75 and 0.25 with real coherence 0.25. The projector and state are dimensionless.

```rust
use ricemath_lindblad::{Complex, expectation, purity_of, trace_of};
let z = Complex::<f64>::zero();
let projector = [z, z, z, Complex::one()];
let quarter = Complex::real(0.25);
let rho = [Complex::real(0.75), quarter, quarter, quarter];
let population = expectation(2, &projector, &rho)?.re;
let trace = trace_of(2, &rho)?.re;
let purity = purity_of(2, &rho)?;
println!("excited population = {population:.2}");
println!("trace = {trace:.1}, purity = {purity:.2}");
assert!((population - 0.25).abs() < 1e-15);
assert!((trace - 1.0).abs() < 1e-15 && (purity - 0.75).abs() < 1e-15);
Ok::<(), Box<dyn core::error::Error>>(())
```

```python
import pyrmathlindblad as rm

projector = [0j, 0j, 0j, 1 + 0j]
rho = [0.75 + 0j, 0.25 + 0j, 0.25 + 0j, 0.25 + 0j]
population = rm.expectation(2, projector, rho).real
trace = rm.trace_of(2, rho).real
purity = rm.purity_of(2, rho)
print(f"excited population = {population:.2f}")
print(f"trace = {trace:.1f}, purity = {purity:.2f}")
```

Printed result:

```text
excited population = 0.25
trace = 1.0, purity = 0.75
```

The excited level holds one quarter of the population, and the mixed state has purity 0.75.

## Estimate qubit population after one decay time

An excited qubit decays at rate `gamma1 = 1 s^-1` for `t = 1 s`, with no dephasing or detuning. The predicted excited population is dimensionless.

```rust
use ricemath_lindblad::{Complex, qubit_relaxation};
let z = Complex::<f64>::zero();
let rho0 = [z, z, z, Complex::one()];
let mut rho = [z; 4];
qubit_relaxation(1.0, 0.0, 0.0, &rho0, 1.0, &mut rho)?;
println!("excited population = {:.6}", rho[3].re);
assert!((rho[3].re - (-1.0_f64).exp()).abs() < 1e-14);
Ok::<(), Box<dyn core::error::Error>>(())
```

```python
import pyrmathlindblad as rm

rho0 = [0j, 0j, 0j, 1 + 0j]
rho = [0j] * 4
rm.qubit_relaxation(1.0, 0.0, 0.0, rho0, 1.0, rho)
print(f"excited population = {rho[3].real:.6f}")
```

Printed result:

```text
excited population = 0.367879
```

About 36.8 percent of the initial excited population remains after one decay time.
