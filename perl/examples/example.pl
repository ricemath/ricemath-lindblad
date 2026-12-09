package main;

use 5.020;
use strict;
use warnings;

use Math::RiceMath::Lindblad qw(number_operator trace_of thermal_state purity_of);
use Math::RiceMath::Lindblad qw(bloch_state bloch_vector destroy);

my @number = map { { re => 0, im => 0 } } 1 .. 9;
number_operator( 3, \@number );
my $trace = trace_of( 3, \@number );
printf "trace of N (d=3): %.6f %.6f\n", $trace->{re}, $trace->{im};

my @thermal = map { { re => 0, im => 0 } } 1 .. 4;
thermal_state( 2, 1.0, \@thermal );
printf "thermal purity (nbar=1): %.6f\n", purity_of( 2, \@thermal );

my @state = map { { re => 0, im => 0 } } 1 .. 4;
bloch_state( 0.0, 0.0, 1.0, \@state );
my @vector = ( 0, 0, 0 );
bloch_vector( \@state, \@vector );
printf "bloch vector: %.6f %.6f %.6f\n", @vector;

my @lower = map { { re => 0, im => 0 } } 1 .. 9;
destroy( 3, \@lower );
printf "destroy(3)[0][1]: %.6f\n", $lower[1]{re};

my @short = ( { re => 0, im => 0 } );
my $ok    = eval { destroy( 3, \@short ); 1 };
if ( !$ok ) {
    my $error = $@;
    if ( ref $error && $error->isa('Math::RiceMath::Lindblad::Error') ) {
        printf "caught %s\n", $error->kind_name;
    }
}

1;
