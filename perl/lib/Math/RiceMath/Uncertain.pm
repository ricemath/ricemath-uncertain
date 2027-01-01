package Math::RiceMath::Uncertain;
use strict;
use warnings;
use Exporter 'import';
our $VERSION = 'v0.1.2';
use Math::RiceMath::Uncertain::Error;
use Math::RiceMath::Uncertain::Uncertain
    qw(covariance correlation covariance_matrix correlated_values erf erfc gamma);
use Math::RiceMath::Uncertain::Mc qw(monte_carlo);
use Math::RiceMath::Uncertain::Fit
    qw(fit_line_weighted fit_line_york fit_polynomial fit_linear_model fit_gls line_predict fit_parameters);
use Math::RiceMath::Uncertain::Line
    qw(fit_line_bces line_chi2 line_ln_likelihood fit_line_scatter line_scatter_at_chi2 fit_line_scatter_ml fit_line_bayes);
use Math::RiceMath::Uncertain::Combine
    qw(weighted_mean weighted_mean_scaled weighted_mean_correlated weights_of_mean agrees_within weighted_mean_of);
use Math::RiceMath::Uncertain::Ratio qw(ratio_interval ratio_interval_of);
use Math::RiceMath::Uncertain::Fixed ();
use Math::RiceMath::Uncertain::Text  qw(format_uncertain parse_uncertain);
our @EXPORT_OK
    = qw(UncertainN McResult monte_carlo VarId Uncertain UncertainError covariance correlation covariance_matrix correlated_values erf erfc gamma
    fit_line_weighted fit_line_york fit_polynomial fit_linear_model fit_gls line_predict fit_parameters
    fit_line_bces line_chi2 line_ln_likelihood fit_line_scatter line_scatter_at_chi2 fit_line_scatter_ml fit_line_bayes
    weighted_mean weighted_mean_scaled weighted_mean_correlated weights_of_mean agrees_within weighted_mean_of
    ratio_interval ratio_interval_of format_uncertain parse_uncertain);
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

Version v0.1.2.

=head1 SYNOPSIS

    use strict;
    use warnings;
    use Math::RiceMath::Uncertain qw(Uncertain covariance correlation);

    my $x = Uncertain()->new( 2, 0.5 );
    printf "x: %.1f +- %.1f\n", $x->nominal(), $x->std_dev();
    printf "covariance: %.2f\n", covariance( $x, $x );
    printf "correlation: %.1f\n", correlation( $x, $x );

=head1 DESCRIPTION

This pure-Perl library propagates measurement uncertainty with first-order derivatives.
Values from shared inputs keep their covariance. Monte Carlo can check nonlinear formulas.
There are no non-core runtime dependencies. Values use Perl native floating point.

=head1 INSTALLATION

Use Perl 5.20 or newer. Install the distribution with:

    cpanm Math::RiceMath::Uncertain

=head1 EXPORTS

Nothing is exported by default. Select names from C<@EXPORT_OK>:

    use Math::RiceMath::Uncertain qw(Uncertain covariance);

Class name functions take no arguments. They return class name strings without errors.

=head1 FUNCTIONS

Examples assume their names were imported. Use consistent units.

=head2 format_uncertain

C<format_uncertain($value, $uncertainty, $digits)> returns decimal text joined by
C<+/->, without a common exponent. Digits defaults to 2 and must be 1, 2 or 3.
Finite values and nonnegative finite uncertainty are required; invalid input croaks.

=head2 parse_uncertain

C<parse_uncertain($text, $implied_last_digit)> returns C<[$value, $uncertainty]>.
It accepts decimal numbers, C<+/-> pairs and parenthesis notation with an optional
common exponent. The optional flag assigns one last-place unit to plain numbers.
Malformed text, negative uncertainty and nonfinite numbers croak.

=head2 Uncertain

C<Uncertain()> returns C<Math::RiceMath::Uncertain::Uncertain>, the measured-value class.
C<new($nominal, $std_dev)> creates an independent object. The nominal can be any number.
The deviation must be nonnegative and not NaN; infinity is accepted.
Invalid deviations throw C<InvalidStdDev>. Exhausted identities throw C<VarIdExhausted>.

    my $x = Uncertain()->new( 4.00, 0.02 );

=head2 UncertainN

C<UncertainN()> returns C<Math::RiceMath::Uncertain::UncertainN>, the indexed-input class.
C<input($n, $index, $nominal, $std_dev)> returns an object or undef for invalid input.
Use an integer size C<$n E<gt>= 0> and an index from 0 to C<$n - 1>. Nominals can be any number.
Deviations must be nonnegative and not NaN. Reuse an index only for the same input and deviation.
No library errors are thrown by C<input>.

    my $p = UncertainN()->input( 2, 0, 3, 0.1 );

=head2 VarId

C<VarId()> returns C<Math::RiceMath::Uncertain::VarId>, the independent input identity class.
C<new()> takes no arguments. It returns an object with an unsigned decimal string C<value>.
It throws C<VarIdExhausted> when the counter is exhausted.

    my $id = VarId()->new();

=head2 UncertainError

C<UncertainError()> returns C<Math::RiceMath::Uncertain::UncertainError>, the error base class.
C<new($kind)> takes a kind from L</ERRORS> and returns an object without throwing a library error.
C<kind()> and C<message()> read string fields. C<throw($kind)> throws the object.

    my $err = UncertainError()->new('InvalidStdDev');

=head2 covariance

C<covariance($a, $b)> measures shared input contributions between two C<Uncertain> objects.
There are no further domain limits. It returns a number in the product of the value units.
Independent inputs give zero. NaN contributions can give NaN. Valid objects cause no library error.

    my $cov = covariance( Uncertain()->new( 2, 0.5 ), Uncertain()->new( 1, 0.1 ) );

=head2 correlation

C<correlation($a, $b)> returns scaled covariance for two C<Uncertain> objects.
There are no further domain limits. The result is dimensionless, from -1 to 1 for finite spreads.
Zero uncertainty or NaN contributions can give NaN. Valid objects cause no library error.

    my $x = Uncertain()->new( 2, 0.5 );
    my $rho = correlation( $x, $x );

=head2 covariance_matrix

C<covariance_matrix($values)> calculates every pair's covariance.
The input is an array reference of C<Uncertain> objects; it can be empty.
It returns an array reference of rows, with one row and column per value.
Entries have the product of the value units. Valid objects cause no library error.

    my $m = covariance_matrix( [ Uncertain()->new( 2, 0.5 ) ] );

=head2 correlated_values

C<correlated_values($nominals, $cov)> makes measured values from a covariance table.
Nominals are an array reference of numbers; it can be empty. Covariance is an array of rows.
Its dimensions must match the nominals. Entries must be finite, symmetric and positive semidefinite.
Symmetry and negative residuals use tolerance C<1e-12> times the largest absolute entry.
It returns an array reference of C<Uncertain> objects. Entries have the product of the value units.
Invalid matrices throw C<DimensionMismatch>, C<NonFiniteCovariance>, C<NotSymmetric>, or
C<NotPositiveSemidefinite>. Allocation can throw C<VarIdExhausted>.

    my $v = correlated_values( [ 1, 2 ], [ [ 0.04, 0.01 ], [ 0.01, 0.09 ] ] );

=head2 erf

C<erf($value)> calculates the error function with propagated uncertainty.
Input is a dimensionless C<Uncertain> object with any real nominal. Output is C<Uncertain>.
It throws no library error. NaN can give NaN results or uncertainty.

    my $r = erf( Uncertain()->new( 2, 0.5 ) );

=head2 erfc

C<erfc($value)> calculates one minus the error function with propagated uncertainty.
Input is a dimensionless C<Uncertain> object with any real nominal. Output is C<Uncertain>.
It throws no library error. NaN can give NaN results or uncertainty.

    my $r = erfc( Uncertain()->new( 2, 0.5 ) );

=head2 gamma

C<gamma($value)> extends the factorial to real numbers with propagated uncertainty.
Input is a dimensionless C<Uncertain> object. Output is C<Uncertain>.
For a finite defined value, the nominal must not be zero or a negative whole number.
It throws no library error. Outside the domain, results can be NaN or infinite.
Undefined active derivatives give NaN uncertainty.

    my $r = gamma( Uncertain()->new( 2, 0.5 ) );

=head2 monte_carlo

C<monte_carlo($inputs, $f, $samples, $seed)> tries normal draws through a formula.
Inputs are an array reference of C<Uncertain> objects; it can be empty. Correlations are preserved.
The callback takes an array reference of numbers and returns one number.
Use a nonnegative integer sample count and an unsigned 64-bit seed. Perl integers must be 64-bit.
The same seed gives the same stream. It returns a C<McResult> object.
Fields are C<samples>, C<mean>, C<std_dev>, C<low>, and C<high>.
The spread uses divisor C<samples - 1>; quantiles use nearest ranks 2.5 and 97.5 percent.
Zero samples or covariance that cannot be factored give NaN summary fields without callbacks.
One sample gives NaN spread. It throws no library error. Callback exceptions propagate unchanged.

    my $x = Uncertain()->new( 2, 0.5 );
    my $mc = monte_carlo( [$x], sub { 2 * $_[0][0] }, 1000, 7 );

=head2 McResult

C<McResult()> returns C<Math::RiceMath::Uncertain::McResult>, the summary class.
C<new(%fields)> returns a hash-based object. It stores supplied fields without validation.
It throws no library error. Normally, obtain it from C<monte_carlo>.

    my $mc = McResult()->new( samples => 3, mean => 0, std_dev => 2, low => -2, high => 2 );

=head2 fit_line_weighted

C<fit_line_weighted(\@x, \@y, \@sy, $scale)> fits a straight line through points that have y uncertainties.
Inputs: x, y, sy: array references of one length; scale: true to multiply the covariance by chi2 per degree of freedom.
Result: A hash reference with params ([intercept, slope]), cov (2 by 2 rows), chi2, dof and scale.
Errors: FitTooFewPoints, FitNonFinite, FitInvalidUncertainty, DimensionMismatch, FitNoDegreesOfFreedom.

    my @x = ( 0, 1, 2, 3, 4 );
    my @y = ( 0.1, 1.3, 1.9, 3.4, 3.8 );
    my @sy = (0.2) x 5;
    my $r = fit_line_weighted( \@x, \@y, \@sy );
    printf "%.4f %.4f %.4f\n", @{ $r->{params} }, $r->{chi2};

=head2 fit_line_york

C<fit_line_york(\@x, \@y, \@sx, \@sy, $rho, $scale)> fits a straight line when x and y both have uncertainties (York).
Inputs: x, y, sx, sy: array references of one length; rho: array reference of correlations or undef.
Result: A hash reference as for fit_line_weighted.
Errors: FitTooFewPoints, FitNonFinite, FitInvalidUncertainty, DimensionMismatch, FitSingular, FitNoConvergence.

    my @x = ( 0, 1, 2, 3, 4 );
    my @y = ( 0.1, 1.3, 1.9, 3.4, 3.8 );
    my @sy = (0.2) x 5;
    my @sx = (0.1) x 5;
    my $r = fit_line_york( \@x, \@y, \@sx, \@sy );
    printf "%.4f %.4f %.4f\n", @{ $r->{params} }, $r->{chi2};

=head2 fit_line_bces

C<fit_line_bces(\@x, \@y, \@sx, \@sy, $rho, $line)> BCES line fit: slope and intercept with errors in both variables and intrinsic scatter.
Inputs: x, y, sx, sy: array references of one length (3 points or more; sx and sy may be 0); rho: array reference of correlations or undef; line: 0 or "y_on_x", 1 or "x_on_y", 2 or "bisector", 3 or "orthogonal" (default 0).
Result: A hash reference with params ([intercept, slope]), cov (2 by 2 rows), mean_x, mean_y and intrinsic_variance.
Errors: FitTooFewPoints, FitNonFinite, FitInvalidUncertainty, DimensionMismatch, FitSingular.

    my @x = ( 0, 1, 2, 3, 4 );
    my @y = ( 0.1, 1.3, 1.9, 3.4, 3.8 );
    my @sx = (0.1) x 5;
    my @sy = (0.2) x 5;
    my $r = fit_line_bces( \@x, \@y, \@sx, \@sy, undef, "y_on_x" );
    printf "%.4f %.4f\n", @{ $r->{params} };

=head2 line_chi2

C<line_chi2(\@x, \@y, \@sx, \@sy, $rho, $params, $intrinsic_sd)> Gives the chi squared of a line with intrinsic scatter in y.
Inputs: x, y, sx, sy, rho: as for fit_line_york (sy above 0); params: [intercept, slope]; intrinsic_sd: the scatter, 0 or more.
Result: The chi squared as a number.
Errors: FitTooFewPoints, FitNonFinite, FitInvalidUncertainty, DimensionMismatch.

    my @x = ( 0, 1, 2, 3, 4 );
    my @y = ( 0.1, 1.3, 1.9, 3.4, 3.8 );
    my @sx = (0.1) x 5;
    my @sy = (0.2) x 5;
    printf "%.4f\n", line_chi2( \@x, \@y, \@sx, \@sy, undef, [ 0.1, 0.9 ], 0.1 );

=head2 line_ln_likelihood

C<line_ln_likelihood(\@x, \@y, \@sx, \@sy, $rho, $params, $intrinsic_sd)> Gives the natural logarithm of the likelihood of a line with intrinsic scatter in y.
Inputs: The same as for line_chi2.
Result: The log likelihood as a number.
Errors: FitTooFewPoints, FitNonFinite, FitInvalidUncertainty, DimensionMismatch.

    my @x = ( 0, 1, 2, 3, 4 );
    my @y = ( 0.1, 1.3, 1.9, 3.4, 3.8 );
    my @sx = (0.1) x 5;
    my @sy = (0.2) x 5;
    printf "%.4f\n", line_ln_likelihood( \@x, \@y, \@sx, \@sy, undef, [ 0.1, 0.9 ], 0.1 );

=head2 fit_line_scatter

C<fit_line_scatter(\@x, \@y, \@sx, \@sy, $rho)> Finds the intrinsic scatter in y for which the chi squared per degree of freedom is 1.
Inputs: x, y, sx, sy, rho: as for fit_line_york, with 3 points or more.
Result: A hash reference with params, cov, intrinsic_sd, chi2 and dof.
Errors: FitTooFewPoints, FitNonFinite, FitInvalidUncertainty, DimensionMismatch, FitSingular, FitNoConvergence.

    my @x = ( 0, 1, 2, 3, 4 );
    my @y = ( 0.1, 1.3, 1.9, 3.4, 3.8 );
    my @sx = (0.1) x 5;
    my @sy = (0.2) x 5;
    my $r = fit_line_scatter( \@x, \@y, \@sx, \@sy, undef );
    printf "%.4f %.4f %d\n", $r->{intrinsic_sd}, $r->{chi2}, $r->{dof};

=head2 line_scatter_at_chi2

C<line_scatter_at_chi2(\@x, \@y, \@sx, \@sy, $rho, $target_chi2)> Finds the smallest intrinsic scatter in y for which the chi squared is not above a target.
Inputs: x, y, sx, sy, rho: as for fit_line_york, with 3 points or more; target_chi2: a number above 0.
Result: A hash reference as for fit_line_scatter.
Errors: FitTooFewPoints, FitNonFinite, FitInvalidUncertainty, DimensionMismatch, FitSingular, FitNoConvergence.

    my @x = ( 0, 1, 2, 3, 4 );
    my @y = ( 0.1, 1.3, 1.9, 3.4, 3.8 );
    my @sx = (0.1) x 5;
    my @sy = (0.2) x 5;
    my $r = line_scatter_at_chi2( \@x, \@y, \@sx, \@sy, undef, 3 );
    printf "%.4f %.4f\n", $r->{intrinsic_sd}, $r->{chi2};

=head2 fit_line_scatter_ml

C<fit_line_scatter_ml(\@x, \@y, \@sx, \@sy, $rho)> Fits a line and its intrinsic scatter in y by maximum likelihood.
Inputs: x, y, sx, sy, rho: as for fit_line_york, with 4 points or more.
Result: A hash reference with params, cov, intrinsic_sd, intrinsic_variance, intrinsic_variance_sd (undef when the scatter is 0) and ln_likelihood.
Errors: FitTooFewPoints, FitNonFinite, FitInvalidUncertainty, DimensionMismatch, FitSingular, FitNoConvergence.

    my @x = ( 0, 1, 2, 3, 4 );
    my @y = ( 0.1, 1.3, 1.9, 3.4, 3.8 );
    my @sx = (0.1) x 5;
    my @sy = (0.2) x 5;
    my $r = fit_line_scatter_ml( \@x, \@y, \@sx, \@sy, undef );
    printf "%.4f %.4f %.4f\n", @{ $r->{params} }, $r->{intrinsic_sd};

=head2 fit_line_bayes

C<fit_line_bayes(\@x, \@y, \@sx, \@sy, $rho, $upper_limit, \%options)> Fits a line with a Bayesian sampler that allows upper limits in y.
Inputs: x, y, sx, sy, rho: as for fit_line_york; upper_limit: array reference of true or false values (one per point) or undef; options: hash reference with components (3), burn_in (5000), samples (20000), thin (1) and seed (0). At least 5 points must not be upper limits. The same seed gives the same chain.
Result: A hash reference with params (posterior means), cov (posterior covariance), scatter_mean, scatter_sd, samples and chain (rows of [intercept, slope, scatter variance]).
Errors: FitTooFewPoints, FitNonFinite, FitInvalidUncertainty, DimensionMismatch, FitNoDegreesOfFreedom, FitSingular.

    my @x = ( 0 .. 9 );
    my @y = ( 0.1, 1.3, 1.9, 3.4, 3.8, 5.2, 5.9, 7.1, 8.2, 8.8 );
    my @sx = (0.1) x 10;
    my @sy = (0.2) x 10;
    my $r = fit_line_bayes( \@x, \@y, \@sx, \@sy, undef, undef,
        { burn_in => 200, samples => 500, seed => 1 } );
    printf "%.4f %.4f %d\n", @{ $r->{params} }, $r->{samples};

=head2 fit_polynomial

C<fit_polynomial(\@x, \@y, \@sy, $degree, $scale)> fits a polynomial of the degree you choose through points with y uncertainties.
Inputs: x, y, sy: array references of one length; degree: the highest power, zero or more.
Result: A hash reference with params from the lowest power, cov, chi2, dof and scale.
Errors: FitTooFewPoints, FitNonFinite, FitInvalidUncertainty, DimensionMismatch, FitSingular.

    my @x = ( 0, 1, 2, 3, 4 );
    my @y = ( 0.1, 1.3, 1.9, 3.4, 3.8 );
    my @sy = (0.2) x 5;
    my $r = fit_polynomial( \@x, \@y, \@sy, 2 );
    printf "%.4f %.4f %.4f\n", @{ $r->{params} };

=head2 fit_linear_model

C<fit_linear_model($design, \@y, \@sy, $scale)> fits a linear model with the basis functions you choose.
Inputs: design: array reference of n rows with p numbers each; y, sy: array references of n numbers.
Result: A hash reference as for fit_polynomial.
Errors: FitTooFewPoints, FitNonFinite, FitInvalidUncertainty, DimensionMismatch, FitSingular.

    my @x = ( 0, 1, 2, 3, 4 );
    my @y = ( 0.1, 1.3, 1.9, 3.4, 3.8 );
    my @sy = (0.2) x 5;
    my @design = map { [ 1, $_ ] } @x;
    my $r = fit_linear_model( \@design, \@y, \@sy );
    printf "%.4f %.4f\n", @{ $r->{params} };

=head2 fit_gls

C<fit_gls($design, \@y, $cov_y, $scale)> fits a linear model when the y values have a covariance matrix.
Inputs: design: n rows of p numbers; y: n numbers; cov_y: n rows of n numbers.
Result: A hash reference as for fit_polynomial.
Errors: FitTooFewPoints, FitNonFinite, DimensionMismatch, FitNotPositiveDefinite, FitSingular.

    my @x = ( 0, 1, 2, 3, 4 );
    my @y = ( 0.1, 1.3, 1.9, 3.4, 3.8 );
    my @sy = (0.2) x 5;
    my @design = map { [ 1, $_ ] } @x;
    my @cov = map { my $i = $_; [ map { $_ == $i ? 0.04 : 0 } 0 .. 4 ] } 0 .. 4;
    my $r = fit_gls( \@design, \@y, \@cov );
    printf "%.4f %.4f\n", @{ $r->{params} };

=head2 line_predict

C<line_predict($params, $cov, $x)> gives the value of a fitted line at x and its standard deviation.
Inputs: params: [intercept, slope]; cov: 2 by 2 rows, both from a fit; x: one number.
Result: A list of two numbers: the value and the standard deviation.
Errors: DimensionMismatch.

    my @x = ( 0, 1, 2, 3, 4 );
    my @y = ( 0.1, 1.3, 1.9, 3.4, 3.8 );
    my @sy = (0.2) x 5;
    my $r = fit_line_weighted( \@x, \@y, \@sy );
    my ( $v, $s ) = line_predict( $r->{params}, $r->{cov}, 2 );
    printf "%.4f +- %.4f\n", $v, $s;

=head2 fit_parameters

C<fit_parameters($params, $cov)> turns the parameters of a fit into correlated Uncertain objects.
Inputs: params: array reference of p numbers; cov: p rows of p numbers.
Result: An array reference of Uncertain objects that keep the covariance of the fit.
Errors: DimensionMismatch, NonFiniteCovariance, NotSymmetric, NotPositiveSemidefinite.

    my @x = ( 0, 1, 2, 3, 4 );
    my @y = ( 0.1, 1.3, 1.9, 3.4, 3.8 );
    my @sy = (0.2) x 5;
    my $r = fit_line_weighted( \@x, \@y, \@sy );
    my ( $a, $b ) = @{ fit_parameters( $r->{params}, $r->{cov} ) };
    printf "%.4f +- %.4f\n", $b->nominal(), $b->std_dev();

=head2 weighted_mean

C<weighted_mean(\@values, \@u)> combines measurements of one quantity with weights 1/u^2 and checks that they agree.
Inputs: values, u: array references of one length; each u is above 0.
Result: A hash reference with mean, u_internal, chi2, dof, birge_ratio and u_external.
Errors: CombineEmpty, CombineNonFinite, CombineInvalidUncertainty, DimensionMismatch.

    my $r = weighted_mean( [ 10, 12 ], [ 1, 2 ] );
    printf "%.4f %.4f\n", $r->{mean}, $r->{u_external};

=head2 weighted_mean_scaled

C<weighted_mean_scaled(\@values, \@u)> the same as weighted_mean, with u_external = u_internal * max(1, birge_ratio).
Inputs: As for weighted_mean.
Result: A hash reference as for weighted_mean.
Errors: The same as weighted_mean..

    my $r = weighted_mean_scaled( [ 10, 12 ], [ 1, 2 ] );
    printf "%.4f\n", $r->{u_external};

=head2 weighted_mean_correlated

C<weighted_mean_correlated(\@values, $cov)> weighted mean of measurements that have a covariance matrix.
Inputs: values: n numbers; cov: n rows of n numbers.
Result: A hash reference as for weighted_mean.
Errors: CombineEmpty, CombineNonFinite, DimensionMismatch, CombineNotPositiveDefinite.

    my $r = weighted_mean_correlated( [ 3, 4.5 ], [ [ 10, -6 ], [ -6, 6 ] ] );
    printf "%.4f %.4f\n", $r->{mean}, $r->{u_internal};

=head2 weights_of_mean

C<weights_of_mean(\@u)> gives the weight of each input in the weighted mean. The weights sum to 1.
Inputs: u: array reference of uncertainties above 0.
Result: An array reference of weights.
Errors: CombineEmpty, CombineInvalidUncertainty.

    my $w = weights_of_mean( [ 1, 2 ] );
    printf "%.4f %.4f\n", @{$w};

=head2 agrees_within

C<agrees_within($a, $u_a, $b, $u_b, $correlation, $k)> tells whether two values are within k standard deviations of each other.
Inputs: a, b: numbers; u_a, u_b: uncertainties above 0; correlation: from -1 to 1 (default 0); k: zero or more (default 1).
Result: 1 when the values agree, else 0.
Errors: CombineNonFinite, CombineInvalidUncertainty.

    print agrees_within( 10, 1, 12, 2, 0, 1 ), "\n";

=head2 ratio_interval

C<ratio_interval($a, $u_a, $b, $u_b, $correlation, $k)> gives the interval of a / b at the factor k. This pure Perl dist does not call the C library; it follows the same steps as the Rust function, and the oracle rows of the repository are replayed against it.
Inputs: a, b: numbers; u_a, u_b: uncertainties, zero or more; correlation: from -1 to 1 (default 0); k: above 0 (default 1).
Result: a hash reference with C<kind> (C<Bounded>, C<Outside>, C<AtMost>, C<AtLeast> or C<Unlimited>), C<low> and C<high>. A limit that does not exist is C<undef>. C<Outside> means every ratio at most low or at least high; it is not a range.
Errors: RatioNonFinite, RatioNegativeStdDev, RatioInvalidCorrelation, RatioInvalidFactor, RatioZeroDenominator.
For an exact fraction, divide two exact numbers: Perl has no fraction type here.

    my $i = ratio_interval( 10, 0.5, 4, 0.8, 0, 1.96 );
    print "$i->{kind}\n";

=head2 ratio_interval_of

C<ratio_interval_of($x, $y, $k)> is the same call for two Uncertain objects; their shared inputs set the correlation.

    my $x = Uncertain()->new( 10, 0.5 );
    my $r = ratio_interval_of( $x, $x, 1.96 );

=head2 weighted_mean_of

C<weighted_mean_of(\@values)> weighted mean of Uncertain objects, with their shared inputs taken into account.
Inputs: values: array reference of Uncertain objects.
Result: A list of an Uncertain object and a hash reference as for weighted_mean.
Errors: CombineEmpty, CombineNonFinite, CombineNotPositiveDefinite.

    my $x = Uncertain()->new( 10, 1 );
    my $y = Uncertain()->new( 12, 2 );
    my ( $m, $r ) = weighted_mean_of( [ $x, $y ] );
    printf "%.4f +- %.4f\n", $m->nominal(), $m->std_dev();

=head1 ERRORS

Catch exceptions with C<eval>. All errors inherit from C<UncertainError()> and
C<Math::RiceMath::Uncertain::Error>. C<kind()> and C<message()> read matching string fields.
String conversion gives the message. C<new($kind)> constructs a base error.
Subclasses infer an omitted kind. C<throw(@args)> constructs and throws an object.

The subclasses below have prefix C<Math::RiceMath::Uncertain::Error::>:

C<InvalidStdDev>: C<Uncertain-E<gt>new> received a negative or NaN deviation.

C<DimensionMismatch>: C<correlated_values> received the wrong table dimensions.

C<NonFiniteCovariance>: C<correlated_values> received an infinite or NaN entry.

C<NotSymmetric>: C<correlated_values> found asymmetry beyond the tolerance.

C<NotPositiveSemidefinite>: C<correlated_values> found a negative residual beyond tolerance,
an inconsistent zero pivot, or a non-finite intermediate result.

C<VarIdExhausted>: C<VarId-E<gt>new> cannot allocate another identity.
C<Uncertain-E<gt>new> and C<correlated_values> can also throw it.

=head1 NUMBER TYPES AND ACCURACY

Values use native floating point (64-bit C<f64> on supported Perl), including C<UncertainN>.
There is no single precision form. C<exact> means zero uncertainty, not exact integer arithmetic.
Numeric strings use normal Perl conversion, not arbitrary precision measurement arithmetic.
Input identities are decimal strings allocated with core C<Math::BigInt>.
Seeds are unsigned 64-bit integers. Floating conversion can lose their low bits.

Tests replay Rust reference rows at their stated tolerances. The calculation steps match Rust.
The Monte Carlo integer stream matches Rust. Host transcendental results can differ from C<libm>.
First-order propagation is a local linear approximation. Use Monte Carlo to check nonlinearity.

=head1 SEE ALSO

L<Math::RiceMath::Uncertain::Uncertain>, L<Math::RiceMath::Uncertain::Fixed>,
L<Math::RiceMath::Uncertain::Mc>, L<Math::RiceMath::Uncertain::Error>, L<Math::RiceMath>.

L<Perl guide|https://github.com/ricemath/ricemath-uncertain/blob/HEAD/docs/perl.md> and
L<RiceMath|https://ricemath.com/>.

=head1 SUPPORT

Report a fault or ask a question on the L<issue
tracker|https://github.com/ricemath/ricemath-uncertain/issues>. See the L<MetaCPAN
page|https://metacpan.org/pod/Math::RiceMath::Uncertain>.

=head1 AUTHOR

Kevin J. Rice E<lt>info@ricemath.comE<gt>

=head1 COPYRIGHT AND LICENSE

Copyright (c) 2026 Kevin J. Rice.

Licensed under MIT OR Apache-2.0, at your option. See the distribution's LICENSE file.

L<https://justanyone.com>

=cut
