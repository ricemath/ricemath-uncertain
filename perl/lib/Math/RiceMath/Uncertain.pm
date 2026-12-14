package Math::RiceMath::Uncertain;
use strict;
use warnings;
use Exporter 'import';
our $VERSION = 'v0.1.1';
use Math::RiceMath::Uncertain::Error;
use Math::RiceMath::Uncertain::Uncertain
    qw(covariance correlation covariance_matrix correlated_values erf erfc gamma);
use Math::RiceMath::Uncertain::Mc    qw(monte_carlo);
use Math::RiceMath::Uncertain::Fixed ();
our @EXPORT_OK
    = qw(UncertainN McResult monte_carlo VarId Uncertain UncertainError covariance correlation covariance_matrix correlated_values erf erfc gamma);
sub UncertainN     { return 'Math::RiceMath::Uncertain::UncertainN' }
sub McResult       { return 'Math::RiceMath::Uncertain::McResult' }
sub VarId          { return 'Math::RiceMath::Uncertain::VarId' }
sub Uncertain      { return 'Math::RiceMath::Uncertain::Uncertain' }
sub UncertainError { return 'Math::RiceMath::Uncertain::UncertainError' }
1;
__END__

=head1 NAME

Math::RiceMath::Uncertain - calculate with measured values and their uncertainties

=head1 VERSION

Version v0.1.1.

=head1 SYNOPSIS

    use strict;
    use warnings;
    use Math::RiceMath::Uncertain qw(Uncertain covariance correlation);

    my $x = Uncertain()->new( 2, 0.5 );
    printf "x: %.1f +- %.1f\n", $x->nominal(), $x->std_dev();
    printf "covariance: %.2f\n", covariance( $x, $x );
    printf "correlation: %.1f\n", correlation( $x, $x );

This prints:

    x: 2.0 +- 0.5
    covariance: 0.25
    correlation: 1.0

=head1 DESCRIPTION

This library calculates with measured values and their standard deviations.
It carries uncertainty through formulas with first-order derivatives.
Values made from the same inputs keep their covariance.
A Monte Carlo calculation can check the linear result for a nonlinear formula.

The distribution is pure Perl. It has no non-core runtime dependencies.
C<Uncertain> tracks independent input identities.
C<UncertainN> uses a fixed list of indexed inputs.
Both use Perl native floating point.

=head1 INSTALLATION

Use Perl 5.20 or newer. Install the distribution with:

    cpanm Math::RiceMath::Uncertain

For a repository checkout, put C<perl/lib> on the module path:

    perl -Iperl/lib script.pl

=head1 EXPORTS

Nothing is exported by default. Select names from C<@EXPORT_OK>:

    use Math::RiceMath::Uncertain qw(Uncertain covariance);

The available names are C<UncertainN>, C<McResult>, C<monte_carlo>, C<VarId>,
C<Uncertain>, C<UncertainError>, C<covariance>, C<correlation>,
C<covariance_matrix>, C<correlated_values>, C<erf>, C<erfc>, and C<gamma>.
Class name functions take no arguments and return a class name string.
They do not throw errors. Their constructors can fail as specified below.

=head1 FUNCTIONS

Examples in this section assume that the names they use were imported.
Use consistent units. Standard deviations have the units of their values.

=head2 Uncertain

C<Uncertain()> returns C<Math::RiceMath::Uncertain::Uncertain>.
Use this class for a measured value with independent input identity.

C<Uncertain()->new($nominal, $std_dev)> returns an object.
The nominal can be any number, including infinity or NaN.
The standard deviation must be nonnegative and not NaN. Infinity is accepted.
A bad deviation throws C<InvalidStdDev>. Identity exhaustion throws C<VarIdExhausted>.
Each call creates a new independent input, even with the same numbers.

C<Uncertain()->exact($value)> returns a constant with zero uncertainty.
It accepts any number and throws no library error.
C<nominal()>, C<std_dev()>, and C<variance()> return numbers.
C<derivatives()> returns an array reference of C<[$var_id, $slope]> pairs.
The stored fields are C<nominal>, C<derivatives>, and parallel C<std_devs>.

    my $x = Uncertain()->new( 4.00, 0.02 );
    my $k = Uncertain()->exact(2.54);
    printf "%.2f +- %.2f\n", $x->nominal(), $x->std_dev();

=head2 UncertainN

C<UncertainN()> returns C<Math::RiceMath::Uncertain::UncertainN>.
Use this class for a fixed number of indexed inputs.
C<input($n, $index, $nominal, $std_dev)> returns an object.
Use a nonnegative integer basis size C<$n> and an integer index from 0 to C<$n - 1>.
The nominal can be any number.
The deviation must be nonnegative and not NaN.
An invalid index or deviation returns undef.
Reuse an index only for the same input and deviation.

C<exact($n, $value)> returns a constant on that basis.
C<correlated($nominals, $cov)> takes the arrays described in L</correlated_values>.
It returns an array reference of fixed-size values, or undef for an invalid matrix.
These constructors do not throw library errors.
C<new(%fields)> copies C<nominal>, dense C<derivatives>, and C<std_devs> arrays.
C<nominal>, C<derivatives>, C<std_dev>, and C<variance> read a value.
C<covariance($other)> and C<correlation($other)> compare values on the same basis.
Zero spread gives NaN correlation.

C<add>, C<sub>, C<mul>, and C<div> accept a scalar or a value on the same basis.
C<neg> changes the sign.
C<exp>, C<exp2>, C<exp_m1>, C<ln>, C<ln_1p>, C<log10>, C<log2>, C<sqrt>,
C<cbrt>, C<sin>, C<cos>, C<tan>, C<asin>, C<acos>, C<atan>, C<sinh>, C<cosh>,
C<tanh>, C<asinh>, C<acosh>, C<atanh>, C<abs>, C<erf>, C<erfc>, and C<gamma>
return values with propagated derivatives.
C<log($base)>, C<powi($integer)>, and C<powf($exponent)> take scalars.
C<pow($other)>, C<atan2($other)>, and C<hypot($other)> propagate both inputs.
Use radians for angles and dimensionless inputs for logarithms and exponentials.
Use real domains for these functions. Undefined active slopes give NaN uncertainty.
An exact value keeps zero uncertainty.

    my $p = UncertainN()->input( 2, 0, 3, 0.1 );
    my $q = UncertainN()->input( 2, 1, 4, 0.2 );
    my $h = $p->hypot($q);
    printf "%.1f +- %.4f\n", $h->nominal(), $h->std_dev();

=head2 VarId

C<VarId()> returns C<Math::RiceMath::Uncertain::VarId>.
C<VarId()->new()> takes no arguments and returns an independent input identity.
Its C<value> field holds the unsigned integer identity as a decimal string.
Allocation throws C<VarIdExhausted> when the identity counter is exhausted.
An ordinary calculation obtains identities through C<Uncertain()->new>.

    my $id = VarId()->new();
    print $id->{value}, "\n";

=head2 UncertainError

C<UncertainError()> returns C<Math::RiceMath::Uncertain::UncertainError>.
Use it to test the base class of a caught error.
C<new($kind)> returns an error object for one of the kinds in L</ERRORS>.
C<kind()> and C<message()> return strings. C<throw($kind)> throws the object.
The fields are C<kind> and C<message>. Construction does not throw a library error.

    eval { Uncertain()->new( 1, -1 ); 1 } or do {
        my $err = $@;
        if ( ref $err && $err->isa( UncertainError() ) ) {
            print $err->kind(), ": ", $err->message(), "\n";
        }
    };

=head2 covariance

C<covariance($a, $b)> returns how much two C<Uncertain> values move together.
Both arguments must be C<Uncertain> objects. There are no further domain limits.
The result is a number in the units of C<$a> times the units of C<$b>.
It sums contributions from shared inputs. Independent inputs give zero.
NaN contributions can give NaN. It throws no library error for valid objects.

    my $x = Uncertain()->new( 2, 0.5 );
    printf "%.2f\n", covariance( $x, $x );

=head2 correlation

C<correlation($a, $b)> returns the scaled covariance of two C<Uncertain> objects.
There are no further domain limits.
The result is a dimensionless number from -1 to 1 for finite valid spreads.
A value with zero uncertainty gives NaN. NaN contributions can give NaN.
It throws no library error for valid objects.

    my $x = Uncertain()->new( 2, 0.5 );
    printf "%.1f\n", correlation( $x, $x );

=head2 covariance_matrix

C<covariance_matrix($values)> calculates the covariance of every pair.
The input is an array reference of C<Uncertain> objects. It can be empty.
The result is an array reference of rows, with one row and column per value.
Each entry has the product of the corresponding units.
It throws no library error for valid objects.

    my $x = Uncertain()->new( 2, 0.5 );
    my $y = Uncertain()->new( 1, 0.1 );
    my $m = covariance_matrix( [ $x, $y ] );
    printf "%.2f %.2f\n", @{ $m->[0] };

=head2 correlated_values

C<correlated_values($nominals, $cov)> makes measured values from a covariance table.
C<$nominals> is an array reference of numbers. It can be empty.
C<$cov> is an array reference of rows. Its width and height must equal the number
of nominals. Entries must be finite. The matrix must be symmetric and positive
semidefinite. The implementation uses a tolerance of C<1e-12> times the largest
absolute matrix entry for symmetry and negative residuals.

The result is an array reference of C<Uncertain> objects, one for each nominal.
The covariance entries have the product of the corresponding value units.
It throws C<DimensionMismatch>, C<NonFiniteCovariance>, C<NotSymmetric>, or
C<NotPositiveSemidefinite> for an invalid matrix. It can throw C<VarIdExhausted>.

    my $v = correlated_values( [ 1, 2 ], [ [ 0.04, 0.01 ], [ 0.01, 0.09 ] ] );
    printf "%.2f %.2f\n", $v->[0]->std_dev(), $v->[1]->std_dev();

=head2 erf

C<erf($value)> calculates the error function and carries its uncertainty.
The input is a dimensionless C<Uncertain> object with any real nominal.
The result is an C<Uncertain> object.
It throws no library error. NaN inputs can give NaN results or uncertainty.

    my $r = erf( Uncertain()->new( 2, 0.5 ) );
    printf "%.4f +- %.4f\n", $r->nominal(), $r->std_dev();

=head2 erfc

C<erfc($value)> calculates one minus the error function and carries its uncertainty.
The input is a dimensionless C<Uncertain> object with any real nominal.
The result is an C<Uncertain> object.
It throws no library error. NaN inputs can give NaN results or uncertainty.

    my $r = erfc( Uncertain()->new( 2, 0.5 ) );
    printf "%.4f +- %.4f\n", $r->nominal(), $r->std_dev();

=head2 gamma

C<gamma($value)> extends the factorial to real numbers and carries uncertainty.
The input is a dimensionless C<Uncertain> object.
Its nominal must not be zero or a negative whole number for a finite defined value.
The result is an C<Uncertain> object.
It throws no library error. Outside the domain, results can be NaN or infinite.
An undefined active derivative gives NaN uncertainty.

    my $r = gamma( Uncertain()->new( 2, 0.5 ) );
    printf "%.4f +- %.4f\n", $r->nominal(), $r->std_dev();

=head2 monte_carlo

C<monte_carlo($inputs, $f, $samples, $seed)> tries normal draws through a formula.
C<$inputs> is an array reference of C<Uncertain> objects. It can be empty.
C<$f> is a code reference. It takes an array reference of plain numbers and returns
one number. C<$samples> is a nonnegative integer. Use at least 2 for a sample spread.
C<$seed> is an unsigned 64-bit integer. This function requires 64-bit Perl integers.
The same seed gives the same stream. Input correlations are preserved.

It returns a C<McResult> object. Fields are C<samples>, C<mean>, C<std_dev>, C<low>,
and C<high>. The last two fields are nearest-rank 2.5 and 97.5 percent quantiles.
The spread uses divisor C<samples - 1>.
Zero samples or covariance that cannot be factored give NaN summary fields.
In these cases, the callback is not called. One sample gives NaN spread.
It throws no library error itself. Callback exceptions propagate unchanged.

    my $x = Uncertain()->new( 2, 0.5 );
    my $mc = monte_carlo( [$x], sub { 2 * $_[0][0] }, 1000, 7 );
    printf "samples=%d mean=%.1f\n", $mc->{samples}, $mc->{mean};

=head2 McResult

C<McResult()> returns C<Math::RiceMath::Uncertain::McResult>.
C<McResult()->new(%fields)> returns a hash-based summary object.
It stores the supplied fields without validation and throws no library error.
Use the numeric fields C<samples>, C<mean>, C<std_dev>, C<low>, and C<high>.
Normally, obtain this object from C<monte_carlo>.

C<$mc-E<gt>agrees_with($linear, $rel_tol)> compares standard deviations only.
C<$linear> must be an C<Uncertain> object. Use a nonnegative numeric tolerance.
It returns true when the absolute spread difference is at most
C<$rel_tol * $mc-E<gt>{std_dev}>. Otherwise, it returns false.
NaN gives false. This method throws no library error for valid arguments.

    my $mc = McResult()->new( samples => 3, mean => 0, std_dev => 2, low => -2, high => 2 );
    print $mc->agrees_with( Uncertain()->new( 0, 2 ), 0.5 ) ? "yes\n" : "no\n";

=head1 ERRORS

Catch exceptions with C<eval>. Every library error inherits from the base class
returned by C<UncertainError()>, and from C<Math::RiceMath::Uncertain::Error>.
Each has C<kind> and C<message> fields and matching accessor methods.
String conversion returns the message.
C<new($kind)> constructs a base error. Subclasses infer the kind when omitted.
C<throw(@args)> constructs and throws an error object.

The subclasses are:

=over 4

=item C<Math::RiceMath::Uncertain::Error::InvalidStdDev>

C<Uncertain-E<gt>new> received a negative or NaN standard deviation.

=item C<Math::RiceMath::Uncertain::Error::DimensionMismatch>

C<correlated_values> received a covariance table with the wrong dimensions.

=item C<Math::RiceMath::Uncertain::Error::NonFiniteCovariance>

A covariance entry is infinity or NaN.

=item C<Math::RiceMath::Uncertain::Error::NotSymmetric>

The covariance table is not symmetric within the matrix tolerance.

=item C<Math::RiceMath::Uncertain::Error::NotPositiveSemidefinite>

The covariance factorization has a negative residual beyond tolerance,
an inconsistent zero pivot, or a non-finite intermediate result.

=item C<Math::RiceMath::Uncertain::Error::VarIdExhausted>

C<VarId-E<gt>new> cannot allocate another input identity.
C<Uncertain-E<gt>new> and C<correlated_values> can also throw it.

=back

The four matrix errors above are thrown by C<correlated_values>.
C<UncertainN> returns undef for invalid constructors.
C<monte_carlo> returns NaN fields when covariance cannot be factored.

=head1 NUMBER TYPES AND ACCURACY

Calculations use Perl native floating point, corresponding to 64-bit C<f64>
on the supported Perl configuration. There is no separate single precision form.
C<UncertainN> uses the same numeric type.
C<exact> means zero input uncertainty. It does not promise exact integer arithmetic.
Numeric strings use Perl's normal numeric conversion. They do not provide
arbitrary precision for measurement calculations.
Input identities are decimal strings allocated with the core C<Math::BigInt> module.
Monte Carlo seeds use unsigned 64-bit integers. Preserve the integer digits;
a floating point conversion can lose low bits of a large seed.

The tests replay the Rust reference rows and compare results at their stated
tolerances. The Perl port follows the same calculation steps.
The Monte Carlo generator gives the same integer stream as Rust.
Host transcendental functions can differ slightly from Rust C<libm> results.
First-order propagation is a linear approximation near the input.
Use Monte Carlo to check a formula that is nonlinear over the input spread.

=head1 SEE ALSO

L<Math::RiceMath::Uncertain::Uncertain>,
L<Math::RiceMath::Uncertain::Fixed>, L<Math::RiceMath::Uncertain::Mc>,
L<Math::RiceMath::Uncertain::Error>, L<Math::RiceMath>.

L<Perl guide|https://github.com/ricemath/ricemath-uncertain/blob/HEAD/docs/perl.md>
and L<RiceMath|https://ricemath.com/>.

=head1 SUPPORT

Report a fault or ask a question on the
L<issue tracker|https://github.com/ricemath/ricemath-uncertain/issues>.
See the L<MetaCPAN page|https://metacpan.org/pod/Math::RiceMath::Uncertain>.

=head1 AUTHOR

Kevin J. Rice E<lt>info@ricemath.comE<gt>

=head1 COPYRIGHT AND LICENSE

Copyright (c) 2026 Kevin J. Rice.

Licensed under MIT OR Apache-2.0, at your option. See the distribution's LICENSE file.

L<https://justanyone.com> is the author's home page.

=cut
