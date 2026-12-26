package uncertain

import (
	"encoding/json"
	"errors"
	"fmt"
	"math"
	"math/big"
	"os"
	"strconv"
	"testing"
)

type ratioCase struct {
	Name        string `json:"name"`
	A           string `json:"a"`
	UA          string `json:"u_a"`
	B           string `json:"b"`
	UB          string `json:"u_b"`
	Correlation string `json:"correlation"`
	K           string `json:"k"`
	Kind        string `json:"kind"`
	Lower       string `json:"lower"`
	Upper       string `json:"upper"`
	AtMost      string `json:"at_most"`
	AtLeast     string `json:"at_least"`
	X           string `json:"x"`
}

type ratioFixture struct {
	Header struct {
		Tolerance float64 `json:"tolerance_rel_f64"`
	} `json:"header"`
	Cases []ratioCase `json:"cases"`
}

func readRatioFixture(t *testing.T) ratioFixture {
	t.Helper()
	data, err := os.ReadFile("testdata/fixtures/ratio.json")
	if err != nil {
		t.Fatal(err)
	}
	var fx ratioFixture
	if err := json.Unmarshal(data, &fx); err != nil {
		t.Fatal(err)
	}
	if fx.Header.Tolerance <= 0 || len(fx.Cases) == 0 {
		t.Fatal("fixture header or cases missing")
	}
	return fx
}

func num(t *testing.T, s string) float64 {
	t.Helper()
	v, err := strconv.ParseFloat(s, 64)
	if err != nil {
		t.Fatal(err)
	}
	return v
}

func ratioClose(t *testing.T, name string, got float64, want string, tol, scale float64) {
	t.Helper()
	if w := num(t, want); math.Abs(got-w) > tol*scale {
		t.Errorf("%s: got %v, want %v", name, got, w)
	}
}

func wantLimits(t *testing.T, c *ratioCase) (got []string) {
	t.Helper()
	switch c.Kind {
	case "Bounded":
		return []string{c.Lower, c.Upper}
	case "Outside":
		return []string{c.AtMost, c.AtLeast}
	case "AtMost", "AtLeast":
		return []string{c.X}
	}
	return nil
}

func TestRatioIntervalReplay(t *testing.T) {
	fx := readRatioFixture(t)
	for _, c := range fx.Cases {
		got, err := RatioIntervalCall(num(t, c.A), num(t, c.UA), num(t, c.B), num(t, c.UB), num(t, c.Correlation), num(t, c.K))
		if err != nil {
			t.Fatalf("%s: %v", c.Name, err)
		}
		if got.Kind.String() != c.Kind {
			t.Fatalf("%s: kind %v, want %s", c.Name, got.Kind, c.Kind)
		}
		want := wantLimits(t, &c)
		var have []float64
		switch got.Kind {
		case RatioBounded:
			have = []float64{got.Lower, got.Upper}
		case RatioOutside:
			have = []float64{got.AtMost, got.AtLeast}
		case RatioAtMost:
			have = []float64{got.AtMost}
		case RatioAtLeast:
			have = []float64{got.AtLeast}
		case RatioUnlimited:
			have = nil
		}
		if len(have) != len(want) {
			t.Fatalf("%s: %d limits, want %d", c.Name, len(have), len(want))
		}
		scale := 0.0
		for _, w := range want {
			scale = math.Max(scale, math.Abs(num(t, w)))
		}
		for i := range want {
			ratioClose(t, c.Name, have[i], want[i], fx.Header.Tolerance, scale)
		}
	}
}

func TestRatioIntervalAbsentLimits(t *testing.T) {
	out, err := RatioIntervalCall(10, 0.1, 1, 1, 0, 1.96)
	if err != nil {
		t.Fatal(err)
	}
	if out.Kind != RatioOutside || out.HasLower() || out.HasUpper() || !out.HasAtMost() || !out.HasAtLeast() {
		t.Fatalf("outside: %+v", out)
	}
	if !math.IsNaN(out.Lower) || !math.IsNaN(out.Upper) {
		t.Fatal("bounded limits of an Outside interval must be NaN")
	}
	if !out.Contains(out.AtMost) || out.Contains((out.AtMost+out.AtLeast)/2) {
		t.Fatal("Outside contains wrong ratios")
	}
	un, err := RatioIntervalCall(1, 1, 0, 1, 0, 5)
	if err != nil || un.Kind != RatioUnlimited {
		t.Fatalf("unlimited: %+v %v", un, err)
	}
	if un.HasLower() || un.HasUpper() || un.HasAtMost() || un.HasAtLeast() || !un.Contains(1e300) || un.Contains(math.NaN()) {
		t.Fatalf("unlimited limits: %+v", un)
	}
}

func TestRatioIntervalErrors(t *testing.T) {
	nan := math.NaN()
	for want, args := range map[RatioError][6]float64{
		ErrRatioNonFinite:          {nan, 1, 1, 1, 0, 2},
		ErrRatioNegativeStdDev:     {1, -1, 1, 1, 0, 2},
		ErrRatioInvalidCorrelation: {1, 1, 1, 1, 1.5, 2},
		ErrRatioInvalidFactor:      {1, 1, 1, 1, 0, 0},
		ErrRatioZeroDenominator:    {1, 1, 0, 0, 0, 2},
	} {
		if _, err := RatioIntervalCall(args[0], args[1], args[2], args[3], args[4], args[5]); !errors.Is(err, want) {
			t.Errorf("got %v, want %v", err, want)
		}
		if want.Error() == "unknown ratio interval error" {
			t.Errorf("no text for %d", want)
		}
	}
}

func TestRatioIntervalOfSharedInput(t *testing.T) {
	x, err := New(10, 0.5)
	if err != nil {
		t.Fatal(err)
	}
	got, err := RatioIntervalOf(x, x, 1.96)
	if err != nil {
		t.Fatal(err)
	}
	if got.Kind != RatioBounded || got.Lower != 1 || got.Upper != 1 {
		t.Fatalf("x/x: %+v", got)
	}
	a, err := New(10, 0.5)
	if err != nil {
		t.Fatal(err)
	}
	b, err := New(4, 0.8)
	if err != nil {
		t.Fatal(err)
	}
	indep, err := RatioIntervalOf(a, b, 1.96)
	if err != nil {
		t.Fatal(err)
	}
	plain, err := RatioIntervalCall(10, 0.5, 4, 0.8, 0, 1.96)
	if err != nil {
		t.Fatal(err)
	}
	if fmt.Sprint(indep) != fmt.Sprint(plain) {
		t.Fatalf("independent: %+v vs %+v", indep, plain)
	}
	// Shared input: a = 2 x, b = x + y has a covariance, so the limits differ from the independent call.
	y, err := New(3, 0.4)
	if err != nil {
		t.Fatal(err)
	}
	a2, b2 := x.MulFloat(2), x.Add(y)
	shared, err := RatioIntervalOf(a2, b2, 1.96)
	if err != nil {
		t.Fatal(err)
	}
	corr := Covariance(a2, b2) / a2.StdDev() / b2.StdDev()
	want, err := RatioIntervalCall(a2.Nominal(), a2.StdDev(), b2.Nominal(), b2.StdDev(), corr, 1.96)
	if err != nil {
		t.Fatal(err)
	}
	if fmt.Sprint(shared) != fmt.Sprint(want) || corr <= 0 {
		t.Fatalf("shared: %+v vs %+v (corr %v)", shared, want, corr)
	}
}

func TestExactRatAddsNoUncertainty(t *testing.T) {
	length, err := New(9, 0.3)
	if err != nil {
		t.Fatal(err)
	}
	third, ok := ExactRat(big.NewRat(1, 3))
	if !ok || third.StdDev() != 0 {
		t.Fatalf("third: %v %v", third, ok)
	}
	part := length.Mul(third)
	if math.Abs(part.Nominal()-3) > 1e-12 || math.Abs(part.StdDev()-0.1) > 1e-12 {
		t.Fatalf("part: %v +/- %v", part.Nominal(), part.StdDev())
	}
	if _, ok := ExactRat(nil); ok {
		t.Fatal("nil accepted")
	}
	huge := new(big.Rat).SetInt(new(big.Int).Lsh(big.NewInt(1), 2000))
	if _, ok := ExactRat(huge); ok {
		t.Fatal("out of range accepted")
	}
}
