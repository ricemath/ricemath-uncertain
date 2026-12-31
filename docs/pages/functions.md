# ricemath-uncertain

**Languages:** [Rust](https://github.com/ricemath/ricemath-uncertain/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-uncertain/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-uncertain/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-uncertain/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-uncertain/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-uncertain/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-uncertain/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-uncertain/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-uncertain/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-uncertain/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-uncertain/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-uncertain/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-uncertain/blob/main/cobol/README.md)

## In plain words

Use this library when a measured number is only a best guess. It carries the spread of your measurements through a formula to the answer.

A tape measure may be wrong by a millimetre.
A scale may be wrong by a gram.
Each input has a best guess, its <abbr title="The best estimate supplied for a measured value.">nominal value</abbr>, and a spread, its <abbr title="A measure of the spread attributed to a measured value.">uncertainty</abbr>.
The library measures that spread with a <abbr title="The square root of the variance, expressed in the same unit as the value.">standard deviation</abbr>.
This is not a guaranteed bound on the error.
The library works in Rust and through the language links above.

R: the package in `r/` offers the single-value, covariance, `correlated_values`, `covariance_matrix`, `erf`, `erfc`, `gamma` and `monte_carlo` functions, the fit functions (`fit_line_weighted`, `fit_line_york`, `fit_polynomial`, `fit_linear_model`, `fit_gls`, `line_predict`, `fit_parameters`), the line fits with scatter (`fit_line_bces`, `line_chi2`, `line_ln_likelihood`, `fit_line_scatter`, `line_scatter_at_chi2`, `fit_line_scatter_ml`, `fit_line_bayes`) and the weighted mean functions (`weighted_mean`, `weighted_mean_scaled`, `weighted_mean_correlated`, `weights_of_mean`, `agrees_within`, `weighted_mean_of`). The batch functions are not in the R package, because R code can loop over values. Its error is the condition class `uncertain_error`, with the fields `status` and `status_name` (for example `invalid_std_dev`). Example with its real output: [the R page](https://github.com/ricemath/ricemath-uncertain/blob/main/r/README.md).

MATLAB and Octave: the package in `matlab/` offers the fit functions, the line fits with scatter and the weighted mean functions (`fit_line_weighted`, `fit_line_york`, `fit_polynomial`, `fit_linear_model`, `fit_gls`, `line_predict`, `fit_line_bces`, `line_chi2`, `line_ln_likelihood`, `fit_line_scatter`, `line_scatter_at_chi2`, `fit_line_scatter_ml`, `fit_line_bayes`, `weighted_mean`, `weighted_mean_scaled`, `weighted_mean_correlated`, `weights_of_mean`, `weighted_mean_of`). The data go in as real columns and a fit gives a struct. The C function `fit_parameters` has no MATLAB function: use `correlated_values` with `params` and `cov` of the fit. See [the MATLAB page](../matlab.md).

Fortran: the module `ricemath_uncertain` binds every function of the C header under its C name (`rm_uncertain_<name>`), with the fit functions, the line fits with scatter, the weighted mean functions and `rm_uncertain_agrees_within`. A test reads the C header and fails when the module lacks a function. See [the Fortran page](https://github.com/ricemath/ricemath-uncertain/blob/main/fortran/README.md).

**What you can do with it:**

- [Enter a measurement and its spread](#uncertainnew), such as a length in metres.
- [Read the answer and its spread](#uncertainstd_dev) after calculating an area.
- [Find a distance from two measured sides](#uncertainhypot).
- [Make inputs that move together](#correlated_values), such as two readings from one instrument.
- [Compare how two results move together](#covariance).
- [Carry uncertainty through your own formula](#uncertainpropagate_numeric).
- [Check the quick answer with repeated random trials](#monte_carlo).

**Who uses it:**

- Engineers estimate how measurement spread affects a part's dimensions.
- Scientists keep shared measurement effects when they compare results.
- Students check how the inputs of a lab formula affect its answer.
- Makers estimate floor area from measured room dimensions.

**Main topics:**

These English Wikipedia articles are optional reading aids.

- [Measurement uncertainty](https://en.wikipedia.org/wiki/Measurement_uncertainty): describe the spread attached to a measured number.
- [<abbr title="Carrying input uncertainties through a formula to its result.">Propagation of uncertainty</abbr>](https://en.wikipedia.org/wiki/Propagation_of_uncertainty): carry input spreads through a calculation.
- [<abbr title="A signed measure of how two values change together.">Covariance</abbr>](https://en.wikipedia.org/wiki/Covariance): track how shared inputs make results change together.
- [<abbr title="Carrying slopes through calculation steps using derivative rules.">Automatic differentiation</abbr>](https://en.wikipedia.org/wiki/Automatic_differentiation): carry slopes through a custom calculation.
- [<abbr title="Checking a formula by running it with many random inputs.">Monte Carlo methods</abbr>](https://en.wikipedia.org/wiki/Monte_Carlo_method): check a result by trying many random inputs.

**A worked example: floor area**

Measure a room that is 4.00 m long with a standard deviation of 0.02 m.
Its width is 3.00 m with a standard deviation of 0.01 m.
Assume the two measurement errors are <abbr title="Knowing one measurement error gives no information about the other.">independent</abbr>.
Multiply the two lengths to find the floor area.
The library gives 12.00 square metres with a standard deviation of about 0.07 square metres.
Use the area and its spread when you estimate how much paint or floor board to buy.

```rust
use ricemath_uncertain::Uncertain;

let length = Uncertain::new(4.00, 0.02).unwrap(); // metres
let width = Uncertain::new(3.00, 0.01).unwrap();  // metres
let area = &length * &width;
assert_eq!(format!("{:.2}", area.nominal()), "12.00");
assert_eq!(format!("{:.2}", area.std_dev()), "0.07");
```

The <abbr title="A local straight-line estimate of a formula near the supplied inputs.">first-order</abbr> calculation uses the slopes 3.00 m and 4.00 m.
Its spread is `sqrt((3.00 × 0.02)² + (4.00 × 0.01)²)` m², or about 0.07211 m².
[Read the best guess](#uncertainnominal) and [read the standard deviation](#uncertainstd_dev) from the resulting value.
Keep units consistent: the library does not store them.

![Two independent room measurements feed an area of 12.00 square metres with a spread of about 0.07 square metres.](../images/uncertain-room-area.svg)

Room example: illustration, not to scale.
The numbers match the calculation above.

## Words to know

Each linked article below is an optional English Wikipedia reading aid.

- **[Uncertainty](https://en.wikipedia.org/wiki/Measurement_uncertainty):** a measure of the spread attributed to a value, rather than a limit on its possible error.
- **[Nominal value](https://en.wikipedia.org/wiki/Measurement_uncertainty):** the best estimate supplied for a measured value; this article explains measurement estimates and their uncertainty.
- **[Standard deviation](https://en.wikipedia.org/wiki/Standard_deviation):** the measure of spread used by this library, in the same unit as the value.
- **[Variance](https://en.wikipedia.org/wiki/Variance):** the standard deviation multiplied by itself, in squared units.
- **[Independent inputs](https://en.wikipedia.org/wiki/Independence_(probability_theory)):** inputs for which knowing one measurement error gives no information about another.
- **[Covariance](https://en.wikipedia.org/wiki/Covariance):** a signed measure of how two values change together, in the product of their units.
- **[Correlation](https://en.wikipedia.org/wiki/Correlation):** covariance scaled to a number from -1 to 1 when both standard deviations are nonzero.
- **[Covariance matrix](https://en.wikipedia.org/wiki/Covariance_matrix):** a square table of covariances for every pair of values, with variances on its diagonal.
- **[Derivative](https://en.wikipedia.org/wiki/Derivative):** the slope that tells how fast a result changes when one input changes.
- **[Propagation](https://en.wikipedia.org/wiki/Propagation_of_uncertainty):** carrying input uncertainties through a formula to its result.
- **[First order](https://en.wikipedia.org/wiki/Linear_approximation):** a local straight-line estimate, useful when curvature matters little across the input spread.
- **[Monte Carlo](https://en.wikipedia.org/wiki/Monte_Carlo_method):** a check that runs a formula with many random inputs.
- **[Automatic differentiation](https://en.wikipedia.org/wiki/Automatic_differentiation):** carrying slopes through the steps of a calculation using derivative rules.
- **[Dual number](https://en.wikipedia.org/wiki/Dual_number):** a number with an extra part that can carry a slope.
- **[Central difference](https://en.wikipedia.org/wiki/Finite_difference):** an estimate of a slope from values on either side of an input.
- **[Cholesky factorisation](https://en.wikipedia.org/wiki/Cholesky_decomposition):** a way to split a covariance table to construct values that move together.
- **[Positive semidefinite](https://en.wikipedia.org/wiki/Definite_matrix):** a property of a covariance table that means no direction has negative variance.
- **[Memory allocation](https://en.wikipedia.org/wiki/Memory_management):** reserving storage while a program runs.
- **[Kernel](https://en.wikipedia.org/wiki/Subroutine):** a block of calculation code; here it applies the same operation to many values.
- **[Slice](https://en.wikipedia.org/wiki/Array_slicing):** a view of consecutive values in an array.
- **[Batch processing](https://en.wikipedia.org/wiki/Batch_processing):** applying an operation to a group of values together.


- **Input identity:** <abbr title="A label that keeps uses of the same independent measurement connected throughout a calculation.">VarId</abbr> is the label of an independent input; fixed-size values use a numbered slot for this role.
- **[Chain rule](https://en.wikipedia.org/wiki/Chain_rule):** multiply slopes through successive calculation steps and add contributions from shared inputs.
- **[Power rule](https://en.wikipedia.org/wiki/Power_rule):** find the slope of a fixed power by multiplying by its exponent and reducing that exponent by 1.
- **[Exponent](https://en.wikipedia.org/wiki/Exponentiation):** the power to which a base is raised; a whole positive exponent counts repeated multiplication.
- **[Logarithm](https://en.wikipedia.org/wiki/Logarithm):** the exponent needed to raise a chosen base to a given positive value.
- **[Natural logarithm](https://en.wikipedia.org/wiki/Natural_logarithm):** a logarithm with base e.
- **[e](https://en.wikipedia.org/wiki/E_(mathematical_constant)):** the constant about 2.71828 used as the base of the natural exponential.
- **[pi](https://en.wikipedia.org/wiki/Pi):** the ratio of a circle's circumference to its diameter, about 3.14159.
- **[Radian](https://en.wikipedia.org/wiki/Radian):** an angle unit in which a full turn is 2 times pi.
- **[Floating-point number](https://en.wikipedia.org/wiki/Floating-point_arithmetic):** a stored approximation to a real number with a limited range and precision.
- **[Rounding error](https://en.wikipedia.org/wiki/Round-off_error):** the difference caused by storing a number at limited precision.
- **[Machine epsilon](https://en.wikipedia.org/wiki/Machine_epsilon):** the gap from 1 to the next larger floating-point number for the chosen type.
- **[Overflow](https://en.wikipedia.org/wiki/Floating-point_arithmetic#Overflow_and_underflow):** a calculation whose magnitude exceeds the finite range of its number type.
- **[Underflow](https://en.wikipedia.org/wiki/Arithmetic_underflow):** a calculation whose nonzero magnitude is too small for the type's normal range.
- **[NaN](https://en.wikipedia.org/wiki/NaN):** the floating-point marker for a result that is not a number, such as an undefined slope.
- **[Partial derivative](https://en.wikipedia.org/wiki/Partial_derivative):** the slope for one input while the other inputs stay fixed.
- **[Principal value](https://en.wikipedia.org/wiki/Principal_value):** the answer selected from a fixed range when an inverse function could have several answers.
- **[Hyperbolic functions](https://en.wikipedia.org/wiki/Hyperbolic_functions):** functions built from sums, differences and ratios of positive and negative exponentials.
- **[Factorial](https://en.wikipedia.org/wiki/Factorial):** the product of the positive whole numbers up to a chosen whole number, with 0 factorial equal to 1.
- **[Digamma function](https://en.wikipedia.org/wiki/Digamma_function):** the slope of the logarithm of the magnitude of gamma, used to find gamma's slope.
- **[Pole](https://en.wikipedia.org/wiki/Pole_(complex_analysis)):** a point where a function's magnitude grows without a finite limit.
- **[Recurrence](https://en.wikipedia.org/wiki/Recurrence_relation):** a rule that relates a function's value at one input to its value at another input.
- **[Series](https://en.wikipedia.org/wiki/Series_(mathematics)):** a sum of terms used here to approximate a function.
- **[Reflection formula](https://en.wikipedia.org/wiki/Reflection_formula):** a relation that replaces a function at one input with an expression at a reflected input.
- **[Triangular matrix](https://en.wikipedia.org/wiki/Triangular_matrix):** a square table whose entries on one side of the diagonal are all zero.
- **[Transpose](https://en.wikipedia.org/wiki/Transpose):** a table made by exchanging rows and columns.
- **[Residual](https://en.wikipedia.org/wiki/Residual_(numerical_analysis)):** the amount left after subtracting already calculated contributions.
- **[Tolerance](https://en.wikipedia.org/wiki/Approximation_error):** the allowed size of a difference in a numerical check.
- **[Scalar](https://en.wikipedia.org/wiki/Scalar_(mathematics)):** one number or value, rather than a group processed together.
- **[Normal distribution](https://en.wikipedia.org/wiki/Normal_distribution):** a bell-shaped probability distribution described by its mean and standard deviation.
- **[Uniform distribution](https://en.wikipedia.org/wiki/Continuous_uniform_distribution):** a distribution with equal probability density throughout its interval.
- **[Mean](https://en.wikipedia.org/wiki/Arithmetic_mean):** the sum of sampled values divided by their count.
- **[Percentile](https://en.wikipedia.org/wiki/Percentile):** a point below which a stated percentage of values falls; nearest rank chooses an actual sorted sample.
- **[Box–Muller transform](https://en.wikipedia.org/wiki/Box%E2%80%93Muller_transform):** a method that makes two normal random values from two uniform random values.

- **[Diagonal](https://en.wikipedia.org/wiki/Main_diagonal):** the entries of a square table that run from its top left corner to its bottom right corner.
- **[Symmetric matrix](https://en.wikipedia.org/wiki/Symmetric_matrix):** a square table whose entries agree when their row and column positions are exchanged.
- **[Curvature](https://en.wikipedia.org/wiki/Curvature):** the bending of a graph away from a straight line, which a first-order estimate leaves out.
- **[Reciprocal](https://en.wikipedia.org/wiki/Multiplicative_inverse):** 1 divided by a number.
- **[Unit circle](https://en.wikipedia.org/wiki/Unit_circle):** a circle of radius 1 centred at the point with both coordinates zero.
- **[Finite number](https://en.wikipedia.org/wiki/Finite_number):** a number that is neither infinite nor NaN in the floating-point checks described here.
- **[Infinity](https://en.wikipedia.org/wiki/Infinity):** an unbounded magnitude; floating-point types have special markers for positive and negative infinity.

## How the parts fit together

The usual order is to make inputs, calculate with them, and read the results.
Use the same input value again when two calculations share a measurement.
Making a new input for each use would lose that shared relationship.

- **Make inputs:** call [Uncertain::new](#uncertainnew) for independent measurements and [Uncertain::exact](#uncertainexact) for constants.
  If measurements move together, give their nominal values and covariance matrix to [correlated_values](#correlated_values) instead.
  The table must be positive semidefinite.
  This constructor uses Cholesky factorisation.
  Both routes produce uncertain values for the calculation groups below.
- **Calculate:** use ordinary arithmetic, [powers and other combinations](#combining-values-in-a-calculation), or [math functions of one value](#math-functions-of-one-value).
  [Special functions](#special-functions) supply `erf`, `erfc` and `gamma`.
  Each result is another uncertain value that can feed the next calculation.
  The stored derivatives carry shared input effects through these steps.
- **Use a custom formula:** [Uncertain::propagate_numeric](#uncertainpropagate_numeric) takes uncertain inputs and a function on ordinary numbers.
  It estimates derivatives with central differences and returns one uncertain value.
  As an alternative, [UncertainN::propagate](#uncertainnpropagate) uses automatic differentiation with dual numbers.
  [UncertainN::propagate_many](#uncertainnpropagate_many) returns several values that retain their shared inputs.
- **Read results and relationships:** [nominal](#uncertainnominal), [std_dev](#uncertainstd_dev) and [variance](#uncertainvariance) return ordinary numbers.
  [derivatives](#uncertainderivatives) shows input identities and slopes.
  [covariance](#covariance) and [correlation](#correlation) compare two results.
  [covariance_matrix](#covariance_matrix) makes a table for several results.
  That table and matching nominal values can feed `correlated_values` in a later calculation.
- **Choose fixed storage or groups of values:** [UncertainN::input](#uncertainninput) and [UncertainN::exact](#uncertainnexact) are alternatives when the number of independent inputs is fixed.
  They use no memory allocation and support `f32` and `f64`, Rust's 32-bit and 64-bit floating-point types.
  [UncertainN::correlated](#uncertainncorrelated) accepts a covariance table for this form.
  [Batch functions](#batch-functions) take slices of these values and write results into output slices.
  [batch_kernel](#batch_kernel) reports which kernel those operations use.
- **Check the straight-line estimate:** enable the `mc` feature and pass uncertain inputs plus your formula to [monte_carlo](#monte_carlo).
  It returns an `McResult` with a sample count, mean, standard deviation and the 2.5 % and 97.5 % points.
  Pass the first-order result to [McResult::agrees_with](#mcresultagrees_with) to compare the two estimates within your chosen tolerance.
  Use this check when curvature may make the first-order estimate inaccurate.

![Call order: create measured inputs, calculate uncertain results, then read values and relationships; a Monte Carlo check also starts from the inputs.](../images/uncertain-call-order.svg)

Call order: illustration, not to scale.
The bullets above give the same routes without the drawing.

## Making and reading uncertain numbers

A measured value has a best guess and a spread. These functions make such values and read them back. The functions of `Uncertain` are methods: you call them on a value.

### Uncertain::new

**In plain words:** Makes a measured value from your best guess and its uncertainty. Use it for each input that you measured.

**More detail:** The result keeps your best guess and spread together throughout later calculations. A fresh input identity records that this measurement is independent of earlier inputs. Later operations use the [chain rule](https://en.wikipedia.org/wiki/Chain_rule) to carry its slope into each answer.

**How it fits:** Use [exact](#uncertainexact) for a constant instead. Use [correlated_values](#correlated_values) when measurements share errors, then read [std_dev](#uncertainstd_dev) after calculating.

**Inputs:**
- `nominal`: the best guess, in any unit. Any `f64` number.
- `std_dev`: the uncertainty (standard deviation), in the same unit. It must be zero or more, and not NaN.

**Result:** A new uncertain number that is independent of all others.

**It fails when:** `std_dev` is negative or NaN (error `InvalidStdDev`). It also fails if all input identities are used (`VarIdExhausted`).

**Method:** It stores the value, and gives the value a new identity with derivative 1.

**Sources:** method in `docs/methods/uncertain.md` (kind: definition); no outside source.

### Uncertain::exact

**In plain words:** Makes a constant that has no uncertainty. Use it for a number that you know exactly, such as a conversion factor.

**More detail:** The result contributes a value but no measurement spread. Its empty list of input identities means that arithmetic adds no uncertainty from this constant. This is a constant in [first-order propagation](https://en.wikipedia.org/wiki/Propagation_of_uncertainty), rather than a new measured input.

**How it fits:** Use [new](#uncertainnew) when the number has measurement uncertainty. Combine constants with measurements, then read the result with [nominal](#uncertainnominal).

**Inputs:**
- `value`: the number, in any unit. Any `f64`, also infinity and NaN.

**Result:** An uncertain number with uncertainty zero.

**It fails when:** It does not fail.

**Method:** It stores the value with no input identity.

**Sources:** method in `docs/methods/uncertain.md` (kind: definition); no outside source.

### Uncertain::exact_i64

**In plain words:** Makes a whole-number constant without rounding it.

**More detail:** `Uncertain::exact_i64(value)` takes an `i64` directly and returns a
`Result`. It accepts `2^53`, rejects `2^53 + 1` and its negative, and accepts
`i64::MIN` because -2^63 is exact. `i64::MAX` is refused. The error is
`UncertainError::InexactInteger(value)` and its message names the original input.

**How it fits:** Use `Uncertain::from(value)` for an `i32` with no caller cast.
The fixed-size `From<i32>` implementation is for `f64`; its checked `i64`
constructor also supports `f32` and uses that type's precision.

**Inputs:** A signed whole number in the same units as the calculation.

**Result:** The same nominal whole number with standard deviation zero.

**It fails when:** The destination float would round the integer.

**Method:** Check the significant binary digits before converting.

**Sources:** method in `docs/methods/uncertain.md` (kind: definition); no outside source.

### Uncertain::from_fraction

**In plain words:** Makes a constant from an exact fraction such as 1/3. Use it to scale a measured value by an exact ratio.

**More detail:** The value is rounded one time to the float type, so it can differ from the fraction by one rounding. It has no uncertainty. Example: a measured length of 9 with standard deviation 0.3, times 1/3, gives 3 with standard deviation 0.1.

**How it fits:** Use [exact](#uncertainexact) when you already hold a float.

**Inputs:**
- `fraction`: an exact `Fraction` (re-exported from `ricemath-core`).

**Result:** `Some` constant with uncertainty zero, or `None`.

**It fails when:** `Fraction::to_float` gives `None`, for example a fraction out of the `f32` range.

**Method:** It rounds the fraction one time and stores it with no input identity.

**Sources:** method in `docs/methods/uncertain.md` (kind: definition); no outside source.

### Uncertain::nominal

**In plain words:** Tells you the best guess of a value. Use it when you want the plain number.

**More detail:** This returns the best guess stored in the result, without its spread or input identities. After a calculation, it is the formula evaluated at the input best guesses. For a curved formula, this [first-order estimate](https://en.wikipedia.org/wiki/Linear_approximation) need not equal the average over many random trials.

**How it fits:** Read [std_dev](#uncertainstd_dev) alongside it to report the spread. Use [monte_carlo](#monte_carlo) when you also need a sampled mean for a curved formula.

**Inputs:**
- None. You call it on a value.

**Result:** The best guess, in the unit of the value.

**It fails when:** It does not fail.

**Method:** It returns the stored value.

**Sources:** method in `docs/methods/uncertain.md` (kind: definition); no outside source.

### Uncertain::std_dev

**In plain words:** Tells you how uncertain a value is. Use it when you want the size of the spread.

**More detail:** The result expresses spread in the same unit as the calculated value. Each stored slope multiplies the spread of its independent base input. The code combines these contributions with repeated [hypotenuse calculations](https://en.wikipedia.org/wiki/Hypot), which avoid forming large squares directly. Shared measurements have already been combined in the stored slopes.

**How it fits:** Read [nominal](#uncertainnominal) with this result. Use [variance](#uncertainvariance) for squared units or [covariance](#covariance) to compare two results.

**Inputs:**
- None. You call it on a value.

**Result:** The standard deviation, in the unit of the value. It is zero or more, or NaN if an input was NaN.

**It fails when:** It does not fail.

**Method:** It combines the stored derivatives with the input uncertainties, as a square root of a sum of squares.

**Sources:** method in `docs/methods/uncertain.md` (kind: derived); no outside source.

### Uncertain::variance

**In plain words:** Tells you the spread of a value as a squared number. Use it when you add or compare spreads.

**More detail:** The result measures spread in squared units, so it is suitable for a covariance table. The code uses [covariance](https://en.wikipedia.org/wiki/Covariance) with the same value on both sides. It sums the squared slope-times-spread contributions from the independent base inputs.

**How it fits:** Use [std_dev](#uncertainstd_dev) for a spread in the original unit. Use [covariance_matrix](#covariance_matrix) when you need variances and relationships for several values.

**Inputs:**
- None. You call it on a value.

**Result:** The variance, in the square of the unit of the value.

**It fails when:** It does not fail.

**Method:** It is the covariance of the value with itself.

**Sources:** method in `docs/methods/uncertain.md` (kind: definition); no outside source.

### Uncertain::derivatives

**In plain words:** Tells you which inputs a value depends on, and how strongly. Use it to find which input adds most to the uncertainty.

**More detail:** The returned pairs identify which independent inputs affect this value and how strongly they affect it. Each slope describes the local change in the answer per unit change in that input. These are the [derivatives](https://en.wikipedia.org/wiki/Derivative) carried through arithmetic, rather than slopes estimated by rerunning your formula.

**How it fits:** Call this after a calculation to inspect its input effects. Use [std_dev](#uncertainstd_dev) to combine those effects into a spread, or [propagate_numeric](#uncertainpropagate_numeric) to estimate slopes for a custom formula.

**Inputs:**
- None. You call it on a value.

**Result:** A list of pairs. Each pair has an input identity (`VarId`) and the slope of the value for that input.

**It fails when:** It does not fail.

**Method:** It returns the stored first-order derivatives.

**Sources:** method in `docs/methods/uncertain.md` (kind: definition); no outside source.

## Combining values in a calculation

These functions follow the rules of calculus to carry the uncertainty through a formula. They keep track of which inputs are shared, so a value that depends on the same input twice is handled right.

### Uncertain::powi

**In plain words:** Raises a value to a whole-number power. Use it for squares and cubes of a measured value.

**More detail:** The result raises the best guess to a whole-number power and carries the input spread along with it. The [power rule](https://en.wikipedia.org/wiki/Power_rule) gives the slope: the exponent times the input raised to one less than that exponent. The code handles exponents 0 and 1 directly, with slopes 0 and 1.

**How it fits:** Use [powf](#uncertainpowf) for a fixed exponent that is not a whole number. Use [pow](#uncertainpow) when the exponent itself has uncertainty.

**Inputs:**
- `argument`: the exponent, a whole number (`i32`).

**Result:** An uncertain number.

**It fails when:** The value is zero and the exponent is negative, or the result is out of range. The result is then infinite or NaN. No error is returned.

**Method:** It multiplies the uncertainty by n times the value to the power n-1.

**Sources:** method in `docs/methods/uncertain.md` (kind: derived); no outside source.

### Uncertain::powf

**In plain words:** Raises a value to a fixed real power. Use it for roots or other powers of a measured value.

**More detail:** The result raises the best guess to a fixed real power. The [power rule](https://en.wikipedia.org/wiki/Power_rule) multiplies each stored input slope by the exponent times the base raised to one less than the exponent. A negative base can give a real result for whole-number exponents, while fractional exponents can produce NaN.

**How it fits:** Use [powi](#uncertainpowi) when your exponent is a whole number. Use [pow](#uncertainpow) when you must carry uncertainty from the exponent too.

**Inputs:**
- `argument`: the exponent, any `f64`, with no uncertainty.

**Result:** An uncertain number.

**It fails when:** The value is negative and the exponent is not a whole number, or the value is zero and the exponent is negative. The result is then NaN or infinite. No error is returned.

**Method:** It uses the derivative n times x to the power n-1.

**Sources:** method in `docs/methods/uncertain.md` (kind: derived); no outside source.

### Uncertain::pow

**In plain words:** Raises one uncertain value to the power of another uncertain value. Use it when the exponent is also measured.

**More detail:** The result includes the effects of both the measured base and the measured exponent. The [multivariable chain rule](https://en.wikipedia.org/wiki/Chain_rule) adds their slope contributions for every shared input. The exponent contribution uses the result times the natural logarithm of the base. The code marks that slope undefined for a base that is zero or negative.

**How it fits:** Use [powf](#uncertainpowf) instead when the exponent has no uncertainty. Inspect [covariance](#covariance) when the base and exponent come from shared measurements.

**Inputs:**
- `rhs`: the exponent, an uncertain number.

**Result:** An uncertain number.

**It fails when:** The power is undefined, for example a negative base with a fraction as exponent. The result is then NaN or infinite. No error is returned.

**Method:** It adds the derivative for the base and the derivative for the exponent.

**Sources:** method in `docs/methods/uncertain.md` (kind: derived); no outside source.

### Uncertain::log

**In plain words:** Takes the logarithm of a value to a base that you choose. Use it to find how many times you multiply the base to reach the value.

**More detail:** The answer is the power to which you would raise the chosen base to obtain the input best guess. The [change-of-base formula](https://en.wikipedia.org/wiki/Logarithm) divides the natural logarithm of the input by the natural logarithm of the base. Its slope is the reciprocal of the input times that base logarithm. The base must be positive and different from 1.

**How it fits:** Use [ln](#uncertainln), [log10](#uncertainlog10) or [log2](#uncertainlog2) for their standard bases. The base here is fixed; use [propagate_numeric](#uncertainpropagate_numeric) for a formula with a measured base.

**Inputs:**
- `argument`: the base, a positive `f64` that is not 1.

**Result:** An uncertain number.

**It fails when:** The value is zero or negative, or the base is not valid. The result is then NaN or infinite. No error is returned.

**Method:** It divides the natural logarithm of the value by the natural logarithm of the base.

**Sources:** method in `docs/methods/uncertain.md` (kind: derived); no outside source.

### Uncertain::atan2

**In plain words:** Finds the angle of a point from its two coordinates. Use it for the direction of a vector with measured parts.

**More detail:** The result gives direction while retaining the signs of both coordinates to choose the correct part of the circle. The [atan2 method](https://en.wikipedia.org/wiki/Atan2) uses the other coordinate divided by the squared distance for each partial slope, with a minus sign for the x contribution. The code also marks slopes undefined on the negative x axis where the angle jumps between -pi and pi.

**How it fits:** Call [hypot](#uncertainhypot) on the same coordinates to obtain the distance. Use [atan](#uncertainatan) when you have a single ratio and do not need both coordinate signs.

**Inputs:**
- `self`: the y coordinate, in any unit.
- `rhs`: the x coordinate, in the same unit.

**Result:** The angle in radians, from -pi to pi.

**It fails when:** Both coordinates are zero. The slope is then NaN. No error is returned.

**Method:** It uses the partial derivatives of the two-argument arc tangent.

**Sources:** method in `docs/methods/uncertain.md` (kind: derived); no outside source.

### Uncertain::hypot

**In plain words:** Finds the length of the long side of a right triangle from the two short sides. Use it for the distance between two points.

**More detail:** The answer is the distance from the origin for the two supplied coordinates. The [hypotenuse method](https://en.wikipedia.org/wiki/Hypot) evaluates the square root of their squared sum without forming those squares directly. Each coordinate contributes a slope equal to itself divided by the distance. Both slopes are undefined at zero distance.

**How it fits:** Use [atan2](#uncertainatan2) on the same coordinates for direction. Prefer this distance calculation to combining powers with [sqrt](#uncertainsqrt) when large or small coordinates could cause intermediate range problems.

**Inputs:**
- `self`: one side, in any unit.
- `rhs`: the other side, in the same unit.

**Result:** The length, in the same unit.

**It fails when:** Both sides are zero. The slope is then NaN. No error is returned.

**Method:** It uses the partial derivatives of the square root of the sum of squares.

**Sources:** method in `docs/methods/uncertain.md` (kind: derived); no outside source.

### Uncertain::abs

**In plain words:** Gives the size of a value and drops its sign. Use it when only the distance from zero matters.

**More detail:** The answer keeps the distance from zero and discards the sign. The [absolute value](https://en.wikipedia.org/wiki/Absolute_value) has slope 1 on the positive side and -1 on the negative side. The code marks its slope undefined at zero, where the two sides meet in a corner.

**How it fits:** Use [hypot](#uncertainhypot) for distance from two coordinates. Check a formula with [monte_carlo](#monte_carlo) when its input spread crosses the corner at zero.

**Inputs:**
- None. You call it on a value.

**Result:** An uncertain number that is zero or more.

**It fails when:** The value is exactly zero. The slope there is not defined, so the result can be NaN. No error is returned.

**Method:** It copies the value and changes the sign of the derivatives if the value is negative.

**Sources:** method in `docs/methods/uncertain.md` (kind: derived); no outside source.

## Math functions of one value

Each function here takes one uncertain value and gives a new one. Angles are in radians. All of them have the same method: the result is the function of the best guess, and the uncertainty is the slope of the function times the input uncertainty. A value outside the allowed range gives NaN or infinity, and no error is returned. The fixed-size type `UncertainN` has the same functions.

### Uncertain::exp

**In plain words:** Finds e raised to the value. Use it when your formula has this step and the input is a measured value.

**More detail:** The answer is e raised to the input best guess. The [exponential function](https://en.wikipedia.org/wiki/Exponential_function) is its own slope, so the code multiplies each input slope by that same answer. A large positive input can overflow the floating-point range.

**How it fits:** Use [ln](#uncertainln) for the inverse operation on positive values. Use [exp_m1](#uncertainexp_m1) when you need the exponential minus 1 near zero.

**Inputs:**
- None. You call it on a value. The value must be any real number.

**Result:** An uncertain number.

**It fails when:** The value is not any real number. The result is then NaN or infinite. No error is returned.

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

**Sources:** method in `docs/methods/uncertain.md` (kind: derived); no outside source.

### Uncertain::exp2

**In plain words:** Finds 2 raised to the value. Use it when your formula has this step and the input is a measured value.

**More detail:** The answer is 2 raised to the input best guess. The slope of this [exponential function](https://en.wikipedia.org/wiki/Exponential_function) is the answer times the natural logarithm of 2. The code multiplies the stored slopes by that factor.

**How it fits:** Use [log2](#uncertainlog2) for the inverse operation. Use [exp](#uncertainexp) for growth expressed with base e.

**Inputs:**
- None. You call it on a value. The value must be any real number.

**Result:** An uncertain number.

**It fails when:** The value is not any real number. The result is then NaN or infinite. No error is returned.

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

**Sources:** method in `docs/methods/uncertain.md` (kind: derived); no outside source.

### Uncertain::exp_m1

**In plain words:** Finds e raised to the value, minus 1, exact for small values. Use it when your formula has this step and the input is a measured value.

**More detail:** The answer is e raised to the input best guess, minus 1. The specialised [exponential calculation](https://en.wikipedia.org/wiki/Exponential_function) avoids subtracting two nearly equal numbers near zero. Its slope is e raised to the input. Results still have floating-point rounding.

**How it fits:** Use [ln_1p](#uncertainln_1p) for the inverse operation. Use [exp](#uncertainexp) when you need the exponential itself.

**Inputs:**
- None. You call it on a value. The value must be any real number.

**Result:** An uncertain number.

**It fails when:** The value is not any real number. The result is then NaN or infinite. No error is returned.

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

**Sources:** method in `docs/methods/uncertain.md` (kind: derived); no outside source.

### Uncertain::ln

**In plain words:** Finds the natural logarithm of the value. Use it when your formula has this step and the input is a measured value.

**More detail:** The answer is the power of e that gives the positive input best guess. The [natural logarithm](https://en.wikipedia.org/wiki/Natural_logarithm) has slope equal to the reciprocal of the input. The code marks the slope undefined for inputs that are zero or negative.

**How it fits:** Use [exp](#uncertainexp) for the inverse operation. Use [ln_1p](#uncertainln_1p) for the logarithm of 1 plus a small value.

**Inputs:**
- None. You call it on a value. The value must be greater than zero.

**Result:** An uncertain number.

**It fails when:** The value is not greater than zero. The result is then NaN or infinite. No error is returned.

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

**Sources:** method in `docs/methods/uncertain.md` (kind: derived); no outside source.

### Uncertain::ln_1p

**In plain words:** Finds the natural logarithm of 1 plus the value, exact for small values. Use it when your formula has this step and the input is a measured value.

**More detail:** The answer is the natural logarithm of 1 plus the input best guess. This specialised [logarithm calculation](https://en.wikipedia.org/wiki/Natural_logarithm) avoids losing a small input when adding it to 1. The slope is the reciprocal of 1 plus the input. The code requires an input greater than -1 for a defined slope.

**How it fits:** Use [exp_m1](#uncertainexp_m1) for the inverse operation. Use [ln](#uncertainln) when your input already represents the full positive value.

**Inputs:**
- None. You call it on a value. The value must be greater than -1.

**Result:** An uncertain number.

**It fails when:** The value is not greater than -1. The result is then NaN or infinite. No error is returned.

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

**Sources:** method in `docs/methods/uncertain.md` (kind: derived); no outside source.

### Uncertain::log10

**In plain words:** Finds the logarithm to base 10 of the value. Use it when your formula has this step and the input is a measured value.

**More detail:** The answer counts powers of 10 in the positive input best guess. The [common logarithm](https://en.wikipedia.org/wiki/Common_logarithm) has slope equal to the reciprocal of the input, divided by the natural logarithm of 10. The code marks the slope undefined at zero and for negative inputs.

**How it fits:** Use [log](#uncertainlog) for a different fixed base. Use [powf](#uncertainpowf) to build power expressions in a later calculation.

**Inputs:**
- None. You call it on a value. The value must be greater than zero.

**Result:** An uncertain number.

**It fails when:** The value is not greater than zero. The result is then NaN or infinite. No error is returned.

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

**Sources:** method in `docs/methods/uncertain.md` (kind: derived); no outside source.

### Uncertain::log2

**In plain words:** Finds the logarithm to base 2 of the value. Use it when your formula has this step and the input is a measured value.

**More detail:** The answer counts powers of 2 in the positive input best guess. The [binary logarithm](https://en.wikipedia.org/wiki/Binary_logarithm) has slope equal to the reciprocal of the input, divided by the natural logarithm of 2. The code marks the slope undefined at zero and for negative inputs.

**How it fits:** Use [exp2](#uncertainexp2) for the inverse operation. Use [log](#uncertainlog) when you need another fixed base.

**Inputs:**
- None. You call it on a value. The value must be greater than zero.

**Result:** An uncertain number.

**It fails when:** The value is not greater than zero. The result is then NaN or infinite. No error is returned.

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

**Sources:** method in `docs/methods/uncertain.md` (kind: derived); no outside source.

### Uncertain::sqrt

**In plain words:** Finds the square root of the value. Use it when your formula has this step and the input is a measured value.

**More detail:** The answer is the nonnegative number whose square equals the input best guess. The [square root](https://en.wikipedia.org/wiki/Square_root) has slope equal to one half divided by that answer. The code marks this slope undefined at zero, even though the nominal square root is defined there.

**How it fits:** Use [powi](#uncertainpowi) with exponent 2 to square a value. Use [hypot](#uncertainhypot) for the square root of two squared coordinates.

**Inputs:**
- None. You call it on a value. The value must be zero or more.

**Result:** An uncertain number.

**It fails when:** The value is not zero or more. The result is then NaN or infinite. No error is returned.

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

**Sources:** method in `docs/methods/uncertain.md` (kind: derived); no outside source.

### Uncertain::cbrt

**In plain words:** Finds the cube root of the value. Use it when your formula has this step and the input is a measured value.

**More detail:** The answer is the real number whose cube equals the input best guess. The [cube root](https://en.wikipedia.org/wiki/Cube_root) accepts negative inputs as well as positive ones. Its slope is the reciprocal of three times the squared answer. The code marks that slope undefined at zero.

**How it fits:** Use [powi](#uncertainpowi) with exponent 3 to cube a value. Prefer this function to [powf](#uncertainpowf) with a fractional exponent when the input can be negative.

**Inputs:**
- None. You call it on a value. The value must be any real number.

**Result:** An uncertain number.

**It fails when:** The value is not any real number. The result is then NaN or infinite. No error is returned.

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

**Sources:** method in `docs/methods/uncertain.md` (kind: derived); no outside source.

### Uncertain::sin

**In plain words:** Finds the sine of an angle. Use it when your formula has this step and the input is a measured value.

**More detail:** The answer is the sine of the input angle in radians. The [trigonometric derivative](https://en.wikipedia.org/wiki/Differentiation_of_trigonometric_functions) uses cosine as the slope. The code multiplies each stored input slope by that cosine.

**How it fits:** Use [asin](#uncertainasin) to recover the principal angle from a sine value. Use [cos](#uncertaincos) for the other coordinate of a point on the unit circle.

**Inputs:**
- None. You call it on a value. The value must be any angle in radians.

**Result:** An uncertain number.

**It fails when:** The value is not any angle in radians. The result is then NaN or infinite. No error is returned.

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

**Sources:** method in `docs/methods/uncertain.md` (kind: derived); no outside source.

### Uncertain::cos

**In plain words:** Finds the cosine of an angle. Use it when your formula has this step and the input is a measured value.

**More detail:** The answer is the cosine of the input angle in radians. The [trigonometric derivative](https://en.wikipedia.org/wiki/Differentiation_of_trigonometric_functions) uses minus the sine as the slope. That sign retains the direction of change when later calculations share this input.

**How it fits:** Use [acos](#uncertainacos) to recover the principal angle from a cosine value. Pair this with [sin](#uncertainsin) for coordinates on the unit circle.

**Inputs:**
- None. You call it on a value. The value must be any angle in radians.

**Result:** An uncertain number.

**It fails when:** The value is not any angle in radians. The result is then NaN or infinite. No error is returned.

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

**Sources:** method in `docs/methods/uncertain.md` (kind: derived); no outside source.

### Uncertain::tan

**In plain words:** Finds the tangent of an angle. Use it when your formula has this step and the input is a measured value.

**More detail:** The answer is the tangent of the input angle in radians. The [trigonometric derivative](https://en.wikipedia.org/wiki/Differentiation_of_trigonometric_functions) is the reciprocal of the squared cosine. This makes the propagated spread large near odd multiples of pi/2, where tangent is undefined.

**How it fits:** Use [atan](#uncertainatan) for the inverse on its principal range. Use [atan2](#uncertainatan2) to find direction from two coordinates without first dividing them.

**Inputs:**
- None. You call it on a value. The value must be any angle in radians, but not near an odd multiple of pi/2.

**Result:** An uncertain number.

**It fails when:** The value is not any angle in radians, but not near an odd multiple of pi/2. The result is then NaN or infinite. No error is returned.

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

**Sources:** method in `docs/methods/uncertain.md` (kind: derived); no outside source.

### Uncertain::asin

**In plain words:** Finds the angle whose sine is the value. Use it when your formula has this step and the input is a measured value.

**More detail:** The answer is the principal angle whose sine equals the input best guess. This [inverse trigonometric function](https://en.wikipedia.org/wiki/Inverse_trigonometric_functions) has slope equal to the reciprocal of the square root of 1 minus the squared input. The code marks the slope undefined at both endpoints -1 and 1, although the nominal angles exist there.

**How it fits:** Use [sin](#uncertainsin) for the forward operation. Use [atan2](#uncertainatan2) when both measured coordinates are available and you need the full direction.

**Inputs:**
- None. You call it on a value. The value must be -1 to 1.

**Result:** An uncertain number.

**It fails when:** The value is not -1 to 1. The result is then NaN or infinite. No error is returned.

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

**Sources:** method in `docs/methods/uncertain.md` (kind: derived); no outside source.

### Uncertain::acos

**In plain words:** Finds the angle whose cosine is the value. Use it when your formula has this step and the input is a measured value.

**More detail:** The answer is the principal angle whose cosine equals the input best guess. This [inverse trigonometric function](https://en.wikipedia.org/wiki/Inverse_trigonometric_functions) uses the negative of the arcsine slope. The code marks the slope undefined at -1 and 1, although the nominal angles exist at those endpoints.

**How it fits:** Use [cos](#uncertaincos) for the forward operation. Use [atan2](#uncertainatan2) when coordinate signs should determine the direction.

**Inputs:**
- None. You call it on a value. The value must be -1 to 1.

**Result:** An uncertain number.

**It fails when:** The value is not -1 to 1. The result is then NaN or infinite. No error is returned.

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

**Sources:** method in `docs/methods/uncertain.md` (kind: derived); no outside source.

### Uncertain::atan

**In plain words:** Finds the angle whose tangent is the value. Use it when your formula has this step and the input is a measured value.

**More detail:** The answer is the principal angle whose tangent equals the input best guess. This [inverse trigonometric function](https://en.wikipedia.org/wiki/Inverse_trigonometric_functions) has slope equal to the reciprocal of 1 plus the squared input. The code obtains this factor through a hypotenuse calculation to avoid forming a large square directly.

**How it fits:** Use [tan](#uncertaintan) for the forward operation. Use [atan2](#uncertainatan2) for the direction of two measured coordinates.

**Inputs:**
- None. You call it on a value. The value must be any real number.

**Result:** An uncertain number.

**It fails when:** The value is not any real number. The result is then NaN or infinite. No error is returned.

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

**Sources:** method in `docs/methods/uncertain.md` (kind: derived); no outside source.

### Uncertain::sinh

**In plain words:** Finds the hyperbolic sine of the value. Use it when your formula has this step and the input is a measured value.

**More detail:** The answer is half the difference between the positive and negative exponentials of the input. This [hyperbolic function](https://en.wikipedia.org/wiki/Hyperbolic_functions) has hyperbolic cosine as its slope. The code carries that slope through each stored input contribution.

**How it fits:** Use [asinh](#uncertainasinh) for the inverse operation. Use [cosh](#uncertaincosh) for the corresponding half-sum of exponentials.

**Inputs:**
- None. You call it on a value. The value must be any real number.

**Result:** An uncertain number.

**It fails when:** The value is not any real number. The result is then NaN or infinite. No error is returned.

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

**Sources:** method in `docs/methods/uncertain.md` (kind: derived); no outside source.

### Uncertain::cosh

**In plain words:** Finds the hyperbolic cosine of the value. Use it when your formula has this step and the input is a measured value.

**More detail:** The answer is half the sum of the positive and negative exponentials of the input. This [hyperbolic function](https://en.wikipedia.org/wiki/Hyperbolic_functions) has hyperbolic sine as its slope. Its slope is zero at the origin, so first-order propagation can report zero spread there despite curvature.

**How it fits:** Use [acosh](#uncertainacosh) for the nonnegative inverse. Use [monte_carlo](#monte_carlo) to check a calculation when curvature near zero matters.

**Inputs:**
- None. You call it on a value. The value must be any real number.

**Result:** An uncertain number.

**It fails when:** The value is not any real number. The result is then NaN or infinite. No error is returned.

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

**Sources:** method in `docs/methods/uncertain.md` (kind: derived); no outside source.

### Uncertain::tanh

**In plain words:** Finds the hyperbolic tangent of the value. Use it when your formula has this step and the input is a measured value.

**More detail:** The answer is hyperbolic sine divided by hyperbolic cosine. This [hyperbolic function](https://en.wikipedia.org/wiki/Hyperbolic_functions) has slope equal to 1 minus its squared value. The code evaluates an equivalent expression using a decaying exponential to keep the slope calculation stable for large input magnitudes.

**How it fits:** Use [atanh](#uncertainatanh) for the inverse on inputs strictly between -1 and 1. Use [sinh](#uncertainsinh) when you need the unbounded hyperbolic sine instead.

**Inputs:**
- None. You call it on a value. The value must be any real number.

**Result:** An uncertain number.

**It fails when:** The value is not any real number. The result is then NaN or infinite. No error is returned.

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

**Sources:** method in `docs/methods/uncertain.md` (kind: derived); no outside source.

### Uncertain::asinh

**In plain words:** Finds the inverse hyperbolic sine of the value. Use it when your formula has this step and the input is a measured value.

**More detail:** The answer is the input to hyperbolic sine that would produce this best guess. This [inverse hyperbolic function](https://en.wikipedia.org/wiki/Inverse_hyperbolic_functions) has slope equal to the reciprocal of the square root of 1 plus the squared input. The code evaluates the denominator as a hypotenuse to avoid forming the square directly.

**How it fits:** Use [sinh](#uncertainsinh) for the forward operation. Use [acosh](#uncertainacosh) when your formula calls for the inverse of hyperbolic cosine.

**Inputs:**
- None. You call it on a value. The value must be any real number.

**Result:** An uncertain number.

**It fails when:** The value is not any real number. The result is then NaN or infinite. No error is returned.

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

**Sources:** method in `docs/methods/uncertain.md` (kind: derived); no outside source.

### Uncertain::acosh

**In plain words:** Finds the inverse hyperbolic cosine of the value. Use it when your formula has this step and the input is a measured value.

**More detail:** The answer is the nonnegative input to hyperbolic cosine that would produce this best guess. This [inverse hyperbolic function](https://en.wikipedia.org/wiki/Inverse_hyperbolic_functions) has slope equal to the reciprocal of the square root of the squared input minus 1. The code splits that denominator into two square roots. It marks the slope undefined at 1 and below.

**How it fits:** Use [cosh](#uncertaincosh) for the forward operation. Use [asinh](#uncertainasinh) when your inverse hyperbolic calculation must accept any real input.

**Inputs:**
- None. You call it on a value. The value must be 1 or more.

**Result:** An uncertain number.

**It fails when:** The value is not 1 or more. The result is then NaN or infinite. No error is returned.

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

**Sources:** method in `docs/methods/uncertain.md` (kind: derived); no outside source.

### Uncertain::atanh

**In plain words:** Finds the inverse hyperbolic tangent of the value. Use it when your formula has this step and the input is a measured value.

**More detail:** The answer is the input to hyperbolic tangent that would produce this best guess. This [inverse hyperbolic function](https://en.wikipedia.org/wiki/Inverse_hyperbolic_functions) has slope equal to the reciprocal of 1 minus the squared input. The code requires the input to lie strictly between -1 and 1 for a defined slope.

**How it fits:** Use [tanh](#uncertaintanh) for the forward operation. Check with [monte_carlo](#monte_carlo) if the input spread approaches the endpoints of the valid interval.

**Inputs:**
- None. You call it on a value. The value must be greater than -1 and less than 1.

**Result:** An uncertain number.

**It fails when:** The value is not greater than -1 and less than 1. The result is then NaN or infinite. No error is returned.

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

**Sources:** method in `docs/methods/uncertain.md` (kind: derived); no outside source.

## Special functions

These functions take a reference to an uncertain value.

### erf

**In plain words:** Finds the error function, which gives the chance that a normal measurement falls within a range. Use it when your formula has this step and the input is a measured value.

**More detail:** The answer measures the signed area under a bell-shaped curve from zero to the input. The [error function](https://en.wikipedia.org/wiki/Error_function) has slope equal to twice the exponential of minus the squared input, divided by the square root of pi. The code evaluates the value with libm and carries that directly calculated slope into the result.

**How it fits:** Use [erfc](#erfc) for the complementary area, especially when subtracting this result from 1 would lose small differences. Use [std_dev](#uncertainstd_dev) to read the propagated spread.

**Inputs:**
- `value`: an uncertain number, any real number. It has no unit.

**Result:** An uncertain number.

**It fails when:** The value is not any real number. The result is then NaN or infinite. No error is returned.

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

**Sources:** method in `docs/methods/uncertain.md` (kind: derived); no outside source.

### erfc

**In plain words:** Finds the complementary error function, which is one minus the error function. Use it when your formula has this step and the input is a measured value.

**More detail:** The answer is 1 minus the error function of the input. The [complementary error function](https://en.wikipedia.org/wiki/Error_function) evaluates this quantity directly rather than subtracting a value close to 1. Its slope is the negative of the error-function slope.

**How it fits:** Use [erf](#erf) for the signed area from zero. Read [std_dev](#uncertainstd_dev) after using the complementary result in your formula.

**Inputs:**
- `value`: an uncertain number, any real number. It has no unit.

**Result:** An uncertain number.

**It fails when:** The value is not any real number. The result is then NaN or infinite. No error is returned.

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

**Sources:** method in `docs/methods/uncertain.md` (kind: derived); no outside source.

### gamma

**In plain words:** Finds the gamma function, which extends the factorial to real numbers. Use it when your formula has this step and the input is a measured value.

**More detail:** The answer extends the factorial pattern to inputs beyond whole numbers. The [gamma function](https://en.wikipedia.org/wiki/Gamma_function) at a positive whole number equals the factorial of one less than that number. Its slope is gamma times the [digamma function](https://en.wikipedia.org/wiki/Digamma_function), the rate of change of the logarithm of its magnitude. The code uses recurrence and series for digamma, with reflection for large negative inputs. Zero and negative whole numbers are poles, where a finite value is not defined.

**How it fits:** Use [powf](#uncertainpowf) for ordinary powers rather than factorial-like growth. Use [monte_carlo](#monte_carlo) to check a formula when its input spread approaches a pole.

**Inputs:**
- `value`: an uncertain number, not zero and not a negative whole number. It has no unit.

**Result:** An uncertain number.

**It fails when:** The value is not not zero and not a negative whole number. The result is then NaN or infinite. No error is returned.

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

**Sources:** method in `docs/methods/uncertain.md` (kind: algorithm); no outside source.

## Shared inputs and covariance

Two values that depend on the same input move together. Covariance (how two values change together) and correlation (the same, scaled from -1 to 1) measure this.

### covariance

**In plain words:** Tells you how much two results move together. Use it when you add or compare results that share an input.

**More detail:** The answer is positive when shared inputs tend to move both results in the same direction, and negative when they move them in opposite directions. The [covariance calculation](https://en.wikipedia.org/wiki/Covariance) matches shared input identities and sums the products of their slope-times-spread contributions. Inputs that the two values do not share contribute nothing.

**How it fits:** Use [correlation](#correlation) to compare the relationship without units. Use [covariance_matrix](#covariance_matrix) to collect these relationships for several results.

**Inputs:**
- `a`: an uncertain number.
- `b`: an uncertain number.

**Result:** The covariance, in the unit of `a` times the unit of `b`.

**It fails when:** It does not fail. A NaN input gives NaN.

**Method:** It sums, over the shared inputs, the two derivatives times the input variance.

**Sources:** method in `docs/methods/uncertain.md` (kind: derived); no outside source.

### correlation

**In plain words:** Tells you how strongly two results move together, as a number from -1 to 1. Use it to see if two results are linked.

**More detail:** The answer scales covariance by both standard deviations to describe a relationship without units. This is the [Pearson correlation coefficient](https://en.wikipedia.org/wiki/Pearson_correlation_coefficient). The code falls back to scaling individual contributions when the direct ratio overflows or underflows, and bounds a numerical result between -1 and 1. Zero uncertainty on either side gives NaN because the ratio has no defined value.

**How it fits:** Use [covariance](#covariance) when you need a relationship in the product of the units. Use [correlated_values](#correlated_values) to construct inputs from known covariances.

**Inputs:**
- `a`: an uncertain number.
- `b`: an uncertain number.

**Result:** The correlation coefficient. It has no unit.

**It fails when:** It does not fail. A value with zero uncertainty gives NaN.

**Method:** It divides the covariance by the product of the two standard deviations.

**Sources:** method in `docs/methods/uncertain.md` (kind: derived); no outside source.

### covariance_matrix

**In plain words:** Gives a table of how every pair in a list of results moves together. Use it to keep the full picture of a set of results.

**More detail:** The returned table places each value's variance on its diagonal and each pair's covariance elsewhere. A [covariance matrix](https://en.wikipedia.org/wiki/Covariance_matrix) keeps the supplied value order for both rows and columns. The code calculates each pair once and copies it to the matching position across the diagonal.

**How it fits:** Pass the table and matching best guesses to [correlated_values](#correlated_values) to start a later calculation with the same relationships. Use [covariance](#covariance) when you only need one pair.

**Inputs:**
- `values`: a slice of uncertain numbers. It can be empty.

**Result:** A square table (list of lists) with one row for each value.

**It fails when:** It does not fail.

**Method:** It finds the covariance of each pair.

**Sources:** method in `docs/methods/uncertain.md` (kind: definition); no outside source.

### correlated_values

**In plain words:** Makes a set of measured values that you know move together. Use it when you have a covariance table from an earlier fit or measurement.

**More detail:** The results have the supplied best guesses and share base inputs so their covariances reproduce the table. [Cholesky factorisation](https://en.wikipedia.org/wiki/Cholesky_decomposition) splits the table into a lower triangular table and its transpose. Each row then gives the weights of shared independent inputs. The code checks symmetry and small negative residuals with a tolerance of 1e-12 times the largest absolute table entry.

**How it fits:** Use [new](#uncertainnew) instead for independent measurements. After calculating with these results, inspect their relationships with [covariance_matrix](#covariance_matrix).

**Inputs:**
- `nominals`: the best guesses, any `f64`.
- `cov`: a square table of covariances. It must be as wide as `nominals`, symmetric and positive semidefinite.

**Result:** A list of uncertain numbers, one for each nominal.

**It fails when:** The table has the wrong size (`DimensionMismatch`), has an entry that is not finite (`NonFiniteCovariance`), is not symmetric (`NotSymmetric`) or is not positive semidefinite (`NotPositiveSemidefinite`).

**Method:** It splits the table with a Cholesky factorisation and builds each value from shared base inputs.

**Sources:** method in `docs/methods/uncertain.md` (kind: derived); no outside source.

## Numeric propagation

Use this when you have a formula that you cannot write with the functions above.

### Uncertain::propagate_numeric

**In plain words:** Carries uncertainty through any formula that you write as a Rust function. Use it when no ready function fits the formula.

**More detail:** The answer uses your formula at the input best guesses and estimates how each input changes it. A [central difference](https://en.wikipedia.org/wiki/Finite_difference) subtracts the formula values at nearby lower and upper inputs, then divides by their separation. The code combines these estimated slopes with the existing shared input slopes. Without supplied steps, it uses the cube root of machine epsilon times the absolute input value. Step choice trades rounding error against error from curvature.

**How it fits:** Use built-in functions such as [hypot](#uncertainhypot) when available to avoid estimating their slopes. Use [UncertainN::propagate](#uncertainnpropagate) for automatic differentiation with fixed storage, or [monte_carlo](#monte_carlo) to check curvature effects.

**Inputs:**
- `inputs`: the uncertain inputs, as an array of references.
- `steps`: a small step for each input, or `None` to choose one. An input that is zero and uncertain needs its own step. A step must be more than zero and finite.
- `f`: your function. It takes the numbers and gives a number or your own error.

**Result:** An uncertain number.

**It fails when:** An input is zero and uncertain, and has no step (`StepRequired`). A step is not valid (`InvalidStep`). Your function gives a value that is not finite (`NonFiniteResult`). Your own error is passed on unchanged.

**Method:** It calls your function at two points near each input, and estimates the slope by the central difference.

**Sources:** method in `docs/methods/numeric.md` (kind: derived); no outside source.

## Fixed-size values

`UncertainN` keeps a fixed number of inputs. It needs no memory allocation, and it works with `f32` and `f64`. Its functions return `None` in place of an error.

### UncertainN::input

**In plain words:** Makes a measured value for a fixed-size calculation. Use it for each input that you measured.

**More detail:** The result stores a measured value in a fixed set of input slots without allocating memory. The chosen slot has slope 1 and carries this measurement's spread. In [first-order propagation](https://en.wikipedia.org/wiki/Propagation_of_uncertainty), the same slot represents the same independent input throughout a calculation. Use distinct slots for independent measurements and consistent spreads whenever a slot is shared.

**How it fits:** Use [UncertainN::exact](#uncertainnexact) for constants. Use [UncertainN::correlated](#uncertainncorrelated) when a covariance table specifies shared measurement effects.

**Inputs:**
- `index`: the place of the input. It must be less than N.
- `nominal`: the best guess, any number.
- `std_dev`: the uncertainty, zero or more, not NaN.

**Result:** `Some` value, or `None`.

**It fails when:** `index` is N or more, or `std_dev` is negative or NaN. The result is `None`.

**Method:** It stores the value with derivative 1 in slot `index`.

**Sources:** method in `docs/methods/fixed.md` (kind: definition); no outside source.

### UncertainN::exact

**In plain words:** Makes a constant for a fixed-size calculation.

**More detail:** The result stores a constant in the fixed-size representation with no input contribution. All its slots have zero slopes, so [first-order propagation](https://en.wikipedia.org/wiki/Propagation_of_uncertainty) adds no spread from this value. It needs no memory allocation.

**How it fits:** Use [UncertainN::input](#uncertainninput) for a measurement. Constants can also fill an output slice before a call to [add_batch](#add_batch).

**Inputs:**
- `value`: any number.

**Result:** A value with uncertainty zero.

**It fails when:** It does not fail.

**Method:** It stores the value with all derivatives zero.

**Sources:** method in `docs/methods/fixed.md` (kind: definition); no outside source.

### UncertainN::exact_i64

**In plain words:** Makes a whole-number constant without rounding it.

**More detail:** `UncertainN::exact_i64(value)` takes an `i64` directly and returns a
`Result`. It accepts `2^53`, rejects `2^53 + 1` and its negative, and accepts
`i64::MIN` because -2^63 is exact. `i64::MAX` is refused. The error is
`UncertainError::InexactInteger(value)` and its message names the original input.

**How it fits:** Use `UncertainN::from(value)` for an `i32` with no caller cast.
The fixed-size `From<i32>` implementation is for `f64`; its checked `i64`
constructor also supports `f32` and uses that type's precision.

**Inputs:** A signed whole number in the same units as the calculation.

**Result:** The same nominal whole number with standard deviation zero.

**It fails when:** The destination float would round the integer.

**Method:** Check the significant binary digits before converting.

**Sources:** method in `docs/methods/fixed.md` (kind: definition); no outside source.

### UncertainN::from_fraction

**In plain words:** Makes a constant from an exact fraction such as 1/3. Use it to scale a measured value by an exact ratio.

**More detail:** The value is rounded one time to the float type, so it can differ from the fraction by one rounding. It has no uncertainty. Example: a measured length of 9 with standard deviation 0.3, times 1/3, gives 3 with standard deviation 0.1.

**How it fits:** Use [exact](#uncertainnexact) when you already hold a float.

**Inputs:**
- `fraction`: an exact `Fraction` (re-exported from `ricemath-core`).

**Result:** `Some` constant with uncertainty zero, or `None`.

**It fails when:** `Fraction::to_float` gives `None`, for example a fraction out of the `f32` range.

**Method:** It rounds the fraction one time and stores it with no input identity.

**Sources:** method in `docs/methods/fixed.md` (kind: definition); no outside source.

### UncertainN::correlated

**In plain words:** Makes a set of fixed-size values that move together, from a covariance table.

**More detail:** The returned values share fixed input slots so that their covariances reproduce the supplied table. The [Cholesky factorisation](https://en.wikipedia.org/wiki/Cholesky_decomposition) supplies the weights of these shared inputs without memory allocation. Its checking tolerance is the larger of 1e-12 and 64 times the type's machine epsilon, multiplied by the largest absolute table entry. This accounts for the different rounding precision of f32 and f64.

**How it fits:** Use [UncertainN::input](#uncertainninput) for independent measurements with chosen slots. Use [correlated_values](#correlated_values) for a set whose size is chosen while the program runs.

**Inputs:**
- `nominals`: N best guesses.
- `cov`: an N by N table. It must be finite, symmetric and positive semidefinite.

**Result:** `Some` array of N values, or `None`.

**It fails when:** An entry is not finite, the table is not symmetric, or it is not positive semidefinite. The result is `None`.

**Method:** It uses a Cholesky factorisation of the table.

**Sources:** method in `docs/methods/fixed.md` (kind: derived); no outside source.

### UncertainN::propagate

**In plain words:** Carries uncertainty through a formula that you write with dual numbers (numbers that carry their slope). Use it for a custom formula with exact slopes.

**More detail:** The answer carries both the formula value and its local response to every shared input. [Automatic differentiation](https://en.wikipedia.org/wiki/Automatic_differentiation) runs your formula once on dual numbers that carry values and slopes together. The chain rule then combines those slopes with the input slots. This avoids a finite-difference step, but the uncertainty calculation remains first order.

**How it fits:** Use [UncertainN::propagate_many](#uncertainnpropagate_many) when one formula returns several related answers. Use [propagate_numeric](#uncertainpropagate_numeric) when your function accepts ordinary numbers instead of dual numbers.

**Inputs:**
- `inputs`: K fixed-size values, as references.
- `f`: your function on dual numbers. It gives a dual number or your error.

**Result:** A fixed-size value, or your error.

**It fails when:** Your function returns an error. The error is passed on unchanged.

**Method:** It runs your function once, and combines the slopes with the input slopes.

**Sources:** method in `docs/methods/propagate.md` (kind: derived); no outside source.

### UncertainN::propagate_many

**In plain words:** Like `propagate`, but the formula gives several results. The results keep their shared inputs.

**More detail:** The results retain the relationships caused by their shared inputs. [Automatic differentiation](https://en.wikipedia.org/wiki/Automatic_differentiation) evaluates the formula once and carries a separate set of slopes for every output. The code combines each output's slopes with the same input slots, so later comparisons preserve covariance.

**How it fits:** Use [UncertainN::propagate](#uncertainnpropagate) for one output. Use [covariance_batch](#covariance_batch) to compare pairs of fixed-size results afterward.

**Inputs:**
- `inputs`: K fixed-size values.
- `f`: your function. It gives M dual numbers or your error.

**Result:** An array of M fixed-size values, or your error.

**It fails when:** Your function returns an error. No partial result is given.

**Method:** It runs your function once, and combines the slopes for each output.

**Sources:** method in `docs/methods/propagate.md` (kind: derived); no outside source.

## Batch functions

These functions work on whole slices of `UncertainN` values at once. All slices must have the same length. An empty slice is allowed.

### add_batch

**In plain words:** Adds two lists of values, item by item. Use it for many calculations of the same kind.

**More detail:** Each output is the sum of the corresponding two inputs, with their shared input effects retained. The [chain rule](https://en.wikipedia.org/wiki/Chain_rule) adds the two input slopes. The code processes fixed-size chunks and gives the same bits as the corresponding scalar operation. It accepts empty slices and checks lengths before writing any result.

**How it fits:** Make the input values with [UncertainN::input](#uncertainninput) first. Use [sub_batch](#sub_batch) for the related arithmetic operation, or [batch_kernel](#batch_kernel) to report the selected calculation code.

**Inputs:**
- `a`: the first slice.
- `b`: the second slice.
- `out`: the slice for the results.

**Result:** The results are written to `out`. The function gives `Ok`.

**It fails when:** The three slices have different lengths (`LengthMismatch`). Nothing is written then.

**Method:** It does the same as the scalar operator, item by item, with a fast kernel if one is on.

**Sources:** method in `docs/methods/open-points.md` (kind: definition); no outside source.

### sub_batch

**In plain words:** Subtracts two lists of values, item by item. Use it for many calculations of the same kind.

**More detail:** Each output is the difference of the corresponding two inputs, with their shared input effects retained. The [chain rule](https://en.wikipedia.org/wiki/Chain_rule) subtracts the second input slope from the first. The code processes fixed-size chunks and gives the same bits as the corresponding scalar operation. It accepts empty slices and checks lengths before writing any result.

**How it fits:** Make the input values with [UncertainN::input](#uncertainninput) first. Use [add_batch](#add_batch) for the related arithmetic operation, or [batch_kernel](#batch_kernel) to report the selected calculation code.

**Inputs:**
- `a`: the first slice.
- `b`: the second slice.
- `out`: the slice for the results.

**Result:** The results are written to `out`. The function gives `Ok`.

**It fails when:** The three slices have different lengths (`LengthMismatch`). Nothing is written then.

**Method:** It does the same as the scalar operator, item by item, with a fast kernel if one is on.

**Sources:** method in `docs/methods/open-points.md` (kind: definition); no outside source.

### mul_batch

**In plain words:** Multiplies two lists of values, item by item. Use it for many calculations of the same kind.

**More detail:** Each output is the product of the corresponding two inputs, with their shared input effects retained. The [chain rule](https://en.wikipedia.org/wiki/Chain_rule) multiplies each input slope by the other value and adds the contributions. The code processes fixed-size chunks and gives the same bits as the corresponding scalar operation. It accepts empty slices and checks lengths before writing any result.

**How it fits:** Make the input values with [UncertainN::input](#uncertainninput) first. Use [div_batch](#div_batch) for the related arithmetic operation, or [batch_kernel](#batch_kernel) to report the selected calculation code.

**Inputs:**
- `a`: the first slice.
- `b`: the second slice.
- `out`: the slice for the results.

**Result:** The results are written to `out`. The function gives `Ok`.

**It fails when:** The three slices have different lengths (`LengthMismatch`). Nothing is written then.

**Method:** It does the same as the scalar operator, item by item, with a fast kernel if one is on.

**Sources:** method in `docs/methods/open-points.md` (kind: definition); no outside source.

### div_batch

**In plain words:** Divides two lists of values, item by item. Use it for many calculations of the same kind.

**More detail:** Each output is the quotient of the corresponding two inputs, with their shared input effects retained. The [chain rule](https://en.wikipedia.org/wiki/Chain_rule) divides the numerator slope by the denominator, then subtracts the numerator times the denominator slope divided by the squared denominator. The code processes fixed-size chunks and gives the same bits as the corresponding scalar operation. It accepts empty slices and checks lengths before writing any result.

**How it fits:** Make the input values with [UncertainN::input](#uncertainninput) first. Use [mul_batch](#mul_batch) for the related arithmetic operation, or [batch_kernel](#batch_kernel) to report the selected calculation code.

**Inputs:**
- `a`: the first slice.
- `b`: the second slice.
- `out`: the slice for the results.

**Result:** The results are written to `out`. The function gives `Ok`.

**It fails when:** The three slices have different lengths (`LengthMismatch`). Nothing is written then.

**Method:** It does the same as the scalar operator, item by item, with a fast kernel if one is on.

**Sources:** method in `docs/methods/open-points.md` (kind: definition); no outside source.

### covariance_batch

**In plain words:** Finds how pairs of items move together, item by item.

**More detail:** Each output number describes how the corresponding pair of values moves together. The [covariance method](https://en.wikipedia.org/wiki/Covariance) sums the products of the two slope-times-spread contributions over their shared slots. It preserves the scalar calculation's order and checks all lengths before writing.

**How it fits:** Use [variance_batch](#variance_batch) when each value is compared with itself. Call [mul_batch](#mul_batch) first when you want covariances between calculated products.

**Inputs:**
- `a`: the first slice.
- `b`: the second slice.
- `out`: the slice of numbers for the results.

**Result:** The covariances are written to `out`.

**It fails when:** The three slices have different lengths (`LengthMismatch`).

**Method:** It computes the covariance of `a[k]` and `b[k]` for each k.

**Sources:** same method as `UncertainN::covariance`.

### variance_batch

**In plain words:** Finds the spread of each item in a list.

**More detail:** Each output is a spread in squared units for the corresponding input value. The [variance calculation](https://en.wikipedia.org/wiki/Variance) is the covariance calculation with that value on both sides. The code delegates to the covariance batch, including its length checks before any writes.

**How it fits:** Use [covariance_batch](#covariance_batch) to compare two different slices. Call this after [add_batch](#add_batch) when you need the spread of a group of sums.

**Inputs:**
- `values`: the slice.
- `out`: the slice of numbers for the results. It must have the same length.

**Result:** The variances are written to `out`.

**It fails when:** The two slices have different lengths (`LengthMismatch`).

**Method:** It is the covariance batch of the slice with itself.

**Sources:** same method as `UncertainN::variance`.

### batch_kernel

**In plain words:** Tells you which fast code the batch functions use on this machine. Use it for reports and checks.

**More detail:** The returned text identifies the calculation code selected when the program was built. A [kernel](https://en.wikipedia.org/wiki/Subroutine) here is the routine used repeatedly for a group of values. This call reads a fixed choice; it does not benchmark or choose a different implementation while running.

**How it fits:** Call this when reporting results from [add_batch](#add_batch) or [covariance_batch](#covariance_batch). The batch operations choose their code without a preceding call to this function.

**Inputs:**
- None.

**Result:** A name: `x86-64-v3 avx2`, `aarch64 neon` or `scalar`.

**It fails when:** It does not fail.

**Method:** It reads the kernel that was chosen at build time.

**Sources:** method in `docs/methods/batch.md` (kind: definition); no outside source.

## Monte Carlo check

Monte Carlo means that the computer tries many random inputs. It is a slow but simple check of the fast method.

### monte_carlo

**In plain words:** Tries many random inputs through your formula. Use it to check that the quick method is good for your formula. The feature `mc` must be on.

**More detail:** The summary describes the formula values from repeated random input trials. This [Monte Carlo method](https://en.wikipedia.org/wiki/Monte_Carlo_method) uses Cholesky factorisation to preserve the input covariances in normal draws. The [Box–Muller transform](https://en.wikipedia.org/wiki/Box%E2%80%93Muller_transform) makes those normal draws from uniform random numbers. The code averages the outputs, uses samples minus 1 for the variance divisor, and sorts outputs to select the 2.5 % and 97.5 % points by nearest rank. Normal draws have no fixed bounds, so your formula must handle values outside a narrow interval around each best guess.

**How it fits:** Create independent inputs with [new](#uncertainnew), or related inputs with [correlated_values](#correlated_values). Calculate the first-order answer separately, then use [McResult::agrees_with](#mcresultagrees_with) to compare the summaries.

**Inputs:**
- `inputs`: the uncertain inputs, as a slice. It can be empty.
- `f`: your function. It takes the numbers and gives one number.
- `samples`: how many tries. Use 2 or more.
- `seed`: any `u64`. The same seed gives the same result.

**Result:** A `McResult` with the number of samples, mean, standard deviation, and the 2.5 % and 97.5 % points.

**It fails when:** It gives NaN in all fields but `samples` when `samples` is 0, or when the covariance of the inputs cannot be factored. No error is returned.

**Method:** It draws from a normal distribution with the covariance of the inputs, and summarises the results of your function.

**Sources:** method in `docs/methods/mc.md` (kind: algorithm); algorithm: JCGM, JCGM 101:2008, Evaluation of measurement data - Supplement 1 to the Guide to the expression of uncertainty in measurement - Propagation of distributions using a Monte Carlo method (2008), locator missing, not read.

### McResult::agrees_with

**In plain words:** Tells you if the quick method and the Monte Carlo method give the same spread. Use it after `monte_carlo`.

**More detail:** The answer checks agreement of both the spread and the centre of the two results. The [Monte Carlo comparison](https://en.wikipedia.org/wiki/Monte_Carlo_method) allows each absolute difference to be at most rel_tol times the sampled standard deviation. It compares the linear standard deviation with the sampled standard deviation, and the nominal value with the sampled mean. It does not compare the two percentile endpoints.

**How it fits:** Call [monte_carlo](#monte_carlo) first with the same formula and inputs used for the linear result. Read [nominal](#uncertainnominal) and [std_dev](#uncertainstd_dev) directly when you want to inspect why a comparison failed.

**Inputs:**
- `linear`: the uncertain result from the quick method, in the same unit.
- `rel_tol`: the allowed difference as a fraction of the Monte Carlo spread. Zero or more, not NaN.

**Result:** `true` or `false`.

**It fails when:** It returns `false` when a value is NaN or the tolerance is NaN.

**Method:** It compares the two standard deviations, and the two means, within the tolerance.

**Sources:** method in `docs/methods/mc.md` (kind: definition); no outside source.

## Fits of data with uncertainties

A fit gives the best values of the parameters and a covariance table. Keep the table: it holds the links between the parameters. Units: the results are in the units of `y` and `x`. Each call has a plain form first (`scale_by_reduced_chi2 = false`) and the option of scaling by chi squared after.

### fit_line_weighted

**In plain words:** Fits a straight line through points whose y values have known uncertainties. Use it for the usual calibration line.

**More detail:** Weighted least squares gives each point the weight 1 / sy squared. The [least-squares method](https://en.wikipedia.org/wiki/Weighted_least_squares) has a closed form. The result holds the intercept and slope, their covariance table, chi squared and the degrees of freedom.

**How it fits:** Pass the answer to [fit_parameters](#fit_parameters) when later calculations must keep the link between slope and intercept. Use [fit_line_york](#fit_line_york) when x is uncertain too.

**Inputs:**
- `x`, `y`: the points, finite numbers.
- `sy`: the standard uncertainty of each `y`, above 0, in the unit of `y`.
- `scale_by_reduced_chi2`: `false` for the plain call. `true` multiplies the covariance by chi squared divided by the degrees of freedom.
- `params`: output `[intercept, slope]`.
- `cov`: output `[var a, cov ab, cov ab, var b]`.

**Result:** A `FitStats` with `chi2`, `dof` and `scale`.

**It fails when:** Fewer than 2 points (`TooFewPoints`), slices of different length (`DimensionMismatch`), a value that is not finite (`NonFinite`), an uncertainty that is 0, negative or not finite (`InvalidUncertainty`), all x equal (`Singular`), or scaling with 2 points (`NoDegreesOfFreedom`).

**Method:** It solves the weighted normal equations about the weighted mean of x. Example: `fit_line_weighted(&x, &y, &sy, false, &mut p, &mut c)`.

**Sources:** method in `docs/methods/fit.md` (kind: derived); no outside source.

### fit_line_york

**In plain words:** Fits a straight line when both x and y have uncertainties, even when the two errors of a point are linked.

**More detail:** The sum minimised is the chi squared with the true x of each point removed, where the variance of a point is sy squared plus slope squared times sx squared, minus twice the slope times the correlation times sx times sy. The slope comes from the stationarity condition by iteration (the York equations, derived here from the least-squares condition). The covariance table is twice the inverse of the second derivatives of the sum.

**How it fits:** With sx equal to 0 everywhere it gives the same line as [fit_line_weighted](#fit_line_weighted). Pass the answer to [fit_parameters](#fit_parameters) to keep the correlation.

**Inputs:**
- `x`, `y`: the points.
- `sx`: uncertainty of each `x`, 0 or more.
- `sy`: uncertainty of each `y`, above 0.
- `rho`: `None` for independent errors, or one correlation per point, between -1 and 1 (not including them).
- `scale_by_reduced_chi2`: `false` for the plain call.
- `params`, `cov`: outputs as in `fit_line_weighted`.

**Result:** A `FitStats` with `chi2`, `dof` and `scale`.

**It fails when:** The errors of `fit_line_weighted`, a negative `sx` or a correlation of -1 or 1 or more (`InvalidUncertainty`), or no settling after 1000 steps (`NoConvergence`).

**Method:** It iterates the slope until it changes by less than 1e-14 relative.

**Sources:** method in `docs/methods/fit.md` (kind: algorithm); no outside source.

### fit_polynomial

**In plain words:** Fits a polynomial of a degree you choose through points with y uncertainties.

**More detail:** It is [weighted least squares](https://en.wikipedia.org/wiki/Polynomial_regression) with the powers of x as basis. The normal equations are solved by a Cholesky factorisation. Accuracy falls for high degrees; shift x to its mean first.

**How it fits:** Use [fit_line_weighted](#fit_line_weighted) for degree 1 without work memory. Use [fit_linear_model](#fit_linear_model) for other basis functions.

**Inputs:**
- `x`, `y`, `sy`: as in `fit_line_weighted`.
- `degree`: the highest power.
- `scale_by_reduced_chi2`: `false` for the plain call.
- `params`: output, `degree + 1` coefficients from the lowest power.
- `cov`: output, `(degree + 1)` squared entries, row by row.
- `work`: scratch memory of `work_len_normal(degree + 1)` numbers.

**Result:** A `FitStats`.

**It fails when:** Fewer points than `degree + 1` (`TooFewPoints`), wrong slice lengths (`DimensionMismatch`), a short `work` (`WorkTooSmall`), and the errors of `fit_line_weighted`.

**Method:** It builds the normal equations and solves them with a Cholesky factorisation.

**Sources:** method in `docs/methods/fit.md` (kind: derived); no outside source.

### fit_linear_model

**In plain words:** Fits any model that is a sum of parameters times known basis functions, for example `1`, `x` and `sin(x)`.

**More detail:** You give the table of basis functions at each point. It is [linear least squares](https://en.wikipedia.org/wiki/Linear_least_squares) with weights 1 / sy squared.

**How it fits:** Use [fit_gls](#fit_gls) when the errors of y are linked. Use [fit_polynomial](#fit_polynomial) for plain powers.

**Inputs:**
- `design`: the table, `n` rows by `p` columns, row by row.
- `p`: the number of parameters.
- `y`, `sy`: data and uncertainties.
- `scale_by_reduced_chi2`: `false` for the plain call.
- `params`, `cov`: outputs of `p` and `p * p` numbers.
- `work`: scratch memory of `work_len_normal(p)` numbers.

**Result:** A `FitStats`.

**It fails when:** A table of the wrong size (`DimensionMismatch`), dependent columns (`Singular`), and the errors of `fit_polynomial`.

**Method:** It builds the normal equations and solves them with a Cholesky factorisation.

**Sources:** method in `docs/methods/fit.md` (kind: derived); no outside source.

### fit_gls

**In plain words:** Fits a linear model when the errors of the y values are linked, with a full covariance table of the data.

**More detail:** [Generalised least squares](https://en.wikipedia.org/wiki/Generalized_least_squares) minimises the residual vector times the inverse covariance times the residual. The data and the design table are whitened by the Cholesky factor of the data covariance; then it is ordinary least squares.

**How it fits:** With a diagonal data covariance it gives the same result as [fit_linear_model](#fit_linear_model).

**Inputs:**
- `design`, `p`, `y`: as in `fit_linear_model`.
- `cov_y`: covariance table of `y`, `n` by `n`, in the unit of `y` squared. Only the lower triangle is read.
- `scale_by_reduced_chi2`: `false` for the plain call.
- `params`, `cov`: outputs.
- `work`: scratch memory of `work_len_gls(n, p)` numbers.

**Result:** A `FitStats`.

**It fails when:** A data covariance that is not positive definite (`NotPositiveDefinite`), and the errors of `fit_linear_model`.

**Method:** It whitens with the Cholesky factor and solves the normal equations.

**Sources:** method in `docs/methods/fit.md` (kind: derived); no outside source.

### line_predict

**In plain words:** Gives the value of a fitted line at one x, with its uncertainty.

**More detail:** The variance is var a plus 2 x cov ab plus x squared var b, so the link between slope and intercept is kept. A point inside the data has a smaller uncertainty than the two parameters alone suggest.

**How it fits:** Pass the `params` and `cov` of [fit_line_weighted](#fit_line_weighted) or [fit_line_york](#fit_line_york). It needs no memory allocation.

**Inputs:**
- `params`: `[intercept, slope]`.
- `cov`: the 2 by 2 covariance table, row by row.
- `x`: where to predict.

**Result:** A pair: the value and its standard uncertainty.

**It fails when:** It does not fail. A tiny negative variance from rounding is taken as 0.

**Method:** It evaluates the quadratic form of the covariance table.

**Sources:** method in `docs/methods/fit.md` (kind: derived); no outside source.

### fit_parameters

**In plain words:** Turns fitted parameters and their covariance table into uncertain numbers that stay linked.

**More detail:** It calls [correlated_values](#correlated_values). Every later calculation with the numbers then keeps the correlation. A nonlinear fit from the library optim-small gives best values and a covariance table: pass them here in the same way.

**How it fits:** Use it after any fit of this section, or after a fit from another library.

**Inputs:**
- `params`: the best values.
- `cov`: the covariance table, `p * p` numbers, row by row.

**Result:** A list of uncertain numbers.

**It fails when:** A table of the wrong size (`DimensionMismatch`), or the errors of `correlated_values`.

**Method:** It builds the numbers from shared base inputs with a Cholesky factorisation.

**Sources:** method in `docs/methods/fit.md` (kind: definition); no outside source.

### work_len_normal

**In plain words:** Tells how much scratch memory `fit_polynomial` and `fit_linear_model` need.

**More detail:** The answer is `p * p` numbers for `p` parameters.

**How it fits:** Use it to size the `work` slice before the fit.

**Inputs:**
- `p`: the number of parameters.

**Result:** A count of numbers.

**It fails when:** It does not fail.

**Method:** It multiplies `p` by `p`.

**Sources:** method in `docs/methods/fit.md` (kind: definition); no outside source.

### work_len_gls

**In plain words:** Tells how much scratch memory `fit_gls` needs.

**More detail:** The answer is `n * n + n * p + n + p * p` numbers for `n` points and `p` parameters.

**How it fits:** Use it to size the `work` slice before the fit.

**Inputs:**
- `n`: the number of points.
- `p`: the number of parameters.

**Result:** A count of numbers.

**It fails when:** It does not fail.

**Method:** It adds the sizes of the four scratch tables.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-uncertain/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-uncertain/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

**Sources:** method in `docs/methods/fit.md` (kind: definition); no outside source.

### fit_line_bces

**In plain words:** Fits a straight line `y = a + b x` when x and y have errors, with one of four BCES estimators (y on x, x on y, bisector, orthogonal). The scatter around the line may be larger than the errors.

**More detail:** The estimators are the moment estimators of Akritas and Bershady (1996): the variances and the covariance of the data are corrected by the sums of the error variances. The variances of slope and intercept are for large `n`. The orthogonal line changes with the scale of the axes. Module `line_scatter`.

**How it fits:** Use [fit_line_scatter_ml](#fit_line_scatter_ml) when the scatter itself is wanted with a likelihood.

**Example:** `fit_line_bces(&x, &y, &[0.1; 5], &[0.2; 5], None, BcesLine::YOnX, &mut p, &mut c)` gives `p = [a, b]` and `c = [var a, cov ab, cov ab, var b]`.

**Inputs:** `x`, `y`; `sx`, `sy` (0 or more); `rho` (`None` or one correlation per point); `line`; outputs `params`, `cov`.

**Result:** `BcesStats` with `mean_x`, `mean_y` and `intrinsic_variance` (can be negative).

**It fails when:** Fewer than 3 points (`TooFewPoints`), different lengths (`DimensionMismatch`), a non-finite value (`NonFinite`), a negative error or a correlation outside (-1, 1) (`InvalidUncertainty`), or a corrected variance or covariance that is not above 0 where the line needs it (`Singular`).

**Other languages:** C has `rm_uncertain_fit_line_bces`. C# / Java / Python have FitLineBces / fitLineBces / fit_line_bces (see their pages). R has `fit_line_bces` (see [the R page](https://github.com/ricemath/ricemath-uncertain/blob/main/r/README.md)). Perl has the weighted mean functions, the fit functions and the line fits with scatter (see the page [Perl](../perl.md)). MATLAB has `ricemath.uncertain.fit_line_bces` (see [the MATLAB page](../matlab.md)). Fortran has `rm_uncertain_fit_line_bces` (see [the Fortran page](https://github.com/ricemath/ricemath-uncertain/blob/main/fortran/README.md)). COBOL has the C function of the same name, with the `rm_uncertain_` prefix (see [the COBOL page](https://github.com/ricemath/ricemath-uncertain/blob/main/cobol/README.md)). The pyo3 package has no fit functions yet.

**Sources:** method in `docs/methods/line_scatter.md` (kind: algorithm); algorithm: Akritas, Michael G., Linear Regression for Astronomical Data with Measurement Errors and Intrinsic Scatter (1996), locator Eq. 9-14, 22-31, read directly.

### line_chi2

**In plain words:** Chi squared of a given line when the points have errors in both variables and the scatter in y is known.

**Example:** `line_chi2(&x, &y, &sx, &sy, None, &[0.0, 1.0], 0.0)` is the sum of squared residuals over `sy^2 + b^2 sx^2`.

**Inputs:** the data, `params = [a, b]`, `intrinsic_sd` (0 or more, unit of y).

**Result:** Chi squared (no unit).

**It fails when:** The input errors of `fit_line_york`, a negative `intrinsic_sd` (`InvalidUncertainty`), or a non-finite parameter (`NonFinite`).

**Other languages:** C has `rm_uncertain_line_chi2`. C# / Java / Python have LineChi2 / lineChi2 / line_chi2 (see their pages). R has `line_chi2` (see [the R page](https://github.com/ricemath/ricemath-uncertain/blob/main/r/README.md)). Perl has the weighted mean functions, the fit functions and the line fits with scatter (see the page [Perl](../perl.md)). MATLAB has `ricemath.uncertain.line_chi2` (see [the MATLAB page](../matlab.md)). Fortran has `rm_uncertain_line_chi2` (see [the Fortran page](https://github.com/ricemath/ricemath-uncertain/blob/main/fortran/README.md)). COBOL has the C function of the same name, with the `rm_uncertain_` prefix (see [the COBOL page](https://github.com/ricemath/ricemath-uncertain/blob/main/cobol/README.md)). The pyo3 package has no fit functions yet.

**Sources:** method in `docs/methods/line_scatter.md` (kind: derived); see-also: Tremaine, Scott, The slope of the black-hole mass versus velocity dispersion correlation (2002), locator missing, not read.

### line_ln_likelihood

**In plain words:** Natural logarithm of the likelihood of a line with scatter in y, for a flat distribution of the true x.

**Example:** `line_ln_likelihood(&x, &y, &sx, &sy, None, &[0.0, 1.0], 0.0)`.

**Inputs and failures:** As [line_chi2](#line_chi2).

**Result:** `-(1/2) sum (ln(2 pi V) + r^2 / V)`.

**Other languages:** C has `rm_uncertain_line_ln_likelihood`. C# / Java / Python have LineLnLikelihood / lineLnLikelihood / line_ln_likelihood (see their pages). R has `line_ln_likelihood` (see [the R page](https://github.com/ricemath/ricemath-uncertain/blob/main/r/README.md)). Perl has the weighted mean functions, the fit functions and the line fits with scatter (see the page [Perl](../perl.md)). MATLAB has `ricemath.uncertain.line_ln_likelihood` (see [the MATLAB page](../matlab.md)). Fortran has `rm_uncertain_line_ln_likelihood` (see [the Fortran page](https://github.com/ricemath/ricemath-uncertain/blob/main/fortran/README.md)). COBOL has the C function of the same name, with the `rm_uncertain_` prefix (see [the COBOL page](https://github.com/ricemath/ricemath-uncertain/blob/main/cobol/README.md)). The pyo3 package has no fit functions yet.

**Sources:** method in `docs/methods/line_scatter.md` (kind: derived); no outside source.

### line_scatter_at_chi2

**In plain words:** Finds the smallest scatter in y for which the best line has a chi squared not above a target.

**More detail:** The minimum chi squared falls when the scatter grows, so the scatter is found by bisection between 0 and the least-squares residual sum divided by the target. With scatter 0 the result equals `fit_line_york`. The targets `nu + sqrt(2 nu)` and `nu - sqrt(2 nu)` (`nu = n - 2`) give the lower and upper limit of the scatter. The scatter is in y: an exchange of x and y gives a different line; subtract a pivot from x first.

**Example:** `line_scatter_at_chi2(&x, &y, &sx, &sy, None, 3.0, &mut p, &mut c)`.

**Result:** `LineScatterFit` with `intrinsic_sd`, `chi2` and `dof = n - 2`; `cov` is the covariance of the York fit with the scatter taken as known.

**It fails when:** Fewer than 3 points, a target that is not above 0 (`InvalidUncertainty`), and the errors of `fit_line_york`.

**Other languages:** C has `rm_uncertain_line_scatter_at_chi2`. C# / Java / Python have LineScatterAtChi2 / lineScatterAtChi2 / fit_line_scatter with target_chi2 (see their pages). Excel has the option `targetChi2` of `FIT_LINE_SCATTER`. R has `line_scatter_at_chi2` (see [the R page](https://github.com/ricemath/ricemath-uncertain/blob/main/r/README.md)). Perl has the weighted mean functions, the fit functions and the line fits with scatter (see the page [Perl](../perl.md)). MATLAB has `ricemath.uncertain.line_scatter_at_chi2` (see [the MATLAB page](../matlab.md)). Fortran has `rm_uncertain_line_scatter_at_chi2` (see [the Fortran page](https://github.com/ricemath/ricemath-uncertain/blob/main/fortran/README.md)). COBOL has the C function of the same name, with the `rm_uncertain_` prefix (see [the COBOL page](https://github.com/ricemath/ricemath-uncertain/blob/main/cobol/README.md)). The pyo3 package has no fit functions yet.

**Sources:** method in `docs/methods/line_scatter.md` (kind: derived); no outside source.

### fit_line_scatter

**In plain words:** Finds the scatter in y that makes the reduced chi squared of the best line equal to 1.

**More detail:** This is `line_scatter_at_chi2` with the target `n - 2` (Tremaine et al. 2002, Section 2, approach ii). The targets `nu + sqrt(2 nu)` and `nu - sqrt(2 nu)` give the lower and upper limit of the scatter. The scatter is in y: an exchange of x and y gives a different line; subtract a pivot from x first. Module `line_scatter`.

**Example:** `fit_line_scatter(&x, &y, &sx, &sy, None, &mut p, &mut c)`.

**Result:** `LineScatterFit` with `intrinsic_sd`, `chi2` and `dof = n - 2`.

**It fails when:** Fewer than 3 points and the errors of `line_scatter_at_chi2`.

**Other languages:** C has `rm_uncertain_fit_line_scatter`. C# / Java / Python have FitLineScatter / fitLineScatter / fit_line_scatter (see their pages). R has `fit_line_scatter` (see [the R page](https://github.com/ricemath/ricemath-uncertain/blob/main/r/README.md)). Perl has the weighted mean functions, the fit functions and the line fits with scatter (see the page [Perl](../perl.md)). MATLAB has `ricemath.uncertain.fit_line_scatter` (see [the MATLAB page](../matlab.md)). Fortran has `rm_uncertain_fit_line_scatter` (see [the Fortran page](https://github.com/ricemath/ricemath-uncertain/blob/main/fortran/README.md)). COBOL has the C function of the same name, with the `rm_uncertain_` prefix (see [the COBOL page](https://github.com/ricemath/ricemath-uncertain/blob/main/cobol/README.md)). The pyo3 package has no fit functions yet.

**Sources:** method in `docs/methods/line_scatter.md` (kind: algorithm); algorithm: Tremaine, Scott, The slope of the black-hole mass versus velocity dispersion correlation (2002), locator Section 2, approach (ii), read directly.

### fit_line_scatter_ml

**In plain words:** Fits the line and the scatter in y together by maximum likelihood.

**More detail:** Fisher scoring from the result of the chi-squared fit with reduced chi squared 1. A negative variance of the scatter is set to 0. The covariance is the block of the inverse information matrix.

**Example:** `fit_line_scatter_ml(&x, &y, &sx, &sy, None, &mut p, &mut c)`.

**Result:** `LineScatterMlFit` with `intrinsic_sd`, `intrinsic_variance`, `intrinsic_variance_sd` (`None` at 0) and `ln_likelihood`.

**It fails when:** Fewer than 4 points, the input errors of `fit_line_york`, no settling in 200 steps (`NoConvergence`), or a singular information matrix (`Singular`).

<!-- user-page -->

**Other languages:** C has `rm_uncertain_fit_line_scatter_ml`. C# / Java / Python have FitLineScatterMl / fitLineScatterMl / fit_line_scatter_ml (see their pages). R has `fit_line_scatter_ml` (see [the R page](https://github.com/ricemath/ricemath-uncertain/blob/main/r/README.md)). Perl has the weighted mean functions, the fit functions and the line fits with scatter (see the page [Perl](../perl.md)). MATLAB has `ricemath.uncertain.fit_line_scatter_ml` (see [the MATLAB page](../matlab.md)). Fortran has `rm_uncertain_fit_line_scatter_ml` (see [the Fortran page](https://github.com/ricemath/ricemath-uncertain/blob/main/fortran/README.md)). COBOL has the C function of the same name, with the `rm_uncertain_` prefix (see [the COBOL page](https://github.com/ricemath/ricemath-uncertain/blob/main/cobol/README.md)). The pyo3 package has no fit functions yet.

**Sources:** method in `docs/methods/line_scatter.md` (kind: algorithm); no outside source.

### fit_line_bayes

**In plain words:** Fits a straight line `y = a + b x` by a Bayesian sampler. It allows errors in x and y, scatter around the line, and points where y is only an upper limit.

**More detail:** A Gibbs sampler (Kelly 2007) draws the true values and the line many times; the means and the covariance of the draws are the result. The priors have no limits. Run more than one seed and compare. Subtract a pivot from x first. Upper limits are in y only, and the sample must not be selected by y. Module `line_bayes`.

**How it fits:** Use [fit_line_scatter_ml](#fit_line_scatter_ml) when there is no upper limit and a likelihood fit is enough. Use [line_bayes_work_len](#line_bayes_work_len) for the length of the work slice.

**Example:** `fit_line_bayes(&data, &LineBayesOptions::default(), &mut work, None, &mut p, &mut c)` gives `p = [a, b]` and `c = [var a, cov ab, cov ab, var b]`.

**Inputs:** `data` with `x`, `y`, `sx`, `sy`, `rho` and `upper_limit`; the options `components` (3), `burn_in` (5000), `samples` (20000), `thin` (1) and `seed` (0); a work slice; an optional chain slice of 3 numbers per kept sweep.

**Result:** `LineBayesFit` with `scatter_mean`, `scatter_sd` (of the scatter in y) and `samples`.

**It fails when:** Slice lengths differ, fewer than 5 points are no upper limit, a value is not finite, an error is negative, an upper limit has no `sy` or has a correlation, an option is out of range, the work or chain slice is too short, or a state is not finite.

**Other languages:** C has `rm_uncertain_fit_line_bayes`. C# / Java / Python have FitLineBayes / fitLineBayes / fit_line_bayes (see their pages). R has `fit_line_bayes` (see [the R page](https://github.com/ricemath/ricemath-uncertain/blob/main/r/README.md)). Perl has the weighted mean functions, the fit functions and the line fits with scatter (see the page [Perl](../perl.md)). MATLAB has `ricemath.uncertain.fit_line_bayes` (see [the MATLAB page](../matlab.md)). Fortran has `rm_uncertain_fit_line_bayes` (see [the Fortran page](https://github.com/ricemath/ricemath-uncertain/blob/main/fortran/README.md)). COBOL has the C function of the same name, with the `rm_uncertain_` prefix (see [the COBOL page](https://github.com/ricemath/ricemath-uncertain/blob/main/cobol/README.md)). The pyo3 package has no fit functions yet.

<!-- user-page -->

**Sources:** method in `docs/methods/line_bayes.md` (kind: algorithm); algorithm: Kelly, Brandon C., Some Aspects of Measurement Error in Linear Regression of Astronomical Data (2007), locator missing, not read.

### line_bayes_work_len

**In plain words:** Gives the length of the work slice that `fit_line_bayes` needs.

**More detail:** The length is `4 n + 7 K` for `n` points and `K` mixture components.

**Example:** `line_bayes_work_len(10, 3)` is 61.

**Result:** A count of numbers.

**Other languages:** C has `rm_uncertain_line_bayes_work_len`. C# / Java / Python have LineBayesWorkLen / lineBayesWorkLen / line_bayes_work_len (see their pages). R has `line_bayes_work_len` (see [the R page](https://github.com/ricemath/ricemath-uncertain/blob/main/r/README.md)). Perl has the weighted mean functions, the fit functions and the line fits with scatter (see the page [Perl](../perl.md)). MATLAB has no function of that name: `fit_line_bayes` owns its work memory. Fortran has `rm_uncertain_line_bayes_work_len` (see [the Fortran page](https://github.com/ricemath/ricemath-uncertain/blob/main/fortran/README.md)). COBOL has the C function of the same name, with the `rm_uncertain_` prefix (see [the COBOL page](https://github.com/ricemath/ricemath-uncertain/blob/main/cobol/README.md)). The pyo3 package has no fit functions yet.


<!-- user-page -->

**Sources:** method in `docs/methods/line_bayes.md` (kind: definition); no outside source.

### write_uncertain

**In plain words:** Writes a value with its uncertainty as text, such as `1.234+/-0.056` or `1.234(56)`.

**More detail:** The uncertainty is rounded to 1, 2 (default) or 3 significant digits, half to even, on the exact decimal value of the float. The value is rounded to the same decimal place. Styles: plus-minus, plus-minus sign, parenthesis, LaTeX, percent. It needs no allocation and works in `no_std`. Module `format`.

**Example:** `write_uncertain(&mut s, 0.2, 0.01, &FormatOptions::default())` writes `0.200+/-0.010`.

**Result:** `Ok(())`; the text goes to the writer.

**It fails when:** The uncertainty is negative (`NegativeUncertainty`) or the writer fails (`Write`).

<!-- user-page -->

**Sources:** method in `docs/methods/format.md` (kind: definition); no outside source.

### write_uncertain_f32

**In plain words:** The `f32` version of `write_uncertain`.

**More detail:** The `f32` numbers are widened exactly to `f64`; with uncertainty 0 the shortest text of the `f32` is written.

**Example:** `write_uncertain_f32(&mut s, 3.1415, 0.0, &FormatOptions::default())` writes `3.1415+/-0`.

**Result:** `Ok(())`; the text goes to the writer.

**It fails when:** The uncertainty is negative or the writer fails.

<!-- user-page -->

**Sources:** same method as `write_uncertain`.

### format_uncertain

**In plain words:** Gives a value with its uncertainty as a `String`.

**More detail:** Same rules as `write_uncertain`; needs the feature `alloc`.

**Example:** `format_uncertain(1.234, 0.056, &FormatOptions { style: Style::Parenthesis, ..FormatOptions::default() })` is `1.234(56)`.

**Result:** A `String`.

**It fails when:** The uncertainty is negative.

<!-- user-page -->

**Sources:** same method as `write_uncertain`.

### format_uncertain_f32

**In plain words:** The `f32` version of `format_uncertain`.

**More detail:** Same rules as `write_uncertain_f32`; needs the feature `alloc`.

**Example:** `format_uncertain_f32(0.5, 0.25, &FormatOptions::default())` is `0.50+/-0.25`.

**Result:** A `String`.

**It fails when:** The uncertainty is negative.

<!-- user-page -->

**Sources:** same method as `write_uncertain_f32`.

### parse_uncertain

**In plain words:** Reads a value with its uncertainty from text such as `1.234(56)`, `1.234 +/- 0.056` or `(1.234 ± 0.056) × 10^5`.

**More detail:** It reads every form that `write_uncertain` writes. A plain number has uncertainty 0, or, with the option `implied_last_digit`, 1 at its last written digit. A percent uncertainty is `|value| * p / 100`. Numbers are read with correct rounding. `Uncertain` also has `FromStr` and `Display` with the default forms.

**Example:** `parse_uncertain("1.234(56)", &ParseOptions::default())` gives `(1.234, 0.056)`.

**Result:** `(value, uncertainty)`.

**It fails when:** The text is empty, a number has no digit or two decimal points, an exponent has no digit, a `)` is missing, the uncertainty is negative, a character is not allowed, or text follows the end. The error holds the byte position.

**Sources:** method in `docs/methods/format.md` (kind: definition); no outside source.

## Combining measurements (module `combine`)

The plain forms take the inputs as independent. Use `weighted_mean_of` for values of the crate that share sources of uncertainty. The module has no p-value: the crate has no chi-square distribution function.

### weighted_mean

**In plain words:** Combines several measurements of one quantity with weights 1/u^2 and checks that they agree.

**Example:** `weighted_mean(&[10.0, 12.0], &[1.0, 2.0])` gives mean 10.4, `u_internal` 0.894427190999916, `chi2` 0.8, `birge_ratio` 0.894427190999916 and `u_external` 0.8.

**Inputs:** `values` and `uncertainties` of one unit, same length, uncertainties above 0.

**Result:** `CombineResult` (mean and uncertainties in the unit of the inputs; `chi2`, `birge_ratio` no unit; `dof = n - 1`). Agreement with the reference values: 1e-13 relative.

**It fails when:** n = 0 (`Empty`), different lengths (`DimensionMismatch`), a value not finite (`NonFinite`), an uncertainty not finite or not above 0 (`InvalidUncertainty`).

**Sources:** method in `docs/methods/combine.md` (kind: derived); no outside source.

### weighted_mean_scaled

**In plain words:** The same, with the uncertainty scaled up when the inputs scatter more than their uncertainties say.

**Example:** `weighted_mean_scaled(&[10.0, 12.0], &[1.0, 2.0]).u_external` is 0.894427190999916 (the factor is never under 1).

**Inputs, result, errors:** as `weighted_mean`; `u_external = u_internal * max(1, birge_ratio)`.

**Sources:** method in `docs/methods/combine.md` (kind: definition); no outside source.

### weighted_mean_correlated

**In plain words:** Weighted mean when the inputs have a covariance matrix (generalised least squares for a constant).

**Example:** `weighted_mean_correlated(&[10.0, 12.0], &[1.0, 0.0, 0.0, 4.0], &mut work)` gives mean 10.4; `work` has `work_len_correlated(2)` = 8 entries.

**Inputs:** `values`, the row-major covariance `n*n` (unit squared), `work` of `work_len_correlated(n)` entries.

**Result:** `CombineResult`; `u_internal` is `1/sqrt(1' V^-1 1)`.

**It fails when:** as `weighted_mean`, plus `WorkTooSmall`, and `NotPositiveDefinite` for a matrix that is not positive definite (for example full correlation).

**Sources:** method in `docs/methods/combine.md` (kind: derived); no outside source.

### work_len_correlated

**In plain words:** Length of the work slice of `weighted_mean_correlated`.

**Example:** `work_len_correlated(3)` is 15.

**Inputs:** `n`. **Result:** `n*n + 2*n`. **It fails when:** never.

**Sources:** method in `docs/methods/combine.md` (kind: definition); no outside source.

### weights_of_mean

**In plain words:** Shows which input dominates: the weights w_i / sum w.

**Example:** `weights_of_mean(&[1.0, 2.0], &mut out)` writes 0.8 and 0.2.

**Inputs:** uncertainties above 0, `out` of the same length. **Result:** weights that add up to 1.

**It fails when:** `Empty`, `DimensionMismatch`, `InvalidUncertainty`.

**Sources:** method in `docs/methods/combine.md` (kind: definition); no outside source.

### agrees_within

**In plain words:** Tells whether two measurements agree within k standard deviations of their difference.

**Example:** `agrees_within(10.0, 1.0, 12.0, 1.0, 0.0, 2.0)` is `Ok(true)`.

**Inputs:** two values and their uncertainties (one unit, uncertainties above 0), `correlation` in [-1, 1], `k` of 0 or more.

**Result:** `|a - b| <= k sqrt(u_a^2 + u_b^2 - 2 r u_a u_b)`.

**It fails when:** a value not finite (`NonFinite`); an uncertainty not above 0, a correlation outside [-1, 1] or a negative `k` (`InvalidUncertainty`).

**Sources:** method in `docs/methods/combine.md` (kind: derived); no outside source.

### weighted_mean_of

**In plain words:** Weighted mean of values of the crate, keeping shared sources of uncertainty; the mean goes on in a propagation.

**Example:** `weighted_mean_of(&[a, b])` returns `(mean, CombineResult)`.

**Inputs:** values of the crate (needs `alloc`). **Result:** the mean as `Uncertain` and the statistics.

**It fails when:** as `weighted_mean_correlated`; inputs that are fully correlated or exact give `NotPositiveDefinite`.

**Sources:** method in `docs/methods/combine.md` (kind: definition); no outside source.

## Honest limits for a ratio (module `ratio`)

For a ratio `a / b` the usual result `r +/- u` is misleading when `b` has a large uncertainty: the true range is not symmetric and it can have no end. In a simulation with a nominal 95 % range the usual form held the true ratio in 93.5 % of the cases for a 20 % uncertainty of `b` and in 87 % for 60 %; the interval of this module held it in 95.0 %. The inputs are taken as normal; `k` = 1.96 gives about 95 %; for a standard deviation from few readings use the Student t factor. The usual form is enough when `u_b / b` is below about 5 % (a guide, not a limit in code). The division of the crate and its standard deviation do not change.

### ratio_interval

**In plain words:** Gives every ratio of two measured numbers that agrees with the data, and tells when the range is in two parts or has no end.

**Example:** `ratio_interval(10.0, 0.5, 4.0, 0.8, 0.0, 1.96)` is `Bounded { lower: 1.7657, upper: 4.1421 }` (to 4 decimals).

**Inputs:** `a`, `u_a`, `b`, `u_b` (standard deviations 0 or more), `correlation` in [-1, 1], `k` above 0; the same for `f32`.

**Result:** a `RatioInterval`: `Bounded { lower, upper }`, `Outside { at_most, at_least }` (every ratio up to `at_most` or from `at_least`), `AtMost(x)`, `AtLeast(x)` or `Unlimited`. `contains(r)` tests one ratio.

**It fails when:** a value is not finite (`NonFinite`); a negative standard deviation (`NegativeStdDev`); a correlation outside [-1, 1] (`InvalidCorrelation`); `k` not above 0 (`InvalidFactor`); `b` is 0 with `u_b` 0 (`ZeroDenominator`).

**Sources:** method in `docs/methods/ratio.md` (kind: derived); see-also: Fieller, E. C., Some Problems in Interval Estimation (1954), locator missing, not read.

### ratio_interval_of

**In plain words:** The same interval for two values of the crate; the covariance comes from the shared inputs.

**Example:** a value divided by itself with a mean more than `k` standard deviations from 0 gives both limits 1.

**Inputs:** two `Uncertain` values (needs `alloc`) and `k`. **Result:** a `RatioInterval`. `ratio_interval_of_n` does the same for `UncertainN` without allocation.

**It fails when:** as `ratio_interval`.


**The ratio interval in Go, Ada, JavaScript and Excel.** These four languages have the ratio interval as native code with the same kinds and limits as Rust, replayed against the reference rows of the ratio interval. A limit that does not exist is NaN in C and Go, has no component in Ada, is `null` in JavaScript and is empty text in Excel. None of them has a standard fraction type, so a fraction is the division of two exact numbers.

| Language | Plain numbers | Two uncertain values |
|---|---|---|
| Go | `RatioIntervalCall(a, ua, b, ub, correlation, k)` | `RatioIntervalOf(a, b, k)` |
| Ada | `Ratio_Interval_Call (A, U_A, B, U_B, Correlation, K)` in `Numbers.Ratio` | `Ratio_Interval_Of (A, B, K)` |
| JavaScript | `api.ratioInterval(a, uA, b, uB, correlation, k)` | `api.ratioIntervalOf(x, y, k)` |
| Excel | `=UNCERTAIN.RATIO_INTERVAL(a, uA, b, uB, correlation, k)` | `=UNCERTAIN.RATIO_INTERVAL_OF(a, b, k)` |
| R | `ratio_interval(a, u_a, b, u_b, correlation, k)` | `ratio_interval_of(a, b, k)` |
| Java | `Uncertain.ratioInterval(a, uA, b, uB, correlation, k)` | `Uncertain.ratioIntervalOf(a, b, k)` |
| C# | `Uncertain.RatioInterval(a, uA, b, uB, correlation, k)` | `Uncertain.RatioIntervalOf(a, b, k)` |
| Perl | `ratio_interval($a, $u_a, $b, $u_b, $correlation, $k)` | `ratio_interval_of($x, $y, $k)` |
| C | `rm_uncertain_ratio_interval(a, u_a, b, u_b, correlation, k, &out)` | `rm_uncertain_ratio_interval_of(x, y, k, &out)` |
| Python | `ratio_interval(a, u_a, b, u_b, correlation, k)` | `ratio_interval_of(x, y, k)` |
| Fortran | `rm_uncertain_ratio_interval(a, u_a, b, u_b, correlation, k, out)` | `rm_uncertain_ratio_interval_of(x, y, k, out)` |
| MATLAB | `ricemath.uncertain.ratio_interval(a, u_a, b, u_b, correlation, k)` | `ricemath.uncertain.ratio_interval_of(x, y, k)` |
| COBOL | `CALL "rm_uncertain_ratio_interval"` (copybook `RMRATIO`) | `CALL "rm_uncertain_ratio_interval_of"` |
| Excel XLL | `=UNCERTAIN.RATIO_INTERVAL(range a,u_a,b,u_b; range correlation,k)` | none: use `UNCERTAIN.CORRELATION` and the plain call |

**Sources:** method in `docs/methods/ratio.md` (kind: definition); no outside source.

## Ratio interval in C and Python

The C library has `rm_uncertain_ratio_interval` (plain numbers) and `rm_uncertain_ratio_interval_of` (two handles that share inputs). The result has a kind (`RM_UNCERTAIN_RATIO_BOUNDED`, `_OUTSIDE`, `_AT_MOST`, `_AT_LEAST`, `_UNLIMITED`) and two limits `low` and `high`; a limit that does not exist is NaN. Python (the compiled module and the ctypes layer) has `ratio_interval` and `ratio_interval_of` with the same names and results; the result is a `RatioInterval` with `kind`, `low` and `high`, and a limit that does not exist is `None`. Python accepts `fractions.Fraction` as an exact number with no uncertainty; C divides two exact numbers.

## Ratio interval in R, Java, C# and Perl

R, Java and C# call the C library (`rm_uncertain_ratio_interval` and `rm_uncertain_ratio_interval_of`). Perl is pure Perl and follows the same steps as the Rust function; its oracle replay is the check. The kind is a name (`"Bounded"`, `"Outside"`, `"AtMost"`, `"AtLeast"`, `"Unlimited"`; an enum in Java and C#), and a limit that does not exist is `NA` in R, an empty `OptionalDouble` in Java, `null` in C# and `undef` in Perl. Other languages divide two exact numbers, as today; these four have no fraction type.

## Ratio interval in Fortran, MATLAB, COBOL and Excel XLL

These four languages call the C library (`rm_uncertain_ratio_interval` and `rm_uncertain_ratio_interval_of`) and replay every row of the ratio interval oracle with the tolerance of its header. The kind is a named constant (`RM_RATIO_BOUNDED` and the others in Fortran, `RM-UNCERTAIN-RATIO-BOUNDED` and the others in COBOL), the text `'Bounded'`, `'Outside'`, `'AtMost'`, `'AtLeast'` or `'Unlimited'` in MATLAB, and the number 0 to 4 in the first cell of the Excel XLL row. A limit that does not exist is NaN in Fortran and MATLAB, a flag of `"N"` next to the limit in COBOL (the number next to it is 0 and is not a limit), and the error value #N/A in Excel. The Excel XLL has no handles, so it has no `ratio_interval_of`: give it the correlation that `UNCERTAIN.CORRELATION` reads. Other languages divide two exact numbers, as today; these four have no fraction type.

## Text forms and the weighted mean in other languages

The functions of the module `format` and of the module `combine` are in the C library, C#, Java, Python (ctypes layer) and Go. Go has them as native code: `FormatUncertain`, `FormatUncertainF32`, `ParseUncertain`, `WeightedMean`, `WeightedMeanScaled`, `WeightedMeanCorrelated`, `WorkLenCorrelated`, `WeightsOfMean`, `AgreesWithin` and `WeightedMeanOf` (see [Go](../go.md)). Each of these languages has a plain call, for example `rm_uncertain_format` in C, `Uncertain.Format` in C#, `Uncertain.format` in Java and `format_uncertain` in Python. The text goes into a buffer that the caller owns; when the buffer is too small, the call reports the needed length and a second call with a larger buffer works. WebAssembly and JavaScript have the functions of the module `combine` as `weightedMean`, `weightedMeanScaled`, `weightedMeanCorrelated`, `weightsOfMean`, `agreesWithin` and `weightedMeanOf`, with the result as an object and the work memory owned by the wrapper; they do not offer the text functions yet, and the page of the package gives the reason. Ada has the functions of the module `combine` as native code in `Numbers.Combine` (`Weighted_Mean`, `Weighted_Mean_Scaled`, `Weighted_Mean_Correlated`, `Weights_Of_Mean`, `Agrees_Within` and `Weighted_Mean_Of`); it does not offer the text functions yet. The Excel add-in has the functions of the module `combine` as custom functions (`WEIGHTED_MEAN`, `WEIGHTED_MEAN_SCALED`, `WEIGHTED_MEAN_CORRELATED`, `WEIGHTS_OF_MEAN`, `AGREES_WITHIN` and `WEIGHTED_MEAN_OF`); the result of the first three is one row of six numbers. It has no text functions: Excel formats and reads numbers itself. R has the functions of the module `combine` with the same names as C (without the prefix); `format` is the R method `format()` and `parse` and `format_f32` are not offered (R has no float form). Perl has the weighted mean functions, the fit functions and the line fits with scatter (see the page [Perl](../perl.md)). MATLAB and Octave have the functions of the module `combine` and the fit functions with the same names as C (without the prefix); the result is a struct, and `fit_parameters` is `correlated_values` applied to a fit result (see [the MATLAB page](../matlab.md)). Fortran binds every function of the C header under its C name, for example `rm_uncertain_weighted_mean`, `rm_uncertain_fit_gls` and `rm_uncertain_parse` (see [the Fortran page](https://github.com/ricemath/ricemath-uncertain/blob/main/fortran/README.md)). MATLAB and Octave, COBOL, the Excel XLL and the compiled Python module do not offer the text functions yet; the page of each language gives the reason. The page [C API](../c-api.md) has the exact signatures and examples that the gate checks. The Excel XLL has 36 math and arithmetic functions and the weighted mean as `UNCERTAIN.` functions on affine ranges (for example `UNCERTAIN.HYPOT`, `UNCERTAIN.POWI`, `UNCERTAIN.STD_DEV`, `UNCERTAIN.WEIGHTED_MEAN` and `UNCERTAIN.AGREES_WITHIN`); it does not offer the fit and line functions, because each takes more than two arguments (see [the XLL page](../excel-xll.md)). COBOL binds the functions of the module `combine` and the fit functions under their C names (see [the COBOL page](https://github.com/ricemath/ricemath-uncertain/blob/main/cobol/README.md)). MATLAB and Octave, COBOL, the Excel XLL and the compiled Python module do not offer the text functions yet; the page of each language gives the reason. The page [C API](../c-api.md) has the exact signatures and examples that the gate checks.

## Exact numbers

An exact number has no measurement in it, for example 1/3, 4/405 or pi. The new line fit functions keep such a number exact: it is written as two whole numbers and one division, and it is rounded to the float type one time only. Rounded decimal text such as `0.3333333333333333` is not used for it. A number that a source measured or fitted is not exact; it is written as the source prints it and the code names the source. The gate checks this rule for the files `src/line_scatter.rs` and `src/line_bayes.rs`.

