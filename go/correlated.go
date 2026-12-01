package uncertain

import "math"

// CorrelatedValues constructs values with the supplied covariance matrix.
// Symmetry and residual checks use 1e-12 times the largest absolute entry.
// Singular and empty matrices are valid; zero factor entries are discarded.
func CorrelatedValues(nominals []float64, cov [][]float64) ([]Uncertain, error) {
	n := len(nominals)
	if len(cov) != n {
		return nil, ErrDimensionMismatch
	}
	lower, err := cholesky(cov)
	if err != nil {
		return nil, err
	}
	bases := make([]Uncertain, n)
	for i := range bases {
		bases[i], err = New(0, 1)
		if err != nil {
			return nil, err
		}
	}
	values := make([]Uncertain, n)
	for i, nominal := range nominals {
		values[i] = Exact(nominal)
		for j := 0; j <= i; j++ {
			if lower[i][j] != 0 {
				values[i].derivatives = append(values[i].derivatives, Derivative{ID: bases[j].derivatives[0].ID, Value: lower[i][j]})
				values[i].stdDevs = append(values[i].stdDevs, 1)
			}
		}
	}
	return values, nil
}

func cholesky(cov [][]float64) ([][]float64, error) {
	n := len(cov)
	for _, row := range cov {
		if len(row) != n {
			return nil, ErrDimensionMismatch
		}
	}
	scale := 0.0
	for _, row := range cov {
		for _, value := range row {
			if !isFinite(value) {
				return nil, ErrNonFiniteCovariance
			}
			scale = math.Max(scale, math.Abs(value))
		}
	}
	tolerance := 1e-12 * scale
	if err := checkSymmetry(cov, tolerance); err != nil {
		return nil, err
	}
	lower := make([][]float64, n)
	for i := range lower {
		lower[i] = make([]float64, n)
		for j := 0; j <= i; j++ {
			residual := cov[i][i]
			if i != j {
				residual = float64(0.5*cov[i][j]) + float64(0.5*cov[j][i])
			}
			for k := 0; k < j; k++ {
				residual -= float64(lower[i][k] * lower[j][k])
			}
			if !isFinite(residual) {
				return nil, ErrNotPositiveSemidefinite
			}
			switch {
			case i == j:
				if residual < -tolerance {
					return nil, ErrNotPositiveSemidefinite
				}
				lower[i][j] = math.Sqrt(math.Max(residual, 0))
			case lower[j][j] == 0:
				if math.Abs(residual) > tolerance {
					return nil, ErrNotPositiveSemidefinite
				}
			default:
				lower[i][j] = residual / lower[j][j]
				if !isFinite(lower[i][j]) {
					return nil, ErrNotPositiveSemidefinite
				}
			}
		}
	}
	return lower, nil
}

func isFinite(value float64) bool { return !math.IsNaN(value) && !math.IsInf(value, 0) }

func checkSymmetry(cov [][]float64, tolerance float64) error {
	for i, row := range cov {
		for j, other := range cov {
			if j >= i {
				break
			}
			if j >= len(row) || i >= len(other) {
				return ErrDimensionMismatch
			}
			if math.Abs(row[j]-other[i]) > tolerance {
				return ErrNotSymmetric
			}
		}
	}
	return nil
}
