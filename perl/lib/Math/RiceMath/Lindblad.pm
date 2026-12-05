package Math::RiceMath::Lindblad;

use 5.020;
use strict;
use warnings;

our $VERSION   = '0.1.0';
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
);
for my $row (@table) {
    for my $suffix ( q{}, '_f32' ) {
        my ($name) = split / /xms, $row;
        $name .= $suffix;
        no strict 'refs'; ## no critic (ProhibitNoStrict) -- Install only the declared public function table.
        *{$name} = Math::RiceMath::Lindblad::FFI::bind( $row, $suffix );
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

=head2 complex_expm / complex_expm_f32

    complex_expm(n, a, t, out, work)

Write exp(t A).

=head2 lindblad_rhs / lindblad_rhs_f32

    lindblad_rhs(model, rho, out, work)

Write the Lindblad right side.

=head2 liouvillian / liouvillian_f32

    liouvillian(model, out, work)

Write the Liouvillian.

=head2 effective_hamiltonian / effective_hamiltonian_f32

    effective_hamiltonian(model, out)

Write the effective Hamiltonian.

=head2 evolve_adaptive / evolve_adaptive_f32

    evolve_adaptive(model, rho0, t, tol, out, work)

Write the evolved state; return the accepted step count.

=head2 normalize_ket / normalize_ket_f32

    normalize_ket(d, psi, out)

Write the normalized ket; return its original norm.

=head2 jump_probabilities / jump_probabilities_f32

    jump_probabilities(model, psi, out)

Write jump rates; return their total.

=head2 apply_jump / apply_jump_f32

    apply_jump(model, which, psi, out)

Write the state after the selected jump.

=head2 expectation / expectation_f32

    expectation(d, op, rho)

Return Tr(op rho).

=head2 trace_of / trace_of_f32

    trace_of(d, a)

Return the complex trace.

=head2 hermiticity_defect / hermiticity_defect_f32

    hermiticity_defect(d, a)

Return the Hermiticity defect.

=head2 purity_of / purity_of_f32

    purity_of(d, rho)

Return the purity.

=head2 hermitian_eigenvalues / hermitian_eigenvalues_f32

    hermitian_eigenvalues(d, a, out, work)

Write ascending eigenvalues.

=head2 von_neumann_entropy / von_neumann_entropy_f32

    von_neumann_entropy(d, rho, work)

Return the entropy.

=head2 trace_distance / trace_distance_f32

    trace_distance(d, rho, sigma, work)

Return trace distance.

=head2 hermitian_eigensystem / hermitian_eigensystem_f32

    hermitian_eigensystem(d, a, values, vectors, work)

Write eigenvalues and eigenvector columns.

=head2 state_fidelity / state_fidelity_f32

    state_fidelity(d, rho, sigma, work)

Return state fidelity.

=head1 ERRORS

Calls throw Math::RiceMath::Lindblad::Error subclasses with the C status, kind,
kind_name, field, reason and zero-based position (undef if absent). Numeric
fields exist only when marked present by C. LibraryNotFound names both the
RICEMATH_LINDBLAD_LIB selection and repository fallback path.

=head1 LICENSE

Copyright Kevin J. Rice.

Licensed under MIT OR Apache-2.0, at your option.

=cut
