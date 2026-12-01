package uncertain

// The libm boundary and the analytic first derivatives of src/math.rs.
//
// Bits: the Rust calls 30 libm functions. sqrt, floor, round, fabs, copysign are
// exact or correctly rounded, so Go's math gives the same bits; fmax gets a
// helper with the libm NaN rule (Go's math.Max returns NaN); hypot is the port
// in libm.go. The others (exp, exp2, expm1, log, log1p, log10, log2, cbrt, pow,
// sin, cos, tan, asin, acos, atan, atan2, sinh, cosh, tanh, asinh, acosh, atanh,
// erf, erfc, tgamma, lgamma) use Go's own algorithms and can differ from libm in
// the last bits; for float32 Go computes in float64 and rounds, where libm has
// f32 routines. A port of all of them is thousands of lines; the Go results are
// checked instead against the oracle fixtures at the header tolerances and the
// f32 rule of docs/f32.md.

import "math"

// Float is the set of scalar types of the math functions.
type Float interface{ ~float32 | ~float64 }

// k rounds a float64 constant to T.
func k[T Float](v float64) T { return T(v) }

// lift calls a float64 function and rounds the result to T.
func lift[T Float](f func(float64) float64, x T) T { return T(f(float64(x))) }

func lift2[T Float](f func(float64, float64) float64, x, y T) T {
	return T(f(float64(x), float64(y)))
}

func exp[T Float](x T) T         { return lift(math.Exp, x) }
func exp2[T Float](x T) T        { return lift(math.Exp2, x) }
func expm1[T Float](x T) T       { return lift(math.Expm1, x) }
func ln[T Float](x T) T          { return lift(math.Log, x) }
func ln1p[T Float](x T) T        { return lift(math.Log1p, x) }
func log10[T Float](x T) T       { return lift(math.Log10, x) }
func log2[T Float](x T) T        { return lift(math.Log2, x) }
func sqrt[T Float](x T) T        { return lift(math.Sqrt, x) }
func cbrt[T Float](x T) T        { return lift(math.Cbrt, x) }
func pow[T Float](x, y T) T      { return lift2(math.Pow, x, y) }
func sin[T Float](x T) T         { return lift(math.Sin, x) }
func cos[T Float](x T) T         { return lift(math.Cos, x) }
func tan[T Float](x T) T         { return lift(math.Tan, x) }
func asin[T Float](x T) T        { return lift(math.Asin, x) }
func acos[T Float](x T) T        { return lift(math.Acos, x) }
func atan[T Float](x T) T        { return lift(math.Atan, x) }
func atan2[T Float](y, x T) T    { return lift2(math.Atan2, y, x) }
func sinh[T Float](x T) T        { return lift(math.Sinh, x) }
func cosh[T Float](x T) T        { return lift(math.Cosh, x) }
func tanh[T Float](x T) T        { return lift(math.Tanh, x) }
func asinh[T Float](x T) T       { return lift(math.Asinh, x) }
func acosh[T Float](x T) T       { return lift(math.Acosh, x) }
func atanh[T Float](x T) T       { return lift(math.Atanh, x) }
func erf[T Float](x T) T         { return lift(math.Erf, x) }
func erfc[T Float](x T) T        { return lift(math.Erfc, x) }
func tgamma[T Float](x T) T      { return lift(math.Gamma, x) }
func floor[T Float](x T) T       { return lift(math.Floor, x) }
func round[T Float](x T) T       { return lift(math.Round, x) }
func fabs[T Float](x T) T        { return lift(math.Abs, x) }
func copysign[T Float](x, y T) T { return lift2(math.Copysign, x, y) }

func lgamma[T Float](x T) T {
	y, _ := math.Lgamma(float64(x))
	return T(y)
}

func isNaN[T Float](x T) bool { return math.IsNaN(float64(x)) }

// fmax returns the other argument when one is NaN, as libm does.
func fmax[T Float](x, y T) T {
	switch {
	case isNaN(x):
		return y
	case isNaN(y):
		return x
	}
	return lift2(math.Max, x, y)
}

// hypotT selects hypotf for a 32-bit T, found by rounding a value that needs more bits.
func hypotT[T Float](x, y T) T {
	probe := 1 + 0x1p-30
	if float64(T(probe)) != probe {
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

func dExp[T Float](x T) (T, T) {
	y := exp(x)
	return y, y
}

func dExp2[T Float](x T) (T, T) {
	y := exp2(x)
	return y, T(y * k[T](math.Ln2))
}

func dExpM1[T Float](x T) (T, T) { return expm1(x), exp(x) }
func dLn[T Float](x T) (T, T)    { return ln(x), defined(x > 0, 1/x) }
func dLn1p[T Float](x T) (T, T)  { return ln1p(x), defined(x > -1, 1/(1+x)) }

func dLog10[T Float](x T) (T, T) { return log10(x), defined(x > 0, (1/x)/k[T](math.Ln10)) }
func dLog2[T Float](x T) (T, T)  { return log2(x), defined(x > 0, (1/x)/k[T](math.Ln2)) }

func dLog[T Float](x, base T) (T, T) {
	b := ln(base)
	return ln(x) / b, defined(x > 0 && base > 0 && base != 1, (1/x)/b)
}

func dSqrt[T Float](x T) (T, T) {
	y := sqrt(x)
	return y, defined(x > 0, k[T](0.5)/y)
}

func dCbrt[T Float](x T) (T, T) {
	y := cbrt(x)
	return y, defined(x != 0, (1/y)/y/3)
}

func dPowf[T Float](x, p T) (T, T) {
	var derivative T
	switch p {
	case 0:
		derivative = 0
	case 1:
		derivative = 1
	default:
		derivative = defined(x != 0 || p > 1, T(p*pow(x, p-1)))
	}
	return pow(x, p), derivative
}

func dPowi[T Float](x T, p int32) (T, T) { return dPowf(x, k[T](float64(p))) }

func dPow[T Float](x, p T) (T, T, T) {
	y, dx := dPowf(x, p)
	return y, dx, defined(x > 0, T(y*ln(x)))
}

func dSin[T Float](x T) (T, T) { return sin(x), cos(x) }
func dCos[T Float](x T) (T, T) { return cos(x), -sin(x) }

func dTan[T Float](x T) (T, T) {
	c := cos(x)
	return tan(x), 1 / c / c
}

func dAsin[T Float](x T) (T, T) {
	return asin(x), defined(fabs(x) < 1, 1/sqrt(T((1-x)*(1+x))))
}

func dAcos[T Float](x T) (T, T) {
	_, d := dAsin(x)
	return acos(x), -d
}

func dAtan[T Float](x T) (T, T) {
	h := hypotT(1, x)
	return atan(x), (1 / h) / h
}

func dAtan2[T Float](y, x T) (T, T, T) {
	h := hypotT(x, y)
	valid := h != 0 && (y != 0 || !(x < 0))
	return atan2(y, x), defined(valid, (x/h)/h), defined(valid, -(y/h)/h)
}

func dSinh[T Float](x T) (T, T) { return sinh(x), cosh(x) }
func dCosh[T Float](x T) (T, T) { return cosh(x), sinh(x) }

func dTanh[T Float](x T) (T, T) {
	e := exp(T(-2 * fabs(x)))
	return tanh(x), T(T(4*e) / T((1+e)*(1+e)))
}

func dAsinh[T Float](x T) (T, T) { return asinh(x), 1 / hypotT(x, 1) }

func dAcosh[T Float](x T) (T, T) {
	return acosh(x), defined(x > 1, (1/sqrt(x-1))/sqrt(x+1))
}

func dAtanh[T Float](x T) (T, T) {
	return atanh(x), defined(fabs(x) < 1, (1/(1-x))/(1+x))
}

func dHypot[T Float](x, y T) (T, T, T) {
	h := hypotT(x, y)
	return h, defined(h != 0, x/h), defined(h != 0, y/h)
}

func dAbs[T Float](x T) (T, T) {
	sign := k[T](-1)
	if x > 0 {
		sign = 1
	}
	return fabs(x), defined(x != 0, sign)
}

func dErf[T Float](x T) (T, T) {
	return erf(x), T(2 / sqrt(k[T](math.Pi)) * exp(T(-x*x)))
}

func dErfc[T Float](x T) (T, T) {
	_, d := dErf(x)
	return erfc(x), -d
}

// digamma is the logarithmic derivative of gamma: recurrence to a positive
// asymptotic region, then the Bernoulli series through x^-16. Reflection bounds
// work for large negative arguments; reduction before sin/cos keeps pole distance.
func digamma[T Float](x T) T {
	if isNaN(x) || x == k[T](math.Inf(-1)) || (x <= 0 && x == floor(x)) {
		return k[T](math.NaN())
	}
	if x < -32 {
		pi := k[T](math.Pi)
		r := x - round(x)
		angle := T(pi * r)
		return digamma(1-x) - T(pi*cos(angle))/sin(angle)
	}
	var correction T
	for x < 16 {
		correction -= 1 / x
		x++
	}
	z := 1 / x / x
	s := k[T](1.0/12.0) - T(z*k[T](3617.0/8160.0))
	for _, c := range []float64{691.0 / 32760.0, 1.0 / 132.0, 1.0 / 240.0, 1.0 / 252.0, 1.0 / 120.0, 1.0 / 12.0} {
		s = k[T](c) - T(z*s)
	}
	series := T(z * s)
	return correction + ln(x) - k[T](0.5)/x - series
}

func dGamma[T Float](x T) (T, T) {
	y := tgamma(x)
	derivative := T(exp(lgamma(x)) * digamma(x))
	if copysign(1, y) < 0 {
		derivative = -derivative
	}
	return y, derivative
}
