package uncertain

import (
	"errors"
	"math"
	"reflect"
	"testing"
)

func roundTrip(t *testing.T, cov [][]float64) {
	t.Helper()
	nominals := make([]float64, len(cov))
	scale := 0.0
	for i, row := range cov {
		nominals[i] = float64(i)
		for _, v := range row {
			scale = math.Max(scale, math.Abs(v))
		}
	}
	values, err := CorrelatedValues(nominals, cov)
	if err != nil {
		t.Fatal(err)
	}
	actual := CovarianceMatrix(values)
	tolerance := specNumber(t, "relative tolerance ") * scale
	for i, row := range cov {
		if i >= len(values) || i >= len(actual) {
			t.Fatal("covariance matrix dimension changed")
			return
		}
		if values[i].Nominal() != nominals[i] {
			t.Fatal("nominal changed")
		}
		for j, expected := range row {
			if j >= len(actual[i]) {
				t.Fatal("covariance row dimension changed")
				return
			}
			if math.Abs(actual[i][j]-expected) > tolerance {
				t.Fatalf("entry %d,%d: %v != %v", i, j, actual[i][j], expected)
			}
		}
	}
}

func TestCorrelatedMatrixCases(t *testing.T) {
	roundTrip(t, nil)
	roundTrip(t, [][]float64{{0}})
	roundTrip(t, [][]float64{{4}})
	for _, s := range []float64{1, 1e-200, 1e200} {
		roundTrip(t, [][]float64{{4 * s, 2 * s}, {2 * s, 9 * s}})
		roundTrip(t, [][]float64{{4 * s, -2 * s}, {-2 * s, s}})
		roundTrip(t, [][]float64{{0, 0}, {0, s}})
	}
	rows := [][]float64{{2, 0, 0}, {1, 3, 0}, {-1, 2, 4}}
	gram := make([][]float64, len(rows))
	for i, a := range rows {
		gram[i] = make([]float64, len(rows))
		for j, b := range rows {
			for k := range a {
				gram[i][j] = float64(a[k]*b[k]) + gram[i][j]
			}
		}
	}
	roundTrip(t, gram)
}

func TestCorrelatedInvalidInputs(t *testing.T) {
	for _, c := range []struct {
		cov [][]float64
		err error
	}{
		{nil, ErrDimensionMismatch},
		{[][]float64{{1}, {0}}, ErrDimensionMismatch},
		{[][]float64{{1, 0, 0}, {0, 1, 0}}, ErrDimensionMismatch},
		{[][]float64{{1, 1}, {0, 1}}, ErrNotSymmetric},
		{[][]float64{{-1, 0}, {0, 1}}, ErrNotPositiveSemidefinite},
		{[][]float64{{0, 1}, {1, 1}}, ErrNotPositiveSemidefinite},
		{[][]float64{{1, 2}, {2, 1}}, ErrNotPositiveSemidefinite},
		{[][]float64{{math.NaN(), 0}, {0, 1}}, ErrNonFiniteCovariance},
		{[][]float64{{1, 0}, {0, math.Inf(1)}}, ErrNonFiniteCovariance},
	} {
		_, err := CorrelatedValues([]float64{0, 0}, c.cov)
		if !errors.Is(err, c.err) {
			t.Fatalf("%v: got %v, want %v", c.cov, err, c.err)
		}
	}
}

func TestCholeskyRejectsNextValueOutsideTolerance(t *testing.T) {
	tol := specNumber(t, "checks use tolerance ")
	outside := math.Nextafter(tol, math.Inf(1))
	if _, err := cholesky([][]float64{{1, 0}, {0, -tol}}); err != nil {
		t.Fatal(err)
	}
	for _, c := range []struct {
		cov [][]float64
		err error
	}{
		{[][]float64{{1, 0}, {0, -outside}}, ErrNotPositiveSemidefinite},
		{[][]float64{{0, outside}, {outside, 1}}, ErrNotPositiveSemidefinite},
		{[][]float64{{0, 0}, {outside, 1}}, ErrNotSymmetric},
	} {
		if _, err := cholesky(c.cov); !errors.Is(err, c.err) {
			t.Fatalf("got %v, want %v", err, c.err)
		}
	}
}

func TestCholeskyZeroAndToleranceBoundaries(t *testing.T) {
	tol := specNumber(t, "checks use tolerance ")
	for _, c := range []struct{ cov, want [][]float64 }{
		{[][]float64{{4, 2, 0}, {2, 10, 0}, {0, 0, 0}}, [][]float64{{2, 0, 0}, {1, 3, 0}, {0, 0, 0}}},
		{[][]float64{{4, 0}, {0, -2 * tol}}, [][]float64{{2, 0}, {0, 0}}},
		{[][]float64{{0, 0}, {0, 0}}, [][]float64{{0, 0}, {0, 0}}},
		{[][]float64{{0, 0}, {tol, 1}}, [][]float64{{0, 0}, {0, 1}}},
		{[][]float64{{0, tol}, {tol, 1}}, [][]float64{{0, 0}, {0, 1}}},
	} {
		got, err := cholesky(c.cov)
		if err != nil || !reflect.DeepEqual(got, c.want) {
			t.Fatalf("factor %v, error %v; want %v", got, err, c.want)
		}
	}
	values, err := CorrelatedValues([]float64{1, 2, 3}, [][]float64{{0, 0, 0}, {0, 0, 0}, {0, 0, 0}})
	if err != nil || len(values) != 3 {
		t.Fatalf("zero matrix: %v", err)
	}
	for _, value := range values {
		if value.StdDev() != 0 || len(value.Derivatives()) != 0 {
			t.Fatal("zero factor entries retained")
		}
	}
}

func TestCorrelatedAveragingAndIsolation(t *testing.T) {
	tol := specNumber(t, "checks use tolerance ")
	cov := [][]float64{{1, 0.5}, {0.5 + tol, 4}}
	values, err := CorrelatedValues([]float64{2, 3}, cov)
	if err != nil {
		t.Fatal(err)
	}
	average := float64(0.5*cov[0][1]) + float64(0.5*cov[1][0])
	if Covariance(values[0], values[1]) != average || cov[0][1] != 0.5 || cov[1][0] != 0.5+tol {
		t.Fatal("accepted asymmetry was not averaged without mutation")
	}
	other, err := CorrelatedValues([]float64{2, 3}, cov)
	if err != nil || Covariance(values[0], other[0]) != 0 {
		t.Fatalf("separate calls share inputs: %v", err)
	}
	cov[0][0] = 0
	if values[0].StdDev() != 1 {
		t.Fatal("result aliases covariance storage")
	}
	empty, err := CorrelatedValues(nil, nil)
	if err != nil || empty == nil || len(empty) != 0 {
		t.Fatalf("empty construction: %v, %v", empty, err)
	}
}

func TestCholeskyValidationOrder(t *testing.T) {
	for _, c := range []struct {
		cov [][]float64
		err error
	}{
		{[][]float64{{math.Inf(1)}, {0, 1}}, ErrDimensionMismatch},
		{[][]float64{{-1, 1}, {0, math.Inf(-1)}}, ErrNonFiniteCovariance},
		{[][]float64{{-1, 1}, {0, 1}}, ErrNotSymmetric},
		{[][]float64{{math.SmallestNonzeroFloat64, 1e100}, {1e100, 1}}, ErrNotPositiveSemidefinite},
	} {
		if _, err := cholesky(c.cov); !errors.Is(err, c.err) {
			t.Fatalf("validation order: got %v, want %v", err, c.err)
		}
	}
}
