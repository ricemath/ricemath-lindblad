# Math::RiceMath::Lindblad

This module calculates Lindblad master equation results for open quantum systems.
It calls the RiceMath Lindblad C library through FFI::Platypus.

```sh
cpanm Math::RiceMath::Lindblad@0.1.2
```

If the registry does not have this version, build it from the source:
follow the build steps in
https://github.com/ricemath/ricemath-lindblad/blob/main/docs/perl.md .

The module needs the native C library.
Download a prebuilt archive from https://github.com/ricemath/ricemath-lindblad/releases.
Set `RICEMATH_LINDBLAD_LIB` to the full path of the library file.

Example:

    use Math::RiceMath::Lindblad qw(number_operator trace_of);
    my @n = map { { re => 0, im => 0 } } 1 .. 9;
    number_operator( 3, \@n );
    my $t = trace_of( 3, \@n );
    print "trace: $t->{re}\n";

Read the full guide in docs/perl.md.
