# uncertain

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/uncertain.svg)](https://pkg.go.dev/ricemath.com/uncertain)

This module propagates first-order uncertainty through calculations and tracks correlation between values. It is a port of the Rust crate of this repository. It uses the Go standard library only.

## Install

```sh
go get ricemath.com/uncertain@latest
```

Use the Go version in the `go` line of [go.mod](go.mod). The module needs no cgo and no other module.

## Example

```go
package main

import (
	"fmt"

	uncertain "ricemath.com/uncertain"
)

func main() {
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
}
```

```text
sum: 5 +/- 0.5
product: 6 +/- 1.2
```

## Functions

| Name | Use |
|---|---|
| `New` | Make an independent input from a nominal value and a standard deviation. |
| `Exact` | Make a value with no uncertainty. |
| `Uncertain` | The value type. Methods: `Nominal`, `StdDev`, `Variance`, `Derivatives`. |
| `Add`, `Sub`, `Mul`, `Div`, `Neg` | Arithmetic methods. `AddFloat`, `SubFloat`, `MulFloat` and `DivFloat` take an exact scalar. |
| `Covariance`, `Correlation`, `CovarianceMatrix` | Covariance and correlation of values that share inputs. |
| `CorrelatedValues` | Make correlated inputs from nominal values and a covariance matrix. |
| `Exp`, `Ln`, `Sqrt`, `Pow`, `Sin`, `Cos`, `Atan2`, `Hypot` and others | Math methods. The full list is in docs/go.md. |
| `Erf`, `Erfc`, `Gamma` | Special functions. |
| `Fixed`, `InputN`, `ExactN`, `CorrelatedN` | Fixed-size values for `float32` or `float64`. |
| `MonteCarlo`, `McResult`, `AgreesWith` | Monte Carlo check of the linear result. |

## Errors

`New` and `CorrelatedValues` return an `error`. The error values are `ErrInvalidStdDev`, `ErrDimensionMismatch`, `ErrNonFiniteCovariance`, `ErrNotSymmetric`, `ErrNotPositiveSemidefinite` and `ErrVarIDExhausted`. Use `errors.Is` to test them.

## Accuracy

Arithmetic and covariance use the operation order of the Rust crate. They give the same bits for the same inputs. Other transcendental functions use Go's `math` package. They can differ from Rust in the last bits. The tests check them against the oracle fixtures at the tolerances in the fixture headers. The Monte Carlo summary can also differ from Rust.

## Versions

Each release is a git tag of the form `go/vX.Y.Z`. The version is the version of the Rust crate. Version v0 makes no stability promise. See [CHANGELOG.md](CHANGELOG.md).

## Documentation

- https://pkg.go.dev/ricemath.com/uncertain
- https://github.com/ricemath/ricemath-uncertain/blob/HEAD/docs/go.md

## Licence

MIT OR Apache-2.0. See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).
