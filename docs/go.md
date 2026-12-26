# Go library

The pure Go module propagates first-order uncertainty with correlation tracking. It uses the standard library
only and does not call the Rust or C library.

## Status

| Part | Content | Status |
|---|---|---|
| 1 | Module, independent inputs, exact values and errors | done |
| 2 | Arithmetic, covariance and correlation | done |
| 3 | Correlated inputs | done |
| 4 | Math functions and special functions | done |
| 5 | Arithmetic oracle replay | done |
| 6 | Math oracle replay | done |
| 7 | Monte Carlo and fixed-size oracle replay | done |
| 8 | This document, checked examples and README link | done |
| 9 | cgo package | done |

## Use

Use Go 1.24 or newer. The module path is `ricemath.com/uncertain`; its package is
`uncertain`. Install it from the module proxy:

```sh
go get ricemath.com/uncertain@latest
```

See [go/README.md](../go/README.md) and https://pkg.go.dev/ricemath.com/uncertain.

The library has no third-party dependencies or `go.sum`. Copies preserve input identities; separate `New`
calls create independent inputs. Use consistent units and radians for trigonometric arguments.

## API

Go uses methods instead of operators: `a.Add(b)`, `a.AddFloat(2)`, and `uncertain.Exact(2).Sub(a)` for Rust's
`2.0 - a`. Methods return new values and keep correlations. There are no Rust feature flags in the Go module.

| Rust item | Go name |
|---|---|
| `Uncertain` | `uncertain.Uncertain` (`float64`) |
| `Uncertain::new`, `Uncertain::exact` | `New`, `Exact` |
| `VarId`, derivative entries | `VarID`, `Derivative` (`ID`, `Value`) |
| `nominal`, `std_dev`, `variance`, `derivatives` | `Nominal`, `StdDev`, `Variance`, `Derivatives` |
| `+`, `-`, `*`, `/`, unary `-` | `Add`, `Sub`, `Mul`, `Div`, `Neg` |
| Arithmetic with exact scalars | `AddFloat`, `SubFloat`, `MulFloat`, `DivFloat` |
| `covariance`, `correlation`, `covariance_matrix` | `Covariance`, `Correlation`, `CovarianceMatrix` |
| `correlated_values` | `CorrelatedValues` |
| `exp`, `exp2`, `exp_m1` | `Exp`, `Exp2`, `ExpM1` |
| `ln`, `ln_1p`, `log10`, `log2`, `log` | `Ln`, `Ln1p`, `Log10`, `Log2`, `Log` |
| `sqrt`, `cbrt`, `powi`, `powf`, `pow` | `Sqrt`, `Cbrt`, `Powi`, `Powf`, `Pow` |
| `sin`, `cos`, `tan`, `asin`, `acos`, `atan`, `atan2` | `Sin`, `Cos`, `Tan`, `Asin`, `Acos`, `Atan`, `Atan2` |
| `sinh`, `cosh`, `tanh`, `asinh`, `acosh`, `atanh` | `Sinh`, `Cosh`, `Tanh`, `Asinh`, `Acosh`, `Atanh` |
| `abs`, `hypot` | `Abs`, `Hypot` |
| `erf`, `erfc`, `gamma` | Free functions `Erf`, `Erfc`, `Gamma` on `Uncertain` |
| `UncertainN<T, N>` | `uncertain.Fixed[T]`, with `T` constrained by `Float` (`float32` or `float64`) |
| `UncertainN::input`, `UncertainN::exact` | `InputN[T](n, index, nominal, stdDev)`, `ExactN[T](n, value)` |
| `UncertainN::correlated` | `CorrelatedN[T](nominals, covariance)` |
| Fixed-size covariance, correlation and special functions | `Fixed[T]` methods `Covariance`, `Correlation`, `Erf`, `Erfc`, `Gamma` |
| `monte_carlo`, `McResult`, `agrees_with` | `MonteCarlo`, `McResult`, `AgreesWith` |
| `fit_line_weighted`, `fit_line_york`, `fit_polynomial` | `FitLineWeighted`, `FitLineYork`, `FitPolynomial` |
| `fit_linear_model`, `fit_gls` | `FitLinearModel`, `FitGLS` (design matrix is flat, row-major, with `p` columns) |
| `line_predict`, `fit_parameters` | `LinePredict`, `FitParameters` |
| `FitStats`, `FitError` | `FitResult` (`Params`, `Cov`, `Chi2`, `DoF`, `Scale`) and `FitError` |
| `UncertainError` | `UncertainError` and the `Err...` values below |

`Fixed[T]` has the arithmetic, inspection and math methods above. Input count `n` is fixed at `InputN` or
`ExactN`; `CorrelatedN` derives it from the nominal slice length. Storage uses allocated slices.
Use equal indices and consistent deviations for shared inputs. Different input counts panic.
`InputN` returns `(Fixed[T], bool)`; invalid dimensions, indices, negative or NaN deviations return false.
`ExactN` panics for negative `n`. `CorrelatedN` returns `([]Fixed[T], bool)` and accepts empty and singular
positive semidefinite matrices, with tolerance from [the f32 specification](f32.md).

`CorrelatedValues` takes nominal values and a nested row-major covariance matrix. It accepts empty and
singular positive semidefinite matrices. Symmetry and Cholesky residual checks use `1e-12` times the largest
absolute covariance entry. `CovarianceMatrix` returns a nested symmetric matrix. Correlation is NaN if either
deviation is zero.

`MonteCarlo(inputs, f, samples, seed)` takes `[]Uncertain`, a `func([]float64) float64`, an `int` sample count
and a `uint64` seed. It draws correlated normals; the callback must not retain its reused input slice.
`McResult` holds `Samples`, `Mean`, `StdDev`, `Low` and `High` (nearest-rank 2.5% and 97.5% quantiles).
`AgreesWith` compares sampled and linear deviations. See [Monte Carlo mode](monte-carlo.md) for limits.

## Fits of data with uncertainties

`FitLineWeighted(x, y, sy, scaleByReducedChi2)` fits y = a + b x to data with y uncertainties. It returns a
`*FitResult`: `Params` (a, b), the row-major covariance `Cov`, `Chi2`, `DoF` and `Scale`. Pass `false` for the plain
call; `true` multiplies `Cov` by chi-squared per degree of freedom. `FitLineYork` adds `sx` and an optional `rho`
(nil means no correlation). `FitPolynomial` takes a `degree`; `FitLinearModel` and `FitGLS` take a flat row-major
design with `p` columns. `LinePredict` gives the value and standard deviation at a new x. `FitParameters` turns a
result into correlated `Uncertain` values. Invalid input returns a `FitError`, for example a zero uncertainty, slices of
different length, or no degrees of freedom when you ask to scale.

```go
r, err := uncertain.FitLineWeighted([]float64{0, 1, 2, 3}, []float64{1, 3, 5, 7}, []float64{0.1, 0.1, 0.1, 0.1}, false)
if err != nil {
	panic(err)
}
value, stdDev := uncertain.LinePredict(r.Params, r.Cov, 4)
fmt.Printf("a=%.4f b=%.4f dof=%d\n", r.Params[0], r.Params[1], r.DoF)
fmt.Printf("at 4: %.4f +/- %.4f\n", value, stdDev)
```

```text
a=1.0000 b=2.0000 dof=2
at 4: 9.0000 +/- 0.1225
```

## Line fits with intrinsic scatter and upper limits

These functions fit y = a + b x when x and y both have errors and the points scatter more than the errors allow. The scatter is in y, in the unit of y. Subtract a pivot (for example the mean) from x first, so that a and b do not correlate strongly. Pass `nil` for `rho` in the plain call.

- `FitLineScatter(x, y, sx, sy, rho)` returns `params` (a, b), the row-major `cov` and a `LineScatterFit` with `IntrinsicSD`, `Chi2` and `DoF`. The scatter makes chi-squared per degree of freedom equal to 1.
- `LineScatterAtChi2(x, y, sx, sy, rho, target)` does the same for any target chi-squared above 0.
- `FitLineScatterMl(x, y, sx, sy, rho)` finds the maximum-likelihood line. It needs 4 or more points. `LineScatterMlFit.HasVarianceSD` is false when the scatter is 0.
- `FitLineBces(x, y, sx, sy, rho, line)` is the BCES fit; `line` is `BcesYOnX`, `BcesXOnY`, `BcesBisector` or `BcesOrthogonal`. `sy` may be 0 here.
- `LineChi2` and `LineLnLikelihood` give chi-squared and the log-likelihood of a line `[a, b]` at a given scatter.
- `FitLineBayes(&LineBayesData{...}, options)` samples the posterior of the line with upper limits in y (`UpperLimit` flags; `y` is then the limit). Start from `DefaultLineBayesOptions()`; it returns the means, their covariance, the whole chain (alpha, beta, sigma squared per kept sweep) and the mean and spread of sigma. `LineBayesWorkLen(n, components)` gives the work length of the Rust function.

Invalid input returns a `FitError`: slices of different length, too few points, a value that is not finite, a negative uncertainty, or `|rho|` of 1 or more. Rust's `work` and `chain` slices do not exist in Go; the function allocates them. The functions are Go ports of the Rust code and follow its steps.

```go
x := []float64{0, 1, 2, 3, 4}
y := []float64{0, 1.5, 1.5, 3.5, 3}
sx := []float64{0, 0, 0, 0, 0}
sy := []float64{0.1, 0.1, 0.1, 0.1, 0.1}
params, _, fit, err := uncertain.FitLineScatter(x, y, sx, sy, nil)
if err != nil {
	panic(err)
}
fmt.Printf("a=%.3f b=%.3f scatter=%.3f chi2=%.3f dof=%d\n", params[0], params[1], fit.IntrinsicSD, fit.Chi2, fit.DoF)
```

```text
a=0.300 b=0.800 scatter=0.651 chi2=3.000 dof=3
```

The test `ExampleFitLineScatter` in `go/line_scatter_example_test.go` runs this code and checks the output.

Rust's batch functions have no Go counterparts; Go callers can loop over scalar values.

## Text forms and the weighted mean

These functions are Go ports of the Rust modules `format` and `combine`. They need no C library.

- `FormatUncertain(value, uncertainty, FormatOptions{Digits, Style, Exponent, AlwaysSign})` returns the text, for example `1.234+/-0.056`. The zero `FormatOptions` is two digits, `StylePlusMinus` and `ExponentAuto`. `FormatUncertainF32` is the same for `float32`. `Uncertain.String()` uses the default options.
- `ParseUncertain(text, ParseOptions{ImpliedLastDigit})` returns the value and the uncertainty. `ParseUncertainValue(text)` returns an `Uncertain`.
- `WeightedMean(values, uncertainties)` returns a `CombineResult` with `Mean`, `UInternal`, `Chi2`, `Dof`, `BirgeRatio` and `UExternal`. `WeightedMeanScaled` scales `UExternal` by `max(1, BirgeRatio)`.
- `WeightedMeanCorrelated(values, covariance, work)` takes a row-major covariance and a work slice of `WorkLenCorrelated(n)` entries.
- `WeightsOfMean(uncertainties)` returns the weights. `AgreesWithin(a, ua, b, ub, correlation, k)` returns a bool. `WeightedMeanOf(values)` combines `Uncertain` values and keeps their correlation with the inputs.

A negative uncertainty gives `ErrFormatNegativeUncertainty`. A text that does not read gives a `*ParseError` with `Kind` and the byte position `Pos`. The weighted-mean functions return a `CombineError`.

```go
text, _ := uncertain.FormatUncertain(1.234, 0.056, uncertain.FormatOptions{Style: uncertain.StyleParenthesis})
value, u, _ := uncertain.ParseUncertain(text, uncertain.ParseOptions{})
fmt.Println(text, value, u)
```

```text
1.234(56) 1.234 0.056
```

The tests `ExampleFormatUncertain` and `ExampleWeightedMean` in `go/format_example_test.go` run these calls and check the output.

## Ratio interval and exact fractions

`RatioIntervalCall(a, ua, b, ub, correlation, k)` gives every ratio `a/b` that agrees with the data
(the interval of Fieller). Use it instead of `r ± u` when `ub/b` is about 5 % or more. `k = 1.96` gives about 95 %.
`RatioIntervalOf(a, b, k)` does the same for two `Uncertain` values; the correlation comes from their shared inputs.

```go
x, _ := uncertain.New(10, 0.5)
i, err := uncertain.RatioIntervalOf(x, x, 1.96) // Bounded, Lower = Upper = 1
```

The result `RatioInterval` has a `Kind` (`RatioBounded`, `RatioOutside`, `RatioAtMost`, `RatioAtLeast`,
`RatioUnlimited`) and the limits `Lower`, `Upper`, `AtMost`, `AtLeast`. Read `Kind` first. A limit that does not
exist for the kind is `NaN`, the same as in the C library; it is not a usable number. Use `HasLower`, `HasUpper`,
`HasAtMost` and `HasAtLeast` to test for it. `Bounded` uses `Lower` and `Upper`. `Outside` uses `AtMost` and
`AtLeast` (every `r <= AtMost` or `r >= AtLeast`), so it never looks like a bounded range. `Unlimited` has no limit.
`Contains(r)` tests one ratio. Errors are `RatioError` values (`ErrRatioNonFinite` and others).

`ExactRat(*big.Rat)` makes an exact value from a fraction, for example `ExactRat(big.NewRat(1, 3))`. It has no
uncertainty, so `length.Mul(third)` keeps only the uncertainty of `length`. `ok` is false for `nil` or a fraction
outside the range of `float64`.

| Rust item | Go name |
|---|---|
| `ratio_interval`, `ratio_interval_of` | `RatioIntervalCall`, `RatioIntervalOf` |
| `RatioInterval`, `RatioError` | `RatioInterval` (`Kind`, limits), `RatioError` |
| `Uncertain::from_fraction` | `ExactRat` (`*big.Rat`) |

## Errors

`New` and `CorrelatedValues` return an `error`. The following comparable `UncertainError` values support
`errors.Is`, including when wrapped with `%w`:

| Value | Meaning |
|---|---|
| `ErrInvalidStdDev` | Negative or NaN standard deviation |
| `ErrDimensionMismatch` | Covariance dimensions do not match nominal values |
| `ErrNonFiniteCovariance` | A nonfinite covariance entry |
| `ErrNotSymmetric` | An asymmetric covariance matrix |
| `ErrNotPositiveSemidefinite` | An indefinite covariance matrix |
| `ErrVarIDExhausted` | Independent input identities exhausted |

Negative zero and positive infinity are accepted as standard deviations. `Exact` cannot fail. Fixed-size
constructors use the validity flags described above rather than these errors. Math domain errors can give NaN
or infinity; an undefined active derivative, such as an uncertain square root at zero, gives NaN deviation.
Exact values have no active derivatives.

## Results and bits

Arithmetic and covariance calculations use the Rust operation order and have the same bits for matching
inputs. `CorrelatedValues` also matches Rust. The scalar operations `sqrt`, `floor`, `round`, `fabs` and
`copysign` are exact or correctly rounded and use Go's `math` equivalents. The `hypot`/`hypotf` algorithms are
ported from libm 0.2.16 in `go/libm.go`, retaining the Rust bits. These are implementation details, not
additional public Go functions.

Other transcendental functions use Go's `math` package and can differ from Rust's libm in the last bits. Their
nominal values, deviations and derivatives are checked against the oracle fixtures at the tolerances in the
fixture headers; a matching tolerance does not promise matching bits. For `float32`, these functions compute
through `float64` and round back, where Rust calls libm's `f32` routines. The fixed-size replay checks the
[f32 rule](f32.md#f32-replay-rule), which separates input rounding from arithmetic error and includes
undefined-derivative endpoints.

Monte Carlo uses the same xoshiro256** generator stream, splitmix64 seeding and uniforms as Rust. Normal draws
use Box-Muller through Go's `math`; their bits and the resulting summary can differ from Rust. The executable
example prints only three significant digits for that reason.

Products feeding a sum are rounded explicitly, as in `float64(x*y) + z`, so Go cannot fuse them into an FMA.
This preserves Rust's separate operations. Fixed-size arithmetic uses the corresponding explicit conversion to
`T`.

## Tests

From the repository root, run the examples and document checks with:

```sh
cd go && go test -race -run 'Example|Docs' -v ./...
```

`go/example_test.go` has six checked examples. In `go/docs_test.go`, `TestDocsGoHoldsTheExample` checks both
marked snippets and reports output mismatch lines; `TestDocsGoNamesEveryFunction` checks entry points.
Arithmetic and math fixtures replay both oracle routes at header tolerances. Fixed-size replays cover
`float64` and `float32` with at most four inputs.

Run `nice -n 10 tools/gate.sh` for the project gate. Its Go steps check:

- Standard-library-only module, build and `go vet`.
- `gofumpt`, `goimports`, `staticcheck` and `golangci-lint`.
- `go test -race` and one iteration of each benchmark.
- Cross builds for linux/arm64, darwin/arm64, windows/amd64, js/wasm and big-endian linux/s390x.

The gate reports unavailable optional tools as skipped and ends with `gate: green` on success.

## Example

Import `fmt` and `ricemath.com/uncertain`, then place this body inside a function. It
creates independent inputs and propagates their deviations into a sum and product:

```go
x, err := uncertain.New(3, 0.4)
if err != nil {
	panic(err)
}
y, err := uncertain.New(2, 0.3)
if err != nil {
	panic(err)
}
sum, product := x.Add(y), x.Mul(y)
fmt.Printf("sum: %.3g +/- %.3g\n", sum.Nominal(), sum.StdDev())
fmt.Printf("product: %.3g +/- %.3g\n", product.Nominal(), product.StdDev())
```

For error handling, also import `errors`:

```go
_, err := uncertain.New(1, -0.1)
fmt.Println("invalid deviation:", errors.Is(err, uncertain.ErrInvalidStdDev))
```

<!-- expected output of go/example_test.go -->
```text
sum: 5 +/- 0.5
product: 6 +/- 1.2
invalid deviation: true
```

## cgo package

The optional package `uncertaincgo` has import path
`ricemath.com/uncertain/cgo`. Build the static library before building a cgo client:

```sh
cargo build --release -p ricemath-uncertain-capi
```

Enable cgo and use a C compiler. The package links `target/release/libricemath_uncertain_capi.a`,
`dl`, `pthread` and `m` with the flags in its source. With `CGO_ENABLED=0`, only its package comment builds;
the pure Go package remains available on all five cross targets checked by the gate.

`New` and `CorrelatedValues` return errors compatible with the pure Go package's `errors.Is` values.
Arithmetic and inspection use the same method names and panic on an invalid or closed handle.
The C API exposes `float64` values and Monte Carlo; it does not expose `Fixed[T]`.

Each `Value` owns a C handle. Call `Close` to free it promptly; `runtime.AddCleanup` also frees unreachable
handles, without a timing guarantee. Copies share ownership, so closing any copy closes all copies.
`Clone` creates a separately owned handle and preserves correlations. Arithmetic and math results also
have separate ownership. Synchronize `Close` with every concurrent use of the value or any copy.

`MonteCarlo` returns `uncertain.McResult`. Each sample crosses from C to Go through the callback;
the callback must not retain its input slice. A callback panic is saved, subsequent callbacks return NaN,
and the original panic is raised again after the C call returns.

One benchmark run on CPU model **Intel(R) Xeon(R) CPU @ 2.80GHz**, linux/amd64, Go's benchmark harness
with `GOMAXPROCS=2` and `-benchtime=100ms` (times depend on the compiler and workload):

| Benchmark | ns/op |
|---|---:|
| `BenchmarkExpressionGo` | 458.9 |
| `BenchmarkExpressionCgo` | 1296 |
| `BenchmarkMonteCarloGo` | 278926 |
| `BenchmarkMonteCarloCgo` | 295467 |

The expression uses three correlated inputs, `a.Mul(b).Add(c.Sin())`, and reads its deviation.
The Monte Carlo benchmarks use the same inputs, callback and seed, with 1000 samples per operation.
Use pure Go by default for portable builds and small expressions. Choose cgo when Rust's libm results
or integration with the C library are needed, and measure the actual workload before choosing it for speed.

The agreement tests and four benchmarks are in `go/cgo/uncertaincgo_test.go`:
`TestOracleAgreement` covers every arithmetic and math case at the route O header tolerances;
`TestCovarianceAndMonteCarlo` checks shared covariance and seeded samples;
`TestOracleAgreement` also exercises separately owned clones and idempotent closure;
`TestErrorsAndLifetime` checks typed errors and callback panic propagation.
