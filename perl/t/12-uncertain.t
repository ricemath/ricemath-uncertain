package main;
use strict;
use warnings;
use Test2::V0;
use FindBin;
use lib "$FindBin::Bin/lib";
use POSIX      ();
use JSON::PP   qw(decode_json);
use Carp       qw(croak);
use File::Temp qw(tempfile);
use Fixture    qw(rows close_enough);
use Math::RiceMath::Uncertain
    qw(covariance correlation covariance_matrix correlated_values erf erfc gamma);
my $u     = 'Math::RiceMath::Uncertain::Uncertain';
my $count = 0;

sub check_close {
    my ( $a, $b, @bounds ) = @_;
    ok( close_enough( $a, $b, @bounds ), 'Rust tolerance' );
    return;
}

# Given overlapping sorted identities, when merged in either order, then only shared inputs count.
my @basis   = map { $u->new( 0, $_ ) } ( 2, 3, 4 );
my @overlap = map {
    bless {
        nominal     => 0,
        derivatives => [ map { $basis[$_]{derivatives}[0] } @{$_} ],
        std_devs    => [ map { $basis[$_]{std_devs}[0] } @{$_} ]
        },
        $u
} ( [ 0, 1 ], [ 1, 2 ] );
is( covariance(@overlap),                   9,  'sparse covariance forward' );
is( covariance( reverse @overlap ),         9,  'sparse covariance reverse' );
is( covariance( $overlap[0], $overlap[0] ), 13, 'sparse covariance self' );
$count++;

# Given generated tabular text, when read, then headers, comments and sentinels survive.
my ( $tfh, $path ) = tempfile( UNLINK => 1 );
print {$tfh} "# generated in memory\nvalue\toptional\n", POSIX::nan(), "\t-\ninf\t-inf\n";
close $tfh;
my $tab = rows($path);
ok( POSIX::isnan( Fixture::number( $tab->[0]{value} ) ), 'reader NaN' );
is( $tab->[0]{optional}, undef,              'reader missing' );
is( $tab->[1]{value},    POSIX::HUGE_VAL(),  'reader infinity' );
is( $tab->[1]{optional}, -POSIX::HUGE_VAL(), 'reader negative infinity' );

# Given Rust special-float edges, when propagated, then exact values retain zero uncertainty.
my @edges = (
    POSIX::nan(),     POSIX::HUGE_VAL(), -POSIX::HUGE_VAL(), -0.0, 0, POSIX::nextafter( 0, 1 ),
    POSIX::DBL_MAX(), -POSIX::DBL_MAX()
);
for my $f ( \&erf, \&erfc, \&gamma ) {
    for my $n (@edges) {
        for my $s ( 0, 1, POSIX::HUGE_VAL() ) {
            my $v = $f->( $u->new( $n, $s ) );
            ok( POSIX::isnan( $v->std_dev() ), 'undefined derivative survives zero deviation' )
                if POSIX::isnan($n);
            is( $f->( $u->exact($n) )->std_dev(), 0, 'exact edge has zero deviation' );
            $count++;
        }
    }
}
for my $bad ( -1, POSIX::nan() ) {
    isa_ok( dies { $u->new( 0, $bad ) }, ['Math::RiceMath::Uncertain::Error::InvalidStdDev'] );
}
for my $kind (
    qw(InvalidStdDev DimensionMismatch NonFiniteCovariance NotSymmetric NotPositiveSemidefinite VarIdExhausted)
    )
{
    my $error = "Math::RiceMath::Uncertain::Error::$kind"->new();
    is( $error->kind(), $kind,             'error kind' );
    is( "$error",       $error->message(), 'error Display' );
    isa_ok( $error, ['Math::RiceMath::Uncertain::UncertainError'] );
}

# Given Rust matrix cases, when factored, then their covariance round trips (core.rs).
my $outside = POSIX::nextafter( 1e-12, POSIX::HUGE_VAL() );
for my $m ( [ [ 1, 0 ], [ 0, -$outside ] ], [ [ 0, $outside ], [ $outside, 1 ] ] ) {
    isa_ok( dies { correlated_values( [ 0, 0 ], $m ) },
        ['Math::RiceMath::Uncertain::Error::NotPositiveSemidefinite'] );
}
for my $m ( [ [ 4, 0 ], [ 0, -2e-12 ] ], [ [ 0, 0 ], [ 1e-12, 1 ] ],
    [ [ 0, 1e-12 ], [ 1e-12, 1 ] ] )
{
    ok( lives { correlated_values( [ 0, 0 ], $m ) }, 'Rust tolerance boundary accepted' );
}
my @matrices = ( [], [ [0] ], [ [4] ], [ [ 4, 2, -2 ], [ 2, 10, 5 ], [ -2, 5, 21 ] ] );
for my $s ( 1, 1e-200, 1e200 ) {
    push @matrices, [ [ 4 * $s, 2 * $s ], [ 2 * $s, 9 * $s ] ],
        [ [ 4 * $s, -2 * $s ], [ -2 * $s, $s ] ], [ [ 0, 0 ], [ 0, $s ] ];
}
for my $m (@matrices) {
    my $v   = correlated_values( [ 0 .. $#{$m} ], $m );
    my $out = covariance_matrix($v);
    is( [ map { $_->nominal() } @{$v} ], [ 0 .. $#{$m} ], 'nominals preserved' );
    my $scale = 0;
    for my $row ( @{$m} ) {
        for ( @{$row} ) { $scale = abs($_) if abs($_) > $scale }
    }
    for my $i ( 0 .. $#{$m} ) {
        for my $j ( 0 .. $#{$m} ) {
            check_close( $out->[$i][$j],                   $m->[$i][$j], $scale );
            check_close( covariance( $v->[$i], $v->[$j] ), $m->[$i][$j], $scale );
        }
    }
    $count++;
}

# Given invalid matrices, when constructed, then the Rust variant is thrown.
for my $case (
    [ [], 'DimensionMismatch' ],
    [ [ [1], [0] ], 'DimensionMismatch' ],
    [ [ [ 1,            1 ], [ 0, 1 ] ],                 'NotSymmetric' ],
    [ [ [ -1,           0 ], [ 0, 1 ] ],                 'NotPositiveSemidefinite' ],
    [ [ [ 0,            1 ], [ 1, 1 ] ],                 'NotPositiveSemidefinite' ],
    [ [ [ 1,            2 ], [ 2, 1 ] ],                 'NotPositiveSemidefinite' ],
    [ [ [ POSIX::nan(), 0 ], [ 0, 1 ] ],                 'NonFiniteCovariance' ],
    [ [ [ 1,            0 ], [ 0, POSIX::HUGE_VAL() ] ], 'NonFiniteCovariance' ]
    )
{
    my $error = dies { correlated_values( [ 0, 0 ], $case->[0] ) };
    isa_ok( $error, ["Math::RiceMath::Uncertain::Error::$case->[1]"] );
    $count++;
}
for my $s ( 0.3, 1e-200, 1e200 ) {
    my $x = $u->new( 2, $s );
    ok( close_enough( correlation( $x,      $x ),        1 ), 'scaled correlation' );
    ok( close_enough( correlation( erf($x), erfc($x) ), -1 ), 'shared opposite slopes' );
    ok( close_enough( correlation( erf( $u->new( 0, $s ) ), erfc($x) ), 0 ),
        'disjoint transformed inputs' );
    is( covariance( $x, $u->new( 2, $s ) ), 0, 'independent covariance' );
    ok( POSIX::isnan( correlation( $x, $u->exact(0) ) ), 'exact correlation undefined' );
    $count++;
}

# Given both committed oracle routes, when special functions run, then Rust tolerances hold.
sub replay_math {
    my ($route) = @_;
    open my $cfh, '<', "$FindBin::Bin/../../tools/oracle/cases_math.json" or croak $!;
    my $cases = decode_json( do { local $/ = undef; <$cfh> } )->{cases};
    close $cfh;
    ## no critic (InputOutput::RequireBriefOpen) -- Stream oracle rows while replaying them.
    open my $fh, '<', "$FindBin::Bin/../../tests/fixtures/math_$route.jsonl" or croak $!;
    my $header = decode_json( scalar <$fh> );
    while ( my $line = <$fh> ) {
        my $r = decode_json($line);
        my $c = $cases->[ $r->{id} ];
        next if $c->{composed} || $r->{function} !~ /\A(?:erf|erfc|gamma)\z/x;
        next if $r->{"${route}_outcome"} ne 'values';
        my $f   = __PACKAGE__->can( $r->{function} );
        my $v   = $f->( correlated_values( $c->{nominals}, $c->{covariance} )->[0] );
        my $tol = $header->{tolerance_rel_by_function}{ $r->{function} }
            // $header->{tolerance_rel};
        for my $field (qw(nominal std_dev)) {
            next if $route eq 'x' && $r->{x_skip}{$field};
            my $b = Fixture::number( $r->{$field} );
            ok( close_enough( $v->$field(), $b, $b == 0 ? 1 : abs($b), $tol ),
                "$route $r->{id} $field" );
        }
        $count++;
    }
    close $fh;
    return;
}
replay_math($_) for qw(o x);
diag("Replayed $count rows");
done_testing;
1;
