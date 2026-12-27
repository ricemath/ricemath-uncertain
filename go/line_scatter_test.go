package uncertain

import (
	"encoding/json"
	"errors"
	"math"
	"os"
	"testing"
)

type lsBces struct {
	Params, Cov       []string
	IntrinsicVariance string `json:"intrinsic_variance"`
}

type lsCase struct {
	X, Y, Sx, Sy, Rho []float64
	Bces              map[string]lsBces
	Eval              struct {
		A, B, Eps    float64
		Chi2         string `json:"chi2"`
		LnLikelihood string `json:"ln_likelihood"`
	}
	Ml struct {
		A, B, S      string
		LnLikelihood string `json:"ln_likelihood"`
	}
}

func lsReplayCases(t *testing.T) (cases []lsCase, tolerance float64) {
	t.Helper()
	raw, err := os.ReadFile(repoPath(t, "tests/fixtures/line_scatter.json"))
	if err != nil {
		t.Fatal(err)
	}
	var doc struct {
		Header struct {
			Tol float64 `json:"tolerance_rel"`
		}
		Cases []lsCase
	}
	if err = json.Unmarshal(raw, &doc); err != nil {
		t.Fatal(err)
	}
	tol := doc.Header.Tol
	if tol <= 0 || len(doc.Cases) != 3 {
		t.Fatalf("fixture: tolerance %v, %d cases", tol, len(doc.Cases))
	}
	return doc.Cases, tol
}

func TestLineScatterReplayFixture(t *testing.T) {
	cases, tol := lsReplayCases(t)
	lines := map[string]BcesLine{"YOnX": BcesYOnX, "XOnY": BcesXOnY, "Bisector": BcesBisector, "Orthogonal": BcesOrthogonal}
	for ci, c := range cases {
		for name, line := range lines {
			want := c.Bces[name]
			p, cov, st, e := FitLineBces(c.X, c.Y, c.Sx, c.Sy, c.Rho, line)
			if e != nil {
				t.Fatalf("case %d %s: %v", ci, name, e)
			}
			if d := fitRel(p, fitNums(t, want.Params)); d > tol {
				t.Errorf("case %d %s: params differ by %g", ci, name, d)
			}
			if d := fitRel(cov, fitNums(t, want.Cov)); d > tol {
				t.Errorf("case %d %s: cov differs by %g", ci, name, d)
			}
			if d := fitRel([]float64{st.IntrinsicVariance}, fitNums(t, []string{want.IntrinsicVariance})); d > tol {
				t.Errorf("case %d %s: variance differs by %g", ci, name, d)
			}
		}
		pr := []float64{c.Eval.A, c.Eval.B}
		chi, e := LineChi2(c.X, c.Y, c.Sx, c.Sy, c.Rho, pr, c.Eval.Eps)
		if e != nil {
			t.Fatal(e)
		}
		if d := fitRel([]float64{chi}, fitNums(t, []string{c.Eval.Chi2})); d > 1e-12 {
			t.Errorf("case %d: chi2 differs by %g", ci, d)
		}
		ll, e := LineLnLikelihood(c.X, c.Y, c.Sx, c.Sy, c.Rho, pr, c.Eval.Eps)
		if e != nil {
			t.Fatal(e)
		}
		if d := fitRel([]float64{ll}, fitNums(t, []string{c.Eval.LnLikelihood})); d > 1e-12 {
			t.Errorf("case %d: ln likelihood differs by %g", ci, d)
		}
		p, _, ml, e := FitLineScatterMl(c.X, c.Y, c.Sx, c.Sy, c.Rho)
		if e != nil {
			t.Fatal(e)
		}
		if d := fitRel(p, fitNums(t, []string{c.Ml.A, c.Ml.B})); d > tol {
			t.Errorf("case %d: ml params differ by %g", ci, d)
		}
		if d := fitRel([]float64{ml.IntrinsicVariance, ml.LnLikelihood},
			fitNums(t, []string{c.Ml.S, c.Ml.LnLikelihood})); d > tol {
			t.Errorf("case %d: ml scatter differs by %g", ci, d)
		}
		// The scatter at the reduced chi squared of 1 reaches that chi squared.
		_, _, sc, e := FitLineScatter(c.X, c.Y, c.Sx, c.Sy, c.Rho)
		if e != nil {
			t.Fatal(e)
		}
		if sc.DoF != len(c.X)-2 || (sc.IntrinsicSD > 0 && math.Abs(sc.Chi2-float64(sc.DoF)) > 1e-6) {
			t.Errorf("case %d: scatter fit %+v", ci, sc)
		}
	}
}

func TestLineScatterInvalidInputs(t *testing.T) {
	x, y, sy := []float64{0, 1, 2, 3, 4}, []float64{0, 1.5, 1.5, 3.5, 3}, []float64{0.1, 0.1, 0.1, 0.1, 0.1}
	sx := make([]float64, 5)
	checks := []struct {
		name string
		want FitError
		run  func() error
	}{
		{"bces length", ErrFitDimensionMismatch, func() error { _, _, _, e := FitLineBces(x, y[:4], sx, sy, nil, BcesYOnX); return e }},
		{"bces two points", ErrFitTooFewPoints, func() error { _, _, _, e := FitLineBces(x[:2], y[:2], sx[:2], sy[:2], nil, BcesYOnX); return e }},
		{"chi2 zero sy", ErrFitInvalidUncertainty, func() error {
			_, e := LineChi2(x, y, sx, []float64{0, 1, 1, 1, 1}, nil, []float64{0, 1}, 0)
			return e
		}},
		{"negative scatter", ErrFitInvalidUncertainty, func() error { _, e := LineChi2(x, y, sx, sy, nil, []float64{0, 1}, -1); return e }},
		{"nan parameter", ErrFitNonFinite, func() error {
			_, e := LineLnLikelihood(x, y, sx, sy, nil, []float64{math.NaN(), 1}, 0)
			return e
		}},
		{"target", ErrFitInvalidUncertainty, func() error { _, _, _, e := LineScatterAtChi2(x, y, sx, sy, nil, 0); return e }},
		{"ml three points", ErrFitTooFewPoints, func() error { _, _, _, e := FitLineScatterMl(x[:3], y[:3], sx[:3], sy[:3], nil); return e }},
	}
	for _, c := range checks {
		if err := c.run(); !errors.Is(err, c.want) {
			t.Errorf("%s: got %v, want %v", c.name, err, c.want)
		}
	}
}
