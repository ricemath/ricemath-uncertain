package Fixture;
use strict;
use warnings;
use Exporter 'import';
use Carp qw(croak);
use POSIX ();
our @EXPORT_OK = qw(rows number close_enough);
sub number {
    my ($v) = @_;
    return undef if !defined($v) || $v eq '-';
    return POSIX::nan() if lc($v) eq 'nan';
    return -POSIX::HUGE_VAL() if lc($v) eq '-inf';
    return POSIX::HUGE_VAL() if lc($v) eq 'inf';
    return 0 + $v;
}
sub rows {
    my ($path) = @_;
    open my $fh, '<', $path or croak "cannot open $path: $!";
    my (@columns, @out);
    while (my $line = <$fh>) {
        next if $line =~ /\A\#/x;
        chomp $line;
        my @fields = split /\t/x, $line, -1;
        if (!@columns) { @columns = @fields; next }
        my %row;
        @row{@columns} = map { $_ eq '-' ? undef : $_ } @fields;
        push @out, \%row;
    }
    close $fh;
    return \@out;
}
sub close_enough {
    my ($a, $b, $scale, $tolerance) = @_;
    $b = number($b);
    return POSIX::isnan($a) if POSIX::isnan($b);
    return $a == $b if !POSIX::isfinite($b);
    $scale //= abs($b) > 1 ? abs($b) : 1;
    # docs/core-spec.md, analytic and matrix round-trip tolerance.
    $tolerance //= 1e-12;
    return abs($a - $b) <= $tolerance * $scale;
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
