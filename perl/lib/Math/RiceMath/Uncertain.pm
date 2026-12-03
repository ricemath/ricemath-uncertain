package Math::RiceMath::Uncertain;
use strict;
use warnings;
use Exporter 'import';
our $VERSION = '0.1.0';
use Math::RiceMath::Uncertain::Error;
use Math::RiceMath::Uncertain::Uncertain
    qw(covariance correlation covariance_matrix correlated_values erf erfc gamma);
our @EXPORT_OK
    = qw(VarId Uncertain UncertainError covariance correlation covariance_matrix correlated_values erf erfc gamma);
sub VarId          { return 'Math::RiceMath::Uncertain::VarId' }
sub Uncertain      { return 'Math::RiceMath::Uncertain::Uncertain' }
sub UncertainError { return 'Math::RiceMath::Uncertain::UncertainError' }
1;
__END__

=head1 NAME

Math::RiceMath::Uncertain - pure-Perl port of the ricemath uncertain crate

=head1 SYNOPSIS

    use Math::RiceMath::Uncertain ();
    print $Math::RiceMath::Uncertain::VERSION, "\n";

=head1 DESCRIPTION

Core-only pure Perl. Optional exports C<VarId>, C<Uncertain>, C<UncertainError>
return class names. C<Uncertain-E<gt>new(nominal,std_dev)> creates an independent
input; C<exact(value)> creates a constant. Accessors C<nominal>, C<derivatives>,
C<std_dev>, C<variance> inspect values. Fields: C<nominal>, sorted C<derivatives>
pairs, parallel C<std_devs>; C<VarId-E<gt>new> allocates an exact unsigned C<value>.
C<covariance(a,b)> sums shared variance; C<correlation(a,b)> normalizes it (NaN
at zero deviation). C<covariance_matrix(values)> returns all pair covariances.
C<correlated_values(nominals,cov)> factors a finite symmetric positive semidefinite
matrix, accepting singular inputs. C<erf(value)>, C<erfc(value)>, C<gamma(value)>
propagate analytic slopes; undefined slopes yield NaN uncertainty.
C<Error-E<gt>new(kind)>, C<kind>, C<message>, C<throw> construct, inspect and throw
Rust variants; subclasses infer their kind and stringify to the Rust Display text.

=head1 LICENSE

MIT OR Apache-2.0

=cut
