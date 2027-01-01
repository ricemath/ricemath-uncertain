package uncertain

// UncertainError describes an invalid input or covariance specification.
//
//nolint:revive // Public name matches the Rust error type.
type UncertainError uint8

// Error values match the Rust UncertainError variants in declaration order.
const (
	ErrInvalidStdDev UncertainError = iota + 1
	ErrDimensionMismatch
	ErrNonFiniteCovariance
	ErrNotSymmetric
	ErrNotPositiveSemidefinite
	ErrVarIDExhausted
	ErrInexactInteger
)

func (e UncertainError) Error() string {
	switch e {
	case ErrInexactInteger:
		return "inexact_integer: whole number is not exact in an f64"
	case ErrInvalidStdDev:
		return "standard deviation must be nonnegative and not NaN"
	case ErrDimensionMismatch:
		return "covariance dimensions do not match nominal values"
	case ErrNonFiniteCovariance:
		return "covariance entries must be finite"
	case ErrNotSymmetric:
		return "covariance matrix is not symmetric"
	case ErrNotPositiveSemidefinite:
		return "covariance matrix is not positive semidefinite"
	case ErrVarIDExhausted:
		return "independent input identities exhausted"
	default:
		return "unknown uncertainty error"
	}
}
