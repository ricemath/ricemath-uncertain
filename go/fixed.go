package uncertain

import "math"

// Fixed holds dense derivatives over a fixed number of declared inputs.
// Equal indices share an input with consistent deviations; methods allocate independent storage.
// Math methods use first-order propagation; undefined active derivatives yield NaN.
// The zero value is exact zero with no inputs. Do not mix unrelated input bases.
type Fixed[T Float] struct {
	nominal              T
	derivatives, stdDevs []T
}

// InputN declares input index in [0,n). Infinity is a valid deviation.
// Invalid dimensions, negative deviations, and NaN deviations return false.
func InputN[T Float](n, index int, nominal, stdDev T) (Fixed[T], bool) {
	if n < 0 || index < 0 || index >= n || stdDev < 0 || isNaN(stdDev) {
		return Fixed[T]{}, false
	}
	out := ExactN[T](n, nominal)
	out.derivatives[index], out.stdDevs[index] = 1, stdDev
	return out, true
}

// ExactN creates a constant with n input slots. Negative n panics.
func ExactN[T Float](n int, v T) Fixed[T] {
	return Fixed[T]{nominal: v, derivatives: make([]T, n), stdDevs: make([]T, n)}
}

// CorrelatedN constructs an independent basis for the supplied covariance matrix.
// The matrix must be n by n, finite, symmetric and positive semidefinite within
// max(1e-12,64*epsilon(T))*max(abs(cov)). Empty and singular matrices are valid.
func CorrelatedN[T Float](nominals []T, cov [][]T) ([]Fixed[T], bool) {
	n := len(nominals)
	if len(cov) != n {
		return nil, false
	}
	var scale T
	for _, row := range cov {
		if len(row) != n {
			return nil, false
		}
		for _, v := range row {
			if !isFinite(float64(v)) {
				return nil, false
			}
			scale = fmax(scale, lift(math.Abs, v))
		}
	}
	epsilon := k[T](0x1p-52)
	if k[T](1+0x1p-30) == 1 {
		epsilon = k[T](0x1p-23)
	}
	tolerance := T(fmax(k[T](1e-12), T(64*epsilon)) * scale)
	out := make([]Fixed[T], n)
	for i, nominal := range nominals {
		out[i] = ExactN[T](n, nominal)
		for j := 0; j <= i; j++ {
			if lift(math.Abs, cov[i][j]-cov[j][i]) > tolerance {
				return nil, false
			}
			residual := cov[i][i]
			if i != j {
				residual = T(T(0.5*cov[i][j]) + T(0.5*cov[j][i]))
			}
			out[i].stdDevs[j] = 1
			for k := 0; k < j; k++ {
				residual -= T(out[i].derivatives[k] * out[j].derivatives[k])
			}
			if !isFinite(float64(residual)) || (i == j && residual < -tolerance) {
				return nil, false
			}
			switch {
			case i == j:
				out[i].derivatives[j] = lift(math.Sqrt, fmax(residual, 0))
			case out[j].derivatives[j] == 0:
				if lift(math.Abs, residual) > tolerance {
					return nil, false
				}
			default:
				out[i].derivatives[j] = residual / out[j].derivatives[j]
				if !isFinite(float64(out[i].derivatives[j])) {
					return nil, false
				}
			}
		}
	}
	return out, true
}

// Nominal returns the central value.
func (u Fixed[T]) Nominal() T { return u.nominal }

// Derivatives returns a copy of sensitivities in input index order.
func (u Fixed[T]) Derivatives() []T { return append([]T(nil), u.derivatives...) }

func (u Fixed[T]) terms(scale T) []T {
	out := make([]T, 0, len(u.derivatives))
	for i, d := range u.derivatives {
		if d != 0 {
			out = append(out, T(d*u.stdDevs[i])/scale)
		}
	}
	return out
}

// StdDev returns a scaled norm. Undefined active derivatives propagate NaN.
func (u Fixed[T]) StdDev() T {
	var norm T
	for _, term := range u.terms(1) {
		if isNaN(norm) || isNaN(term) {
			return k[T](math.NaN())
		}
		norm = hypotT(norm, term)
	}
	return norm
}

// Variance returns self-covariance, which can overflow before StdDev.
func (u Fixed[T]) Variance() T { return u.Covariance(u) }

// Covariance returns the covariance of values using the same input basis.
// All operations on different dimensions panic with a dimension mismatch.
func (u Fixed[T]) Covariance(o Fixed[T]) T { return u.scaledCovariance(o, 1, 1) }

// Correlation returns normalized covariance, or NaN for zero deviation.
func (u Fixed[T]) Correlation(o Fixed[T]) T {
	u.sameDimension(o)
	sa, sb := u.StdDev(), o.StdDev()
	if sa == 0 || sb == 0 {
		return k[T](math.NaN())
	}
	return u.scaledCovariance(o, sa, sb)
}

func (u Fixed[T]) sameDimension(o Fixed[T]) {
	if len(u.derivatives) != len(o.derivatives) {
		panic("Fixed: dimension mismatch")
	}
}

func (u Fixed[T]) scaledCovariance(o Fixed[T], sa, sb T) T {
	u.sameDimension(o)
	var sum T
	for i, a := range u.derivatives {
		b := o.derivatives[i]
		if a != 0 && b != 0 {
			left := T(a*u.stdDevs[i]) / sa
			right := T(b*o.stdDevs[i]) / sb
			sum = T(left*right) + sum
		}
	}
	return sum
}

func (u Fixed[T]) unary(nominal, derivative T) Fixed[T] {
	out := ExactN[T](len(u.derivatives), nominal)
	copy(out.stdDevs, u.stdDevs)
	for i, d := range u.derivatives {
		if d != 0 {
			out.derivatives[i] = T(d * derivative)
		}
	}
	return out
}

func (u Fixed[T]) combine(o Fixed[T], nominal, left, right T) Fixed[T] {
	u.sameDimension(o)
	out := u.unary(nominal, left)
	for i, a := range u.derivatives {
		var r T
		if b := o.derivatives[i]; b != 0 {
			r = T(right * b)
		}
		out.derivatives[i] += r
		if a == 0 {
			out.stdDevs[i] = o.stdDevs[i]
		}
	}
	return out
}

// Add returns u+o with correlations retained.
func (u Fixed[T]) Add(o Fixed[T]) Fixed[T] {
	return u.combine(o, u.nominal+o.nominal, 1, 1)
}

// Sub returns u-o with correlations retained.
func (u Fixed[T]) Sub(o Fixed[T]) Fixed[T] {
	return u.combine(o, u.nominal-o.nominal, 1, -1)
}

// Mul returns u*o with correlations retained.
func (u Fixed[T]) Mul(o Fixed[T]) Fixed[T] {
	return u.combine(o, u.nominal*o.nominal, o.nominal, u.nominal)
}

// Div returns u/o with correlations retained.
func (u Fixed[T]) Div(o Fixed[T]) Fixed[T] {
	q := u.nominal / o.nominal
	return u.combine(o, q, 1/o.nominal, -(q / o.nominal))
}

// Neg returns -u.
func (u Fixed[T]) Neg() Fixed[T] {
	return u.combine(ExactN[T](len(u.derivatives), 0), -u.nominal, -1, 0)
}

// AddFloat returns u+v with v exact.
func (u Fixed[T]) AddFloat(v T) Fixed[T] { return u.Add(ExactN[T](len(u.derivatives), v)) }

// SubFloat returns u-v with v exact.
func (u Fixed[T]) SubFloat(v T) Fixed[T] { return u.Sub(ExactN[T](len(u.derivatives), v)) }

// MulFloat returns u*v with v exact.
func (u Fixed[T]) MulFloat(v T) Fixed[T] { return u.Mul(ExactN[T](len(u.derivatives), v)) }

// DivFloat returns u/v with v exact.
func (u Fixed[T]) DivFloat(v T) Fixed[T] { return u.Div(ExactN[T](len(u.derivatives), v)) }

// Exp propagates the first-order derivative of the function Exp to u.
func (u Fixed[T]) Exp() Fixed[T] { return u.unary(dExp(u.nominal)) }

// Exp2 propagates the first-order derivative of the function Exp2 to u.
func (u Fixed[T]) Exp2() Fixed[T] { return u.unary(dExp2(u.nominal)) }

// ExpM1 propagates the first-order derivative of the function ExpM1 to u.
func (u Fixed[T]) ExpM1() Fixed[T] { return u.unary(dExpM1(u.nominal)) }

// Ln propagates the first-order derivative of the function Ln to u.
func (u Fixed[T]) Ln() Fixed[T] { return u.unary(dLn(u.nominal)) }

// Ln1p propagates the first-order derivative of the function Ln1p to u.
func (u Fixed[T]) Ln1p() Fixed[T] { return u.unary(dLn1p(u.nominal)) }

// Log10 propagates the first-order derivative of the function Log10 to u.
func (u Fixed[T]) Log10() Fixed[T] { return u.unary(dLog10(u.nominal)) }

// Log2 propagates the first-order derivative of the function Log2 to u.
func (u Fixed[T]) Log2() Fixed[T] { return u.unary(dLog2(u.nominal)) }

// Sqrt propagates the first-order derivative of the function Sqrt to u.
func (u Fixed[T]) Sqrt() Fixed[T] { return u.unary(dSqrt(u.nominal)) }

// Cbrt propagates the first-order derivative of the function Cbrt to u.
func (u Fixed[T]) Cbrt() Fixed[T] { return u.unary(dCbrt(u.nominal)) }

// Sin propagates the first-order derivative of the function Sin to u.
func (u Fixed[T]) Sin() Fixed[T] { return u.unary(dSin(u.nominal)) }

// Cos propagates the first-order derivative of the function Cos to u.
func (u Fixed[T]) Cos() Fixed[T] { return u.unary(dCos(u.nominal)) }

// Tan propagates the first-order derivative of the function Tan to u.
func (u Fixed[T]) Tan() Fixed[T] { return u.unary(dTan(u.nominal)) }

// Asin propagates the first-order derivative of the function Asin to u.
func (u Fixed[T]) Asin() Fixed[T] { return u.unary(dAsin(u.nominal)) }

// Acos propagates the first-order derivative of the function Acos to u.
func (u Fixed[T]) Acos() Fixed[T] { return u.unary(dAcos(u.nominal)) }

// Atan propagates the first-order derivative of the function Atan to u.
func (u Fixed[T]) Atan() Fixed[T] { return u.unary(dAtan(u.nominal)) }

// Sinh propagates the first-order derivative of the function Sinh to u.
func (u Fixed[T]) Sinh() Fixed[T] { return u.unary(dSinh(u.nominal)) }

// Cosh propagates the first-order derivative of the function Cosh to u.
func (u Fixed[T]) Cosh() Fixed[T] { return u.unary(dCosh(u.nominal)) }

// Tanh propagates the first-order derivative of the function Tanh to u.
func (u Fixed[T]) Tanh() Fixed[T] { return u.unary(dTanh(u.nominal)) }

// Asinh propagates the first-order derivative of the function Asinh to u.
func (u Fixed[T]) Asinh() Fixed[T] { return u.unary(dAsinh(u.nominal)) }

// Acosh propagates the first-order derivative of the function Acosh to u.
func (u Fixed[T]) Acosh() Fixed[T] { return u.unary(dAcosh(u.nominal)) }

// Atanh propagates the first-order derivative of the function Atanh to u.
func (u Fixed[T]) Atanh() Fixed[T] { return u.unary(dAtanh(u.nominal)) }

// Abs propagates the first-order derivative of the function Abs to u.
func (u Fixed[T]) Abs() Fixed[T] { return u.unary(dAbs(u.nominal)) }

// Erf propagates the first-order derivative of the function Erf to u.
func (u Fixed[T]) Erf() Fixed[T] { return u.unary(dErf(u.nominal)) }

// Erfc propagates the first-order derivative of the function Erfc to u.
func (u Fixed[T]) Erfc() Fixed[T] { return u.unary(dErfc(u.nominal)) }

// Gamma propagates the first-order derivative of the function Gamma to u.
func (u Fixed[T]) Gamma() Fixed[T] { return u.unary(dGamma(u.nominal)) }

// Log propagates the first-order derivative of the function Log to u.
func (u Fixed[T]) Log(base T) Fixed[T] { return u.unary(dLog(u.nominal, base)) }

// Powi propagates the first-order derivative of the function Powi to u.
func (u Fixed[T]) Powi(n int32) Fixed[T] { return u.unary(dPowi(u.nominal, n)) }

// Powf propagates the first-order derivative of the function Powf to u.
func (u Fixed[T]) Powf(p T) Fixed[T] { return u.unary(dPowf(u.nominal, p)) }

func (u Fixed[T]) binary(o Fixed[T], d func(T, T) (T, T, T)) Fixed[T] {
	nominal, left, right := d(u.nominal, o.nominal)
	return u.combine(o, nominal, left, right)
}

// Pow applies Pow and retains correlations.
func (u Fixed[T]) Pow(o Fixed[T]) Fixed[T] { return u.binary(o, dPow[T]) }

// Atan2 applies Atan2 and retains correlations.
func (u Fixed[T]) Atan2(o Fixed[T]) Fixed[T] { return u.binary(o, dAtan2[T]) }

// Hypot applies Hypot and retains correlations.
func (u Fixed[T]) Hypot(o Fixed[T]) Fixed[T] { return u.binary(o, dHypot[T]) }
