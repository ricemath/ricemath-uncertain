package uncertain

import (
	"encoding/json"
	"errors"
	"math"
	"os"
	"strconv"
	"testing"
)

type fitCase struct {
	Name   string
	Kind   string
	X      []string
	Y      []string
	Sx     []string
	Sy     []string
	Rho    []string
	Design []string
	CovY   []string `json:"covy"`
	Degree int
	DoF    int `json:"dof"`
	Params []string
	Cov    []string
	Chi2   string
}

func fitNums(t *testing.T, in []string) []float64 {
	t.Helper()
	if in == nil {
		return nil
	}
	out := make([]float64, len(in))
	for i, s := range in {
		v, err := strconv.ParseFloat(s, 64)
		if err != nil {
			t.Fatal(err)
		}
		out[i] = v
	}
	return out
}

// fitRel is the largest difference scaled by the largest absolute entry of want.
func fitRel(got, want []float64) float64 {
	scale, worst := 0.0, 0.0
	for _, w := range want {
		scale = math.Max(scale, math.Abs(w))
	}
	if len(got) != len(want) {
		return math.Inf(1)
	}
	for i := range want {
		worst = math.Max(worst, math.Abs(got[i]-want[i])/scale) //nolint:gosec // the lengths are equal, checked above
	}
	return worst
}

func TestFitReplayFixture(t *testing.T) {
	raw, err := os.ReadFile(repoPath(t, "tests/fixtures/fit.json"))
	if err != nil {
		t.Fatal(err)
	}
	var doc struct {
		Header struct {
			Tol float64 `json:"tolerance_rel"`
		}
		Cases []fitCase
	}
	if err = json.Unmarshal(raw, &doc); err != nil {
		t.Fatal(err)
	}
	if doc.Header.Tol <= 0 || len(doc.Cases) != 7 {
		t.Fatalf("fixture: tolerance %v, %d cases", doc.Header.Tol, len(doc.Cases))
	}
	for _, c := range doc.Cases {
		x, y, sy := fitNums(t, c.X), fitNums(t, c.Y), fitNums(t, c.Sy)
		wantP := fitNums(t, c.Params)
		p := len(wantP)
		var res *FitResult
		switch c.Kind {
		case "weighted_line":
			res, err = FitLineWeighted(x, y, sy, false)
		case "york":
			res, err = FitLineYork(x, y, fitNums(t, c.Sx), sy, fitNums(t, c.Rho), false)
		case "polynomial":
			res, err = FitPolynomial(x, y, sy, c.Degree, false)
		case "linear_model":
			res, err = FitLinearModel(fitNums(t, c.Design), p, y, sy, false)
		case "gls":
			res, err = FitGLS(fitNums(t, c.Design), p, y, fitNums(t, c.CovY), false)
		default:
			t.Fatalf("kind %s", c.Kind)
		}
		if err != nil {
			t.Fatalf("%s: %v", c.Name, err)
		}
		if res.DoF != c.DoF {
			t.Errorf("%s: dof %d, want %d", c.Name, res.DoF, c.DoF)
		}
		if d := fitRel(res.Params, wantP); d > doc.Header.Tol {
			t.Errorf("%s: params differ by %g", c.Name, d)
		}
		if d := fitRel(res.Cov, fitNums(t, c.Cov)); d > doc.Header.Tol {
			t.Errorf("%s: cov differs by %g", c.Name, d)
		}
		if d := fitRel([]float64{res.Chi2}, fitNums(t, []string{c.Chi2})); d > doc.Header.Tol {
			t.Errorf("%s: chi2 differs by %g", c.Name, d)
		}
	}
}

func TestFitInvalidInputs(t *testing.T) {
	x, y, sy := []float64{0, 1, 2}, []float64{1, 3, 5.1}, []float64{0.1, 0.1, 0.1}
	checks := []struct {
		name string
		want FitError
		run  func() error
	}{
		{"zero sigma", ErrFitInvalidUncertainty, func() error { _, e := FitLineWeighted(x, y, []float64{0.1, 0, 0.1}, false); return e }},
		{"length", ErrFitDimensionMismatch, func() error { _, e := FitLineWeighted(x, y[:2], sy, false); return e }},
		{"one point", ErrFitTooFewPoints, func() error { _, e := FitLineWeighted(x[:1], y[:1], sy[:1], false); return e }},
		{"nan", ErrFitNonFinite, func() error { _, e := FitPolynomial([]float64{0, math.NaN(), 2}, y, sy, 1, false); return e }},
		{"no dof", ErrFitNoDegreesOfFreedom, func() error { _, e := FitPolynomial(x, y, sy, 2, true); return e }},
		{"rho", ErrFitInvalidUncertainty, func() error {
			_, e := FitLineYork(x, y, sy, sy, []float64{0, 1, 0}, false)
			return e
		}},
		{"not positive definite", ErrFitNotPositiveDefinite, func() error {
			_, e := FitGLS([]float64{1, 1, 1, 0, 1, 2}, 2, y, []float64{1, 2, 0, 2, 1, 0, 0, 0, 1}, false)
			return e
		}},
	}
	for _, c := range checks {
		if err := c.run(); !errors.Is(err, c.want) {
			t.Errorf("%s: got %v, want %v", c.name, err, c.want)
		}
	}
}

func TestFitPredictAndParameters(t *testing.T) {
	res, err := FitLineWeighted([]float64{0, 1, 2, 3}, []float64{1, 3.1, 4.9, 7}, []float64{0.1, 0.1, 0.1, 0.1}, false)
	if err != nil {
		t.Fatal(err)
	}
	v, s := LinePredict(res.Params, res.Cov, 1.5)
	if math.Abs(v-4.0) > 0.1 || !(s > 0) {
		t.Fatalf("predict %v ± %v", v, s)
	}
	pars, err := FitParameters(res.Params, res.Cov)
	if err != nil || len(pars) != 2 || math.Abs(pars[1].StdDev()-math.Sqrt(res.Cov[3])) > 1e-12 {
		t.Fatalf("parameters %v %v", pars, err)
	}
	if _, err = FitParameters(res.Params, res.Cov[:3]); !errors.Is(err, ErrDimensionMismatch) {
		t.Fatalf("got %v", err)
	}
}
