package Replay;
use 5.020;
use strict;
use warnings;
use Carp         qw(croak);
use Scalar::Util qw(blessed);
use autodie      qw(open close);
use Math::RiceMath::Lindblad;

# Tokens: integer, real, complex, counted complex, remaining complex/real, model.
# Columns: name, transport layout, public argument order, integer positions.
my @table = (
    'complex_expm icr n:a:t:out:work 0',
    'lindblad_rhs mv model:rho:out:work -',
    'liouvillian m model:out:work -',
    'effective_hamiltonian m model:out -',
    'evolve_adaptive mcrr model:rho0:t:tol:out:work -',
    'normalize_ket iv d:psi:out 0',
    'jump_probabilities mv model:psi:out -',
    'apply_jump miv model:which:psi:out 1',
    'expectation icv d:op:rho 0',
    'trace_of iv d:a 0',
    'hermiticity_defect iv d:a 0',
    'purity_of iv d:rho 0',
    'hermitian_eigenvalues iv d:a:out:work 0',
    'von_neumann_entropy iv d:rho:work 0',
    'trace_distance icv d:rho:sigma:work 0',
    'hermitian_eigensystem iv d:a:values:vectors:work 0',
    'state_fidelity icv d:rho:sigma:work 0',
    'destroy i d:out 0',
    'create i d:out 0',
    'number_operator i d:out 0',
    'thermal_state ir d:nbar:out 0',
    'coherent_ket iz d:alpha:out 0',
    'spin_z i d:out 0',
    'spin_raise i d:out 0',
    'spin_lower i d:out 0',
    'spin_x i d:out 0',
    'spin_y i d:out 0',
    'propagator mr model:t:out:work -',
    'evolve_exact mcr model:rho0:t:out:work -',
    'two_time_correlation mcccr model:a:b:rho:tau:work -',
    'correlation_series mcccri model:a:b:rho:dtau:out:work -',
    'evolve_rk4 mcri model:rho0:t:steps:out:work 3',
    'evolve_rk4_driven mcrcri model:h1:omega:rho0:t:steps:out:work 5',
    'steady_state m model:out:work -',
    'no_jump_evolve mcr model:psi:t:out:work -',
    'jump_trajectory mcru model:psi0:t:uniforms:out:work -',
    'qubit_relaxation rrrcr gamma1:gamma_phi:omega:rho0:t:out -',
    'driven_qubit_steady_state rrrr omega_rabi:detuning:gamma1:gamma_phi:out -',
    'qubit_thermal_relaxation rrrrcr gamma1:nbar:gamma_phi:omega:rho0:t:out -',
    'bloch_vector v rho:out -',
    'bloch_state rrr x:y:z:out -',
);
my @names = map { ( split /\s+/xms )[0] } @table;
my %functions;
for my $entry (@table) {
    my ( $name, @layout ) = split /\s+/xms, $entry;
    $functions{$name} = [ Math::RiceMath::Lindblad->can($name), @layout ];
}
sub names { return @names; }

sub decode_bits {
    my ($text) = @_;
    return [] if $text eq '-';
    my @values;
    for my $word ( split /;/xms, $text ) {
        croak "invalid transport word: $word" if $word !~ /\A[0-9a-f]{16}\z/xms;
        push @values, unpack 'd<', pack 'Q<', unpack 'Q>', pack 'H*', $word;
    }
    return \@values;
}

sub bits {
    my ( $values, $precision ) = @_;
    return '-' if !@{$values};
    my @parts = map { ref $_ ? ( $_->{re}, $_->{im} ) : $_ } @{$values};
    @parts = map { unpack 'f<', pack 'L<', unpack 'L<', pack 'f<', $_ } @parts
        if $precision eq 'f32';
    return join ';', map { sprintf '%016x', unpack 'Q<', pack 'd<', $_ } @parts;
}

sub read_rows {
    my $path = $ENV{RICEMATH_LINDBLAD_RESULTS};
    croak 'RICEMATH_LINDBLAD_RESULTS must name the native fixture_results.tsv'
        if !defined $path || !length $path;
    open my $handle, '<', $path;
    my @lines = <$handle>;
    close $handle;
    chomp @lines;
    my $end = pop @lines;
    my $count;

    if ( defined $end && $end =~ /\AEND[ ]([0-9]+)\z/xms ) {
        $count = 0 + $1;
    }
    else { croak 'missing END count'; }
    my @rows;

    for my $line (@lines) {
        my @columns = split /\t/xms, $line, -1;
        croak "invalid R line: $line" if @columns != 8;
        my %row;
        @row{qw(tag precision number case arguments expected status field)} = @columns;
        croak "invalid R header: $line"
            if $row{tag} ne 'R'
            || $row{precision} !~ /\Af(?:32|64)\z/xms
            || $row{number}    !~ /\A[0-9]+\z/xms
            || $row{number} >= @names
            || $row{status} !~ /\A[0-9]+\z/xms;
        my @case = split /:/xms, $row{case};
        croak "invalid case: $row{case}"
            if @case != 4 || $case[2] ne $names[ $row{number} ];
        $row{name} = $case[2];
        decode_bits( $row{expected} );
        push @rows, \%row;
    }
    return ( \@rows, $count );
}

sub take {
    my ( $data, $count ) = @_;
    croak 'truncated arguments' if $count < 0 || $count > @{$data};
    return splice @{$data}, 0, $count;
}

sub value {
    my ( $data, $kind ) = @_;
    if ( $kind eq 'r' || $kind eq 'i' ) {
        my ($number) = take( $data, 1 );
        return $number if $kind eq 'r';
        croak 'invalid integer argument'
            if !( $number >= 0 && $number <= 16_777_216 ) || $number != int $number;
        return int $number;
    }
    if ( $kind eq 'm' ) {
        my %model;
        @model{qw(d h jumps)} = map { value( $data, $_ ) } qw(i c c);
        $model{rates} = [ take( $data, value( $data, 'i' ) ) ];
        return \%model;
    }
    return [ take( $data, scalar @{$data} ) ] if $kind eq 'u';
    my $count = $kind eq 'c' ? value( $data, 'i' ) : $kind eq 'z' ? 1 : @{$data} / 2;
    croak 'odd complex slice' if $count != int $count;
    my @parts = take( $data, 2 * $count );
    my @complex;
    while (@parts) { push @complex, { re => shift @parts, im => shift @parts }; }
    return $kind eq 'z' ? $complex[0] : \@complex;
}

sub arguments {
    my ($row) = @_;
    my ( $function, $layout, $signature, $integers ) = @{ $functions{ $row->{name} } };
    my $data = decode_bits( $row->{arguments} );
    my $d    = $layout =~ /\A[mi]/xms ? $data->[0] : 2;
    my @args = map { value( $data, $_ ) } split //xms, $layout;
    croak "unused arguments: $row->{case}" if @{$data};
    my $count;
    $count = pop @args if $row->{name} eq 'correlation_series';

    for my $position ( split /,/xms, $integers ) {
        next if $position eq '-';
        $args[$position] = int $args[$position];
    }
    my $limit = $row->{name} eq 'complex_expm' ? 256     : 16;
    my $n     = $d >= 1 && $d <= $limit        ? $d * $d : 0;
    my $ket   = $d < $n                        ? $d      : $n;
    my $size  = $n;
    $size = $n * $n if $row->{name} =~ /\A(?:liouvillian|propagator)\z/xms;
    $size = 3       if $row->{name} eq 'bloch_vector';
    my %ket_output = map { $_ => 1 }
        qw(normalize_ket apply_jump coherent_ket no_jump_evolve jump_trajectory hermitian_eigenvalues);
    $size = $ket                 if $ket_output{ $row->{name} };
    $size = @{ $args[0]{rates} } if $row->{name} eq 'jump_probabilities';
    my %buffers = (
        out     => [ (0) x ( $count // $size ) ],
        work    => [ (0) x ( 4 * $n * $n + 16 * $n + 4 * ( $d < $limit ? $d : $limit ) ) ],
        values  => [ (0) x $ket ],
        vectors => [ (0) x $n ],
    );
    my @public = map { exists $buffers{$_} ? $buffers{$_} : shift @args }
        split /:/xms, $signature;
    croak 'unused public inputs' if @args;
    $function = Math::RiceMath::Lindblad->can( $row->{name} . '_f32' )
        if $row->{precision} eq 'f32';
    return ( $function, \@public, \%buffers, $signature );
}

sub compare_call {
    my ($row) = @_;
    my ( $function, $args, $buffers, $signature ) = arguments($row);
    my ( $status, $field, $actual ) = ( 0, '-', '-' );
    my $result;
    my $success = eval { $result = $function->( @{$args} ); 1 };
    if ($success) {
        my @output = defined $result ? ($result) : ();
        push @output, @{ $buffers->{out} } if $signature =~ /\bout\b/xms;
        @output = ( @{ $buffers->{values} }, @{ $buffers->{vectors} } )
            if $row->{name} eq 'hermitian_eigensystem';
        $actual = bits( \@output, $row->{precision} );
    }
    else {
        my $error = $@;
        croak $error if !blessed($error) || !$error->isa('Math::RiceMath::Lindblad::Error');
        $status = $error->status;
        $field  = $error->field || '-';
    }
    return if $status == $row->{status} && $field eq $row->{field} && $actual eq $row->{expected};
    return "$row->{case}: status $status/$row->{status}, field $field/$row->{field}, "
        . "bits $actual/$row->{expected}";
}
1;
__END__

=head1 NAME

Replay - Native fixture transport replay helpers for Perl binding tests

=head1 DESCRIPTION

Reads the R records and END count from RICEMATH_LINDBLAD_RESULTS. Decodes
little-endian floating-point words, builds caller-owned buffers and invokes
public Math::RiceMath::Lindblad functions in both precisions. Comparisons
report differences in result bits, status codes and error field names.

=cut
