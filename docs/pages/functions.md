# ricemath-uncertain

**Languages:** [Rust](https://github.com/ricemath/ricemath-uncertain/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-uncertain/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-uncertain/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-uncertain/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-uncertain/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-uncertain/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-uncertain/blob/main/cobol/README.md)

## In plain words

Use this library when a measured number is only a best guess. It carries the spread of your measurements through a formula to the answer.

A tape measure may be wrong by a millimetre.
A scale may be wrong by a gram.
Each input has a best guess, its <abbr title="The best estimate supplied for a measured value.">nominal value</abbr>, and a spread, its <abbr title="A measure of the spread attributed to a measured value.">uncertainty</abbr>.
The library measures that spread with a <abbr title="The square root of the variance, expressed in the same unit as the value.">standard deviation</abbr>.
This is not a guaranteed bound on the error.
The library works in Rust and through the language links above.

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
- **[Kernel](https://en.wikipedia.org/wiki/Compute_kernel):** a block of calculation code; here it applies the same operation to many values.
- **[Slice](https://en.wikipedia.org/wiki/Array_slicing):** a view of consecutive values in an array.
- **[Batch processing](https://en.wikipedia.org/wiki/Batch_processing):** applying an operation to a group of values together.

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

**Inputs:**
- `nominal`: the best guess, in any unit. Any `f64` number.
- `std_dev`: the uncertainty (standard deviation), in the same unit. It must be zero or more, and not NaN.

**Result:** A new uncertain number that is independent of all others.

**It fails when:** `std_dev` is negative or NaN (error `InvalidStdDev`). It also fails if all input identities are used (`VarIdExhausted`).

**Method:** It stores the value, and gives the value a new identity with derivative 1.

### Uncertain::exact

**In plain words:** Makes a constant that has no uncertainty. Use it for a number that you know exactly, such as a conversion factor.

**Inputs:**
- `value`: the number, in any unit. Any `f64`, also infinity and NaN.

**Result:** An uncertain number with uncertainty zero.

**It fails when:** It does not fail.

**Method:** It stores the value with no input identity.

### Uncertain::nominal

**In plain words:** Tells you the best guess of a value. Use it when you want the plain number.

**Inputs:**
- None. You call it on a value.

**Result:** The best guess, in the unit of the value.

**It fails when:** It does not fail.

**Method:** It returns the stored value.

### Uncertain::std_dev

**In plain words:** Tells you how uncertain a value is. Use it when you want the size of the spread.

**Inputs:**
- None. You call it on a value.

**Result:** The standard deviation, in the unit of the value. It is zero or more, or NaN if an input was NaN.

**It fails when:** It does not fail.

**Method:** It combines the stored derivatives with the input uncertainties, as a square root of a sum of squares.

### Uncertain::variance

**In plain words:** Tells you the spread of a value as a squared number. Use it when you add or compare spreads.

**Inputs:**
- None. You call it on a value.

**Result:** The variance, in the square of the unit of the value.

**It fails when:** It does not fail.

**Method:** It is the covariance of the value with itself.

### Uncertain::derivatives

**In plain words:** Tells you which inputs a value depends on, and how strongly. Use it to find which input adds most to the uncertainty.

**Inputs:**
- None. You call it on a value.

**Result:** A list of pairs. Each pair has an input identity (`VarId`) and the slope of the value for that input.

**It fails when:** It does not fail.

**Method:** It returns the stored first-order derivatives.

## Combining values in a calculation

These functions follow the rules of calculus to carry the uncertainty through a formula. They keep track of which inputs are shared, so a value that depends on the same input twice is handled right.

### Uncertain::powi

**In plain words:** Raises a value to a whole-number power. Use it for squares and cubes of a measured value.

**Inputs:**
- `argument`: the exponent, a whole number (`i32`).

**Result:** An uncertain number.

**It fails when:** The value is zero and the exponent is negative, or the result is out of range. The result is then infinite or NaN. No error is returned.

**Method:** It multiplies the uncertainty by n times the value to the power n-1.

### Uncertain::powf

**In plain words:** Raises a value to a fixed real power. Use it for roots or other powers of a measured value.

**Inputs:**
- `argument`: the exponent, any `f64`, with no uncertainty.

**Result:** An uncertain number.

**It fails when:** The value is negative and the exponent is not a whole number, or the value is zero and the exponent is negative. The result is then NaN or infinite. No error is returned.

**Method:** It uses the derivative n times x to the power n-1.

### Uncertain::pow

**In plain words:** Raises one uncertain value to the power of another uncertain value. Use it when the exponent is also measured.

**Inputs:**
- `rhs`: the exponent, an uncertain number.

**Result:** An uncertain number.

**It fails when:** The power is undefined, for example a negative base with a fraction as exponent. The result is then NaN or infinite. No error is returned.

**Method:** It adds the derivative for the base and the derivative for the exponent.

### Uncertain::log

**In plain words:** Takes the logarithm of a value to a base that you choose. Use it to find how many times you multiply the base to reach the value.

**Inputs:**
- `argument`: the base, a positive `f64` that is not 1.

**Result:** An uncertain number.

**It fails when:** The value is zero or negative, or the base is not valid. The result is then NaN or infinite. No error is returned.

**Method:** It divides the natural logarithm of the value by the natural logarithm of the base.

### Uncertain::atan2

**In plain words:** Finds the angle of a point from its two coordinates. Use it for the direction of a vector with measured parts.

**Inputs:**
- `self`: the y coordinate, in any unit.
- `rhs`: the x coordinate, in the same unit.

**Result:** The angle in radians, from -pi to pi.

**It fails when:** Both coordinates are zero. The slope is then NaN. No error is returned.

**Method:** It uses the partial derivatives of the two-argument arc tangent.

### Uncertain::hypot

**In plain words:** Finds the length of the long side of a right triangle from the two short sides. Use it for the distance between two points.

**Inputs:**
- `self`: one side, in any unit.
- `rhs`: the other side, in the same unit.

**Result:** The length, in the same unit.

**It fails when:** Both sides are zero. The slope is then NaN. No error is returned.

**Method:** It uses the partial derivatives of the square root of the sum of squares.

### Uncertain::abs

**In plain words:** Gives the size of a value and drops its sign. Use it when only the distance from zero matters.

**Inputs:**
- None. You call it on a value.

**Result:** An uncertain number that is zero or more.

**It fails when:** The value is exactly zero. The slope there is not defined, so the result can be NaN. No error is returned.

**Method:** It copies the value and changes the sign of the derivatives if the value is negative.

## Math functions of one value

Each function here takes one uncertain value and gives a new one. Angles are in radians. All of them have the same method: the result is the function of the best guess, and the uncertainty is the slope of the function times the input uncertainty. A value outside the allowed range gives NaN or infinity, and no error is returned. The fixed-size type `UncertainN` has the same functions.

### Uncertain::exp

**In plain words:** Finds e raised to the value. Use it when your formula has this step and the input is a measured value.

**Inputs:**
- None. You call it on a value. The value must be any real number.

**Result:** An uncertain number.

**It fails when:** The value is not any real number. The result is then NaN or infinite. No error is returned.

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### Uncertain::exp2

**In plain words:** Finds 2 raised to the value. Use it when your formula has this step and the input is a measured value.

**Inputs:**
- None. You call it on a value. The value must be any real number.

**Result:** An uncertain number.

**It fails when:** The value is not any real number. The result is then NaN or infinite. No error is returned.

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### Uncertain::exp_m1

**In plain words:** Finds e raised to the value, minus 1, exact for small values. Use it when your formula has this step and the input is a measured value.

**Inputs:**
- None. You call it on a value. The value must be any real number.

**Result:** An uncertain number.

**It fails when:** The value is not any real number. The result is then NaN or infinite. No error is returned.

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### Uncertain::ln

**In plain words:** Finds the natural logarithm of the value. Use it when your formula has this step and the input is a measured value.

**Inputs:**
- None. You call it on a value. The value must be greater than zero.

**Result:** An uncertain number.

**It fails when:** The value is not greater than zero. The result is then NaN or infinite. No error is returned.

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### Uncertain::ln_1p

**In plain words:** Finds the natural logarithm of 1 plus the value, exact for small values. Use it when your formula has this step and the input is a measured value.

**Inputs:**
- None. You call it on a value. The value must be greater than -1.

**Result:** An uncertain number.

**It fails when:** The value is not greater than -1. The result is then NaN or infinite. No error is returned.

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### Uncertain::log10

**In plain words:** Finds the logarithm to base 10 of the value. Use it when your formula has this step and the input is a measured value.

**Inputs:**
- None. You call it on a value. The value must be greater than zero.

**Result:** An uncertain number.

**It fails when:** The value is not greater than zero. The result is then NaN or infinite. No error is returned.

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### Uncertain::log2

**In plain words:** Finds the logarithm to base 2 of the value. Use it when your formula has this step and the input is a measured value.

**Inputs:**
- None. You call it on a value. The value must be greater than zero.

**Result:** An uncertain number.

**It fails when:** The value is not greater than zero. The result is then NaN or infinite. No error is returned.

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### Uncertain::sqrt

**In plain words:** Finds the square root of the value. Use it when your formula has this step and the input is a measured value.

**Inputs:**
- None. You call it on a value. The value must be zero or more.

**Result:** An uncertain number.

**It fails when:** The value is not zero or more. The result is then NaN or infinite. No error is returned.

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### Uncertain::cbrt

**In plain words:** Finds the cube root of the value. Use it when your formula has this step and the input is a measured value.

**Inputs:**
- None. You call it on a value. The value must be any real number.

**Result:** An uncertain number.

**It fails when:** The value is not any real number. The result is then NaN or infinite. No error is returned.

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### Uncertain::sin

**In plain words:** Finds the sine of an angle. Use it when your formula has this step and the input is a measured value.

**Inputs:**
- None. You call it on a value. The value must be any angle in radians.

**Result:** An uncertain number.

**It fails when:** The value is not any angle in radians. The result is then NaN or infinite. No error is returned.

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### Uncertain::cos

**In plain words:** Finds the cosine of an angle. Use it when your formula has this step and the input is a measured value.

**Inputs:**
- None. You call it on a value. The value must be any angle in radians.

**Result:** An uncertain number.

**It fails when:** The value is not any angle in radians. The result is then NaN or infinite. No error is returned.

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### Uncertain::tan

**In plain words:** Finds the tangent of an angle. Use it when your formula has this step and the input is a measured value.

**Inputs:**
- None. You call it on a value. The value must be any angle in radians, but not near an odd multiple of pi/2.

**Result:** An uncertain number.

**It fails when:** The value is not any angle in radians, but not near an odd multiple of pi/2. The result is then NaN or infinite. No error is returned.

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### Uncertain::asin

**In plain words:** Finds the angle whose sine is the value. Use it when your formula has this step and the input is a measured value.

**Inputs:**
- None. You call it on a value. The value must be -1 to 1.

**Result:** An uncertain number.

**It fails when:** The value is not -1 to 1. The result is then NaN or infinite. No error is returned.

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### Uncertain::acos

**In plain words:** Finds the angle whose cosine is the value. Use it when your formula has this step and the input is a measured value.

**Inputs:**
- None. You call it on a value. The value must be -1 to 1.

**Result:** An uncertain number.

**It fails when:** The value is not -1 to 1. The result is then NaN or infinite. No error is returned.

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### Uncertain::atan

**In plain words:** Finds the angle whose tangent is the value. Use it when your formula has this step and the input is a measured value.

**Inputs:**
- None. You call it on a value. The value must be any real number.

**Result:** An uncertain number.

**It fails when:** The value is not any real number. The result is then NaN or infinite. No error is returned.

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### Uncertain::sinh

**In plain words:** Finds the hyperbolic sine of the value. Use it when your formula has this step and the input is a measured value.

**Inputs:**
- None. You call it on a value. The value must be any real number.

**Result:** An uncertain number.

**It fails when:** The value is not any real number. The result is then NaN or infinite. No error is returned.

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### Uncertain::cosh

**In plain words:** Finds the hyperbolic cosine of the value. Use it when your formula has this step and the input is a measured value.

**Inputs:**
- None. You call it on a value. The value must be any real number.

**Result:** An uncertain number.

**It fails when:** The value is not any real number. The result is then NaN or infinite. No error is returned.

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### Uncertain::tanh

**In plain words:** Finds the hyperbolic tangent of the value. Use it when your formula has this step and the input is a measured value.

**Inputs:**
- None. You call it on a value. The value must be any real number.

**Result:** An uncertain number.

**It fails when:** The value is not any real number. The result is then NaN or infinite. No error is returned.

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### Uncertain::asinh

**In plain words:** Finds the inverse hyperbolic sine of the value. Use it when your formula has this step and the input is a measured value.

**Inputs:**
- None. You call it on a value. The value must be any real number.

**Result:** An uncertain number.

**It fails when:** The value is not any real number. The result is then NaN or infinite. No error is returned.

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### Uncertain::acosh

**In plain words:** Finds the inverse hyperbolic cosine of the value. Use it when your formula has this step and the input is a measured value.

**Inputs:**
- None. You call it on a value. The value must be 1 or more.

**Result:** An uncertain number.

**It fails when:** The value is not 1 or more. The result is then NaN or infinite. No error is returned.

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### Uncertain::atanh

**In plain words:** Finds the inverse hyperbolic tangent of the value. Use it when your formula has this step and the input is a measured value.

**Inputs:**
- None. You call it on a value. The value must be greater than -1 and less than 1.

**Result:** An uncertain number.

**It fails when:** The value is not greater than -1 and less than 1. The result is then NaN or infinite. No error is returned.

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

## Special functions

These functions take a reference to an uncertain value.

### erf

**In plain words:** Finds the error function, which gives the chance that a normal measurement falls within a range. Use it when your formula has this step and the input is a measured value.

**Inputs:**
- `value`: an uncertain number, any real number. It has no unit.

**Result:** An uncertain number.

**It fails when:** The value is not any real number. The result is then NaN or infinite. No error is returned.

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### erfc

**In plain words:** Finds the complementary error function, which is one minus the error function. Use it when your formula has this step and the input is a measured value.

**Inputs:**
- `value`: an uncertain number, any real number. It has no unit.

**Result:** An uncertain number.

**It fails when:** The value is not any real number. The result is then NaN or infinite. No error is returned.

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### gamma

**In plain words:** Finds the gamma function, which extends the factorial to real numbers. Use it when your formula has this step and the input is a measured value.

**Inputs:**
- `value`: an uncertain number, not zero and not a negative whole number. It has no unit.

**Result:** An uncertain number.

**It fails when:** The value is not not zero and not a negative whole number. The result is then NaN or infinite. No error is returned.

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

## Shared inputs and covariance

Two values that depend on the same input move together. Covariance (how two values change together) and correlation (the same, scaled from -1 to 1) measure this.

### covariance

**In plain words:** Tells you how much two results move together. Use it when you add or compare results that share an input.

**Inputs:**
- `a`: an uncertain number.
- `b`: an uncertain number.

**Result:** The covariance, in the unit of `a` times the unit of `b`.

**It fails when:** It does not fail. A NaN input gives NaN.

**Method:** It sums, over the shared inputs, the two derivatives times the input variance.

### correlation

**In plain words:** Tells you how strongly two results move together, as a number from -1 to 1. Use it to see if two results are linked.

**Inputs:**
- `a`: an uncertain number.
- `b`: an uncertain number.

**Result:** The correlation coefficient. It has no unit.

**It fails when:** It does not fail. A value with zero uncertainty gives NaN.

**Method:** It divides the covariance by the product of the two standard deviations.

### covariance_matrix

**In plain words:** Gives a table of how every pair in a list of results moves together. Use it to keep the full picture of a set of results.

**Inputs:**
- `values`: a slice of uncertain numbers. It can be empty.

**Result:** A square table (list of lists) with one row for each value.

**It fails when:** It does not fail.

**Method:** It finds the covariance of each pair.

### correlated_values

**In plain words:** Makes a set of measured values that you know move together. Use it when you have a covariance table from an earlier fit or measurement.

**Inputs:**
- `nominals`: the best guesses, any `f64`.
- `cov`: a square table of covariances. It must be as wide as `nominals`, symmetric and positive semidefinite.

**Result:** A list of uncertain numbers, one for each nominal.

**It fails when:** The table has the wrong size (`DimensionMismatch`), has an entry that is not finite (`NonFiniteCovariance`), is not symmetric (`NotSymmetric`) or is not positive semidefinite (`NotPositiveSemidefinite`).

**Method:** It splits the table with a Cholesky factorisation and builds each value from shared base inputs.

## Numeric propagation

Use this when you have a formula that you cannot write with the functions above.

### Uncertain::propagate_numeric

**In plain words:** Carries uncertainty through any formula that you write as a Rust function. Use it when no ready function fits the formula.

**Inputs:**
- `inputs`: the uncertain inputs, as an array of references.
- `steps`: a small step for each input, or `None` to choose one. An input that is zero and uncertain needs its own step. A step must be more than zero and finite.
- `f`: your function. It takes the numbers and gives a number or your own error.

**Result:** An uncertain number.

**It fails when:** An input is zero and uncertain, and has no step (`StepRequired`). A step is not valid (`InvalidStep`). Your function gives a value that is not finite (`NonFiniteResult`). Your own error is passed on unchanged.

**Method:** It calls your function at two points near each input, and estimates the slope by the central difference.

## Fixed-size values

`UncertainN` keeps a fixed number of inputs. It needs no memory allocation, and it works with `f32` and `f64`. Its functions return `None` in place of an error.

### UncertainN::input

**In plain words:** Makes a measured value for a fixed-size calculation. Use it for each input that you measured.

**Inputs:**
- `index`: the place of the input. It must be less than N.
- `nominal`: the best guess, any number.
- `std_dev`: the uncertainty, zero or more, not NaN.

**Result:** `Some` value, or `None`.

**It fails when:** `index` is N or more, or `std_dev` is negative or NaN. The result is `None`.

**Method:** It stores the value with derivative 1 in slot `index`.

### UncertainN::exact

**In plain words:** Makes a constant for a fixed-size calculation.

**Inputs:**
- `value`: any number.

**Result:** A value with uncertainty zero.

**It fails when:** It does not fail.

**Method:** It stores the value with all derivatives zero.

### UncertainN::correlated

**In plain words:** Makes a set of fixed-size values that move together, from a covariance table.

**Inputs:**
- `nominals`: N best guesses.
- `cov`: an N by N table. It must be finite, symmetric and positive semidefinite.

**Result:** `Some` array of N values, or `None`.

**It fails when:** An entry is not finite, the table is not symmetric, or it is not positive semidefinite. The result is `None`.

**Method:** It uses a Cholesky factorisation of the table.

### UncertainN::propagate

**In plain words:** Carries uncertainty through a formula that you write with dual numbers (numbers that carry their slope). Use it for a custom formula with exact slopes.

**Inputs:**
- `inputs`: K fixed-size values, as references.
- `f`: your function on dual numbers. It gives a dual number or your error.

**Result:** A fixed-size value, or your error.

**It fails when:** Your function returns an error. The error is passed on unchanged.

**Method:** It runs your function once, and combines the slopes with the input slopes.

### UncertainN::propagate_many

**In plain words:** Like `propagate`, but the formula gives several results. The results keep their shared inputs.

**Inputs:**
- `inputs`: K fixed-size values.
- `f`: your function. It gives M dual numbers or your error.

**Result:** An array of M fixed-size values, or your error.

**It fails when:** Your function returns an error. No partial result is given.

**Method:** It runs your function once, and combines the slopes for each output.

## Batch functions

These functions work on whole slices of `UncertainN` values at once. All slices must have the same length. An empty slice is allowed.

### add_batch

**In plain words:** Adds two lists of values, item by item. Use it for many calculations of the same kind.

**Inputs:**
- `a`: the first slice.
- `b`: the second slice.
- `out`: the slice for the results.

**Result:** The results are written to `out`. The function gives `Ok`.

**It fails when:** The three slices have different lengths (`LengthMismatch`). Nothing is written then.

**Method:** It does the same as the scalar operator, item by item, with a fast kernel if one is on.

### sub_batch

**In plain words:** Subtracts two lists of values, item by item. Use it for many calculations of the same kind.

**Inputs:**
- `a`: the first slice.
- `b`: the second slice.
- `out`: the slice for the results.

**Result:** The results are written to `out`. The function gives `Ok`.

**It fails when:** The three slices have different lengths (`LengthMismatch`). Nothing is written then.

**Method:** It does the same as the scalar operator, item by item, with a fast kernel if one is on.

### mul_batch

**In plain words:** Multiplies two lists of values, item by item. Use it for many calculations of the same kind.

**Inputs:**
- `a`: the first slice.
- `b`: the second slice.
- `out`: the slice for the results.

**Result:** The results are written to `out`. The function gives `Ok`.

**It fails when:** The three slices have different lengths (`LengthMismatch`). Nothing is written then.

**Method:** It does the same as the scalar operator, item by item, with a fast kernel if one is on.

### div_batch

**In plain words:** Divides two lists of values, item by item. Use it for many calculations of the same kind.

**Inputs:**
- `a`: the first slice.
- `b`: the second slice.
- `out`: the slice for the results.

**Result:** The results are written to `out`. The function gives `Ok`.

**It fails when:** The three slices have different lengths (`LengthMismatch`). Nothing is written then.

**Method:** It does the same as the scalar operator, item by item, with a fast kernel if one is on.

### covariance_batch

**In plain words:** Finds how pairs of items move together, item by item.

**Inputs:**
- `a`: the first slice.
- `b`: the second slice.
- `out`: the slice of numbers for the results.

**Result:** The covariances are written to `out`.

**It fails when:** The three slices have different lengths (`LengthMismatch`).

**Method:** It computes the covariance of `a[k]` and `b[k]` for each k.

### variance_batch

**In plain words:** Finds the spread of each item in a list.

**Inputs:**
- `values`: the slice.
- `out`: the slice of numbers for the results. It must have the same length.

**Result:** The variances are written to `out`.

**It fails when:** The two slices have different lengths (`LengthMismatch`).

**Method:** It is the covariance batch of the slice with itself.

### batch_kernel

**In plain words:** Tells you which fast code the batch functions use on this machine. Use it for reports and checks.

**Inputs:**
- None.

**Result:** A name: `x86-64-v3 avx2`, `aarch64 neon` or `scalar`.

**It fails when:** It does not fail.

**Method:** It reads the kernel that was chosen at build time.

## Monte Carlo check

Monte Carlo means that the computer tries many random inputs. It is a slow but simple check of the fast method.

### monte_carlo

**In plain words:** Tries many random inputs through your formula. Use it to check that the quick method is good for your formula. The feature `mc` must be on.

**Inputs:**
- `inputs`: the uncertain inputs, as a slice. It can be empty.
- `f`: your function. It takes the numbers and gives one number.
- `samples`: how many tries. Use 2 or more.
- `seed`: any `u64`. The same seed gives the same result.

**Result:** A `McResult` with the number of samples, mean, standard deviation, and the 2.5 % and 97.5 % points.

**It fails when:** It gives NaN in all fields but `samples` when `samples` is 0, or when the covariance of the inputs cannot be factored. No error is returned.

**Method:** It draws from a normal distribution with the covariance of the inputs, and summarises the results of your function.

### McResult::agrees_with

**In plain words:** Tells you if the quick method and the Monte Carlo method give the same spread. Use it after `monte_carlo`.

**Inputs:**
- `linear`: the uncertain result from the quick method, in the same unit.
- `rel_tol`: the allowed difference as a fraction of the Monte Carlo spread. Zero or more, not NaN.

**Result:** `true` or `false`.

**It fails when:** It returns `false` when a value is NaN or the tolerance is NaN.

**Method:** It compares the two standard deviations, and the two means, within the tolerance.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-uncertain/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-uncertain/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
