package uncertain

import (
	"fmt"
	"math"
	"reflect"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-uncertain-rust/go/internal/fixture"
)

func evalFixed[T Float](node fixture.Node, inputs []Fixed[T], convert func(float64) T) Fixed[T] {
	if node.Input != nil {
		return inputs[*node.Input]
	}
	if node.Constant != nil {
		return ExactN[T](4, convert(*node.Constant))
	}
	a := evalFixed(node.Args[0], inputs, convert)
	name := strings.NewReplacer("Exp_m1", "ExpM1", "Ln_1p", "Ln1p").Replace(strings.ToUpper(node.Op[:1]) + node.Op[1:])
	method := reflect.ValueOf(a).MethodByName(name)
	args := []reflect.Value{}
	if len(node.Args) == 2 {
		b := evalFixed(node.Args[1], inputs, convert)
		arg := reflect.ValueOf(b)
		if target := method.Type().In(0); target != arg.Type() {
			arg = reflect.ValueOf(b.Nominal()).Convert(target)
		}
		args = append(args, arg)
	}
	return method.Call(args)[0].Interface().(Fixed[T])
}

func fixedComponents[T Float](t *testing.T, c fixture.Case, convert func(float64) T) []float64 {
	t.Helper()
	nom, cov := make([]T, 4), make([][]T, 4)
	units := make([]Fixed[T], len(c.Nominals))
	for i := range cov {
		cov[i] = make([]T, 4)
		if i >= len(c.Nominals) {
			continue
		}
		nom[i] = convert(c.Nominals[i])
		for j, v := range c.Covariance[i] {
			cov[i][j] = convert(v)
		}
		units[i], _ = InputN[T](4, i, nom[i], 1)
	}
	inputs, ok := CorrelatedN(nom, cov)
	check(t, ok, c.ID)
	value := evalFixed(c.Expression, inputs, convert)
	out := make([]float64, 2, 2+len(units))
	out[0], out[1] = float64(value.Nominal()), float64(value.StdDev())
	for _, d := range evalFixed(c.Expression, units, convert).Derivatives()[:len(units)] {
		out = append(out, float64(d))
	}
	return out
}

func fixedCases(t *testing.T, kind, route string) ([]fixture.Case, map[string]any, []map[string]any) {
	t.Helper()
	cases, err := fixture.ReadCases("../tools/oracle/cases_" + kind + ".json")
	check(t, err == nil, err)
	header, rows, err := fixture.ReadJSONL("../tests/fixtures/" + kind + "_" + route + ".jsonl")
	check(t, err == nil && len(cases) == len(rows), err)
	for i, c := range cases {
		id, err := fixture.Number(rows[i]["id"])
		check(t, err == nil && id == float64(c.ID), c.ID)
	}
	return cases, header, rows
}

func fixedExpected(t *testing.T, row map[string]any) []float64 {
	t.Helper()
	values := append([]any{row["nominal"], row["std_dev"]}, row["derivatives"].([]any)...)
	out := make([]float64, len(values))
	for i, v := range values {
		var err error
		out[i], err = fixture.Number(v)
		check(t, err == nil, err)
	}
	return out
}

func TestReplayFixedF64(t *testing.T) {
	for _, kind := range []string{"arith", "math"} {
		for _, route := range []string{"x", "o"} {
			cases, header, rows := fixedCases(t, kind, route)
			count, endpoints, skipped, maximum := 0, 0, 0, 0.0
			for i, c := range cases {
				if len(c.Nominals) > 4 {
					continue
				}
				count++
				actual := fixedComponents(t, c, func(v float64) float64 { return v })
				row := rows[i]
				if c.UndefinedDerivative {
					endpoints++
					check(t, math.IsNaN(actual[1]), c.ID)
					if route == "o" {
						checkReplay(t, actual[0], row["nominal"], fixture.Tolerance(header, c.Function), c.ID, "nominal", &maximum)
					}
					continue
				}
				expected := fixedExpected(t, row)
				check(t, len(actual) == len(expected), c.ID)
				skips, _ := row["x_skip"].(map[string]any)
				for j, a := range actual {
					component := "nominal"
					if j == 1 {
						component = "std_dev"
					} else if j > 1 {
						component = fmt.Sprintf("d%d", j-2)
					}
					if _, skip := skips[component]; skip {
						skipped++
						continue
					}
					checkReplay(t, a, expected[j], fixture.Tolerance(header, c.Function), c.ID, component, &maximum)
				}
			}
			t.Logf("f64 %s route %s: %d cases, maximum scaled error %e, U4 endpoints %d, route X skips %d", kind, route, count, maximum, endpoints, skipped)
		}
	}
}

func fixedScaled(a, e float64) float64 {
	scale := math.Abs(e)
	if scale == 0 {
		scale = 1
	}
	return math.Abs(a-e) / scale
}

func TestReplayFixedF32(t *testing.T) {
	factor := mcSpec(t, "../docs/f32.md", "f32 rule factor ")
	normal := func(v float64) bool { return v == 0 || (math.Abs(v) >= 0x1p-126 && math.Abs(v) <= math.MaxFloat32) }
	for _, kind := range []string{"arith", "math"} {
		cases, _, rows := fixedCases(t, kind, "o")
		replayed, outOfScope, endpoints := 0, 0, 0
		maximum, excess, maximumID, excessID := 0.0, 0.0, 0, 0
		for i, c := range cases {
			if len(c.Nominals) > 4 {
				continue
			}
			scope := true
			for _, v := range c.Nominals {
				scope = scope && normal(v)
			}
			for _, row := range c.Covariance {
				for _, v := range row {
					scope = scope && normal(v)
				}
			}
			if !scope {
				outOfScope++
				continue
			}
			actual := fixedComponents(t, c, func(v float64) float32 { return float32(v) })
			if c.UndefinedDerivative {
				endpoints++
				check(t, math.IsNaN(actual[1]), c.ID)
				continue
			}
			rounded := fixedComponents(t, c, func(v float64) float64 { return float64(float32(v)) })
			expected := fixedExpected(t, rows[i])
			for j, e := range expected {
				scope = scope && normal(e) && isFinite(rounded[j])
			}
			if !scope {
				outOfScope++
				continue
			}
			replayed++
			for j, a := range actual {
				delta, inputError := fixedScaled(a, expected[j]), fixedScaled(rounded[j], expected[j])
				check(t, delta <= inputError+factor*0x1p-23, fmt.Sprintf("%s case %d component %d: error %g rounded %g", kind, c.ID, j, delta, inputError))
				if delta > maximum {
					maximum, maximumID = delta, c.ID
				}
				if v := (delta - inputError) / 0x1p-23; v > excess {
					excess, excessID = v, c.ID
				}
			}
		}
		t.Logf("f32 %s: %d cases replayed, %d out of f32 scope, U4 endpoints %d, maximum scaled error %e (case %d), maximum excess %.2f f32::EPSILON (case %d)", kind, replayed, outOfScope, endpoints, maximum, maximumID, excess, excessID)
	}
}

func TestReplayFixedInputsAndMatrices(t *testing.T) {
	testFixedInputs[float64](t)
	testFixedInputs[float32](t)
	TestCorrelatedN(t)
	x, _ := InputN[float64](3, 0, 3, .4)
	y, _ := InputN[float64](3, 1, 4, .3)
	sum, product := x.Add(y), x.MulFloat(2).Mul(y)
	check(t, sum.StdDev() == math.Hypot(.4, .3) && x.Covariance(sum) == x.Variance(), "sum covariance")
	check(t, math.Abs(x.Covariance(y)-(sum.Variance()-x.Variance()-y.Variance())/2) < 1e-15, "variance identity")
	check(t, math.IsNaN(x.Correlation(ExactN[float64](3, 1))) && math.Abs(product.Correlation(product)-1) < 1e-15, "correlation")
	v, ok := CorrelatedN([]float64{1, 2}, [][]float64{{4, 2}, {2, 1}})
	check(t, ok && v[0].StdDev() == 2 && v[1].StdDev() == 1 && v[0].Correlation(v[1]) == 1, "singular")
	_, ok = CorrelatedN([]float32{0, 0}, [][]float32{{1, 2}, {2, 4}})
	check(t, ok, "f32 singular")
}
