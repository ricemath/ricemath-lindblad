package Math::RiceMath::Lindblad;
use 5.020;
use strict;
use warnings;
our $VERSION = 'v0.1.2';
use Exporter 'import';
use Math::RiceMath::Lindblad::FFI;
our @EXPORT_OK;
my @table = (
    'complex_expm n:s a:I t:r out:O work:O',
    'lindblad_rhs model:M rho:I out:O work:O',
    'liouvillian model:M out:O work:O',
    'effective_hamiltonian model:M out:O',
    'evolve_adaptive model:M rho0:I t:r tol:r out:O work:O steps:u',
    'normalize_ket d:s psi:I out:O norm:v',
    'jump_probabilities model:M psi:I out:V total:v',
    'apply_jump model:M which:s psi:I out:O',
    'expectation d:s op:I rho:I out:o',
    'trace_of d:s a:I out:o',
    'hermiticity_defect d:s a:I out:v',
    'purity_of d:s rho:I out:v',
    'hermitian_eigenvalues d:s a:I out:V work:O',
    'von_neumann_entropy d:s rho:I work:O out:v',
    'trace_distance d:s rho:I sigma:I work:O out:v',
    'hermitian_eigensystem d:s a:I work:O values:V vectors:O',
    'state_fidelity d:s rho:I sigma:I work:O out:v',
    'destroy d:s out:O',
    'create d:s out:O',
    'number_operator d:s out:O',
    'thermal_state d:s nbar:r out:O',
    'coherent_ket d:s alpha:c out:O',
    'spin_z d:s out:O',
    'spin_raise d:s out:O',
    'spin_lower d:s out:O',
    'spin_x d:s out:O',
    'spin_y d:s out:O',
    'propagator model:M t:r out:O work:O',
    'evolve_exact model:M rho0:I t:r out:O work:O',
    'two_time_correlation model:M a:I b:I rho:I tau:r work:O out:o',
    'correlation_series model:M a:I b:I rho:I dtau:r out:O work:O',
    'evolve_rk4 model:M rho0:I t:r steps:s out:O work:O',
    'evolve_rk4_driven model:M h1:I omega:r rho0:I t:r steps:s out:O work:O',
    'steady_state model:M out:O work:O',
    'no_jump_evolve model:M psi:I t:r out:O work:O survival:v',
    'jump_trajectory model:M psi0:I t:r uniforms:R out:O work:O count:u',
    'qubit_relaxation gamma1:r gamma_phi:r omega:r rho0:I t:r out:O',
    'driven_qubit_steady_state omega_rabi:r detuning:r gamma1:r gamma_phi:r out:O',
    'qubit_thermal_relaxation gamma1:r nbar:r gamma_phi:r omega:r rho0:I t:r out:O',
    'bloch_vector rho:I out:V',
    'bloch_state x:r y:r z:r out:O',
);

for my $row (@table) {
    for my $suffix ( q{}, '_f32' ) {
        my ($name) = split /\s+/xms, $row;
        $name .= $suffix;
        no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Install only the declared public function table.
        *{$name} = Math::RiceMath::Lindblad::FFI::binding( $row, $suffix );
        push @EXPORT_OK, $name;
    }
}
1;
__END__

=head1 NAME

Math::RiceMath::Lindblad - Perl bindings for the RiceMath Lindblad C library

=head1 SYNOPSIS

    use Math::RiceMath::Lindblad;

=head1 DESCRIPTION

This distribution provides the foundation for Perl bindings to the RiceMath
Lindblad C library through FFI::Platypus 2.x. Import functions explicitly.
Complex buffers are array references of numbers or hash references with re and
im fields. Models are hash references with d, h, jumps and rates. Output and
workspace arrays are supplied by the caller; lengths count complex entries.
Outputs are copied only on success. Scalar complex results are hash references;
real results and accepted step counts are numbers. Other calls return undef.
The _f32 twin of every function uses single precision.

=head1 FUNCTIONS

=over

=item complex_expm / complex_expm_f32: C<complex_expm(n, a, t, out, work)>. Write exp(t A).

=item lindblad_rhs / lindblad_rhs_f32: C<lindblad_rhs(model, rho, out, work)>. Write the Lindblad right side.

=item liouvillian / liouvillian_f32: C<liouvillian(model, out, work)>. Write the Liouvillian.

=item effective_hamiltonian / effective_hamiltonian_f32: C<effective_hamiltonian(model, out)>. Write the effective Hamiltonian.

=item evolve_adaptive / evolve_adaptive_f32: C<evolve_adaptive(model, rho0, t, tol, out, work)>. Write the evolved state; return the accepted step count.

=item normalize_ket / normalize_ket_f32: C<normalize_ket(d, psi, out)>. Write the normalized ket; return its original norm.

=item jump_probabilities / jump_probabilities_f32: C<jump_probabilities(model, psi, out)>. Write jump rates; return their total.

=item apply_jump / apply_jump_f32: C<apply_jump(model, which, psi, out)>. Write the state after the selected jump.

=item expectation / expectation_f32: C<expectation(d, op, rho)>. Return Tr(op rho).

=item trace_of / trace_of_f32: C<trace_of(d, a)>. Return the complex trace.

=item hermiticity_defect / hermiticity_defect_f32: C<hermiticity_defect(d, a)>. Return the Hermiticity defect.

=item purity_of / purity_of_f32: C<purity_of(d, rho)>. Return the purity.

=item hermitian_eigenvalues / hermitian_eigenvalues_f32: C<hermitian_eigenvalues(d, a, out, work)>. Write ascending eigenvalues.

=item von_neumann_entropy / von_neumann_entropy_f32: C<von_neumann_entropy(d, rho, work)>. Return the entropy.

=item trace_distance / trace_distance_f32: C<trace_distance(d, rho, sigma, work)>. Return trace distance.

=item hermitian_eigensystem / hermitian_eigensystem_f32: C<hermitian_eigensystem(d, a, values, vectors, work)>. Write eigenvalues and eigenvector columns.

=item state_fidelity / state_fidelity_f32: C<state_fidelity(d, rho, sigma, work)>. Return state fidelity.

=item destroy / destroy_f32: C<destroy(d, out)>. Write the oscillator annihilation operator.

=item create / create_f32: C<create(d, out)>. Write the oscillator creation operator.

=item number_operator / number_operator_f32: C<number_operator(d, out)>. Write the oscillator number operator.

=item thermal_state / thermal_state_f32: C<thermal_state(d, nbar, out)>. Write a normalized truncated thermal state.

=item coherent_ket / coherent_ket_f32: C<coherent_ket(d, alpha, out)>. Write a normalized truncated coherent ket; alpha is a complex number or re/im hash.

=item spin_z / spin_z_f32: C<spin_z(d, out)>. Write J_z in ascending magnetic order.

=item spin_raise / spin_raise_f32: C<spin_raise(d, out)>. Write J_+ in ascending magnetic order.

=item spin_lower / spin_lower_f32: C<spin_lower(d, out)>. Write J_- in ascending magnetic order.

=item spin_x / spin_x_f32: C<spin_x(d, out)>. Write J_x in ascending magnetic order.

=item spin_y / spin_y_f32: C<spin_y(d, out)>. Write J_y in ascending magnetic order.

=item propagator / propagator_f32: C<propagator(model, t, out, work)>. Write the exact propagator.

=item evolve_exact / evolve_exact_f32: C<evolve_exact(model, rho0, t, out, work)>. Write the exactly evolved state.

=item two_time_correlation / two_time_correlation_f32: C<two_time_correlation(model, a, b, rho, tau, work)>. Return the complex two-time correlation.

=item correlation_series / correlation_series_f32: C<correlation_series(model, a, b, rho, dtau, out, work)>. Write equally spaced correlation samples; out length sets the sample count.

=item evolve_rk4 / evolve_rk4_f32: C<evolve_rk4(model, rho0, t, steps, out, work)>. Write the state after fixed-step RK4 evolution.

=item evolve_rk4_driven / evolve_rk4_driven_f32: C<evolve_rk4_driven(model, h1, omega, rho0, t, steps, out, work)>. Write the state after driven fixed-step RK4 evolution.

=item steady_state / steady_state_f32: C<steady_state(model, out, work)>. Write the unique steady state.

=item no_jump_evolve / no_jump_evolve_f32: C<no_jump_evolve(model, psi, t, out, work)>. Write the unnormalized ket; return its survival probability.

=item jump_trajectory / jump_trajectory_f32: C<jump_trajectory(model, psi0, t, uniforms, out, work)>. Write the normalized trajectory ket; return the jump count.

=item qubit_relaxation / qubit_relaxation_f32: C<qubit_relaxation(gamma1, gamma_phi, omega, rho0, t, out)>. Write the relaxed qubit state.

=item driven_qubit_steady_state / driven_qubit_steady_state_f32: C<driven_qubit_steady_state(omega_rabi, detuning, gamma1, gamma_phi, out)>. Write the driven qubit steady state.

=item qubit_thermal_relaxation / qubit_thermal_relaxation_f32: C<qubit_thermal_relaxation(gamma1, nbar, gamma_phi, omega, rho0, t, out)>. Write the thermally relaxed qubit state.

=item bloch_vector / bloch_vector_f32: C<bloch_vector(rho, out)>. Write the three real Bloch coordinates.

=item bloch_state / bloch_state_f32: C<bloch_state(x, y, z, out)>. Write the qubit density matrix.

=back

=head1 ERRORS

Calls throw Math::RiceMath::Lindblad::Error subclasses with the C status, kind,
kind_name, field, reason and zero-based position (undef if absent). Numeric
fields exist only when marked present by C. LibraryNotFound names both the
RICEMATH_LINDBLAD_LIB selection and repository fallback path.

=head1 LICENSE

Copyright Kevin J. Rice.

Licensed under MIT OR Apache-2.0, at your option.

=cut
