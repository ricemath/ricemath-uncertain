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

func TestCombineReplayFixture(t *testing.T) { //nolint:funlen // One table walk over the reference file.
	raw, err := os.ReadFile(repoPath(t, "tests/fixtures/combine.json"))
	if err != nil {
		t.Fatal(err)
	}
	// The file uses string numbers: read each field by key.
	var generic struct {
		Header struct {
			Tol float64 `json:"tolerance_rel"`
		}
		Cases []map[string]json.RawMessage
	}
	if err = json.Unmarshal(raw, &generic); err != nil {
		t.Fatal(err)
	}
	tol := generic.Header.Tol
	str := func(c map[string]json.RawMessage, k string) string {
		var s string
		if uerr := json.Unmarshal(c[k], &s); uerr != nil {
			t.Fatal(k, uerr)
		}
		return s
	}
	list := func(c map[string]json.RawMessage, k string) []string {
		var s []string
		if uerr := json.Unmarshal(c[k], &s); uerr != nil {
			t.Fatal(k, uerr)
		}
		return s
	}
	plain, corr := 0, 0
	for _, c := range generic.Cases {
		name := str(c, "name")
		x := combNums(t, list(c, "x"))
		var r CombineResult
		check := func() {
			combClose(t, r.Mean, str(c, "mean"), tol, name+" mean")
			combClose(t, r.UInternal, str(c, "u_internal"), tol, name+" u_internal")
			combClose(t, r.Chi2, str(c, "chi2"), tol, name+" chi2")
			combClose(t, r.BirgeRatio, str(c, "birge_ratio"), tol, name+" birge")
			combClose(t, r.UExternal, str(c, "u_external"), tol, name+" u_external")
			var dof int
			if derr := json.Unmarshal(c["dof"], &dof); derr != nil || dof != r.Dof {
				t.Errorf("%s dof %d vs %d", name, r.Dof, dof)
			}
		}
		if str(c, "kind") == "plain" {
			plain++
			u := combNums(t, list(c, "u"))
			if r, err = WeightedMean(x, u); err != nil {
				t.Fatal(err)
			}
			check()
			s, err2 := WeightedMeanScaled(x, u)
			err = err2
			if err != nil {
				t.Fatal(err)
			}
			combClose(t, s.UExternal, str(c, "u_scaled"), tol, name+" u_scaled")
			w, err3 := WeightsOfMean(u)
			if err3 != nil {
				t.Fatal(err3)
			}
			for i, ws := range list(c, "weights") {
				combClose(t, w[i], ws, tol, name+" weight")
			}
			n := len(x)
			v := make([]float64, n*n)
			for i := range u {
				v[i*n+i] = u[i] * u[i]
			}
			d, derr := WeightedMeanCorrelated(x, v, make([]float64, WorkLenCorrelated(n)))
			if derr != nil {
				t.Fatal(derr)
			}
			if math.Abs(d.Mean-r.Mean) > 1e-12*math.Max(1, math.Abs(r.Mean)) || math.Abs(d.UInternal-r.UInternal) > 1e-12*r.UInternal {
				t.Errorf("%s: diagonal covariance differs from plain", name)
			}
		} else {
			corr++
			if r, err = WeightedMeanCorrelated(x, combNums(t, list(c, "cov")), make([]float64, WorkLenCorrelated(len(x)))); err != nil {
				t.Fatal(err)
			}
			check()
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
