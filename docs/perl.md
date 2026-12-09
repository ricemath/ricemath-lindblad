# Perl bindings

## Status

`Math::RiceMath::Lindblad` in `perl/` is not on CPAN. It is built as a local dist and binds the local C library. The owner handles publication.

## Why this route

FFI::Platypus calls the existing C ABI without an XS build step. The numerical methods stay in the Rust core; Perl only converts arguments and copies results back.

## Setup

Build the C library, then run Perl with `perl/lib` on the include path:

```sh
cargo build --offline --locked --release -p ricemath-lindblad-capi
perl -Iperl/lib perl/examples/example.pl
```

The loader reads `target/release/libricemath_lindblad_capi.so`. Set `RICEMATH_LINDBLAD_LIB` to choose another library. FFI::Platypus 2.00 and Test2::V0 are needed.

## API

Complex buffers are array references of numbers or hash references with `re` and `im` fields. Models are hash references with `d`, `h`, `jumps` and `rates`. The caller supplies output and workspace arrays; lengths count complex entries. Outputs are copied only on success. Every function has an `_f32` twin in single precision.

| Function | Arguments | Result |
|---|---|---|
| `complex_expm` (and `complex_expm_f32`) | `n, a, t, out, work` | Write exp(t A). |
| `lindblad_rhs` (and `lindblad_rhs_f32`) | `model, rho, out, work` | Write the Lindblad right side. |
| `liouvillian` (and `liouvillian_f32`) | `model, out, work` | Write the Liouvillian. |
| `effective_hamiltonian` (and `effective_hamiltonian_f32`) | `model, out` | Write the effective Hamiltonian. |
| `evolve_adaptive` (and `evolve_adaptive_f32`) | `model, rho0, t, tol, out, work` | Write the evolved state; return the accepted step count. |
| `normalize_ket` (and `normalize_ket_f32`) | `d, psi, out` | Write the normalized ket; return its original norm. |
| `jump_probabilities` (and `jump_probabilities_f32`) | `model, psi, out` | Write jump rates; return their total. |
| `apply_jump` (and `apply_jump_f32`) | `model, which, psi, out` | Write the state after the selected jump. |
| `expectation` (and `expectation_f32`) | `d, op, rho` | Return Tr(op rho). |
| `trace_of` (and `trace_of_f32`) | `d, a` | Return the complex trace. |
| `hermiticity_defect` (and `hermiticity_defect_f32`) | `d, a` | Return the Hermiticity defect. |
| `purity_of` (and `purity_of_f32`) | `d, rho` | Return the purity. |
| `hermitian_eigenvalues` (and `hermitian_eigenvalues_f32`) | `d, a, out, work` | Write ascending eigenvalues. |
| `von_neumann_entropy` (and `von_neumann_entropy_f32`) | `d, rho, work` | Return the entropy. |
| `trace_distance` (and `trace_distance_f32`) | `d, rho, sigma, work` | Return trace distance. |
| `hermitian_eigensystem` (and `hermitian_eigensystem_f32`) | `d, a, values, vectors, work` | Write eigenvalues and eigenvector columns. |
| `state_fidelity` (and `state_fidelity_f32`) | `d, rho, sigma, work` | Return state fidelity. |
| `destroy` (and `destroy_f32`) | `d, out` | Write the oscillator annihilation operator. |
| `create` (and `create_f32`) | `d, out` | Write the oscillator creation operator. |
| `number_operator` (and `number_operator_f32`) | `d, out` | Write the oscillator number operator. |
| `thermal_state` (and `thermal_state_f32`) | `d, nbar, out` | Write a normalized truncated thermal state. |
| `coherent_ket` (and `coherent_ket_f32`) | `d, alpha, out` | Write a normalized truncated coherent ket; alpha is a complex number or re/im hash. |
| `spin_z` (and `spin_z_f32`) | `d, out` | Write J_z in ascending magnetic order. |
| `spin_raise` (and `spin_raise_f32`) | `d, out` | Write J_+ in ascending magnetic order. |
| `spin_lower` (and `spin_lower_f32`) | `d, out` | Write J_- in ascending magnetic order. |
| `spin_x` (and `spin_x_f32`) | `d, out` | Write J_x in ascending magnetic order. |
| `spin_y` (and `spin_y_f32`) | `d, out` | Write J_y in ascending magnetic order. |
| `propagator` (and `propagator_f32`) | `model, t, out, work` | Write the exact propagator. |
| `evolve_exact` (and `evolve_exact_f32`) | `model, rho0, t, out, work` | Write the exactly evolved state. |
| `two_time_correlation` (and `two_time_correlation_f32`) | `model, a, b, rho, tau, work` | Return the complex two-time correlation. |
| `correlation_series` (and `correlation_series_f32`) | `model, a, b, rho, dtau, out, work` | Write equally spaced correlation samples; out length sets the sample count. |
| `evolve_rk4` (and `evolve_rk4_f32`) | `model, rho0, t, steps, out, work` | Write the state after fixed-step RK4 evolution. |
| `evolve_rk4_driven` (and `evolve_rk4_driven_f32`) | `model, h1, omega, rho0, t, steps, out, work` | Write the state after driven fixed-step RK4 evolution. |
| `steady_state` (and `steady_state_f32`) | `model, out, work` | Write the unique steady state. |
| `no_jump_evolve` (and `no_jump_evolve_f32`) | `model, psi, t, out, work` | Write the unnormalized ket; return its survival probability. |
| `jump_trajectory` (and `jump_trajectory_f32`) | `model, psi0, t, uniforms, out, work` | Write the normalized trajectory ket; return the jump count. |
| `qubit_relaxation` (and `qubit_relaxation_f32`) | `gamma1, gamma_phi, omega, rho0, t, out` | Write the relaxed qubit state. |
| `driven_qubit_steady_state` (and `driven_qubit_steady_state_f32`) | `omega_rabi, detuning, gamma1, gamma_phi, out` | Write the driven qubit steady state. |
| `qubit_thermal_relaxation` (and `qubit_thermal_relaxation_f32`) | `gamma1, nbar, gamma_phi, omega, rho0, t, out` | Write the thermally relaxed qubit state. |
| `bloch_vector` (and `bloch_vector_f32`) | `rho, out` | Write the three real Bloch coordinates. |
| `bloch_state` (and `bloch_state_f32`) | `x, y, z, out` | Write the qubit density matrix. |

## Errors

A failed call throws a `Math::RiceMath::Lindblad::Error` subclass: `InvalidInput`, `NoValue`, `NullPointer`, `Panic`, `UnknownError` or `LibraryNotFound`. The object has `status`, `kind`, `kind_name`, `field`, `reason` and `position`. Catch it with `eval` and test it with `->isa`.

## Lint and tests

The gate runs `perl -c` and `podchecker`, then `perlcritic` at severity 3 with `perl/.perlcriticrc`, then `perltidy` with `perl/.perltidyrc`, then `prove -I perl/lib -r perl/t`. An exception to a policy is written on the line as:

```perl
## no critic (Policy::Name) -- reason
```

The reason is required.

## Example

```perl
package main;

use 5.020;
use strict;
use warnings;

use Math::RiceMath::Lindblad qw(number_operator trace_of thermal_state purity_of);
use Math::RiceMath::Lindblad qw(bloch_state bloch_vector destroy);

my @number = map { { re => 0, im => 0 } } 1 .. 9;
number_operator( 3, \@number );
my $trace = trace_of( 3, \@number );
printf "trace of N (d=3): %.6f %.6f\n", $trace->{re}, $trace->{im};

my @thermal = map { { re => 0, im => 0 } } 1 .. 4;
thermal_state( 2, 1.0, \@thermal );
printf "thermal purity (nbar=1): %.6f\n", purity_of( 2, \@thermal );

my @state = map { { re => 0, im => 0 } } 1 .. 4;
bloch_state( 0.0, 0.0, 1.0, \@state );
my @vector = ( 0, 0, 0 );
bloch_vector( \@state, \@vector );
printf "bloch vector: %.6f %.6f %.6f\n", @vector;

my @lower = map { { re => 0, im => 0 } } 1 .. 9;
destroy( 3, \@lower );
printf "destroy(3)[0][1]: %.6f\n", $lower[1]{re};

my @short = ( { re => 0, im => 0 } );
my $ok    = eval { destroy( 3, \@short ); 1 };
if ( !$ok ) {
    my $error = $@;
    if ( ref $error && $error->isa('Math::RiceMath::Lindblad::Error') ) {
        printf "caught %s\n", $error->kind_name;
    }
}

1;
```

<!-- expected output of perl/examples/example.pl -->

```text
trace of N (d=3): 3.000000 0.000000
thermal purity (nbar=1): 0.555556
bloch vector: 0.000000 0.000000 1.000000
destroy(3)[0][1]: 1.000000
caught invalid_input
```
