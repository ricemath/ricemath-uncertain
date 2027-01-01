package uncertain

import (
	"fmt"
	"math"
	"math/bits"
	"sync/atomic"
)

// Version is the public API version.
const Version = "0.1.2"

// VarID identifies an independent input.
type VarID uint64

// Derivative is a first derivative with respect to an input.
type Derivative struct {
	ID    VarID
	Value float64
}

// Uncertain holds a nominal value and derivatives in increasing identity order.
// Its zero value is exact zero. Copies preserve identities; methods expose no storage.
type Uncertain struct {
	nominal     float64
	derivatives []Derivative
	stdDevs     []float64
}

var nextID atomic.Uint64

// New creates an independent input. Negative or NaN deviations are invalid.
func New(nominal, stdDev float64) (Uncertain, error) {
	if math.IsNaN(stdDev) || stdDev < 0 {
		return Uncertain{}, ErrInvalidStdDev
	}
	for id := nextID.Load(); ; id = nextID.Load() {
		if id == math.MaxUint64 {
			return Uncertain{}, ErrVarIDExhausted
		}
		if nextID.CompareAndSwap(id, id+1) {
			return Uncertain{nominal: nominal, derivatives: []Derivative{{ID: VarID(id), Value: 1}}, stdDevs: []float64{stdDev}}, nil
		}
	}
}

// Exact creates a value with no uncertain inputs.
func Exact(v float64) Uncertain { return Uncertain{nominal: v} }

// ExactI64 creates an exact whole number or returns ErrInexactInteger.
// MinInt64 is exact; MaxInt64 and 2^53 + 1 are refused.
func ExactI64(value int64) (Uncertain, error) {
	magnitude := uint64(value)
	if value < 0 {
		magnitude = uint64(-(value + 1)) + 1
	}
	if magnitude != 0 && bits.Len64(magnitude)-bits.TrailingZeros64(magnitude) > 53 {
		return Uncertain{}, fmt.Errorf("%w: %d", ErrInexactInteger, value)
	}
	return Exact(float64(value)), nil
}

// Nominal returns the nominal value.
func (u Uncertain) Nominal() float64 { return u.nominal }

// Derivatives returns an independent slice in increasing identity order.
func (u Uncertain) Derivatives() []Derivative {
	return append([]Derivative(nil), u.derivatives...)
}
