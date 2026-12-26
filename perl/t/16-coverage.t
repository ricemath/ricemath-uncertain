package main;

use strict;
use warnings;
use Test2::V0;
use Carp qw(croak);
use File::Spec;
use FindBin;
use Math::RiceMath::Uncertain ();

# Given the C header, when the exports and methods of the dist are read, then each C function is
# in the dist, has a reason below, or is in %open (a short list that shrinks to nothing).
my $header
    = File::Spec->catfile( $FindBin::Bin, File::Spec->updir, File::Spec->updir, 'capi', 'include',
    'ricemath_uncertain.h' );
plan( skip_all => 'repository checkout required' ) if !-e $header;

# C name -> reason that the dist has no function of that name.
my %reason = (
    derivative          => 'method derivatives() returns all derivatives',
    clone               => 'Perl values are never changed in place, so a copy is the same object',
    free                => 'Perl frees each object when its last reference goes away',
    status_name         => 'error objects have kind()',
    ratio_interval      => 'OPEN: a later row adds the ratio interval to Perl',
    ratio_interval_of   => 'OPEN: a later row adds the ratio interval to Perl',
    version             => 'the variable $Math::RiceMath::Uncertain::VERSION',
    fit_work_len_normal => 'internal: pure Perl needs no work space',
    fit_work_len_gls    => 'internal: pure Perl needs no work space',
    combine_work_len    => 'internal: pure Perl needs no work space',
    line_bayes_work_len => 'internal: pure Perl needs no work space',
    format              => 'text forms are not offered by this dist; the page docs/perl.md says so',
    format_f32          => 'Perl has only double numbers, no float form',
    parse               => 'text forms are not offered by this dist; the page docs/perl.md says so',
);

# Names of the header that the dist does not have yet: none.
my %open;

sub c_functions {
    my ($text) = @_;
    my %seen   = map { $_ => 1 } $text =~ /rm_uncertain_([a-z0-9_]+)[(]/gx;
    my @names  = sort keys %seen;
    return @names;
}

# The names of the header that the dist does not cover (no export, no method, no reason).
sub missing_from {
    my ( $text, $exports ) = @_;
    my %have = map { $_ => 1 } @{$exports};
    my $unc  = 'Math::RiceMath::Uncertain::Uncertain';
    my $fix  = 'Math::RiceMath::Uncertain::UncertainN';
    return
        grep { !$have{$_} && !$reason{$_} && !$unc->can($_) && !$fix->can($_) } c_functions($text);
}

open my $fh, '<', $header or croak "cannot open $header: $!";
my $text = do { local $/ = undef; <$fh> };
close $fh or croak 'cannot close header';

my @exports = @Math::RiceMath::Uncertain::EXPORT_OK;
is( [ missing_from( $text, \@exports ) ], [ sort keys %open ], 'only the open names are missing' );
is( [ missing_from( $text, [ grep { $_ ne 'fit_gls' && $_ ne 'weighted_mean_of' } @exports ] ) ],
    [ sort ( keys %open, 'fit_gls', 'weighted_mean_of' ) ],
    'a dist without a function fails and names it'
);
is( [ missing_from( $text, [ grep { $_ ne 'fit_line_bayes' } @exports ] ) ],
    ['fit_line_bayes'], 'a dist without fit_line_bayes fails and names it' );
my %known = map { $_ => 1 } c_functions($text);
ok( !( grep { !$known{$_} } keys %reason, keys %open ),
    'each reason and open name is in the header'
);
done_testing;

1;
