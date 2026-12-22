package WithoutAlien;

use 5.020;
use strict;
use warnings;

# Make the standalone distribution test independent of an installed Alien::RiceMath.
unshift @INC, sub {
    my ( undef, $file ) = @_;
    die "Alien::RiceMath disabled for standalone test\n" if $file eq 'Alien/RiceMath.pm';
    return;
};

1;

__END__

=head1 NAME

WithoutAlien - Block Alien::RiceMath during standalone distribution tests

=head1 DESCRIPTION

The gate loads this test helper to check that an explicit C library path works
without Alien::RiceMath, even when that dependency is installed on the machine.

=cut
