package main;

use 5.020;
use strict;
use warnings;

use Test2::V0;
use File::Basename qw(dirname);
use File::Find     qw(find);
use File::Spec;
use autodie qw(open close);

my $dist = File::Spec->catdir( dirname(__FILE__), '..' );

sub read_text {
    my ($path) = @_;
    open my $handle, '<', $path;
    local $/ = undef;
    my $text = <$handle>;
    close $handle;
    return $text;
}

# Given the dist, when its manifest is compared, then every file is listed and exists.
my $meta_files  = qr{META[.](?:yml|json)|MYMETA[.][^/]*}xms;
my $build_files = qr{Makefile|Makefile[.]old|pm_to_blib}xms;
my $generated   = qr{(?:\A|/)(?:$meta_files|$build_files)\z|\Ablib/}xms;
my @names       = map { ( split /\s/xms )[0] // q{} } split /\n/xms,
    read_text( File::Spec->catfile( $dist, 'MANIFEST' ) );
my @manifest = grep { length && !/$generated/xms } @names;
my @files;
find(
    {   no_chdir => 1,
        wanted   => sub {
            return if !-f $File::Find::name;
            my $rel = File::Spec->abs2rel( $File::Find::name, $dist );
            push @files, $rel if $rel !~ /$generated/xms;
        },
    },
    $dist
);
is( [ sort @manifest ], [ sort @files ], 'MANIFEST lists every distribution file exactly once' );
for my $file (@manifest) {
    ok( -f File::Spec->catfile( $dist, $file ), "MANIFEST entry exists: $file" );
}

# Given Cargo.toml, when the module loads, then its version matches the crate.
require Math::RiceMath::Lindblad;
pass('module loads');
my $cargo_file = File::Spec->catfile( $dist, '..', 'Cargo.toml' );
if ( -f $cargo_file ) {
    my ($version) = read_text($cargo_file) =~ /^version\s*=\s*"([^"]+)"/xms;
    ok( defined $version, 'Cargo.toml has a version' );
    ( my $have = $Math::RiceMath::Lindblad::VERSION ) =~ s/\Av//xms;
    is( $have, $version, 'module and crate versions match' );
}
is( scalar @Math::RiceMath::Lindblad::EXPORT_OK, 82, 'all functions export both precisions' );

# Given the repository workflow, when its release policy is read, then CPAN upload is tag-only.
# This is a repo-only check: an unpacked tarball has no .github folder above it, so skip there.
my $workflow = File::Spec->catfile( $dist, '..', '.github', 'workflows', 'cpan.yml' );
if ( !-f $workflow ) {
    pass('repo-only workflow checks skipped outside the repository');
}
else {
    ok( -f $workflow, 'CPAN workflow exists' );
    my $workflow_text = read_text($workflow);
    like(
        $workflow_text,
        qr/tags:\s*\[['"]v\*['"],\s*['"]perl-v\*['"]\]/xms,
        'workflow triggers on v* and perl-v* tags'
    );
    like( $workflow_text, qr/^\s*workflow_dispatch\s*:/xms, 'workflow supports manual test runs' );
    like( $workflow_text, qr/^\s*environment:\s*cpan\s*$/xms, 'publish uses the cpan environment' );
    like(
        $workflow_text,
        qr{https://fastapi[.]metacpan[.]org}xms,
        'publish checks MetaCPAN for an existing release'
    );
    like(
        $workflow_text,
        qr/if:\s*github[.]event_name\s*==\s*'push'\s*&&/xms,
        'publish requires a tag push'
    );
    like(
        $workflow_text,
        qr{startsWith\(github[.]ref,\s*'refs/tags/v'\)}xms,
        'publish accepts v tags'
    );
    like(
        $workflow_text,
        qr{startsWith\(github[.]ref,\s*'refs/tags/perl-v'\)}xms,
        'publish accepts perl-v tags'
    );
    like(
        $workflow_text,
        qr/cpan-upload\s+-u\s+"\$PAUSE_USER"\s+-p\s+"\$PAUSE_PASSWORD"/xms,
        'workflow uploads with cpan-upload'
    );
}

done_testing;

1;
