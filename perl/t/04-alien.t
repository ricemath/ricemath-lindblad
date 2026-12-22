package main;

use 5.020;
use strict;
use warnings;

use Test2::V0;
use Carp qw(croak);
use File::Spec;
use File::Temp qw(tempdir);
use Math::RiceMath::Lindblad::FFI;

{

    package Alien::RiceMath;    ## no critic (Modules::ProhibitMultiplePackages) -- Fake optional provider for loader tests.
    our @LIBS;
    our $FAIL;

    sub dynamic_libs {
        die "Alien lookup failed\n" if $FAIL;
        return @LIBS;
    }
}

local $INC{'Alien/RiceMath.pm'} = __FILE__;
my $tmp = tempdir( CLEANUP => 1 );

sub touch {
    my ($name) = @_;
    my $file = File::Spec->catfile( $tmp, $name );
    open my $fh, '>', $file or croak "open: $!";
    close $fh or croak "close: $!";
    return $file;
}

my $other = touch('libricemath_other_capi.so');
my $own   = touch('libricemath_lindblad_capi.so');
my $share = File::Spec->catdir( $tmp, 'auto', 'share', 'dist', 'Math-RiceMath-Lindblad' );
require File::Path;
File::Path::make_path($share);
my $fallback = File::Spec->catfile( $share, 'libricemath_lindblad_capi.so' );
open my $fh, '>', $fallback or croak "open: $!";
close $fh or croak "close: $!";
local @INC = ( $tmp, @INC );
my %env = ( RICEMATH_LINDBLAD_LIB => q{}, NO_OPTIONAL => 0, OS => 'linux' );

# Given another module first, when Alien is queried, then the listed Lindblad file is selected.
local @Alien::RiceMath::LIBS = ( $other, $own );
is( Math::RiceMath::Lindblad::FFI::find_library(%env),
    $own, 'selects Lindblad after another module' );

# Given only another module beside an unlisted Lindblad file, when queried, then share is next.
@Alien::RiceMath::LIBS = ($other);
is( Math::RiceMath::Lindblad::FFI::find_library(%env),
    $fallback, 'ignores unlisted sibling library' );

# Given library_for, when queried, then the module key is passed and dynamic_libs is not called.
{
    my @keys;
    my $mock = mock 'Alien::RiceMath' =>
        ( add => [ library_for => sub { push @keys, $_[1]; return $own; } ], );
    local $Alien::RiceMath::FAIL = 1;
    is( Math::RiceMath::Lindblad::FFI::find_library(%env), $own,
        'uses library_for when available' );
    is( \@keys, ['ricemath_lindblad_capi'], 'requests the Lindblad library key' );
}

# Given a wrong, absent or missing library_for result, when queried, then the next loader step runs.
for my $result ( $other, undef,
    File::Spec->catfile( $tmp, 'missing', 'libricemath_lindblad_capi.so' ) )
{
    my $mock = mock 'Alien::RiceMath' => ( add => [ library_for => sub { return $result; } ] );
    is( Math::RiceMath::Lindblad::FFI::find_library(%env),
        $fallback, 'rejects unusable library_for result' );
}

# Given Alien dies, when either method runs, then the loader continues to the share step.
{
    local $Alien::RiceMath::FAIL = 1;
    is( Math::RiceMath::Lindblad::FFI::find_library(%env),
        $fallback, 'dynamic_libs failure falls back' );
    my $mock
        = mock 'Alien::RiceMath' => ( add => [ library_for => sub { die "lookup failed\n"; } ] );
    is( Math::RiceMath::Lindblad::FFI::find_library(%env),
        $fallback, 'library_for failure falls back' );
}

# Given an explicit path, when Alien would die, then the explicit path still wins.
{
    local $Alien::RiceMath::FAIL = 1;
    is( Math::RiceMath::Lindblad::FFI::find_library( %env, RICEMATH_LINDBLAD_LIB => $other ),
        $other, 'explicit library precedes Alien' );
}

done_testing;

1;
