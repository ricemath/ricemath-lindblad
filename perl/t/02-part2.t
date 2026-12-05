package main;

use 5.020;
use strict;
use warnings;
use Test2::V0;
use Math::RiceMath::Lindblad;
use autodie qw(open close);

# Given the part 2 API, when loaded, then both precisions exist and have POD.
my @names = qw(complex_expm lindblad_rhs liouvillian effective_hamiltonian evolve_adaptive
    normalize_ket jump_probabilities apply_jump expectation trace_of hermiticity_defect purity_of
    hermitian_eigenvalues von_neumann_entropy trace_distance hermitian_eigensystem state_fidelity);
open my $pod, '<', 'perl/lib/Math/RiceMath/Lindblad.pm';
my $text = do { local $/ = undef; <$pod> };
close $pod;
for my $name (@names) {
    for my $suffix ( q{}, '_f32' ) {
        ok( Math::RiceMath::Lindblad->can( $name . $suffix ), "$name$suffix exists" );
        like( $text, qr/\b$name$suffix\b/xms, "$name$suffix documented" );
    }
}

# Given native inputs, when called, then bits match one Rust fixture_results run.
# The gate creates the transport directly from Rust; no fixture value is typed here.
sub replay {
    open my $rows, '<', $ENV{RICEMATH_LINDBLAD_RESULTS} // 'target/perl/fixture_results.tsv';
    my %coverage;
    while ( my $line = <$rows> ) {
        chomp $line;
        my ( $tag, $precision, $id, $case, $input, $expected, $status, $field ) = split /\t/xms,
            $line;
        next if $tag ne 'R' || $id > 16;
        my $key = "$precision:$id";
        next if $status || ( $coverage{$key} // 0 ) >= 2;
        my @data   = map { unpack 'd>', pack 'H*', $_ } split /;/xms, $input;
        my $d      = shift @data;
        my $vector = sub {
            my ($n) = @_;
            return [ map { +{ re => shift @data, im => shift @data } } 1 .. $n ];
        };
        my %args = ( d => $d, n => $d );
        if ( $id == 1 || $id == 2 || $id == 3 || $id == 4 || $id == 6 || $id == 7 ) {
            my $h     = $vector->( shift @data );
            my $jumps = $vector->( shift @data );
            my @rates = splice @data, 0, shift @data;
            $args{model} = { d => $d, h => $h, jumps => $jumps, rates => \@rates };
        }
        my @signature = split /\s+/xms,
            (
            'n a t out work',
            'model rho out work',
            'model out work',
            'model out',
            'model rho0 t tol out work',
            'd psi out',
            'model psi out',
            'model which psi out',
            'd op rho',
            'd a',
            'd a',
            'd rho',
            'd a out work',
            'd rho work',
            'd rho sigma work',
            'd a values vectors work',
            'd rho sigma work'
            )[$id];
        for my $name (@signature) {
            next if exists $args{$name} || $name =~ /\A(?:out|work|values|vectors)\z/xms;
            my $count = $d * $d;
            $count = shift @data
                if $name eq 'a' && $id == 0
                || $name eq 'rho0'
                || $name eq 'op'
                || $name eq 'rho' && ( $id == 14 || $id == 16 );
            $count = @data / 2 if $name eq 'psi';
            $args{$name}
                = $name =~ /\A(?:a|op|rho|rho0|sigma|psi)\z/xms ? $vector->($count) : shift @data;
        }
        my $count
            = $id == 2  ? $d**4
            : $id == 5  ? $d
            : $id == 6  ? @{ $args{model}{rates} }
            : $id == 12 ? $d
            :             $d * $d;
        $args{out}     = [ (0) x $count ];
        $args{values}  = [ (0) x $d ];
        $args{vectors} = [ (0) x ( $d * $d ) ];
        $args{work}    = [ (0) x ( 4 * $d**4 + 4 * $d * $d ) ];
        my $fn
            = Math::RiceMath::Lindblad->can( $names[$id] . ( $precision eq 'f32' ? '_f32' : q{} ) );
        my $result = $fn->( @args{@signature} );
        my @output = defined $result ? ($result) : ();
        push @output, @{ $args{out} } if grep { $_ eq 'out' } @signature;
        @output = ( @{ $args{values} }, @{ $args{vectors} } ) if $id == 15;
        @output = map { ref $_ ? ( $_->{re}, $_->{im} ) : $_ } @output;
        @output = map { unpack 'f', pack 'f', $_ } @output if $precision eq 'f32';
        my $bits = join ';', map { unpack 'H*', reverse pack 'd<', $_ } @output;
        is( $bits, $expected, "$case Rust bits" );
        $coverage{$key}++;
    }
    close $rows;
    for my $id ( 0 .. 16 ) {
        for my $precision (qw(f64 f32)) {
            is( $coverage{"$precision:$id"}, 2, "$names[$id] $precision two valid cases" );
        }
    }

    return;
}
replay();

# Given an invalid dimension per module, when called, then C fields survive the exception.
for my $call (
    sub { Math::RiceMath::Lindblad::complex_expm( 0, [], 0, [], [] ) },
    sub {
        Math::RiceMath::Lindblad::liouvillian( { d => 0, h => [], jumps => [], rates => [] },
            [], [] );
    },
    sub {
        Math::RiceMath::Lindblad::evolve_adaptive( { d => 0, h => [], jumps => [], rates => [] },
            [], 0, 1, [], [] );
    },
    sub { Math::RiceMath::Lindblad::normalize_ket( 0, [], [] ) },
    sub { Math::RiceMath::Lindblad::trace_of( 0, [] ) }
    )
{
    my $error = dies { $call->() };
    isa_ok( $error, ['Math::RiceMath::Lindblad::Error::InvalidInput'] );
    is( $error->status,   257, 'full C status' );
    is( $error->kind,     1,   'C kind' );
    is( $error->position, 0,   'C argument position' );
    ok( $error->field && $error->reason, 'field and reason present' );
    ok( !exists $error->{expected},      'absent numeric detail stays absent' );
}
done_testing;
1;
