package Math::RiceMath::Uncertain::Fit;
## no critic (Subroutines::ProhibitManyArgs) -- the functions keep the argument lists and the algorithm of the Rust module fit.
## no critic (Subroutines::ProhibitExcessComplexity) -- the functions keep the argument lists and the algorithm of the Rust module fit.
## no critic (Variables::ProhibitReusedNames) -- the functions keep the argument lists and the algorithm of the Rust module fit.
## no critic (BuiltinFunctions::ProhibitComplexMappings) -- the functions keep the argument lists and the algorithm of the Rust module fit.
use strict;
use warnings;
use Exporter 'import';
use POSIX ();
use Math::RiceMath::Uncertain::Error;
use Math::RiceMath::Uncertain::Uncertain ();
our @EXPORT_OK = qw(fit_line_weighted fit_line_york fit_polynomial fit_linear_model fit_gls
    line_predict fit_parameters);

my $MAX_ITER = 1000;
my $TOL      = 1e-14;

sub _fail   { my ($kind) = @_; return "Math::RiceMath::Uncertain::Error::$kind"->throw() }
sub _finite { my ($v)    = @_; return POSIX::isfinite($v) ? 1 : 0 }

sub _all_finite {
    my @v = @_;
    _fail('FitNonFinite') if grep { !_finite($_) } @v;
    return;
}

sub _positive {
    my @v = @_;
    _fail('FitInvalidUncertainty') if grep { !( _finite($_) && $_ > 0 ) } @v;
    return;
}

sub _finish {
    my ( $chi2, $n, $p, $scale, $cov, $params ) = @_;
    my $dof    = $n - $p;
    my $factor = 1;
    if ($scale) {
        _fail('FitNoDegreesOfFreedom') if $dof == 0;
        $factor = $chi2 / $dof;
        for my $row ( @{$cov} ) { $_ *= $factor for @{$row} }
    }
    return { params => $params, cov => $cov, chi2 => $chi2, dof => $dof, scale => $factor };
}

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

# Solves the normal equations A c = b; returns ( params, cov = A^-1 ).
sub _solve_normal {
    my ( $a, $p, $b ) = @_;
    my $l      = _cholesky( $a, $p ) or _fail('FitSingular');
    my $params = _chol_solve( $l, $p, $b );
    my @cov;
    for my $j ( 0 .. $p - 1 ) {
        push @cov, _chol_solve( $l, $p, [ map { $_ == $j ? 1 : 0 } 0 .. $p - 1 ] );
    }
    _fail('FitSingular') if grep { !_finite($_) } @{$params}, map { @{$_} } @cov;
    return ( $params, \@cov );
}

sub _wline_core {
    my ( $x, $y, $sy, $s ) = @_;
    my ( $sw, $sx, $sy_ ) = ( 0, 0, 0 );
    for my $i ( 0 .. $#{$x} ) {
        my $w = 1 / ( $sy->[$i] * $sy->[$i] + $s );
        $sw  += $w;
        $sx  += $w * $x->[$i];
        $sy_ += $w * $y->[$i];
    }
    my ( $xbar, $ybar ) = ( $sx / $sw, $sy_ / $sw );
    my ( $stt, $sty ) = ( 0, 0 );
    for my $i ( 0 .. $#{$x} ) {
        my $w = 1 / ( $sy->[$i] * $sy->[$i] + $s );
        my $t = $x->[$i] - $xbar;
        $stt += $w * $t * $t;
        $sty += $w * $t * ( $y->[$i] - $ybar );
    }
    _fail('FitSingular') if !( $stt > 0 && _finite($stt) && _finite($sw) );
    my $b = $sty / $stt;
    return ( $ybar - $b * $xbar, $b, $stt, $xbar, $sw );
}

sub fit_line_weighted {
    my ( $x, $y, $sy, $scale ) = @_;
    my $n = @{$x};
    _fail('DimensionMismatch') if @{$y} != $n || @{$sy} != $n;
    _fail('FitTooFewPoints')   if $n < 2;
    _all_finite( @{$x}, @{$y} );
    _positive( @{$sy} );
    my ( $a, $b, $stt, $xbar, $sw ) = _wline_core( $x, $y, $sy, 0 );
    my $chi2 = 0;

    for my $i ( 0 .. $n - 1 ) {
        my $r = ( $y->[$i] - $a - $b * $x->[$i] ) / $sy->[$i];
        $chi2 += $r * $r;
    }
    my @cov = ( [ 1 / $sw + $xbar * $xbar / $stt, -$xbar / $stt ], [ -$xbar / $stt, 1 / $stt ] );
    return _finish( $chi2, $n, 2, $scale, \@cov, [ $a, $b ] );
}

sub fit_line_york {
    my ( $x, $y, $sx, $sy, $rho, $scale ) = @_;
    my $n = @{$x};
    _fail('DimensionMismatch')
        if @{$y} != $n || @{$sx} != $n || @{$sy} != $n || ( defined $rho && @{$rho} != $n );
    _fail('FitTooFewPoints') if $n < 2;
    _all_finite( @{$x}, @{$y}, @{$sx}, @{$sy} );
    _positive( @{$sy} );
    _fail('FitInvalidUncertainty') if grep { POSIX::isnan($_) || $_ < 0 } @{$sx};
    my @r = map { defined $rho ? $rho->[$_] : 0 } 0 .. $n - 1;
    _fail('FitInvalidUncertainty') if grep { !( _finite($_) && $_ > -1 && $_ < 1 ) } @r;
    my ( $chi2, $params, $cov ) = york_core( $x, $y, $sx, $sy, \@r, 0 );
    return _finish( $chi2, $n, 2, $scale, $cov, $params );
}

# The York steps with the variance $s added to every sy^2; returns ( chi2, params, cov ).
# The caller checks the inputs; $r holds one correlation per point.
sub york_core {
    my ( $x, $y, $sx, $sy, $r, $s ) = @_;
    my $n = @{$x};
    my @r = @{$r};
    my ( undef, $slope ) = _wline_core( $x, $y, $sy, $s );
    my $v_of = sub {
        my ( $i, $slope ) = @_;
        return $sy->[$i]**2 + $s + $slope * $slope * $sx->[$i]**2
            - 2 * $slope * $r[$i] * $sx->[$i] * $sy->[$i];
    };
    my $means = sub {
        my ($slope) = @_;
        my ( $sw, $swx, $swy ) = ( 0, 0, 0 );
        for my $i ( 0 .. $n - 1 ) {
            my $w = 1 / $v_of->( $i, $slope );
            $sw  += $w;
            $swx += $w * $x->[$i];
            $swy += $w * $y->[$i];
        }
        return ( $swx / $sw, $swy / $sw );
    };
    my $converged = 0;
    for ( 1 .. $MAX_ITER ) {
        my ( $xbar, $ybar ) = $means->($slope);
        my ( $num,  $den )  = ( 0, 0 );
        for my $i ( 0 .. $n - 1 ) {
            my $w = 1 / $v_of->( $i, $slope );
            my ( $u, $v ) = ( $x->[$i] - $xbar, $y->[$i] - $ybar );
            my $res  = $v - $slope * $u;
            my $c    = $slope * $sx->[$i]**2 - $r[$i] * $sx->[$i] * $sy->[$i];
            my $beta = $u + $w * $res * $c;
            $num += $w * $beta * $v;
            $den += $w * $beta * $u;
        }
        my $next = $num / $den;
        _fail('FitSingular') if !_finite($next);
        my $done = abs( $next - $slope ) <= $TOL * ( abs($next) + abs($slope) );
        $slope = $next;
        if ($done) { $converged = 1; last }
    }
    _fail('FitNoConvergence') if !$converged;
    my ( $xbar, $ybar ) = $means->($slope);
    my $a = $ybar - $slope * $xbar;
    my ( $haa, $hab, $hbb, $chi2 ) = ( 0, 0, 0, 0 );
    for my $i ( 0 .. $n - 1 ) {
        my $w   = 1 / $v_of->( $i, $slope );
        my $res = $y->[$i] - $a - $slope * $x->[$i];
        my $dv  = 2 * $slope * $sx->[$i]**2 - 2 * $r[$i] * $sx->[$i] * $sy->[$i];
        my $ddv = 2 * $sx->[$i]**2;
        $chi2 += $res * $res * $w;
        $haa  += 2 * $w;
        $hab  += 2 * ( $w * $x->[$i] + $dv * $w * $w * $res );
        $hbb
            += 2 * $w * $x->[$i]**2
            + 4 * $dv * $w * $w * $x->[$i] * $res
            + $w * $w * $res * $res * ( 2 * $dv * $dv * $w - $ddv );
    }
    my $det = $haa * $hbb - $hab * $hab;
    _fail('FitSingular') if !( $det > 0 && $haa > 0 && _finite($det) );
    my @cov = ( [ 2 * $hbb / $det, -2 * $hab / $det ], [ -2 * $hab / $det, 2 * $haa / $det ] );
    return ( $chi2, [ $a, $slope ], \@cov );
}

sub _weighted_basis {
    my ( $rows, $p, $y, $sy ) = @_;
    my @a = map { [ (0) x $p ] } 1 .. $p;
    my @b = (0) x $p;
    for my $i ( 0 .. $#{$rows} ) {
        my $w = 1 / ( $sy->[$i] * $sy->[$i] );
        for my $j ( 0 .. $p - 1 ) {
            $b[$j] += $w * $rows->[$i][$j] * $y->[$i];
            $a[$j][$_] += $w * $rows->[$i][$j] * $rows->[$i][$_] for 0 .. $p - 1;
        }
    }
    return ( \@a, \@b );
}

sub _model_chi2 {
    my ( $rows, $params, $y, $sy ) = @_;
    my $chi2 = 0;
    for my $i ( 0 .. $#{$rows} ) {
        my $fit = 0;
        $fit += $rows->[$i][$_] * $params->[$_] for 0 .. $#{$params};
        my $r = ( $y->[$i] - $fit ) / $sy->[$i];
        $chi2 += $r * $r;
    }
    return $chi2;
}

sub fit_polynomial {
    my ( $x, $y, $sy, $degree, $scale ) = @_;
    my $n = @{$x};
    _fail('DimensionMismatch') if @{$y} != $n || @{$sy} != $n || $degree < 0;
    my $p = $degree + 1;
    _fail('FitTooFewPoints') if $n < $p;
    _all_finite( @{$x}, @{$y} );
    _positive( @{$sy} );
    my @rows = map {
        my $xi = $_;
        [ map { $xi**$_ } 0 .. $degree ]
    } @{$x};
    my ( $mat,    $rhs ) = _weighted_basis( \@rows, $p, $y, $sy );
    my ( $params, $cov ) = _solve_normal( $mat, $p, $rhs );
    return _finish( _model_chi2( \@rows, $params, $y, $sy ), $n, $p, $scale, $cov, $params );
}

sub fit_linear_model {
    my ( $design, $y, $sy, $scale ) = @_;
    my $n = @{$y};
    my $p = $n ? @{ $design->[0] } : 0;
    _fail('DimensionMismatch')
        if $p == 0 || @{$sy} != $n || @{$design} != $n || grep { @{$_} != $p } @{$design};
    _fail('FitTooFewPoints') if $n < $p;
    _all_finite( ( map { @{$_} } @{$design} ), @{$y} );
    _positive( @{$sy} );
    my ( $mat,    $rhs ) = _weighted_basis( $design, $p, $y, $sy );
    my ( $params, $cov ) = _solve_normal( $mat, $p, $rhs );
    return _finish( _model_chi2( $design, $params, $y, $sy ), $n, $p, $scale, $cov, $params );
}

sub fit_gls {
    my ( $design, $y, $cov_y, $scale ) = @_;
    my $n = @{$y};
    my $p = $n ? @{ $design->[0] } : 0;
    _fail('DimensionMismatch')
        if $p == 0
        || @{$cov_y} != $n
        || @{$design} != $n
        || grep { @{$_} != $p } @{$design};
    _fail('DimensionMismatch') if grep { @{$_} != $n } @{$cov_y};
    _fail('FitTooFewPoints')   if $n < $p;
    _all_finite( ( map { @{$_} } @{$design} ), @{$y}, map { @{$_} } @{$cov_y} );
    my $l = _cholesky( $cov_y, $n ) or _fail('FitNotPositiveDefinite');

    # Whiten: solve L zy = y and L Z = design (forward substitution only).
    my ( @zy, @z );
    for my $i ( 0 .. $n - 1 ) {
        my $s = $y->[$i];
        $s -= $l->[$i][$_] * $zy[$_] for 0 .. $i - 1;
        $zy[$i] = $s / $l->[$i][$i];
        for my $j ( 0 .. $p - 1 ) {
            my $t = $design->[$i][$j];
            $t -= $l->[$i][$_] * $z[$_][$j] for 0 .. $i - 1;
            $z[$i][$j] = $t / $l->[$i][$i];
        }
    }
    my @a = map { [ (0) x $p ] } 1 .. $p;
    my @b = (0) x $p;
    for my $i ( 0 .. $n - 1 ) {
        for my $j ( 0 .. $p - 1 ) {
            $b[$j] += $z[$i][$j] * $zy[$i];
            $a[$j][$_] += $z[$i][$j] * $z[$i][$_] for 0 .. $p - 1;
        }
    }
    my ( $params, $cov ) = _solve_normal( \@a, $p, \@b );
    my $chi2 = 0;
    for my $i ( 0 .. $n - 1 ) {
        my $fit = 0;
        $fit  += $z[$i][$_] * $params->[$_] for 0 .. $p - 1;
        $chi2 += ( $zy[$i] - $fit )**2;
    }
    return _finish( $chi2, $n, $p, $scale, $cov, $params );
}

# Returns ( value, std_dev ) of a fitted line at $x.
sub line_predict {
    my ( $params, $cov, $x ) = @_;
    _fail('DimensionMismatch') if @{$params} != 2 || @{$cov} != 2 || grep { @{$_} != 2 } @{$cov};
    my $var = $cov->[0][0] + $x * ( $cov->[0][1] + $cov->[1][0] ) + $x * $x * $cov->[1][1];
    $var = 0 if $var < 0;
    return ( $params->[0] + $params->[1] * $x, sqrt($var) );
}

# Correlated Uncertain objects for the parameters of a fit.
sub fit_parameters {
    my ( $params, $cov ) = @_;
    return Math::RiceMath::Uncertain::Uncertain::correlated_values( $params, $cov );
}
1;

=head1 NAME

Math::RiceMath::Uncertain::Fit - fits of data with uncertainties

=head1 SYNOPSIS

    use Math::RiceMath::Uncertain qw(fit_line_weighted);
    my $fit = fit_line_weighted( [ 0, 1, 2 ], [ 1, 3, 5 ], [ 1, 1, 1 ] );

=head1 DESCRIPTION

Pure-Perl port of the fit functions of the Rust module C<fit>. See
L<Math::RiceMath::Uncertain/FUNCTIONS>.

=head1 AUTHOR

Kevin J. Rice E<lt>info@ricemath.comE<gt>

=head1 LICENSE

Copyright (c) 2026 Kevin J. Rice. MIT OR Apache-2.0

=cut
