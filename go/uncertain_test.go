package uncertain

import (
	"errors"
	"fmt"
	"math"
	"strings"
	"sync"
	"testing"

	"ricemath.com/uncertain/internal/fixture"
)

func TestVersionAndInputs(t *testing.T) {
	cargo := repoFile(t, "Cargo.toml")
	var err error
	check(t, strings.Contains(string(cargo), "\nversion = \""+Version+"\"\n"), "version differs from Cargo.toml")
	for _, deviation := range []float64{math.NaN(), -1} {
		_, err = New(1, deviation)
		wrapped := fmt.Errorf("input: %w", err)
		if !errors.Is(wrapped, ErrInvalidStdDev) || errors.Is(wrapped, ErrNotSymmetric) {
			t.Fatalf("invalid deviation: %v", err)
		}
	}
	a, err := New(2, 0.5)
	check(t, err == nil, err)
	b, err := New(math.Inf(1), math.Copysign(0, -1))
	check(t, err == nil, err)
	d := a.Derivatives()
	check(t, !(a.Nominal() != 2 || len(d) != 1 || d[0].Value != 1 || d[0].ID >= b.Derivatives()[0].ID), "input identity or derivative")
	d[0].Value = 9
	check(t, !(a.Derivatives()[0].Value != 1), "derivatives alias value")
	check(t, !(Exact(3).Nominal() != 3 || len(Exact(3).Derivatives()) != 0 || len((Uncertain{}).Derivatives()) != 0), "exact derivatives")
	if _, err = New(math.NaN(), math.Inf(1)); err != nil {
		t.Fatal(err)
	}
}

func TestIdentityLimitAndConcurrency(t *testing.T) {
	previous := nextID.Load()
	nextID.Store(math.MaxUint64 - 1)
	_, err := New(0, 0)
	check(t, err == nil, err)
	_, err = New(0, 0)
	nextID.Store(previous)
	check(t, errors.Is(err, ErrVarIDExhausted), err)
	var group sync.WaitGroup
	ids := make(chan VarID, 32)
	for range 32 {
		group.Add(1)
		go func() {
			defer group.Done()
			u, inputErr := New(0, 0)
			if inputErr != nil {
				t.Error(inputErr)
				return
			}
			ids <- u.Derivatives()[0].ID
		}()
	}
	group.Wait()
	close(ids)
	seen := make(map[VarID]bool)
	for id := range ids {
		check(t, !seen[id], "duplicate identity")
		seen[id] = true
	}
}

func TestErrorTexts(t *testing.T) {
	texts := []string{"standard deviation must be nonnegative and not NaN", "covariance dimensions do not match nominal values", "covariance entries must be finite", "covariance matrix is not symmetric", "covariance matrix is not positive semidefinite", "independent input identities exhausted"}
	for i, want := range texts {
		if got := UncertainError(i + 1).Error(); got != want {
			t.Fatalf("error %d: %s", i+1, got)
		}
	}
	check(t, UncertainError(0).Error() != "", "unknown error has no text")
}

func TestFixtureReaders(t *testing.T) {
	for _, family := range []string{"arith", "math"} {
		cases, err := fixture.ReadCases(repoPath(t, "tools/oracle/cases_"+family+".json"))
		check(t, err == nil, err)
		want := 2048
		if family == "math" {
			want = 2494
		}
		for _, route := range []string{"o", "x"} {
			header, rows, readErr := fixture.ReadJSONL("testdata/fixtures/" + family + "_" + route + ".jsonl")
			check(t, readErr == nil, readErr)
			check(t, len(rows) == want && len(cases) == want && header["generator"] != nil, "fixture counts or header")
			check(t, !(fixture.Tolerance(header, "other") != header["tolerance_rel"]), "default tolerance")
			if family == "math" && route == "x" {
				perFunction, ok := header["tolerance_rel_by_function"].(map[string]any)
				check(t, !(!ok || fixture.Tolerance(header, "tanh") != perFunction["tanh"]), "tanh tolerance")
			}
		}
	}
	for _, value := range []any{"9.0", float64(9)} {
		n, err := fixture.Number(value)
		if err != nil || n != 9 {
			t.Fatalf("number: %v, %v", n, err)
		}
	}
	for _, value := range []string{"nan", "inf", "-inf"} {
		n, err := fixture.Number(value)
		if err != nil || !(math.IsNaN(n) || math.IsInf(n, 0)) {
			t.Fatalf("special number: %v", err)
		}
	}
	for _, value := range []any{nil, true, "bad"} {
		if _, err := fixture.Number(value); err == nil {
			t.Fatal("accepted invalid number")
		}
	}
	if _, err := fixture.ReadCases("missing"); err == nil {
		t.Fatal("missing cases accepted")
	}
	if _, _, err := fixture.ReadJSONL("missing"); err == nil {
		t.Fatal("missing JSONL accepted")
	}
}

func check(t *testing.T, ok bool, detail any) {
	t.Helper()
	if !ok {
		t.Fatal(detail)
	}
}

// Given 64-bit boundaries, exact integers keep their value and inexact ones are refused.
func TestExactI64(t *testing.T) {
	for _, value := range []int64{0, -1, 1 << 53, -(1 << 53), -1 << 63} {
		x, err := ExactI64(value)
		if err != nil || x.Nominal() != float64(value) || x.StdDev() != 0 {
			t.Fatalf("ExactI64(%d): %v, %v", value, x, err)
		}
	}
	for _, value := range []int64{1<<53 + 1, -(1<<53 + 1), 1<<63 - 1} {
		if _, err := ExactI64(value); !errors.Is(err, ErrInexactInteger) || !strings.Contains(err.Error(), fmt.Sprint(value)) {
			t.Fatalf("ExactI64(%d): %v", value, err)
		}
	}
}
