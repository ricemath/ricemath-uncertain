package uncertain

import "math"

// CombineError describes an invalid input of the weighted-mean functions.
type CombineError uint8

// Error values match the Rust CombineError variants in declaration order.
const (
	ErrCombineEmpty CombineError = iota + 1
	ErrCombineDimensionMismatch
	ErrCombineNonFinite
	ErrCombineInvalidUncertainty
	ErrCombineNotPositiveDefinite
	ErrCombineWorkTooSmall
)

func (e CombineError) Error() string {
	switch e {
	case ErrCombineEmpty:
		return "no input"
	case ErrCombineDimensionMismatch:
		return "slice lengths do not match"
	case ErrCombineNonFinite:
		return "a value is not finite"
	case ErrCombineInvalidUncertainty:
		return "invalid standard deviation, correlation or factor"
	case ErrCombineNotPositiveDefinite:
		return "the covariance matrix is not positive definite"
	case ErrCombineWorkTooSmall:
		return "the work slice is too short"
	default:
		return "unknown combine error"
	}
}

// CombineResult holds the statistics of a weighted mean.
type CombineResult struct {
	Mean, UInternal, Chi2 float64
	Dof                   int
	BirgeRatio, UExternal float64
}

func combineCheckU(values, u []float64) error {
	if len(values) == 0 || len(u) == 0 {
		return ErrCombineEmpty
	}
	if len(values) != len(u) {
		return ErrCombineDimensionMismatch
	}
	for _, v := range values {
		if !isFinite(v) {
			return ErrCombineNonFinite
		}
	}
	for _, s := range u {
		if !isFinite(s) || !(s > 0) {
			return ErrCombineInvalidUncertainty
		}
	}
	return nil
}

func combineRatio(chi2 float64, dof int) float64 {
	if dof == 0 {
		return 1
	}
	return math.Sqrt(chi2 / float64(dof))
}

func combinePlain(values, u []float64, scaled bool) (CombineResult, error) {
	if err := combineCheckU(values, u); err != nil {
		return CombineResult{}, err
	}
	var sw, swx float64
	for i, x := range values {
		w := 1 / (u[i] * u[i])
		sw += w
		swx += w * x
	}
	mean := swx / sw
	var chi2 float64
	for i, x := range values {
		r := (x - mean) / u[i]
		chi2 += r * r
	}
	dof := len(values) - 1
	ui := 1 / math.Sqrt(sw)
	birge := combineRatio(chi2, dof)
	factor := birge
	if scaled {
		factor = math.Max(1, birge)
	}
	return CombineResult{mean, ui, chi2, dof, birge, ui * factor}, nil
}

// WeightedMean returns the inverse-variance mean of independent values.
func WeightedMean(values, uncertainties []float64) (CombineResult, error) {
	return combinePlain(values, uncertainties, false)
}

// WeightedMeanScaled is WeightedMean with UExternal scaled by max(1, Birge ratio).
func WeightedMeanScaled(values, uncertainties []float64) (CombineResult, error) {
	return combinePlain(values, uncertainties, true)
}

// WorkLenCorrelated returns the work length that WeightedMeanCorrelated needs.
func WorkLenCorrelated(n int) int { return n*n + 2*n }

func combineCholesky(a []float64, n int) bool {
	for i := 0; i < n; i++ {
		for j := 0; j <= i; j++ {
			s := a[i*n+j]
			for k := 0; k < j; k++ {
				s -= a[i*n+k] * a[j*n+k]
			}
			if i == j {
				if !(s > 0 && isFinite(s)) {
					return false
				}
				a[i*n+i] = math.Sqrt(s)
			} else {
				a[i*n+j] = s / a[j*n+j]
			}
		}
	}
	return true
}

func combineCholSolve(l []float64, n int, v []float64) {
	for i := 0; i < n; i++ {
		s := v[i]
		for k := 0; k < i; k++ {
			s -= l[i*n+k] * v[k]
		}
		v[i] = s / l[i*n+i]
	}
	for i := n - 1; i >= 0; i-- {
		s := v[i]
		for k := i + 1; k < n; k++ {
			s -= l[k*n+i] * v[k]
		}
		v[i] = s / l[i*n+i]
	}
}

func combineCheckCorrelated(values, covariance, work []float64) error {
	n := len(values)
	if n == 0 {
		return ErrCombineEmpty
	}
	if len(covariance) != n*n {
		return ErrCombineDimensionMismatch
	}
	if len(work) < WorkLenCorrelated(n) {
		return ErrCombineWorkTooSmall
	}
	for _, v := range values {
		if !isFinite(v) {
			return ErrCombineNonFinite
		}
	}
	for _, v := range covariance {
		if !isFinite(v) {
			return ErrCombineNonFinite
		}
	}
	return nil
}

func combineCorrelated(values, covariance, work []float64) (CombineResult, error) {
	if err := combineCheckCorrelated(values, covariance, work); err != nil {
		return CombineResult{}, err
	}
	n := len(values)
	l := work[:n*n]
	z := work[n*n : n*n+n]
	y := work[n*n+n : n*n+2*n]
	copy(l, covariance)
	if !combineCholesky(l, n) {
		return CombineResult{}, ErrCombineNotPositiveDefinite
	}
	for i := range y {
		y[i] = 1
	}
	combineCholSolve(l, n, y)
	copy(z, values)
	combineCholSolve(l, n, z)
	var sy, sz float64
	for _, v := range y {
		sy += v
	}
	for _, v := range z {
		sz += v
	}
	mean := sz / sy
	for i := range z {
		z[i] = values[i] - mean
	}
	var chi2 float64
	for i := 0; i < n; i++ {
		s := z[i]
		for k := 0; k < i; k++ {
			s -= l[i*n+k] * z[k]
		}
		z[i] = s / l[i*n+i]
		chi2 += z[i] * z[i]
	}
	dof := n - 1
	u := 1 / math.Sqrt(sy)
	birge := combineRatio(chi2, dof)
	return CombineResult{mean, u, chi2, dof, birge, u * birge}, nil
}

// WeightedMeanCorrelated returns the generalised least-squares mean for a row-major covariance.
// The work slice needs WorkLenCorrelated(len(values)) entries.
func WeightedMeanCorrelated(values, covariance, work []float64) (CombineResult, error) {
	return combineCorrelated(values, covariance, work)
}

// WeightsOfMean returns the normalised inverse-variance weights.
func WeightsOfMean(uncertainties []float64) ([]float64, error) {
	if len(uncertainties) == 0 {
		return nil, ErrCombineEmpty
	}
	for _, s := range uncertainties {
		if !isFinite(s) || !(s > 0) {
			return nil, ErrCombineInvalidUncertainty
		}
	}
	out := make([]float64, len(uncertainties))
	var sw float64
	for i, s := range uncertainties {
		out[i] = 1 / (s * s)
		sw += out[i]
	}
	for i := range out {
		out[i] /= sw
	}
	return out, nil
}

// AgreesWithin reports whether |a-b| is at most k standard deviations of the difference.
func AgreesWithin(a, ua, b, ub, correlation, k float64) (bool, error) {
	if !isFinite(a) || !isFinite(b) {
		return false, ErrCombineNonFinite
	}
	// Zero deviations are rejected here, so that overflow case cannot reach this sum.
	badU := func(u float64) bool { return !(isFinite(u) && u > 0) }
	if badU(ua) || badU(ub) || !(isFinite(correlation) && correlation >= -1 && correlation <= 1) || !(isFinite(k) && k >= 0) {
		return false, ErrCombineInvalidUncertainty
	}
	v := ua*ua + ub*ub - 2*correlation*ua*ub
	sd := math.Sqrt(math.Max(v, 0))
	if !isFinite(v) {
		// The plain sum overflowed (Inf or Inf-Inf); rescale it instead of clamping NaN to 0.
		var ok bool
		if sd, ok = scaledQuadraticSD([]float64{ua, -ub}, []float64{1, correlation, correlation, 1}); !ok {
			return false, ErrCombineNonFinite
		}
	}
	return math.Abs(a-b) <= k*sd, nil
}

// scaledQuadraticSD returns sqrt(sum_ij g_i g_j w_ij) for a sum that overflowed.
// g holds slope times deviation per input, w the n by n row-major weights. Terms with a zero
// g or a zero weight add nothing. The sum uses g_i/m with m the largest |g_i|, times m.
// ok is false when an entry or the rescaled sum is not finite.
func scaledQuadraticSD(g, w []float64) (float64, bool) {
	n := len(g)
	m := 0.0
	for _, gi := range g {
		a := math.Abs(gi)
		if !isFinite(a) {
			return 0, false
		}
		if a > m {
			m = a
		}
	}
	if m == 0 {
		return 0, true
	}
	sum := 0.0
	for i := 0; i < n; i++ {
		for j := 0; j < n; j++ {
			if i*n+j >= len(w) {
				return 0, false
			}
			wij := w[i*n+j]
			if g[i] == 0 || g[j] == 0 || wij == 0 {
				continue
			}
			sum += (g[i] / m) * (g[j] / m) * wij
		}
	}
	if !isFinite(sum) {
		return 0, false
	}
	return m * math.Sqrt(math.Max(sum, 0)), true
}

// WeightedMeanOf combines values of this package, keeping their correlation with the inputs.
func WeightedMeanOf(values []Uncertain) (Uncertain, CombineResult, error) {
	n := len(values)
	if n == 0 {
		return Uncertain{}, CombineResult{}, ErrCombineEmpty
	}
	cov := CovarianceMatrix(values)
	flat := make([]float64, 0, n*n)
	for _, row := range cov {
		flat = append(flat, row...)
	}
	x := make([]float64, n)
	for i, v := range values {
		x[i] = v.Nominal()
	}
	work := make([]float64, WorkLenCorrelated(n))
	res, err := combineCorrelated(x, flat, work)
	if err != nil {
		return Uncertain{}, CombineResult{}, err
	}
	y := work[n*n+n : n*n+2*n]
	var sy float64
	for _, v := range y {
		sy += v
	}
	mean := values[0].MulFloat(y[0] / sy)
	for i := 1; i < n; i++ {
		mean = mean.Add(values[i].MulFloat(y[i] / sy))
	}
	return mean, res, nil
}
