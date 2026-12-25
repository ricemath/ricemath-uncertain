package main;

use strict;
use warnings;
## no critic (BuiltinFunctions::ProhibitComplexMappings) -- the test builds fixture arrays and picks one function per case kind.
use Test2::V0;
use Carp qw(croak);
use File::Spec;
use FindBin;
use JSON::PP ();
use Math::RiceMath::Uncertain
    qw(fit_line_bces line_chi2 line_ln_likelihood fit_line_scatter line_scatter_at_chi2
    fit_line_scatter_ml fit_line_bayes);

# Given the fixtures of tests/fixtures (read in place), when the functions run on the same data,
# then they agree within the tolerance of the Rust tests (tests/line_scatter.rs and
# tests/line_bayes.rs). Given an invalid input, then the caller gets the error object of the folder.
my $fixtures = File::Spec->catdir( $FindBin::Bin, File::Spec->updir, File::Spec->updir, 'tests',
    'fixtures' );
plan( skip_all => 'repository checkout required' )
    if !-e File::Spec->catfile( $fixtures, 'line_scatter.json' );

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
    return defined $v ? [ map { 0 + $_ } @{$v} ] : undef;
}

# Rust close(): each value within tol * the largest absolute wanted value.
sub close_to {
    my ( $got, $want, $tol, $name ) = @_;
    my $scale = 0;
    for ( @{$want} ) { $scale = abs($_) if abs($_) > $scale }
    my @bad = grep { abs( $got->[$_] - $want->[$_] ) > $tol * $scale } 0 .. $#{$want};
    ok( !@bad, $name ) or diag("got @{$got} want @{$want}");
    return;
}

sub flat {
    my ($m) = @_;
    return [ map { @{$_} } @{$m} ];
}

sub error_kind {
    my ($code) = @_;
    my $e = dies { $code->() };
    return ref $e && $e->can('kind') ? $e->kind : 'no error object';
}

my $f       = load('line_scatter.json');
my $tol     = $f->{header}{tolerance_rel};
my %lines   = ( YOnX => 0, XOnY => 1, Bisector => 2, Orthogonal => 3 );
my $case_no = 0;
for my $case ( @{ $f->{cases} } ) {
    $case_no++;
    my ( $x, $y, $sx, $sy ) = map { nums( $case->{$_} ) } qw(x y sx sy);
    my $rho = nums( $case->{rho} );
    for my $name ( sort keys %lines ) {
        my $want = $case->{bces}{$name};
        my $r    = fit_line_bces( $x, $y, $sx, $sy, $rho, $lines{$name} );
        close_to( $r->{params}, nums( $want->{params} ), $tol, "case $case_no bces $name params" );
        close_to( flat( $r->{cov} ), nums( $want->{cov} ), $tol, "case $case_no bces $name cov" );
        close_to(
            [ $r->{intrinsic_variance} ],
            [ $want->{intrinsic_variance} ],
            $tol, "case $case_no bces $name intrinsic variance"
        );
    }
    my $e = $case->{eval};
    my $p = [ $e->{a}, $e->{b} ];
    close_to(
        [ line_chi2( $x, $y, $sx, $sy, $rho, $p, $e->{eps} ) ],
        [ $e->{chi2} ],
        1e-12, "case $case_no chi2"
    );
    close_to(
        [ line_ln_likelihood( $x, $y, $sx, $sy, $rho, $p, $e->{eps} ) ],
        [ $e->{ln_likelihood} ],
        1e-12, "case $case_no ln likelihood"
    );
    my $ml   = fit_line_scatter_ml( $x, $y, $sx, $sy, $rho );
    my $want = $case->{ml};
    close_to( $ml->{params}, [ $want->{a}, $want->{b} ],     $tol, "case $case_no ml params" );
    close_to( [ $ml->{intrinsic_variance} ], [ $want->{s} ], $tol, "case $case_no ml variance" );
    close_to(
        [ $ml->{ln_likelihood} ],
        [ $want->{ln_likelihood} ],
        $tol, "case $case_no ml ln likelihood"
    );
    ok( $ml->{intrinsic_variance_sd} > 0, "case $case_no ml variance sd above 0" );
}

# Scatter at a chi squared target: the fit reaches the target; at target n - 2 it is fit_line_scatter.
my @sx5 = (0) x 5;
my @x5  = ( 0, 1,   2,   3,   4 );
my @y5  = ( 0, 1.5, 1.5, 3.5, 3 );
my @sy5 = (0.1) x 5;
my $at  = line_scatter_at_chi2( \@x5, \@y5, \@sx5, \@sy5, undef, 3 );
ok( $at->{intrinsic_sd} > 0 && abs( $at->{chi2} - 3 ) < 1e-6 && $at->{dof} == 3,
    'scatter at chi2 3' );
my $fs = fit_line_scatter( \@x5, \@y5, \@sx5, \@sy5, undef );
is( $fs->{intrinsic_sd}, $at->{intrinsic_sd}, 'fit_line_scatter is the target n - 2' );
my $zero = line_scatter_at_chi2( \@x5, \@y5, \@sx5, \@sy5, undef, 1e6 );
is( $zero->{intrinsic_sd}, 0, 'scatter is 0 when the York chi2 is under the target' );
is( line_chi2( [ 0, 1, 2 ], [ 0, 1, 3 ], [ (0) x 3 ], [ (1) x 3 ], undef, [ 0, 1 ], 0 ),
    float( 1, tolerance => 1e-12 ),
    'chi2 of a simple line'
);

# Invalid inputs give the error objects of the folder.
my @one = (1);
is( error_kind( sub { line_chi2( \@x5, \@y5, \@sx5, \@sy5, undef, [ 0, 1 ], -1 ) } ),
    'FitInvalidUncertainty', 'negative scatter' );
is( error_kind( sub { line_chi2( \@x5, \@y5, \@sx5, \@sy5, undef, [ 0, 9**9**9 ], 0 ) } ),
    'FitNonFinite', 'infinite parameter' );
is( error_kind( sub { line_ln_likelihood( \@x5, \@y5, \@sx5, \@one, undef, [ 0, 1 ], 0 ) } ),
    'DimensionMismatch', 'length mismatch' );
is( error_kind( sub { line_ln_likelihood( \@x5, \@y5, \@sx5, [ (0) x 5 ], undef, [ 0, 1 ], 0 ) } ),
    'FitInvalidUncertainty',
    'sy of 0'
);
is( error_kind( sub { fit_line_bces( [ 0, 1 ], [ 0, 1 ], [ 0, 0 ], [ 1, 1 ], undef, 0 ) } ),
    'FitTooFewPoints', 'bces with 2 points' );
is( error_kind( sub { fit_line_bces( \@x5, \@y5, \@sx5, \@sy5, undef, 7 ) } ),
    'FitInvalidUncertainty', 'bces with an unknown line' );
is( error_kind( sub { line_scatter_at_chi2( \@x5, \@y5, \@sx5, \@sy5, undef, 0 ) } ),
    'FitInvalidUncertainty', 'target 0' );
is( error_kind( sub { fit_line_scatter( \@x5, \@y5, \@sx5, \@sy5, [ 1, 0, 0, 0, 0 ] ) } ),
    'FitInvalidUncertainty', 'rho of 1' );
is( error_kind(
        sub { fit_line_scatter_ml( [ 0, 1, 2 ], [ 0, 1, 2 ], [ (0) x 3 ], [ (1) x 3 ], undef ) }
    ),
    'FitTooFewPoints',
    'ml with 3 points'
);
is( error_kind(
        sub { fit_line_bayes( [ 0, 1, 2 ], [ 0, 1, 2 ], [ (0) x 3 ], [ (1) x 3 ], undef, undef ) }
    ),
    'FitTooFewPoints',
    'bayes with 3 points'
);
is( error_kind( sub { fit_line_bayes( \@x5, \@y5, \@sx5, \@sy5, undef, undef, { thin => 0 } ) } ),
    'FitNoDegreesOfFreedom', 'bayes with thin 0' );

# Bayesian fit: the first 50 sweeps replay the chain of the independent generator.
my $b  = load('line_bayes.json');
my $c  = $b->{chain};
my $fb = fit_line_bayes(
    nums( $c->{x} ),
    nums( $c->{y} ),
    nums( $c->{sx} ),
    nums( $c->{sy} ),
    nums( $c->{rho} ),
    $c->{upper},
    { components => $c->{components}, burn_in => 0, samples => 50, thin => 1, seed => $c->{seed} }
);
is( $fb->{samples}, 50, 'bayes keeps 50 samples' );
my $btol = $b->{tolerance_chain_rel};
my @bad;
for my $i ( 0 .. 49 ) {
    for my $j ( 0 .. 2 ) {
        my $w = $c->{chain}[$i][$j];
        my $g = $fb->{chain}[$i][$j];
        my $m = abs($w) > 1 ? abs($w) : 1;
        push @bad, "sweep $i item $j: $g vs $w" if abs( $g - $w ) > $btol * $m;
    }
}
ok( !@bad, 'first 50 sweeps agree with the independent generator' ) or diag( join "\n", @bad );

# Closed form: exact data give the posterior of the slope and the variance of the scatter.
my $cl = $b->{closed};
my $ex = [ (0) x @{ $cl->{x} } ];
my $fc = fit_line_bayes(
    nums( $cl->{x} ),
    nums( $cl->{y} ),
    $ex, $ex, undef, undef, { burn_in => 200, samples => 2000, seed => 1 }
);
ok( abs( $fc->{params}[1] - $cl->{slope_mean} ) <= 0.25 * sqrt( $cl->{slope_var} ),
    'bayes slope near the closed form' );
ok( abs( $fc->{cov}[1][1] / $cl->{slope_var} - 1 ) <= 0.3,
    'bayes slope variance near the closed form'
);

done_testing;

1;
