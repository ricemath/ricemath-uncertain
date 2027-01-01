# uncertain, for PHP

**Languages:** [Rust](https://github.com/ricemath/ricemath-uncertain/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-uncertain/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-uncertain/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-uncertain/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-uncertain/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-uncertain/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-uncertain/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-uncertain/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-uncertain/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-uncertain/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-uncertain/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-uncertain/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-uncertain/blob/main/cobol/README.md)

Every measurement has a small error. A tape measure may be wrong by a millimetre. A scale may be wrong by a gram. This library lets you write a formula with such numbers. It then tells you how big the error in the answer is.

Each number has a best guess and an uncertainty. The uncertainty tells you how far the true value can be from the guess. The library follows the uncertainty through each step of your formula.

For example, you measure a room that is 4.00 m long, with an error of 0.02 m, and 3.00 m wide, with an error of 0.01 m. You want the floor area. The library gives 12.00 square metres, and tells you the area is uncertain by about 0.07 square metres.

This page is for the PHP package `ricemath/uncertain` (namespace `RiceMath\Uncertain`). It calls the C library of this project with the FFI extension of PHP.

## Install

You need PHP 8.2 or later with the `ffi` extension. The package has no other PHP package as a dependency.

The package is not in a package index. These steps work from a copy of this repository:

1. Build the C library: `cargo build --release -p ricemath-uncertain-capi`
2. Copy the `php/` folder into your project.
3. Put the C library file (`libricemath_uncertain_capi.so` on Linux, `libricemath_uncertain_capi.dylib` on macOS, `ricemath_uncertain_capi.dll` on Windows) in `php/lib/`, or set the environment variable `RICEMATH_UNCERTAIN_LIB` to the full path of the file.
4. Add a Composer path repository to the `composer.json` of your project, and require the package:

```json
{
  "repositories": [{ "type": "path", "url": "php" }],
  "require": { "ricemath/uncertain": "*@dev" }
}
```

Then run `composer update`. Composer loads the package with its own autoload file.

The loader tries these places, in this order: the variable `RICEMATH_UNCERTAIN_LIB`, the folder `php/lib/`, and the search path of the system. When all fail, the exception names each place that it tried.

### The setting ffi.enable

The default value of `ffi.enable` is `preload`. With this value the FFI extension works only in a file that PHP preloads, and a command line program or a web request cannot call the library. Choose one of these:

- For a command line program, start it with `php -d ffi.enable=1 program.php`.
- For a web server, set `ffi.enable=preload` in `php.ini` and name a preload file with `opcache.preload`. The preload file must load the package, for example with `require '/path/to/php/src/autoload.php';`. A web server needs the opcache extension for preloading. Set `ffi.enable=1` only when you trust all PHP code that the server runs.

## Example

This program finds the area of the room above.

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use RiceMath\Uncertain\Uncertain;

$length = Uncertain::newInput(4.00, 0.02);
$width = Uncertain::newInput(3.00, 0.01);
$area = Uncertain::mul($length, $width);
printf("%.2f +/- %.3f\n", Uncertain::nominal($area), Uncertain::stdDev($area));
```

The program prints:

```text
12.00 +/- 0.072
```

A `Value` owns memory of the C library. PHP frees it when the last reference to it ends. A value never changes.

## How to read an error

A call that fails throws `RiceMath\Uncertain\UncertainException`. It has these fields:

- `kind` is the kind of error, as the enum `ErrorKind`.
- `function` is the name of the C function that failed.
- `status` is the number of the C library, and `statusName` is its text.
- `errKind` and `errPos` have a value only when `parse` could not read a text. They tell the kind of the fault and the byte where it is.

```php
try {
    Uncertain::newInput(1.0, -0.5);
} catch (UncertainException $e) {
    echo $e->kind->name, ' ', $e->function, ' ', $e->statusName, "\n";
}
```

```text
InvalidStdDev rm_uncertain_new invalid_std_dev
```

The kind `LibraryNotLoaded` means that the C library was not found. Lists of different length give `DimensionMismatch`.

Some maths errors do not throw. A result can be NaN or infinite, for example for `ln` of a negative number.

## How to read a result with a standard deviation

A `Value` has a best guess and an uncertainty. `Uncertain::nominal($value)` gives the best guess. `Uncertain::stdDev($value)` gives the standard deviation, which is the size of the uncertainty. The standard deviation is not a guaranteed limit of the error. The true value can be farther away. When the standard deviation is NaN, a derivative of the formula is not defined at that point.

The other results are classes with read-only fields, for example `McResult` (`mean`, `stdDev`, `low`, `high`, `samples`), `CombineResult` and `FitResult` (`params`, `cov`, `stats`). The field `cov` is a flat list, row by row. The C library works in `double` only, so the package has no `float` form.

## Functions

The C library has one function for each name here. The PHP method has the same name in lowerCamelCase, as a static method of the class `Uncertain`. Each method that takes or gives a value uses the class `Value`. Each list of numbers is a PHP array. All sizes are in the unit of the value.

Not called from PHP: `rm_uncertain_free`. The class `Value` frees its handle for you.

Not in this language: add_batch, sub_batch, mul_batch, div_batch, covariance_batch, variance_batch, batch_kernel

The C library has no `bulk` or `batch` call, so the table has no line for one. Use a loop.

<!-- functions:begin -->
| Function | Inputs (units) | Result (unit) |
|---|---|---|
| `Uncertain::statusName` | `int $status` (no unit) | `string` (same unit as the input) |
| `Uncertain::newInput` | `float $nominal` (any unit); `float $stdDev` (any unit) | `Value` (same unit as the input) |
| `Uncertain::exact` | `float $value` (any unit) | `Value` (same unit as the input) |
| `Uncertain::exactI64` | `int $value` (no unit) | `Value` (same unit as the input) |
| `Uncertain::copy` | `Value $x` (any unit) | `Value` (same unit as the input) |
| `Uncertain::neg` | `Value $x` (any unit) | `Value` (same unit as the input) |
| `Uncertain::add` | `Value $a` (any unit); `Value $b` (any unit) | `Value` (same unit as the input) |
| `Uncertain::sub` | `Value $a` (any unit); `Value $b` (any unit) | `Value` (same unit as the input) |
| `Uncertain::mul` | `Value $a` (any unit); `Value $b` (any unit) | `Value` (same unit as the input) |
| `Uncertain::div` | `Value $a` (any unit); `Value $b` (any unit) | `Value` (same unit as the input) |
| `Uncertain::nominal` | `Value $x` (any unit) | `float` (unit of the value) |
| `Uncertain::stdDev` | `Value $x` (any unit) | `float` (unit of the value) |
| `Uncertain::variance` | `Value $x` (any unit) | `float` (unit of the value squared) |
| `Uncertain::derivative` | `Value $value` (any unit); `Value $input` (any unit) | `float` (unit of value per unit of input) |
| `Uncertain::covariance` | `Value $a` (any unit); `Value $b` (any unit) | `float` (unit of a times unit of b) |
| `Uncertain::correlation` | `Value $a` (any unit); `Value $b` (any unit) | `float` (no unit) |
| `Uncertain::exp` | `Value $x` (any unit) | `Value` (same unit as the input) |
| `Uncertain::exp2` | `Value $x` (any unit) | `Value` (same unit as the input) |
| `Uncertain::expM1` | `Value $x` (any unit) | `Value` (same unit as the input) |
| `Uncertain::ln` | `Value $x` (any unit) | `Value` (same unit as the input) |
| `Uncertain::ln1p` | `Value $x` (any unit) | `Value` (same unit as the input) |
| `Uncertain::log10` | `Value $x` (any unit) | `Value` (same unit as the input) |
| `Uncertain::log2` | `Value $x` (any unit) | `Value` (same unit as the input) |
| `Uncertain::sqrt` | `Value $x` (any unit) | `Value` (same unit as the input) |
| `Uncertain::cbrt` | `Value $x` (any unit) | `Value` (same unit as the input) |
| `Uncertain::sin` | `Value $x` (radians) | `Value` (same unit as the input) |
| `Uncertain::cos` | `Value $x` (radians) | `Value` (same unit as the input) |
| `Uncertain::tan` | `Value $x` (radians) | `Value` (same unit as the input) |
| `Uncertain::asin` | `Value $x` (any unit) | `Value` (same unit as the input) |
| `Uncertain::acos` | `Value $x` (any unit) | `Value` (same unit as the input) |
| `Uncertain::atan` | `Value $x` (any unit) | `Value` (same unit as the input) |
| `Uncertain::sinh` | `Value $x` (radians) | `Value` (same unit as the input) |
| `Uncertain::cosh` | `Value $x` (radians) | `Value` (same unit as the input) |
| `Uncertain::tanh` | `Value $x` (radians) | `Value` (same unit as the input) |
| `Uncertain::asinh` | `Value $x` (any unit) | `Value` (same unit as the input) |
| `Uncertain::acosh` | `Value $x` (any unit) | `Value` (same unit as the input) |
| `Uncertain::atanh` | `Value $x` (any unit) | `Value` (same unit as the input) |
| `Uncertain::abs` | `Value $x` (any unit) | `Value` (same unit as the input) |
| `Uncertain::erf` | `Value $x` (any unit) | `Value` (same unit as the input) |
| `Uncertain::erfc` | `Value $x` (any unit) | `Value` (same unit as the input) |
| `Uncertain::gamma` | `Value $x` (any unit) | `Value` (same unit as the input) |
| `Uncertain::log` | `Value $x` (any unit); `float $base` (no unit) | `Value` (same unit as the input) |
| `Uncertain::powf` | `Value $x` (any unit); `float $exponent` (no unit) | `Value` (same unit as the input) |
| `Uncertain::powi` | `Value $x` (any unit); `int $exponent` (no unit) | `Value` (same unit as the input) |
| `Uncertain::pow` | `Value $a` (any unit); `Value $b` (any unit) | `Value` (same unit as the input) |
| `Uncertain::atan2` | `Value $a` (any unit); `Value $b` (any unit) | `Value` (same unit as the input) |
| `Uncertain::hypot` | `Value $a` (any unit); `Value $b` (any unit) | `Value` (same unit as the input) |
| `Uncertain::correlatedValues` | `array $nominals` (one unit for each list); `array $cov` (one unit for each list) | `array` (same unit as the input) |
| `Uncertain::covarianceMatrix` | `array $values` (one unit for each list) | `array` (same unit as the input) |
| `Uncertain::monteCarlo` | `array $inputs` (one unit for each list); `callable $f` (no unit); `int $samples` (no unit); `int $seed` (no unit) | `McResult` (same unit as the input) |
| `Uncertain::fitWorkLenNormal` | `int $p` (no unit) | `int` (same unit as the input) |
| `Uncertain::fitWorkLenGls` | `int $n` (no unit); `int $p` (no unit) | `int` (same unit as the input) |
| `Uncertain::fitLineWeighted` | `array $x` (one unit for each list); `array $y` (one unit for each list); `array $sy` (one unit for each list); `bool $scale` (no unit) | `FitResult` (same unit as the input) |
| `Uncertain::fitLineYork` | `array $x` (one unit for each list); `array $y` (one unit for each list); `array $sx` (one unit for each list); `array $sy` (one unit for each list); `?array $rho` (one unit for each list); `bool $scale` (no unit) | `FitResult` (same unit as the input) |
| `Uncertain::fitPolynomial` | `array $x` (one unit for each list); `array $y` (one unit for each list); `array $sy` (one unit for each list); `int $degree` (no unit); `bool $scale` (no unit) | `FitResult` (same unit as the input) |
| `Uncertain::fitLinearModel` | `array $design` (one unit for each list); `int $p` (no unit); `array $y` (one unit for each list); `array $sy` (one unit for each list); `bool $scale` (no unit) | `FitResult` (same unit as the input) |
| `Uncertain::fitGls` | `array $design` (one unit for each list); `int $p` (no unit); `array $y` (one unit for each list); `array $covY` (one unit for each list); `bool $scale` (no unit) | `FitResult` (same unit as the input) |
| `Uncertain::linePredict` | `array $params` (one unit for each list); `array $cov` (one unit for each list); `float $x` (any unit) | `LinePrediction` (same unit as the input) |
| `Uncertain::fitParameters` | `array $params` (one unit for each list); `array $cov` (one unit for each list) | `array` (same unit as the input) |
| `Uncertain::format` | `float $value` (any unit); `float $uncertainty` (any unit); `?FormatOptions $options` (no unit) | `string` (same unit as the input) |
| `Uncertain::formatF32` | `float $value` (any unit); `float $uncertainty` (any unit); `?FormatOptions $options` (no unit) | `string` (same unit as the input) |
| `Uncertain::parse` | `string $text` (no unit); `int $impliedLastDigit` (no unit) | `ParseResult` (same unit as the input) |
| `Uncertain::weightedMean` | `array $values` (one unit for each list); `array $u` (one unit for each list) | `CombineResult` (same unit as the input) |
| `Uncertain::weightedMeanScaled` | `array $values` (one unit for each list); `array $u` (one unit for each list) | `CombineResult` (same unit as the input) |
| `Uncertain::combineWorkLen` | `int $n` (no unit) | `int` (same unit as the input) |
| `Uncertain::weightedMeanCorrelated` | `array $values` (one unit for each list); `array $cov` (one unit for each list) | `CombineResult` (same unit as the input) |
| `Uncertain::weightsOfMean` | `array $u` (one unit for each list) | `array` (same unit as the input) |
| `Uncertain::agreesWithin` | `float $a` (any unit); `float $uA` (any unit); `float $b` (any unit); `float $uB` (any unit); `float $correlation` (no unit); `float $k` (no unit) | `bool` (no unit) |
| `Uncertain::weightedMeanOf` | `array $values` (one unit for each list) | `MeanOfValues` (same unit as the input) |
| `Uncertain::fitLineBces` | `array $x` (one unit for each list); `array $y` (one unit for each list); `array $sx` (one unit for each list); `array $sy` (one unit for each list); `?array $rho` (one unit for each list); `int $line` (no unit) | `FitResult` (same unit as the input) |
| `Uncertain::lineChi2` | `array $x` (one unit for each list); `array $y` (one unit for each list); `array $sx` (one unit for each list); `array $sy` (one unit for each list); `?array $rho` (one unit for each list); `array $params` (one unit for each list); `float $intrinsicSd` (any unit) | `float` (same unit as the input) |
| `Uncertain::lineLnLikelihood` | `array $x` (one unit for each list); `array $y` (one unit for each list); `array $sx` (one unit for each list); `array $sy` (one unit for each list); `?array $rho` (one unit for each list); `array $params` (one unit for each list); `float $intrinsicSd` (any unit) | `float` (same unit as the input) |
| `Uncertain::fitLineScatter` | `array $x` (one unit for each list); `array $y` (one unit for each list); `array $sx` (one unit for each list); `array $sy` (one unit for each list); `?array $rho` (one unit for each list) | `FitResult` (same unit as the input) |
| `Uncertain::lineScatterAtChi2` | `array $x` (one unit for each list); `array $y` (one unit for each list); `array $sx` (one unit for each list); `array $sy` (one unit for each list); `?array $rho` (one unit for each list); `float $targetChi2` (any unit) | `FitResult` (same unit as the input) |
| `Uncertain::fitLineScatterMl` | `array $x` (one unit for each list); `array $y` (one unit for each list); `array $sx` (one unit for each list); `array $sy` (one unit for each list); `?array $rho` (one unit for each list) | `FitResult` (same unit as the input) |
| `Uncertain::lineBayesWorkLen` | `int $n` (no unit); `int $components` (no unit) | `int` (same unit as the input) |
| `Uncertain::fitLineBayes` | `array $x` (one unit for each list); `array $y` (one unit for each list); `array $sx` (one unit for each list); `array $sy` (one unit for each list); `?array $rho` (one unit for each list); `?array $upperLimit` (one unit for each list); `?LineBayesOptions $options` (no unit); `bool $keepChain` (no unit) | `FitResult` (same unit as the input) |
| `Uncertain::version` | none | `string` (same unit as the input) |
| `Uncertain::ratioInterval` | `float $a` (any unit); `float $uA` (any unit); `float $b` (any unit); `float $uB` (any unit); `float $correlation` (no unit); `float $k` (no unit) | `RatioResult` (same unit as the input) |
| `Uncertain::ratioIntervalOf` | `Value $a` (any unit); `Value $b` (any unit); `float $k` (no unit) | `RatioResult` (same unit as the input) |
<!-- functions:end -->

### correlatedValues

**In plain words:** Makes a set of measured values that you know move together. Use it when you have a covariance table from an earlier fit or measurement.

**Call:** `Uncertain::correlatedValues(array $nominals, array $cov): array`. The result is a list of `Value`. `$cov` is a table of rows.

### covariance

**In plain words:** Tells you how much two results move together. Use it when you add or compare results that share an input.

**Call:** `Uncertain::covariance(Value $a, Value $b): float`.

### correlation

**In plain words:** Tells you how strongly two results move together, as a number from -1 to 1. Use it to see if two results are linked.

**Call:** `Uncertain::correlation(Value $a, Value $b): float`.

### covarianceMatrix

**In plain words:** Gives a table of how every pair in a list of results moves together. Use it to keep the full picture of a set of results.

**Call:** `Uncertain::covarianceMatrix(array $values): array`. The result is a table of rows.

### erf

**In plain words:** Finds the error function, which gives the chance that a normal measurement falls within a range. Use it when your formula has this step and the input is a measured value.

**Call:** `Uncertain::erf(Value $x): Value`.

### erfc

**In plain words:** Finds the complementary error function, which is one minus the error function. Use it when your formula has this step and the input is a measured value.

**Call:** `Uncertain::erfc(Value $x): Value`.

### gamma

**In plain words:** Finds the gamma function, which extends the factorial to real numbers. Use it when your formula has this step and the input is a measured value.

**Call:** `Uncertain::gamma(Value $x): Value`.

### monteCarlo

**In plain words:** Tries many random inputs through your formula. Use it to check that the quick method is good for your formula. The feature `mc` must be on.

**Call:** `Uncertain::monteCarlo(array $inputs, callable $f, int $samples, int $seed): McResult`. `$f` gets a list of numbers and gives a number.

## Text forms and the weighted mean

`Uncertain::format($value, $uncertainty, null)` writes text such as `0.200+/-0.010`. Pass a `FormatOptions` for other styles. `Uncertain::parse($text, 0)` gives a `ParseResult` with `value` and `uncertainty`. `Uncertain::weightedMean($values, $u)` gives a `CombineResult`. `Uncertain::ratioInterval($a, $uA, $b, $uB, $correlation, $k)` gives a `RatioResult` with a `kind` (`RatioKind::Bounded`, `Outside`, `AtMost`, `AtLeast` or `Unlimited`) and the limits `low` and `high`. A limit that does not exist is NaN.

## Threads

PHP runs one request in one thread. The C library is safe to use from more than one thread, and a `Value` never changes.

## Release notes

- Version 0.1.2: first PHP package. It has a static method for each function of the C library, the exception `UncertainException`, and a Monte Carlo method that takes a PHP function.

## More

The code and the tests are in [the `php` folder](https://github.com/ricemath/ricemath-uncertain/tree/main/php).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-uncertain/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-uncertain/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

