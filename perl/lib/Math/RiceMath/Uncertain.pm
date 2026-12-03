package Math::RiceMath::Uncertain;

use strict;
use warnings;

use Exporter 'import';

our $VERSION = '0.1.0';
use Math::RiceMath::Uncertain::Error;
use Math::RiceMath::Uncertain::Uncertain;
our @EXPORT_OK
    = qw(VarId Uncertain UncertainError covariance correlation covariance_matrix correlated_values erf erfc gamma);
sub VarId          { return 'Math::RiceMath::Uncertain::VarId' }
sub Uncertain      { return 'Math::RiceMath::Uncertain::Uncertain' }
sub UncertainError { return 'Math::RiceMath::Uncertain::UncertainError' }
sub covariance  { my @args = @_; return Math::RiceMath::Uncertain::Uncertain::covariance(@args) }
sub correlation { my @args = @_; return Math::RiceMath::Uncertain::Uncertain::correlation(@args) }

sub covariance_matrix {
    my @args = @_;
    return Math::RiceMath::Uncertain::Uncertain::covariance_matrix(@args);
}

sub correlated_values {
    my @args = @_;
    return Math::RiceMath::Uncertain::Uncertain::correlated_values(@args);
}
sub erf   { my @args = @_; return Math::RiceMath::Uncertain::Uncertain::erf(@args) }
sub erfc  { my @args = @_; return Math::RiceMath::Uncertain::Uncertain::erfc(@args) }
sub gamma { my @args = @_; return Math::RiceMath::Uncertain::Uncertain::gamma(@args) }

1;

__END__

=head1 NAME

Math::RiceMath::Uncertain - pure-Perl port of the ricemath uncertain crate

=head1 SYNOPSIS

    use Math::RiceMath::Uncertain ();
    print $Math::RiceMath::Uncertain::VERSION, "\n";

=head1 DESCRIPTION

This module is a pure-Perl port with no runtime dependency outside the Perl
core. Optional exports C<VarId>, C<Uncertain> and C<UncertainError> return
class names. C<covariance(a,b)> returns shared variance contributions;
C<correlation(a,b)> returns their normalized coefficient (NaN at zero deviation).
C<covariance_matrix(values)> returns all pair covariances.
C<correlated_values(nominals,cov)> creates correlated inputs by Cholesky.
C<erf(value)>, C<erfc(value)> and C<gamma(value)> propagate special functions.
See L<Math::RiceMath::Uncertain::Uncertain> and
L<Math::RiceMath::Uncertain::Error> for constructors and typed errors.

=head1 LICENSE

MIT OR Apache-2.0

=cut
