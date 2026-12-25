package Math::RiceMath::Uncertain::Line;
## no critic (Subroutines::ProhibitManyArgs) -- the functions keep the argument lists and the algorithm of the Rust modules line_scatter and line_bayes.
## no critic (Subroutines::ProhibitExcessComplexity) -- the functions keep the argument lists and the algorithm of the Rust modules line_scatter and line_bayes.
## no critic (Variables::ProhibitReusedNames) -- the functions keep the argument lists and the algorithm of the Rust modules line_scatter and line_bayes.
## no critic (BuiltinFunctions::ProhibitComplexMappings) -- the functions keep the argument lists and the algorithm of the Rust modules line_scatter and line_bayes.
## no critic (Subroutines::ProtectPrivateSubs) -- the sampler uses the random number generator of the Monte Carlo module so that one seed gives the same draws.
use strict;
use warnings;
use Exporter 'import';
use POSIX ();
use Math::RiceMath::Uncertain::Error;
use Math::RiceMath::Uncertain::Fit ();
use Math::RiceMath::Uncertain::Mc  ();
our @EXPORT_OK = qw(fit_line_bces line_chi2 line_ln_likelihood fit_line_scatter
    line_scatter_at_chi2 fit_line_scatter_ml fit_line_bayes);

my $PI  = 4 * atan2( 1, 1 );
my $EPS = 2.220446049250313e-16;

sub _fail   { my ($kind) = @_; return "Math::RiceMath::Uncertain::Error::$kind"->throw() }
sub _finite { my ($v)    = @_; return POSIX::isfinite($v) ? 1 : 0 }
sub _sum    { my @v      = @_; my $t = 0; $t += $_ for @v; return $t }

# The checks of the Rust function check(): $zero_ok is true when sy may be 0.
sub _check {
    my ( $x, $y, $sx, $sy, $rho, $min_points, $zero_ok ) = @_;
    my $n = @{$x};
    _fail('DimensionMismatch')
        if @{$y} != $n || @{$sx} != $n || @{$sy} != $n || ( defined $rho && @{$rho} != $n );
    _fail('FitTooFewPoints') if $n < 2;
    _fail('FitNonFinite') if grep { !_finite($_) } @{$x}, @{$y}, @{$sx}, @{$sy};
    if ($zero_ok) {
        _fail('FitTooFewPoints') if $n < $min_points;
        _fail('FitInvalidUncertainty') if grep { $_ < 0 } @{$sx}, @{$sy};
    }
    else {
        _fail('FitInvalidUncertainty') if grep { !( $_ > 0 ) } @{$sy};
        _fail('FitInvalidUncertainty') if grep { $_ < 0 } @{$sx};
    }
    _fail('FitInvalidUncertainty') if defined $rho && grep { !( $_ > -1 && $_ < 1 ) } @{$rho};
    _fail('FitTooFewPoints')       if $n < $min_points;
    return $n;
}

sub _c_of {
    my ( $rho, $sx, $sy, $i ) = @_;
    return defined $rho ? $rho->[$i] * $sx->[$i] * $sy->[$i] : 0;
}

sub _slope_bisector {
    my ( $b1, $b2 ) = @_;
    my $root = sqrt( ( 1 + $b1 * $b1 ) * ( 1 + $b2 * $b2 ) );
    return $b1 * $b2 < 1
        ? ( $b1 + $b2 ) / ( 1 - $b1 * $b2 + $root )
        : ( $b1 * $b2 - 1 + $root ) / ( $b1 + $b2 );
}

sub _slope_orthogonal {
    my ( $b1, $b2 ) = @_;
    my $d    = $b2 - 1 / $b1;
    my $g    = $b1 > 0 ? 1 : -1;
    my $root = sqrt( 4 + $d * $d );
    return $d * $g < 0 ? 2 * $g / ( $root - $g * $d ) : ( $d + $g * $root ) / 2;
}

my %LINE = ( y_on_x => 0, x_on_y => 1, bisector => 2, orthogonal => 3 );

sub _bces_slope {
    my ( $line, $b1, $b2 ) = @_;
    return ( $b1, 1, 0 ) if $line == 0;
    return ( $b2, 0, 1 ) if $line == 1;
    if ( $line == 2 ) {
        my $b3 = _slope_bisector( $b1, $b2 );
        my $q  = ( $b1 + $b2 ) * sqrt( ( 1 + $b1 * $b1 ) * ( 1 + $b2 * $b2 ) );
        return ( $b3, ( 1 + $b2 * $b2 ) * $b3 / $q, ( 1 + $b1 * $b1 ) * $b3 / $q );
    }
    my $b4 = _slope_orthogonal( $b1, $b2 );
    my $d  = $b2 - 1 / $b1;
    my $r  = sqrt( 4 + $d * $d );
    return ( $b4, abs($b4) / ( $b1 * $b1 * $r ), abs($b4) / $r );
}

# $line: 0 or 'y_on_x', 1 or 'x_on_y', 2 or 'bisector', 3 or 'orthogonal'; default 0.
sub fit_line_bces {
    my ( $x, $y, $sx, $sy, $rho, $line ) = @_;
    $line = 0            if !defined $line;
    $line = $LINE{$line} if exists $LINE{$line};
    my $n = _check( $x, $y, $sx, $sy, $rho, 3, 1 );
    _fail('FitInvalidUncertainty') if $line !~ /\A[0-3]\z/x;
    my $nf = $n;
    my ( $m1, $m2 ) = ( _sum( @{$x} ) / $nf, _sum( @{$y} ) / $nf );
    my ( $s11, $s22, $s12 ) = ( 0, 0, 0 );

    for my $i ( 0 .. $n - 1 ) {
        my ( $u, $v ) = ( $x->[$i] - $m1, $y->[$i] - $m2 );
        $s11 += $u * $u - $sx->[$i]**2;
        $s22 += $v * $v - $sy->[$i]**2;
        $s12 += $u * $v - _c_of( $rho, $sx, $sy, $i );
    }
    my $need1 = $line != 1;
    my $need2 = $line != 0;
    _fail('FitSingular')
        if ( $need1 && ( POSIX::isnan($s11) || $s11 <= 0 ) )
        || ( $need2 && ( POSIX::isnan($s22) || $s22 <= 0 ) )
        || ( $need2 && $s12 == 0 );
    my ( $b1, $b2 ) = ( $need1 ? $s12 / $s11 : 0, $need2 ? $s22 / $s12 : 0 );
    _fail('FitSingular') if !( _finite($b1) && _finite($b2) ) || ( $line == 3 && $b1 == 0 );
    my ( $a1, $a2 ) = ( $m2 - $b1 * $m1, $m2 - $b2 * $m1 );
    my ( $b, $w1, $w2 ) = _bces_slope( $line, $b1, $b2 );
    my $a = $m2 - $b * $m1;
    my ( $d1, $d2 ) = ( $s11 / $nf, $s12 / $nf );
    my $xi = sub {
        my ($i) = @_;
        my ( $u, $v ) = ( $x->[$i] - $m1, $y->[$i] - $m2 );
        my $c = _c_of( $rho, $sx, $sy, $i );
        my $t1
            = $w1 == 0
            ? 0
            : ( $u * ( $y->[$i] - $b1 * $x->[$i] - $a1 ) + $b1 * $sx->[$i]**2 - $c ) / $d1;
        my $t2
            = $w2 == 0
            ? 0
            : ( $v * ( $y->[$i] - $b2 * $x->[$i] - $a2 ) + $b2 * $c - $sy->[$i]**2 ) / $d2;
        return $w1 * $t1 + $w2 * $t2;
    };
    my $zeta = sub { my ( $i, $k ) = @_; return $y->[$i] - $b * $x->[$i] - $m1 * $k };
    my ( $mx, $mz ) = ( 0, 0 );
    for my $i ( 0 .. $n - 1 ) {
        my $k = $xi->($i);
        $mx += $k;
        $mz += $zeta->( $i, $k );
    }
    ( $mx, $mz ) = ( $mx / $nf, $mz / $nf );
    my ( $vxx, $vzz, $vxz ) = ( 0, 0, 0 );
    for my $i ( 0 .. $n - 1 ) {
        my $k = $xi->($i);
        my ( $p, $q ) = ( $k - $mx, $zeta->( $i, $k ) - $mz );
        $vxx += $p * $p;
        $vzz += $q * $q;
        $vxz += $p * $q;
    }
    my $f = 1 / ( $nf * $nf );
    my ( $rss, $known ) = ( 0, 0 );
    for my $i ( 0 .. $n - 1 ) {
        my $r = $y->[$i] - $a - $b * $x->[$i];
        $rss   += $r * $r;
        $known += $sy->[$i]**2 + $b * $b * $sx->[$i]**2 - 2 * $b * _c_of( $rho, $sx, $sy, $i );
    }
    return {
        params             => [ $a,                       $b ],
        cov                => [ [ $vzz * $f, $vxz * $f ], [ $vxz * $f, $vxx * $f ] ],
        mean_x             => $m1,
        mean_y             => $m2,
        intrinsic_variance => $rss / $nf - $known / $nf,
    };
}

sub _check_line {
    my ( $params, $sd ) = @_;
    _fail('DimensionMismatch')     if @{$params} != 2;
    _fail('FitNonFinite')          if grep { !_finite($_) } @{$params};
    _fail('FitInvalidUncertainty') if !( _finite($sd) && $sd >= 0 );
    return;
}

sub _v_i {
    my ( $p, $sx, $sy, $rho, $i ) = @_;
    return $sy->[$i]**2 + $p->[1] * $p->[1] * $sx->[$i]**2
        - 2 * $p->[1] * _c_of( $rho, $sx, $sy, $i ) + $p->[2];
}

sub line_chi2 {
    my ( $x, $y, $sx, $sy, $rho, $params, $sd ) = @_;
    my $n = _check( $x, $y, $sx, $sy, $rho, 2, 0 );
    _check_line( $params, $sd );
    my $p    = [ $params->[0], $params->[1], $sd * $sd ];
    my $chi2 = 0;
    for my $i ( 0 .. $n - 1 ) {
        my $r = $y->[$i] - $p->[0] - $p->[1] * $x->[$i];
        $chi2 += $r * $r / _v_i( $p, $sx, $sy, $rho, $i );
    }
    return $chi2;
}

sub _ln_like {
    my ( $x, $y, $sx, $sy, $rho, $p, $xc ) = @_;
    my $sum = 0;
    for my $i ( 0 .. $#{$x} ) {
        my $v = _v_i( $p, $sx, $sy, $rho, $i );
        my $r = $y->[$i] - $p->[0] - $p->[1] * ( $x->[$i] - $xc );
        $sum += log( 2 * $PI * $v ) + $r * $r / $v;
    }
    return -0.5 * $sum;
}

sub line_ln_likelihood {
    my ( $x, $y, $sx, $sy, $rho, $params, $sd ) = @_;
    _check( $x, $y, $sx, $sy, $rho, 2, 0 );
    _check_line( $params, $sd );
    return _ln_like( $x, $y, $sx, $sy, $rho, [ $params->[0], $params->[1], $sd * $sd ], 0 );
}

sub fit_line_scatter {
    my ( $x, $y, $sx, $sy, $rho ) = @_;
    my $n = _check( $x, $y, $sx, $sy, $rho, 3, 0 );
    return line_scatter_at_chi2( $x, $y, $sx, $sy, $rho, $n - 2 );
}

sub _york {
    my ( $x, $y, $sx, $sy, $rho, $s ) = @_;
    my @r = map { defined $rho ? $rho->[$_] : 0 } 0 .. $#{$x};
    return Math::RiceMath::Uncertain::Fit::york_core( $x, $y, $sx, $sy, \@r, $s );
}

sub line_scatter_at_chi2 {
    my ( $x, $y, $sx, $sy, $rho, $target ) = @_;
    my $n = _check( $x, $y, $sx, $sy, $rho, 3, 0 );
    _fail('FitInvalidUncertainty') if !( _finite($target) && $target > 0 );
    my $dof = $n - 2;
    my ( $chi0, $params, $cov ) = _york( $x, $y, $sx, $sy, $rho, 0 );
    return { params => $params, cov => $cov, intrinsic_sd => 0, chi2 => $chi0, dof => $dof }
        if $chi0 <= $target;
    my ( $xm, $ym ) = ( _sum( @{$x} ) / $n, _sum( @{$y} ) / $n );
    my ( $sxx, $sxy ) = ( 0, 0 );

    for my $i ( 0 .. $n - 1 ) {
        $sxx += ( $x->[$i] - $xm )**2;
        $sxy += ( $x->[$i] - $xm ) * ( $y->[$i] - $ym );
    }
    _fail('FitSingular') if POSIX::isnan($sxx) || $sxx <= 0;
    my $bo  = $sxy / $sxx;
    my $rss = 0;
    for my $i ( 0 .. $n - 1 ) {
        my $r = $y->[$i] - $ym - $bo * ( $x->[$i] - $xm );
        $rss += $r * $r;
    }
    my ( $lo, $hi ) = ( 0, $rss / $target );
    for ( 1 .. 200 ) {
        last if $hi - $lo <= 1e-15 * $hi;
        my $mid = ( $lo + $hi ) / 2;
        my ($m) = _york( $x, $y, $sx, $sy, $rho, $mid );
        if   ( $m <= $target ) { $hi = $mid }
        else                   { $lo = $mid }
    }
    my $chi2;
    ( $chi2, $params, $cov ) = _york( $x, $y, $sx, $sy, $rho, $hi );
    return {
        params       => $params,
        cov          => $cov,
        intrinsic_sd => sqrt($hi),
        chi2         => $chi2,
        dof          => $dof
    };
}

# Inverse of the leading k x k block by Gauss-Jordan elimination with pivoting.
sub _invert {
    my ( $m, $k ) = @_;
    my @mat = map { [ @{$_} ] } @{$m};
    my @inv = map {
        my $i = $_;
        [ map { $_ == $i ? 1 : 0 } 0 .. 2 ]
    } 0 .. 2;
    for my $c ( 0 .. $k - 1 ) {
        my $p = $c;
        for my $r ( $c + 1 .. $k - 1 ) { $p = $r if abs( $mat[$r][$c] ) > abs( $mat[$p][$c] ) }
        return if !( abs( $mat[$p][$c] ) > 0 && _finite( $mat[$p][$c] ) );
        @mat[ $c, $p ] = @mat[ $p, $c ];
        @inv[ $c, $p ] = @inv[ $p, $c ];
        my $d = $mat[$c][$c];
        for my $j ( 0 .. $k - 1 ) {
            $mat[$c][$j] /= $d;
            $inv[$c][$j] /= $d;
        }
        for my $r ( 0 .. $k - 1 ) {
            next if $r == $c;
            my $f = $mat[$r][$c];
            for my $j ( 0 .. $k - 1 ) {
                $mat[$r][$j] -= $f * $mat[$c][$j];
                $inv[$r][$j] -= $f * $inv[$c][$j];
            }
        }
    }
    return \@inv;
}

sub _score_info {
    my ( $x, $y, $sx, $sy, $rho, $xm, $p ) = @_;
    my @g = ( 0, 0, 0 );
    my @m = map { [ 0, 0, 0 ] } 0 .. 2;
    for my $i ( 0 .. $#{$x} ) {
        my $c  = _c_of( $rho, $sx, $sy, $i );
        my $v  = _v_i( $p, $sx, $sy, $rho, $i );
        my $u  = $x->[$i] - $xm;
        my $r  = $y->[$i] - $p->[0] - $p->[1] * $u;
        my $dd = 2 * ( $p->[1] * $sx->[$i]**2 - $c );
        $g[0]    += $r / $v;
        $g[1]    += $u * $r / $v - $dd / ( 2 * $v ) + $r * $r * $dd / ( 2 * $v * $v );
        $g[2]    += 0.5 * ( $r * $r / ( $v * $v ) - 1 / $v );
        $m[0][0] += 1 / $v;
        $m[0][1] += $u / $v;
        $m[1][1] += $u * $u / $v + $dd * $dd / ( 2 * $v * $v );
        $m[1][2] += $dd / ( 2 * $v * $v );
        $m[2][2] += 0.5 / ( $v * $v );
    }
    $m[1][0] = $m[0][1];
    $m[2][1] = $m[1][2];
    return ( \@g, \@m );
}

sub _backtrack {
    my ( $ll, $p, $step, $cur ) = @_;
    my $t = 1;
    for ( 1 .. 60 ) {
        my @q = map { $p->[$_] + $t * $step->[$_] } 0 .. 2;
        $q[2] = 0 if $q[2] < 0;
        my $l     = $ll->( \@q );
        my $scale = abs($cur) > 1 ? abs($cur) : 1;
        return ( \@q, $l ) if _finite($l) && $l >= $cur - 8 * $EPS * $scale;
        $t *= 0.5;
    }
    return;
}

sub fit_line_scatter_ml {
    my ( $x, $y, $sx, $sy, $rho ) = @_;
    my $n         = _check( $x, $y, $sx, $sy, $rho, 4, 0 );
    my $xm        = _sum( @{$x} ) / $n;
    my $start     = line_scatter_at_chi2( $x, $y, $sx, $sy, $rho, $n - 2 );
    my $p0        = $start->{params};
    my $p         = [ $p0->[0] + $p0->[1] * $xm, $p0->[1], $start->{intrinsic_sd}**2 ];
    my $ll        = sub { my ($q) = @_; return _ln_like( $x, $y, $sx, $sy, $rho, $q, $xm ) };
    my $cur       = $ll->($p);
    my $converged = 0;

    for ( 1 .. 200 ) {
        my ( $g, $m ) = _score_info( $x, $y, $sx, $sy, $rho, $xm, $p );
        my $full = _invert( $m, 3 ) or _fail('FitSingular');
        my ( $inv, $k ) = ( $full, 3 );
        if ( $p->[2] == 0 && $g->[2] <= 0 ) {
            $inv = _invert( $m, 2 ) or _fail('FitSingular');
            $k   = 2;
        }
        my @step = (0) x 3;
        for my $i ( 0 .. $k - 1 ) {
            $step[$i] += $inv->[$i][$_] * $g->[$_] for 0 .. $k - 1;
        }
        my $small = !grep { abs( $step[$_] ) > 1e-9 * sqrt( abs( $inv->[$_][$_] ) ) } 0 .. $k - 1;
        my ( $q, $l ) = _backtrack( $ll, $p, \@step, $cur );
        if ($q) { ( $p, $cur ) = ( $q, $l ) }
        if ( $small || !$q ) { $converged = 1; last }
    }
    _fail('FitNoConvergence') if !$converged;
    my ( undef, $m ) = _score_info( $x, $y, $sx, $sy, $rho, $xm, $p );
    my $inv = _invert( $m, 3 ) or _fail('FitSingular');
    my ( $va, $cab, $vb ) = ( $inv->[0][0], $inv->[0][1], $inv->[1][1] );
    my $params = [ $p->[0] - $p->[1] * $xm, $p->[1] ];
    my $var_a  = $va - 2 * $xm * $cab + $xm * $xm * $vb;
    my $cov_ab = $cab - $xm * $vb;
    my $s      = $p->[2];
    return {
        params                => $params,
        cov                   => [ [ $var_a, $cov_ab ], [ $cov_ab, $vb ] ],
        intrinsic_sd          => sqrt($s),
        intrinsic_variance    => $s,
        intrinsic_variance_sd => $s > 0 ? sqrt( $inv->[2][2] ) : undef,
        ln_likelihood         => _ln_like( $x, $y, $sx, $sy, $rho, [ @{$params}, $s ], 0 ),
    };
}

# ---- Bayesian fit (Gibbs sampler of the Rust module line_bayes) ----

sub _ln_u { my ($rng) = @_; return log( Math::RiceMath::Uncertain::Mc::_uniform($rng) ) }
sub _norm { my ($rng) = @_; return Math::RiceMath::Uncertain::Mc::_normal($rng) }

sub _chi2_draw {
    my ( $rng, $m ) = @_;
    my $s = 0;
    $s += _ln_u($rng) for 1 .. int( $m / 2 );
    my $out = -2 * $s;
    if ( $m % 2 == 1 ) {
        my $z = _norm($rng);
        $out += $z * $z;
    }
    return $out;
}

sub _gamma_int {
    my ( $rng, $j ) = @_;
    my $s = 0;
    $s += _ln_u($rng) for 1 .. $j;
    return -$s;
}

sub _truncated_below {
    my ( $rng, $t ) = @_;
    if ( $t >= 0 ) {
        while (1) {
            my $z = _norm($rng);
            return $z if $z < $t;
        }
    }
    my $h = -$t;
    my $g = ( $h + sqrt( $h * $h + 4 ) ) / 2;
    while (1) {
        my $v  = $h - _ln_u($rng) / $g;
        my $u2 = Math::RiceMath::Uncertain::Mc::_uniform($rng);
        return -$v if $u2 <= exp( -( $v - $g ) * ( $v - $g ) / 2 );
    }
    return;
}

sub _bayes_validate {
    my ( $x, $y, $sx, $sy, $rho, $ul, $o ) = @_;
    my $n = @{$x};
    _fail('DimensionMismatch')
        if @{$y} != $n
        || @{$sx} != $n
        || @{$sy} != $n
        || ( defined $rho && @{$rho} != $n )
        || ( defined $ul  && @{$ul} != $n );
    my $limit = sub { return defined $ul && $ul->[ $_[0] ] };
    my $free  = grep { !$limit->($_) } 0 .. $n - 1;
    _fail('FitTooFewPoints')       if $free < 5;
    _fail('FitNonFinite')          if grep { !_finite($_) } @{$x}, @{$y}, @{$sx}, @{$sy};
    _fail('FitInvalidUncertainty') if grep { $_ < 0 } @{$sx}, @{$sy};
    _fail('FitInvalidUncertainty') if defined $rho && grep { !( $_ > -1 && $_ < 1 ) } @{$rho};

    for my $i ( 0 .. $n - 1 ) {
        _fail('FitInvalidUncertainty')
            if $limit->($i) && ( $sy->[$i] <= 0 || ( defined $rho && $rho->[$i] != 0 ) );
    }
    _fail('FitNoDegreesOfFreedom') if $o->{components} < 1 || $o->{thin} < 1 || $o->{samples} < 2;
    return $n;
}

sub fit_line_bayes {
    my ( $x, $y, $sx, $sy, $rho, $upper, $options ) = @_;
    my %o = ( components => 3, burn_in => 5000, samples => 20000, thin => 1, seed => 0 );
    %o = ( %o, %{ $options // {} } );
    my $n     = _bayes_validate( $x, $y, $sx, $sy, $rho, $upper, \%o );
    my $kk    = $o{components};
    my $limit = sub { return defined $upper && $upper->[ $_[0] ] ? 1               : 0 };
    my $r_of  = sub { return defined $rho                        ? $rho->[ $_[0] ] : 0 };
    my @yv    = @{$y};
    my @xi    = @{$x};
    my @eta   = @{$y};
    my $mx    = _sum( @{$x} ) / $n;
    my $my    = _sum(@yv) / $n;
    my $sxx0  = _sum( map { ( $_ - $mx )**2 } @{$x} );
    my $cxy0  = _sum( map { ( $x->[$_] - $mx ) * ( $yv[$_] - $my ) } 0 .. $n - 1 );
    _fail('FitSingular') if $sxx0 <= 0 || POSIX::isnan($sxx0);
    my $beta   = $cxy0 / $sxx0;
    my $alpha  = $my - $beta * $mx;
    my $rss    = _sum( map { ( $yv[$_] - $alpha - $beta * $x->[$_] )**2 } 0 .. $n - 1 );
    my $sigma2 = $rss / ( $n - 2 );
    $sigma2 = _sum( map { $_ * $_ } @{$sy} ) / $n if $sigma2 <= 0;
    _fail('FitSingular') if $sigma2 <= 0 || POSIX::isnan($sigma2);
    my $v0 = $sxx0 / $n;
    my ( $mu0, $u2, $w2 ) = ( $mx, $v0, $v0 );
    my @lab  = map { $_ % $kk } 0 .. $n - 1;
    my @pi   = ( 1 / $kk ) x $kk;
    my @mu   = ($mx) x $kk;
    my @tau2 = ($v0) x $kk;
    my $rng  = Math::RiceMath::Uncertain::Mc::_rng_new( $o{seed} );
    my ( $k, $ma, $mb, $ms, $saa, $sab, $sbb, $sss ) = (0) x 8;
    my $total = $o{burn_in} + $o{samples} * $o{thin};
    my @chain;
    my $kept = 0;

    for my $sweep ( 0 .. $total - 1 ) {
        for my $i ( 0 .. $n - 1 ) {
            next if !$limit->($i);
            my $t = ( $y->[$i] - $eta[$i] ) / $sy->[$i];
            $yv[$i] = $eta[$i] + $sy->[$i] * _truncated_below( $rng, $t );
        }
        for my $i ( 0 .. $n - 1 ) {
            if ( $sx->[$i] == 0 ) { $xi[$i] = $x->[$i]; next }
            my $kc  = $lab[$i];
            my $rh  = $r_of->($i);
            my $sxy = $rh * $sx->[$i] * $sy->[$i];
            my $om  = 1 - $rh * $rh;
            my $px  = 1 / ( $sx->[$i] * $sx->[$i] * $om );
            my $xhat
                = $sy->[$i] > 0
                ? $x->[$i] + $sxy / ( $sy->[$i] * $sy->[$i] ) * ( $eta[$i] - $yv[$i] )
                : $x->[$i];
            my $s = 1 / ( $px + $beta * $beta / $sigma2 + 1 / $tau2[$kc] );
            my $m = $s
                * ( $xhat * $px + $beta * ( $eta[$i] - $alpha ) / $sigma2 + $mu[$kc] / $tau2[$kc] );
            $xi[$i] = $m + sqrt($s) * _norm($rng);
        }
        for my $i ( 0 .. $n - 1 ) {
            if ( $sy->[$i] == 0 ) { $eta[$i] = $yv[$i]; next }
            my $rh  = $r_of->($i);
            my $sxy = $rh * $sx->[$i] * $sy->[$i];
            my $om  = 1 - $rh * $rh;
            my $py  = 1 / ( $sy->[$i] * $sy->[$i] * $om );
            my $shift
                = $sx->[$i] > 0 ? $sxy * ( $xi[$i] - $x->[$i] ) / ( $sx->[$i] * $sx->[$i] ) : 0;
            my $e = 1 / ( $py + 1 / $sigma2 );
            my $m = $e * ( ( $yv[$i] + $shift ) * $py + ( $alpha + $beta * $xi[$i] ) / $sigma2 );
            $eta[$i] = $m + sqrt($e) * _norm($rng);
        }
        my @lw;
        for my $i ( 0 .. $n - 1 ) {
            my $best = -9**9**9;
            for my $c ( 0 .. $kk - 1 ) {
                my $d = $xi[$i] - $mu[$c];
                $lw[$c] = log( $pi[$c] ) - 0.5 * log( $tau2[$c] ) - 0.5 * $d * $d / $tau2[$c];
                $best = $lw[$c] if $lw[$c] > $best;
            }
            my $tot = 0;
            for my $c ( 0 .. $kk - 1 ) {
                $lw[$c] = exp( $lw[$c] - $best );
                $tot += $lw[$c];
            }
            my $u    = Math::RiceMath::Uncertain::Mc::_uniform($rng);
            my $cum  = 0;
            my $pick = $kk - 1;
            for my $c ( 0 .. $kk - 1 ) {
                $cum += $lw[$c] / $tot;
                if ( $cum >= $u ) { $pick = $c; last }
            }
            $lab[$i] = $pick;
        }
        my $mxi  = _sum(@xi) / $n;
        my $meta = _sum(@eta) / $n;
        my $sxx  = _sum( map { ( $_ - $mxi )**2 } @xi );
        _fail('FitSingular') if $sxx <= 0 || POSIX::isnan($sxx);
        my $sxe = _sum( map { ( $xi[$_] - $mxi ) * ( $eta[$_] - $meta ) } 0 .. $n - 1 );
        $beta  = $sxe / $sxx + sqrt( $sigma2 / $sxx ) * _norm($rng);
        $alpha = $meta + sqrt( $sigma2 / $n ) * _norm($rng) - $beta * $mxi;
        my $res = _sum( map { ( $eta[$_] - $alpha - $beta * $xi[$_] )**2 } 0 .. $n - 1 );
        $sigma2 = $res / _chi2_draw( $rng, $n - 2 );
        my ( @nk, @sum_xi );
        @nk = @sum_xi = (0) x $kk;

        for my $i ( 0 .. $n - 1 ) {
            $nk[ $lab[$i] ]++;
            $sum_xi[ $lab[$i] ] += $xi[$i];
        }
        my $gsum = 0;
        for my $c ( 0 .. $kk - 1 ) {
            $pi[$c] = _gamma_int( $rng, $nk[$c] + 1 );
            $gsum += $pi[$c];
        }
        $_ /= $gsum for @pi;
        for my $c ( 0 .. $kk - 1 ) {
            my $sm = 1 / ( 1 / $u2 + $nk[$c] / $tau2[$c] );
            my $mh = $sm * ( $mu0 / $u2 + $sum_xi[$c] / $tau2[$c] );
            $mu[$c] = $mh + sqrt($sm) * _norm($rng);
        }
        my @ss = (0) x $kk;
        for my $i ( 0 .. $n - 1 ) { $ss[ $lab[$i] ] += ( $xi[$i] - $mu[ $lab[$i] ] )**2 }
        for my $c ( 0 .. $kk - 1 ) {
            $tau2[$c] = ( $w2 + $ss[$c] ) / _chi2_draw( $rng, $nk[$c] + 1 );
        }
        $mu0 = _sum(@mu) / $kk + sqrt( $u2 / $kk ) * _norm($rng);
        my $dev = _sum( map { ( $_ - $mu0 )**2 } @mu );
        $u2 = ( $w2 + $dev ) / _chi2_draw( $rng, $kk + 1 );
        my $rate = 1 / $u2 + _sum( map { 1 / $_ } @tau2 );
        $w2 = _chi2_draw( $rng, $kk + 3 ) / $rate;
        _fail('FitSingular')
            if grep { !_finite($_) } $alpha, $beta, $sigma2, $mu0, $u2, $w2, @pi, @tau2;
        _fail('FitSingular') if $sigma2 <= 0 || grep { $_ <= 0 } @tau2;
        next if $sweep < $o{burn_in}         || ( $sweep - $o{burn_in} + 1 ) % $o{thin} != 0;
        push @chain, [ $alpha, $beta, $sigma2 ];
        my $sd = sqrt($sigma2);
        $k++;
        my ( $da, $db, $ds ) = ( $alpha - $ma, $beta - $mb, $sd - $ms );
        $ma  += $da / $k;
        $mb  += $db / $k;
        $ms  += $ds / $k;
        $saa += $da * ( $alpha - $ma );
        $sab += $da * ( $beta - $mb );
        $sbb += $db * ( $beta - $mb );
        $sss += $ds * ( $sd - $ms );
        $kept++;
    }
    my $d = $k - 1;
    return {
        params       => [ $ma,                      $mb ],
        cov          => [ [ $saa / $d, $sab / $d ], [ $sab / $d, $sbb / $d ] ],
        scatter_mean => $ms,
        scatter_sd   => sqrt( $sss / $d ),
        samples      => $kept,
        chain        => \@chain,
    };
}
1;

=head1 NAME

Math::RiceMath::Uncertain::Line - straight-line fits with scatter and a Bayesian line fit

=head1 SYNOPSIS

    use Math::RiceMath::Uncertain qw(fit_line_scatter);
    my $fit = fit_line_scatter( \@x, \@y, \@sx, \@sy, undef );

=head1 DESCRIPTION

Pure-Perl port of the Rust modules C<line_scatter> and C<line_bayes>. See
L<Math::RiceMath::Uncertain/FUNCTIONS>.

=head1 AUTHOR

Kevin J. Rice E<lt>info@ricemath.comE<gt>

=head1 LICENSE

Copyright (c) 2026 Kevin J. Rice. MIT OR Apache-2.0

=cut
