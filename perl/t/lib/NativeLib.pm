package NativeLib;
use 5.020;
use strict;
use warnings;

# Given a machine, when asked, then return a skip reason if the C library is missing, else undef.
sub skip_reason {
    my $found = eval {
        require Math::RiceMath::Lindblad::FFI;
        Math::RiceMath::Lindblad::FFI::find_library();
    };
    return if $found;
    return 'native library not found: set RICEMATH_LINDBLAD_LIB to the library file, '
        . 'or get a prebuilt archive from https://github.com/ricemath/ricemath-lindblad/releases';
}

1;

__END__

=head1 NAME

NativeLib - skip reason for tests that need the C library

=head1 DESCRIPTION

C<skip_reason> returns a message that names RICEMATH_LINDBLAD_LIB when the C library is not found. It returns undef when the library is found.

=cut
