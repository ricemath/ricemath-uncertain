// Package uncertain propagates first-order uncertainty through calculations.
//
// A value of type [Uncertain] holds a nominal value and its derivatives with
// respect to independent inputs. Use [New] to make an independent input from a
// nominal value and a standard deviation. Use [Exact] to make a value that has
// no uncertainty. Arithmetic and math methods return new values and keep the
// correlation between values that share inputs.
//
// The package is pure Go. It uses the standard library only. It needs no cgo
// and no other module. It is a port of the Rust crate in the same repository.
//
// # Types
//
// [Uncertain] is the main type, based on float64. [Fixed] is the fixed-size
// type for float32 or float64. [McResult] holds the result of [MonteCarlo].
// [VarID] and [Derivative] describe the derivatives of a value.
// [UncertainError] is the error type.
//
// # Functions
//
// Methods of [Uncertain] do arithmetic ([Uncertain.Add], [Uncertain.Mul]) and
// math functions ([Uncertain.Sin], [Uncertain.Exp]). Free functions give
// [Covariance], [Correlation], [CovarianceMatrix], [CorrelatedValues], [Erf],
// [Erfc], [Gamma] and [MonteCarlo].
//
// # Errors
//
// [New] and [CorrelatedValues] return an error. The error values are
// comparable [UncertainError] constants, for example [ErrInvalidStdDev]. Use
// [errors.Is] to test them. Other functions follow IEEE 754 and can return NaN
// or infinity.
//
// # Examples
//
// See the examples in example_test.go. The pkg.go.dev page shows them under
// [New], [CorrelatedValues], [InputN] and [MonteCarlo].
package uncertain
