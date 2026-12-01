package uncertain

import "math"

// UncertainN holds dense derivatives over a fixed number of declared inputs.
// Equal indices identify the same input and must use consistent deviations.
// Methods allocate independent storage; copies can safely share immutable storage.
// The zero value is exact zero with no inputs. Do not mix unrelated input bases.
//
//nolint:revive // The public name matches the Rust UncertainN API.
type UncertainN[T Float] struct {
	nominal              T
	derivatives, stdDevs []T
}

// InputN declares input index in [0,n). Infinity is a valid deviation.
// Invalid dimensions, negative deviations, and NaN deviations return false.
func InputN[T Float](n, index int, nominal, stdDev T) (UncertainN[T], bool) {
	if n < 0 || index < 0 || index >= n || stdDev < 0 || isNaN(stdDev) {
		return UncertainN[T]{}, false
	}
	out := ExactN[T](n, nominal)
	out.derivatives[index], out.stdDevs[index] = 1, stdDev
	return out, true
}

// ExactN creates a constant with n input slots. Negative n panics.
func ExactN[T Float](n int, v T) UncertainN[T] {
	return UncertainN[T]{nominal: v, derivatives: make([]T, n), stdDevs: make([]T, n)}
}

// CorrelatedN constructs an independent basis for the supplied covariance matrix.
// The matrix must be n by n, finite, symmetric and positive semidefinite within
// max(1e-12,64*epsilon(T))*max(abs(cov)). Empty and singular matrices are valid.
func CorrelatedN[T Float](nominals []T, cov [][]T) ([]UncertainN[T], bool) {
	n := len(nominals)
	if len(cov) != n {
		return nil, false
	}
	lower, ok := choleskyN(cov)
	if !ok {
		return nil, false
	}
	out := make([]UncertainN[T], n)
	for i, v := range nominals {
		out[i] = ExactN[T](n, v)
		copy(out[i].derivatives, lower[i])
		for j := range out[i].stdDevs {
			out[i].stdDevs[j] = 1
		}
	}
	return out, true
}

// choleskyN factors a finite symmetric positive semidefinite matrix.
func choleskyN[T Float](cov [][]T) ([][]T, bool) {
	n := len(cov)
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
	lower := make([][]T, n)
	for i := range lower {
		lower[i] = make([]T, n)
		for j := 0; j <= i; j++ {
			if lift(math.Abs, cov[i][j]-cov[j][i]) > tolerance {
				return nil, false
			}
			residual := cov[i][i]
			if i != j {
				residual = T(T(0.5*cov[i][j]) + T(0.5*cov[j][i]))
			}
			for k := 0; k < j; k++ {
				residual -= T(lower[i][k] * lower[j][k])
			}
			if !isFinite(float64(residual)) || (i == j && residual < -tolerance) {
				return nil, false
			}
			switch {
			case i == j:
				lower[i][j] = lift(math.Sqrt, fmax(residual, 0))
			case lower[j][j] == 0:
				if lift(math.Abs, residual) > tolerance {
					return nil, false
				}
			default:
				lower[i][j] = residual / lower[j][j]
				if !isFinite(float64(lower[i][j])) {
					return nil, false
				}
			}
		}
	}
	return lower, true
}

// Nominal returns the central value.
func (u UncertainN[T]) Nominal() T { return u.nominal }

// Derivatives returns a copy of sensitivities in input index order.
func (u UncertainN[T]) Derivatives() []T { return append([]T(nil), u.derivatives...) }

// terms returns active uncertainty contributions, normalized by scale.
func (u UncertainN[T]) terms(scale T) []T {
	out := make([]T, 0, len(u.derivatives))
	for i, d := range u.derivatives {
		if d != 0 {
			out = append(out, T(d*u.stdDevs[i])/scale)
		}
	}
	return out
}

// StdDev returns a scaled norm. Undefined active derivatives propagate NaN.
func (u UncertainN[T]) StdDev() T {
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
func (u UncertainN[T]) Variance() T { return u.Covariance(u) }

// Covariance returns the covariance of values using the same input basis.
// All operations on different dimensions panic with a dimension mismatch.
func (u UncertainN[T]) Covariance(o UncertainN[T]) T { return u.scaledCovariance(o, 1, 1) }

// Correlation returns normalized covariance, or NaN for zero deviation.
func (u UncertainN[T]) Correlation(o UncertainN[T]) T {
	u.sameDimension(o)
	sa, sb := u.StdDev(), o.StdDev()
	if sa == 0 || sb == 0 {
		return k[T](math.NaN())
	}
	return u.scaledCovariance(o, sa, sb)
}

func (u UncertainN[T]) sameDimension(o UncertainN[T]) {
	if len(u.derivatives) != len(o.derivatives) {
		panic("UncertainN: dimension mismatch")
	}
}

func (u UncertainN[T]) scaledCovariance(o UncertainN[T], sa, sb T) T {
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

func (u UncertainN[T]) unary(nominal, derivative T) UncertainN[T] {
	out := ExactN[T](len(u.derivatives), nominal)
	copy(out.stdDevs, u.stdDevs)
	for i, d := range u.derivatives {
		if d != 0 {
			out.derivatives[i] = T(d * derivative)
		}
	}
	return out
}

func (u UncertainN[T]) combine(o UncertainN[T], nominal, left, right T) UncertainN[T] {
	u.sameDimension(o)
	out := ExactN[T](len(u.derivatives), nominal)
	for i, a := range u.derivatives {
		b := o.derivatives[i]
		var l, r T
		if a != 0 {
			l = T(left * a)
		}
		if b != 0 {
			r = T(right * b)
		}
		out.derivatives[i] = l + r
		out.stdDevs[i] = u.stdDevs[i]
		if a == 0 {
			out.stdDevs[i] = o.stdDevs[i]
		}
	}
	return out
}

// Add returns u+o with correlations retained.
func (u UncertainN[T]) Add(o UncertainN[T]) UncertainN[T] {
	return u.combine(o, u.nominal+o.nominal, 1, 1)
}

// Sub returns u-o with correlations retained.
func (u UncertainN[T]) Sub(o UncertainN[T]) UncertainN[T] {
	return u.combine(o, u.nominal-o.nominal, 1, -1)
}

// Mul returns u*o with correlations retained.
func (u UncertainN[T]) Mul(o UncertainN[T]) UncertainN[T] {
	return u.combine(o, u.nominal*o.nominal, o.nominal, u.nominal)
}

// Div returns u/o with correlations retained.
func (u UncertainN[T]) Div(o UncertainN[T]) UncertainN[T] {
	q := u.nominal / o.nominal
	return u.combine(o, q, 1/o.nominal, -(q / o.nominal))
}

// Neg returns -u.
func (u UncertainN[T]) Neg() UncertainN[T] {
	return u.combine(ExactN[T](len(u.derivatives), 0), -u.nominal, -1, 0)
}

// AddFloat returns u+v with v exact.
func (u UncertainN[T]) AddFloat(v T) UncertainN[T] { return u.Add(ExactN[T](len(u.derivatives), v)) }

// SubFloat returns u-v with v exact.
func (u UncertainN[T]) SubFloat(v T) UncertainN[T] { return u.Sub(ExactN[T](len(u.derivatives), v)) }

// MulFloat returns u*v with v exact.
func (u UncertainN[T]) MulFloat(v T) UncertainN[T] { return u.Mul(ExactN[T](len(u.derivatives), v)) }

// DivFloat returns u/v with v exact.
func (u UncertainN[T]) DivFloat(v T) UncertainN[T] { return u.Div(ExactN[T](len(u.derivatives), v)) }

// Exp applies Exp with first-order propagation.
func (u UncertainN[T]) Exp() UncertainN[T] { return u.unary(dExp(u.nominal)) }

// Exp2 applies Exp2 with first-order propagation.
func (u UncertainN[T]) Exp2() UncertainN[T] { return u.unary(dExp2(u.nominal)) }

// ExpM1 applies ExpM1 with first-order propagation.
func (u UncertainN[T]) ExpM1() UncertainN[T] { return u.unary(dExpM1(u.nominal)) }

// Ln applies Ln with first-order propagation.
func (u UncertainN[T]) Ln() UncertainN[T] { return u.unary(dLn(u.nominal)) }

// Ln1p applies Ln1p with first-order propagation.
func (u UncertainN[T]) Ln1p() UncertainN[T] { return u.unary(dLn1p(u.nominal)) }

// Log10 applies Log10 with first-order propagation.
func (u UncertainN[T]) Log10() UncertainN[T] { return u.unary(dLog10(u.nominal)) }

// Log2 applies Log2 with first-order propagation.
func (u UncertainN[T]) Log2() UncertainN[T] { return u.unary(dLog2(u.nominal)) }

// Sqrt applies Sqrt with first-order propagation.
func (u UncertainN[T]) Sqrt() UncertainN[T] { return u.unary(dSqrt(u.nominal)) }

// Cbrt applies Cbrt with first-order propagation.
func (u UncertainN[T]) Cbrt() UncertainN[T] { return u.unary(dCbrt(u.nominal)) }

// Sin applies Sin with first-order propagation.
func (u UncertainN[T]) Sin() UncertainN[T] { return u.unary(dSin(u.nominal)) }

// Cos applies Cos with first-order propagation.
func (u UncertainN[T]) Cos() UncertainN[T] { return u.unary(dCos(u.nominal)) }

// Tan applies Tan with first-order propagation.
func (u UncertainN[T]) Tan() UncertainN[T] { return u.unary(dTan(u.nominal)) }

// Asin applies Asin with first-order propagation.
func (u UncertainN[T]) Asin() UncertainN[T] { return u.unary(dAsin(u.nominal)) }

// Acos applies Acos with first-order propagation.
func (u UncertainN[T]) Acos() UncertainN[T] { return u.unary(dAcos(u.nominal)) }

// Atan applies Atan with first-order propagation.
func (u UncertainN[T]) Atan() UncertainN[T] { return u.unary(dAtan(u.nominal)) }

// Sinh applies Sinh with first-order propagation.
func (u UncertainN[T]) Sinh() UncertainN[T] { return u.unary(dSinh(u.nominal)) }

// Cosh applies Cosh with first-order propagation.
func (u UncertainN[T]) Cosh() UncertainN[T] { return u.unary(dCosh(u.nominal)) }

// Tanh applies Tanh with first-order propagation.
func (u UncertainN[T]) Tanh() UncertainN[T] { return u.unary(dTanh(u.nominal)) }

// Asinh applies Asinh with first-order propagation.
func (u UncertainN[T]) Asinh() UncertainN[T] { return u.unary(dAsinh(u.nominal)) }

// Acosh applies Acosh with first-order propagation.
func (u UncertainN[T]) Acosh() UncertainN[T] { return u.unary(dAcosh(u.nominal)) }

// Atanh applies Atanh with first-order propagation.
func (u UncertainN[T]) Atanh() UncertainN[T] { return u.unary(dAtanh(u.nominal)) }

// Abs applies Abs with first-order propagation.
func (u UncertainN[T]) Abs() UncertainN[T] { return u.unary(dAbs(u.nominal)) }

// Erf applies Erf with first-order propagation.
func (u UncertainN[T]) Erf() UncertainN[T] { return u.unary(dErf(u.nominal)) }

// Erfc applies Erfc with first-order propagation.
func (u UncertainN[T]) Erfc() UncertainN[T] { return u.unary(dErfc(u.nominal)) }

// Gamma applies Gamma with first-order propagation.
func (u UncertainN[T]) Gamma() UncertainN[T] { return u.unary(dGamma(u.nominal)) }

// Log applies Log with an exact parameter.
func (u UncertainN[T]) Log(base T) UncertainN[T] { return u.unary(dLog(u.nominal, base)) }

// Powi applies Powi with an exact parameter.
func (u UncertainN[T]) Powi(n int32) UncertainN[T] { return u.unary(dPowi(u.nominal, n)) }

// Powf applies Powf with an exact parameter.
func (u UncertainN[T]) Powf(p T) UncertainN[T] { return u.unary(dPowf(u.nominal, p)) }

// binary applies two partial derivatives while retaining correlations.
func (u UncertainN[T]) binary(o UncertainN[T], d func(T, T) (T, T, T)) UncertainN[T] {
	nominal, left, right := d(u.nominal, o.nominal)
	return u.combine(o, nominal, left, right)
}

// Pow applies Pow and retains correlations.
func (u UncertainN[T]) Pow(o UncertainN[T]) UncertainN[T] { return u.binary(o, dPow[T]) }

// Atan2 applies Atan2 and retains correlations.
func (u UncertainN[T]) Atan2(o UncertainN[T]) UncertainN[T] { return u.binary(o, dAtan2[T]) }

// Hypot applies Hypot and retains correlations.
func (u UncertainN[T]) Hypot(o UncertainN[T]) UncertainN[T] { return u.binary(o, dHypot[T]) }
