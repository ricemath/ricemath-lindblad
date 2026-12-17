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

my @names = qw(destroy create number_operator thermal_state coherent_ket spin_z spin_raise
    spin_lower spin_x spin_y propagator evolve_exact two_time_correlation correlation_series
    evolve_rk4 evolve_rk4_driven steady_state no_jump_evolve jump_trajectory qubit_relaxation
    driven_qubit_steady_state qubit_thermal_relaxation bloch_vector bloch_state);
my @signatures = qw(d:out d:out d:out d:nbar:out d:alpha:out d:out d:out d:out d:out d:out
    model:t:out:work model:rho0:t:out:work model:a:b:rho:tau:work
    model:a:b:rho:dtau:out:work model:rho0:t:steps:out:work
    model:h1:omega:rho0:t:steps:out:work model:out:work model:psi:t:out:work
    model:psi0:t:uniforms:out:work gamma1:gamma_phi:omega:rho0:t:out
    omega_rabi:detuning:gamma1:gamma_phi:out gamma1:nbar:gamma_phi:omega:rho0:t:out
    rho:out x:y:z:out);

# Given the part 3 API, when loaded, then both precisions exist and every export has POD.
open my $pod, '<', $INC{'Math/RiceMath/Lindblad.pm'};
my $text = do { local $/ = undef; <$pod> };
close $pod;
$text = substr $text, index $text, '=head1';
for my $name (@names) {
    for my $suffix ( q{}, '_f32' ) {
        ok( Math::RiceMath::Lindblad->can( $name . $suffix ), "$name$suffix exists" );
    }
}
for my $name (@Math::RiceMath::Lindblad::EXPORT_OK) {
    like( $text, qr/\b$name\b/xms, "$name documented" );
}

sub arguments {
    my ( $id, $input ) = @_;
    my @data   = map { unpack 'd>', pack 'H*', $_ } split /;/xms, $input;
    my $d      = $id <= 35 ? shift @data : 2;
    my $vector = sub {
        return [ map { +{ re => shift @data, im => shift @data } } 1 .. $_[0] ];
    };
    my %args = ( d => $d );
    if ( $id >= 27 && $id <= 35 ) {
        my $h     = $vector->( shift @data );
        my $jumps = $vector->( shift @data );
        my @rates = splice @data, 0, shift @data;
        $args{model} = { d => $d, h => $h, jumps => $jumps, rates => \@rates };
    }
    my @signature = split /:/xms, $signatures[ $id - 17 ];
    for my $name (@signature) {
        next if exists $args{$name} || $name =~ /\A(?:out|work)\z/xms;
        if    ( $name eq 'alpha' )    { $args{$name} = $vector->(1)->[0]; }
        elsif ( $name eq 'uniforms' ) { $args{$name} = [ splice @data ]; }
        elsif ( $name =~ /\A(?:a|b|rho|rho0|h1|psi|psi0)\z/xms ) {
            $args{$name} = $vector->( $id == 39 ? @data / 2 : shift @data );
        }
        else { $args{$name} = shift @data; }
    }
    my $size = $id == 21 || $id == 34 || $id == 35 ? $d : $id == 27 ? $d**4 : $d * $d;
    $size       = shift @data if $id == 30;
    $size       = 3           if $id == 39;
    $args{out}  = [ (0) x $size ];
    $args{work} = [ (0) x ( 4 * $d**4 + 16 * $d * $d ) ];
    return ( \%args, \@signature );
}

# Given native inputs, when called, then bits match one Rust fixture_results run.
# The gate runs Rust directly; no reference value is entered by hand. f32 uses pack 'f'.
sub replay {
    open my $rows, '<', $ENV{RICEMATH_LINDBLAD_RESULTS} // 'target/perl/fixture_results.tsv';
    my @lines = <$rows>;
    close $rows;
    my %coverage;
    for my $line (@lines) {
        chomp $line;
        my ( $tag, $precision, $id, $case, $input, $expected, $status ) = split /\t/xms, $line;
        next if $tag ne 'R' || $id < 17;
        my $key = "$precision:$id";
        next if $status || ( $coverage{$key} // 0 ) >= 2;
        my ( $args, $signature ) = arguments( $id, $input );
        my $fn = Math::RiceMath::Lindblad->can(
            $names[ $id - 17 ] . ( $precision eq 'f32' ? '_f32' : q{} ) );
        next if !$fn;
        my $result = $fn->( @{$args}{ @{$signature} } );
        my @output = defined $result ? ($result) : ();
        push @output, @{ $args->{out} } if grep { $_ eq 'out' } @{$signature};
        @output = map { ref $_ ? ( $_->{re}, $_->{im} ) : $_ } @output;
        @output = map { unpack 'f', pack 'f', $_ } @output if $precision eq 'f32';
        my $bits = join ';', map { unpack 'H*', reverse pack 'd<', $_ } @output;
        is( $bits, $expected, "$case $precision Rust bits" );
        $coverage{$key}++;
    }
    my @coverage = map { ( $coverage{"f64:$_"} // 0, $coverage{"f32:$_"} // 0 ) } 17 .. 40;
    is( \@coverage, [ (2) x 48 ], 'each function and precision has two valid inputs' );
    return;
}
my $results = $ENV{RICEMATH_LINDBLAD_RESULTS} // 'target/perl/fixture_results.tsv';
if ( -f $results ) {
    replay();
}
else {
    note('fixture results not found; replay skipped');
}

# Given one bad dimension per module, when called, then class and C detail are preserved.
my %bad = map { $_ => [] } qw(out work psi rho0);
@bad{qw(d model t steps gamma1 gamma_phi omega)}
    = ( 0, { d => 0, h => [], jumps => [], rates => [] }, 0, 1, -1, 0, 0 );
for my $id ( 17, 27, 31, 33, 34, 36 ) {
    for my $suffix ( q{}, '_f32' ) {
        my $fn = Math::RiceMath::Lindblad->can( $names[ $id - 17 ] . $suffix );
        next if !$fn;
        my @signature = split /:/xms, $signatures[ $id - 17 ];
        my $error     = dies { $fn->( @bad{@signature} ) };
        isa_ok( $error, ['Math::RiceMath::Lindblad::Error::InvalidInput'] );
        is( [   map { $error->$_() }
                    qw(status kind kind_name position field reason
                    expected found index expected_value found_value)
            ],
            [   257, 1, 'invalid_input', 0,
                $id == 36 ? 'gamma1'               : 'd',
                $id == 36 ? 'must not be negative' : 'is outside its range',
                (undef) x 5
            ],
            'C detail fields and absent numeric values'
        );
    }
}

# Given caller buffers, when a call fails, then outputs stay untouched; tails survive success.
for my $suffix ( q{}, '_f32' ) {
    my $destroy = Math::RiceMath::Lindblad->can( 'destroy' . $suffix );
    my @short   = (7);
    my $error   = dies { $destroy->( 2, \@short ) };
    isa_ok( $error, ['Math::RiceMath::Lindblad::Error::InvalidInput'] );
    is( $error->field, 'out', 'short buffer identifies out' );
    is( \@short,       [7],   'failed output unchanged' );
    my @long = (7) x 5;
    $destroy->( 2, \@long );
    is( $long[-1], { re => 7, im => 0 }, 'unused output tail unchanged' );

    my $coherent = Math::RiceMath::Lindblad->can( 'coherent_ket' . $suffix );
    my ( @scalar, @explicit ) = ();
    @scalar = @explicit = (0) x 3;
    $coherent->( 3, 0.5,                    \@scalar );
    $coherent->( 3, { re => 0.5, im => 0 }, \@explicit );
    is( \@scalar, \@explicit, 'real complex argument matches explicit record' );

    my $model  = { d => 2, h => [ (0) x 4 ], jumps => [], rates => [] };
    my @out    = (7) x 4;
    my @work   = (0) x 96;
    my $steady = Math::RiceMath::Lindblad->can( 'steady_state' . $suffix );
    $error = dies { $steady->( $model, \@out, \@work ) };
    isa_ok( $error, ['Math::RiceMath::Lindblad::Error::NoValue'] );
    is( [ map { $error->$_() } qw(status kind position field reason) ],
        [ 2, 2, undef, q{}, 'the steady state is not unique' ],
        'singular steady detail'
    );
    is( \@out, [ (7) x 4 ], 'NoValue preserves output' );

    my $trajectory = Math::RiceMath::Lindblad->can( 'jump_trajectory' . $suffix );
    $error = dies { $trajectory->( $model, [ 1, 0 ], 1, [], \@out, \@work ) };
    isa_ok( $error, ['Math::RiceMath::Lindblad::Error::NoValue'] );
    is( $error->reason, 'uniforms exhausted', 'empty real buffer reaches core' );
    is( \@out,          [ (7) x 4 ],          'exhausted trajectory preserves output' );
}
done_testing;
1;
