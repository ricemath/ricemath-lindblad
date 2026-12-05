package Math::RiceMath::Lindblad::FFI;

use 5.020;
use strict;
use warnings;
use FFI::Platypus;
use FFI::Platypus::Buffer qw(scalar_to_buffer);
use File::Basename qw(dirname);
use File::Spec;
use Math::RiceMath::Lindblad::Error;

{ package Math::RiceMath::Lindblad::FFI::Complex;
    use FFI::Platypus::Record;
    record_layout_1( double => 're', double => 'im' );
}
{ package Math::RiceMath::Lindblad::FFI::Complex32;
    use FFI::Platypus::Record;
    record_layout_1( float => 're', float => 'im' );
}
{ package Math::RiceMath::Lindblad::FFI::Detail;
    use FFI::Platypus::Record;
    record_layout_1( sint32 => 'code', uint32 => 'set', uint64 => 'expected',
        uint64 => 'found', uint64 => 'index', double => 'expected_value',
        double => 'found_value', 'string(32)' => 'field', 'string(128)' => 'reason' );
}

sub library {
    state $ffi;
    return $ffi if $ffi;
    my $root = dirname( dirname( dirname( dirname( dirname( dirname(__FILE__) ) ) ) ) );
    my $path = File::Spec->rel2abs( File::Spec->catfile( $root, 'target', 'release',
        'libricemath_lindblad_capi' . ( $^O eq 'darwin' ? '.dylib' : '.so' ) ) );
    my $selected = $ENV{RICEMATH_LINDBLAD_LIB} // $path;
    if ( !-f $selected ) {
        die bless { message => "RICEMATH_LINDBLAD_LIB=$selected; repository library=$path" },
            'Math::RiceMath::Lindblad::Error::LibraryNotFound';
    }
    my $loaded = FFI::Platypus->new( api => 2 );
    $loaded->lib($selected);
    $loaded->type( 'record(Math::RiceMath::Lindblad::FFI::Detail)' => 'detail' );
    $ffi = $loaded;
    return $ffi;
}

sub bind {
    my ( $row, $suffix ) = @_;
    my ( $name, @params ) = split / /xms, $row;
    my @public = grep { !/:[ovu]\z/xms } @params;
    @public = qw(d:s a:I values:V vectors:O work:O) if $name eq 'hermitian_eigensystem';
    my @keys = map { ( split /:/xms )[0] } @public;
    $row =~ s/model:M/d:s h:I jumps:I rates:V/gxms;
    my @fields = map { [ split /:/xms ] } ( split / /xms, $row )[ 1 .. scalar( split / /xms, $row ) - 1 ];
    return sub { return invoke( $name . $suffix, \@keys, \@fields, $suffix, @_ ) };
}

sub invoke {
    my ( $name, $keys, $fields, $suffix, @args ) = @_;
    die 'wrong argument count' if @args != @{$keys};
    my %bound;
    @bound{@{$keys}} = @args;
    if ( my $model = delete $bound{model} ) { @bound{qw(d h jumps rates)} = @{$model}{qw(d h jumps rates)}; }
    my $format = $suffix ? 'f*' : 'd*';
    my ( @native, @types, %buffers, %copies );
    for my $field ( @{$fields} ) {
        my ( $key, $kind ) = @{$field};
        if ( $kind eq 's' || $kind eq 'r' ) {
            push @types, $kind eq 's' ? 'size_t' : $suffix ? 'float' : 'double';
            push @native, $bound{$key};
            next;
        }
        my $real = $kind =~ /[Vvu]/xms;
        my $values = $bound{$key} // [0];
        my @flat = map { $real ? $_ : ref $_ ? ( $_->{re}, $_->{im} ) : ( $_, 0 ) } @{$values};
        $buffers{$key} = $kind eq 'u' ? pack( 'J', 0 ) : pack( $format, @flat ? @flat : (0, 0) );
        push @types, 'opaque';
        push @native, scalar_to_buffer( $buffers{$key} );
        pop @native; # scalar_to_buffer returns pointer and byte length in list context.
        if ( $kind =~ /[IOV]/xms ) { push @types, 'size_t'; push @native, scalar @{$values}; }
        $copies{$key} = [ $values, $real ] if exists $bound{$key} && $kind =~ /[OV]/xms;
    }
    my $detail = Math::RiceMath::Lindblad::FFI::Detail->new;
    my $status = library()->function( 'rm_lindblad_' . $name, [ @types, 'detail' ], 'sint32' )->call( @native, $detail );
    Math::RiceMath::Lindblad::Error->throw( $status, $detail ) if $status;
    for my $key ( keys %copies ) { @{$copies{$key}[0]} = @{ decode( $buffers{$key}, $format, $copies{$key}[1] ) }; }
    for my $field ( @{$fields} ) {
        my ( $key, $kind ) = @{$field};
        next if exists $bound{$key};
        return unpack 'J', $buffers{$key} if $kind eq 'u';
        return decode( $buffers{$key}, $format, $kind eq 'v' )->[0];
    }
    return;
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

Complex, Complex32 and Detail match the C header layouts. library loads the
configured shared object or the repository release build. bind creates a call
with separate buffers and detail storage; outputs are copied only on success.

=cut
