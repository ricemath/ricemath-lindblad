package Math::RiceMath::Lindblad::Error;
use 5.020;
use strict;
use warnings;
use Carp qw(croak);
use overload q{""} => sub { return $_[0]->{message} }, fallback => 1;
my @kinds = qw(Ok InvalidInput NoValue NullPointer Panic UnknownError);
my @names = qw(ok invalid_input no_value null_pointer panic unknown_error);

for my $kind ( @kinds, 'LibraryNotFound' ) {
    no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Install the closed set of exception subclasses.
    @{ __PACKAGE__ . "::${kind}::ISA" } = (__PACKAGE__);
}
for my $field (
    qw(status kind kind_name field reason position expected found index expected_value found_value))
{
    no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Generate read-only accessors for C detail fields.
    *{$field} = sub { return $_[0]->{$field} };
}

sub throw {
    my ( $class, $status, $detail ) = @_;
    my $kind = $status & 255;
    my %error;
    @error{qw(status kind kind_name position field reason)} = (
        $status, $kind,
        $names[$kind] // 'unknown',
        ( $status >> 8 ) ? ( $status >> 8 ) - 1 : undef,
        unpack( 'Z*', $detail->field ),
        unpack( 'Z*', $detail->reason )
    );
    my $bit = 1;
    for my $field (qw(expected found index expected_value found_value)) {
        $error{$field} = $detail->$field() if $detail->set & $bit;
        $bit <<= 1;
    }
    $error{message} = "$error{kind_name}: $error{field}: $error{reason}";
    croak bless \%error, $class . '::' . ( $kinds[$kind] // 'UnknownError' );
}
1;
__END__

=head1 NAME

Math::RiceMath::Lindblad::Error - Exceptions carrying C error detail

=head1 DESCRIPTION

Accessors expose C status, kind, kind_name, field, reason and zero-based position
(undef if absent). Numeric fields exist only when their presence bits are set.
throw raises InvalidInput, NoValue, NullPointer, Panic or UnknownError;
LibraryNotFound identifies loading failures. Exceptions stringify to a message.

=cut
