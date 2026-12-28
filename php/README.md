# uncertain, for PHP

**Languages:** [Rust](https://github.com/ricemath/ricemath-uncertain/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-uncertain/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-uncertain/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-uncertain/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-uncertain/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-uncertain/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-uncertain/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-uncertain/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-uncertain/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-uncertain/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-uncertain/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-uncertain/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-uncertain/blob/main/cobol/README.md)

<!-- package: in preparation -->

The PHP package is in preparation. A PHP program can call the C library of this project now with the FFI extension of PHP. Use the page [C](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/c-api.md) now.

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-uncertain/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-uncertain/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
# x

<!-- functions:begin -->
| Function | Inputs (units) | Result (unit) |
|---|---|---|
| `Uncertain::statusName` | `int $status` (no unit) | `string` (same unit as the input) |
| `Uncertain::newInput` | `float $nominal` (any unit); `float $stdDev` (any unit) | `Value` (same unit as the input) |
| `Uncertain::exact` | `float $value` (any unit) | `Value` (same unit as the input) |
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
