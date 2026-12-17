package main;

use 5.020;
use strict;
use warnings;

use Test2::V0;
use File::Basename qw(dirname);
use File::Spec;
use autodie qw(open close);
use Math::RiceMath::Lindblad;

my $root = File::Spec->catdir( dirname(__FILE__), '..', '..' );
plan( skip_all => 'repository checkout required' )
    if !-d File::Spec->catdir( $root, '.git' ) && !-f File::Spec->catfile( $root, '.git' );

sub read_text {
    my ($path) = @_;
    open my $handle, '<', $path;
    local $/ = undef;
    my $text = <$handle>;
    close $handle;
    return $text;
}

my $doc    = read_text( File::Spec->catfile( $root, 'docs', 'perl.md' ) );
my $script = File::Spec->catfile( $root, 'perl', 'examples', 'example.pl' );
my $source = read_text($script);

# Given the document, when its perl block is read, then it equals the script.
my ($block) = $doc =~ /^```perl\n(package\ main;.*?)```\n/xms;
is( $block, $source, 'the perl block equals perl/examples/example.pl' );

# Given the marker, when the example runs, then its output equals the text block line by line.
my $marker = "<!-- expected output of perl/examples/example.pl -->\n\n```text\n";
my $start  = index $doc, $marker;
my $expected;
if ( $start >= 0 ) {
    my $from = $start + length $marker;
    $expected = substr $doc, $from, index( $doc, '```', $from ) - $from;
}
ok( defined $expected, 'the document has the expected output block' );
my $libdir = File::Spec->catdir( $root, 'perl', 'lib' );
open my $run, '-|', $^X, "-I$libdir", $script;
my $actual = do { local $/ = undef; <$run> };
close $run;
my @want = split /\n/xms, $expected // q{};
my @got  = split /\n/xms, $actual;

for my $i ( 0 .. ( @want > @got ? $#want : $#got ) ) {
    is( $got[$i], $want[$i], 'output line ' . ( $i + 1 ) . ' equals the document' );
}

# Given EXPORT_OK, when the document is searched, then it names every function.
for my $name (@Math::RiceMath::Lindblad::EXPORT_OK) {
    ok( index( $doc, $name ) >= 0, "document names $name" );
}

done_testing;

1;
