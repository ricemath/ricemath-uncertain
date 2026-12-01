package uncertain

import (
	"math"
	"testing"

	"github.com/ricemath/ricemath-uncertain-rust/go/internal/fixture"
)

func TestReplayArithRouteO(t *testing.T) { replayArith(t, "o") }
func TestReplayArithRouteX(t *testing.T) { replayArith(t, "x") }

func replayArith(t *testing.T, route string) {
	t.Helper()
	cases, err := fixture.ReadCases("../tools/oracle/cases_arith.json")
	if err != nil {
		t.Fatal(err)
	}
	header, rows, err := fixture.ReadJSONL("../tests/fixtures/arith_" + route + ".jsonl")
	if err != nil {
		t.Fatal(err)
	}
	if len(cases) != 2048 || len(rows) != len(cases) {
		t.Fatalf("case counts: %d inputs, %d results", len(cases), len(rows))
	}
	tolerance := fixture.Tolerance(header, "")
	if tolerance <= 0 || tolerance >= 1 || math.IsNaN(tolerance) {
		t.Fatal("invalid header tolerance")
	}
	var maximum [3]float64
	for i, c := range cases {
		row := rows[i]
		id, err := fixture.Number(row["id"])
		if err != nil || id != float64(c.ID) {
			t.Fatalf("case %d: mismatched row id %v", c.ID, row["id"])
		}
		inputs, err := CorrelatedValues(c.Nominals, c.Covariance)
		if err != nil {
			t.Fatalf("case %d: %v", c.ID, err)
		}
		value := evaluate(c.Expression, inputs)
		checkReplay(t, value.Nominal(), row["nominal"], tolerance, c.ID, "nominal", &maximum[0])
		checkReplay(t, value.StdDev(), row["std_dev"], tolerance, c.ID, "std_dev", &maximum[1])
		independent := make([]Uncertain, len(c.Nominals))
		for j, nominal := range c.Nominals {
			independent[j] = mustNew(t, nominal, 1)
		}
		partials := evaluate(c.Expression, independent).Derivatives()
		expected, ok := row["derivatives"].([]any)
		if !ok || len(expected) != len(independent) {
			t.Fatalf("case %d: derivative count", c.ID)
		}
		for j, input := range independent {
			actual := 0.0
			for _, d := range partials {
				if d.ID == input.derivatives[0].ID {
					actual = d.Value
					break
				}
			}
			checkReplay(t, actual, expected[j], tolerance, c.ID, "derivative", &maximum[2])
		}
	}
	t.Logf("route %s: %d cases; largest scaled errors nominal=%g std_dev=%g derivative=%g", route, len(cases), maximum[0], maximum[1], maximum[2])
}

func checkReplay(t *testing.T, actual float64, raw any, tolerance float64, id int, component string, maximum *float64) {
	t.Helper()
	expected, err := fixture.Number(raw)
	if err != nil {
		t.Fatal(err)
	}
	if math.IsNaN(expected) || math.IsInf(expected, 0) {
		if actual != expected && !(math.IsNaN(actual) && math.IsNaN(expected)) {
			t.Fatalf("case %d %s: %v != %v", id, component, actual, expected)
		}
		return
	}
	scale := math.Abs(expected)
	if scale == 0 {
		scale = 1
	}
	delta := math.Abs(actual-expected) / scale
	if math.IsNaN(delta) || delta > tolerance {
		t.Fatalf("case %d %s: %v != %v, error %g", id, component, actual, expected, delta)
	}
	*maximum = math.Max(*maximum, delta)
}
