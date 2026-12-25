package Math::RiceMath::Uncertain::Combine;
## no critic (Subroutines::ProhibitManyArgs) -- agrees_within keeps the argument list of the Rust function.
use strict;
use warnings;
use Exporter 'import';
use POSIX ();
use Math::RiceMath::Uncertain::Error;
use Math::RiceMath::Uncertain::Uncertain ();
our @EXPORT_OK = qw(weighted_mean weighted_mean_scaled weighted_mean_correlated
    weights_of_mean agrees_within weighted_mean_of);

sub _fail   { my ($kind) = @_; return "Math::RiceMath::Uncertain::Error::$kind"->throw() }
sub _finite { my ($v)    = @_; return POSIX::isfinite($v) ? 1 : 0 }

sub _check_u {
    my ( $values, $u ) = @_;
    _fail('CombineEmpty')              if !@{$values} || !@{$u};
    _fail('DimensionMismatch')         if @{$values} != @{$u};
    _fail('CombineNonFinite')          if grep { !_finite($_) } @{$values};
    _fail('CombineInvalidUncertainty') if grep { !_finite($_) || $_ <= 0 } @{$u};
    return;
}

sub _ratio { my ( $chi2, $dof ) = @_; return $dof == 0 ? 1 : sqrt( $chi2 / $dof ) }

sub _plain {
    my ( $values, $u, $scaled ) = @_;
    _check_u( $values, $u );
    my ( $sw, $swx ) = ( 0, 0 );
    for my $i ( 0 .. $#{$values} ) {
        my $w = 1 / ( $u->[$i] * $u->[$i] );
        $sw  += $w;
        $swx += $w * $values->[$i];
    }
    my $mean = $swx / $sw;
    my $chi2 = 0;
    for my $i ( 0 .. $#{$values} ) {
        my $r = ( $values->[$i] - $mean ) / $u->[$i];
        $chi2 += $r * $r;
    }
    my $dof      = @{$values} - 1;
    my $internal = 1 / sqrt($sw);
    my $birge    = _ratio( $chi2, $dof );
    my $factor   = $scaled && $birge < 1 ? 1 : $birge;
    return {
        mean        => $mean,
        u_internal  => $internal,
        chi2        => $chi2,
        dof         => $dof,
        birge_ratio => $birge,
        u_external  => $internal * $factor,
    };
}

sub weighted_mean        { my ( $v, $u ) = @_; return _plain( $v, $u, 0 ) }
sub weighted_mean_scaled { my ( $v, $u ) = @_; return _plain( $v, $u, 1 ) }

sub _cholesky {
    my ( $a, $n ) = @_;
    my @l = map { [ @{$_} ] } @{$a};
    for my $i ( 0 .. $n - 1 ) {
        for my $j ( 0 .. $i ) {
            my $s = $l[$i][$j];
            $s -= $l[$i][$_] * $l[$j][$_] for 0 .. $j - 1;
            if ( $i == $j ) {
                return if !( $s > 0 && _finite($s) );
                $l[$i][$i] = sqrt($s);
            }
            else { $l[$i][$j] = $s / $l[$j][$j] }
        }
    }
    return \@l;
}

sub _chol_solve {
    my ( $l, $n, $v ) = @_;
    my @v = @{$v};
    for my $i ( 0 .. $n - 1 ) {
        my $s = $v[$i];
        $s -= $l->[$i][$_] * $v[$_] for 0 .. $i - 1;
        $v[$i] = $s / $l->[$i][$i];
    }
    for my $i ( reverse 0 .. $n - 1 ) {
        my $s = $v[$i];
        $s -= $l->[$_][$i] * $v[$_] for $i + 1 .. $n - 1;
        $v[$i] = $s / $l->[$i][$i];
    }
    return \@v;
}

# Returns the result and the vector y = V^-1 1.
sub _correlated {
    my ( $values, $cov ) = @_;
    my $n = @{$values};
    _fail('CombineEmpty')      if $n == 0;
    _fail('DimensionMismatch') if @{$cov} != $n || grep { @{$_} != $n } @{$cov};
    _fail('CombineNonFinite')
        if grep { !_finite($_) } @{$values}, map { @{$_} } @{$cov};
    my $l = _cholesky( $cov, $n ) or _fail('CombineNotPositiveDefinite');
    my $y = _chol_solve( $l, $n, [ (1) x $n ] );
    my $z = _chol_solve( $l, $n, $values );
    my ( $sy, $sz ) = ( 0, 0 );
    $sy += $_ for @{$y};
    $sz += $_ for @{$z};
    my $mean = $sz / $sy;
    my @r    = map { $_ - $mean } @{$values};
    my $chi2 = 0;

    for my $i ( 0 .. $n - 1 ) {
        my $s = $r[$i];
        $s -= $l->[$i][$_] * $r[$_] for 0 .. $i - 1;
        $r[$i] = $s / $l->[$i][$i];
        $chi2 += $r[$i] * $r[$i];
    }
    my $dof   = $n - 1;
    my $u     = 1 / sqrt($sy);
    my $birge = _ratio( $chi2, $dof );
    return (
        {   mean        => $mean,
            u_internal  => $u,
            chi2        => $chi2,
            dof         => $dof,
            birge_ratio => $birge,
            u_external  => $u * $birge,
        },
        $y, $sy
    );
}

sub weighted_mean_correlated {
    my ( $values, $cov ) = @_;
    my ($result) = _correlated( $values, $cov );
    return $result;
}

sub weights_of_mean {
    my ($u) = @_;
    _fail('CombineEmpty') if !@{$u};
    _fail('CombineInvalidUncertainty') if grep { !_finite($_) || $_ <= 0 } @{$u};
    my @w  = map { 1 / ( $_ * $_ ) } @{$u};
    my $sw = 0;
    $sw += $_ for @w;
    return [ map { $_ / $sw } @w ];
}

sub agrees_within {
    my ( $a, $ua, $b, $ub, $correlation, $k ) = @_;
    $correlation //= 0;
    $k           //= 1;
    _fail('CombineNonFinite') if !( _finite($a) && _finite($b) );
    _fail('CombineInvalidUncertainty')
        if grep { !( _finite($_) && $_ > 0 ) } $ua, $ub;
    _fail('CombineInvalidUncertainty')
        if !( _finite($correlation) && $correlation >= -1 && $correlation <= 1 )
        || !( _finite($k) && $k >= 0 );
    my $var = $ua * $ua + $ub * $ub - 2 * $correlation * $ua * $ub;
    $var = 0 if $var < 0;
    return abs( $a - $b ) <= $k * sqrt($var) ? 1 : 0;
}

# Returns ( $uncertain, $result ) for a list of Uncertain objects.
sub weighted_mean_of {
    my ($values) = @_;
    _fail('CombineEmpty') if !@{$values};
    my $cov = Math::RiceMath::Uncertain::Uncertain::covariance_matrix($values);
    my @x   = map { $_->nominal() } @{$values};
    my ( $result, $y, $sy ) = _correlated( \@x, $cov );
    my $mean;
    for my $i ( 0 .. $#{$values} ) {
        my $term = _scale( $values->[$i], $y->[$i] / $sy );
        $mean = defined $mean ? _add( $mean, $term ) : $term;
    }
    return ( $mean, $result );
}

# A value times a plain number, and the sum of two values, with first-order derivatives.
sub _scale {
    my ( $v, $c ) = @_;
    return bless {
        nominal     => $v->{nominal} * $c,
        derivatives => [ map { [ $_->[0], $_->[1] * $c ] } @{ $v->{derivatives} } ],
        std_devs    => [ @{ $v->{std_devs} } ],
        },
        ref $v;
}

sub _add {
    my ( $p, $q ) = @_;
    my ( @d, @s, %at );
    for my $v ( $p, $q ) {
        for my $i ( 0 .. $#{ $v->{derivatives} } ) {
            my $id = $v->{derivatives}[$i][0]{value};
            if ( exists $at{$id} ) { $d[ $at{$id} ][1] += $v->{derivatives}[$i][1]; next }
            $at{$id} = scalar @d;
            push @d, [ $v->{derivatives}[$i][0], $v->{derivatives}[$i][1] ];
            push @s, $v->{std_devs}[$i];
        }
    }
    return bless { nominal => $p->{nominal} + $q->{nominal}, derivatives => \@d, std_devs => \@s },
        ref $p;
}
1;

=head1 NAME

Math::RiceMath::Uncertain::Combine - weighted means and agreement checks

=head1 SYNOPSIS

    use Math::RiceMath::Uncertain qw(weighted_mean);
    my $r = weighted_mean( [ 10, 12 ], [ 1, 2 ] );

=head1 DESCRIPTION

Pure-Perl port of the weighted mean functions of the Rust module C<combine>. See
L<Math::RiceMath::Uncertain/FUNCTIONS>.

=head1 AUTHOR

Kevin J. Rice E<lt>info@ricemath.comE<gt>

=head1 LICENSE

Copyright (c) 2026 Kevin J. Rice. MIT OR Apache-2.0

=cut
