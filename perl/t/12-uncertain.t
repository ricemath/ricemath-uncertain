package main;
use strict;
use warnings;
use Test2::V0;
use FindBin;
use lib "$FindBin::Bin/lib";
use POSIX ();
use JSON::PP qw(decode_json);
use Carp qw(croak);
use Fixture qw(rows close_enough);
use Math::RiceMath::Uncertain qw(covariance correlation covariance_matrix correlated_values erf erfc gamma);
my $u = 'Math::RiceMath::Uncertain::Uncertain';
my $count = 0;
# Given Rust matrix cases, when factored, then their covariance round trips (core.rs).
my @matrices = ( [], [[0]], [[4]] );
for my $s (1, 1e-200, 1e200) {
    push @matrices, [[4*$s,2*$s],[2*$s,9*$s]], [[4*$s,-2*$s],[-2*$s,$s]], [[0,0],[0,$s]];
}
for my $m (@matrices) {
    my $v = correlated_values([0 .. $#{$m}], $m);
    my $out = covariance_matrix($v);
    my $scale = 0;
    for my $row (@{$m}) { for (@{$row}) { $scale = abs($_) if abs($_) > $scale } }
    for my $i (0 .. $#{$m}) { for my $j (0 .. $#{$m}) {
        ok(close_enough($out->[$i][$j], $m->[$i][$j], $scale), 'matrix round trip');
    } }
    $count++;
}
# Given invalid matrices, when constructed, then the Rust variant is thrown.
for my $case (
    [[], 'DimensionMismatch'], [[[1],[0]], 'DimensionMismatch'],
    [[[1,1],[0,1]], 'NotSymmetric'], [[[-1,0],[0,1]], 'NotPositiveSemidefinite'],
    [[[0,1],[1,1]], 'NotPositiveSemidefinite'], [[[1,2],[2,1]], 'NotPositiveSemidefinite'],
    [[[POSIX::nan(),0],[0,1]], 'NonFiniteCovariance'],
    [[[1,0],[0,POSIX::HUGE_VAL()]], 'NonFiniteCovariance']) {
    my $error = dies { correlated_values([0,0], $case->[0]) };
    isa_ok($error, ["Math::RiceMath::Uncertain::Error::$case->[1]"]);
    $count++;
}
for my $s (0.3, 1e-200, 1e200) {
    my $x = $u->new(2, $s);
    ok(close_enough(correlation($x,$x), 1), 'scaled correlation');
    is(covariance($x, $u->new(2,$s)), 0, 'independent covariance');
    ok(POSIX::isnan(correlation($x,$u->exact(0))), 'exact correlation undefined');
    $count++;
}
# Given both committed oracle routes, when special functions run, then Rust tolerances hold.
for my $route (qw(o x)) {
    open my $fh, '<', "$FindBin::Bin/../../tests/fixtures/math_$route.jsonl" or croak $!;
    while (my $line = <$fh>) {
        my $r = decode_json($line);
        next if !$r->{function} || $r->{composed} || $r->{function} !~ /\A(?:erf|erfc|gamma)\z/x;
        my $f = __PACKAGE__->can($r->{function});
        my $v = $f->($u->new($r->{inputs}[0]{nominal}, $r->{inputs}[0]{std_dev}));
        ok(close_enough($v->nominal, $r->{nominal}), "$route $r->{id} nominal");
        ok(close_enough($v->std_dev, $r->{std_dev}), "$route $r->{id} deviation");
        $count++;
    }
    close $fh;
}
diag("Replayed $count rows");
done_testing;
1;
