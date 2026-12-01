package uncertain

import (
	"math"
	"testing"

	"github.com/ricemath/ricemath-uncertain-rust/go/internal/fixture"
)

// closeHeader compares at the tolerance of a committed math fixture header.
func closeHeader(t *testing.T, route string, actual, expected float64) {
	t.Helper()
	header, _, err := fixture.ReadJSONL("../tests/fixtures/math_" + route + ".jsonl")
	check(t, err == nil, err)
	tolerance := fixture.Tolerance(header, "")
	check(t, isFinite(actual) && math.Abs(actual-expected) <= tolerance*math.Max(math.Abs(expected), 1), []float64{actual, expected})
}

func central(f func(float64) float64, x float64) float64 {
	h := 1.0 / 256.0
	slope := func(step float64) float64 { return (f(x+step) - f(x-step)) / (2 * step) }
	return (float64(4*slope(h/2)) - slope(h)) / 3
}

func second(_, d float64) float64    { return d }
func middle(_, d, _ float64) float64 { return d }
func last(_, _, d float64) float64   { return d }

func TestDerivativeDomainEndpoints(t *testing.T) {
	for _, zero := range []float64{0, math.Copysign(0, -1)} {
		for i, d := range []float64{
			second(dLog10(zero)), second(dLog2(zero)), second(dLog(zero, 2)), second(dLog(2, zero)),
			second(dAbs(zero)), last(dPow(zero, -1)), middle(dAtan2(zero, zero)),
			middle(dAtan2(zero, -2)), last(dAtan2(zero, -2)),
		} {
			check(t, math.IsNaN(d), i)
		}
		check(t, middle(dAtan2(zero, 2)) == 0.5, "atan2")
	}
	for _, c := range [][2]float64{{-2, 2}, {2, 1}, {2, -2}} {
		check(t, math.IsNaN(second(dLog(c[0], c[1]))), c)
	}
	check(t, second(dPowf(0.0, 1)) == 1 && math.IsNaN(second(dPowf(0.0, 0.5))), "powf")
	x, err := New(1, 0.1)
	check(t, err == nil && math.IsNaN(x.Asin().StdDev()), x.Asin().StdDev())
}

func TestSmoothPartialsFromCentralDifferences(t *testing.T) {
	for _, c := range [][2]float64{{3, 4}, {-3, -4}, {0, 4}} {
		y, x := c[0], c[1]
		_, dy, dx := dAtan2(y, x)
		closeHeader(t, "x", dy, central(func(v float64) float64 { return math.Atan2(v, x) }, y))
		closeHeader(t, "x", dx, central(func(v float64) float64 { return math.Atan2(y, v) }, x))
	}
	for _, x := range []float64{2, 4, 8} {
		closeHeader(t, "x", second(dLog10(x)), central(math.Log10, x))
		closeHeader(t, "x", second(dLog2(x)), central(math.Log2, x))
		closeHeader(t, "x", second(dLog(x, 3)), central(func(v float64) float64 { return math.Log(v) / math.Log(3) }, x))
		closeHeader(t, "x", second(dPowf(x, 2)), central(func(v float64) float64 { return v * v }, x))
		closeHeader(t, "x", second(dAbs(-x)), central(math.Abs, -x))
	}
	// Saturation must retain a finite derivative even when exp(2*abs(x)) overflows.
	_, wide := dTanh(400.0)
	_, narrow := dTanh(float32(-400))
	check(t, math.Float64bits(wide) == 0 && math.Float32bits(narrow) == 0, "tanh")
}

func TestDigammaPolesRecurrenceAndReflection(t *testing.T) {
	for _, x := range []float64{math.NaN(), math.Inf(-1), -33, -32, -1, math.Copysign(0, -1), 0} {
		check(t, math.IsNaN(digamma(x)), x)
	}
	check(t, math.IsInf(digamma(math.Inf(1)), 1), "infinity")
	check(t, math.Abs(digamma(1.0)-(-0.5772156649015329)) <= 4e-16, digamma(1.0))
	for _, x := range []float64{-31.75, -0.25, 0.25, 15.5, 16, 16.5, 32.25} {
		closeHeader(t, "o", digamma(x+1)-digamma(x), 1/x)
	}
	// At negative half integers the cotangent term is exactly zero.
	for _, x := range []float64{-32.5, -33.5, -100.5} {
		closeHeader(t, "o", digamma(x), digamma(1-x))
	}
	// At quarter integers cot(pi*x) is exactly +/-1.
	for _, c := range [][2]float64{{-32.25, -1}, {-32.75, 1}, {-100.25, -1}, {-1048576.25, -1}} {
		closeHeader(t, "o", digamma(c[0])-digamma(1-c[0]), float64(-math.Pi*c[1]))
	}
}

func TestFmaxNaN(t *testing.T) {
	nan := math.NaN()
	check(t, fmax(nan, 2) == 2 && fmax(2, nan) == 2 && fmax(1.0, 2) == 2 && math.IsNaN(fmax(nan, nan)), "fmax")
	check(t, fmax(float32(nan), 2) == 2, "fmaxf")
}

// TestNumericalRouteFunctions compares all 31 functions with plain central differences.
func TestNumericalRouteFunctions(t *testing.T) {
	step, tol := specNumber(t, "use a step of "), specNumber(t, "and relative tolerance ")
	near := func(name string, actual, expected float64) {
		check(t, math.Abs(actual-expected) <= tol*math.Max(math.Abs(expected), 1), []any{name, actual, expected})
	}
	one := func(name string, x float64, f func(float64) float64, g func(Uncertain) Uncertain) {
		value := g(mustNew(t, x, 0.1))
		d := (f(x+step) - f(x-step)) / (2 * step)
		near(name, value.Nominal(), f(x))
		near(name, value.Derivatives()[0].Value, d)
		near(name, value.Variance(), math.Pow(d*0.1, 2))
	}
	two := func(name string, f func(float64, float64) float64, g func(Uncertain, Uncertain) Uncertain) {
		a, b := 3.2, 1.3
		value := g(mustNew(t, a, 0.2), mustNew(t, b, 0.4))
		da := (f(a+step, b) - f(a-step, b)) / (2 * step)
		db := (f(a, b+step) - f(a, b-step)) / (2 * step)
		near(name, value.Nominal(), f(a, b))
		near(name, value.Derivatives()[0].Value, da)
		near(name, value.Derivatives()[1].Value, db)
		near(name, value.Variance(), math.Pow(da*0.2, 2)+math.Pow(db*0.4, 2))
	}
	one("exp", 0.5, math.Exp, Uncertain.Exp)
	one("exp2", 0.5, math.Exp2, Uncertain.Exp2)
	one("expm1", 0.5, math.Expm1, Uncertain.ExpM1)
	one("ln", 0.5, math.Log, Uncertain.Ln)
	one("ln1p", 0.5, math.Log1p, Uncertain.Ln1p)
	one("log10", 0.5, math.Log10, Uncertain.Log10)
	one("log2", 0.5, math.Log2, Uncertain.Log2)
	one("sqrt", 0.5, math.Sqrt, Uncertain.Sqrt)
	one("cbrt", 0.5, math.Cbrt, Uncertain.Cbrt)
	one("sin", 0.5, math.Sin, Uncertain.Sin)
	one("cos", 0.5, math.Cos, Uncertain.Cos)
	one("tan", 0.5, math.Tan, Uncertain.Tan)
	one("asin", 0.5, math.Asin, Uncertain.Asin)
	one("acos", 0.5, math.Acos, Uncertain.Acos)
	one("atan", 0.5, math.Atan, Uncertain.Atan)
	one("sinh", 0.5, math.Sinh, Uncertain.Sinh)
	one("cosh", 0.5, math.Cosh, Uncertain.Cosh)
	one("tanh", 0.5, math.Tanh, Uncertain.Tanh)
	one("asinh", 0.5, math.Asinh, Uncertain.Asinh)
	one("acosh", 1.5, math.Acosh, Uncertain.Acosh)
	one("atanh", 0.5, math.Atanh, Uncertain.Atanh)
	one("abs", -0.5, math.Abs, Uncertain.Abs)
	one("erf", 0.5, math.Erf, Erf)
	one("erfc", 0.5, math.Erfc, Erfc)
	one("gamma", 0.5, math.Gamma, Gamma)
	one("log", 0.5, func(x float64) float64 { return math.Log(x) / math.Log(3) }, func(u Uncertain) Uncertain { return u.Log(3) })
	one("powi", 0.5, func(x float64) float64 { return math.Pow(x, 3) }, func(u Uncertain) Uncertain { return u.Powi(3) })
	one("powf", 0.5, func(x float64) float64 { return math.Pow(x, 2.5) }, func(u Uncertain) Uncertain { return u.Powf(2.5) })
	two("pow", math.Pow, Uncertain.Pow)
	two("atan2", math.Atan2, Uncertain.Atan2)
	two("hypot", math.Hypot, Uncertain.Hypot)
}
