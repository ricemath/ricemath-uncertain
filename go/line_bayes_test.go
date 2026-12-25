package uncertain

import (
	"encoding/json"
	"errors"
	"math"
	"os"
	"testing"
)

func TestLineBayesWorkLen(t *testing.T) {
	if LineBayesWorkLen(10, 3) != 61 || LineBayesWorkLen(0, 1) != 7 {
		t.Fatal("work length is not 4 n + 7 k")
	}
}

func TestLineBayesFirstFiftySweeps(t *testing.T) {
	raw, err := os.ReadFile(repoPath(t, "tests/fixtures/line_bayes.json"))
	if err != nil {
		t.Fatal(err)
	}
	var doc struct {
		Tol   float64 `json:"tolerance_chain_rel"`
		Chain struct {
			X, Y, Sx, Sy, Rho []float64
			Upper             []bool
			Seed              uint64
			Components        int
			Chain             [][]float64
		}
	}
	if err = json.Unmarshal(raw, &doc); err != nil {
		t.Fatal(err)
	}
	c := doc.Chain
	data := &LineBayesData{X: c.X, Y: c.Y, Sx: c.Sx, Sy: c.Sy, Rho: c.Rho, UpperLimit: c.Upper}
	opt := LineBayesOptions{Components: c.Components, BurnIn: 0, Samples: 50, Thin: 1, Seed: c.Seed}
	_, _, got, fit, err := FitLineBayes(data, opt)
	if err != nil || fit.Samples != 50 || doc.Tol <= 0 || len(c.Chain) != 50 {
		t.Fatalf("fit: %v %+v tol %v rows %d", err, fit, doc.Tol, len(c.Chain))
	}
	for i, row := range c.Chain {
		for j, w := range row {
			if g := got[3*i+j]; math.Abs(g-w) > doc.Tol*math.Max(math.Abs(w), 1) {
				t.Fatalf("sweep %d item %d: %v vs %v", i, j, g, w)
			}
		}
	}
}

func TestLineBayesInvalidInputs(t *testing.T) {
	x := []float64{0, 1, 2, 3, 4, 5, 6, 7}
	y := []float64{0.1, 1.2, 1.9, 3.2, 3.9, 5.1, 6.2, 6.8}
	sx, sy := make([]float64, 8), make([]float64, 8)
	for i := range sx {
		sx[i], sy[i] = 0.1, 0.2
	}
	opt := LineBayesOptions{Components: 3, BurnIn: 5, Samples: 10, Thin: 1, Seed: 1}
	base := LineBayesData{X: x, Y: y, Sx: sx, Sy: sy}
	if _, _, _, _, err := FitLineBayes(&base, opt); err != nil {
		t.Fatal(err)
	}
	short := base
	short.Y = y[:7]
	bad := opt
	bad.Thin = 0
	few := base
	few.UpperLimit = []bool{true, true, true, true, false, false, false, false}
	cases := []struct {
		name string
		want FitError
		d    *LineBayesData
		o    LineBayesOptions
	}{
		{"length", ErrFitDimensionMismatch, &short, opt},
		{"thin", ErrFitNoDegreesOfFreedom, &base, bad},
		{"too few free points", ErrFitTooFewPoints, &few, opt},
	}
	for _, c := range cases {
		if _, _, _, _, err := FitLineBayes(c.d, c.o); !errors.Is(err, c.want) {
			t.Errorf("%s: got %v, want %v", c.name, err, c.want)
		}
	}
}
