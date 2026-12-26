package main;

use strict;
use warnings;
use Test2::V0;
use Carp qw(croak);
use File::Spec;
use FindBin;
use JSON::PP                  ();
use Math::RiceMath::Uncertain qw(ratio_interval ratio_interval_of covariance correlated_values);

# Given each oracle row of the ratio interval (tests/fixtures/ratio.json, read in place), when it
# is replayed, then the kind is equal and the limits agree within the fixture tolerance.
my $file = File::Spec->catfile( $FindBin::Bin, File::Spec->updir, File::Spec->updir, 'tests',
    'fixtures', 'ratio.json' );
plan( skip_all => 'repository checkout required' ) if !-e $file;

open my $fh, '<', $file or croak "cannot open $file: $!";
my $text = do { local $/ = undef; <$fh> };
close $fh or croak 'cannot close fixture';
my $fixture = JSON::PP->new->decode($text);
my $tol     = $fixture->{header}{tolerance_rel_f64};

sub want {
    my ($row) = @_;
    my $kind = $row->{kind};
    return ( $row->{lower},   $row->{upper} )    if $kind eq 'Bounded';
    return ( $row->{at_most}, $row->{at_least} ) if $kind eq 'Outside';
    return ( undef,           $row->{x} )        if $kind eq 'AtMost';
    return ( $row->{x},       undef )            if $kind eq 'AtLeast';
    return ( undef,           undef );
}

subtest 'every oracle row replays' => sub {
    ok( @{ $fixture->{cases} } > 100, 'many rows' );
    for my $row ( @{ $fixture->{cases} } ) {
        my $got   = ratio_interval( map { $row->{$_} + 0 } qw(a u_a b u_b correlation k) );
        my @want  = want($row);
        my @have  = ( $got->{low}, $got->{high} );
        my $scale = 0;
        for my $w ( grep {defined} @want ) {
            $scale = abs($w) if abs($w) > $scale;
        }
        is( $got->{kind}, $row->{kind}, "$row->{name} kind" );
        for my $i ( 0, 1 ) {
            if ( !defined $want[$i] ) {
                ok( !defined $have[$i], "$row->{name} absent limit $i" );
            }
            else {
                ok( defined $have[$i] && abs( $have[$i] - $want[$i] ) <= $tol * $scale,
                    "$row->{name} limit $i" );
            }
        }
    }
};

# Given kinds Outside and Unlimited, when read, then the kind has a name and an absent limit is undef.
subtest 'an absent limit is undef' => sub {
    my $unlimited = ratio_interval( 1, 1, 1, 1, 0, 2 );
    is( $unlimited->{kind}, 'Unlimited', 'unlimited' );
    ok( !defined $unlimited->{low} && !defined $unlimited->{high}, 'no limit' );
    my $outside = ratio_interval( 10, 0.5, 4, 2.5, -1, 2 );
    is( $outside->{kind}, 'Outside', 'outside' );
    ok( defined $outside->{low} && defined $outside->{high}, 'both limits exist' );
    my $at_most = ratio_interval( 6, 0.25, -1, 0.5, -1, 2 );
    ok( $at_most->{kind} eq 'AtMost' && !defined $at_most->{low} && defined $at_most->{high},
        'at most' );
};

# Given two objects that share an input, when asked, then the correlation of the shared input is used.
subtest 'shared inputs set the correlation' => sub {
    my ( $x, $b ) = @{ correlated_values( [ 10, 4 ], [ [ 0.25, 0.1 ], [ 0.1, 0.64 ] ] ) };
    my $of   = ratio_interval_of( $x, $b, 2 );
    my $corr = covariance( $x, $b ) / $x->std_dev() / $b->std_dev();
    my $by = ratio_interval( $x->nominal(), $x->std_dev(), $b->nominal(), $b->std_dev(), $corr, 2 );
    ok( abs( $corr - 0.25 ) < 1e-12, 'the shared input gives a correlation' );
    is( $of->{kind}, $by->{kind}, 'kind' );
    ok( abs( $of->{low} - $by->{low} ) <= 1e-12 * abs( $by->{low} ),    'low' );
    ok( abs( $of->{high} - $by->{high} ) <= 1e-12 * abs( $by->{high} ), 'high' );
};

subtest 'bad inputs throw' => sub {
    ok( dies { ratio_interval( 1, -1, 2, 1, 0, 1 ) }, 'negative sd' );
    ok( dies { ratio_interval( 1,  1, 0, 0, 0, 1 ) }, 'zero denominator' );
    ok( dies { ratio_interval( 1,  1, 2, 1, 2, 1 ) }, 'bad correlation' );
};

done_testing;

1;
