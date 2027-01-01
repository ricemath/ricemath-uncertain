package Math::RiceMath::Uncertain::Text;
use strict;
use warnings;
use Carp qw(croak);
use Exporter 'import';
use POSIX qw(isfinite signbit);
use Math::BigFloat;
our @EXPORT_OK = qw(format_uncertain parse_uncertain);

# Exact binary value as a decimal, rounded half to even at the selected place.
sub rounded {
    my ( $value, $place ) = @_;
    my $decimal = Math::BigFloat->new( sprintf '%.1074f', $value );
    $decimal->bfround( $place >= 0 ? $place + 1 : $place, 'even' );
    my $text = $decimal->bstr();
    my $aft  = $place < 0 ? -$place : 0;
    $text .= q{.} if $aft && $text !~ /[.]/x;
    my ($tail) = $text =~ /[.]([0-9]*)/x;
    $text .= '0' x ( $aft - length( $tail // q{} ) );
    $text = q{-} . $text if signbit($value) && $text !~ /\A-/x;
    return $text;
}

sub format_uncertain {
    my ( $value, $uncertainty, $digits ) = @_;
    $digits //= 2;
    croak 'digits must be 1, 2 or 3' if $digits !~ /\A[123]\z/x;
    croak 'finite value and nonnegative finite uncertainty required'
        if !isfinite($value) || !isfinite($uncertainty) || $uncertainty < 0;
    return "$value+/-0" if !$uncertainty;
    my ($exponent) = ( sprintf '%e', $uncertainty ) =~ /e([+-][0-9]+)/x;
    my $place      = $exponent - $digits + 1;
    my $u          = rounded( $uncertainty, $place );
    my ($after)    = ( sprintf '%e', $u ) =~ /e([+-][0-9]+)/x;

    if ( $after > $exponent ) {
        $place = $after - $digits + 1;
        $u     = rounded( $uncertainty, $place );
    }
    return rounded( $value, $place ) . '+/-' . $u;
}

sub parse_uncertain {
    my ( $text, $implied ) = @_;
    croak 'text required' if !defined $text || ref $text;
    $text =~ s/\A\s+|\s+\z//gx;
    my $number = qr/[+-]?(?:[0-9]+(?:[.][0-9]*)?|[.][0-9]+)(?:[eE][+-]?[0-9]+)?/x;
    my ( $value, $u );
    if ( $text =~ /\A($number)\s*\+\/-\s*($number)\z/x ) {
        ( $value, $u ) = ( $1 + 0, $2 + 0 );
    }
    elsif ( $text =~ /\A($number)[(]([0-9]+(?:[.][0-9]+)?)[)]([eE][+-]?[0-9]+)?\z/x ) {
        my ( $nominal, $spread, $suffix ) = ( $1, $2, $3 // q{} );
        my ($fraction) = $nominal =~ /[.]([0-9]*)/x;
        my ($power)    = $nominal =~ /[eE]([+-]?[0-9]+)/x;
        my $scale      = 10**( ( $power // 0 ) - length( $fraction // q{} ) );
        my $common     = $suffix eq q{} ? 1 : 10**substr( $suffix, 1 );
        $value = $nominal * $common;
        $u     = $spread * ( $spread =~ /[.]/x ? 1 : $scale ) * $common;
    }
    elsif ( $text =~ /\A($number)\z/x ) {
        $value = $1 + 0;
        my ($fraction) = $text =~ /[.]([0-9]*)/x;
        my ($power)    = $text =~ /[eE]([+-]?[0-9]+)/x;
        $u = $implied ? 10**( ( $power // 0 ) - length( $fraction // q{} ) ) : 0;
    }
    else { croak 'invalid uncertain text'; }
    croak 'invalid uncertainty' if $u < 0 || !isfinite($u) || !isfinite($value);
    return [ $value, $u ];
}
1;
__END__

=head1 NAME

Math::RiceMath::Uncertain::Text - decimal uncertainty text

=head1 SYNOPSIS

    use Math::RiceMath::Uncertain::Text qw(format_uncertain parse_uncertain);
    my $pair = parse_uncertain('1+/-0');
    my $text = format_uncertain(@{$pair});

=head1 DESCRIPTION

Finite decimal formatting and parsing. See the main module for the public API.
Formatting rounds the exact binary value half to even, using core Math::BigFloat.

=head1 AUTHOR

Kevin J. Rice

=head1 LICENSE

MIT or Apache-2.0, at your option.
