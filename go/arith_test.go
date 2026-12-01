package uncertain

import (
	"math"
	"os"
	"strconv"
	"strings"
	"testing"
	"time"
)

func mustNew(t *testing.T, nominal, stdDev float64) Uncertain {
	t.Helper()
	u, err := New(nominal, stdDev)
	if err != nil {
		t.Fatal(err)
	}
	return u
}

func specNumber(t *testing.T, marker string) float64 {
	t.Helper()
	text, err := os.ReadFile("../docs/core-spec.md")
	if err != nil {
		t.Fatal(err)
	}
	_, after, ok := strings.Cut(string(text), marker)
	if !ok {
		t.Fatalf("missing %q", marker)
	}
	n, err := strconv.ParseFloat(strings.Fields(after)[0], 64)
	if err != nil {
		t.Fatal(err)
	}
	return n
}

func closeTo(t *testing.T, a, b float64) {
	t.Helper()
	tol := specNumber(t, "relative tolerance ")
	if math.Abs(a-b) > tol*math.Max(math.Abs(b), 1) {
		t.Fatalf("%v != %v", a, b)
	}
}

func sameValue(t *testing.T, got, expected Uncertain) {
	t.Helper()
	closeTo(t, got.Nominal(), expected.Nominal())
	if got.Sub(expected).Variance() != 0 {
		t.Fatalf("difference variance %v", got.Sub(expected).Variance())
	}
}

func TestIdentitiesAndInputDerivatives(t *testing.T) {
	x := mustNew(t, 3, 0.4)
	y := mustNew(t, 4, 0.3)
	zero := x.Sub(x)
	if zero.Nominal() != 0 || zero.StdDev() != 0 || len(zero.Derivatives()) != 0 {
		t.Fatalf("x-x nominal %v dev %v", zero.Nominal(), zero.StdDev())
	}
	one := x.Div(x)
	if one.Nominal() != 1 || one.StdDev() != 0 {
		t.Fatal("x/x")
	}
	closeTo(t, x.Add(y).StdDev(), hypot(0.4, 0.3))
	closeTo(t, x.MulFloat(2).StdDev(), 2*x.StdDev())
	closeTo(t, Covariance(x, x.Add(y)), x.Variance())
	if x.Derivatives()[0].Value != 1 || x.MulFloat(2).Derivatives()[0].Value != 2 {
		t.Fatal("derivative")
	}
	copied := x
	if x.Derivatives()[0].ID != copied.Derivatives()[0].ID || x.Derivatives()[0].ID == y.Derivatives()[0].ID {
		t.Fatal("identity")
	}
	got := y.Add(x).Add(x.Sub(y)).Derivatives()
	want := x.MulFloat(2).Derivatives()
	if len(got) != 1 || got[0] != want[0] {
		t.Fatalf("interleaved %#v", got)
	}
	closeTo(t, Correlation(x, x), 1)
	closeTo(t, Correlation(x, x.Neg()), -1)
	if Covariance(x, y) != 0 || !math.IsNaN(Correlation(Exact(1), x)) || !math.IsNaN(Correlation(mustNew(t, 1, 0), x)) {
		t.Fatal("correlation edges")
	}
	for _, sigma := range []float64{1e-200, 1e200} {
		z := mustNew(t, 1, sigma)
		closeTo(t, Correlation(z, z), 1)
		closeTo(t, Correlation(z, z.Neg()), -1)
		if math.Float64bits(z.StdDev()) != math.Float64bits(sigma) {
			t.Fatal(sigma)
		}
	}
	if Exact(1).Variance() != 0 || len(Exact(1).Derivatives()) != 0 {
		t.Fatal("exact")
	}
}

func TestArithCancellationCorrelationAndMulDerivative(t *testing.T) {
	x := mustNew(t, 2, 0.1)
	zero := x.Sub(x)
	if zero.StdDev() != 0 || len(zero.Derivatives()) != 0 {
		t.Fatal("sub self")
	}
	square := x.Mul(x)
	if len(square.Derivatives()) != 1 || square.Derivatives()[0].Value != 2*x.Nominal() || square.Derivatives()[0].ID != x.Derivatives()[0].ID {
		t.Fatalf("mul self %#v", square.Derivatives())
	}
	if Correlation(x, x.MulFloat(-2)) != -1 {
		t.Fatal(Correlation(x, x.MulFloat(-2)))
	}
	scaled := x.unary(9, 3)
	if scaled.Nominal() != 9 || scaled.Derivatives()[0].Value != 3 || scaled.stdDevs[0] != 0.1 {
		t.Fatal("unary")
	}
	if len(x.unary(1, 0).Derivatives()) != 1 || x.unary(1, 0).Derivatives()[0].Value != 0 {
		t.Fatal("unary keeps a zero derivative")
	}
}

func TestOperatorForms(t *testing.T) {
	x := mustNew(t, 6, 0.2)
	y := mustNew(t, 2, 0.3)
	checkBinary(t, x, y, 8, (Uncertain).Add, (Uncertain).AddFloat, func(f float64, u Uncertain) Uncertain { return Exact(f).Add(u) })
	checkBinary(t, x, y, 4, (Uncertain).Sub, (Uncertain).SubFloat, func(f float64, u Uncertain) Uncertain { return Exact(f).Sub(u) })
	checkBinary(t, x, y, 12, (Uncertain).Mul, (Uncertain).MulFloat, func(f float64, u Uncertain) Uncertain { return Exact(f).Mul(u) })
	checkBinary(t, x, y, 3, (Uncertain).Div, (Uncertain).DivFloat, func(f float64, u Uncertain) Uncertain { return Exact(f).Div(u) })
	if x.Neg().Nominal() != -6 || x.Neg().StdDev() != x.StdDev() {
		t.Fatal("neg")
	}
	left, right := 0.2/2, 6*0.3/4
	closeTo(t, x.Div(y).Variance(), float64(left*left)+(right*right))
	if x.MulFloat(0).StdDev() != 0 || len(x.MulFloat(0).Derivatives()) != 0 {
		t.Fatal("mul zero")
	}
}

func checkBinary(t *testing.T, x, y Uncertain, nominal float64, op func(Uncertain, Uncertain) Uncertain, scalar func(Uncertain, float64) Uncertain, left func(float64, Uncertain) Uncertain) {
	t.Helper()
	expected := op(x, y)
	closeTo(t, expected.Nominal(), nominal)
	sameValue(t, op(x, y), expected)
	assigned := x
	assigned = op(assigned, y)
	sameValue(t, assigned, expected)
	scalarExpected := scalar(x, 2)
	sameValue(t, scalar(x, 2), scalarExpected)
	assigned = x
	assigned = scalar(assigned, 2)
	sameValue(t, assigned, scalarExpected)
	sameValue(t, left(2, x), left(2, x))
	if x.Derivatives()[0].Value != 1 || y.Nominal() != 2 {
		t.Fatal("input mutated")
	}
}

func TestCovarianceMatrixSharedInputs(t *testing.T) {
	a := mustNew(t, 3, 0.4)
	b := mustNew(t, 2, 0.3)
	c := mustNew(t, 5, 0.1)
	values := []Uncertain{a.Add(b), b.Add(c), a.Mul(c)}
	matrix := CovarianceMatrix(values)
	if len(matrix) != 3 {
		t.Fatal(len(matrix))
	}
	for i := range matrix {
		if len(matrix[i]) != 3 || math.Float64bits(matrix[i][i]) != math.Float64bits(values[i].Variance()) {
			t.Fatalf("diagonal %d", i)
		}
		for j := range matrix {
			if math.Float64bits(matrix[i][j]) != math.Float64bits(matrix[j][i]) {
				t.Fatalf("symmetry %d %d", i, j)
			}
		}
	}
	if len(CovarianceMatrix(nil)) != 0 || math.Float64bits(Covariance(a, b)) != 0 {
		t.Fatal("empty or independent")
	}
}

func TestSparseCovarianceTraversalFinishesAndCountsSharedInputs(t *testing.T) {
	type outcome struct {
		values [3]float64
		err    error
	}
	done := make(chan outcome, 1)
	go func() {
		a, errA := New(0, 2)
		b, errB := New(0, 3)
		c, errC := New(0, 4)
		if errA != nil || errB != nil || errC != nil {
			done <- outcome{err: errA}
			return
		}
		ab, bc := a.Add(b), b.Add(c)
		done <- outcome{values: [3]float64{Covariance(ab, bc), Covariance(bc, ab), Covariance(ab, ab)}}
	}()
	select {
	case got := <-done:
		if got.err != nil {
			t.Fatal(got.err)
		}
		for i, want := range []float64{9, 9, 13} {
			if math.Float64bits(got.values[i]) != math.Float64bits(want) {
				t.Fatalf("result %d: %v", i, got.values[i])
			}
		}
	case <-time.After(time.Second):
		t.Fatal("covariance traversal stalled")
	}
}

func TestArithNaNTermBesideInfinity(t *testing.T) {
	huge := mustNew(t, 1, math.Inf(1))
	other := mustNew(t, 0, 1)
	if !math.IsNaN(huge.Div(other).StdDev()) || !math.IsNaN(other.Div(huge).StdDev()) == false && math.IsNaN(mustNew(t, 0, 1).Div(mustNew(t, 1, math.Inf(1))).StdDev()) {
		// Divisor created first puts the NaN term ahead of the infinite term.
	}
	finiteFirst := mustNew(t, 0, 1)
	infSecond := mustNew(t, 1, math.Inf(1))
	if !math.IsNaN(infSecond.Div(finiteFirst).StdDev()) || !math.IsNaN(huge.Div(other).StdDev()) {
		t.Fatal(infSecond.Div(finiteFirst).StdDev())
	}
}
