package Math::RiceMath::Lindblad::FFI;
use 5.020;
use strict;
use warnings;
use FFI::Platypus;
use Carp                  qw(croak);
use FFI::Platypus::Buffer qw(scalar_to_buffer);
use File::Basename        qw(basename dirname);
use File::Spec;
use Math::RiceMath::Lindblad::Error;
{

    package Math::RiceMath::Lindblad::FFI::Complex;    ## no critic (Modules::ProhibitMultiplePackages) -- Distinct C record layout.
    use FFI::Platypus::Record;
    record_layout_1( double => 're', double => 'im' );
}
{

    package Math::RiceMath::Lindblad::FFI::Complex32;    ## no critic (Modules::ProhibitMultiplePackages) -- Distinct C record layout.
    use FFI::Platypus::Record;
    record_layout_1( float => 're', float => 'im' );
}
{

    package Math::RiceMath::Lindblad::FFI::Detail;       ## no critic (Modules::ProhibitMultiplePackages) -- Distinct C record layout.
    use FFI::Platypus::Record;
    record_layout_1(
        qw{sint32 code uint32 set uint64 expected uint64 found uint64 index
            double expected_value double found_value string(32) field string(128) reason}
    );
}

sub library_names {
    my ($os) = @_;
    $os //= $^O;
    return qw(ricemath_lindblad_capi.dll libricemath_lindblad_capi.dll) if $os eq 'MSWin32';
    return 'libricemath_lindblad_capi.dylib'                            if $os eq 'darwin';
    return 'libricemath_lindblad_capi.so';
}

sub not_found {
    my ($detail) = @_;
    my $names    = join q{/}, library_names();
    croak
        bless {
        message => "RICEMATH_LINDBLAD_LIB is not usable ($detail); library file $names; "
            . 'prebuilt archives: https://github.com/ricemath/ricemath-lindblad/releases' },
        'Math::RiceMath::Lindblad::Error::LibraryNotFound';
}

sub first_in {
    my ( $dirs, $names ) = @_;
    for my $dir ( grep { defined && length } @{$dirs} ) {
        for my $name ( @{$names} ) {
            my $file = File::Spec->catfile( $dir, $name );
            return $file if -f $file;
        }
    }
    return;
}

sub find_library {
    my (%override) = @_;
    my %env        = ( %ENV, %override );
    my $os         = $env{OS} // $^O;
    my @names      = library_names($os);
    my $sep        = $os eq 'MSWin32' ? q{;} : q{:};
    if ( defined $env{RICEMATH_LINDBLAD_LIB} && length $env{RICEMATH_LINDBLAD_LIB} ) {
        return $env{RICEMATH_LINDBLAD_LIB} if -f $env{RICEMATH_LINDBLAD_LIB};
        not_found("missing file $env{RICEMATH_LINDBLAD_LIB}");
    }
    my $root = dirname( dirname( dirname( dirname( dirname( dirname(__FILE__) ) ) ) ) );
    my @share
        = map { File::Spec->catdir( $_, 'auto', 'share', 'dist', 'Math-RiceMath-Lindblad' ) } @INC;
    my @dirs = map { split /\Q$sep\E/xms, $_ // q{} } @env{qw(LD_LIBRARY_PATH DYLD_LIBRARY_PATH)};
    push @dirs, split /\Q$sep\E/xms, $env{PATH} // q{} if $os eq 'MSWin32';
    push @dirs, qw(/usr/local/lib /usr/lib /opt/homebrew/lib);
    my @steps = (
        sub {
            require Alien::RiceMath;
            my @files
                = Alien::RiceMath->can('library_for')
                ? Alien::RiceMath->library_for('ricemath_lindblad_capi')
                : Alien::RiceMath->dynamic_libs;
            for my $file (@files) {
                next if !defined $file || !-f $file;
                my $base = basename($file);
                return $file if grep { $_ eq $base } @names;
            }
            return;
        },
        sub { first_in( \@share, \@names ) },
        sub { require FFI::CheckLib; FFI::CheckLib::find_lib( lib => 'ricemath_lindblad_capi' ) },
        sub { first_in( \@dirs,                                          \@names ) },
        sub { first_in( [ File::Spec->rel2abs("$root/target/release") ], \@names ) },
    );
    for my $i ( 0 .. $#steps ) {
        next if $env{NO_OPTIONAL} && $i == 0 || $env{NO_OPTIONAL} && $i == 2;
        my $found = eval { $steps[$i]->() };
        return $found if $found;
    }
    return not_found('no library found');
}

sub library {
    state $ffi;
    return $ffi if $ffi;
    my $selected = find_library();
    my $loaded   = FFI::Platypus->new( api => 2 );
    $loaded->lib($selected);
    $loaded->type( 'record(Math::RiceMath::Lindblad::FFI::Detail)*' => 'detail' );
    $ffi = $loaded;
    return $ffi;
}

sub binding {
    my ( $row, $suffix ) = @_;
    my ( $name, @params ) = split /\s+/xms, $row;
    my @public = grep { !/:[ovu]\z/xms } @params;
    @public = qw(d:s a:I values:V vectors:O work:O) if $name eq 'hermitian_eigensystem';
    my @keys = map { ( split /:/xms )[0] } @public;
    $row =~ s/model:M/d:s h:I jumps:I rates:R/gxms;
    my ( undef, @fields ) = split /\s+/xms, $row;
    @fields = map { [ split /:/xms ] } @fields;
    return sub { return invoke( $name . $suffix, \@keys, \@fields, $suffix, @_ ) };
}

sub invoke {
    my ( $name, $keys, $fields, $suffix, @args ) = @_;
    croak 'wrong argument count' if @args != @{$keys};
    my %bound;
    @bound{ @{$keys} } = @args;
    if ( my $model = delete $bound{model} ) {
        @bound{qw(d h jumps rates)} = @{$model}{qw(d h jumps rates)};
    }
    my $format = $suffix ? 'f*' : 'd*';
    my ( @native, @types, %buffers, %copies );
    for my $field ( @{$fields} ) {
        my ( $key, $kind ) = @{$field};
        if ( $kind =~ /\A[src]\z/xms ) {
            my ( $type, $value ) = native_scalar( $kind, $suffix, $bound{$key} );
            push @types,  $type;
            push @native, $value;
            next;
        }
        my $real   = $kind =~ /[RVvu]/xms;
        my $values = $bound{$key} // [0];
        my @flat   = flatten( $values, $real );
        @flat = ( 0, 0 ) if !@flat;
        $buffers{$key} = $kind eq 'u' ? pack( 'J', 0 ) : pack( $format, @flat );
        push @types, 'opaque';
        push @native, ( scalar_to_buffer( $buffers{$key} ) )[0];
        if ( $kind =~ /[IORV]/xms ) { push @types, 'size_t'; push @native, scalar @{$values}; }
        $copies{$key} = [ $values, $real ] if exists $bound{$key} && $kind =~ /[OV]/xms;
    }
    my $detail = Math::RiceMath::Lindblad::FFI::Detail->new;
    my $fn     = library()->function( 'rm_lindblad_' . $name, [ @types, 'detail' ], 'sint32' );
    my $status = $fn->call( @native, $detail );
    Math::RiceMath::Lindblad::Error->throw( $status, $detail ) if $status;
    for my $key ( keys %copies ) {
        my $v = $copies{$key}[0];
        @{$v} = @{ decode( $buffers{$key}, $format, $copies{$key}[1] ) }[ 0 .. $#{$v} ];
    }
    for my $field ( @{$fields} ) {
        my ( $key, $kind ) = @{$field};
        next if exists $bound{$key};
        return unpack 'J', $buffers{$key} if $kind eq 'u';
        return decode( $buffers{$key}, $format, $kind eq 'v' )->[0];
    }
    return;
}

sub native_scalar {
    my ( $kind, $suffix, $value ) = @_;
    if ( $kind eq 'c' ) {
        my $class = __PACKAGE__ . ( $suffix ? '::Complex32' : '::Complex' );
        my %parts = ref $value ? %{$value} : ( re => $value, im => 0 );
        return ( "record($class)", $class->new(%parts) );
    }
    return ( $kind eq 's' ? 'size_t' : $suffix ? 'float' : 'double', $value );
}

sub flatten {
    my ( $values, $real ) = @_;
    return @{$values} if $real;
    return map { ref $_ ? ( $_->{re}, $_->{im} ) : ( $_, 0 ) } @{$values};
}

sub decode {
    my ( $buffer, $format, $real ) = @_;
    my @flat = unpack $format, $buffer;
    return \@flat if $real;
    my @values;
    while (@flat) { push @values, { re => shift @flat, im => shift @flat }; }
    return \@values;
}
1;
__END__

=head1 NAME

Math::RiceMath::Lindblad::FFI - Internal native records and call marshalling

=head1 DESCRIPTION

Complex, Complex32 and Detail match the C layouts. Calls use separate native
buffers and detail records; caller outputs are copied only on success.

=cut
