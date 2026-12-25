package main;

use strict;
use warnings;
## no critic (BuiltinFunctions::ProhibitComplexMappings) -- the test builds fixture matrices and picks one function per case kind.
## no critic (ControlStructures::ProhibitCascadingIfElse) -- the test builds fixture matrices and picks one function per case kind.
use Test2::V0;
use Carp qw(croak);
use File::Spec;
use FindBin;
use JSON::PP ();
use Math::RiceMath::Uncertain
    qw(Uncertain fit_line_weighted fit_line_york fit_polynomial fit_linear_model fit_gls
    line_predict fit_parameters weighted_mean weighted_mean_scaled weighted_mean_correlated
    weights_of_mean agrees_within weighted_mean_of covariance);

# Given the fixtures of tests/fixtures (read in place), when the functions run on the same data,
# then they agree within the tolerance of the Rust tests. Given an invalid input, then the
# caller gets the error object of the folder.
my $fixtures = File::Spec->catdir( $FindBin::Bin, File::Spec->updir, File::Spec->updir, 'tests',
    'fixtures' );
plan( skip_all => 'repository checkout required' )
    if !-e File::Spec->catfile( $fixtures, 'fit.json' );

sub load {
    my ($name) = @_;
    open my $fh, '<', File::Spec->catfile( $fixtures, $name ) or croak "cannot open $name: $!";
    local $/ = undef;
    my $text = <$fh>;
    close $fh or croak "cannot close $name";
    return JSON::PP->new->decode($text);
}

sub nums {
    my ($v) = @_;
    return [ map { 0 + $_ } @{$v} ];
}

sub rows {
    my ( $v, $n ) = @_;
    my @flat = @{ nums($v) };
    return [ map { my $i = $_; [ @flat[ $i * @flat / $n .. ( $i + 1 ) * @flat / $n - 1 ] ] }
            0 .. $n - 1 ];
}

# Relative to the largest absolute entry of the group.
sub group_ok {
    my ( $got, $want, $tol, $name ) = @_;
    my ($scale) = sort { $b <=> $a } map {abs} @{$want};
    $scale = 1e-300 if !$scale;
    my $bad = grep { abs( $got->[$_] - $want->[$_] ) > $tol * $scale } 0 .. $#{$want};
    return ok( !$bad && @{$got} == @{$want}, $name );
}

sub flat {
    my ($m) = @_;
    return [ map { @{$_} } @{$m} ];
}

my $fit = load('fit.json');
my $tol = 0 + $fit->{header}{tolerance_rel};
for my $case ( @{ $fit->{cases} } ) {
    my $x = nums( $case->{x} );
    my $y = nums( $case->{y} );
    my $n = @{$x};
    my $r;
    my $kind = $case->{kind};
    if    ( $kind eq 'weighted_line' ) { $r = fit_line_weighted( $x, $y, nums( $case->{sy} ) ) }
    elsif ( $kind eq 'polynomial' ) {
        $r = fit_polynomial( $x, $y, nums( $case->{sy} ), $case->{degree} );
    }
    elsif ( $kind eq 'linear_model' ) {
        $r = fit_linear_model( rows( $case->{design}, $n ), $y, nums( $case->{sy} ) );
    }
    elsif ( $kind eq 'gls' ) {
        $r = fit_gls( rows( $case->{design}, $n ), $y, rows( $case->{covy}, $n ) );
    }
    else {
        $r = fit_line_york( $x, $y, nums( $case->{sx} ), nums( $case->{sy} ),
            nums( $case->{rho} ) );
    }
    group_ok( $r->{params},      nums( $case->{params} ), $tol, "$case->{name} params" );
    group_ok( flat( $r->{cov} ), nums( $case->{cov} ),    $tol, "$case->{name} cov" );
    group_ok( [ $r->{chi2} ],    [ 0 + $case->{chi2} ],   $tol, "$case->{name} chi2" );
    is( $r->{dof}, 0 + $case->{dof}, "$case->{name} dof" );
}

my $comb = load('combine.json');
my $ctol = 0 + $comb->{header}{tolerance_rel};

sub near {
    my ( $got, $want, $name ) = @_;
    return ok( $want == 0 ? abs($got) <= $ctol : abs( $got - $want ) <= $ctol * abs($want), $name );
}
for my $case ( @{ $comb->{cases} } ) {
    my $x = nums( $case->{x} );
    my ( $r, $name ) = ( undef, $case->{name} );
    if ( $case->{kind} eq 'plain' ) {
        my $u = nums( $case->{u} );
        $r = weighted_mean( $x, $u );
        my $w = weights_of_mean($u);
        near( $w->[$_], 0 + $case->{weights}[$_], "$name weight $_" ) for 0 .. $#{$w};
        my $s = weighted_mean_scaled( $x, $u );
        near( $s->{u_external}, 0 + $case->{u_scaled}, "$name u_scaled" );
    }
    else { $r = weighted_mean_correlated( $x, rows( $case->{cov}, scalar @{$x} ) ) }
    near( $r->{$_}, 0 + $case->{$_}, "$name $_" )
        for qw(mean u_internal chi2 birge_ratio u_external);
    is( $r->{dof}, 0 + $case->{dof}, "$name dof" );
}

# Scale, prediction, parameters, weighted_mean_of and agrees_within.
my @x  = ( 0,   1,   2,   3,   4 );
my @y  = ( 0.1, 1.3, 1.9, 3.4, 3.8 );
my @sy = (0.2) x 5;
my $a  = fit_line_weighted( \@x, \@y, \@sy );
my $b  = fit_line_weighted( \@x, \@y, \@sy, 1 );
is( $b->{cov}[1][1],
    float( $a->{cov}[1][1] * $a->{chi2} / $a->{dof} ),
    'scale multiplies the covariance'
);
my ( $value, $sd ) = line_predict( $a->{params}, $a->{cov}, 2 );
is( $value, float( $a->{params}[0] + 2 * $a->{params}[1] ), 'line_predict value' );
ok( $sd > 0, 'line_predict deviation' );
my ( $p0, $p1 ) = @{ fit_parameters( $a->{params}, $a->{cov} ) };
is( $p1->nominal(), float( $a->{params}[1] ), 'fit_parameters nominal' );
is( covariance( $p0, $p1 ),
    float( $a->{cov}[0][1], tolerance => 1e-12 ),
    'fit_parameters covariance'
);
my $u1 = Uncertain()->new( 10, 1 );
my $u2 = Uncertain()->new( 12, 2 );
my ( $mean, $res ) = weighted_mean_of( [ $u1, $u2 ] );
my $ref = weighted_mean( [ 10, 12 ], [ 1, 2 ] );
is( $mean->nominal(), float( $ref->{mean} ), 'weighted_mean_of nominal' );
is( $mean->std_dev(),
    float( $ref->{u_internal}, tolerance => 1e-12 ),
    'weighted_mean_of deviation'
);
is( $res->{chi2}, float( $ref->{chi2} ), 'weighted_mean_of chi2' );
ok( agrees_within( 10,  1,   12, 2,   0, 1 ), 'agrees_within true' );
ok( !agrees_within( 10, 0.1, 12, 0.1, 0, 3 ), 'agrees_within false' );

# Invalid inputs give the error objects of the folder.
sub kind_of {
    my ($code) = @_;
    my $ok = eval { $code->(); 1 };
    return $ok ? 'none' : ( ref $@ && $@->can('kind') ? $@->kind() : "plain: $@" );
}
my %bad = (
    'too few points'  => [ sub { fit_line_weighted( [1], [1], [1] ) }, 'FitTooFewPoints' ],
    'bad uncertainty' => [
        sub { fit_line_weighted( [ 1, 2, 3 ], [ 1, 2, 3 ], [ 1, -1, 1 ] ) },
        'FitInvalidUncertainty'
    ],
    'length mismatch' =>
        [ sub { fit_line_weighted( [ 1, 2, 3 ], [ 1, 2 ], [ 1, 1, 1 ] ) }, 'DimensionMismatch' ],
    'york bad sy' => [
        sub { fit_line_york( [ 1, 2, 3 ], [ 1, 2, 3 ], [ 1, 1, 1 ], [ 0, 1, 1 ] ) },
        'FitInvalidUncertainty'
    ],
    'polynomial too high' =>
        [ sub { fit_polynomial( [ 1, 2, 3 ], [ 1, 2, 3 ], [ 1, 1, 1 ], 3 ) }, 'FitTooFewPoints' ],
    'singular model' => [
        sub { fit_linear_model( [ [ 1, 1 ], [ 1, 1 ], [ 1, 1 ] ], [ 1, 2, 3 ], [ 1, 1, 1 ] ) },
        'FitSingular'
    ],
    'gls zero covariance' => [
        sub {
            fit_gls(
                [ [ 1, 0 ],    [ 1, 1 ],    [ 1, 2 ] ],
                [ 1,           2,           3 ],
                [ [ 0, 0, 0 ], [ 0, 0, 0 ], [ 0, 0, 0 ] ]
            );
        },
        'FitNotPositiveDefinite'
    ],
    'predict length' =>
        [ sub { line_predict( [ 1, 2, 3 ], [ [ 1, 0 ], [ 0, 1 ] ], 1 ) }, 'DimensionMismatch' ],
    'scale without dof' =>
        [ sub { fit_line_weighted( [ 1, 2 ], [ 1, 2 ], [ 1, 1 ], 1 ) }, 'FitNoDegreesOfFreedom' ],
    'mean empty'            => [ sub { weighted_mean( [], [] ) }, 'CombineEmpty' ],
    'mean zero uncertainty' =>
        [ sub { weighted_mean( [ 1, 2 ], [ 1, 0 ] ) }, 'CombineInvalidUncertainty' ],
    'mean not finite'  => [ sub { weighted_mean( [ 1, 9**9**9 ], [ 1, 1 ] ) }, 'CombineNonFinite' ],
    'weights negative' => [ sub { weights_of_mean( [ 1, -1 ] ) }, 'CombineInvalidUncertainty' ],
    'correlated not pd' => [
        sub { weighted_mean_correlated( [ 1, 2 ], [ [ 1, 2 ], [ 2, 1 ] ] ) },
        'CombineNotPositiveDefinite'
    ],
    'of empty'               => [ sub { weighted_mean_of( [] ) }, 'CombineEmpty' ],
    'agrees bad uncertainty' =>
        [ sub { agrees_within( 1, -1, 2, 1, 0, 1 ) }, 'CombineInvalidUncertainty' ],
);
for my $name ( sort keys %bad ) {
    is( kind_of( $bad{$name}[0] ), $bad{$name}[1], "invalid input: $name" );
}

done_testing;

1;
