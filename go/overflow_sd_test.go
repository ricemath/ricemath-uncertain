package uncertain

import (
	"math"
	"testing"
)

// An overflow in a variance sum must give the true spread or an error, never 0.
func TestOverflowSDNeverZero(t *testing.T) {
	near := func(got, want float64) bool { return math.Abs(got-want) <= 1e-9*math.Abs(want) }

	_, sd := LinePredict([]float64{0, 1}, []float64{0, 0, 0, 1}, 1e200)
	if !near(sd, 1e200) {
		t.Fatalf("large slope with zero cov: got %g want 1e200", sd)
	}
	_, sd = LinePredict([]float64{0, 1}, []float64{1e200, -1e200, -1e200, 1e200}, 1e200)
	if !near(sd, 1e300) {
		t.Fatalf("cancelling overflow: got %g want 1e300", sd)
	}
	_, sd = LinePredict([]float64{1, 2}, []float64{0.04, -0.01, -0.01, 0.01}, 1)
	if math.Abs(sd*sd-0.03) > 1e-12 {
		t.Fatalf("ordinary case: got %g", sd)
	}

	ok, err := AgreesWithin(0, 1e200, 1e200, 1e200, -0.5, 0.5)
	if err != nil || ok {
		t.Fatalf("negative correlation at k=0.5: got %v, %v", ok, err)
	}
	ok, err = AgreesWithin(0, 1e200, 1e200, 1e200, -0.5, 1)
	if err != nil || !ok {
		t.Fatalf("negative correlation at k=1: got %v, %v", ok, err)
	}
}
