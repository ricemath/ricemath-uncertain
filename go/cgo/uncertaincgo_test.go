//go:build cgo && ricemath_capi

package uncertaincgo

import (
	"errors"
	"math"
	"os"
	"path/filepath"
	"reflect"
	"strings"
	"testing"

	uncertain "ricemath.com/uncertain"
	"ricemath.com/uncertain/internal/fixture"
)

func require(t testing.TB, ok bool, detail any) {
	t.Helper()
	if !ok {
		t.Fatal(detail)
	}
}

// repoPath returns the path of rel, a path from the repository root (two levels above this
// folder). It fails when RICEMATH_REPO_TESTS is 1 and the path is missing, else it skips.
func repoPath(t *testing.T, rel string) string {
	t.Helper()
	path := filepath.Join("..", "..", filepath.FromSlash(rel))
	if _, err := os.Stat(path); err != nil {
		if os.Getenv("RICEMATH_REPO_TESTS") == "1" {
			t.Fatalf("%s: missing (%v)", rel, err)
		}
		t.Skipf("%s: not in a clone of the repository", rel)
	}
	return path
}

func closeValues[T any](values ...T) {
	for _, v := range values {
		if x, ok := any(v).(interface{ Close() }); ok {
			x.Close()
			x.Close()
		}
	}
}

func eval[T any](t *testing.T, node fixture.Node, inputs []T, exact func(float64) T) T {
	var out T
	switch {
	case node.Input != nil:
		out = inputs[*node.Input]
		if v, ok := any(out).(Value); ok {
			out = any(v.Clone()).(T)
		}
	case node.Constant != nil:
		out = exact(*node.Constant)
	default:
		args := make([]reflect.Value, len(node.Args))
		for i, n := range node.Args {
			args[i] = reflect.ValueOf(eval(t, n, inputs, exact))
		}
		a := args[0]
		args = args[1:]
		method := strings.NewReplacer("Exp_m1", "ExpM1", "Ln_1p", "Ln1p").Replace(strings.ToUpper(node.Op[:1]) + node.Op[1:])
		fn := a.MethodByName(method)
		if !fn.IsValid() {
			fn = reflect.ValueOf(map[string]func(uncertain.Uncertain) uncertain.Uncertain{"erf": uncertain.Erf, "erfc": uncertain.Erfc, "gamma": uncertain.Gamma}[node.Op])
			args = []reflect.Value{a}
		}
		if len(args) > 0 && args[0].Type() != fn.Type().In(0) {
			args[0] = args[0].MethodByName("Nominal").Call(nil)[0].Convert(fn.Type().In(0))
		}
		out = fn.Call(args)[0].Interface().(T)
	}
	t.Cleanup(func() { closeValues(out) })
	return out
}

func closeEnough(t *testing.T, got, want, tolerance float64) {
	t.Helper()
	require(t, got == want || (math.IsNaN(got) && math.IsNaN(want)) ||
		(!math.IsInf(got, 0) && !math.IsInf(want, 0) && math.Abs(got-want) <= tolerance*math.Abs(want)),
		[]float64{got, want, tolerance})
}

// Given every oracle case, when both packages evaluate it, then header tolerances hold.
func TestOracleAgreement(t *testing.T) {
	for _, kind := range []string{"arith", "math"} {
		cases := must(fixture.ReadCases(repoPath(t, "tools/oracle/cases_"+kind+".json")))
		header, _, err := fixture.ReadJSONL("../testdata/fixtures/" + kind + "_o.jsonl")
		must(header, err)
		equal := 0
		for _, c := range cases {
			t.Run(kind+"/"+c.Function, func(t *testing.T) {
				cv := must(CorrelatedValues(c.Nominals, c.Covariance))
				gv := must(uncertain.CorrelatedValues(c.Nominals, c.Covariance))
				defer closeValues(cv...)
				g := eval(t, c.Expression, gv, uncertain.Exact)
				v := eval(t, c.Expression, cv, Exact)
				tol := fixture.Tolerance(header, c.Function)
				closeEnough(t, v.Nominal(), g.Nominal(), tol)
				closeEnough(t, v.StdDev(), g.StdDev(), tol)
				bits := math.Float64bits(v.Nominal()) == math.Float64bits(g.Nominal()) && math.Float64bits(v.StdDev()) == math.Float64bits(g.StdDev())
				if bits {
					equal++
				}
				require(t, (bits || kind != "arith") && Version() == uncertain.Version, "arithmetic bits or version differ")
			})
		}
		t.Logf("%s: %d/%d cases equal bits", kind, equal, len(cases))
	}
}

// Given shared inputs and seeds, when sampling or inspecting covariance, then both routes agree.
func TestCovarianceAndMonteCarlo(t *testing.T) {
	cv := must(CorrelatedValues(sharedCase.Nominals, sharedCase.Covariance))
	gv := must(uncertain.CorrelatedValues(sharedCase.Nominals, sharedCase.Covariance))
	defer closeValues(cv...)
	require(t, reflect.DeepEqual(CovarianceMatrix(cv), uncertain.CovarianceMatrix(gv)), "covariance matrix bits differ")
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
	defer func() { require(t, recover() == "callback panic", "callback panic lost") }()
	MonteCarlo(nil, func([]float64) float64 { panic("callback panic") }, 3, 0)
}
func sample(x []float64) float64 { return float64(x[0]*x[1]) + math.Sin(x[2]) }

var sharedCase = fixture.Case{Nominals: []float64{2, 3, 4}, Covariance: [][]float64{{1, .2, .1}, {.2, 2, .3}, {.1, .3, 3}}}

func benchmark[T any](b *testing.B, makeValues func([]float64, [][]float64) ([]T, error), run func([]T)) {
	v := must(makeValues(sharedCase.Nominals, sharedCase.Covariance))
	defer closeValues(v...)
	b.ResetTimer()
	for range b.N {
		run(v)
	}
}

func cgoExpression(v []Value) {
	a, s := v[0].Mul(v[1]), v[2].Sin()
	r := a.Add(s)
	r.StdDev()
	closeValues(a, s, r)
}

func goExpression(v []uncertain.Uncertain) { v[0].Mul(v[1]).Add(v[2].Sin()).StdDev() }
func goSample(v []uncertain.Uncertain)     { uncertain.MonteCarlo(v, sample, 1000, 42) }
func cgoSample(v []Value)                  { MonteCarlo(v, sample, 1000, 42) }
func BenchmarkExpressionGo(b *testing.B)   { benchmark(b, uncertain.CorrelatedValues, goExpression) }
func BenchmarkExpressionCgo(b *testing.B)  { benchmark(b, CorrelatedValues, cgoExpression) }
func BenchmarkMonteCarloGo(b *testing.B)   { benchmark(b, uncertain.CorrelatedValues, goSample) }

func BenchmarkMonteCarloCgo(b *testing.B) { benchmark(b, CorrelatedValues, cgoSample) }
