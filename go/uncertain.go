// Package uncertain tracks first-order uncertainty with independent input identities.
package uncertain

import (
	"math"
	"sync/atomic"
)

// Version is the public API version.
const Version = "0.1.0"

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

// Nominal returns the nominal value.
func (u Uncertain) Nominal() float64 { return u.nominal }

// Derivatives returns an independent slice in increasing identity order.
func (u Uncertain) Derivatives() []Derivative {
	return append([]Derivative(nil), u.derivatives...)
}
