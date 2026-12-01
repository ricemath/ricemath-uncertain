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
| 9 | cgo package | planned |

## Use

Use Go 1.24 or newer. The module path is `github.com/ricemath/ricemath-uncertain-rust/go`; its package is
`uncertain`. Nothing is published yet. Clone this repository and use a local `replace` line in your
application's `go.mod`, with the path adjusted to your clone:

```gomod
require github.com/ricemath/ricemath-uncertain-rust/go v0.0.0

replace github.com/ricemath/ricemath-uncertain-rust/go => ../ricemath-uncertain-rust/go
```

Import it with:

```go
import "github.com/ricemath/ricemath-uncertain-rust/go"
```

The library has no third-party module dependency and no `go.sum`. Values and results are managed by Go; there
are no handles to free. Copies preserve input identities. Separate `New` calls create independent inputs. The
zero value of `Uncertain` is exact zero. Returned derivative slices are copies, so modifying them does not
change the value. Choose consistent units: nominal values and deviations use the same units, variances use
squared units, and covariance uses the product of input units. Trigonometric arguments and
inverse-trigonometric results use radians.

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
| `UncertainError` | `UncertainError` and the `Err...` values below |

`Fixed[T]` also has the arithmetic, inspection and math methods listed above. Its input count `n` is fixed
when calling `InputN` or `ExactN`, rather than a Go type parameter; `CorrelatedN` derives it from the nominal
slice length. Storage uses slices and allocates, unlike Rust's allocation-free fixed arrays. Declare shared
inputs by equal indices with consistent deviations; do not mix unrelated input bases. Operations on different
input counts panic. `InputN` returns `(Fixed[T], bool)` and rejects invalid indices or dimensions, negative
deviations and NaN deviations. `ExactN` panics for negative `n`. `CorrelatedN` returns `([]Fixed[T], bool)`
and accepts empty and singular positive semidefinite matrices. Its type-dependent tolerance follows [the f32
specification](f32.md).

`CorrelatedValues` takes nominal values and a nested row-major covariance matrix. It accepts empty and
singular positive semidefinite matrices. Symmetry and Cholesky residual checks use `1e-12` times the largest
absolute covariance entry. `CovarianceMatrix` returns a nested symmetric matrix. Correlation is NaN if either
deviation is zero.

`MonteCarlo(inputs, f, samples, seed)` takes `[]Uncertain`, a `func([]float64) float64`, an `int` sample count
and a `uint64` seed. Its `McResult` fields are `Samples`, `Mean`, `StdDev`, `Low` and `High`. It draws
correlated normal inputs and reports sample deviation (divisor `samples - 1`) and nearest-rank 2.5% and 97.5%
quantiles. The callback receives reused storage and must not retain that slice. Zero or negative samples or an
unfactorable covariance give NaN summary fields; one sample gives NaN deviation. `result.AgreesWith(linear,
relTol)` compares linear and sampled deviations, using the sampled deviation as the relative scale. See [Monte
Carlo mode](monte-carlo.md) for the method and its limits.

Rust's batch functions and `batch_kernel` have no Go counterparts; Go callers can loop over scalar values.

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

`go/example_test.go` contains six executable examples with checked output. `TestDocsGoHoldsTheExample` in
`go/docs_test.go` checks both marked snippets and reports the document line for an output mismatch.
`TestDocsGoNamesEveryFunction` checks the documented entry points. Arithmetic and math fixture replays
exercise both oracle routes, while fixed-size replays cover `float64` and `float32` with at most four inputs.
The generator and fixture headers define the independent routes and tolerances; the tests do not generate
their expected values from this implementation.

Run `nice -n 10 tools/gate.sh` for the project gate. Its Go steps check:

- Standard-library-only module, build and `go vet`.
- `gofumpt`, `goimports`, `staticcheck` and `golangci-lint`.
- `go test -race` and one iteration of each benchmark.
- Cross builds for linux/arm64, darwin/arm64, windows/amd64, js/wasm and
  big-endian linux/s390x.

The gate reports unavailable optional tools as skipped and ends with `gate: green` on success.

## Example

Import `fmt` and `github.com/ricemath/ricemath-uncertain-rust/go`, then place this body inside a function. It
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

The two examples print, in order:

<!-- expected output of go/example_test.go -->
```text
sum: 5 +/- 0.5
product: 6 +/- 1.2
invalid deviation: true
```
