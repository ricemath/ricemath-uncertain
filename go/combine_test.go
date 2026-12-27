package uncertain

import (
	"encoding/json"
	"errors"
	"math"
	"os"
	"strconv"
	"testing"
)

func combNums(t *testing.T, s []string) []float64 {
	t.Helper()
	out := make([]float64, len(s))
	for i, v := range s {
		f, err := strconv.ParseFloat(v, 64)
		if err != nil {
			t.Fatal(err)
		}
		out[i] = f
	}
	return out
}

func combClose(t *testing.T, got float64, want string, tol float64, what string) {
	t.Helper()
	w, err := strconv.ParseFloat(want, 64)
	if err != nil {
		t.Fatal(err)
	}
	if w == 0 {
		if math.Abs(got) > tol {
			t.Errorf("%s: %v must be 0 within tolerance", what, got)
		}
		return
	}
	if math.Abs(got-w) > tol*math.Abs(w) {
		t.Errorf("%s: %v vs %v", what, got, w)
	}
}

type combCase map[string]json.RawMessage

func (c combCase) str(t *testing.T, k string) string {
	t.Helper()
	var s string
	if uerr := json.Unmarshal(c[k], &s); uerr != nil {
		t.Fatal(k, uerr)
	}
	return s
}

func (c combCase) list(t *testing.T, k string) []string {
	t.Helper()
	var s []string
	if uerr := json.Unmarshal(c[k], &s); uerr != nil {
		t.Fatal(k, uerr)
	}
	return s
}

func combCheck(t *testing.T, c combCase, r CombineResult, tol float64) {
	t.Helper()
	name := c.str(t, "name")
	combClose(t, r.Mean, c.str(t, "mean"), tol, name+" mean")
	combClose(t, r.UInternal, c.str(t, "u_internal"), tol, name+" u_internal")
	combClose(t, r.Chi2, c.str(t, "chi2"), tol, name+" chi2")
	combClose(t, r.BirgeRatio, c.str(t, "birge_ratio"), tol, name+" birge")
	combClose(t, r.UExternal, c.str(t, "u_external"), tol, name+" u_external")
	var dof int
	if derr := json.Unmarshal(c["dof"], &dof); derr != nil || dof != r.Dof {
		t.Errorf("%s dof %d vs %d", name, r.Dof, dof)
	}
}

func combPlainCase(t *testing.T, c combCase, tol float64) {
	t.Helper()
	name := c.str(t, "name")
	x := combNums(t, c.list(t, "x"))
	u := combNums(t, c.list(t, "u"))
	r, err := WeightedMean(x, u)
	if err != nil {
		t.Fatal(err)
	}
	combCheck(t, c, r, tol)
	s, err := WeightedMeanScaled(x, u)
	if err != nil {
		t.Fatal(err)
	}
	combClose(t, s.UExternal, c.str(t, "u_scaled"), tol, name+" u_scaled")
	w, err := WeightsOfMean(u)
	if err != nil {
		t.Fatal(err)
	}
	for i, ws := range c.list(t, "weights") {
		combClose(t, w[i], ws, tol, name+" weight")
	}
	n := len(x)
	v := make([]float64, n*n)
	for i := range u {
		v[i*n+i] = u[i] * u[i]
	}
	d, err := WeightedMeanCorrelated(x, v, make([]float64, WorkLenCorrelated(n)))
	if err != nil {
		t.Fatal(err)
	}
	if math.Abs(d.Mean-r.Mean) > 1e-12*math.Max(1, math.Abs(r.Mean)) || math.Abs(d.UInternal-r.UInternal) > 1e-12*r.UInternal {
		t.Errorf("%s: diagonal covariance differs from plain", name)
	}
}

func combCorrCase(t *testing.T, c combCase, tol float64) {
	t.Helper()
	x := combNums(t, c.list(t, "x"))
	r, err := WeightedMeanCorrelated(x, combNums(t, c.list(t, "cov")), make([]float64, WorkLenCorrelated(len(x))))
	if err != nil {
		t.Fatal(err)
	}
	combCheck(t, c, r, tol)
}

func TestCombineReplayFixture(t *testing.T) {
	raw, err := os.ReadFile(repoPath(t, "tests/fixtures/combine.json"))
	if err != nil {
		t.Fatal(err)
	}
	// The file uses string numbers: read each field by key.
	var generic struct {
		Header struct {
			Tol float64 `json:"tolerance_rel"`
		}
		Cases []combCase
	}
	if err = json.Unmarshal(raw, &generic); err != nil {
		t.Fatal(err)
	}
	tol := generic.Header.Tol
	plain, corr := 0, 0
	for _, c := range generic.Cases {
		if c.str(t, "kind") == "plain" {
			plain++
			combPlainCase(t, c, tol)
		} else {
			corr++
			combCorrCase(t, c, tol)
		}
	}
	if plain != 40 || corr != 20 {
		t.Errorf("cases: %d plain, %d correlated", plain, corr)
	}
}

func TestCombineHandCaseAndInvalid(t *testing.T) {
	r, err := WeightedMean([]float64{10, 12}, []float64{1, 2})
	if err != nil || math.Abs(r.Mean-10.4) > 1e-13 || math.Abs(r.UExternal-0.8) > 1e-13 {
		t.Fatalf("hand case: %+v %v", r, err)
	}
	if _, err = WeightedMean([]float64{1, 2}, []float64{1, 0}); !errors.Is(err, ErrCombineInvalidUncertainty) {
		t.Errorf("zero uncertainty: %v", err)
	}
	if _, err = WeightedMean(nil, nil); !errors.Is(err, ErrCombineEmpty) {
		t.Errorf("empty: %v", err)
	}
	if _, err = WeightedMeanCorrelated([]float64{1, 1}, []float64{1, 1, 1, 1}, make([]float64, 8)); !errors.Is(err, ErrCombineNotPositiveDefinite) {
		t.Errorf("singular: %v", err)
	}
	ok, err := AgreesWithin(10, 1, 12, 1, 0, 2)
	if err != nil || !ok {
		t.Errorf("agrees: %v %v", ok, err)
	}
	if _, err = AgreesWithin(1, 1, 1, 1, 1.5, 1); err == nil {
		t.Error("correlation 1.5 must fail")
	}
}

func TestWeightedMeanOfSharesSources(t *testing.T) {
	a, aerr := New(10, 1)
	b, berr := New(12, 2)
	if aerr != nil || berr != nil {
		t.Fatal(aerr, berr)
	}
	m, r, err := WeightedMeanOf([]Uncertain{a, b})
	if err != nil || math.Abs(m.Nominal()-10.4) > 1e-12 || math.Abs(m.StdDev()-r.UInternal) > 1e-12 {
		t.Fatalf("mean of: %v %v %v", m, r, err)
	}
	if _, _, err = WeightedMeanOf([]Uncertain{a, a.AddFloat(1)}); !errors.Is(err, ErrCombineNotPositiveDefinite) {
		t.Errorf("fully correlated: %v", err)
	}
	if _, _, err = WeightedMeanOf(nil); !errors.Is(err, ErrCombineEmpty) {
		t.Errorf("empty: %v", err)
	}
}
