package main;

use 5.020;
use strict;
use warnings;

use Test2::V0;
use version                  ();
use Math::RiceMath::Lindblad qw(number_operator trace_of);
use Math::RiceMath::Lindblad::FFI;

# Given each platform name, when names are listed, then the file names match.
is( [ Math::RiceMath::Lindblad::FFI::library_names('MSWin32') ],
    [qw(ricemath_lindblad_capi.dll libricemath_lindblad_capi.dll)],
    'Windows names'
);
is( [ Math::RiceMath::Lindblad::FFI::library_names('darwin') ],
    ['libricemath_lindblad_capi.dylib'],
    'macOS name'
);
is( [ Math::RiceMath::Lindblad::FFI::library_names('linux') ],
    ['libricemath_lindblad_capi.so'],
    'Linux name'
);
ok( version::is_strict($Math::RiceMath::Lindblad::VERSION), 'version is strict' );

# Given a missing library path, when the loader runs, then it throws LibraryNotFound.
my $error = dies {
    Math::RiceMath::Lindblad::FFI::find_library( RICEMATH_LINDBLAD_LIB => '/no/such/lib.so' );
};
isa_ok( $error, ['Math::RiceMath::Lindblad::Error::LibraryNotFound'], 'error class' );
my $url = 'https://github.com/ricemath/ricemath-lindblad/releases';
ok( index( "$error", 'RICEMATH_LINDBLAD_LIB' ) >= 0, 'names the variable' );
ok( index( "$error", $url ) >= 0,                    'names the releases URL' );

# Given a found library, when core functions run, then they return results.
my $lib = eval { Math::RiceMath::Lindblad::FFI::find_library() };
if ( !$lib ) {
    diag('no native library found; live FFI calls skipped');
}
else {
    my @n = map { { re => 0, im => 0 } } 1 .. 9;
    number_operator( 3, \@n );
    is( trace_of( 3, \@n )->{re}, 3, 'trace of N for d=3 is 0+1+2' );
}
done_testing;

1;
