package Math::RiceMath::Uncertain::Error;
use strict;
use warnings;
use Carp qw(croak);
## no critic (Modules::ProhibitMultiplePackages) -- Variant classes share their Rust module file.
use overload '""' => 'message', fallback => 1;
my %messages = (
    InvalidStdDev           => 'standard deviation must be nonnegative and not NaN',
    DimensionMismatch       => 'covariance dimensions do not match nominal values',
    NonFiniteCovariance     => 'covariance entries must be finite',
    NotSymmetric            => 'covariance matrix is not symmetric',
    NotPositiveSemidefinite => 'covariance matrix is not positive semidefinite',
    VarIdExhausted          => 'independent input identities exhausted',
);

sub new {
    my ( $class, $kind ) = @_;
    $kind //= ( split /::/x, $class )[-1];
    return bless { kind => $kind, message => $messages{$kind} }, $class;
}
sub kind    { my ($self) = @_; return $self->{kind} }
sub message { my ($self) = @_; return $self->{message} }
sub throw   { my ( $class, @args ) = @_; croak $class->new(@args) }

package Math::RiceMath::Uncertain::UncertainError;
use parent -norequire, 'Math::RiceMath::Uncertain::Error';

package Math::RiceMath::Uncertain::Error;

# Install the six unit-variant subclasses without separate module files.
for my $kind ( keys %messages ) {
    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Set only the known variant inheritance slots.
    no strict 'refs';
    @{"Math::RiceMath::Uncertain::Error::${kind}::ISA"}
        = ('Math::RiceMath::Uncertain::UncertainError');
}
1;
__END__
=head1 NAME

Math::RiceMath::Uncertain::Error - typed Rust uncertainty errors

=head1 DESCRIPTION

C<new(kind)> constructs an error; each Rust unit-variant subclass infers its kind.
C<kind> and C<message> expose the variant and Rust Display text; C<throw> throws
an object and stringification returns its message. All six variants inherit
through C<Math::RiceMath::Uncertain::UncertainError>.

=cut
