package Fixture;
use strict;
use warnings;
use Exporter 'import';
use Carp           qw(croak);
use POSIX          ();
use File::Basename qw(dirname);
my $spec_path = dirname(__FILE__) . '/../../../docs/core-spec.md';
open my $spec_fh, '<', $spec_path or croak "cannot open $spec_path: $!";
my @spec_lines = <$spec_fh>;
close $spec_fh;
my ($core_tolerance) = join( '', @spec_lines ) =~ /relative \s+ tolerance \s+ (\S+)/x;
our @EXPORT_OK = qw(rows number close_enough);

sub number {
    my ($v) = @_;
    return                    if !defined($v) || $v eq '-';
    return POSIX::nan()       if lc($v) eq 'nan';
    return -POSIX::HUGE_VAL() if lc($v) eq '-inf';
    return POSIX::HUGE_VAL()  if lc($v) eq 'inf' || lc($v) eq '+inf';
    return 0 + $v;
}

sub rows {
    my ($path) = @_;
    open my $fh, '<', $path or croak "cannot open $path: $!";
    my @lines = <$fh>;
    close $fh;
    my ( @columns, @out );
    for my $line (@lines) {
        next if $line =~ /\A\#/x;
        chomp $line;
        my @fields = split /\t/x, $line, -1;
        if ( !@columns ) { @columns = @fields; next }
        my %row;
        @row{@columns} = map { /\A(?:nan|[+-]?inf|-)\z/ix ? number($_) : $_ } @fields;
        push @out, \%row;
    }
    return \@out;
}

sub close_enough {
    my ( $actual, $expected, $scale, $tolerance ) = @_;
    $expected = number($expected);
    return POSIX::isnan($actual) if POSIX::isnan($expected);
    return $actual == $expected  if !POSIX::isfinite($expected);
    $scale //= abs($expected) > 1 ? abs($expected) : 1;

    # docs/core-spec.md, analytic and matrix round-trip tolerance.
    $tolerance //= $core_tolerance;
    return abs( $actual - $expected ) <= $tolerance * $scale;
}
1;
__END__
=head1 NAME

Fixture - tabular oracle reader and numeric comparisons

=head1 DESCRIPTION

C<rows(path)> skips comment lines, reads tab-separated headers and returns
hash references; a dash means undef. C<number(text)> parses nan and signed inf.
C<close_enough(actual, expected, scale, tolerance)> checks the core-spec bound;
pass fixture header tolerances and a relative scale for math oracle rows.

=cut
