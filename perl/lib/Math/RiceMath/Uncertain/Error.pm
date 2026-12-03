package Math::RiceMath::Uncertain::Error;
use strict;
use warnings;
use overload '""' => 'message', fallback => 1;
my %messages = (
    InvalidStdDev => 'standard deviation must be nonnegative and not NaN',
    DimensionMismatch => 'covariance dimensions do not match nominal values',
    NonFiniteCovariance => 'covariance entries must be finite',
    NotSymmetric => 'covariance matrix is not symmetric',
    NotPositiveSemidefinite => 'covariance matrix is not positive semidefinite',
    VarIdExhausted => 'independent input identities exhausted',
);
sub new {
    my ($class, $kind) = @_;
    $kind //= (split /::/x, $class)[-1];
    return bless {kind => $kind, message => $messages{$kind}}, $class;
}
sub kind { return $_[0]->{kind} }
sub message { return $_[0]->{message} }
sub throw { my ($class, @args) = @_; die $class->new(@args) }
# Each unit Rust variant has its own catchable class and no payload fields.
package Math::RiceMath::Uncertain::UncertainError;
our @ISA = ('Math::RiceMath::Uncertain::Error');
package Math::RiceMath::Uncertain::Error::InvalidStdDev;
our @ISA = ('Math::RiceMath::Uncertain::UncertainError');
package Math::RiceMath::Uncertain::Error::DimensionMismatch;
our @ISA = ('Math::RiceMath::Uncertain::UncertainError');
package Math::RiceMath::Uncertain::Error::NonFiniteCovariance;
our @ISA = ('Math::RiceMath::Uncertain::UncertainError');
package Math::RiceMath::Uncertain::Error::NotSymmetric;
our @ISA = ('Math::RiceMath::Uncertain::UncertainError');
package Math::RiceMath::Uncertain::Error::NotPositiveSemidefinite;
our @ISA = ('Math::RiceMath::Uncertain::UncertainError');
package Math::RiceMath::Uncertain::Error::VarIdExhausted;
our @ISA = ('Math::RiceMath::Uncertain::UncertainError');
1;
__END__
=head1 NAME

Math::RiceMath::Uncertain::Error - typed Rust uncertainty errors

=head1 DESCRIPTION

C<new(kind)> constructs an error; variant subclasses infer their kind.
C<kind> and C<message> return the Rust variant and Display text. C<throw>
throws an object. Stringification returns C<message>. All six unit variants
inherit through C<Math::RiceMath::Uncertain::UncertainError>.

=cut
