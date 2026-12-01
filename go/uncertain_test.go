package uncertain

import (
	"errors"
	"fmt"
	"math"
	"os"
	"strings"
	"sync"
	"testing"

	"github.com/ricemath/ricemath-uncertain-rust/go/internal/fixture"
)

func TestVersionAndInputs(t *testing.T) {
	cargo, err := os.ReadFile("../Cargo.toml")
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(cargo), "\nversion = \""+Version+"\"\n") {
		t.Fatal("version differs from Cargo.toml")
	}
	for _, deviation := range []float64{math.NaN(), -1} {
		_, err = New(1, deviation)
		wrapped := fmt.Errorf("input: %w", err)
		if !errors.Is(wrapped, ErrInvalidStdDev) || errors.Is(wrapped, ErrNotSymmetric) {
			t.Fatalf("invalid deviation: %v", err)
		}
	}
	a, err := New(2, 0.5)
	if err != nil {
		t.Fatal(err)
	}
	b, err := New(math.Inf(1), math.Copysign(0, -1))
	if err != nil {
		t.Fatal(err)
	}
	d := a.Derivatives()
	if a.Nominal() != 2 || len(d) != 1 || d[0].Value != 1 || d[0].ID >= b.Derivatives()[0].ID {
		t.Fatal("input identity or derivative")
	}
	d[0].Value = 9
	if a.Derivatives()[0].Value != 1 {
		t.Fatal("derivatives alias value")
	}
	if Exact(3).Nominal() != 3 || len(Exact(3).Derivatives()) != 0 || len((Uncertain{}).Derivatives()) != 0 {
		t.Fatal("exact derivatives")
	}
	if _, err = New(math.NaN(), math.Inf(1)); err != nil {
		t.Fatal(err)
	}
}

func TestIdentityLimitAndConcurrency(t *testing.T) {
	previous := nextID.Load()
	nextID.Store(math.MaxUint64 - 1)
	_, err := New(0, 0)
	if err != nil {
		t.Fatal(err)
	}
	_, err = New(0, 0)
	nextID.Store(previous)
	if !errors.Is(err, ErrVarIDExhausted) {
		t.Fatal(err)
	}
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
		if seen[id] {
			t.Fatal("duplicate identity")
		}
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
	if UncertainError(0).Error() == "" {
		t.Fatal("unknown error has no text")
	}
}

func TestFixtureReaders(t *testing.T) {
	for _, family := range []string{"arith", "math"} {
		cases, err := fixture.ReadCases("../tools/oracle/cases_" + family + ".json")
		if err != nil {
			t.Fatal(err)
		}
		want := 2048
		if family == "math" {
			want = 2494
		}
		for _, route := range []string{"o", "x"} {
			header, rows, readErr := fixture.ReadJSONL("../tests/fixtures/" + family + "_" + route + ".jsonl")
			if readErr != nil {
				t.Fatal(readErr)
			}
			if len(rows) != want || len(cases) != want || header["generator"] == nil {
				t.Fatal("fixture counts or header")
			}
			if fixture.Tolerance(header, "other") != header["tolerance_rel"] {
				t.Fatal("default tolerance")
			}
			if family == "math" && route == "x" {
				perFunction, ok := header["tolerance_rel_by_function"].(map[string]any)
				if !ok || fixture.Tolerance(header, "tanh") != perFunction["tanh"] {
					t.Fatal("tanh tolerance")
				}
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
