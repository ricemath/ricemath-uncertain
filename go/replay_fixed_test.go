package uncertain

import (
	"math"
	"reflect"
	"strings"
	"testing"

	"ricemath.com/uncertain/internal/fixture"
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
	out, ok := method.Call(args)[0].Interface().(Fixed[T])
	if !ok {
		panic("method result is not Fixed")
	}
	return out
}

func fixedComponents[T Float](t *testing.T, c *fixture.Case, convert func(float64) T) []float64 {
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

func fixedCases(t *testing.T, kind, route string) (cases []fixture.Case, header map[string]any, rows []map[string]any) {
	t.Helper()
	cases, err := fixture.ReadCases(repoPath(t, "tools/oracle/cases_"+kind+".json"))
	check(t, err == nil, err)
	header, rows, err = fixture.ReadJSONL("testdata/fixtures/" + kind + "_" + route + ".jsonl")
	check(t, err == nil && len(cases) == len(rows), err)

	return cases, header, rows
}

func TestReplayFixedF64(t *testing.T) {
	t.Run("inputs", func(t *testing.T) { testFixedInputs[float64](t); testFixedInputs[float32](t); TestCorrelatedN(t) })
	x, _ := InputN[float64](3, 0, 3, .4)
	y, _ := InputN[float64](3, 1, 4, .3)
	sum := x.Add(y)
	check(t, sum.StdDev() == math.Hypot(.4, .3) && x.Covariance(sum) == x.Variance() && math.IsNaN(x.Correlation(ExactN[float64](3, 1))), "covariance and correlation")
	for _, kind := range []string{"arith", "math"} {
		for _, route := range []string{"x", "o"} {
			cases, header, rows := fixedCases(t, kind, route)
			count, endpoints, skipped, maximum := 0, 0, 0, 0.0
			for i := range cases {
				c := &cases[i]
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
				expected := append([]any{row["nominal"], row["std_dev"]}, derivativeList(t, row)...)
				skips, ok := row["x_skip"].(map[string]any)
				check(t, row["x_skip"] == nil || ok, "x_skip object")
				for j, a := range actual {
					component := []string{"nominal", "std_dev", "d0", "d1", "d2", "d3"}[j]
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

func fixedNormal(v float64) bool {
	return v == 0 || (math.Abs(v) >= 0x1p-126 && math.Abs(v) <= math.MaxFloat32)
}

func fixedInputsNormal(c *fixture.Case) bool {
	scope := true
	for _, v := range c.Nominals {
		scope = scope && fixedNormal(v)
	}
	for _, row := range c.Covariance {
		for _, v := range row {
			scope = scope && fixedNormal(v)
		}
	}
	return scope
}

func TestReplayFixedF32(t *testing.T) {
	number := func(raw any) float64 { value, err := fixture.Number(raw); check(t, err == nil, err); return value }
	factor := mcSpec(t, "docs/f32.md", "f32 rule factor ")
	for _, kind := range []string{"arith", "math"} {
		cases, _, rows := fixedCases(t, kind, "o")
		replayed, outOfScope, endpoints := 0, 0, 0
		maximum, excess := 0.0, 0.0
		for i := range cases {
			c := &cases[i]
			if len(c.Nominals) > 4 {
				continue
			}
			scope := fixedInputsNormal(c)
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
			expected := append([]any{rows[i]["nominal"], rows[i]["std_dev"]}, derivativeList(t, rows[i])...)
			for j, raw := range expected {
				scope = scope && fixedNormal(number(raw)) && isFinite(rounded[j])
			}
			if !scope {
				outOfScope++
				continue
			}
			replayed++
			for j, a := range actual {
				delta, inputError := fixedScaled(a, number(expected[j])), fixedScaled(rounded[j], number(expected[j]))
				check(t, delta <= inputError+factor*0x1p-23, []any{kind, c.ID, j, delta, inputError})
				maximum = math.Max(maximum, delta)
				excess = math.Max(excess, (delta-inputError)/0x1p-23)
			}
		}
		t.Logf("f32 %s: %d cases replayed, %d out of f32 scope, U4 endpoints %d, maximum scaled error %e, maximum excess %.2f f32::EPSILON", kind, replayed, outOfScope, endpoints, maximum, excess)
	}
}

// derivativeList returns the derivatives array of a fixture row.
func derivativeList(t *testing.T, row map[string]any) []any {
	t.Helper()
	list, ok := row["derivatives"].([]any)
	check(t, ok, "derivatives array")
	return list
}
