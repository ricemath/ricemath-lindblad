package main;

use 5.020;
use strict;
use warnings;

use Test2::V0;
use Carp           qw(croak);
use Cwd            qw(getcwd);
use File::Basename qw(dirname);
use File::Spec;
use File::Temp qw(tempdir);
use JSON::PP   qw(decode_json);

my $dist = File::Spec->rel2abs( File::Spec->catdir( dirname(__FILE__), '..' ) );
my $top  = File::Spec->catdir( $dist, '..' );
plan( skip_all => 'repository checkout required' )
    if !-d File::Spec->catdir( $top, '.git' ) && !-f File::Spec->catfile( $top, '.git' );

# Given make is missing, when the test starts, then it skips with a reason.
my $make = $ENV{MAKE} // 'make';
my $have = grep { -x File::Spec->catfile( $_, $make ) } File::Spec->path;
skip_all('make is not installed') if !$have;

# Given a temporary copy of perl/ outside the tree, when the dist is built, then every step works.
my $tmp  = tempdir( CLEANUP => 1 );
my $copy = File::Spec->catdir( $tmp, 'perl' );
is( system( 'cp', '-R', $dist, $copy ), 0, 'copy perl/ outside the tree' );
my $start = getcwd();
chdir $copy or croak "chdir: $!";
for my $step ( [ $^X, 'Makefile.PL' ], [ $make, 'distcheck' ], [ $make, 'dist' ] ) {
    is( system( @{$step} ), 0, "@{$step} works" );
}

# Given generated metadata, when runtime requirements are read, then Alien is required.
open my $meta_fh, '<', 'MYMETA.json' or croak "open metadata: $!";
my $metadata = decode_json( do { local $/ = undef; <$meta_fh> } );
close $meta_fh or croak "close metadata: $!";
ok( exists $metadata->{prereqs}{runtime}{requires}{'Alien::RiceMath'},
    'Alien::RiceMath is a runtime prerequisite' );
chdir $start or croak "chdir: $!";
my @tarballs = glob File::Spec->catfile( $copy, '*.tar.gz' );
is( scalar @tarballs, 1, 'make dist wrote one tarball' );
like(
    $tarballs[0] // q{},
    qr/Math-RiceMath-Lindblad-v0[.]1[.]2[.]tar[.]gz\z/xms,
    'tarball has the expected name'
);

done_testing;

1;
