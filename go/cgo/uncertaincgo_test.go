//go:build cgo

package uncertaincgo

import (
	"errors"
	"math"
	"reflect"
	"strconv"
	"testing"

	uncertain "github.com/ricemath/ricemath-uncertain-rust/go"
	"github.com/ricemath/ricemath-uncertain-rust/go/internal/fixture"
)

var operations = map[string]string{
	"neg":    "Neg",
	"exp":    "Exp",
	"exp2":   "Exp2",
	"exp_m1": "ExpM1",
	"ln":     "Ln",
	"ln_1p":  "Ln1p",
	"log10":  "Log10",
	"log2":   "Log2",
	"sqrt":   "Sqrt",
	"cbrt":   "Cbrt",
	"sin":    "Sin",
	"cos":    "Cos",
	"tan":    "Tan",
	"asin":   "Asin",
	"acos":   "Acos",
	"atan":   "Atan",
	"sinh":   "Sinh",
	"cosh":   "Cosh",
	"tanh":   "Tanh",
	"asinh":  "Asinh",
	"acosh":  "Acosh",
	"atanh":  "Atanh",
	"abs":    "Abs",
	"erf":    "Erf",
	"erfc":   "Erfc",
	"gamma":  "Gamma",
	"add":    "Add",
	"sub":    "Sub",
	"mul":    "Mul",
	"div":    "Div",
	"pow":    "Pow",
	"atan2":  "Atan2",
	"hypot":  "Hypot",
	"log":    "Log",
	"powf":   "Powf",
	"powi":   "Powi",
}

// eval uses public methods only; the pure Go special functions are free functions.
func eval(node fixture.Node, inputs []reflect.Value, exact func(float64) reflect.Value) reflect.Value {
	if node.Input != nil {
		v := inputs[*node.Input]
		if x, ok := v.Interface().(Value); ok {
			return reflect.ValueOf(x.Clone())
		}
		return v
	}
	if node.Constant != nil {
		return exact(*node.Constant)
	}
	a := eval(node.Args[0], inputs, exact)
	if v, ok := a.Interface().(Value); ok {
		defer v.Close()
	}
	if _, ok := a.Interface().(uncertain.Uncertain); ok {
		special := map[string]func(uncertain.Uncertain) uncertain.Uncertain{"erf": uncertain.Erf, "erfc": uncertain.Erfc, "gamma": uncertain.Gamma}
		if f := special[node.Op]; f != nil {
			return reflect.ValueOf(f(a.Interface().(uncertain.Uncertain)))
		}
	}
	var args []reflect.Value
	if len(node.Args) == 2 {
		b := eval(node.Args[1], inputs, exact)
		if v, ok := b.Interface().(Value); ok {
			defer v.Close()
		}
		switch node.Op {
		case "log", "powf":
			b = b.MethodByName("Nominal").Call(nil)[0]
		case "powi":
			b = reflect.ValueOf(int32(b.MethodByName("Nominal").Call(nil)[0].Float()))
		}
		args = append(args, b)
	}
	return a.MethodByName(operations[node.Op]).Call(args)[0]
}

func closeEnough(t *testing.T, got, want, tolerance float64) {
	t.Helper()
	if got == want || math.IsNaN(got) && math.IsNaN(want) {
		return
	}
	scale := math.Abs(want)
	if scale == 0 {
		scale = 1
	}
	if math.IsNaN(got) || math.IsInf(got, 0) || math.Abs(got-want)/scale > tolerance {
		t.Fatalf("got %.17g, want %.17g (tolerance %g)", got, want, tolerance)
	}
}

// Given every oracle case, when both packages evaluate it, then header tolerances hold.
func TestOracleAgreement(t *testing.T) {
	for _, kind := range []string{"arith", "math"} {
		cases, err := fixture.ReadCases("../../tools/oracle/cases_" + kind + ".json")
		if err != nil {
			t.Fatal(err)
		}
		header, rows, err := fixture.ReadJSONL("../../tests/fixtures/" + kind + "_o.jsonl")
		if err != nil || len(rows) != len(cases) {
			t.Fatalf("oracle header/count: %v", err)
		}
		equal := 0
		for index, c := range cases {
			t.Run(kind+"/"+strconv.Itoa(c.ID), func(t *testing.T) {
				cv, err := CorrelatedValues(c.Nominals, c.Covariance)
				if err != nil {
					t.Fatal(err)
				}
				gv, err := uncertain.CorrelatedValues(c.Nominals, c.Covariance)
				if err != nil {
					t.Fatal(err)
				}
				ci, gi := make([]reflect.Value, len(cv)), make([]reflect.Value, len(gv))
				for i := range cv {
					ci[i], gi[i] = reflect.ValueOf(cv[i]), reflect.ValueOf(gv[i])
					defer cv[i].Close()
				}
				// eval owns its operands, so input references are cloned on lookup below.
				g := eval(c.Expression, gi, func(x float64) reflect.Value { return reflect.ValueOf(uncertain.Exact(x)) }).Interface().(uncertain.Uncertain)
				v := eval(c.Expression, ci, func(x float64) reflect.Value { return reflect.ValueOf(Exact(x)) }).Interface().(Value)
				defer v.Close()
				tol := fixture.Tolerance(header, c.Function)
				closeEnough(t, v.Nominal(), g.Nominal(), tol)
				closeEnough(t, v.StdDev(), g.StdDev(), tol)
				for component, actual := range map[string]float64{"nominal": v.Nominal(), "std_dev": v.StdDev()} {
					if raw, exists := rows[index][component]; exists {
						expected, err := fixture.Number(raw)
						if err != nil {
							t.Fatal(err)
						}
						closeEnough(t, actual, expected, tol)
					}
				}
				bits := math.Float64bits(v.Nominal()) == math.Float64bits(g.Nominal()) && math.Float64bits(v.StdDev()) == math.Float64bits(g.StdDev())
				if bits {
					equal++
				} else if kind == "arith" {
					t.Fatal("arithmetic bits differ")
				}
			})
		}
		t.Logf("%s: %d/%d cases equal bits", kind, equal, len(cases))
	}
}

// Given shared inputs and seeds, when sampling or inspecting covariance, then both routes agree.
func TestCovarianceAndMonteCarlo(t *testing.T) {
	nominal, cov := []float64{2, 3, 4}, [][]float64{{1, .2, .1}, {.2, 2, .3}, {.1, .3, 3}}
	cv, err := CorrelatedValues(nominal, cov)
	if err != nil {
		t.Fatal(err)
	}
	gv, err := uncertain.CorrelatedValues(nominal, cov)
	if err != nil {
		t.Fatal(err)
	}
	for _, v := range cv {
		defer v.Close()
	}
	cm, gm := CovarianceMatrix(cv), uncertain.CovarianceMatrix(gv)
	for i := range cm {
		for j := range cm[i] {
			closeEnough(t, cm[i][j], gm[i][j], 1e-15)
		}
	}
	closeEnough(t, Covariance(cv[0], cv[1]), uncertain.Covariance(gv[0], gv[1]), 1e-15)
	closeEnough(t, Correlation(cv[0], cv[1]), uncertain.Correlation(gv[0], gv[1]), 1e-15)
	for _, n := range []int{0, 1, 1000} {
		c, g := MonteCarlo(cv, sample, n, 42), uncertain.MonteCarlo(gv, sample, n, 42)
		if c.Samples != g.Samples {
			t.Fatal("samples differ")
		}
		for i, x := range []float64{c.Mean, c.StdDev, c.Low, c.High} {
			closeEnough(t, x, []float64{g.Mean, g.StdDev, g.Low, g.High}[i], 1e-12)
		}
	}
	empty := MonteCarlo(nil, func([]float64) float64 { return 7 }, 2, 0)
	closeEnough(t, empty.Mean, 7, 0)
}

// Given invalid inputs or a callback panic, when called, then errors and panic reach the caller.
func TestErrorsAndLifetime(t *testing.T) {
	if _, err := New(1, -1); !errors.Is(err, uncertain.ErrInvalidStdDev) {
		t.Fatal(err)
	}
	if _, err := CorrelatedValues([]float64{0, 0}, [][]float64{{1, 2}, {2, 1}}); !errors.Is(err, uncertain.ErrNotPositiveSemidefinite) {
		t.Fatal(err)
	}
	v, err := New(2, .5)
	if err != nil {
		t.Fatal(err)
	}
	copyValue := v
	clone := v.Clone()
	defer clone.Close()
	v.Close()
	v.Close()
	copyValue.Close()
	closeEnough(t, clone.Variance(), .25, 0)
	if Version() != uncertain.Version {
		t.Fatal("version mismatch")
	}
	defer func() {
		if recover() != "callback panic" {
			t.Error("callback panic lost")
		}
	}()
	MonteCarlo([]Value{clone}, func([]float64) float64 { panic("callback panic") }, 3, 0)
}

func sample(x []float64) float64 { return float64(x[0]*x[1]) + math.Sin(x[2]) }

func benchmark(b *testing.B, cgoMode, mc bool) {
	b.Helper()
	nominal, cov := []float64{2, 3, 4}, [][]float64{{1, .2, .1}, {.2, 2, .3}, {.1, .3, 3}}
	if cgoMode {
		v, err := CorrelatedValues(nominal, cov)
		if err != nil {
			b.Fatal(err)
		}
		for _, x := range v {
			defer x.Close()
		}
		b.ResetTimer()
		for range b.N {
			if mc {
				MonteCarlo(v, sample, 1000, 42)
			} else {
				a, s := v[0].Mul(v[1]), v[2].Sin()
				r := a.Add(s)
				r.StdDev()
				a.Close()
				s.Close()
				r.Close()
			}
		}
	} else {
		v, err := uncertain.CorrelatedValues(nominal, cov)
		if err != nil {
			b.Fatal(err)
		}
		b.ResetTimer()
		for range b.N {
			if mc {
				uncertain.MonteCarlo(v, sample, 1000, 42)
			} else {
				v[0].Mul(v[1]).Add(v[2].Sin()).StdDev()
			}
		}
	}
}
func BenchmarkExpressionGo(b *testing.B)  { benchmark(b, false, false) }
func BenchmarkExpressionCgo(b *testing.B) { benchmark(b, true, false) }
func BenchmarkMonteCarloGo(b *testing.B)  { benchmark(b, false, true) }
func BenchmarkMonteCarloCgo(b *testing.B) { benchmark(b, true, true) }
