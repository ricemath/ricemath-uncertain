package uncertain

import (
	"math"
	"os"
	"strconv"
	"strings"
	"testing"
)

// Given either scalar type, indexed inputs preserve identities and independent storage.
func testFixedInputs[T Float](t *testing.T) {
	x, ok := InputN[T](3, 0, 3, 0.5)
	check(t, ok, "input")
	y, ok := InputN[T](3, 1, 4, 0.25)
	check(t, ok, "input")
	check(t, x.Sub(x).Nominal() == 0 && x.Sub(x).StdDev() == 0, "cancellation")
	check(t, x.Div(x).StdDev() == 0 && x.Div(x).Nominal() == 1, "division identity")
	check(t, x.Add(y).StdDev() == hypotT(T(0.5), T(0.25)), "independent norm")
	check(t, x.Covariance(x.Add(y)) == x.Variance() && x.Covariance(y) == 0, "covariance")
	check(t, x.Correlation(x.Neg()) == -1 && isNaN(x.Correlation(ExactN[T](3, 1))), "correlation")
	d := x.Derivatives()
	d[0] = 99
	_ = x.Sin()
	_ = x.Mul(y)
	_ = x.Neg()
	check(t, x.Nominal() == 3 && x.Derivatives()[0] == 1 && x.StdDev() == 0.5, "storage aliases")
	for _, c := range []struct {
		n, i int
		s    T
	}{{4, 4, 1}, {4, -1, 1}, {-1, 0, 1}, {0, 0, 1}, {4, 0, -1}, {4, 0, T(math.NaN())}} {
		_, ok = InputN[T](c.n, c.i, 1, c.s)
		check(t, !ok, c)
	}
	z, ok := InputN[T](2, 0, 0, 0)
	check(t, ok && isNaN(z.Sqrt().StdDev()), "undefined active derivative")
	check(t, ExactN[T](2, 0).Sqrt().StdDev() == 0, "exact endpoint")
	inf, ok := InputN[T](2, 1, 1, T(math.Inf(1)))
	check(t, ok && isNaN(z.Sqrt().Add(inf).StdDev()), "NaN beats infinity")
	large, ok := InputN[T](1, 0, 1, T(math.MaxFloat32/2))
	check(t, ok && large.StdDev() == T(math.MaxFloat32/2), "scaled norm")
}

func TestUncertainNInputs(t *testing.T) {
	testFixedInputs[float32](t)
	testFixedInputs[float64](t)
	x, _ := InputN[float32](2, 0, 1.5, 0.25)
	var got float32 = x.Sin().StdDev()
	want := math.Abs(math.Cos(1.5)) * 0.25
	check(t, math.Abs(float64(got)-want)/want <= f32Factor(t)*0x1p-23, "f32 rule docs/f32.md")
}

// Given covariance matrices, construction round-trips PSD matrices and rejects invalid shapes and entries.
func testFixedCorrelated[T Float](t *testing.T) {
	for _, c := range [][][]T{{{4, 2}, {2, 1}}, {{1, 2}, {2, 4}}, {{1, 0}, {0, 1}}, {{0, 0}, {0, 0}}} {
		nom := []T{1, 2}
		values, ok := CorrelatedN(nom, c)
		check(t, ok, c)
		for i := range values {
			for j := range values {
				check(t, math.Abs(float64(values[i].Covariance(values[j])-c[i][j])) <= specNumber(t, "tolerance ")*4, c)
			}
		}
		nom[0] = 9
		c[0][0] = 9
		check(t, values[0].Nominal() == 1, "nominal alias")
		original := values[1].Derivatives()
		_ = values[0].Sin()
		check(t, values[1].Derivatives()[0] == original[0], "row alias")
	}
	for _, c := range [][][]T{nil, {{1}}, {{1, 0}, {0}}, {{1, 0}, {0, 1}, {0, 0}}, {{1, 0.5}, {0.4, 1}}, {{1, 2}, {2, 1}}, {{0, 1}, {1, 0}}, {{-1, 0}, {0, 1}}, {{T(math.NaN()), 0}, {0, 1}}, {{T(math.Inf(1)), 0}, {0, 1}}} {
		_, ok := CorrelatedN([]T{0, 0}, c)
		check(t, !ok, c)
	}
	empty, ok := CorrelatedN([]T{}, [][]T{})
	check(t, ok && len(empty) == 0, "empty")
}

func TestCorrelatedN(t *testing.T) { testFixedCorrelated[float32](t); testFixedCorrelated[float64](t) }

func TestFixedDimensionMismatch(t *testing.T) {
	a, b := ExactN[float64](2, 1), ExactN[float64](3, 1)
	for _, op := range []func(){func() { a.Add(b) }, func() { a.Sub(b) }, func() { a.Mul(b) }, func() { a.Div(b) }, func() { a.Pow(b) }, func() { a.Atan2(b) }, func() { a.Hypot(b) }, func() { a.Covariance(b) }, func() { a.Correlation(b) }} {
		func() {
			defer func() {
				msg, ok := recover().(string)
				check(t, ok && strings.Contains(msg, "UncertainN: dimension mismatch"), msg)
			}()
			op()
		}()
	}
}

// Given n=1, all 31 math functions match Uncertain bits and independent scalar finite differences.
func TestFixedFunctions(t *testing.T) {
	cases := []struct {
		name    string
		fixed   func(UncertainN[float64]) UncertainN[float64]
		dynamic func(Uncertain) Uncertain
		scalar  func(float64) float64
		x       float64
	}{
		{"Exp", UncertainN[float64].Exp, Uncertain.Exp, math.Exp, 0.5},
		{"Exp2", UncertainN[float64].Exp2, Uncertain.Exp2, math.Exp2, 0.5},
		{"ExpM1", UncertainN[float64].ExpM1, Uncertain.ExpM1, math.Expm1, 0.5},
		{"Ln", UncertainN[float64].Ln, Uncertain.Ln, math.Log, 0.5},
		{"Ln1p", UncertainN[float64].Ln1p, Uncertain.Ln1p, math.Log1p, 0.5},
		{"Log10", UncertainN[float64].Log10, Uncertain.Log10, math.Log10, 0.5},
		{"Log2", UncertainN[float64].Log2, Uncertain.Log2, math.Log2, 0.5},
		{"Sqrt", UncertainN[float64].Sqrt, Uncertain.Sqrt, math.Sqrt, 0.5},
		{"Cbrt", UncertainN[float64].Cbrt, Uncertain.Cbrt, math.Cbrt, 0.5},
		{"Sin", UncertainN[float64].Sin, Uncertain.Sin, math.Sin, 0.5},
		{"Cos", UncertainN[float64].Cos, Uncertain.Cos, math.Cos, 0.5},
		{"Tan", UncertainN[float64].Tan, Uncertain.Tan, math.Tan, 0.5},
		{"Asin", UncertainN[float64].Asin, Uncertain.Asin, math.Asin, 0.5},
		{"Acos", UncertainN[float64].Acos, Uncertain.Acos, math.Acos, 0.5},
		{"Atan", UncertainN[float64].Atan, Uncertain.Atan, math.Atan, 0.5},
		{"Sinh", UncertainN[float64].Sinh, Uncertain.Sinh, math.Sinh, 0.5},
		{"Cosh", UncertainN[float64].Cosh, Uncertain.Cosh, math.Cosh, 0.5},
		{"Tanh", UncertainN[float64].Tanh, Uncertain.Tanh, math.Tanh, 0.5},
		{"Asinh", UncertainN[float64].Asinh, Uncertain.Asinh, math.Asinh, 0.5},
		{"Acosh", UncertainN[float64].Acosh, Uncertain.Acosh, math.Acosh, 1.5},
		{"Atanh", UncertainN[float64].Atanh, Uncertain.Atanh, math.Atanh, 0.5},
		{"Abs", UncertainN[float64].Abs, Uncertain.Abs, math.Abs, -0.5},
		{"Erf", UncertainN[float64].Erf, Erf, math.Erf, 0.5},
		{"Erfc", UncertainN[float64].Erfc, Erfc, math.Erfc, 0.5},
		{"Gamma", UncertainN[float64].Gamma, Gamma, math.Gamma, 0.5},
		{"Log", func(u UncertainN[float64]) UncertainN[float64] { return u.Log(3) }, func(u Uncertain) Uncertain { return u.Log(3) }, func(x float64) float64 { return math.Log(x) / math.Log(3) }, 0.5},
		{"Powi", func(u UncertainN[float64]) UncertainN[float64] { return u.Powi(3) }, func(u Uncertain) Uncertain { return u.Powi(3) }, func(x float64) float64 { return x * x * x }, 0.5},
		{"Powf", func(u UncertainN[float64]) UncertainN[float64] { return u.Powf(2.5) }, func(u Uncertain) Uncertain { return u.Powf(2.5) }, func(x float64) float64 { return math.Pow(x, 2.5) }, 0.5},
		{"Pow", func(u UncertainN[float64]) UncertainN[float64] { return u.Pow(u) }, func(u Uncertain) Uncertain { return u.Pow(u) }, func(x float64) float64 { return math.Pow(x, x) }, 0.5},
		{"Atan2", func(u UncertainN[float64]) UncertainN[float64] { return u.Atan2(u) }, func(u Uncertain) Uncertain { return u.Atan2(u) }, func(x float64) float64 { return math.Atan2(x, x) }, 0.5},
		{"Hypot", func(u UncertainN[float64]) UncertainN[float64] { return u.Hypot(u) }, func(u Uncertain) Uncertain { return u.Hypot(u) }, func(x float64) float64 { return math.Hypot(x, x) }, 0.5},
		{"Add", func(u UncertainN[float64]) UncertainN[float64] { return u.Add(u) }, func(u Uncertain) Uncertain { return u.Add(u) }, func(x float64) float64 { return x + x }, 0.5},
		{"Sub", func(u UncertainN[float64]) UncertainN[float64] { return u.Sub(u) }, func(u Uncertain) Uncertain { return u.Sub(u) }, func(x float64) float64 { return x - x }, 0.5},
		{"Mul", func(u UncertainN[float64]) UncertainN[float64] { return u.Mul(u) }, func(u Uncertain) Uncertain { return u.Mul(u) }, func(x float64) float64 { return x * x }, 0.5},
		{"Div", func(u UncertainN[float64]) UncertainN[float64] { return u.Div(u) }, func(u Uncertain) Uncertain { return u.Div(u) }, func(x float64) float64 { return x / x }, 0.5},
		{"AddFloat", func(u UncertainN[float64]) UncertainN[float64] { return u.AddFloat(2) }, func(u Uncertain) Uncertain { return u.AddFloat(2) }, func(x float64) float64 { return x + 2 }, 0.5},
		{"SubFloat", func(u UncertainN[float64]) UncertainN[float64] { return u.SubFloat(2) }, func(u Uncertain) Uncertain { return u.SubFloat(2) }, func(x float64) float64 { return x - 2 }, 0.5},
		{"MulFloat", func(u UncertainN[float64]) UncertainN[float64] { return u.MulFloat(2) }, func(u Uncertain) Uncertain { return u.MulFloat(2) }, func(x float64) float64 { return x * 2 }, 0.5},
		{"DivFloat", func(u UncertainN[float64]) UncertainN[float64] { return u.DivFloat(2) }, func(u Uncertain) Uncertain { return u.DivFloat(2) }, func(x float64) float64 { return x / 2 }, 0.5},
		{"Neg", UncertainN[float64].Neg, Uncertain.Neg, func(x float64) float64 { return -x }, 0.5},
	}
	step, tol := specNumber(t, "use a step of "), specNumber(t, "and relative tolerance ")
	for _, c := range cases {
		t.Run(c.name, func(t *testing.T) {
			u, ok := InputN[float64](1, 0, c.x, 0.25)
			check(t, ok, c.name)
			a, b := c.fixed(u), c.dynamic(mustNew(t, c.x, 0.25))
			derivative := 0.0
			if ds := b.Derivatives(); len(ds) > 0 {
				derivative = ds[0].Value
			}
			check(t, math.Float64bits(a.Nominal()) == math.Float64bits(b.Nominal()), "nominal bits")
			check(t, math.Float64bits(a.Derivatives()[0]) == math.Float64bits(derivative), "derivative bits")
			numeric := (c.scalar(c.x+step) - c.scalar(c.x-step)) / (2 * step)
			check(t, math.Abs(a.Derivatives()[0]-numeric) <= tol*math.Max(math.Abs(numeric), 1), "numerical derivative")
			check(t, math.Abs(a.Nominal()-c.scalar(c.x)) <= tol*math.Max(math.Abs(a.Nominal()), 1), "scalar nominal")
		})
	}
}

func f32Factor(t *testing.T) float64 {
	t.Helper()
	text, err := os.ReadFile("../docs/f32.md")
	check(t, err == nil, err)
	_, after, ok := strings.Cut(string(text), "f32 rule factor ")
	check(t, ok, "factor")
	factor, err := strconv.ParseFloat(strings.Fields(after)[0], 64)
	check(t, err == nil, err)
	return factor
}

// Given independent inputs, both binary partials and their propagated variance
// agree with numerical differentiation, including unused slots.
func TestFixedIndependentPartials(t *testing.T) {
	x, _ := InputN[float64](3, 0, 3.2, 0.2)
	y, _ := InputN[float64](3, 1, 1.3, 0.4)
	step, tol := specNumber(t, "use a step of "), specNumber(t, "and relative tolerance ")
	for _, c := range []struct {
		op  func(UncertainN[float64], UncertainN[float64]) UncertainN[float64]
		ref func(float64, float64) float64
	}{
		{UncertainN[float64].Add, func(a, b float64) float64 { return a + b }},
		{UncertainN[float64].Sub, func(a, b float64) float64 { return a - b }},
		{UncertainN[float64].Mul, func(a, b float64) float64 { return a * b }},
		{UncertainN[float64].Div, func(a, b float64) float64 { return a / b }},
		{UncertainN[float64].Pow, math.Pow},
		{UncertainN[float64].Atan2, math.Atan2},
		{UncertainN[float64].Hypot, math.Hypot},
	} {
		v := c.op(x, y)
		da := (c.ref(3.2+step, 1.3) - c.ref(3.2-step, 1.3)) / (2 * step)
		db := (c.ref(3.2, 1.3+step) - c.ref(3.2, 1.3-step)) / (2 * step)
		d := v.Derivatives()
		check(t, math.Abs(d[0]-da) <= tol*math.Max(1, math.Abs(da)) && math.Abs(d[1]-db) <= tol*math.Max(1, math.Abs(db)) && d[2] == 0, d)
		closeTo(t, v.Covariance(x), d[0]*0.2*0.2)
		closeTo(t, v.Variance(), d[0]*d[0]*0.2*0.2+d[1]*d[1]*0.4*0.4)
	}
}

// Given scaled nontrivial matrices, covariance round trips obey the core spec.
func TestCorrelatedNScaledAndTolerance(t *testing.T) {
	tol := specNumber(t, "tolerance ")
	for _, scale := range []float64{1e-200, 1, 1e200} {
		cov := [][]float64{{2 * scale, 0.3 * scale}, {0.3 * scale, 3 * scale}}
		v, ok := CorrelatedN([]float64{1, 2}, cov)
		check(t, ok, scale)
		for i := range v {
			for j := range v {
				check(t, math.Abs(v[i].Covariance(v[j])-cov[i][j]) <= tol*3*scale, scale)
			}
		}
		// The independent quadratic form checks a composed, correlated result.
		closeTo(t, v[0].Add(v[1]).Variance()/scale, 2+0.6+3)
	}
	for _, delta := range []float64{tol / 2, 2 * tol} {
		_, ok := CorrelatedN([]float64{0, 0}, [][]float64{{1, delta}, {0, 1}})
		check(t, ok == (delta < tol), delta)
	}
	eps := float32(math.Nextafter32(1, 2) - 1)
	_, ok := CorrelatedN([]float32{0, 0}, [][]float32{{1, 32 * eps}, {0, 1}})
	check(t, ok, "f32 tolerance")
	_, ok = CorrelatedN([]float32{0, 0}, [][]float32{{1, 128 * eps}, {0, 1}})
	check(t, !ok, "f32 asymmetry")
	v, ok := CorrelatedN([]float64{1, 2}, [][]float64{{2, 0.3}, {0.3, 3}})
	check(t, ok, "matrix")
	before := v[0].Variance()
	v[1].derivatives[0] = 99
	v[1].stdDevs[0] = 99
	check(t, v[0].Variance() == before, "correlated rows alias")
}
