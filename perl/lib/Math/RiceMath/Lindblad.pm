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

Math::RiceMath::Lindblad - Calculate how a small open quantum system changes in time, with the verified Rust core

=head1 VERSION

This document describes version v0.1.1.

=head1 SYNOPSIS

    use strict;
    use warnings;
    use Math::RiceMath::Lindblad qw(number_operator trace_of destroy);

    my @number = (0) x 9;
    number_operator( 3, \@number );
    my $trace = trace_of( 3, \@number );
    printf "trace of N (d=3): %.6f %.6f\n", $trace->{re}, $trace->{im};

    my @lower = (0) x 9;
    destroy( 3, \@lower );
    printf "destroy(3)[0][1]: %.6f\n", $lower[1]{re};

The program prints:

    trace of N (d=3): 3.000000 0.000000
    destroy(3)[0][1]: 1.000000

=head1 DESCRIPTION

Math::RiceMath::Lindblad works out how a small quantum system changes when it
is not alone. Such a system leaks energy to its surroundings. The library takes
a description of the system and gives you the state at a later time. It also
builds common operators and measures a state, for example its purity, entropy
and fidelity.

The module calls the verified Rust core through the C<ricemath-lindblad-capi>
C shared library. It uses L<FFI::Platypus> for this. Prebuilt binaries are at
L<https://github.com/ricemath/ricemath-lindblad/releases>. You can also set
C<RICEMATH_LINDBLAD_LIB> to the full path of the shared library.

Complex buffers are array references. Each entry is a number (the real part)
or a hash reference with the fields C<re> and C<im>. A model is a hash
reference with the keys C<d>, C<h>, C<jumps> and C<rates>. Output and
workspace arrays come from the caller. Matrices are stored row by row.
The model dimension C<d> is an integer from 1 to 16. C<h> is Hermitian.
All model entries must be finite. C<jumps> has C<d*d> entries per rate.
Rates must be nonnegative. Lengths count complex entries. Outputs
are copied only when the call succeeds. Every function has an C<_f32> twin
that uses single precision.

=head1 INSTALLATION

Install the prebuilt C<ricemath-lindblad-capi> shared library from
L<https://github.com/ricemath/ricemath-lindblad/releases>. Set
C<RICEMATH_LINDBLAD_LIB> to its full path when it is not in the default
location. Then install the module:

    cpanm Math::RiceMath::Lindblad

The module needs Perl 5.20 or later and C<FFI::Platypus> 2.00 or later. The
tests need C<Test2::V0>.

=head1 EXPORTS

The module exports nothing by default. Each function is in C<@EXPORT_OK>.
Import the functions that you need:

    use Math::RiceMath::Lindblad qw(destroy trace_of);

=head1 FUNCTIONS

Each function has an C<_f32> twin with the same arguments. The twin works in
single precision (about 7 digits). The other functions use double precision
(about 16 digits).

A function that only writes arrays returns C<undef>. A real scalar result is
a Perl number. A complex scalar result is a hash reference with C<re> and
C<im>. Step counts and jump counts are Perl integers. Each return value and
output array is described below.

=head2 complex_expm

Computes e to the power of a matrix times a number. Use it for exact evolution or for your own linear systems.

Call form: C<< complex_expm( n, a, t, out, work ) >>, with C<< use Math::RiceMath::Lindblad qw(complex_expm); >>.

Inputs:

C<< n >> - Type: integer. Unit: none (count). Meaning: matrix size. Limits: a whole number from 1 to 256.

C<< a >> - Type: array reference. Unit: none. Meaning: a matrix. Limits: C<< n*n >> complex numbers, all finite.

C<< t >> - Type: number. Unit: time. Meaning: a real number. Limits: finite, any sign.

C<< out >> - Type: array reference. Unit: none. Meaning: room for C<< n*n >> complex numbers. Limits: finite numbers only.

C<< work >> - Type: array reference. Unit: none. Meaning: scratch space (at least the size the function needs; a shorter slice gives an error). Limits: finite numbers only.

Returns: C<< out >> holds exp(t a). In Perl: Write exp(t A). Output arrays change only when the call succeeds.

Errors: It fails when: C<< n >> is 0 or above 256; C<< a >> or C<< t >> is not finite; a slice is too short; the size of t a or of the result overflows. The call throws a C<< Math::RiceMath::Lindblad::Error::InvalidInput >> or C<< Math::RiceMath::Lindblad::Error::NoValue >> object. Correct the input that its C<< field >> names.

Method: It scales the matrix down, sums a Taylor polynomial and squares the result back.

Example:

    use Math::RiceMath::Lindblad qw(complex_expm);
    my @a = (0, 1, 0, 0);
    my @out = map { { re => 0, im => 0 } } 1 .. 4;
    my @work = map { { re => 0, im => 0 } } 1 .. 256;
    complex_expm( 2, \@a, 1.0, \@out, \@work );
    printf "%.4f %.4f %.4f\n", $out[0]{re}, $out[1]{re}, $out[3]{re};

Output:

    1.0000 1.0000 1.0000

=head2 complex_expm_f32

Single precision form of L</complex_expm>. Use C<< complex_expm_f32( n, a, t, out, work ) >>.
The inputs, limits, outputs and errors are the same as for L</complex_expm>.
Numbers pass through C<float>. Use C<complex_expm_f32> in the example above.

=head2 lindblad_rhs

Tells you how fast each entry of a state changes right now. Use it when you write your own time-step loop.

Call form: C<< lindblad_rhs( model, rho, out, work ) >>, with C<< use Math::RiceMath::Lindblad qw(lindblad_rhs); >>.

Inputs:

C<< model >> - Type: hash reference. Unit: none. Meaning: the model. Limits: finite numbers only.

C<< rho >> - Type: array reference. Unit: none. Meaning: the state. Limits: C<< d*d >> complex numbers, trace 1 in normal use, all finite.

C<< out >> - Type: array reference. Unit: none. Meaning: room for C<< d*d >> results. Limits: finite numbers only.

C<< work >> - Type: array reference. Unit: none. Meaning: scratch space of complex numbers (at least the size the function needs; a shorter slice gives an error). Limits: finite numbers only.

Returns: C<< out >> holds the rate of change of C<< rho >>, per unit time. In Perl: Write the Lindblad right side. Output arrays change only when the call succeeds.

Errors: It fails when: An input has a NaN or infinite entry, or C<< out >> or C<< work >> is too short. The call throws a C<< Math::RiceMath::Lindblad::Error::InvalidInput >> or C<< Math::RiceMath::Lindblad::Error::NoValue >> object. Correct the input that its C<< field >> names.

Method: It adds the energy term and one loss term for each jump matrix.

Example:

    use Math::RiceMath::Lindblad qw(lindblad_rhs);
    my $m = { d => 2, h => [ (0) x 4 ], jumps => [ 0, 1, 0, 0 ], rates => [1] };
    my @rho = (0, 0, 0, 1);
    my @out = map { { re => 0, im => 0 } } 1 .. 4;
    my @work = map { { re => 0, im => 0 } } 1 .. 256;
    lindblad_rhs( $m, \@rho, \@out, \@work );
    printf "%.4f %.4f\n", $out[0]{re}, $out[3]{re};

Output:

    1.0000 -1.0000

=head2 lindblad_rhs_f32

Single precision form of L</lindblad_rhs>. Use C<< lindblad_rhs_f32( model, rho, out, work ) >>.
The inputs, limits, outputs and errors are the same as for L</lindblad_rhs>.
Numbers pass through C<float>. Use C<lindblad_rhs_f32> in the example above.

=head2 liouvillian

Builds one big matrix that does the same job as the rule above. Use it when you want to study the rule with linear algebra.

Call form: C<< liouvillian( model, out, work ) >>, with C<< use Math::RiceMath::Lindblad qw(liouvillian); >>.

Inputs:

C<< model >> - Type: hash reference. Unit: none. Meaning: the model. Limits: finite numbers only.

C<< out >> - Type: array reference. Unit: none. Meaning: room for C<< d^2 * d^2 >> complex numbers. Limits: finite numbers only.

C<< work >> - Type: array reference. Unit: none. Meaning: scratch space. Limits: finite numbers only.

Returns: The Liouvillian matrix, row by row, for the row-by-row layout of the state. In Perl: Write the Liouvillian. Output arrays change only when the call succeeds.

Errors: It fails when: C<< out >> or C<< work >> is too short. The call throws a C<< Math::RiceMath::Lindblad::Error::InvalidInput >> or C<< Math::RiceMath::Lindblad::Error::NoValue >> object. Correct the input that its C<< field >> names.

Method: It sums the Kronecker products (see Words to know) of the energy and jump matrices.

Example:

    use Math::RiceMath::Lindblad qw(liouvillian);
    my $m = { d => 2, h => [ (0) x 4 ], jumps => [ 0, 1, 0, 0 ], rates => [1] };
    my @out = map { { re => 0, im => 0 } } 1 .. 16;
    my @work = map { { re => 0, im => 0 } } 1 .. 256;
    liouvillian( $m, \@out, \@work );
    printf "%.4f %.4f %.4f\n", $out[0]{re}, $out[5]{re}, $out[15]{re};

Output:

    0.0000 -0.5000 -1.0000

=head2 liouvillian_f32

Single precision form of L</liouvillian>. Use C<< liouvillian_f32( model, out, work ) >>.
The inputs, limits, outputs and errors are the same as for L</liouvillian>.
Numbers pass through C<float>. Use C<liouvillian_f32> in the example above.

=head2 effective_hamiltonian

Gives the energy matrix with the losses added as a decay. Use it for quantum jump work.

Call form: C<< effective_hamiltonian( model, out ) >>, with C<< use Math::RiceMath::Lindblad qw(effective_hamiltonian); >>.

Inputs:

C<< model >> - Type: hash reference. Unit: none. Meaning: the model. Limits: finite numbers only.

C<< out >> - Type: array reference. Unit: none. Meaning: room for C<< d*d >> complex numbers. Limits: finite numbers only.

Returns: The effective energy matrix (not Hermitian when a rate is above 0). In Perl: Write the effective Hamiltonian. Output arrays change only when the call succeeds.

Errors: It fails when: C<< out >> is too short. The call throws a C<< Math::RiceMath::Lindblad::Error::InvalidInput >> or C<< Math::RiceMath::Lindblad::Error::NoValue >> object. Correct the input that its C<< field >> names.

Method: It subtracts half of i times each rate times jump-dagger-jump from the energy matrix.

Example:

    use Math::RiceMath::Lindblad qw(effective_hamiltonian);
    my $m = { d => 2, h => [ (0) x 4 ], jumps => [ 0, 1, 0, 0 ], rates => [1] };
    my @out = map { { re => 0, im => 0 } } 1 .. 4;
    effective_hamiltonian( $m, \@out );
    printf "%.4f %.4f\n", $out[3]{re}, $out[3]{im};

Output:

    0.0000 -0.5000

=head2 effective_hamiltonian_f32

Single precision form of L</effective_hamiltonian>. Use C<< effective_hamiltonian_f32( model, out ) >>.
The inputs, limits, outputs and errors are the same as for L</effective_hamiltonian>.
Numbers pass through C<float>. Use C<effective_hamiltonian_f32> in the example above.

=head2 evolve_adaptive

Gives the state after a time t, and picks the step size for you to meet an error limit. Use it when you do not know a good step size.

Call form: C<< evolve_adaptive( model, rho0, t, tol, out, work ) >>, with C<< use Math::RiceMath::Lindblad qw(evolve_adaptive); >>.

Inputs:

C<< model >> - Type: hash reference. Unit: none. Meaning: the model. Limits: finite numbers only.

C<< rho0 >> - Type: array reference. Unit: none. Meaning: the start state. Limits: C<< d*d >> complex numbers.

C<< t >> - Type: number. Unit: time. Meaning: time. Limits: finite, at least 0.

C<< tol >> - Type: number. Unit: none (error size). Meaning: the error limit. Limits: relative, finite, from 64 times the machine precision to 1/16.

C<< out >> - Type: array reference. Unit: none. Meaning: room for C<< d*d >> complex numbers. Limits: finite numbers only.

C<< work >> - Type: array reference. Unit: none. Meaning: scratch space. Limits: finite numbers only.

Returns: C<< out >> holds the state at time t. The function returns the number of accepted steps. In Perl: Write the evolved state; return the accepted step count. Output arrays change only when the call succeeds.

Errors: It fails when: C<< t >> is negative; C<< tol >> is out of range; C<< rho0 >> is not finite; a slice is too short; the method needs more than 100000 attempts. The call throws a C<< Math::RiceMath::Lindblad::Error::InvalidInput >> or C<< Math::RiceMath::Lindblad::Error::NoValue >> object. Correct the input that its C<< field >> names.

Method: It uses the Dormand-Prince 5(4) pair and changes the step size from the error estimate.

Example:

    use Math::RiceMath::Lindblad qw(evolve_adaptive);
    my $m = { d => 2, h => [ (0) x 4 ], jumps => [ 0, 1, 0, 0 ], rates => [1] };
    my @rho = (0, 0, 0, 1);
    my @out = map { { re => 0, im => 0 } } 1 .. 4;
    my @work = map { { re => 0, im => 0 } } 1 .. 256;
    my $steps = evolve_adaptive( $m, \@rho, 1.0, 1e-9, \@out, \@work );
    printf "%.4f %d\n", $out[3]{re}, $steps;

Output:

    0.3679 17

=head2 evolve_adaptive_f32

Single precision form of L</evolve_adaptive>. Use C<< evolve_adaptive_f32( model, rho0, t, tol, out, work ) >>.
The inputs, limits, outputs and errors are the same as for L</evolve_adaptive>.
Numbers pass through C<float>. Use C<evolve_adaptive_f32> in the example above.

=head2 normalize_ket

Scales a state vector so its length is 1.

Call form: C<< normalize_ket( d, psi, out ) >>, with C<< use Math::RiceMath::Lindblad qw(normalize_ket); >>.

Inputs:

C<< d >> - Type: integer. Unit: none (count). Meaning: matrix size (a count, no unit). Limits: a whole number from 1 to 16.

C<< psi >> - Type: array reference. Unit: none. Meaning: a vector. Limits: C<< d >> complex numbers, finite.

C<< out >> - Type: array reference. Unit: none. Meaning: room for C<< d >> complex numbers. Limits: finite numbers only.

Returns: C<< out >> holds the scaled vector. The function returns the old length. In Perl: Write the normalized ket; return its original norm. Output arrays change only when the call succeeds.

Errors: It fails when: C<< d >> is out of range; C<< psi >> is not finite; C<< out >> is too short; C<< psi >> is the zero vector. The call throws a C<< Math::RiceMath::Lindblad::Error::InvalidInput >> or C<< Math::RiceMath::Lindblad::Error::NoValue >> object. Correct the input that its C<< field >> names.

Method: It divides the vector by its length.

Example:

    use Math::RiceMath::Lindblad qw(normalize_ket);
    my @psi = (3, { re => 0, im => 4 });
    my @out = map { { re => 0, im => 0 } } 1 .. 2;
    my $norm = normalize_ket( 2, \@psi, \@out );
    printf "%.4f %.4f %.4f\n", $norm, $out[0]{re}, $out[1]{im};

Output:

    5.0000 0.6000 0.8000

=head2 normalize_ket_f32

Single precision form of L</normalize_ket>. Use C<< normalize_ket_f32( d, psi, out ) >>.
The inputs, limits, outputs and errors are the same as for L</normalize_ket>.
Numbers pass through C<float>. Use C<normalize_ket_f32> in the example above.

=head2 jump_probabilities

Tells you how likely each loss channel is to fire now.

Call form: C<< jump_probabilities( model, psi, out ) >>, with C<< use Math::RiceMath::Lindblad qw(jump_probabilities); >>.

Inputs:

C<< model >> - Type: hash reference. Unit: none. Meaning: the model. Limits: finite numbers only.

C<< psi >> - Type: array reference. Unit: none. Meaning: a state vector. Limits: C<< d >> complex numbers.

C<< out >> - Type: array reference. Unit: none. Meaning: room for one real number for each jump matrix. Limits: finite numbers only.

Returns: C<< out[k] >> is the rate of channel k, in 1 per unit time. The function returns the total. In Perl: Write jump rates; return their total. Output arrays change only when the call succeeds.

Errors: It fails when: C<< psi >> is not finite, or C<< out >> is too short. The call throws a C<< Math::RiceMath::Lindblad::Error::InvalidInput >> or C<< Math::RiceMath::Lindblad::Error::NoValue >> object. Correct the input that its C<< field >> names.

Method: It takes rate k times the squared length of jump matrix k applied to C<< psi >>.

Example:

    use Math::RiceMath::Lindblad qw(jump_probabilities);
    my $m = { d => 2, h => [ (0) x 4 ], jumps => [ 0, 1, 0, 0 ], rates => [1] };
    my @psi = (0, 1);
    my @out = (0) x 1;
    my $total = jump_probabilities( $m, \@psi, \@out );
    printf "%.4f %.4f\n", $total, $out[0];

Output:

    1.0000 1.0000

=head2 jump_probabilities_f32

Single precision form of L</jump_probabilities>. Use C<< jump_probabilities_f32( model, psi, out ) >>.
The inputs, limits, outputs and errors are the same as for L</jump_probabilities>.
Numbers pass through C<float>. Use C<jump_probabilities_f32> in the example above.

=head2 apply_jump

Gives the state right after one loss channel fired.

Call form: C<< apply_jump( model, which, psi, out ) >>, with C<< use Math::RiceMath::Lindblad qw(apply_jump); >>.

Inputs:

C<< model >> - Type: hash reference. Unit: none. Meaning: the model. Limits: finite numbers only.

C<< which >> - Type: integer. Unit: none (index from 0). Meaning: the channel number. Limits: below C<< jump_count >>.

C<< psi >> - Type: array reference. Unit: none. Meaning: a state vector. Limits: C<< d >> complex numbers.

C<< out >> - Type: array reference. Unit: none. Meaning: room for C<< d >> complex numbers. Limits: finite numbers only.

Returns: C<< out >> holds the new vector with length 1. In Perl: Write the state after the selected jump. Output arrays change only when the call succeeds.

Errors: It fails when: C<< which >> is too large; C<< psi >> is not finite; C<< out >> is too short; the channel gives the zero vector. The call throws a C<< Math::RiceMath::Lindblad::Error::InvalidInput >> or C<< Math::RiceMath::Lindblad::Error::NoValue >> object. Correct the input that its C<< field >> names.

Method: It applies the jump matrix and scales the result to length 1.

Example:

    use Math::RiceMath::Lindblad qw(apply_jump);
    my $m = { d => 2, h => [ (0) x 4 ], jumps => [ 0, 1, 0, 0 ], rates => [1] };
    my @psi = (0, 1);
    my @out = map { { re => 0, im => 0 } } 1 .. 2;
    apply_jump( $m, 0, \@psi, \@out );
    printf "%.4f %.4f\n", $out[0]{re}, $out[1]{re};

Output:

    1.0000 0.0000

=head2 apply_jump_f32

Single precision form of L</apply_jump>. Use C<< apply_jump_f32( model, which, psi, out ) >>.
The inputs, limits, outputs and errors are the same as for L</apply_jump>.
Numbers pass through C<float>. Use C<apply_jump_f32> in the example above.

=head2 expectation

Tells you the average value that a measurement gives on a state. Use it to read out a number such as the mean energy.

Call form: C<< expectation( d, op, rho ) >>, with C<< use Math::RiceMath::Lindblad qw(expectation); >>.

Inputs:

C<< d >> - Type: integer. Unit: none (count). Meaning: matrix size (a count, no unit). Limits: a whole number from 1 to 16.

C<< op >> - Type: array reference. Unit: none. Meaning: the measurement matrix. Limits: C<< d*d >> complex numbers.

C<< rho >> - Type: array reference. Unit: none. Meaning: the state. Limits: C<< d*d >> complex numbers.

Returns: One complex number, Tr(op rho). For a Hermitian C<< op >> the imaginary part is near 0. In Perl: Return Tr(op rho). Output arrays change only when the call succeeds.

Errors: It fails when: C<< d >> is 0 or above 16, or an entry is NaN or infinite. The call throws a C<< Math::RiceMath::Lindblad::Error::InvalidInput >> or C<< Math::RiceMath::Lindblad::Error::NoValue >> object. Correct the input that its C<< field >> names.

Method: It sums op[i][j] times rho[j][i].

Example:

    use Math::RiceMath::Lindblad qw(expectation);
    my @op = (1, 0, 0, -1);
    my @rho = (0, 0, 0, 1);
    my $v = expectation( 2, \@op, \@rho );
    printf "%.4f %.4f\n", $v->{re}, $v->{im};

Output:

    -1.0000 0.0000

=head2 expectation_f32

Single precision form of L</expectation>. Use C<< expectation_f32( d, op, rho ) >>.
The inputs, limits, outputs and errors are the same as for L</expectation>.
Numbers pass through C<float>. Use C<expectation_f32> in the example above.

=head2 trace_of

Tells you the total of the diagonal. Use it to check that a state still has total 1.

Call form: C<< trace_of( d, a ) >>, with C<< use Math::RiceMath::Lindblad qw(trace_of); >>.

Inputs:

C<< d >> - Type: integer. Unit: none (count). Meaning: matrix size (a count, no unit). Limits: a whole number from 1 to 16.

C<< a >> - Type: array reference. Unit: none. Meaning: a matrix. Limits: C<< d*d >> complex numbers.

Returns: One complex number. In Perl: Return the complex trace. Output arrays change only when the call succeeds.

Errors: It fails when: C<< d >> is 0 or above 16, or an entry is NaN or infinite. The call throws a C<< Math::RiceMath::Lindblad::Error::InvalidInput >> or C<< Math::RiceMath::Lindblad::Error::NoValue >> object. Correct the input that its C<< field >> names.

Method: It sums the diagonal.

Example:

    use Math::RiceMath::Lindblad qw(trace_of);
    my @rho = (0, 0, 0, 1);
    my $v = trace_of( 2, \@rho );
    printf "%.4f %.4f\n", $v->{re}, $v->{im};

Output:

    1.0000 0.0000

=head2 trace_of_f32

Single precision form of L</trace_of>. Use C<< trace_of_f32( d, a ) >>.
The inputs, limits, outputs and errors are the same as for L</trace_of>.
Numbers pass through C<float>. Use C<trace_of_f32> in the example above.

=head2 hermiticity_defect

Tells you how far a matrix is from being Hermitian. Use it to find rounding damage in a state.

Call form: C<< hermiticity_defect( d, a ) >>, with C<< use Math::RiceMath::Lindblad qw(hermiticity_defect); >>.

Inputs:

C<< d >> - Type: integer. Unit: none (count). Meaning: matrix size (a count, no unit). Limits: a whole number from 1 to 16.

C<< a >> - Type: array reference. Unit: none. Meaning: a matrix. Limits: C<< d*d >> complex numbers.

Returns: A real number at least 0; 0 means Hermitian. In Perl: Return the Hermiticity defect. Output arrays change only when the call succeeds.

Errors: It fails when: C<< d >> is 0 or above 16, or an entry is NaN or infinite. The call throws a C<< Math::RiceMath::Lindblad::Error::InvalidInput >> or C<< Math::RiceMath::Lindblad::Error::NoValue >> object. Correct the input that its C<< field >> names.

Method: It takes the largest size of a[i][j] minus the conjugate of a[j][i].

Example:

    use Math::RiceMath::Lindblad qw(hermiticity_defect);
    my @a = (0, 1, 0, 0);
    my $v = hermiticity_defect( 2, \@a );
    printf "%.4f\n", $v;

Output:

    1.0000

=head2 hermiticity_defect_f32

Single precision form of L</hermiticity_defect>. Use C<< hermiticity_defect_f32( d, a ) >>.
The inputs, limits, outputs and errors are the same as for L</hermiticity_defect>.
Numbers pass through C<float>. Use C<hermiticity_defect_f32> in the example above.

=head2 purity_of

Tells you if a state is pure or mixed. 1 means pure; a lower number means more mixed.

Call form: C<< purity_of( d, rho ) >>, with C<< use Math::RiceMath::Lindblad qw(purity_of); >>.

Inputs:

C<< d >> - Type: integer. Unit: none (count). Meaning: matrix size (a count, no unit). Limits: a whole number from 1 to 16.

C<< rho >> - Type: array reference. Unit: none. Meaning: the state. Limits: C<< d*d >> complex numbers.

Returns: A real number, 1/d to 1 for a true state. In Perl: Return the purity. Output arrays change only when the call succeeds.

Errors: It fails when: C<< d >> is 0 or above 16, or an entry is NaN or infinite. The call throws a C<< Math::RiceMath::Lindblad::Error::InvalidInput >> or C<< Math::RiceMath::Lindblad::Error::NoValue >> object. Correct the input that its C<< field >> names.

Method: It sums rho[i][j] times rho[j][i] and takes the real part.

Example:

    use Math::RiceMath::Lindblad qw(purity_of);
    my @mix = (0.5, 0, 0, 0.5);
    my $v = purity_of( 2, \@mix );
    printf "%.4f\n", $v;

Output:

    0.5000

=head2 purity_of_f32

Single precision form of L</purity_of>. Use C<< purity_of_f32( d, rho ) >>.
The inputs, limits, outputs and errors are the same as for L</purity_of>.
Numbers pass through C<float>. Use C<purity_of_f32> in the example above.

=head2 hermitian_eigenvalues

Gives the basic energy-like numbers of a Hermitian matrix, smallest first. Use it to see the spectrum.

Call form: C<< hermitian_eigenvalues( d, a, out, work ) >>, with C<< use Math::RiceMath::Lindblad qw(hermitian_eigenvalues); >>.

Inputs:

C<< d >> - Type: integer. Unit: none (count). Meaning: matrix size (a count, no unit). Limits: a whole number from 1 to 16.

C<< a >> - Type: array reference. Unit: none. Meaning: a Hermitian matrix. Limits: C<< d*d >> complex numbers.

C<< out >> - Type: array reference. Unit: none. Meaning: room for C<< d >> real numbers. Limits: finite numbers only.

C<< work >> - Type: array reference. Unit: none. Meaning: scratch space of C<< d*d >> complex numbers. Limits: finite numbers only.

Returns: C<< out >> holds the eigenvalues in rising order. In Perl: Write ascending eigenvalues. Output arrays change only when the call succeeds.

Errors: It fails when: C<< d >> is 0 or above 16; C<< a >> is not Hermitian or has a NaN or infinite entry; a slice is too short; the method does not converge. The call throws a C<< Math::RiceMath::Lindblad::Error::InvalidInput >> or C<< Math::RiceMath::Lindblad::Error::NoValue >> object. Correct the input that its C<< field >> names.

Method: It uses the cyclic Jacobi method with at most 64 sweeps.

Example:

    use Math::RiceMath::Lindblad qw(hermitian_eigenvalues);
    my @a = (2, 1, 1, 2);
    my @out = (0) x 2;
    my @work = map { { re => 0, im => 0 } } 1 .. 64;
    hermitian_eigenvalues( 2, \@a, \@out, \@work );
    printf "%.4f %.4f\n", $out[0], $out[1];

Output:

    1.0000 3.0000

=head2 hermitian_eigenvalues_f32

Single precision form of L</hermitian_eigenvalues>. Use C<< hermitian_eigenvalues_f32( d, a, out, work ) >>.
The inputs, limits, outputs and errors are the same as for L</hermitian_eigenvalues>.
Numbers pass through C<float>. Use C<hermitian_eigenvalues_f32> in the example above.

=head2 von_neumann_entropy

Tells you how mixed a state is, in one number. 0 means pure; larger means more mixed.

Call form: C<< von_neumann_entropy( d, rho, work ) >>, with C<< use Math::RiceMath::Lindblad qw(von_neumann_entropy); >>.

Inputs:

C<< d >> - Type: integer. Unit: none (count). Meaning: matrix size (a count, no unit). Limits: a whole number from 1 to 16.

C<< rho >> - Type: array reference. Unit: none. Meaning: the state. Limits: Hermitian, C<< d*d >> complex numbers.

C<< work >> - Type: array reference. Unit: none. Meaning: scratch space of C<< d*d + d >> complex numbers. Limits: finite numbers only.

Returns: A real number from 0 to ln(d), in natural units. In Perl: Return the entropy. Output arrays change only when the call succeeds.

Errors: It fails when: C<< d >> is 0 or above 16; C<< rho >> is not Hermitian or has a NaN or infinite entry; C<< work >> is too short; the method does not converge. The call throws a C<< Math::RiceMath::Lindblad::Error::InvalidInput >> or C<< Math::RiceMath::Lindblad::Error::NoValue >> object. Correct the input that its C<< field >> names.

Method: It finds the eigenvalues and sums minus lambda times ln(lambda).

Example:

    use Math::RiceMath::Lindblad qw(von_neumann_entropy);
    my @mix = (0.5, 0, 0, 0.5);
    my @work = map { { re => 0, im => 0 } } 1 .. 64;
    my $v = von_neumann_entropy( 2, \@mix, \@work );
    printf "%.4f\n", $v;

Output:

    0.6931

=head2 von_neumann_entropy_f32

Single precision form of L</von_neumann_entropy>. Use C<< von_neumann_entropy_f32( d, rho, work ) >>.
The inputs, limits, outputs and errors are the same as for L</von_neumann_entropy>.
Numbers pass through C<float>. Use C<von_neumann_entropy_f32> in the example above.

=head2 trace_distance

Tells you how well you can tell two states apart. 0 means equal; 1 means fully different.

Call form: C<< trace_distance( d, rho, sigma, work ) >>, with C<< use Math::RiceMath::Lindblad qw(trace_distance); >>.

Inputs:

C<< d >> - Type: integer. Unit: none (count). Meaning: matrix size (a count, no unit). Limits: a whole number from 1 to 16.

C<< rho >> - Type: array reference. Unit: none. Meaning: . Limits: C<< sigma >>: two Hermitian states, C<< d*d >> complex numbers each.

C<< work >> - Type: array reference. Unit: none. Meaning: scratch space of C<< d*d + d >> complex numbers. Limits: finite numbers only.

Returns: A real number from 0 to 1 for true states. In Perl: Return trace distance. Output arrays change only when the call succeeds.

Errors: It fails when: C<< d >> is 0 or above 16; an input is not Hermitian or has a NaN or infinite entry; C<< work >> is too short; the method does not converge. The call throws a C<< Math::RiceMath::Lindblad::Error::InvalidInput >> or C<< Math::RiceMath::Lindblad::Error::NoValue >> object. Correct the input that its C<< field >> names.

Method: It takes half of the sum of the sizes of the eigenvalues of rho minus sigma.

Example:

    use Math::RiceMath::Lindblad qw(trace_distance);
    my @rho = (0, 0, 0, 1);
    my @sigma = (1, 0, 0, 0);
    my @work = map { { re => 0, im => 0 } } 1 .. 64;
    my $v = trace_distance( 2, \@rho, \@sigma, \@work );
    printf "%.4f\n", $v;

Output:

    1.0000

=head2 trace_distance_f32

Single precision form of L</trace_distance>. Use C<< trace_distance_f32( d, rho, sigma, work ) >>.
The inputs, limits, outputs and errors are the same as for L</trace_distance>.
Numbers pass through C<float>. Use C<trace_distance_f32> in the example above.

=head2 hermitian_eigensystem

Gives the eigenvalues and the matching eigenvectors of a Hermitian matrix. Use it when you need the directions too.

Call form: C<< hermitian_eigensystem( d, a, values, vectors, work ) >>, with C<< use Math::RiceMath::Lindblad qw(hermitian_eigensystem); >>.

Inputs:

C<< d >> - Type: integer. Unit: none (count). Meaning: matrix size (a count, no unit). Limits: a whole number from 1 to 16.

C<< a >> - Type: array reference. Unit: none. Meaning: a Hermitian matrix. Limits: C<< d*d >> complex numbers.

C<< values >> - Type: array reference. Unit: none. Meaning: room for C<< d >> real numbers. Limits: finite numbers only.

C<< vectors >> - Type: array reference. Unit: none. Meaning: room for C<< d*d >> complex numbers. Limits: finite numbers only.

C<< work >> - Type: array reference. Unit: none. Meaning: scratch space of C<< d*d >> complex numbers. Limits: finite numbers only.

Returns: C<< values >> in rising order; column k of C<< vectors >> belongs to value k. In Perl: Write eigenvalues and eigenvector columns. Output arrays change only when the call succeeds.

Errors: It fails when: The same causes as C<< hermitian_eigenvalues >>, or C<< vectors >> is too short. The call throws a C<< Math::RiceMath::Lindblad::Error::InvalidInput >> or C<< Math::RiceMath::Lindblad::Error::NoValue >> object. Correct the input that its C<< field >> names.

Method: It uses the cyclic Jacobi method and keeps the rotations.

Example:

    use Math::RiceMath::Lindblad qw(hermitian_eigensystem);
    my @a = (2, 1, 1, 2);
    my @values = (0) x 2;
    my @vectors = map { { re => 0, im => 0 } } 1 .. 4;
    my @work = map { { re => 0, im => 0 } } 1 .. 64;
    hermitian_eigensystem( 2, \@a, \@values, \@vectors, \@work );
    printf "%.4f %.4f %.4f %.4f\n", $values[0], $values[1], $vectors[0]{re}, $vectors[1]{re};

Output:

    1.0000 3.0000 0.7071 0.7071

=head2 hermitian_eigensystem_f32

Single precision form of L</hermitian_eigensystem>. Use C<< hermitian_eigensystem_f32( d, a, values, vectors, work ) >>.
The inputs, limits, outputs and errors are the same as for L</hermitian_eigensystem>.
Numbers pass through C<float>. Use C<hermitian_eigensystem_f32> in the example above.

=head2 state_fidelity

Tells you how close two states are. 1 means equal; 0 means fully different.

Call form: C<< state_fidelity( d, rho, sigma, work ) >>, with C<< use Math::RiceMath::Lindblad qw(state_fidelity); >>.

Inputs:

C<< d >> - Type: integer. Unit: none (count). Meaning: matrix size (a count, no unit). Limits: a whole number from 1 to 16.

C<< rho >> - Type: array reference. Unit: none. Meaning: . Limits: C<< sigma >>: two Hermitian states, C<< d*d >> complex numbers each.

C<< work >> - Type: array reference. Unit: none. Meaning: scratch space of C<< 4*d*d >> complex numbers. Limits: finite numbers only.

Returns: A real number from 0 to 1 for true states (the squared Uhlmann fidelity). In Perl: Return state fidelity. Output arrays change only when the call succeeds.

Errors: It fails when: C<< d >> is 0 or above 16; an input is not Hermitian or has a NaN or infinite entry; C<< work >> is too short; the method does not converge. The call throws a C<< Math::RiceMath::Lindblad::Error::InvalidInput >> or C<< Math::RiceMath::Lindblad::Error::NoValue >> object. Correct the input that its C<< field >> names.

Method: It computes the square of the sum of the square roots of the eigenvalues of sqrt(rho) sigma sqrt(rho).

Example:

    use Math::RiceMath::Lindblad qw(state_fidelity);
    my @rho = (0, 0, 0, 1);
    my @mix = (0.5, 0, 0, 0.5);
    my @work = map { { re => 0, im => 0 } } 1 .. 64;
    my $v = state_fidelity( 2, \@rho, \@mix, \@work );
    printf "%.4f\n", $v;

Output:

    0.5000

=head2 state_fidelity_f32

Single precision form of L</state_fidelity>. Use C<< state_fidelity_f32( d, rho, sigma, work ) >>.
The inputs, limits, outputs and errors are the same as for L</state_fidelity>.
Numbers pass through C<float>. Use C<state_fidelity_f32> in the example above.

=head2 destroy

Builds the matrix that removes one quantum from a mode. Use it as a loss channel or to build other operators.

Call form: C<< destroy( d, out ) >>, with C<< use Math::RiceMath::Lindblad qw(destroy); >>.

Inputs:

C<< d >> - Type: integer. Unit: none (count). Meaning: matrix size (a count, no unit). Limits: a whole number from 1 to 16.

C<< out >> - Type: array reference. Unit: none. Meaning: room for C<< d*d >> complex numbers. Limits: finite numbers only.

Returns: C<< out >> holds the matrix, row by row. In Perl: Write the oscillator annihilation operator. Output arrays change only when the call succeeds.

Errors: It fails when: C<< d >> is 0 or above 16, or C<< out >> is too short. The call throws a C<< Math::RiceMath::Lindblad::Error::InvalidInput >> or C<< Math::RiceMath::Lindblad::Error::NoValue >> object. Correct the input that its C<< field >> names.

Method: It puts the square root of n on the line just above the diagonal.

Example:

    use Math::RiceMath::Lindblad qw(destroy);
    my @out = map { { re => 0, im => 0 } } 1 .. 9;
    destroy( 3, \@out );
    printf "%.4f\n", $out[1]{re};

Output:

    1.0000

=head2 destroy_f32

Single precision form of L</destroy>. Use C<< destroy_f32( d, out ) >>.
The inputs, limits, outputs and errors are the same as for L</destroy>.
Numbers pass through C<float>. Use C<destroy_f32> in the example above.

=head2 create

Builds the matrix that adds one quantum to a mode. Use it with C<< destroy >> to build drive terms.

Call form: C<< create( d, out ) >>, with C<< use Math::RiceMath::Lindblad qw(create); >>.

Inputs:

C<< d >> - Type: integer. Unit: none (count). Meaning: matrix size (a count, no unit). Limits: a whole number from 1 to 16.

C<< out >> - Type: array reference. Unit: none. Meaning: room for C<< d*d >> complex numbers. Limits: finite numbers only.

Returns: C<< out >> holds the matrix, row by row. In Perl: Write the oscillator creation operator. Output arrays change only when the call succeeds.

Errors: It fails when: C<< d >> is 0 or above 16, or C<< out >> is too short. The call throws a C<< Math::RiceMath::Lindblad::Error::InvalidInput >> or C<< Math::RiceMath::Lindblad::Error::NoValue >> object. Correct the input that its C<< field >> names.

Method: It puts the square root of n on the line just below the diagonal.

Example:

    use Math::RiceMath::Lindblad qw(create);
    my @out = map { { re => 0, im => 0 } } 1 .. 9;
    create( 3, \@out );
    printf "%.4f\n", $out[3]{re};

Output:

    1.0000

=head2 create_f32

Single precision form of L</create>. Use C<< create_f32( d, out ) >>.
The inputs, limits, outputs and errors are the same as for L</create>.
Numbers pass through C<float>. Use C<create_f32> in the example above.

=head2 number_operator

Builds the matrix that counts the quanta. Use it to read the mean number of quanta with C<< expectation >>.

Call form: C<< number_operator( d, out ) >>, with C<< use Math::RiceMath::Lindblad qw(number_operator); >>.

Inputs:

C<< d >> - Type: integer. Unit: none (count). Meaning: matrix size (a count, no unit). Limits: a whole number from 1 to 16.

C<< out >> - Type: array reference. Unit: none. Meaning: room for C<< d*d >> complex numbers. Limits: finite numbers only.

Returns: C<< out >> holds the matrix, row by row. In Perl: Write the oscillator number operator. Output arrays change only when the call succeeds.

Errors: It fails when: C<< d >> is 0 or above 16, or C<< out >> is too short. The call throws a C<< Math::RiceMath::Lindblad::Error::InvalidInput >> or C<< Math::RiceMath::Lindblad::Error::NoValue >> object. Correct the input that its C<< field >> names.

Method: It puts 0, 1, 2 and so on on the diagonal.

Example:

    use Math::RiceMath::Lindblad qw(number_operator);
    my @out = map { { re => 0, im => 0 } } 1 .. 9;
    number_operator( 3, \@out );
    printf "%.4f\n", $out[8]{re};

Output:

    2.0000

=head2 number_operator_f32

Single precision form of L</number_operator>. Use C<< number_operator_f32( d, out ) >>.
The inputs, limits, outputs and errors are the same as for L</number_operator>.
Numbers pass through C<float>. Use C<number_operator_f32> in the example above.

=head2 thermal_state

Builds the state of a mode in heat balance. Use it as a start state, or to compare with a steady state.

Call form: C<< thermal_state( d, nbar, out ) >>, with C<< use Math::RiceMath::Lindblad qw(thermal_state); >>.

Inputs:

C<< d >> - Type: integer. Unit: none (count). Meaning: matrix size (a count, no unit). Limits: a whole number from 1 to 16.

C<< nbar >> - Type: number. Unit: none (mean count). Meaning: the mean number of quanta (no unit). Limits: finite, at least 0.

C<< out >> - Type: array reference. Unit: none. Meaning: room for C<< d*d >> complex numbers. Limits: finite numbers only.

Returns: C<< out >> holds a diagonal matrix with trace 1. In Perl: Write a normalized truncated thermal state. Output arrays change only when the call succeeds.

Errors: It fails when: C<< d >> is 0 or above 16, C<< nbar >> is negative or not finite, or C<< out >> is too short. The call throws a C<< Math::RiceMath::Lindblad::Error::InvalidInput >> or C<< Math::RiceMath::Lindblad::Error::NoValue >> object. Correct the input that its C<< field >> names.

Method: It uses weights q^n with q = nbar/(1+nbar) and scales them to sum 1.

Example:

    use Math::RiceMath::Lindblad qw(thermal_state);
    my @out = map { { re => 0, im => 0 } } 1 .. 4;
    thermal_state( 2, 1.0, \@out );
    printf "%.4f %.4f\n", $out[0]{re}, $out[3]{re};

Output:

    0.6667 0.3333

=head2 thermal_state_f32

Single precision form of L</thermal_state>. Use C<< thermal_state_f32( d, nbar, out ) >>.
The inputs, limits, outputs and errors are the same as for L</thermal_state>.
Numbers pass through C<float>. Use C<thermal_state_f32> in the example above.

=head2 coherent_ket

Builds the state of a mode that acts most like a classical wave. Use it as a start state.

Call form: C<< coherent_ket( d, alpha, out ) >>, with C<< use Math::RiceMath::Lindblad qw(coherent_ket); >>.

Inputs:

C<< d >> - Type: integer. Unit: none (count). Meaning: matrix size (a count, no unit). Limits: a whole number from 1 to 16.

C<< alpha >> - Type: number or C<< {re, im} >> hash. Unit: none. Meaning: a complex number. Limits: finite, with size at most 64.

C<< out >> - Type: array reference. Unit: none. Meaning: room for C<< d >> complex numbers. Limits: finite numbers only.

Returns: C<< out >> holds a vector with length 1. In Perl: Write a normalized truncated coherent ket; alpha is a complex number or re/im hash. Output arrays change only when the call succeeds.

Errors: It fails when: C<< d >> is 0 or above 16, C<< alpha >> is not finite or larger than 64, or C<< out >> is too short. The call throws a C<< Math::RiceMath::Lindblad::Error::InvalidInput >> or C<< Math::RiceMath::Lindblad::Error::NoValue >> object. Correct the input that its C<< field >> names.

Method: It uses alpha^n / sqrt(n!) and scales the vector to length 1 over the C<< d >> levels.

Example:

    use Math::RiceMath::Lindblad qw(coherent_ket);
    my @out = map { { re => 0, im => 0 } } 1 .. 3;
    coherent_ket( 3, { re => 1, im => 0 }, \@out );
    printf "%.4f %.4f %.4f\n", $out[0]{re}, $out[1]{re}, $out[2]{re};

Output:

    0.6325 0.6325 0.4472

=head2 coherent_ket_f32

Single precision form of L</coherent_ket>. Use C<< coherent_ket_f32( d, alpha, out ) >>.
The inputs, limits, outputs and errors are the same as for L</coherent_ket>.
Numbers pass through C<float>. Use C<coherent_ket_f32> in the example above.

=head2 spin_z

Builds the spin matrix for the z direction, for spin j = (d-1)/2. Use it as an energy term in a magnetic field.

Call form: C<< spin_z( d, out ) >>, with C<< use Math::RiceMath::Lindblad qw(spin_z); >>.

Inputs:

C<< d >> - Type: integer. Unit: none (count). Meaning: matrix size (a count, no unit). Limits: a whole number from 1 to 16.

C<< out >> - Type: array reference. Unit: none. Meaning: room for C<< d*d >> complex numbers. Limits: finite numbers only.

Returns: C<< out >> holds the matrix, row by row. In Perl: Write J_z in ascending magnetic order. Output arrays change only when the call succeeds.

Errors: It fails when: C<< d >> is 0 or above 16, or C<< out >> is too short. The call throws a C<< Math::RiceMath::Lindblad::Error::InvalidInput >> or C<< Math::RiceMath::Lindblad::Error::NoValue >> object. Correct the input that its C<< field >> names.

Method: It puts the values from -j to +j on the diagonal.

Example:

    use Math::RiceMath::Lindblad qw(spin_z);
    my @out = map { { re => 0, im => 0 } } 1 .. 4;
    spin_z( 2, \@out );
    printf "%.4f\n", $out[0]{re};

Output:

    -0.5000

=head2 spin_z_f32

Single precision form of L</spin_z>. Use C<< spin_z_f32( d, out ) >>.
The inputs, limits, outputs and errors are the same as for L</spin_z>.
Numbers pass through C<float>. Use C<spin_z_f32> in the example above.

=head2 spin_raise

Builds the spin matrix that raises the spin value by one step. Use it to build C<< spin_x >> and C<< spin_y >>, or as a drive.

Call form: C<< spin_raise( d, out ) >>, with C<< use Math::RiceMath::Lindblad qw(spin_raise); >>.

Inputs:

C<< d >> - Type: integer. Unit: none (count). Meaning: matrix size (a count, no unit). Limits: a whole number from 1 to 16.

C<< out >> - Type: array reference. Unit: none. Meaning: room for C<< d*d >> complex numbers. Limits: finite numbers only.

Returns: C<< out >> holds the matrix, row by row. In Perl: Write J_+ in ascending magnetic order. Output arrays change only when the call succeeds.

Errors: It fails when: C<< d >> is 0 or above 16, or C<< out >> is too short. The call throws a C<< Math::RiceMath::Lindblad::Error::InvalidInput >> or C<< Math::RiceMath::Lindblad::Error::NoValue >> object. Correct the input that its C<< field >> names.

Method: It fills the line below the diagonal with sqrt((k+1)(d-1-k)).

Example:

    use Math::RiceMath::Lindblad qw(spin_raise);
    my @out = map { { re => 0, im => 0 } } 1 .. 4;
    spin_raise( 2, \@out );
    printf "%.4f\n", $out[1]{re};

Output:

    0.0000

=head2 spin_raise_f32

Single precision form of L</spin_raise>. Use C<< spin_raise_f32( d, out ) >>.
The inputs, limits, outputs and errors are the same as for L</spin_raise>.
Numbers pass through C<float>. Use C<spin_raise_f32> in the example above.

=head2 spin_lower

Builds the spin matrix that lowers the spin value by one step. Use it as a loss channel for a spin.

Call form: C<< spin_lower( d, out ) >>, with C<< use Math::RiceMath::Lindblad qw(spin_lower); >>.

Inputs:

C<< d >> - Type: integer. Unit: none (count). Meaning: matrix size (a count, no unit). Limits: a whole number from 1 to 16.

C<< out >> - Type: array reference. Unit: none. Meaning: room for C<< d*d >> complex numbers. Limits: finite numbers only.

Returns: C<< out >> holds the matrix, row by row. In Perl: Write J_- in ascending magnetic order. Output arrays change only when the call succeeds.

Errors: It fails when: C<< d >> is 0 or above 16, or C<< out >> is too short. The call throws a C<< Math::RiceMath::Lindblad::Error::InvalidInput >> or C<< Math::RiceMath::Lindblad::Error::NoValue >> object. Correct the input that its C<< field >> names.

Method: It is the transpose of C<< spin_raise >>.

Example:

    use Math::RiceMath::Lindblad qw(spin_lower);
    my @out = map { { re => 0, im => 0 } } 1 .. 4;
    spin_lower( 2, \@out );
    printf "%.4f\n", $out[2]{re};

Output:

    0.0000

=head2 spin_lower_f32

Single precision form of L</spin_lower>. Use C<< spin_lower_f32( d, out ) >>.
The inputs, limits, outputs and errors are the same as for L</spin_lower>.
Numbers pass through C<float>. Use C<spin_lower_f32> in the example above.

=head2 spin_x

Builds the spin matrix for the x direction. Use it as a drive term.

Call form: C<< spin_x( d, out ) >>, with C<< use Math::RiceMath::Lindblad qw(spin_x); >>.

Inputs:

C<< d >> - Type: integer. Unit: none (count). Meaning: matrix size (a count, no unit). Limits: a whole number from 1 to 16.

C<< out >> - Type: array reference. Unit: none. Meaning: room for C<< d*d >> complex numbers. Limits: finite numbers only.

Returns: C<< out >> holds the matrix, row by row. In Perl: Write J_x in ascending magnetic order. Output arrays change only when the call succeeds.

Errors: It fails when: C<< d >> is 0 or above 16, or C<< out >> is too short. The call throws a C<< Math::RiceMath::Lindblad::Error::InvalidInput >> or C<< Math::RiceMath::Lindblad::Error::NoValue >> object. Correct the input that its C<< field >> names.

Method: It is half of the sum of C<< spin_raise >> and C<< spin_lower >>.

Example:

    use Math::RiceMath::Lindblad qw(spin_x);
    my @out = map { { re => 0, im => 0 } } 1 .. 4;
    spin_x( 2, \@out );
    printf "%.4f\n", $out[1]{re};

Output:

    0.5000

=head2 spin_x_f32

Single precision form of L</spin_x>. Use C<< spin_x_f32( d, out ) >>.
The inputs, limits, outputs and errors are the same as for L</spin_x>.
Numbers pass through C<float>. Use C<spin_x_f32> in the example above.

=head2 spin_y

Builds the spin matrix for the y direction. Use it as a drive term.

Call form: C<< spin_y( d, out ) >>, with C<< use Math::RiceMath::Lindblad qw(spin_y); >>.

Inputs:

C<< d >> - Type: integer. Unit: none (count). Meaning: matrix size (a count, no unit). Limits: a whole number from 1 to 16.

C<< out >> - Type: array reference. Unit: none. Meaning: room for C<< d*d >> complex numbers. Limits: finite numbers only.

Returns: C<< out >> holds the matrix, row by row. In Perl: Write J_y in ascending magnetic order. Output arrays change only when the call succeeds.

Errors: It fails when: C<< d >> is 0 or above 16, or C<< out >> is too short. The call throws a C<< Math::RiceMath::Lindblad::Error::InvalidInput >> or C<< Math::RiceMath::Lindblad::Error::NoValue >> object. Correct the input that its C<< field >> names.

Method: It is the difference of C<< spin_raise >> and C<< spin_lower >>, divided by 2i.

Example:

    use Math::RiceMath::Lindblad qw(spin_y);
    my @out = map { { re => 0, im => 0 } } 1 .. 4;
    spin_y( 2, \@out );
    printf "%.4f\n", $out[1]{im};

Output:

    0.5000

=head2 spin_y_f32

Single precision form of L</spin_y>. Use C<< spin_y_f32( d, out ) >>.
The inputs, limits, outputs and errors are the same as for L</spin_y>.
Numbers pass through C<float>. Use C<spin_y_f32> in the example above.

=head2 propagator

Builds the matrix that moves any state forward by a time t. Use it when you move many states by the same time.

Call form: C<< propagator( model, t, out, work ) >>, with C<< use Math::RiceMath::Lindblad qw(propagator); >>.

Inputs:

C<< model >> - Type: hash reference. Unit: none. Meaning: the model. Limits: finite numbers only.

C<< t >> - Type: number. Unit: time. Meaning: time. Limits: finite, any sign.

C<< out >> - Type: array reference. Unit: none. Meaning: room for C<< d^2 * d^2 >> complex numbers. Limits: finite numbers only.

C<< work >> - Type: array reference. Unit: none. Meaning: scratch space. Limits: finite numbers only.

Returns: The matrix exp(S t) of the Liouvillian S. In Perl: Write the exact propagator. Output arrays change only when the call succeeds.

Errors: It fails when: C<< t >> is not finite; a slice is too short; the result overflows. The call throws a C<< Math::RiceMath::Lindblad::Error::InvalidInput >> or C<< Math::RiceMath::Lindblad::Error::NoValue >> object. Correct the input that its C<< field >> names.

Method: It takes the matrix exponential of the Liouvillian times t.

Example:

    use Math::RiceMath::Lindblad qw(propagator);
    my $m = { d => 2, h => [ (0) x 4 ], jumps => [ 0, 1, 0, 0 ], rates => [1] };
    my @out = map { { re => 0, im => 0 } } 1 .. 16;
    my @work = map { { re => 0, im => 0 } } 1 .. 256;
    propagator( $m, 1.0, \@out, \@work );
    printf "%.4f %.4f\n", $out[0]{re}, $out[15]{re};

Output:

    1.0000 0.3679

=head2 propagator_f32

Single precision form of L</propagator>. Use C<< propagator_f32( model, t, out, work ) >>.
The inputs, limits, outputs and errors are the same as for L</propagator>.
Numbers pass through C<float>. Use C<propagator_f32> in the example above.

=head2 evolve_exact

Gives the state after a time t, with no step error. Use it for small systems when you want the best answer.

Call form: C<< evolve_exact( model, rho0, t, out, work ) >>, with C<< use Math::RiceMath::Lindblad qw(evolve_exact); >>.

Inputs:

C<< model >> - Type: hash reference. Unit: none. Meaning: the model. Limits: finite numbers only.

C<< rho0 >> - Type: array reference. Unit: none. Meaning: the start state. Limits: C<< d*d >> complex numbers, all finite.

C<< t >> - Type: number. Unit: time. Meaning: time. Limits: finite, any sign.

C<< out >> - Type: array reference. Unit: none. Meaning: room for C<< d*d >> complex numbers. Limits: finite numbers only.

C<< work >> - Type: array reference. Unit: none. Meaning: scratch space. Limits: finite numbers only.

Returns: C<< out >> holds the state at time t. In Perl: Write the exactly evolved state. Output arrays change only when the call succeeds.

Errors: It fails when: C<< rho0 >> or C<< t >> is not finite; a slice is too short; the result overflows. The call throws a C<< Math::RiceMath::Lindblad::Error::InvalidInput >> or C<< Math::RiceMath::Lindblad::Error::NoValue >> object. Correct the input that its C<< field >> names.

Method: It applies the propagator to the start state.

Example:

    use Math::RiceMath::Lindblad qw(evolve_exact);
    my $m = { d => 2, h => [ (0) x 4 ], jumps => [ 0, 1, 0, 0 ], rates => [1] };
    my @rho = (0, 0, 0, 1);
    my @out = map { { re => 0, im => 0 } } 1 .. 4;
    my @work = map { { re => 0, im => 0 } } 1 .. 256;
    evolve_exact( $m, \@rho, 1.0, \@out, \@work );
    printf "%.4f %.4f\n", $out[0]{re}, $out[3]{re};

Output:

    0.6321 0.3679

=head2 evolve_exact_f32

Single precision form of L</evolve_exact>. Use C<< evolve_exact_f32( model, rho0, t, out, work ) >>.
The inputs, limits, outputs and errors are the same as for L</evolve_exact>.
Numbers pass through C<float>. Use C<evolve_exact_f32> in the example above.

=head2 two_time_correlation

Tells you how a measurement now relates to a measurement after a delay. Use it for spectra and decay times.

Call form: C<< two_time_correlation( model, a, b, rho, tau, work ) >>, with C<< use Math::RiceMath::Lindblad qw(two_time_correlation); >>.

Inputs:

C<< model >> - Type: hash reference. Unit: none. Meaning: the model. Limits: finite numbers only.

C<< a >> - Type: array reference. Unit: none. Meaning: . Limits: C<< b >>: two measurement matrices, C<< d*d >> complex numbers each.

C<< rho >> - Type: array reference. Unit: none. Meaning: the state. Limits: C<< d*d >> complex numbers.

C<< tau >> - Type: number. Unit: time. Meaning: the delay. Limits: finite, at least 0.

C<< work >> - Type: array reference. Unit: none. Meaning: scratch space of C<< 4*d^4 + 2*d^2 >> complex numbers. Limits: finite numbers only.

Returns: One complex number, C(tau). In Perl: Return the complex two-time correlation. Output arrays change only when the call succeeds.

Errors: It fails when: An input is not finite; C<< tau >> is negative; C<< work >> is too short; the exponential overflows. The call throws a C<< Math::RiceMath::Lindblad::Error::InvalidInput >> or C<< Math::RiceMath::Lindblad::Error::NoValue >> object. Correct the input that its C<< field >> names.

Method: It uses the quantum regression rule with the propagator.

Example:

    use Math::RiceMath::Lindblad qw(two_time_correlation);
    my $m = { d => 2, h => [ (0) x 4 ], jumps => [ 0, 1, 0, 0 ], rates => [1] };
    my @a = (0, 1, 0, 0);
    my @b = (0, 0, 1, 0);
    my @rho = (0, 0, 0, 1);
    my @work = map { { re => 0, im => 0 } } 1 .. 256;
    my $v = two_time_correlation( $m, \@b, \@a, \@rho, 0.5, \@work );
    printf "%.4f %.4f\n", $v->{re}, $v->{im};

Output:

    0.7788 0.0000

=head2 two_time_correlation_f32

Single precision form of L</two_time_correlation>. Use C<< two_time_correlation_f32( model, a, b, rho, tau, work ) >>.
The inputs, limits, outputs and errors are the same as for L</two_time_correlation>.
Numbers pass through C<float>. Use C<two_time_correlation_f32> in the example above.

=head2 correlation_series

Does the same for many equally spaced delays. Use it to draw a whole curve.

Call form: C<< correlation_series( model, a, b, rho, dtau, out, work ) >>, with C<< use Math::RiceMath::Lindblad qw(correlation_series); >>.

Inputs:

C<< model >> - Type: hash reference. Unit: none. Meaning: the model. Limits: finite numbers only.

C<< a >> - Type: array reference. Unit: none. Meaning: . Limits: C<< b >>: two measurement matrices, C<< d*d >> complex numbers each.

C<< rho >> - Type: array reference. Unit: none. Meaning: the state. Limits: C<< d*d >> complex numbers.

C<< dtau >> - Type: number. Unit: time. Meaning: the gap between delays. Limits: finite, at least 0.

C<< out >> - Type: array reference. Unit: none. Meaning: room for one complex number for each delay. Limits: it must hold at least 1.

C<< work >> - Type: array reference. Unit: none. Meaning: scratch space of C<< 4*d^4 + 2*d^2 >> complex numbers. Limits: finite numbers only.

Returns: C<< out[m] >> holds C(m times dtau). In Perl: Write equally spaced correlation samples; out length sets the sample count. Output arrays change only when the call succeeds.

Errors: It fails when: An input is not finite; C<< dtau >> is negative; C<< out >> is empty; C<< work >> is too short; the exponential overflows. The call throws a C<< Math::RiceMath::Lindblad::Error::InvalidInput >> or C<< Math::RiceMath::Lindblad::Error::NoValue >> object. Correct the input that its C<< field >> names.

Method: It computes the propagator for C<< dtau >> once and applies it again for each next delay.

Example:

    use Math::RiceMath::Lindblad qw(correlation_series);
    my $m = { d => 2, h => [ (0) x 4 ], jumps => [ 0, 1, 0, 0 ], rates => [1] };
    my @a = (0, 1, 0, 0);
    my @b = (0, 0, 1, 0);
    my @rho = (0, 0, 0, 1);
    my @out = map { { re => 0, im => 0 } } 1 .. 3;
    my @work = map { { re => 0, im => 0 } } 1 .. 256;
    correlation_series( $m, \@b, \@a, \@rho, 0.5, \@out, \@work );
    printf "%.4f %.4f %.4f\n", $out[0]{re}, $out[1]{re}, $out[2]{re};

Output:

    1.0000 0.7788 0.6065

=head2 correlation_series_f32

Single precision form of L</correlation_series>. Use C<< correlation_series_f32( model, a, b, rho, dtau, out, work ) >>.
The inputs, limits, outputs and errors are the same as for L</correlation_series>.
Numbers pass through C<float>. Use C<correlation_series_f32> in the example above.

=head2 evolve_rk4

Gives the state after a time t, by a fixed number of equal steps. Use it when you want a fast, simple answer and know the step size is small enough.

Call form: C<< evolve_rk4( model, rho0, t, steps, out, work ) >>, with C<< use Math::RiceMath::Lindblad qw(evolve_rk4); >>.

Inputs:

C<< model >> - Type: hash reference. Unit: none. Meaning: the model. Limits: finite numbers only.

C<< rho0 >> - Type: array reference. Unit: none. Meaning: the start state. Limits: C<< d*d >> complex numbers.

C<< t >> - Type: number. Unit: time. Meaning: time. Limits: finite.

C<< steps >> - Type: integer. Unit: none (count). Meaning: number of steps. Limits: a whole number from 1 to 1048576.

C<< out >> - Type: array reference. Unit: none. Meaning: room for C<< d*d >> complex numbers. Limits: finite numbers only.

C<< work >> - Type: array reference. Unit: none. Meaning: scratch space of C<< 5*d*d >> complex numbers. Limits: finite numbers only.

Returns: C<< out >> holds the state at time t. In Perl: Write the state after fixed-step RK4 evolution. Output arrays change only when the call succeeds.

Errors: It fails when: C<< rho0 >> or C<< t >> is not finite; C<< steps >> is 0 or above 1048576; a slice is too short. The call throws a C<< Math::RiceMath::Lindblad::Error::InvalidInput >> or C<< Math::RiceMath::Lindblad::Error::NoValue >> object. Correct the input that its C<< field >> names.

Method: It uses the classical fourth-order Runge-Kutta method.

Example:

    use Math::RiceMath::Lindblad qw(evolve_rk4);
    my $m = { d => 2, h => [ (0) x 4 ], jumps => [ 0, 1, 0, 0 ], rates => [1] };
    my @rho = (0, 0, 0, 1);
    my @out = map { { re => 0, im => 0 } } 1 .. 4;
    my @work = map { { re => 0, im => 0 } } 1 .. 256;
    evolve_rk4( $m, \@rho, 1.0, 100, \@out, \@work );
    printf "%.4f %.4f\n", $out[0]{re}, $out[3]{re};

Output:

    0.6321 0.3679

=head2 evolve_rk4_f32

Single precision form of L</evolve_rk4>. Use C<< evolve_rk4_f32( model, rho0, t, steps, out, work ) >>.
The inputs, limits, outputs and errors are the same as for L</evolve_rk4>.
Numbers pass through C<float>. Use C<evolve_rk4_f32> in the example above.

=head2 evolve_rk4_driven

Does the same as C<< evolve_rk4 >>, but the energy changes with a cosine drive. Use it for a system under a periodic field.

Call form: C<< evolve_rk4_driven( model, h1, omega, rho0, t, steps, out, work ) >>, with C<< use Math::RiceMath::Lindblad qw(evolve_rk4_driven); >>.

Inputs:

C<< model >> - Type: hash reference. Unit: none. Meaning: the model. Limits: finite numbers only.

C<< h1 >> - Type: array reference. Unit: radians per time. Meaning: the drive matrix. Limits: Hermitian, C<< d*d >> complex numbers, same unit as C<< h >>.

C<< omega >> - Type: number. Unit: radians per time. Meaning: drive angular frequency. Limits: rad per unit time, finite, any sign.

C<< rho0 >> - Type: array reference. Unit: none. Meaning: the start state. Limits: C<< d*d >> complex numbers.

C<< t >> - Type: number. Unit: time. Meaning: time. Limits: finite.

C<< steps >> - Type: integer. Unit: none (count). Meaning: whole number from 1 to 1048576. Limits: finite numbers only.

C<< out >> - Type: array reference. Unit: none. Meaning: room for C<< d*d >> complex numbers. Limits: finite numbers only.

C<< work >> - Type: array reference. Unit: none. Meaning: scratch space of C<< 5*d*d >> complex numbers. Limits: finite numbers only.

Returns: C<< out >> holds the state at time t. In Perl: Write the state after driven fixed-step RK4 evolution. Output arrays change only when the call succeeds.

Errors: It fails when: C<< h1 >> is not Hermitian; C<< omega >>, C<< rho0 >> or C<< t >> is not finite; C<< steps >> is out of range; a slice is too short. The call throws a C<< Math::RiceMath::Lindblad::Error::InvalidInput >> or C<< Math::RiceMath::Lindblad::Error::NoValue >> object. Correct the input that its C<< field >> names.

Method: It uses the fourth-order Runge-Kutta method with the energy H + cos(omega s) H1.

Example:

    use Math::RiceMath::Lindblad qw(evolve_rk4_driven);
    my $m = { d => 2, h => [ (0) x 4 ], jumps => [ 0, 1, 0, 0 ], rates => [1] };
    my @h1 = (0, 1, 1, 0);
    my @rho = (0, 0, 0, 1);
    my @out = map { { re => 0, im => 0 } } 1 .. 4;
    my @work = map { { re => 0, im => 0 } } 1 .. 256;
    evolve_rk4_driven( $m, \@h1, 2.0, \@rho, 1.0, 200, \@out, \@work );
    printf "%.4f %.4f\n", $out[0]{re}, $out[3]{re};

Output:

    0.6935 0.3065

=head2 evolve_rk4_driven_f32

Single precision form of L</evolve_rk4_driven>. Use C<< evolve_rk4_driven_f32( model, h1, omega, rho0, t, steps, out, work ) >>.
The inputs, limits, outputs and errors are the same as for L</evolve_rk4_driven>.
Numbers pass through C<float>. Use C<evolve_rk4_driven_f32> in the example above.

=head2 steady_state

Tells you the state that the system reaches after a long time. Use it to see the end point without a time loop.

Call form: C<< steady_state( model, out, work ) >>, with C<< use Math::RiceMath::Lindblad qw(steady_state); >>.

Inputs:

C<< model >> - Type: hash reference. Unit: none. Meaning: the model. Limits: finite numbers only.

C<< out >> - Type: array reference. Unit: none. Meaning: room for C<< d*d >> complex numbers. Limits: finite numbers only.

C<< work >> - Type: array reference. Unit: none. Meaning: scratch space. Limits: finite numbers only.

Returns: C<< out >> holds the steady state, with trace 1. In Perl: Write the unique steady state. Output arrays change only when the call succeeds.

Errors: It fails when: A slice is too short, or the steady state is not unique (for example a model with no loss). The call throws a C<< Math::RiceMath::Lindblad::Error::InvalidInput >> or C<< Math::RiceMath::Lindblad::Error::NoValue >> object. Correct the input that its C<< field >> names.

Method: It solves the Liouvillian equation with the trace row by Gaussian elimination.

Example:

    use Math::RiceMath::Lindblad qw(steady_state);
    my $m = { d => 2, h => [ (0) x 4 ], jumps => [ 0, 1, 0, 0 ], rates => [1] };
    my @out = map { { re => 0, im => 0 } } 1 .. 4;
    my @work = map { { re => 0, im => 0 } } 1 .. 256;
    steady_state( $m, \@out, \@work );
    printf "%.4f %.4f\n", $out[0]{re}, $out[3]{re};

Output:

    1.0000 -0.0000

=head2 steady_state_f32

Single precision form of L</steady_state>. Use C<< steady_state_f32( model, out, work ) >>.
The inputs, limits, outputs and errors are the same as for L</steady_state>.
Numbers pass through C<float>. Use C<steady_state_f32> in the example above.

=head2 no_jump_evolve

Tells you how a state evolves while no jump happens, and how likely that is.

Call form: C<< no_jump_evolve( model, psi, t, out, work ) >>, with C<< use Math::RiceMath::Lindblad qw(no_jump_evolve); >>.

Inputs:

C<< model >> - Type: hash reference. Unit: none. Meaning: the model. Limits: finite numbers only.

C<< psi >> - Type: array reference. Unit: none. Meaning: a state vector. Limits: C<< d >> complex numbers.

C<< t >> - Type: number. Unit: time. Meaning: time. Limits: finite, at least 0.

C<< out >> - Type: array reference. Unit: none. Meaning: room for C<< d >> complex numbers. Limits: finite numbers only.

C<< work >> - Type: array reference. Unit: none. Meaning: scratch space. Limits: finite numbers only.

Returns: C<< out >> holds the vector, not scaled. The function returns its squared length: the chance of no jump up to time t. In Perl: Write the unnormalized ket; return its survival probability. Output arrays change only when the call succeeds.

Errors: It fails when: C<< psi >> or C<< t >> is not finite; C<< t >> is negative; a slice is too short. The call throws a C<< Math::RiceMath::Lindblad::Error::InvalidInput >> or C<< Math::RiceMath::Lindblad::Error::NoValue >> object. Correct the input that its C<< field >> names.

Method: It applies exp(-i H_eff t) to the vector.

Example:

    use Math::RiceMath::Lindblad qw(no_jump_evolve);
    my $m = { d => 2, h => [ (0) x 4 ], jumps => [ 0, 1, 0, 0 ], rates => [1] };
    my @psi = (0, 1);
    my @out = map { { re => 0, im => 0 } } 1 .. 2;
    my @work = map { { re => 0, im => 0 } } 1 .. 256;
    my $survival = no_jump_evolve( $m, \@psi, 1.0, \@out, \@work );
    printf "%.4f %.4f\n", $survival, $out[1]{re};

Output:

    0.3679 0.6065

=head2 no_jump_evolve_f32

Single precision form of L</no_jump_evolve>. Use C<< no_jump_evolve_f32( model, psi, t, out, work ) >>.
The inputs, limits, outputs and errors are the same as for L</no_jump_evolve>.
Numbers pass through C<float>. Use C<no_jump_evolve_f32> in the example above.

=head2 jump_trajectory

Follows one random history of the system up to time t. You give the random numbers.

Call form: C<< jump_trajectory( model, psi0, t, uniforms, out, work ) >>, with C<< use Math::RiceMath::Lindblad qw(jump_trajectory); >>.

Inputs:

C<< model >> - Type: hash reference. Unit: none. Meaning: the model. Limits: finite numbers only.

C<< psi0 >> - Type: array reference. Unit: none. Meaning: the start vector. Limits: C<< d >> complex numbers.

C<< t >> - Type: number. Unit: time. Meaning: time. Limits: finite, at least 0.

C<< uniforms >> - Type: array reference. Unit: none (0 to 1). Meaning: random numbers. Limits: each above 0 and below 1; use two for each jump and the list must be long enough.

C<< out >> - Type: array reference. Unit: none. Meaning: room for C<< d >> complex numbers. Limits: finite numbers only.

C<< work >> - Type: array reference. Unit: none. Meaning: scratch space. Limits: finite numbers only.

Returns: C<< out >> holds the vector at time t, with length 1. The function returns the number of jumps. In Perl: Write the normalized trajectory ket; return the jump count. Output arrays change only when the call succeeds.

Errors: It fails when: An input is not valid; a slice is too short; C<< psi0 >> is the zero vector; the random numbers run out; there are more than 4096 jumps. The call throws a C<< Math::RiceMath::Lindblad::Error::InvalidInput >> or C<< Math::RiceMath::Lindblad::Error::NoValue >> object. Correct the input that its C<< field >> names.

Method: It finds each waiting time by bisection and picks the channel from the second random number.

Example:

    use Math::RiceMath::Lindblad qw(jump_trajectory);
    my $m = { d => 2, h => [ (0) x 4 ], jumps => [ 0, 1, 0, 0 ], rates => [1] };
    my @psi = (0, 1);
    my @uniforms = (0.5, 0.5, 0.5, 0.5, 0.5, 0.5, 0.5, 0.5);
    my @out = map { { re => 0, im => 0 } } 1 .. 2;
    my @work = map { { re => 0, im => 0 } } 1 .. 256;
    my $count = jump_trajectory( $m, \@psi, 2.0, \@uniforms, \@out, \@work );
    printf "%d\n", $count;

Output:

    1

=head2 jump_trajectory_f32

Single precision form of L</jump_trajectory>. Use C<< jump_trajectory_f32( model, psi0, t, uniforms, out, work ) >>.
The inputs, limits, outputs and errors are the same as for L</jump_trajectory>.
Numbers pass through C<float>. Use C<jump_trajectory_f32> in the example above.

=head2 qubit_relaxation

Tells you how a free qubit decays and loses its phase over time.

Call form: C<< qubit_relaxation( gamma1, gamma_phi, omega, rho0, t, out ) >>, with C<< use Math::RiceMath::Lindblad qw(qubit_relaxation); >>.

Inputs:

C<< gamma1 >> - Type: number. Unit: 1 per time. Meaning: decay rate. Limits: 1 per unit time, at least 0.

C<< gamma_phi >> - Type: number. Unit: 1 per time. Meaning: dephasing rate. Limits: 1 per unit time, at least 0.

C<< omega >> - Type: number. Unit: radians per time. Meaning: qubit angular frequency. Limits: rad per unit time, finite.

C<< rho0 >> - Type: array reference. Unit: none. Meaning: the start state. Limits: 4 complex numbers, Hermitian.

C<< t >> - Type: number. Unit: time. Meaning: time. Limits: finite, at least 0.

C<< out >> - Type: array reference. Unit: none. Meaning: room for 4 complex numbers. Limits: finite numbers only.

Returns: C<< out >> holds the state at time t. In Perl: Write the relaxed qubit state. Output arrays change only when the call succeeds.

Errors: It fails when: A rate is negative, C<< omega >> or C<< t >> is not finite or negative, C<< rho0 >> is not Hermitian, or C<< out >> is too short. The call throws a C<< Math::RiceMath::Lindblad::Error::InvalidInput >> or C<< Math::RiceMath::Lindblad::Error::NoValue >> object. Correct the input that its C<< field >> names.

Method: It uses the closed formulas with exp(-gamma1 t) and exp(-gamma2 t).

Example:

    use Math::RiceMath::Lindblad qw(qubit_relaxation);
    my @rho = (0, 0, 0, 1);
    my @out = map { { re => 0, im => 0 } } 1 .. 4;
    qubit_relaxation( 1.0, 0.5, 2.0, \@rho, 1.0, \@out );
    printf "%.4f %.4f\n", $out[0]{re}, $out[3]{re};

Output:

    0.6321 0.3679

=head2 qubit_relaxation_f32

Single precision form of L</qubit_relaxation>. Use C<< qubit_relaxation_f32( gamma1, gamma_phi, omega, rho0, t, out ) >>.
The inputs, limits, outputs and errors are the same as for L</qubit_relaxation>.
Numbers pass through C<float>. Use C<qubit_relaxation_f32> in the example above.

=head2 driven_qubit_steady_state

Tells you the state that a qubit reaches under a steady drive with loss.

Call form: C<< driven_qubit_steady_state( omega_rabi, detuning, gamma1, gamma_phi, out ) >>, with C<< use Math::RiceMath::Lindblad qw(driven_qubit_steady_state); >>.

Inputs:

C<< omega_rabi >> - Type: number. Unit: radians per time. Meaning: drive strength. Limits: rad per unit time, finite.

C<< detuning >> - Type: number. Unit: radians per time. Meaning: drive minus qubit frequency. Limits: rad per unit time, finite.

C<< gamma1 >> - Type: number. Unit: 1 per time. Meaning: decay rate. Limits: above 0.

C<< gamma_phi >> - Type: number. Unit: 1 per time. Meaning: dephasing rate. Limits: at least 0.

C<< out >> - Type: array reference. Unit: none. Meaning: room for 4 complex numbers. Limits: finite numbers only.

Returns: C<< out >> holds the steady state. In Perl: Write the driven qubit steady state. Output arrays change only when the call succeeds.

Errors: It fails when: C<< gamma1 >> is 0 or negative; C<< gamma_phi >> is negative; an input is not finite; C<< out >> is too short. The call throws a C<< Math::RiceMath::Lindblad::Error::InvalidInput >> or C<< Math::RiceMath::Lindblad::Error::NoValue >> object. Correct the input that its C<< field >> names.

Method: It uses the closed solution of the optical Bloch equations.

Example:

    use Math::RiceMath::Lindblad qw(driven_qubit_steady_state);
    my @out = map { { re => 0, im => 0 } } 1 .. 4;
    driven_qubit_steady_state( 1.0, 0.0, 1.0, 0.0, \@out );
    printf "%.4f %.4f\n", $out[0]{re}, $out[3]{re};

Output:

    0.6667 0.3333

=head2 driven_qubit_steady_state_f32

Single precision form of L</driven_qubit_steady_state>. Use C<< driven_qubit_steady_state_f32( omega_rabi, detuning, gamma1, gamma_phi, out ) >>.
The inputs, limits, outputs and errors are the same as for L</driven_qubit_steady_state>.
Numbers pass through C<float>. Use C<driven_qubit_steady_state_f32> in the example above.

=head2 qubit_thermal_relaxation

Tells you how a qubit in a warm bath moves to heat balance.

Call form: C<< qubit_thermal_relaxation( gamma1, nbar, gamma_phi, omega, rho0, t, out ) >>, with C<< use Math::RiceMath::Lindblad qw(qubit_thermal_relaxation); >>.

Inputs:

C<< gamma1 >> - Type: number. Unit: 1 per time. Meaning: decay rate. Limits: 1 per unit time, at least 0.

C<< nbar >> - Type: number. Unit: none (mean count). Meaning: mean number of bath quanta. Limits: at least 0.

C<< gamma_phi >> - Type: number. Unit: 1 per time. Meaning: dephasing rate. Limits: at least 0.

C<< omega >> - Type: number. Unit: radians per time. Meaning: angular frequency. Limits: finite.

C<< rho0 >> - Type: array reference. Unit: none. Meaning: the start state. Limits: 4 complex numbers, Hermitian.

C<< t >> - Type: number. Unit: time. Meaning: time. Limits: finite, at least 0.

C<< out >> - Type: array reference. Unit: none. Meaning: room for 4 complex numbers. Limits: finite numbers only.

Returns: C<< out >> holds the state at time t. In Perl: Write the thermally relaxed qubit state. Output arrays change only when the call succeeds.

Errors: It fails when: A rate or C<< nbar >> is negative; C<< omega >> or C<< t >> is not finite; C<< rho0 >> is not Hermitian; C<< out >> is too short; a result is not finite. The call throws a C<< Math::RiceMath::Lindblad::Error::InvalidInput >> or C<< Math::RiceMath::Lindblad::Error::NoValue >> object. Correct the input that its C<< field >> names.

Method: It uses the closed formulas with the total rate gamma1 (2 nbar + 1).

Example:

    use Math::RiceMath::Lindblad qw(qubit_thermal_relaxation);
    my @rho = (0, 0, 0, 1);
    my @out = map { { re => 0, im => 0 } } 1 .. 4;
    qubit_thermal_relaxation( 1.0, 0.5, 0.2, 2.0, \@rho, 1.0, \@out );
    printf "%.4f %.4f\n", $out[0]{re}, $out[3]{re};

Output:

    0.6485 0.3515

=head2 qubit_thermal_relaxation_f32

Single precision form of L</qubit_thermal_relaxation>. Use C<< qubit_thermal_relaxation_f32( gamma1, nbar, gamma_phi, omega, rho0, t, out ) >>.
The inputs, limits, outputs and errors are the same as for L</qubit_thermal_relaxation>.
Numbers pass through C<float>. Use C<qubit_thermal_relaxation_f32> in the example above.

=head2 bloch_vector

Turns a qubit state into three coordinates on a ball. Use it to draw the state.

Call form: C<< bloch_vector( rho, out ) >>, with C<< use Math::RiceMath::Lindblad qw(bloch_vector); >>.

Inputs:

C<< rho >> - Type: array reference. Unit: none. Meaning: the state. Limits: 4 complex numbers, Hermitian.

C<< out >> - Type: array reference. Unit: none. Meaning: room for 3 real numbers. Limits: finite numbers only.

Returns: C<< out >> holds x, y and z. In Perl: Write the three real Bloch coordinates. Output arrays change only when the call succeeds.

Errors: It fails when: C<< rho >> is not Hermitian or not finite, or C<< out >> is too short. The call throws a C<< Math::RiceMath::Lindblad::Error::InvalidInput >> or C<< Math::RiceMath::Lindblad::Error::NoValue >> object. Correct the input that its C<< field >> names.

Method: It takes x = 2 Re r10, y = 2 Im r10 and z = r11 - r00.

Example:

    use Math::RiceMath::Lindblad qw(bloch_vector);
    my @rho = (0, 0, 0, 1);
    my @out = (0) x 3;
    bloch_vector( \@rho, \@out );
    printf "%.4f %.4f %.4f\n", $out[0], $out[1], $out[2];

Output:

    0.0000 0.0000 1.0000

=head2 bloch_vector_f32

Single precision form of L</bloch_vector>. Use C<< bloch_vector_f32( rho, out ) >>.
The inputs, limits, outputs and errors are the same as for L</bloch_vector>.
Numbers pass through C<float>. Use C<bloch_vector_f32> in the example above.

=head2 bloch_state

Turns three ball coordinates into a qubit state. It is the reverse of C<< bloch_vector >>.

Call form: C<< bloch_state( x, y, z, out ) >>, with C<< use Math::RiceMath::Lindblad qw(bloch_state); >>.

Inputs:

C<< x >> - Type: number. Unit: none. Meaning: . Limits: C<< y >>, C<< z >>: the coordinates, finite.

C<< out >> - Type: array reference. Unit: none. Meaning: room for 4 complex numbers. Limits: finite numbers only.

Returns: C<< out >> holds the state. In Perl: Write the qubit density matrix. Output arrays change only when the call succeeds.

Errors: It fails when: A coordinate is not finite, or C<< out >> is too short. The call throws a C<< Math::RiceMath::Lindblad::Error::InvalidInput >> or C<< Math::RiceMath::Lindblad::Error::NoValue >> object. Correct the input that its C<< field >> names.

Method: It puts (1-z)/2 and (1+z)/2 on the diagonal and (x + i y)/2 below it.

Example:

    use Math::RiceMath::Lindblad qw(bloch_state);
    my @out = map { { re => 0, im => 0 } } 1 .. 4;
    bloch_state( 0.0, 0.0, 1.0, \@out );
    printf "%.4f %.4f\n", $out[0]{re}, $out[3]{re};

Output:

    0.0000 1.0000

=head2 bloch_state_f32

Single precision form of L</bloch_state>. Use C<< bloch_state_f32( x, y, z, out ) >>.
The inputs, limits, outputs and errors are the same as for L</bloch_state>.
Numbers pass through C<float>. Use C<bloch_state_f32> in the example above.

=head1 ERRORS

A failed call throws an object of the class
C<Math::RiceMath::Lindblad::Error> or one of its subclasses. The classes
are:

=over

=item C<Math::RiceMath::Lindblad::Error::InvalidInput>

An argument is not valid. Correct the argument that C<field> names.

=item C<Math::RiceMath::Lindblad::Error::NoValue>

The arguments are valid, but no result exists.

=item C<Math::RiceMath::Lindblad::Error::NullPointer>

An internal fault. Report it on the issues page.

=item C<Math::RiceMath::Lindblad::Error::Panic>

An internal fault. Report it on the issues page.

=item C<Math::RiceMath::Lindblad::Error::UnknownError>

An internal fault. Report it on the issues page.

=item C<Math::RiceMath::Lindblad::Error::LibraryNotFound>

The C library did not load. Build it, or set C<RICEMATH_LINDBLAD_LIB>. The
message names the library file, the selection variable and the release URL.

=back

Native error objects have the methods C<status>, C<kind>, C<kind_name>, C<field>,
C<reason> and C<position>. The C<position> is a zero-based index, or C<undef>
if it is absent. Numeric fields exist only when the C library marks them as
present. Read them with C<expected>, C<found>, C<index>,
C<expected_value> and C<found_value>. An absent value returns C<undef>.
C<status> is the C status code. C<kind> is its low byte. C<kind_name> is
the text name of that kind. C<field> names the argument. C<reason> describes
the failure. C<LibraryNotFound> holds a message only. It has no C detail.
The object turns into a text message when you print it.

A wrong argument count throws a plain text exception. Perl or FFI conversion
errors can also throw plain text exceptions before the C call.

    my $ok = eval { destroy( 3, [ { re => 0, im => 0 } ] ); 1 };
    if ( !$ok ) {
        my $error = $@;
        if ( ref $error && $error->isa('Math::RiceMath::Lindblad::Error') ) {
            printf "%s: %s\n", $error->field, $error->reason;
        }
    }

=head1 NUMBER TYPES AND ACCURACY

Counts and indices must be whole numbers that fit C<size_t>. The wrapper
passes them to FFI without a separate integer check. Supply Perl numbers.
It has no exact decimal string or arbitrary precision number interface.
Real arguments pass through C<double>, or C<float> for an C<_f32> call.
Do not use numeric strings to request extra precision.

Numbers are Perl numbers. The C<_f32> functions copy them to single precision
(about 7 digits). The other functions use double precision (about 16 digits).
A complex number is a number (real part only) or a hash reference with C<re>
and C<im>. A model is a hash reference. C<d> is the size. C<h> holds C<d*d>
complex entries. C<jumps> holds all jump matrices one after the other.
C<rates> holds one rate for each jump matrix.

The library was compared with an independent calculation at high precision
(60 digits). The comparison used many cases for each function, in C<float64>
and in C<float32>. A result passes when its largest error is at most C<k>
times C<eps * scale>. Here C<eps> is the rounding unit of the number type, and
C<scale> is the size of the values in the case. These checks cover the cases
that were tried. They are not a promise for every input. The Perl module calls
the C library, which holds the same code as the Rust crate.

=head1 SEE ALSO

L<Math::RiceMath::Lindblad::Error>, L<Math::RiceMath::Lindblad::FFI>,
L<Math::RiceMath>, L<FFI::Platypus>.

L<https://github.com/ricemath/ricemath-lindblad/blob/HEAD/docs/perl.md>

L<https://ricemath.com/>

=head1 SUPPORT

Report a fault or ask a question on the issues page:
L<https://github.com/ricemath/ricemath-lindblad/issues>.

The documentation is also at
L<https://metacpan.org/pod/Math::RiceMath::Lindblad>.

=head1 AUTHOR

Kevin J. Rice E<lt>info@ricemath.comE<gt>

=head1 COPYRIGHT AND LICENSE

Copyright (c) 2026 Kevin J. Rice. See L<https://justanyone.com>.

Licensed under MIT OR Apache-2.0, at your option.

=cut
