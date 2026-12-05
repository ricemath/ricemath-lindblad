package Math::RiceMath::Lindblad::Error;

use 5.020;
use strict;
use warnings;
use Carp qw(croak);
use overload q{""} => sub { return $_[0]->{message} }, fallback => 1;

my @kinds = qw(Ok InvalidInput NoValue NullPointer Panic UnknownError);
my @names = qw(ok invalid_input no_value null_pointer panic unknown_error);
for my $kind ( @kinds, 'LibraryNotFound' ) {
    no strict 'refs';    ## no critic (ProhibitNoStrict) -- Install the closed set of exception subclasses.
    @{ __PACKAGE__ . "::${kind}::ISA" } = (__PACKAGE__);
}
for my $field (
    qw(status kind kind_name field reason position expected found index expected_value found_value))
{
    no strict 'refs';    ## no critic (ProhibitNoStrict) -- Generate read-only accessors for C detail fields.
    *{$field} = sub { return $_[0]->{$field} };
}

sub throw {
    my ( $class, $status, $detail ) = @_;
    my $kind  = $status & 255;
    my %error = (
        status    => $status,
        kind      => $kind,
        kind_name => $names[$kind] // 'unknown',
        position  => ( $status >> 8 ) ? ( $status >> 8 ) - 1 : undef,
        field     => $detail->field,
        reason    => $detail->reason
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

Read-only accessors expose status, kind, kind_name, field, reason and position.
Numeric fields expected, found, index, expected_value and found_value are stored
only when the corresponding C presence bit is set. Position is zero-based or
undef. throw converts a status and detail record into InvalidInput, NoValue,
NullPointer, Panic or UnknownError. LibraryNotFound identifies loading failures.
Exceptions stringify to their message.

=cut
