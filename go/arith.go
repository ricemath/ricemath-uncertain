package uncertain

import "math"

// StdDev returns the standard deviation, using a scaled norm to avoid overflow.
// A NaN term yields NaN even beside an infinite term. Rust: Uncertain::std_dev.
func (u Uncertain) StdDev() float64 {
	norm := 0.0
	for i, d := range u.derivatives {
		term := d.Value * u.stdDevs[i]
		if math.IsNaN(norm) || math.IsNaN(term) {
			return math.NaN()
		}
		norm = hypot(norm, term)
	}
	return norm
}

// Variance returns the variance of the linear approximation. Rust: Uncertain::variance.
func (u Uncertain) Variance() float64 { return Covariance(u, u) }

// Add returns a + b, retaining correlations. Rust: Add::add.
func (u Uncertain) Add(b Uncertain) Uncertain {
	return u.combine(b, u.nominal+b.nominal, 1, 1)
}

// Sub returns a - b, retaining correlations. Rust: Sub::sub.
func (u Uncertain) Sub(b Uncertain) Uncertain {
	return u.combine(b, u.nominal-b.nominal, 1, -1)
}

// Mul returns a * b, retaining correlations. Rust: Mul::mul.
func (u Uncertain) Mul(b Uncertain) Uncertain {
	return u.combine(b, u.nominal*b.nominal, b.nominal, u.nominal)
}

// Div returns a / b, retaining correlations. Rust: Div::div.
func (u Uncertain) Div(b Uncertain) Uncertain {
	quot := u.nominal / b.nominal
	return u.combine(b, quot, 1/b.nominal, -quot/b.nominal)
}

// Neg returns -a. Rust: Neg::neg.
func (u Uncertain) Neg() Uncertain { return u.combine(Exact(0), -u.nominal, -1, 0) }

// AddFloat returns a + Exact(f). Rust: Add::add for f64.
func (u Uncertain) AddFloat(f float64) Uncertain { return u.Add(Exact(f)) }

// SubFloat returns a - Exact(f). Rust: Sub::sub for f64.
func (u Uncertain) SubFloat(f float64) Uncertain { return u.Sub(Exact(f)) }

// MulFloat returns a * Exact(f). Rust: Mul::mul for f64.
func (u Uncertain) MulFloat(f float64) Uncertain { return u.Mul(Exact(f)) }

// DivFloat returns a / Exact(f). Rust: Div::div for f64.
func (u Uncertain) DivFloat(f float64) Uncertain { return u.Div(Exact(f)) }

// unary scales every derivative and keeps zero entries. Rust: Uncertain::unary.
func (u Uncertain) unary(nominal, derivative float64) Uncertain {
	out := Exact(nominal)
	out.derivatives = append([]Derivative(nil), u.derivatives...)
	out.stdDevs = append([]float64(nil), u.stdDevs...)
	for i := range out.derivatives {
		out.derivatives[i].Value *= derivative
	}
	return out
}

// combine merges derivatives by input identity and drops zeros. Rust: Uncertain::combine.
func (u Uncertain) combine(rhs Uncertain, nominal, left, right float64) Uncertain {
	out := Exact(nominal)
	n := len(u.derivatives) + len(rhs.derivatives)
	out.derivatives = make([]Derivative, 0, n)
	out.stdDevs = make([]float64, 0, n)
	i, j := 0, 0
	for i < len(u.derivatives) || j < len(rhs.derivatives) {
		var id VarID
		var d, s float64
		switch {
		case j == len(rhs.derivatives) || (i < len(u.derivatives) && u.derivatives[i].ID < rhs.derivatives[j].ID):
			id, d, s = u.derivatives[i].ID, left*u.derivatives[i].Value, u.stdDevs[i]
			i++
		case i == len(u.derivatives) || rhs.derivatives[j].ID < u.derivatives[i].ID:
			id, d, s = rhs.derivatives[j].ID, right*rhs.derivatives[j].Value, rhs.stdDevs[j]
			j++
		default:
			id = u.derivatives[i].ID
			d = float64(left*u.derivatives[i].Value) + float64(right*rhs.derivatives[j].Value)
			s = u.stdDevs[i]
			i++
			j++
		}
		if d != 0 {
			out.derivatives = append(out.derivatives, Derivative{ID: id, Value: d})
			out.stdDevs = append(out.stdDevs, s)
		}
	}
	return out
}

// Covariance returns the covariance contributed by shared inputs. Rust: covariance.
func Covariance(a, b Uncertain) float64 { return scaledCovariance(a, b, 1, 1) }

func scaledCovariance(a, b Uncertain, sa, sb float64) float64 {
	sum := 0.0
	i, j := 0, 0
	for i < len(a.derivatives) && j < len(b.derivatives) {
		idA, idB := a.derivatives[i].ID, b.derivatives[j].ID
		switch {
		case idA < idB:
			i++
		case idA > idB:
			j++
		default:
			left := a.derivatives[i].Value * a.stdDevs[i] / sa
			right := b.derivatives[j].Value * b.stdDevs[j] / sb
			sum = float64(left*right) + sum
			i++
			j++
		}
	}
	return sum
}

// Correlation returns the correlation, or NaN if either deviation is zero. Rust: correlation.
func Correlation(a, b Uncertain) float64 {
	sa, sb := a.StdDev(), b.StdDev()
	if sa == 0 || sb == 0 {
		return math.NaN()
	}
	return scaledCovariance(a, b, sa, sb)
}

// CovarianceMatrix returns the symmetric covariance matrix. Rust: covariance_matrix.
func CovarianceMatrix(values []Uncertain) [][]float64 {
	result := make([][]float64, len(values))
	for i := range values {
		result[i] = make([]float64, len(values))
		for j := 0; j <= i; j++ {
			value := Covariance(values[i], values[j])
			result[i][j] = value
			result[j][i] = value
		}
	}
	return result
}
