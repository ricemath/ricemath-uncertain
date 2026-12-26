package Math::RiceMath::Uncertain::Error;
use strict;
use warnings;
use Carp qw(croak);
use overload '""' => 'message', fallback => 1;
my %messages = (
    InvalidStdDev              => 'standard deviation must be nonnegative and not NaN',
    DimensionMismatch          => 'covariance dimensions do not match nominal values',
    NonFiniteCovariance        => 'covariance entries must be finite',
    NotSymmetric               => 'covariance matrix is not symmetric',
    NotPositiveSemidefinite    => 'covariance matrix is not positive semidefinite',
    VarIdExhausted             => 'independent input identities exhausted',
    FitTooFewPoints            => 'fewer points than parameters',
    FitNonFinite               => 'a value is not finite',
    FitInvalidUncertainty      => 'invalid standard deviation or correlation',
    FitSingular                => 'the normal equations are singular',
    FitNotPositiveDefinite     => 'the data covariance is not positive definite',
    FitNoDegreesOfFreedom      => 'no degrees of freedom to scale by',
    FitNoConvergence           => 'the iteration did not converge',
    CombineEmpty               => 'no values to combine',
    CombineNonFinite           => 'a value is not finite',
    CombineInvalidUncertainty  => 'invalid uncertainty, correlation or limit',
    CombineNotPositiveDefinite => 'the covariance matrix is not positive definite',
    RatioNonFinite             => 'a value of the ratio interval is not finite',
    RatioNegativeStdDev        => 'a standard deviation of the ratio interval is negative',
    RatioInvalidCorrelation    => 'the correlation must be from -1 to 1',
    RatioInvalidFactor         => 'the factor k must be above 0',
    RatioZeroDenominator       => 'the denominator and its standard deviation are both 0',
);

sub new {
    my ( $class, $kind ) = @_;
    $kind //= ( split /::/x, $class )[-1];
    return bless { kind => $kind, message => $messages{$kind} }, $class;
}
sub kind    { my ($self) = @_; return $self->{kind} }
sub message { my ($self) = @_; return $self->{message} }
sub throw   { my ( $class, @args ) = @_; croak $class->new(@args) }

@Math::RiceMath::Uncertain::UncertainError::ISA = (__PACKAGE__);

for my $kind ( keys %messages ) {
    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Set only the known variant inheritance slots.
    no strict 'refs';
    @{"Math::RiceMath::Uncertain::Error::${kind}::ISA"}
        = ('Math::RiceMath::Uncertain::UncertainError');
}
1;

=head1 NAME

Math::RiceMath::Uncertain::Error - error objects for uncertainty calculations

=head1 SYNOPSIS

    use Math::RiceMath::Uncertain qw(UncertainError);
    my $err = UncertainError()->new('InvalidStdDev');

=head1 DESCRIPTION

Defines library error objects. See L<Math::RiceMath::Uncertain/ERRORS> for fields and causes.

=head1 AUTHOR

Kevin J. Rice E<lt>info@ricemath.comE<gt>

=head1 LICENSE

Copyright (c) 2026 Kevin J. Rice. MIT OR Apache-2.0

=cut
