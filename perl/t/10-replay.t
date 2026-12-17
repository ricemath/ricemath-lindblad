package main;
use 5.020;
use strict;
use warnings;
use Test2::V0;
use FindBin qw($Bin);
use lib "$Bin/lib";
use Replay;
use File::Spec;

# Given a run outside a git clone with no results file, when the test starts, then it skips.
my $top = File::Spec->catdir( $Bin, '..', '..' );
if ( !-e File::Spec->catfile( $top, '.git' ) && !defined $ENV{RICEMATH_LINDBLAD_RESULTS} ) {
    plan( skip_all => 'repository checkout or RICEMATH_LINDBLAD_RESULTS required' );
}

# Given no native library, when the test starts, then it skips and names the variable.
use NativeLib;
my $native_skip = NativeLib::skip_reason();
plan( skip_all => $native_skip ) if defined $native_skip;

# Given no results variable, when loading rows, then the error names the variable.
{
    local $ENV{RICEMATH_LINDBLAD_RESULTS} = undef;
    like(
        dies { Replay::read_rows() },
        qr/RICEMATH_LINDBLAD_RESULTS/xms,
        'missing results variable fails clearly'
    );
}
my ( $rows, $count ) = Replay::read_rows();

# Given the stream, when counted, then END agrees and every function is covered.
is( scalar @{$rows}, $count, 'R count equals END' );
ok( $count > 0, 'stream is nonempty' );
my ( %seen, %coverage );
my @differences;
for my $row ( @{$rows} ) {
    $seen{ $row->{case} }++;
    $coverage{ $row->{precision} }{ $row->{name} }++;
    my $difference = Replay::compare_call($row);
    push @differences, $difference if defined $difference;
}
is( scalar keys %seen, $count, 'case identifiers are unique' );
for my $precision (qw(f64 f32)) {
    is( [ sort keys %{ $coverage{$precision} // {} } ],
        [ sort( Replay::names() ) ],
        "$precision covers every function"
    );
}

# Given every R line, when called publicly, then status, detail field and bits agree.
note($_) for @differences[ 0 .. ( $#differences < 9 ? $#differences : 9 ) ];
note( "replayed $count rows; " . scalar(@differences) . ' differences' );
is( scalar @differences, 0, 'all rows have equal status, detail field and bits' );

# Given changed expectations, when compared, then each mismatch is detected.
my ($valid) = grep { $_->{name} eq 'destroy' && !$_->{status} } @{$rows};
for my $field (qw(expected status field)) {
    my %changed = %{$valid};
    $changed{$field} = $field eq 'status' ? 1 : 'changed';
    like( Replay::compare_call( \%changed ), qr/\Q$valid->{case}\E/xms, "detects changed $field" );
}
done_testing;
1;
