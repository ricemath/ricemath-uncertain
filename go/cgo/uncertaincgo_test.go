//go:build cgo

package uncertaincgo

import (
	"errors"
	"math"
	"reflect"
	"strconv"
	"strings"
	"testing"

	uncertain "github.com/ricemath/ricemath-uncertain-rust/go"
	"github.com/ricemath/ricemath-uncertain-rust/go/internal/fixture"
)

func require(t testing.TB, ok bool, detail any) {
	t.Helper()
	if !ok {
		t.Fatal(detail)
	}
}

func closeValue(v any) {
	if x, ok := v.(interface{ Close() }); ok {
		x.Close()
	}
}

// eval shares traversal between the two public APIs; all C results live until test cleanup.
func eval[T any](t *testing.T, node fixture.Node, inputs []T, exact func(float64) T) T {
	if node.Input != nil {
		return inputs[*node.Input]
	}
	if node.Constant != nil {
		out := exact(*node.Constant)
		t.Cleanup(func() { closeValue(out) })
		return out
	}
	a := eval(t, node.Args[0], inputs, exact)
	var args []reflect.Value
	if len(node.Args) == 2 {
		b := eval(t, node.Args[1], inputs, exact)
		arg := reflect.ValueOf(b)
		switch node.Op {
		case "log", "powf":
			arg = arg.MethodByName("Nominal").Call(nil)[0]
		case "powi":
			arg = reflect.ValueOf(int32(arg.MethodByName("Nominal").Call(nil)[0].Float()))
		}
		args = append(args, arg)
	}
	var out T
	special := map[string]func(uncertain.Uncertain) uncertain.Uncertain{"erf": uncertain.Erf, "erfc": uncertain.Erfc, "gamma": uncertain.Gamma}
	if v, ok := any(a).(uncertain.Uncertain); ok && special[node.Op] != nil {
		out = any(special[node.Op](v)).(T)
	} else {
		method := strings.NewReplacer("Exp_m1", "ExpM1", "Ln_1p", "Ln1p").Replace(strings.ToUpper(node.Op[:1]) + node.Op[1:])
		out = reflect.ValueOf(a).MethodByName(method).Call(args)[0].Interface().(T)
	}
	t.Cleanup(func() { closeValue(out) })
	return out
}

func closeEnough(t *testing.T, got, want, tolerance float64) {
	t.Helper()
	if got != want && !(math.IsNaN(got) && math.IsNaN(want)) &&
		(math.IsNaN(got) || math.IsNaN(want) || math.IsInf(got, 0) || math.IsInf(want, 0) || math.Abs(got-want) > tolerance*math.Abs(want)) {
		t.Fatalf("got %.17g, want %.17g (tolerance %g)", got, want, tolerance)
	}
}

// Given every oracle case, when both packages evaluate it, then header tolerances hold.
func TestOracleAgreement(t *testing.T) {
	for _, kind := range []string{"arith", "math"} {
		cases := must(fixture.ReadCases("../../tools/oracle/cases_" + kind + ".json"))
		header, rows, err := fixture.ReadJSONL("../../tests/fixtures/" + kind + "_o.jsonl")
		must(rows, err)
		require(t, len(rows) == len(cases), "oracle count mismatch")
		equal := 0
		for index, c := range cases {
			t.Run(kind+"/"+strconv.Itoa(c.ID), func(t *testing.T) {
				cv := must(CorrelatedValues(c.Nominals, c.Covariance))
				gv := must(uncertain.CorrelatedValues(c.Nominals, c.Covariance))
				for _, x := range cv {
					defer x.Close()
				}
				g := eval(t, c.Expression, gv, uncertain.Exact)
				v := eval(t, c.Expression, cv, Exact)
				tol := fixture.Tolerance(header, c.Function)
				closeEnough(t, v.Nominal(), g.Nominal(), tol)
				closeEnough(t, v.StdDev(), g.StdDev(), tol)
				for component, actual := range map[string]float64{"nominal": v.Nominal(), "std_dev": v.StdDev()} {
					if raw, exists := rows[index][component]; exists {
						closeEnough(t, actual, must(fixture.Number(raw)), tol)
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
	cv := must(CorrelatedValues(sharedCase.Nominals, sharedCase.Covariance))
	gv := must(uncertain.CorrelatedValues(sharedCase.Nominals, sharedCase.Covariance))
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
		require(t, c.Samples == g.Samples, "samples differ")
		for i, x := range []float64{c.Mean, c.StdDev, c.Low, c.High} {
			closeEnough(t, x, []float64{g.Mean, g.StdDev, g.Low, g.High}[i], 1e-12)
		}
	}
}

// Given invalid inputs or a callback panic, when called, then errors and panic reach the caller.
func TestErrorsAndLifetime(t *testing.T) {
	_, err := New(1, -1)
	require(t, errors.Is(err, uncertain.ErrInvalidStdDev), err)
	_, err = CorrelatedValues([]float64{0, 0}, [][]float64{{1, 2}, {2, 1}})
	require(t, errors.Is(err, uncertain.ErrNotPositiveSemidefinite), err)
	v := must(New(2, .5))
	clone, copyValue := v.Clone(), v
	defer clone.Close()
	v.Close()
	copyValue.Close()
	v.Close()
	closeEnough(t, clone.Variance(), .25, 0)
	require(t, Version() == uncertain.Version, "version mismatch")
	defer func() {
		require(t, recover() == "callback panic", "callback panic lost")
	}()
	MonteCarlo([]Value{clone}, func([]float64) float64 { panic("callback panic") }, 3, 0)
}
func sample(x []float64) float64 { return float64(x[0]*x[1]) + math.Sin(x[2]) }

var sharedCase = fixture.Case{Nominals: []float64{2, 3, 4}, Covariance: [][]float64{{1, .2, .1}, {.2, 2, .3}, {.1, .3, 3}}}

type expression[T any] interface {
	Mul(T) T
	Add(T) T
	Sin() T
	StdDev() float64
}

func benchmark[T expression[T]](b *testing.B, mc bool, makeValues func([]float64, [][]float64) ([]T, error), monte func([]T, func([]float64) float64, int, uint64) uncertain.McResult) {
	b.Helper()
	v := must(makeValues(sharedCase.Nominals, sharedCase.Covariance))
	for _, x := range v {
		defer closeValue(x)
	}
	b.ResetTimer()
	for range b.N {
		if mc {
			monte(v, sample, 1000, 42)
		} else {
			a, s := v[0].Mul(v[1]), v[2].Sin()
			r := a.Add(s)
			r.StdDev()
			closeValue(a)
			closeValue(s)
			closeValue(r)
		}
	}
}

var goValues, goMonte = uncertain.CorrelatedValues, uncertain.MonteCarlo

func BenchmarkExpressionGo(b *testing.B)  { benchmark(b, false, goValues, goMonte) }
func BenchmarkExpressionCgo(b *testing.B) { benchmark(b, false, CorrelatedValues, MonteCarlo) }
func BenchmarkMonteCarloGo(b *testing.B)  { benchmark(b, true, goValues, goMonte) }
func BenchmarkMonteCarloCgo(b *testing.B) { benchmark(b, true, CorrelatedValues, MonteCarlo) }
