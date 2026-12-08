package uncertain

// Bits: the Rust calls 30 libm functions. sqrt, floor, round, fabs, copysign are exact or
// correctly rounded, so Go's math gives the same bits; fmax gets a helper with the libm
// NaN rule (Go's math.Max returns NaN); hypot is the port in libm.go. The others (exp,
// exp2, expm1, log, log1p, log10, log2, cbrt, pow, sin, cos, tan, asin, acos, atan, atan2,
// sinh, cosh, tanh, asinh, acosh, atanh, erf, erfc, tgamma, lgamma) use Go's own
// algorithms and can differ from libm in the last bits; for float32 Go computes in float64
// and rounds, where libm has f32 routines. A port of all of them is thousands of lines;
// the Go results are checked instead against the oracle fixtures at the header tolerances
// and the f32 rule of docs/f32.md.

import "math"

// Float is the set of scalar types of the math functions.
type Float interface{ ~float32 | ~float64 }

func k[T Float](v float64) T { return T(v) }

func isNaN[T Float](x T) bool { return math.IsNaN(float64(x)) }

// lift and lift2 are the libm boundary: a math function in float64, rounded to T.
func lift[T Float](f func(float64) float64, x T) T { return T(f(float64(x))) }

func lift2[T Float](f func(float64, float64) float64, x, y T) T {
	return T(f(float64(x), float64(y)))
}

// fmax returns the other argument when one is NaN, as libm does.
func fmax[T Float](x, y T) T {
	if isNaN(x) || y > x {
		return y
	}
	return x
}

// hypotT selects hypotf for a 32-bit T, found by rounding a value that needs more bits.
func hypotT[T Float](x, y T) T {
	if k[T](1+0x1p-30) == 1 {
		return T(hypotf(float32(x), float32(y)))
	}
	return T(hypot(float64(x), float64(y)))
}

// defined replaces a derivative with NaN where the real derivative is undefined.
func defined[T Float](condition bool, derivative T) T {
	if condition {
		return derivative
	}
	return k[T](math.NaN())
}

// Each d function returns the nominal and then the partial derivatives.
func dExp[T Float](x T) (nominal, deriv T) { return lift(math.Exp, x), lift(math.Exp, x) }

func dExp2[T Float](x T) (nominal, deriv T) {
	return lift(math.Exp2, x), T(lift(math.Exp2, x) * k[T](math.Ln2))
}

func dExpM1[T Float](x T) (nominal, deriv T) { return lift(math.Expm1, x), lift(math.Exp, x) }

func dLn[T Float](x T) (nominal, deriv T) { return lift(math.Log, x), defined(x > 0, 1/x) }

func dLn1p[T Float](x T) (nominal, deriv T) { return lift(math.Log1p, x), defined(x > -1, 1/(1+x)) }

func dLog10[T Float](x T) (nominal, deriv T) {
	return lift(math.Log10, x), defined(x > 0, (1/x)/k[T](math.Ln10))
}

func dLog2[T Float](x T) (nominal, deriv T) {
	return lift(math.Log2, x), defined(x > 0, (1/x)/k[T](math.Ln2))
}

func dLog[T Float](x, base T) (nominal, deriv T) {
	b := lift(math.Log, base)
	return lift(math.Log, x) / b, defined(x > 0 && base > 0 && base != 1, (1/x)/b)
}

func dSqrt[T Float](x T) (nominal, deriv T) {
	return lift(math.Sqrt, x), defined(x > 0, k[T](0.5)/lift(math.Sqrt, x))
}

func dCbrt[T Float](x T) (nominal, deriv T) {
	y := lift(math.Cbrt, x)
	return y, defined(x != 0, (1/y)/y/3)
}

func dPowf[T Float](x, p T) (nominal, deriv T) {
	var d T // stays 0 when p is 0
	if p == 1 {
		d = 1
	} else if p != 0 {
		d = defined(x != 0 || p > 1, T(p*lift2(math.Pow, x, p-1)))
	}
	return lift2(math.Pow, x, p), d
}

func dPowi[T Float](x T, p int32) (nominal, deriv T) { return dPowf(x, k[T](float64(p))) }

func dPow[T Float](x, p T) (nominal, dx, dp T) {
	y, dx := dPowf(x, p)
	return y, dx, defined(x > 0, T(y*lift(math.Log, x)))
}

func dSin[T Float](x T) (nominal, deriv T) { return lift(math.Sin, x), lift(math.Cos, x) }

func dCos[T Float](x T) (nominal, deriv T) { return lift(math.Cos, x), -lift(math.Sin, x) }

func dTan[T Float](x T) (nominal, deriv T) {
	return lift(math.Tan, x), 1 / lift(math.Cos, x) / lift(math.Cos, x)
}

func second[T Float](_, derivative T) T { return derivative }

func dAsin[T Float](x T) (nominal, deriv T) {
	return lift(math.Asin, x), defined(lift(math.Abs, x) < 1, 1/lift(math.Sqrt, T((1-x)*(1+x))))
}

func dAcos[T Float](x T) (nominal, deriv T) { return lift(math.Acos, x), -second(dAsin(x)) }

func dAtan[T Float](x T) (nominal, deriv T) {
	return lift(math.Atan, x), (1 / hypotT(1, x)) / hypotT(1, x)
}

func dAtan2[T Float](y, x T) (nominal, dy, dx T) {
	h := hypotT(x, y)
	valid := h != 0 && (y != 0 || x >= 0 || isNaN(x))
	return lift2(math.Atan2, y, x), defined(valid, (x/h)/h), defined(valid, -(y/h)/h)
}

func dSinh[T Float](x T) (nominal, deriv T) { return lift(math.Sinh, x), lift(math.Cosh, x) }

func dCosh[T Float](x T) (nominal, deriv T) { return lift(math.Cosh, x), lift(math.Sinh, x) }

func dTanh[T Float](x T) (nominal, deriv T) {
	e := lift(math.Exp, T(-2*lift(math.Abs, x)))
	return lift(math.Tanh, x), T(T(4*e) / T((1+e)*(1+e)))
}

func dAsinh[T Float](x T) (nominal, deriv T) { return lift(math.Asinh, x), 1 / hypotT(x, 1) }

func dAcosh[T Float](x T) (nominal, deriv T) {
	return lift(math.Acosh, x), defined(x > 1, (1/lift(math.Sqrt, x-1))/lift(math.Sqrt, x+1))
}

func dAtanh[T Float](x T) (nominal, deriv T) {
	return lift(math.Atanh, x), defined(lift(math.Abs, x) < 1, (1/(1-x))/(1+x))
}

func dHypot[T Float](x, y T) (nominal, dx, dy T) {
	h := hypotT(x, y)
	return h, defined(h != 0, x/h), defined(h != 0, y/h)
}

func dAbs[T Float](x T) (nominal, deriv T) {
	sign := k[T](-1)
	if x > 0 {
		sign = 1
	}
	return lift(math.Abs, x), defined(x != 0, sign)
}

func dErf[T Float](x T) (nominal, deriv T) {
	return lift(math.Erf, x), T(2 / lift(math.Sqrt, k[T](math.Pi)) * lift(math.Exp, T(-x*x)))
}

func dErfc[T Float](x T) (nominal, deriv T) { return lift(math.Erfc, x), -second(dErf(x)) }

// digamma: recurrence to 16, then the Bernoulli series through x^-16. Reflection bounds work
// for large negative arguments; reduction before sin/cos keeps pole distance.
func digamma[T Float](x T) T {
	if isNaN(x) || x == k[T](math.Inf(-1)) || (x <= 0 && x == lift(math.Floor, x)) {
		return k[T](math.NaN())
	}
	if x < -32 {
		pi := k[T](math.Pi)
		angle := T(pi * (x - lift(math.Round, x)))
		return digamma(1-x) - T(pi*lift(math.Cos, angle))/lift(math.Sin, angle)
	}
	var correction T
	for ; x < 16; x++ {
		correction -= 1 / x
	}
	z := 1 / x / x
	s := k[T](1.0/12.0) - T(z*k[T](3617.0/8160.0))
	for _, c := range []float64{691.0 / 32760.0, 1.0 / 132.0, 1.0 / 240.0, 1.0 / 252.0, 1.0 / 120.0, 1.0 / 12.0} {
		s = k[T](c) - T(z*s)
	}
	return correction + lift(math.Log, x) - k[T](0.5)/x - T(z*s)
}

func dGamma[T Float](x T) (nominal, deriv T) {
	y := lift(math.Gamma, x)
	logMagnitude, _ := math.Lgamma(float64(x))
	derivative := T(lift(math.Exp, T(logMagnitude)) * digamma(x))
	if math.Signbit(float64(y)) {
		derivative = -derivative
	}
	return y, derivative
}
