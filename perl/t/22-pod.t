package main;

use 5.020;
use strict;
use warnings;

use Test2::V0;
use Carp           qw(croak);
use File::Basename qw(dirname);
use File::Find     qw(find);
use File::Spec;
use File::Temp qw(tempfile);
use Pod::Checker;

my $dist = File::Spec->rel2abs( File::Spec->catdir( dirname(__FILE__), '..' ) );
my $lib  = File::Spec->catdir( $dist, 'lib' );
my $main = File::Spec->catfile( $lib, 'Math', 'RiceMath', 'Lindblad.pm' );

sub slurp {
    my ($path) = @_;
    open my $fh, '<', $path or croak "open $path: $!";
    local $/ = undef;
    my $text = <$fh>;
    close $fh or croak "close $path: $!";
    return $text;
}

# Given every module, when Pod::Checker runs, then it reports no errors or warnings.
sub check_modules {
    my @modules;
    find( { wanted => sub { push @modules, $File::Find::name if /[.]pm\z/xms }, no_chdir => 1 },
        $lib );
    ok( scalar @modules, 'found .pm files under lib/' );
    for my $file ( sort @modules ) {
        my $checker = Pod::Checker->new( -warnings => 2 );
        open my $null, '>', File::Spec->devnull or croak "devnull: $!";
        $checker->parse_from_file( $file, $null );
        close $null or croak "close: $!";
        is( [ $checker->num_errors, $checker->num_warnings ],
            [ 0,                    0 ],
            "Pod::Checker is clean for $file"
        );
    }
    return;
}
check_modules();

# Given the main module, when its headings are read, then all 13 sections exist in order.
my $text     = slurp($main);
my @expected = (
    'NAME',                      'VERSION',  'SYNOPSIS',  'DESCRIPTION',
    'INSTALLATION',              'EXPORTS',  'FUNCTIONS', 'ERRORS',
    'NUMBER TYPES AND ACCURACY', 'SEE ALSO', 'SUPPORT',   'AUTHOR',
    'COPYRIGHT AND LICENSE',
);
my @heads = $text =~ /^=head1[ ]+(.+?)\s*$/xmsg;
is( \@heads, \@expected, 'the 13 required =head1 sections are present in order' );
like( $text, qr{https://justanyone[.]com}xms, 'the POD names https://justanyone.com' );

# Given @EXPORT_OK, when the POD is read, then every function has a non-empty =head2 entry.
require Math::RiceMath::Lindblad;
my %doc;
while ( $text =~ /^=head2[ ]+(\w+)\s*\n(.*?)(?=^=head[12]|^=cut)/xmsg ) {
    $doc{$1} = $2;
}
my @exports = @Math::RiceMath::Lindblad::EXPORT_OK;
ok( scalar @exports, 'EXPORT_OK is not empty' );
for my $name (@exports) {
    ok( defined $doc{$name} && $doc{$name} =~ /\S/xms, "POD documents $name" );
}

# Given the SYNOPSIS, when executed, then it exits 0 and prints the documented output.
sub check_synopsis {
    my ($pod)   = @_;
    my ($syn)   = $pod            =~ /^=head1[ ]SYNOPSIS\s*\n(.*?)^=head1/xms;
    my ($block) = ( $syn // q{} ) =~ /((?:^[ ]{4}[^\n]*\n|^\n)+)/xms;
    my $code    = $block // q{};
    $code =~ s/^[ ]{4}//gxms;
    like( $code, qr/use[ ]strict;/xms,                  'SYNOPSIS enables strict' );
    like( $code, qr/use[ ]warnings;/xms,                'SYNOPSIS enables warnings' );
    like( $code, qr/use[ ]Math::RiceMath::Lindblad/xms, 'SYNOPSIS imports the module' );
    unlike( $code, qr/\$VERSION/xms, 'SYNOPSIS computes results instead of printing VERSION' );
    like( $code, qr/printf?[ ]/xms, 'SYNOPSIS prints results' );
    my $native = eval { Math::RiceMath::Lindblad::FFI::find_library() };
    my $error  = $@;

    if ( !$native && !defined $ENV{RICEMATH_LINDBLAD_LIB} ) {
        isa_ok( $error, ['Math::RiceMath::Lindblad::Error::LibraryNotFound'] );
    SKIP: { skip 'no native library found on this machine', 2; }
        return;
    }
    local $ENV{RICEMATH_LINDBLAD_LIB} = $ENV{RICEMATH_LINDBLAD_LIB} // $native;
    my ( $fh, $script ) = tempfile( 'synopsis-XXXXXX', SUFFIX => '.pl', TMPDIR => 1, UNLINK => 1 );
    print {$fh} $code or croak "write: $!";
    close $fh         or croak "close: $!";
    open my $run, '-|', $^X, "-I$lib", $script or croak "run synopsis: $!";
    my $output = do { local $/ = undef; <$run> };
    my $closed = close $run;
    is( $?, 0, 'SYNOPSIS exits 0' );
    my ($expected) = ( $syn // q{} ) =~ /The[ ]program[ ]prints:\n\n(.*)/xms;
    $expected //= q{};
    $expected =~ s/^[ ]{4}//gxms;
    $expected =~ s/\s+\z/\n/xms;
    ok( $closed && $output && $output eq $expected, 'SYNOPSIS prints its concrete results' );
    return;
}
check_synopsis($text);

# Given the dist, when Changes is read, then it mentions the current version.
my $changes = File::Spec->catfile( $dist, 'Changes' );
ok( -f $changes, 'Changes exists' );
my $version = $Math::RiceMath::Lindblad::VERSION =~ s/\Av//xmsr;
like( slurp($changes), qr/\Q$version\E/xms, "Changes mentions $version" );

done_testing;

1;
