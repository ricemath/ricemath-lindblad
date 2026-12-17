package main;
use 5.020;
use strict;
use warnings;
use Test2::V0;
use Math::RiceMath::Lindblad;
use autodie qw(open close);
use FindBin qw($Bin);
use lib "$Bin/lib";
use NativeLib;

# Given no native library, when the test starts, then it skips and names the variable.
my $native_skip = NativeLib::skip_reason();
plan( skip_all => $native_skip ) if defined $native_skip;

my @signatures
    = qw(n:a:t:out:work model:rho:out:work model:out:work model:out model:rho0:t:tol:out:work d:psi:out model:psi:out model:which:psi:out d:op:rho d:a d:a d:rho d:a:out:work d:rho:work d:rho:sigma:work d:a:values:vectors:work d:rho:sigma:work);

# Given the part 2 API, when loaded, then both precisions exist and have POD.
my @names = qw(complex_expm lindblad_rhs liouvillian effective_hamiltonian evolve_adaptive
    normalize_ket jump_probabilities apply_jump expectation trace_of hermiticity_defect purity_of
    hermitian_eigenvalues von_neumann_entropy trace_distance hermitian_eigensystem state_fidelity);
open my $pod, '<', $INC{'Math/RiceMath/Lindblad.pm'};
my $text = do { local $/ = undef; <$pod> };
close $pod;
$text = substr $text, index $text, '=head1';

for my $name (@names) {
    for my $suffix ( q{}, '_f32' ) {
        ok( Math::RiceMath::Lindblad->can( $name . $suffix ), "$name$suffix exists" );
        like( $text, qr/\b$name$suffix\b/xms, "$name$suffix documented" );
    }
}

# Given native inputs, when called, then bits match one Rust fixture_results run.
# The gate creates the transport directly from Rust; no fixture value is typed here.
sub arguments {
    my ( $id, $input ) = @_;
    my @data   = map { unpack 'd>', pack 'H*', $_ } split /;/xms, $input;
    my $d      = shift @data;
    my $vector = sub {
        return [ map { +{ re => shift @data, im => shift @data } } 1 .. $_[0] ];
    };
    my %args = ( d => $d, n => $d );
    if ( grep { $_ == $id } ( 1, 2, 3, 4, 6, 7 ) ) {
        my $h     = $vector->( shift @data );
        my $jumps = $vector->( shift @data );
        my @rates = splice @data, 0, shift @data;
        $args{model} = { d => $d, h => $h, jumps => $jumps, rates => \@rates };
    }
    my @signature = split /:/xms, $signatures[$id];
    for my $name (@signature) {
        next if exists $args{$name} || $name =~ /\A(?:out|work|values|vectors)\z/xms;
        my $count   = $d * $d;
        my %counted = ( '0:a' => 1, '4:rho0' => 1, '8:op' => 1, '14:rho' => 1, '16:rho' => 1 );
        $count = shift @data if $counted{"$id:$name"};
        $count = @data / 2   if $name eq 'psi';
        $args{$name}
            = $name =~ /\A(?:a|op|rho|rho0|sigma|psi)\z/xms ? $vector->($count) : shift @data;
    }
    my @sizes = ( $d * $d ) x 17;
    @sizes[ 2, 5, 6, 7, 12 ] = ( $d**4, $d, scalar @{ $args{model}{rates} // [] }, $d, $d );
    $args{out}     = [ (0) x $sizes[$id] ];
    $args{values}  = [ (0) x $d ];
    $args{vectors} = [ (0) x ( $d * $d ) ];
    $args{work}    = [ (0) x ( 4 * $d**4 + 4 * $d * $d ) ];
    return ( \%args, \@signature );
}

sub replay {
    open my $rows, '<', $ENV{RICEMATH_LINDBLAD_RESULTS} // 'target/perl/fixture_results.tsv';
    my @lines = <$rows>;
    close $rows;
    my %coverage;
    for my $line (@lines) {
        chomp $line;
        my ( $tag, $precision, $id, $case, $input, $expected, $status, $field ) = split /\t/xms,
            $line;
        next if $tag ne 'R' || $id > 16;
        my $key = "$precision:$id";
        next if $status || ( $coverage{$key} // 0 ) >= 2;
        my ( $args, $signature ) = arguments( $id, $input );
        my $fn
            = Math::RiceMath::Lindblad->can( $names[$id] . ( $precision eq 'f32' ? '_f32' : q{} ) );
        my $result = $fn->( @{$args}{ @{$signature} } );
        my @output = defined $result ? ($result) : ();
        push @output, @{ $args->{out} } if grep { $_ eq 'out' } @{$signature};
        @output = ( @{ $args->{values} }, @{ $args->{vectors} } ) if $id == 15;
        @output = map { ref $_ ? ( $_->{re}, $_->{im} ) : $_ } @output;
        @output = map { unpack 'f', pack 'f', $_ } @output if $precision eq 'f32';
        my $bits = join ';', map { unpack 'H*', reverse pack 'd<', $_ } @output;
        is( $bits, $expected, "$case Rust bits" );
        $coverage{$key}++;
    }
    my @coverage = map { ( $coverage{"f64:$_"}, $coverage{"f32:$_"} ) } 0 .. 16;
    is( \@coverage, [ (2) x 34 ], 'every function and precision has two valid inputs' );
    return;
}
my $results = $ENV{RICEMATH_LINDBLAD_RESULTS} // 'target/perl/fixture_results.tsv';
if ( -f $results ) {
    replay();
}
else {
    note('fixture results not found; replay skipped');
}

# Given an invalid dimension per module, when called, then C fields survive the exception.
my %bad = map { $_ => [] } qw(out work rho0 psi a);
@bad{qw(d n t tol model)} = ( 0, 0, 0, 1, { d => 0, h => [], jumps => [], rates => [] } );
for my $id ( 0, 2, 4, 5, 9 ) {
    my @signature = split /:/xms, $signatures[$id];
    my $call      = Math::RiceMath::Lindblad->can( $names[$id] );
    my $error     = dies { $call->( @bad{@signature} ) };
    isa_ok( $error, ['Math::RiceMath::Lindblad::Error::InvalidInput'] );
    is( [ map { $error->$_() } qw(status kind kind_name position field reason expected) ],
        [ 257, 1, 'invalid_input', 0, $id ? 'd' : 'n', 'is outside its range', undef ],
        'C detail'
    );
}

# Given every C kind and presence flag, when thrown, then class and numbers survive.
my @classes = qw(InvalidInput NoValue NullPointer Panic UnknownError);
for my $kind ( 1 .. 5 ) {
    my %numbers;
    @numbers{qw(set expected found index expected_value found_value)} = ( 31, 2, 3, 4, 0.5, 0.25 );
    my $detail = Math::RiceMath::Lindblad::FFI::Detail->new(%numbers);
    my $error  = dies { Math::RiceMath::Lindblad::Error->throw( $kind, $detail ) };
    isa_ok( $error, [ 'Math::RiceMath::Lindblad::Error::' . $classes[ $kind - 1 ] ] );
    is( [ @{$error}{qw(expected found index expected_value found_value position)} ],
        [ 2, 3, 4, 0.5, 0.25, undef ],
        'presence fields and absent position'
    );
}
done_testing;
1;
