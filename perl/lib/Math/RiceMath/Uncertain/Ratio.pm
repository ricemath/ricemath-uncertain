package Math::RiceMath::Uncertain::Ratio;
## no critic (Subroutines::ProhibitManyArgs) -- ratio_interval keeps the argument list of the Rust function.
use strict;
use warnings;
use Exporter 'import';
use POSIX ();
use Math::RiceMath::Uncertain::Error;
our @EXPORT_OK = qw(ratio_interval ratio_interval_of);

sub _fail   { my ($kind) = @_; return "Math::RiceMath::Uncertain::Error::$kind"->throw() }
sub _finite { my ($v)    = @_; return POSIX::isfinite($v) ? 1 : 0 }
sub _max    { my ( $x, $y ) = @_; return $x > $y ? $x : $y }

# The checks and the scaled formulas of src/ratio.rs; the same steps, in the same order.
sub _validate {
    my ( $a, $ua, $b, $ub, $correlation, $k ) = @_;
    _fail('RatioNonFinite')          if grep { !_finite($_) } $a, $ua, $b, $ub, $correlation, $k;
    _fail('RatioNegativeStdDev')     if $ua < 0           || $ub < 0;
    _fail('RatioInvalidCorrelation') if $correlation < -1 || $correlation > 1;
    _fail('RatioInvalidFactor')      if $k <= 0;
    _fail('RatioZeroDenominator')    if $b == 0 && $ub == 0;
    return;
}

sub _result {
    my ( $kind, $low, $high ) = @_;
    return { kind => $kind, low => $low, high => $high };
}

sub ratio_interval {
    my ( $a, $ua, $b, $ub, $correlation, $k ) = @_;
    $correlation //= 0;
    $k           //= 1;
    _validate( $a, $ua, $b, $ub, $correlation, $k );
    my $s_a = _max( abs($a), $ua );
    $s_a = 1 if $s_a == 0;
    my $s_b = _max( abs($b), $ub );
    my ( $a1, $ua1, $b1, $ub1 ) = ( $a / $s_a, $ua / $s_a, $b / $s_b, $ub / $s_b );
    my $k2    = $k * $k;
    my $big_a = ( $b1 - $k * $ub1 ) * ( $b1 + $k * $ub1 );
    my $big_c = ( $a1 - $k * $ua1 ) * ( $a1 + $k * $ua1 );
    my $big_b = $a1 * $b1 - $k2 * $correlation * $ua1 * $ub1;
    my $p     = $b1 * $ua1;
    my $q     = $a1 * $ub1;
    my $m     = $p - $correlation * $q;
    my $g     = ( 1 - $correlation ) * ( 1 + $correlation );
    my $s     = $m * $m + $g * $q * $q;
    my $w     = $g * $ua1 * $ua1 * $ub1 * $ub1;
    my $d     = $s - $k2 * $w;
    my $rho   = $s_a / $s_b;
    my $back  = sub { my ($r) = @_; return $r == 0 ? 0 : $r * $rho };
    my $sign  = $big_b < 0 ? -1 : 1;

    if ( $big_a == 0 ) {
        return _result('Unlimited') if $big_b == 0;
        my $x = $back->( $big_c / ( $big_b + $big_b ) );
        return $big_b > 0 ? _result( 'AtLeast', $x, undef ) : _result( 'AtMost', undef, $x );
    }
    return _result('Unlimited') if $big_a < 0 && $d <= 0;
    my $root = $d > 0 ? sqrt($d) : 0;
    my $t    = $big_b + $sign * $k * $root;
    my $r1   = $back->( $t / $big_a );
    my $r2   = $back->( $t == 0 ? 0 : $big_c / $t );
    my ( $lo, $hi ) = $r1 <= $r2 ? ( $r1, $r2 ) : ( $r2, $r1 );
    return _result( $big_a > 0 ? 'Bounded' : 'Outside', $lo, $hi );
}

# The same call for two Uncertain objects; shared inputs set the correlation.
sub ratio_interval_of {
    my ( $a, $b, $k ) = @_;
    my ( $ua, $ub ) = ( $a->std_dev(), $b->std_dev() );
    my $corr = 0;
    if ( $ua > 0 && $ub > 0 ) {
        $corr = $a->covariance($b) / $ua / $ub;
        $corr =  1 if $corr > 1;
        $corr = -1 if $corr < -1;
    }
    return ratio_interval( $a->nominal(), $ua, $b->nominal(), $ub, $corr, $k // 1 );
}

1;

=head1 NAME

Math::RiceMath::Uncertain::Ratio - the ratio interval of a quotient

=head1 SYNOPSIS

    use Math::RiceMath::Uncertain qw(ratio_interval);
    my $i = ratio_interval( 10, 0.5, 4, 0.8, 0, 1.96 );

=head1 DESCRIPTION

Pure-Perl port of the Rust module C<ratio>. See L<Math::RiceMath::Uncertain/FUNCTIONS>.

=head1 AUTHOR

Kevin J. Rice E<lt>info@ricemath.comE<gt>

=head1 LICENSE

Copyright (c) 2026 Kevin J. Rice. MIT OR Apache-2.0

=cut
