package Math::RiceMath::Uncertain;
use strict;
use warnings;
use Exporter 'import';
our $VERSION = '0.1.0';
use Math::RiceMath::Uncertain::Error;
use Math::RiceMath::Uncertain::Uncertain
    qw(covariance correlation covariance_matrix correlated_values erf erfc gamma);
use Math::RiceMath::Uncertain::Mc qw(monte_carlo);
our @EXPORT_OK
    = qw(McResult monte_carlo VarId Uncertain UncertainError covariance correlation covariance_matrix correlated_values erf erfc gamma);
sub McResult       { return 'Math::RiceMath::Uncertain::McResult' }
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

C<monte_carlo(inputs, f, samples, seed)> propagates correlated normal draws.
C<f> receives an array reference. C<McResult> names the summary class;
C<new(%fields)> stores C<samples>, C<mean>, C<std_dev>, C<low>, C<high>.
C<agrees_with(linear, rel_tol)> compares sample and linear standard deviations.

Core-only pure Perl. C<VarId>, C<Uncertain>, C<UncertainError> name classes.
C<new(nominal,std_dev)> creates an input; C<exact(value)> a constant. Accessors:
C<nominal>, C<derivatives>, C<std_dev>, C<variance>. Fields: C<nominal>, sorted
C<derivatives> pairs, parallel C<std_devs>; C<VarId-E<gt>new> allocates unsigned C<value>.
C<covariance(a,b)> sums shared variance; C<correlation(a,b)> normalizes it (NaN at zero).
C<covariance_matrix(values)> returns all pairs; C<correlated_values(nominals,cov)>
factors finite symmetric positive semidefinite matrices. C<erf(value)>, C<erfc(value)>,
C<gamma(value)> propagate slopes (NaN if undefined). Errors: C<new(kind)>, C<kind>,
C<message>, C<throw>; subclasses infer their kind and stringify to Rust Display text.

=head1 LICENSE

MIT OR Apache-2.0

=cut
