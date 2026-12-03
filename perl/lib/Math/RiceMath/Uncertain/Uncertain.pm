package Math::RiceMath::Uncertain::Uncertain;
## no critic (Modules::ProhibitMultiplePackages) -- VarId belongs to the same Rust module.
package Math::RiceMath::Uncertain::VarId;
use strict;
use warnings;
use Math::BigInt;
use Math::RiceMath::Uncertain::Error;
my $next_id = Math::BigInt->new(0);

sub new {
    my ($class) = @_;
    Math::RiceMath::Uncertain::Error::VarIdExhausted->throw()
        if $next_id >= Math::BigInt->new('18446744073709551615');
    my $id = bless { value => $next_id->bstr() }, $class;
    $next_id->binc();
    return $id;
}

package Math::RiceMath::Uncertain::Uncertain;
use POSIX ();
use Exporter 'import';
our @EXPORT_OK = qw(covariance correlation covariance_matrix correlated_values erf erfc gamma);

sub new {
    my ( $class, $nominal, $std_dev ) = @_;
    Math::RiceMath::Uncertain::Error::InvalidStdDev->throw()
        if POSIX::isnan($std_dev) || $std_dev < 0;
    return bless {
        nominal     => $nominal,
        derivatives => [ [ Math::RiceMath::Uncertain::VarId->new(), 1 ] ],
        std_devs    => [$std_dev]
    }, $class;
}

sub exact {
    my ( $class, $value ) = @_;
    return bless { nominal => $value, derivatives => [], std_devs => [] }, $class;
}
sub nominal     { my ($self) = @_; return $self->{nominal} }
sub derivatives { my ($self) = @_; return $self->{derivatives} }

sub std_dev {
    my ($self) = @_;
    my $norm = 0;
    for my $i ( 0 .. $#{ $self->{derivatives} } ) {
        my $term = $self->{derivatives}[$i][1] * $self->{std_devs}[$i];
        $norm = POSIX::isnan($norm)
            || POSIX::isnan($term) ? POSIX::nan() : POSIX::hypot( $norm, $term );
    }
    return $norm;
}
sub variance { my ($self) = @_; return covariance( $self, $self ) }

sub _scaled_covariance {
    my ( $a, $b, $sa, $sb ) = @_;
    my ( $i, $j, $sum ) = ( 0, 0, 0 );
    while ( $i < @{ $a->{derivatives} } && $j < @{ $b->{derivatives} } ) {
        my $cmp = Math::BigInt->new( $a->{derivatives}[$i][0]{value} )
            ->bcmp( $b->{derivatives}[$j][0]{value} );
        if    ( $cmp < 0 ) { $i++ }
        elsif ( $cmp > 0 ) { $j++ }
        else {
            $sum += ( $a->{derivatives}[$i][1] * $a->{std_devs}[$i] / $sa )
                * ( $b->{derivatives}[$j][1] * $b->{std_devs}[$j] / $sb );
            $i++;
            $j++;
        }
    }
    return $sum;
}
sub covariance { my ( $a, $b ) = @_; return _scaled_covariance( $a, $b, 1, 1 ) }

sub correlation {
    my ( $a,  $b )  = @_;
    my ( $sa, $sb ) = ( $a->std_dev(), $b->std_dev() );
    return $sa == 0 || $sb == 0 ? POSIX::nan() : _scaled_covariance( $a, $b, $sa, $sb );
}

sub covariance_matrix {
    my ($values) = @_;
    my @out;
    for my $i ( 0 .. $#{$values} ) {
        for my $j ( 0 .. $i ) {
            $out[$i][$j] = $out[$j][$i] = covariance( $values->[$i], $values->[$j] );
        }
    }
    return \@out;
}
sub _fail { my ($kind) = @_; return "Math::RiceMath::Uncertain::Error::$kind"->throw() }

sub _cholesky {
    my ($cov) = @_;
    my $scale = 0;
    for my $row ( @{$cov} ) {
        for my $v ( @{$row} ) {
            _fail('NonFiniteCovariance') if !POSIX::isfinite($v);
            $scale = abs($v)             if abs($v) > $scale;
        }
    }
    my $tol = 1e-12 * $scale;
    for my $i ( 0 .. $#{$cov} ) {
        for my $j ( 0 .. $i - 1 ) {
            _fail('NotSymmetric') if abs( $cov->[$i][$j] - $cov->[$j][$i] ) > $tol;
        }
    }
    my @lower = map { [ (0) x @{$cov} ] } @{$cov};
    for my $i ( 0 .. $#{$cov} ) {
        for my $j ( 0 .. $i ) {
            my $r = $i == $j ? $cov->[$i][$i] : 0.5 * $cov->[$i][$j] + 0.5 * $cov->[$j][$i];
            for my $k ( 0 .. $j - 1 ) { $r -= $lower[$i][$k] * $lower[$j][$k] }
            _fail('NotPositiveSemidefinite') if !POSIX::isfinite($r);
            if ( $i == $j ) {
                _fail('NotPositiveSemidefinite') if $r < -$tol;
                $lower[$i][$j] = sqrt( $r > 0 ? $r : 0 );
            }
            elsif ( $lower[$j][$j] == 0 ) {
                _fail('NotPositiveSemidefinite') if abs($r) > $tol;
            }
            else {
                $lower[$i][$j] = $r / $lower[$j][$j];
                _fail('NotPositiveSemidefinite') if !POSIX::isfinite( $lower[$i][$j] );
            }
        }
    }
    return \@lower;
}

sub correlated_values {
    my ( $nominals, $cov ) = @_;
    _fail('DimensionMismatch') if @{$cov} != @{$nominals} || grep { @{$_} != @{$nominals} } @{$cov};
    my $lower  = _cholesky($cov);
    my @inputs = map { __PACKAGE__->new( 0, 1 ) } @{$nominals};
    my @out;
    for my $i ( 0 .. $#{$nominals} ) {
        my $v = __PACKAGE__->exact( $nominals->[$i] );
        for my $j ( 0 .. $i ) {
            next if $lower->[$i][$j] == 0;
            push @{ $v->{derivatives} }, [ $inputs[$j]{derivatives}[0][0], $lower->[$i][$j] ];
            push @{ $v->{std_devs} },    1;
        }
        push @out, $v;
    }
    return \@out;
}

sub _digamma {
    my ($x) = @_;
    return POSIX::nan()
        if POSIX::isnan($x) || $x == -POSIX::HUGE_VAL() || ( $x <= 0 && $x == POSIX::floor($x) );
    my $pi = 4 * atan2( 1, 1 );
    if ( $x < -32 ) {
        my $r = $x - POSIX::round($x);
        return _digamma( 1 - $x ) - $pi * cos( $pi * $r ) / sin( $pi * $r );
    }
    my $correction = 0;
    while ( $x < 16 ) { $correction -= 1 / $x; $x += 1 }
    my $z      = 1 / $x / $x;
    my $series = $z * (
        1 / 12 - $z * (
            1 / 120 - $z * (
                1 / 252 - $z * (
                    1 / 240
                        - $z
                        * ( 1 / 132 - $z * ( 691 / 32760 - $z * ( 1 / 12 - $z * 3617 / 8160 ) ) )
                )
            )
        )
    );
    return $correction + log($x) - 0.5 / $x - $series;
}

sub _special {
    my ( $value, $name ) = @_;
    my $x = $value->{nominal};
    my ( $y, $d );
    if ( $name eq 'gamma' ) {
        $y = POSIX::tgamma($x);
        $d = POSIX::exp( POSIX::lgamma($x) ) * _digamma($x);
        $d = -$d if POSIX::signbit($y);
    }
    else {
        $y = $name eq 'erf' ? POSIX::erf($x) : POSIX::erfc($x);
        $d = 2 / sqrt( 4 * atan2( 1, 1 ) ) * POSIX::exp( -$x * $x );
        $d = -$d if $name eq 'erfc';
    }
    return bless {
        nominal     => $y,
        derivatives => [ map { [ $_->[0], $_->[1] * $d ] } @{ $value->{derivatives} } ],
        std_devs    => [ @{ $value->{std_devs} } ]
        },
        __PACKAGE__;
}
sub erf   { my ($value) = @_; return _special( $value, 'erf' ) }
sub erfc  { my ($value) = @_; return _special( $value, 'erfc' ) }
sub gamma { my ($value) = @_; return _special( $value, 'gamma' ) }
1;
__END__
=head1 NAME

Math::RiceMath::Uncertain::Uncertain - correlated first-order values

=head1 DESCRIPTION

C<new(nominal, std_dev)> creates an independent input; C<exact(value)> a constant.
Hash fields are C<nominal>, sorted C<derivatives> pairs and parallel C<std_devs>.
C<VarId-E<gt>new> allocates an exact unsigned identity in its C<value> field.
C<nominal>, C<derivatives>, C<std_dev> and C<variance> inspect a value.
C<covariance(a,b)> merges shared identities; C<correlation(a,b)> normalizes them.
C<covariance_matrix(values)> returns all pairs. C<correlated_values(nominals,cov)>
factors a finite symmetric positive semidefinite matrix, accepting singular inputs.
C<erf(value)>, C<erfc(value)> and C<gamma(value)> propagate their analytic slopes.
All functions preserve input identities. Undefined slopes yield NaN uncertainty.

=cut
