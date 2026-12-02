package uncertain

import (
	"errors"
	"math"
	"testing"
)

// Seed values: zeros, signed zero, subnormals, large values, negative std dev, NaN, infinities.
var fuzzSeeds = [][2]float64{
	{0, 0},
	{math.Copysign(0, -1), 0},
	{1, 0},
	{1, 1},
	{-1, 0.5},
	{2.5, 0.25},
	{5e-324, 5e-324},
	{-5e-324, 1e-310},
	{1e308, 1e307},
	{-1e308, 1e-300},
	{1, -1},
	{0, -0.5},
	{math.NaN(), 1},
	{1, math.NaN()},
	{math.Inf(1), 1},
	{math.Inf(-1), 0},
	{1, math.Inf(1)},
	{0, math.Inf(1)},
	{math.MaxFloat64, math.MaxFloat64},
}

// sameBits reports bit equality, treating any two NaN values as equal.
func sameBits(a, b float64) bool {
	if math.IsNaN(a) && math.IsNaN(b) {
		return true
	}
	return math.Float64bits(a) == math.Float64bits(b)
}

// sameOrZero is sameBits, except that any two zeros match: combine drops zero entries.
func sameOrZero(a, b float64) bool { return (a == 0 && b == 0) || sameBits(a, b) }

// validStd is the domain of New: a deviation that is not NaN and not negative.
func validStd(s float64) bool { return !math.IsNaN(s) && s >= 0 }

func mustNew(t *testing.T, n, s float64) Uncertain {
	t.Helper()
	u, err := New(n, s)
	if err != nil {
		t.Fatalf("New(%v, %v): %v", n, s, err)
	}
	return u
}

// FuzzNew domain: all float64 pairs. The Go rule equals the Rust rule of Uncertain::new:
// ErrInvalidStdDev exactly when stdDev is NaN or negative.
func FuzzNew(f *testing.F) {
	for _, s := range fuzzSeeds {
		f.Add(s[0], s[1])
	}
	f.Fuzz(func(t *testing.T, nominal, stdDev float64) {
		u, err := New(nominal, stdDev)
		if !validStd(stdDev) {
			if !errors.Is(err, ErrInvalidStdDev) {
				t.Fatalf("New(%v, %v) error = %v, want ErrInvalidStdDev", nominal, stdDev, err)
			}
			return
		}
		if err != nil {
			t.Fatalf("New(%v, %v) unexpected error %v", nominal, stdDev, err)
		}
		if math.Float64bits(u.Nominal()) != math.Float64bits(nominal) {
			t.Fatalf("Nominal() = %v, want %v", u.Nominal(), nominal)
		}
		// Go StdDev is a scaled norm of the one term 1*stdDev; it is bit-exact except
		// that infinity is a valid deviation and the sign of a zero is cleared.
		if got := u.StdDev(); math.Float64bits(got) != math.Float64bits(math.Abs(stdDev)) {
			t.Fatalf("StdDev() = %v, want %v", got, stdDev)
		}
	})
}

// FuzzArith domain: both deviations valid (not NaN, not negative); other inputs are skipped.
func FuzzArith(f *testing.F) {
	for _, s := range fuzzSeeds {
		f.Add(s[0], s[1], s[1], s[0])
	}
	f.Add(1.0, 1.0, 2.0, 3.0)
	f.Fuzz(func(t *testing.T, n1, s1, n2, s2 float64) {
		if !validStd(s1) || !validStd(s2) {
			t.Skip("deviation outside the domain of New")
		}
		x, y := mustNew(t, n1, s1), mustNew(t, n2, s2)
		if d := x.Sub(x).StdDev(); d != 0 {
			t.Fatalf("x.Sub(x).StdDev() = %v, want 0", d)
		}
		ops := []struct {
			name string
			got  float64
			want float64
		}{
			{"Add", x.Add(y).Nominal(), n1 + n2},
			{"Sub", x.Sub(y).Nominal(), n1 - n2},
			{"Mul", x.Mul(y).Nominal(), n1 * n2},
			{"Div", x.Div(y).Nominal(), n1 / n2},
		}
		for _, op := range ops {
			if math.Float64bits(op.got) != math.Float64bits(op.want) && !(math.IsNaN(op.got) && math.IsNaN(op.want)) {
				t.Fatalf("%s nominal = %v, want %v", op.name, op.got, op.want)
			}
		}
		if c, v := Covariance(x, x), x.Variance(); math.Float64bits(c) != math.Float64bits(v) && !(math.IsNaN(c) && math.IsNaN(v)) {
			t.Fatalf("Covariance(x, x) = %v, Variance = %v", c, v)
		}
		if c := Covariance(x, y); c != 0 {
			t.Fatalf("Covariance of independent inputs = %v, want 0", c)
		}
		if r := Correlation(x, x); !math.IsNaN(r) && r != 1 {
			t.Fatalf("Correlation(x, x) = %v, want 1 or NaN", r)
		}
		if a, b := x.Neg().StdDev(), x.StdDev(); !sameBits(a, b) {
			t.Fatalf("Neg StdDev = %v, want %v", a, b)
		}
	})
}

// FuzzUnary domain: valid deviation. Per method, a result with a non-finite nominal value
// or derivative is outside the domain of the StdDev check and is not checked.
func FuzzUnary(f *testing.F) {
	for _, s := range fuzzSeeds {
		f.Add(s[0], s[1])
	}
	f.Add(0.5, 0.125)
	methods := map[string]func(Uncertain) Uncertain{
		"Exp": Uncertain.Exp, "Exp2": Uncertain.Exp2, "ExpM1": Uncertain.ExpM1, "Ln": Uncertain.Ln,
		"Ln1p": Uncertain.Ln1p, "Log10": Uncertain.Log10, "Log2": Uncertain.Log2, "Sqrt": Uncertain.Sqrt,
		"Cbrt": Uncertain.Cbrt, "Sin": Uncertain.Sin, "Cos": Uncertain.Cos, "Tan": Uncertain.Tan,
		"Asin": Uncertain.Asin, "Acos": Uncertain.Acos, "Atan": Uncertain.Atan, "Sinh": Uncertain.Sinh,
		"Cosh": Uncertain.Cosh, "Tanh": Uncertain.Tanh, "Asinh": Uncertain.Asinh, "Acosh": Uncertain.Acosh,
		"Atanh": Uncertain.Atanh, "Abs": Uncertain.Abs, "Erf": Erf, "Erfc": Erfc, "Gamma": Gamma,
		"Log":  func(u Uncertain) Uncertain { return u.Log(3) },
		"Powi": func(u Uncertain) Uncertain { return u.Powi(3) },
		"Powf": func(u Uncertain) Uncertain { return u.Powf(1.5) },
	}
	f.Fuzz(func(t *testing.T, n, s float64) {
		if !validStd(s) {
			t.Skip("deviation outside the domain of New")
		}
		x := mustNew(t, n, s)
		for name, m := range methods {
			out := m(x)
			ds := out.Derivatives()
			if len(ds) != 1 {
				t.Fatalf("%s: %d derivatives, want 1", name, len(ds))
			}
			d := ds[0].Value
			if math.IsNaN(out.Nominal()) || math.IsInf(out.Nominal(), 0) || math.IsNaN(d) || math.IsInf(d, 0) {
				continue
			}
			// Same combination as StdDev: one term d*s folded into a norm that starts at 0.
			want := hypot(0, d*s)
			if math.IsNaN(d * s) {
				want = math.NaN()
			}
			if got := out.StdDev(); !sameBits(got, want) {
				t.Fatalf("%s(%v, s=%v): StdDev = %v, want %v", name, n, s, got, want)
			}
		}
	})
}

// FuzzFixed domain: both deviations valid. Fixed of dimension 2 over float64 must match Uncertain.
func FuzzFixed(f *testing.F) {
	for _, s := range fuzzSeeds {
		f.Add(s[0], s[1], s[1], s[0])
	}
	f.Add(1.0, 1.0, 2.0, 3.0)
	f.Fuzz(func(t *testing.T, n1, s1, n2, s2 float64) {
		if !validStd(s1) || !validStd(s2) {
			t.Skip("deviation outside the domain of New")
		}
		x, y := mustNew(t, n1, s1), mustNew(t, n2, s2)
		fx, ok1 := InputN[float64](2, 0, n1, s1)
		fy, ok2 := InputN[float64](2, 1, n2, s2)
		if !ok1 || !ok2 {
			t.Fatalf("InputN rejected valid input")
		}
		ids := [2]VarID{x.Derivatives()[0].ID, y.Derivatives()[0].ID}
		check := func(name string, u Uncertain, fu Fixed[float64]) {
			if !sameBits(u.Nominal(), fu.Nominal()) {
				t.Fatalf("%s nominal: Uncertain %v, Fixed %v", name, u.Nominal(), fu.Nominal())
			}
			fd := fu.Derivatives()
			for i, id := range ids {
				var want float64 // an input absent from Uncertain has derivative zero
				for _, d := range u.Derivatives() {
					if d.ID == id {
						want = d.Value
					}
				}
				if !sameOrZero(want, fd[i]) {
					t.Fatalf("%s derivative %d: Uncertain %v, Fixed %v", name, i, want, fd[i])
				}
			}
		}
		check("Add", x.Add(y), fx.Add(fy))
		check("Mul", x.Mul(y), fx.Mul(fy))
	})
}
