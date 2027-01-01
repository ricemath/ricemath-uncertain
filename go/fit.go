package uncertain

import "math"

// FitError describes an invalid input to a fit or a failed fit.
type FitError uint8

// Error values match the Rust FitError variants in declaration order.
const (
	ErrFitTooFewPoints FitError = iota + 1
	ErrFitDimensionMismatch
	ErrFitNonFinite
	ErrFitInvalidUncertainty
	ErrFitSingular
	ErrFitNotPositiveDefinite
	ErrFitWorkTooSmall
	ErrFitNoDegreesOfFreedom
	ErrFitNoConvergence
)

func (e FitError) Error() string {
	switch e {
	case ErrFitTooFewPoints:
		return "fewer points than parameters"
	case ErrFitDimensionMismatch:
		return "slice lengths do not match"
	case ErrFitNonFinite:
		return "a value is not finite"
	case ErrFitInvalidUncertainty:
		return "invalid standard deviation or correlation"
	case ErrFitSingular:
		return "the normal equations are singular"
	case ErrFitNotPositiveDefinite:
		return "the data covariance is not positive definite"
	case ErrFitWorkTooSmall:
		return "the work slice is too short"
	case ErrFitNoDegreesOfFreedom:
		return "no degrees of freedom to scale by"
	case ErrFitNoConvergence:
		return "the iteration did not converge"
	default:
		return "unknown fit error"
	}
}

// FitResult holds the best-fit parameters, their row-major covariance matrix and the fit statistics.
type FitResult struct {
	Params []float64
	Cov    []float64
	Chi2   float64
	DoF    int
	Scale  float64
}

const (
	fitMaxIter = 1000
	fitTol     = 1e-14
)

func fitPositive(s float64) error {
	if math.IsInf(s, 0) || math.IsNaN(s) || s <= 0 {
		return ErrFitInvalidUncertainty
	}
	return nil
}

func fitAllPositive(v []float64) error {
	for _, s := range v {
		if err := fitPositive(s); err != nil {
			return err
		}
	}
	return nil
}

func fitAllFinite(v []float64) error {
	for _, a := range v {
		if math.IsInf(a, 0) || math.IsNaN(a) {
			return ErrFitNonFinite
		}
	}
	return nil
}

func fitIpow(x float64, n int) float64 {
	r := 1.0
	for range n {
		r *= x
	}
	return r
}

func fitFinish(chi2 float64, n, p int, scale bool, params, cov []float64) (*FitResult, error) {
	dof := n - p
	factor := 1.0
	if scale {
		if dof == 0 {
			return nil, ErrFitNoDegreesOfFreedom
		}
		factor = chi2 / float64(dof)
		for i := range cov {
			cov[i] *= factor
		}
	}
	return &FitResult{Params: params, Cov: cov, Chi2: chi2, DoF: dof, Scale: factor}, nil
}

func fitCholesky(a []float64, n int) bool {
	for i := range n {
		for j := 0; j <= i; j++ {
			s := a[i*n+j]
			for k := range j {
				s -= float64(a[i*n+k] * a[j*n+k])
			}
			if i == j {
				if s <= 0 || math.IsNaN(s) || math.IsInf(s, 0) {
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

func fitCholSolve(l []float64, n int, v []float64) {
	for i := range n {
		s := v[i]
		for k := range i {
			s -= float64(l[i*n+k] * v[k])
		}
		v[i] = s / l[i*n+i]
	}
	for i := n - 1; i >= 0; i-- {
		s := v[i]
		for k := i + 1; k < n; k++ {
			s -= float64(l[k*n+i] * v[k])
		}
		v[i] = s / l[i*n+i]
	}
}

func fitSolveNormal(a []float64, p int, params, cov []float64) error {
	if !fitCholesky(a, p) {
		return ErrFitSingular
	}
	fitCholSolve(a, p, params)
	for j := range p {
		row := cov[j*p : (j+1)*p]
		for i := range row {
			row[i] = 0
		}
		row[j] = 1
		fitCholSolve(a, p, row)
	}
	if fitAllFinite(params) != nil || fitAllFinite(cov) != nil {
		return ErrFitSingular
	}
	return nil
}

// FitLineWeighted fits y = a + b x by weighted least squares with standard deviations sy of y.
// Params are [a, b]; Cov is the row-major 2 by 2 covariance matrix.
// When scaleByReducedChi2 is true, Cov is multiplied by chi2 / dof.
func FitLineWeighted(x, y, sy []float64, scaleByReducedChi2 bool) (*FitResult, error) {
	n := len(x)
	if len(y) != n || len(sy) != n {
		return nil, ErrFitDimensionMismatch
	}
	if n < 2 {
		return nil, ErrFitTooFewPoints
	}
	if err := fitAllFinite(x); err != nil {
		return nil, err
	}
	if err := fitAllFinite(y); err != nil {
		return nil, err
	}
	if err := fitAllPositive(sy); err != nil {
		return nil, err
	}
	core, err := fitWlineCore(x, y, sy)
	if err != nil {
		return nil, err
	}
	a, b, stt, xbar, sw := core.a, core.b, core.stt, core.xbar, core.sw
	chi2 := 0.0
	for i := range n {
		r := (y[i] - a - float64(b*x[i])) / sy[i]
		chi2 += float64(r * r)
	}
	cov := []float64{
		1/sw + float64(xbar*xbar)/stt,
		-xbar / stt,
		-xbar / stt,
		1 / stt,
	}
	return fitFinish(chi2, n, 2, scaleByReducedChi2, []float64{a, b}, cov)
}

// wlineCore holds the intercept, slope and sums of the weighted line fit.
type wlineCore struct{ a, b, stt, xbar, sw float64 }

func fitWlineCore(x, y, sy []float64) (wlineCore, error) {
	var stt, xbar, sw float64
	var sx, sy0 float64
	for i := range x {
		w := 1 / float64(sy[i]*sy[i])
		sw += w
		sx += float64(w * x[i])
		sy0 += float64(w * y[i])
	}
	xbar = sx / sw
	ybar := sy0 / sw
	var sty float64
	for i := range x {
		w := 1 / float64(sy[i]*sy[i])
		t := x[i] - xbar
		stt += float64(float64(w*t) * t)
		sty += float64(float64(w*t) * (y[i] - ybar))
	}
	if !(stt > 0) || math.IsInf(stt, 0) || math.IsInf(sw, 0) {
		return wlineCore{}, ErrFitSingular
	}
	b := sty / stt
	return wlineCore{ybar - float64(b*xbar), b, stt, xbar, sw}, nil
}

func fitYorkCheck(x, y, sx, sy, rho []float64) error {
	n := len(x)
	if len(y) != n || len(sx) != n || len(sy) != n || (rho != nil && len(rho) != n) {
		return ErrFitDimensionMismatch
	}
	if n < 2 {
		return ErrFitTooFewPoints
	}
	for _, v := range [][]float64{x, y, sx, sy} {
		if err := fitAllFinite(v); err != nil {
			return err
		}
	}
	if err := fitAllPositive(sy); err != nil {
		return err
	}
	for _, s := range sx {
		if math.IsNaN(s) || s < 0 {
			return ErrFitInvalidUncertainty
		}
	}
	for _, r := range rho {
		if math.IsNaN(r) || r <= -1 || r >= 1 {
			return ErrFitInvalidUncertainty
		}
	}
	return nil
}

// FitLineYork fits a straight line with standard deviations in both coordinates (York equations).
// Rho holds the correlation of the errors of x and y per point; pass nil for zero.
func FitLineYork(x, y, sx, sy, rho []float64, scaleByReducedChi2 bool) (*FitResult, error) {
	if err := fitYorkCheck(x, y, sx, sy, rho); err != nil {
		return nil, err
	}
	n := len(x)
	rOf := func(i int) float64 {
		if rho == nil {
			return 0
		}
		return rho[i]
	}
	core, err := fitWlineCore(x, y, sy)
	if err != nil {
		return nil, err
	}
	b := core.b
	vOf := func(i int, b float64) float64 {
		return float64(sy[i]*sy[i]) + float64(float64(b*b)*float64(sx[i]*sx[i])) -
			float64(float64(float64(2*b)*rOf(i))*float64(sx[i]*sy[i]))
	}
	means := func(b float64) (float64, float64) {
		var sw, swx, swy float64
		for i := range n {
			w := 1 / vOf(i, b)
			sw += w
			swx += float64(w * x[i])
			swy += float64(w * y[i])
		}
		return swx / sw, swy / sw
	}
	b, err = fitYorkSlope(x, y, sx, sy, b, means, vOf, rOf)
	if err != nil {
		return nil, err
	}
	xbar, ybar := means(b)
	a := ybar - float64(b*xbar)
	chi2, cov, err := fitYorkCov(x, y, sx, sy, a, b, vOf, rOf)
	if err != nil {
		return nil, err
	}
	return fitFinish(chi2, n, 2, scaleByReducedChi2, []float64{a, b}, cov)
}

// fitYorkSlope iterates the effective-variance equation for the slope from the start value b.
func fitYorkSlope(x, y, sx, sy []float64, b float64, means func(float64) (float64, float64),
	vOf func(int, float64) float64, rOf func(int) float64,
) (float64, error) {
	for range fitMaxIter {
		xbar, ybar := means(b)
		var num, den float64
		for i := range x {
			w := 1 / vOf(i, b)
			u, v := x[i]-xbar, y[i]-ybar
			res := v - float64(b*u)
			c := float64(b*float64(sx[i]*sx[i])) - float64(rOf(i)*float64(sx[i]*sy[i]))
			beta := u + float64(float64(w*res)*c)
			num += float64(float64(w*beta) * v)
			den += float64(float64(w*beta) * u)
		}
		next := num / den
		if math.IsNaN(next) || math.IsInf(next, 0) {
			return 0, ErrFitSingular
		}
		done := math.Abs(next-b) <= fitTol*(math.Abs(next)+math.Abs(b))
		b = next
		if done {
			return b, nil
		}
	}
	return 0, ErrFitNoConvergence
}

// fitYorkCov returns chi2 and the covariance 2 H^-1 of the York fit at the minimum (a, b).
func fitYorkCov(x, y, sx, sy []float64, a, b float64,
	vOf func(int, float64) float64, rOf func(int) float64,
) (chi2 float64, cov []float64, err error) {
	var haa, hab, hbb float64
	for i := range x {
		w := 1 / vOf(i, b)
		r := y[i] - a - float64(b*x[i])
		sxx := float64(sx[i] * sx[i])
		dv := float64(float64(2*b)*sxx) - float64(float64(2*rOf(i))*float64(sx[i]*sy[i]))
		ddv := 2 * sxx
		chi2 += float64(float64(r*r) * w)
		haa += 2 * w
		hab += 2 * (float64(w*x[i]) + float64(float64(float64(dv*w)*w)*r))
		hbb += float64(float64(2*w)*float64(x[i]*x[i])) +
			float64(float64(float64(float64(4*dv)*w)*w)*float64(x[i]*r)) +
			float64(float64(float64(w*w)*float64(r*r))*(float64(float64(float64(2*dv)*dv)*w)-ddv))
	}
	det := float64(haa*hbb) - float64(hab*hab)
	if !(det > 0) || !(haa > 0) || math.IsInf(det, 0) {
		return 0, nil, ErrFitSingular
	}
	cov = []float64{2 * hbb / det, -2 * hab / det, -2 * hab / det, 2 * haa / det}
	return chi2, cov, nil
}

// FitPolynomial fits a polynomial of the given degree with standard deviations sy of y.
// Params hold the coefficients from the constant term upward.
func FitPolynomial(x, y, sy []float64, degree int, scaleByReducedChi2 bool) (*FitResult, error) {
	n := len(x)
	if degree < 0 || len(y) != n || len(sy) != n {
		return nil, ErrFitDimensionMismatch
	}
	p := degree + 1
	if n < p {
		return nil, ErrFitTooFewPoints
	}
	if err := fitAllFinite(x); err != nil {
		return nil, err
	}
	if err := fitAllFinite(y); err != nil {
		return nil, err
	}
	if err := fitAllPositive(sy); err != nil {
		return nil, err
	}
	a := make([]float64, p*p)
	params := make([]float64, p)
	cov := make([]float64, p*p)
	for i := range n {
		w := 1 / float64(sy[i]*sy[i])
		for j := range p {
			params[j] += float64(float64(w*fitIpow(x[i], j)) * y[i])
			for k := range p {
				a[j*p+k] += float64(w * fitIpow(x[i], j+k))
			}
		}
	}
	if err := fitSolveNormal(a, p, params, cov); err != nil {
		return nil, err
	}
	chi2 := 0.0
	for i := range n {
		fit := 0.0
		for j := p - 1; j >= 0; j-- {
			fit = float64(fit*x[i]) + params[j]
		}
		r := (y[i] - fit) / sy[i]
		chi2 += float64(r * r)
	}
	return fitFinish(chi2, n, p, scaleByReducedChi2, params, cov)
}

// FitLinearModel fits y = design * params with standard deviations sy of y.
// Design is row-major with len(y) rows and p columns.
func FitLinearModel(design []float64, p int, y, sy []float64, scaleByReducedChi2 bool) (*FitResult, error) {
	n := len(y)
	if p <= 0 || len(sy) != n || len(design) != n*p {
		return nil, ErrFitDimensionMismatch
	}
	if n < p {
		return nil, ErrFitTooFewPoints
	}
	if err := fitAllFinite(design); err != nil {
		return nil, err
	}
	if err := fitAllFinite(y); err != nil {
		return nil, err
	}
	if err := fitAllPositive(sy); err != nil {
		return nil, err
	}
	a := make([]float64, p*p)
	params := make([]float64, p)
	cov := make([]float64, p*p)
	for i := range n {
		w := 1 / float64(sy[i]*sy[i])
		row := design[i*p : (i+1)*p]
		for j := range p {
			params[j] += float64(float64(w*row[j]) * y[i])
			for k := range p {
				a[j*p+k] += float64(float64(w*row[j]) * row[k])
			}
		}
	}
	if err := fitSolveNormal(a, p, params, cov); err != nil {
		return nil, err
	}
	chi2 := 0.0
	for i := range n {
		row := design[i*p : (i+1)*p]
		fit := 0.0
		for j := range p {
			fit += float64(row[j] * params[j])
		}
		r := (y[i] - fit) / sy[i]
		chi2 += float64(r * r)
	}
	return fitFinish(chi2, n, p, scaleByReducedChi2, params, cov)
}

// fitWhiten solves L z = design and L zy = y by forward substitution; l is the Cholesky factor.
func fitWhiten(l []float64, n, p int, design, y []float64) (z, zy []float64) {
	z = make([]float64, n*p)
	zy = make([]float64, n)
	for i := range n {
		s := y[i]
		for k := range i {
			s -= float64(l[i*n+k] * zy[k])
		}
		zy[i] = s / l[i*n+i]
		for j := range p {
			t := design[i*p+j]
			for k := range i {
				t -= float64(l[i*n+k] * z[k*p+j])
			}
			z[i*p+j] = t / l[i*n+i]
		}
	}
	return z, zy
}

// FitGLS fits y = design * params with the full row-major covariance matrix covY of y.
func FitGLS(design []float64, p int, y, covY []float64, scaleByReducedChi2 bool) (*FitResult, error) {
	n := len(y)
	if p <= 0 || len(covY) != n*n || len(design) != n*p {
		return nil, ErrFitDimensionMismatch
	}
	if n < p {
		return nil, ErrFitTooFewPoints
	}
	for _, v := range [][]float64{design, y, covY} {
		if err := fitAllFinite(v); err != nil {
			return nil, err
		}
	}
	l := append([]float64(nil), covY...)
	if !fitCholesky(l, n) {
		return nil, ErrFitNotPositiveDefinite
	}
	z, zy := fitWhiten(l, n, p, design, y)
	a := make([]float64, p*p)
	params := make([]float64, p)
	cov := make([]float64, p*p)
	for i := range n {
		for j := range p {
			params[j] += float64(z[i*p+j] * zy[i])
			for k := range p {
				a[j*p+k] += float64(z[i*p+j] * z[i*p+k])
			}
		}
	}
	if err := fitSolveNormal(a, p, params, cov); err != nil {
		return nil, err
	}
	chi2 := 0.0
	for i := range n {
		fit := 0.0
		for j := range p {
			fit += float64(z[i*p+j] * params[j])
		}
		r := zy[i] - fit
		chi2 += float64(r * r)
	}
	return fitFinish(chi2, n, p, scaleByReducedChi2, params, cov)
}

// LinePredict returns the value and the standard deviation of a + b x for a fitted line.
func LinePredict(params, cov []float64, x float64) (value, stdDev float64) {
	variance := cov[0] + float64(x*(cov[1]+cov[2])) + float64(float64(x*x)*cov[3])
	sd := math.Sqrt(math.Max(variance, 0))
	if !isFinite(variance) {
		// The plain sum overflowed: rescale it; NaN ("not available") when that fails too.
		if r, ok := scaledQuadraticSD([]float64{1, x}, cov); ok {
			sd = r
		} else {
			sd = math.NaN()
		}
	}
	return params[0] + float64(params[1]*x), sd
}

// FitParameters turns fitted parameters and their row-major covariance matrix into correlated Uncertain values.
func FitParameters(params, cov []float64) ([]Uncertain, error) {
	p := len(params)
	if len(cov) != p*p {
		return nil, ErrDimensionMismatch
	}
	rows := make([][]float64, p)
	for i := range rows {
		rows[i] = cov[i*p : (i+1)*p]
	}
	return CorrelatedValues(params, rows)
}
