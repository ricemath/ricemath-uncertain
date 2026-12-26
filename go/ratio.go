package uncertain

import (
	"math"
	"math/big"
)

// RatioKind names the shape of a ratio interval.
type RatioKind uint8

// The kinds match the Rust enum RatioInterval.
const (
	// RatioBounded is every r with Lower <= r <= Upper.
	RatioBounded RatioKind = iota + 1
	// RatioOutside is every r <= AtMost or r >= AtLeast (the denominator may be 0).
	RatioOutside
	// RatioAtMost is every r <= AtMost.
	RatioAtMost
	// RatioAtLeast is every r >= AtLeast.
	RatioAtLeast
	// RatioUnlimited means every ratio agrees with the data.
	RatioUnlimited
)

// String returns the Rust name of the kind.
func (k RatioKind) String() string {
	switch k {
	case RatioBounded:
		return "Bounded"
	case RatioOutside:
		return "Outside"
	case RatioAtMost:
		return "AtMost"
	case RatioAtLeast:
		return "AtLeast"
	case RatioUnlimited:
		return "Unlimited"
	default:
		return "Unknown"
	}
}

// RatioError describes an invalid ratio interval call.
type RatioError uint8

// Error values match the Rust RatioError variants in declaration order.
const (
	ErrRatioNonFinite RatioError = iota + 1
	ErrRatioNegativeStdDev
	ErrRatioInvalidCorrelation
	ErrRatioInvalidFactor
	ErrRatioZeroDenominator
)

func (e RatioError) Error() string {
	switch e {
	case ErrRatioNonFinite:
		return "a value is not finite"
	case ErrRatioNegativeStdDev:
		return "a standard deviation is negative"
	case ErrRatioInvalidCorrelation:
		return "the correlation is outside [-1, 1]"
	case ErrRatioInvalidFactor:
		return "the factor k is not above 0"
	case ErrRatioZeroDenominator:
		return "the denominator is 0 with standard deviation 0"
	default:
		return "unknown ratio interval error"
	}
}

// RatioInterval is the set of ratios that agree with the data.
//
// Read Kind first. A limit that does not exist for the kind is NaN: it is not a usable number,
// and HasLower, HasUpper, HasAtMost and HasAtLeast report which limits exist.
//
//	Bounded:   Lower and Upper exist.
//	Outside:   AtMost and AtLeast exist (every r <= AtMost or r >= AtLeast).
//	AtMost:    only AtMost exists.
//	AtLeast:   only AtLeast exists.
//	Unlimited: no limit exists.
type RatioInterval struct {
	Kind    RatioKind
	Lower   float64
	Upper   float64
	AtMost  float64
	AtLeast float64
}

// HasLower reports whether Lower is a usable number.
func (i RatioInterval) HasLower() bool { return !math.IsNaN(i.Lower) }

// HasUpper reports whether Upper is a usable number.
func (i RatioInterval) HasUpper() bool { return !math.IsNaN(i.Upper) }

// HasAtMost reports whether AtMost is a usable number.
func (i RatioInterval) HasAtMost() bool { return !math.IsNaN(i.AtMost) }

// HasAtLeast reports whether AtLeast is a usable number.
func (i RatioInterval) HasAtLeast() bool { return !math.IsNaN(i.AtLeast) }

// Contains reports whether the ratio r is in the set. NaN is never in it.
func (i RatioInterval) Contains(r float64) bool {
	if math.IsNaN(r) {
		return false
	}
	switch i.Kind {
	case RatioBounded:
		return r >= i.Lower && r <= i.Upper
	case RatioOutside:
		return r <= i.AtMost || r >= i.AtLeast
	case RatioAtMost:
		return r <= i.AtMost
	case RatioAtLeast:
		return r >= i.AtLeast
	case RatioUnlimited:
		return true
	default:
		return false
	}
}

func ratioResult(kind RatioKind, lower, upper, atMost, atLeast float64) RatioInterval {
	return RatioInterval{Kind: kind, Lower: lower, Upper: upper, AtMost: atMost, AtLeast: atLeast}
}

// RatioIntervalCall returns the interval (Fieller) of a/b for plain numbers with standard
// deviations, a correlation and a factor k. The inputs are taken as normal; k = 1.96 gives about 95 %.
func RatioIntervalCall(a, ua, b, ub, correlation, k float64) (RatioInterval, error) {
	if err := ratioCheck(a, ua, b, ub, correlation, k); err != nil {
		return RatioInterval{}, err
	}
	return ratioFieller(a, ua, b, ub, correlation, k), nil
}

func ratioFieller(a, ua, b, ub, correlation, k float64) RatioInterval {
	sa := math.Max(math.Abs(a), ua)
	if sa == 0 {
		sa = 1
	}
	sb := math.Max(math.Abs(b), ub)
	a1, ua1, b1, ub1 := a/sa, ua/sa, b/sb, ub/sb
	k2 := k * k
	bigA := float64(b1-float64(k*ub1)) * float64(b1+float64(k*ub1))
	bigC := float64(a1-float64(k*ua1)) * float64(a1+float64(k*ua1))
	bigB := float64(a1*b1) - float64(float64(float64(k2*correlation)*ua1)*ub1)
	p := b1 * ua1
	q := a1 * ub1
	m := p - float64(correlation*q)
	g := (1 - correlation) * (1 + correlation)
	s := float64(m*m) + float64(float64(g*q)*q)
	w := float64(float64(float64(g*ua1)*ua1)*ub1) * ub1
	d := s - float64(k2*w)
	rho := sa / sb
	return ratioSolve(bigA, bigB, bigC, d, k, rho)
}

func ratioSolve(bigA, bigB, bigC, d, k, rho float64) RatioInterval {
	nan := math.NaN()
	back := func(r float64) float64 {
		if r == 0 {
			return 0
		}
		return r * rho
	}
	sign := 1.0
	if bigB < 0 {
		sign = -1
	}
	if bigA == 0 {
		if bigB == 0 {
			return ratioResult(RatioUnlimited, nan, nan, nan, nan)
		}
		x := back(bigC / (bigB + bigB))
		if bigB > 0 {
			return ratioResult(RatioAtLeast, nan, nan, nan, x)
		}
		return ratioResult(RatioAtMost, nan, nan, x, nan)
	}
	if bigA < 0 && d <= 0 {
		return ratioResult(RatioUnlimited, nan, nan, nan, nan)
	}
	root := 0.0
	if d > 0 {
		root = math.Sqrt(d)
	}
	t := bigB + float64(float64(sign*k)*root)
	r1 := t / bigA
	r2 := 0.0
	if t != 0 {
		r2 = bigC / t
	}
	lo, hi := back(r1), back(r2)
	if lo > hi {
		lo, hi = hi, lo
	}
	if bigA > 0 {
		return ratioResult(RatioBounded, lo, hi, nan, nan)
	}
	return ratioResult(RatioOutside, nan, nan, lo, hi)
}

// RatioIntervalOf returns the interval of a/b for two uncertain values. The covariance of the
// shared inputs gives the correlation. Errors are as for RatioIntervalCall.
func RatioIntervalOf(a, b Uncertain, k float64) (RatioInterval, error) {
	ua, ub := a.StdDev(), b.StdDev()
	corr := 0.0
	if ua > 0 && ub > 0 {
		corr = Covariance(a, b) / ua / ub
		corr = math.Min(1, math.Max(-1, corr))
	}
	return RatioIntervalCall(a.Nominal(), ua, b.Nominal(), ub, corr, k)
}

// ExactRat converts an exact fraction to a value with no uncertainty. The result is the nearest
// float64; ok is false when the fraction is nil or out of the range of float64.
func ExactRat(r *big.Rat) (u Uncertain, ok bool) {
	if r == nil {
		return Uncertain{}, false
	}
	f, _ := r.Float64()
	if math.IsInf(f, 0) {
		return Uncertain{}, false
	}
	return Exact(f), true
}

func ratioCheck(a, ua, b, ub, correlation, k float64) error {
	for _, v := range [...]float64{a, ua, b, ub, correlation, k} {
		if !isFinite(v) {
			return ErrRatioNonFinite
		}
	}
	switch {
	case ua < 0 || ub < 0:
		return ErrRatioNegativeStdDev
	case correlation < -1 || correlation > 1:
		return ErrRatioInvalidCorrelation
	case k <= 0:
		return ErrRatioInvalidFactor
	case b == 0 && ub == 0:
		return ErrRatioZeroDenominator
	}
	return nil
}
