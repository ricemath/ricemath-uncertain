package uncertain

import "fmt"

// LengthMismatchError ports Rust BatchError::LengthMismatch: batch slices differ in length.
type LengthMismatchError struct {
	// A is the length of the first input.
	A int
	// B is the length of the second input, or the first input for VarianceBatch.
	B int
	// Out is the length of the output.
	Out int
}

// Error formats the lengths as Rust BatchError::fmt does.
func (e *LengthMismatchError) Error() string {
	return fmt.Sprintf("batch length mismatch: a %d, b %d, out %d", e.A, e.B, e.Out)
}

func batchLengths(a, b, out int) error {
	if a != b || b != out {
		return &LengthMismatchError{A: a, B: b, Out: out}
	}
	return nil
}

func binaryBatch[T Float](a, b, out []Fixed[T], scalar func(Fixed[T], Fixed[T]) Fixed[T]) error {
	if err := batchLengths(len(a), len(b), len(out)); err != nil {
		return err
	}
	for i := range out {
		out[i] = scalar(a[i], b[i])
	}
	return nil
}

// AddBatch ports Rust add_batch, setting each output lane to the scalar Add result.
// Unequal lengths return *LengthMismatchError before any write; empty slices are valid.
func AddBatch[T Float](a, b, out []Fixed[T]) error {
	return binaryBatch(a, b, out, Fixed[T].Add)
}

// SubBatch ports Rust sub_batch, setting each output lane to the scalar Sub result.
// Unequal lengths return *LengthMismatchError before any write; empty slices are valid.
func SubBatch[T Float](a, b, out []Fixed[T]) error {
	return binaryBatch(a, b, out, Fixed[T].Sub)
}

// MulBatch ports Rust mul_batch, setting each output lane to the scalar Mul result.
// Unequal lengths return *LengthMismatchError before any write; empty slices are valid.
func MulBatch[T Float](a, b, out []Fixed[T]) error {
	return binaryBatch(a, b, out, Fixed[T].Mul)
}

// DivBatch ports Rust div_batch, setting each output lane to the scalar Div result.
// Unequal lengths return *LengthMismatchError before any write; empty slices are valid.
func DivBatch[T Float](a, b, out []Fixed[T]) error {
	return binaryBatch(a, b, out, Fixed[T].Div)
}

// CovarianceBatch ports Rust covariance_batch, setting each output lane to scalar Covariance.
// Unequal lengths return *LengthMismatchError before any write; empty slices are valid.
func CovarianceBatch[T Float](a, b []Fixed[T], out []T) error {
	if err := batchLengths(len(a), len(b), len(out)); err != nil {
		return err
	}
	for i := range out {
		out[i] = a[i].Covariance(b[i])
	}
	return nil
}

// VarianceBatch ports Rust variance_batch, setting each output lane to scalar Variance.
// Unequal lengths return *LengthMismatchError before any write, with A and B both
// reporting len(values). Empty slices are valid.
func VarianceBatch[T Float](values []Fixed[T], out []T) error {
	if err := batchLengths(len(values), len(values), len(out)); err != nil {
		return err
	}
	for i := range out {
		out[i] = values[i].Variance()
	}
	return nil
}
