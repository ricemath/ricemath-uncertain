package uncertain

import (
	"fmt"
	"math"
	"os"
	"strconv"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-uncertain-rust/go/internal/fixture"
)

// The replay follows tests/replay_math.rs: the same cases, rows, tolerances,
// undefined endpoints, explicit route X skips and check rule.

const mathCaseCount = 2494

// mathComponents orders the largest errors and the skip counts.
var mathComponents = [4]string{"nominal", "std_dev", "d0", "d1"}

type mathReplay struct {
	route     string
	header    map[string]any
	failures  []string
	maxima    [4]float64
	skipped   [4]int
	endpoints int
	// undefined counts the rows with outcome undefined_derivative (route O).
	undefined int
}

func loadMath(t *testing.T, route string) ([]fixture.Case, map[string]any, []map[string]any) {
	t.Helper()
	cases, err := fixture.ReadCases("../tools/oracle/cases_math.json")
	if err != nil {
		t.Fatal(err)
	}
	header, rows, err := fixture.ReadJSONL("../tests/fixtures/math_" + route + ".jsonl")
	if err != nil {
		t.Fatal(err)
	}
	if len(cases) != mathCaseCount || len(rows) != len(cases) {
		t.Fatalf("route %s case counts: %d inputs, %d results", route, len(cases), len(rows))
	}
	return cases, header, rows
}

func (r *mathReplay) fail(c fixture.Case, component, format string, args ...any) {
	r.failures = append(r.failures, fmt.Sprintf("route %s case %d function %s component %s: ",
		r.route, c.ID, c.Function, component)+fmt.Sprintf(format, args...))
}

// check applies the rule of tests/replay_math.rs to one component.
func (r *mathReplay) check(c fixture.Case, index int, actual float64, raw any) {
	name := mathComponents[index]
	expected, err := fixture.Number(raw)
	if err != nil {
		r.fail(c, name, "%v", err)
		return
	}
	if math.IsNaN(expected) || math.IsInf(expected, 0) {
		if actual != expected && !(math.IsNaN(actual) && math.IsNaN(expected)) {
			r.fail(c, name, "%v != %v", actual, expected)
		}
		return
	}
	scale := math.Abs(expected)
	if scale == 0 {
		scale = 1
	}
	delta := math.Abs(actual-expected) / scale
	tolerance := fixture.Tolerance(r.header, c.Function)
	if math.IsNaN(delta) || math.IsInf(actual, 0) || delta > tolerance {
		r.fail(c, name, "%v != %v, error %g, tolerance %g", actual, expected, delta, tolerance)
		return
	}
	r.maxima[index] = math.Max(r.maxima[index], delta)
}

// skips returns the explicit annotations of a route X row; route O has none.
func (r *mathReplay) skips(c fixture.Case, row map[string]any) map[string]any {
	if r.route != "x" {
		return nil
	}
	skips, ok := row["x_skip"].(map[string]any)
	if !ok {
		r.fail(c, "x_skip", "route X skip object is missing")
	}
	for key := range skips {
		if key != "std_dev" && key != "d0" && key != "d1" {
			r.fail(c, "x_skip", "skip key %q is not allowed", key)
		}
	}
	return skips
}

func (r *mathReplay) replayCase(t *testing.T, c fixture.Case, row map[string]any) {
	t.Helper()
	if id, err := fixture.Number(row["id"]); err != nil || id != float64(c.ID) {
		r.fail(c, "id", "mismatched row id %v", row["id"])
		return
	}
	inputs, err := CorrelatedValues(c.Nominals, c.Covariance)
	if err != nil {
		r.fail(c, "inputs", "%v", err)
		return
	}
	value := evaluate(c.Expression, inputs)
	if row["o_outcome"] == "undefined_derivative" {
		r.undefined++
	}
	if c.UndefinedDerivative {
		r.endpoints++
		// U4 intentionally differs from raw X exceptions and abs(0)'s slope.
		if !math.IsNaN(value.StdDev()) {
			r.fail(c, "std_dev", "U4 deviation %v is not NaN", value.StdDev())
		}
		if r.route == "o" {
			r.check(c, 0, value.Nominal(), row["nominal"])
		}
		return
	}
	r.check(c, 0, value.Nominal(), row["nominal"])
	skips := r.skips(c, row)
	if _, skip := skips["std_dev"]; skip {
		r.skipped[1]++
	} else {
		r.check(c, 1, value.StdDev(), row["std_dev"])
	}
	r.derivatives(t, c, row, skips)
}

// derivatives evaluates the case on independent unit inputs.
func (r *mathReplay) derivatives(t *testing.T, c fixture.Case, row, skips map[string]any) {
	t.Helper()
	independent := make([]Uncertain, len(c.Nominals))
	for j, nominal := range c.Nominals {
		independent[j] = mustNew(t, nominal, 1)
	}
	partials := evaluate(c.Expression, independent).Derivatives()
	expected, ok := row["derivatives"].([]any)
	if !ok || len(expected) != len(independent) || len(independent) > 2 {
		r.fail(c, "derivatives", "derivative count")
		return
	}
	for j, input := range independent {
		if _, skip := skips[mathComponents[2+j]]; skip {
			r.skipped[2+j]++
			continue
		}
		actual := 0.0
		for _, d := range partials {
			if d.ID == input.derivatives[0].ID {
				actual = d.Value
				break
			}
		}
		r.check(c, 2+j, actual, expected[j])
	}
}

func runMath(t *testing.T, route string, cases []fixture.Case, header map[string]any, rows []map[string]any) *mathReplay {
	t.Helper()
	r := &mathReplay{route: route, header: header}
	for i, c := range cases {
		r.replayCase(t, c, rows[i])
	}
	return r
}

func replayMath(t *testing.T, route string) *mathReplay {
	t.Helper()
	cases, header, rows := loadMath(t, route)
	for _, c := range cases {
		if tolerance := fixture.Tolerance(header, c.Function); !(tolerance > 0 && tolerance < 1) {
			t.Fatalf("route %s case %d: invalid header tolerance %g", route, c.ID, tolerance)
		}
	}
	r := runMath(t, route, cases, header, rows)
	if len(r.failures) != 0 {
		t.Errorf("%d failures:\n%s", len(r.failures), strings.Join(r.failures, "\n"))
	}
	t.Logf("route %s: %d cases, max errors [nominal, std_dev, d0, d1] %v, U4 endpoints %d, explicitly skipped [nominal, std_dev, d0, d1] %v",
		route, len(cases), r.maxima, r.endpoints, r.skipped)
	_ = os.WriteFile("/tmp/claude-1000/uncertain-go5-"+route+".txt", []byte(fmt.Sprintf("%d cases, max %v, endpoints %d, undefined %d, skipped %v, failures %d\n", len(cases), r.maxima, r.endpoints, r.undefined, r.skipped, len(r.failures))), 0o600)
	return r
}

func TestReplayMathRouteO(t *testing.T) {
	// Every one of these rows is an endpoint, so replayCase requires a NaN deviation.
	if r := replayMath(t, "o"); r.undefined != 10 {
		t.Errorf("route o: %d undefined_derivative rows, want 10", r.undefined)
	}
}

func TestReplayMathRouteX(t *testing.T) {
	r := replayMath(t, "x")
	overrides, ok := r.header["tolerance_rel_by_function"].(map[string]any)
	if !ok || len(overrides) != 2 {
		t.Fatalf("route x: per-function tolerances %v", r.header["tolerance_rel_by_function"])
	}
	cases, header, _ := loadMath(t, "x")
	used := map[string]bool{}
	for _, c := range cases {
		want := header["tolerance_rel"]
		if c.Function == "tanh" || c.Function == "gamma" {
			want = overrides[c.Function]
			used[c.Function] = true
		}
		if got := fixture.Tolerance(header, c.Function); got != want {
			t.Fatalf("case %d function %s: tolerance %g, want %v", c.ID, c.Function, got, want)
		}
	}
	if !used["tanh"] || !used["gamma"] {
		t.Errorf("route x: functions with their own tolerance seen: %v", used)
	}
}

func TestMathFixtureCounts(t *testing.T) {
	for _, route := range []string{"o", "x"} {
		cases, _, rows := loadMath(t, route)
		for i, c := range cases {
			id, err := fixture.Number(rows[i]["id"])
			if err != nil || id != float64(c.ID) || c.ID != i {
				t.Fatalf("route %s position %d: case id %d, row id %v", route, i, c.ID, rows[i]["id"])
			}
			_, unary := unaryOps[c.Function]
			_, binary := binaryOps[c.Function]
			if !unary && !binary {
				t.Fatalf("case %d: evaluate does not know function %q", c.ID, c.Function)
			}
		}
		t.Logf("route %s: %d cases, %d rows", route, len(cases), len(rows))
	}
}

// A change of 1e-10 relative in one expected value, in memory only, must be reported.
func TestMathCheckNamesChangedCase(t *testing.T) {
	cases, header, rows := loadMath(t, "o")
	for i, c := range cases {
		expected, err := fixture.Number(rows[i]["nominal"])
		if c.UndefinedDerivative || err != nil || expected == 0 || math.IsNaN(expected) || math.IsInf(expected, 0) {
			continue
		}
		one := []fixture.Case{c}
		if r := runMath(t, "o", one, header, rows[i:i+1]); len(r.failures) != 0 {
			t.Fatalf("unchanged case fails: %v", r.failures)
		}
		changed := map[string]any{}
		for key, value := range rows[i] {
			changed[key] = value
		}
		changed["nominal"] = strconv.FormatFloat(expected*(1+1e-10), 'g', -1, 64)
		r := runMath(t, "o", one, header, []map[string]any{changed})
		want := fmt.Sprintf("case %d function %s component nominal", c.ID, c.Function)
		if len(r.failures) != 1 || !strings.Contains(r.failures[0], want) {
			t.Fatalf("changed value: failures %v, want %q", r.failures, want)
		}
		return
	}
	t.Fatal("no case with a finite nonzero nominal")
}
