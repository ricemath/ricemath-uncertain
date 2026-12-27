package uncertain

import "math"

// BcesLine selects the BCES line. Rust: line_scatter::BcesLine.
type BcesLine uint8

// The BCES lines, in the order of the Rust enum.
const (
	// BcesYOnX is the regression of y on x.
	BcesYOnX BcesLine = iota
	// BcesXOnY is the regression of x on y, written as a slope in the (x, y) plane.
	BcesXOnY
	// BcesBisector is the bisector of the two regressions.
	BcesBisector
	// BcesOrthogonal is the orthogonal regression. It changes with the scale of the axes.
	BcesOrthogonal
)

// BcesStats holds the extra results of FitLineBces. Rust: line_scatter::BcesStats.
type BcesStats struct {
	MeanX, MeanY      float64
	IntrinsicVariance float64
}

// LineScatterFit is the result of a fit for the intrinsic scatter in y. Rust: LineScatterFit.
type LineScatterFit struct {
	IntrinsicSD float64
	Chi2        float64
	DoF         int
}

// LineScatterMlFit is the result of FitLineScatterMl. Rust: LineScatterMlFit.
// HasVarianceSD is false when IntrinsicVarianceSD is absent (the variance is 0).
type LineScatterMlFit struct {
	IntrinsicSD         float64
	IntrinsicVariance   float64
	IntrinsicVarianceSD float64
	HasVarianceSD       bool
	LnLikelihood        float64
}

func lsCheck(x, y, sx, sy, rho []float64, minPoints int, syMayBeZero bool) error {
	if !syMayBeZero {
		if err := fitYorkCheck(x, y, sx, sy, rho); err != nil {
			return err
		}
		if len(x) < minPoints {
			return ErrFitTooFewPoints
		}
		return nil
	}
	n := len(x)
	if len(y) != n || len(sx) != n || len(sy) != n || (rho != nil && len(rho) != n) {
		return ErrFitDimensionMismatch
	}
	if n < minPoints {
		return ErrFitTooFewPoints
	}
	for _, v := range [][]float64{x, y, sx, sy} {
		if err := fitAllFinite(v); err != nil {
			return err
		}
	}
	for _, v := range [][]float64{sx, sy} {
		for _, s := range v {
			if math.IsNaN(s) || s < 0 {
				return ErrFitInvalidUncertainty
			}
		}
	}
	for _, r := range rho {
		if !(r > -1 && r < 1) {
			return ErrFitInvalidUncertainty
		}
	}
	return nil
}

func lsCOf(rho, sx, sy []float64, i int) float64 {
	if rho == nil {
		return 0
	}
	return float64(float64(rho[i]*sx[i]) * sy[i])
}

func lsSlopeBisector(b1, b2 float64) float64 {
	root := math.Sqrt(float64((1 + float64(b1*b1)) * (1 + float64(b2*b2))))
	if float64(b1*b2) < 1 {
		return (b1 + b2) / (1 - float64(b1*b2) + root)
	}
	return (float64(b1*b2) - 1 + root) / (b1 + b2)
}

func lsSlopeOrthogonal(b1, b2 float64) float64 {
	d := b2 - 1/b1
	g := -1.0
	if b1 > 0 {
		g = 1.0
	}
	root := math.Sqrt(4 + float64(d*d))
	if float64(d*g) < 0 {
		return float64(2*g) / (root - float64(g*d))
	}
	return (d + float64(g*root)) / 2
}

// lsBcesMoments returns the means and the bias-corrected second moments of the BCES fit.
func lsBcesMoments(x, y, sx, sy []float64, cOf func(int) float64) (m1, m2, s11, s22, s12 float64) {
	nf := float64(len(x))
	var sum1, sum2 float64
	for i := range x {
		sum1 += x[i]
		sum2 += y[i]
	}
	m1, m2 = sum1/nf, sum2/nf
	for i := range x {
		u, v := x[i]-m1, y[i]-m2
		s11 += float64(u*u) - float64(sx[i]*sx[i])
		s22 += float64(v*v) - float64(sy[i]*sy[i])
		s12 += float64(u*v) - cOf(i)
	}
	return m1, m2, s11, s22, s12
}

// lsBcesSlopes returns the two base slopes b1 (y on x) and b2 (x on y) of the BCES fit.
func lsBcesSlopes(line BcesLine, s11, s22, s12 float64) (b1, b2 float64, err error) {
	need1 := line != BcesXOnY
	need2 := line != BcesYOnX
	if (need1 && (math.IsNaN(s11) || s11 <= 0)) || (need2 && (math.IsNaN(s22) || s22 <= 0)) ||
		(need2 && s12 == 0) {
		return 0, 0, ErrFitSingular
	}
	if need1 {
		b1 = s12 / s11
	}
	if need2 {
		b2 = s22 / s12
	}
	if math.IsNaN(b1) || math.IsInf(b1, 0) || math.IsNaN(b2) || math.IsInf(b2, 0) ||
		(line == BcesOrthogonal && b1 == 0) {
		return 0, 0, ErrFitSingular
	}
	return b1, b2, nil
}

// lsBcesCombine returns the slope b of the chosen estimator and the weights w1, w2 of the two base slopes.
func lsBcesCombine(line BcesLine, b1, b2 float64) (b, w1, w2 float64) {
	switch line {
	case BcesYOnX:
		return b1, 1, 0
	case BcesXOnY:
		return b2, 0, 1
	case BcesBisector:
		b3 := lsSlopeBisector(b1, b2)
		q := float64(b1+b2) * math.Sqrt(float64((1+float64(b1*b1))*(1+float64(b2*b2))))
		return b3, float64((1+float64(b2*b2))*b3) / q, float64((1+float64(b1*b1))*b3) / q
	case BcesOrthogonal:
		b4 := lsSlopeOrthogonal(b1, b2)
		d := b2 - 1/b1
		r := math.Sqrt(4 + float64(d*d))
		return b4, math.Abs(b4) / float64(float64(b1*b1)*r), math.Abs(b4) / r
	}
	return 0, 0, 0
}

// lsBcesCov returns the covariance [var a, cov ab, cov ab, var b] of the BCES fit.
func lsBcesCov(x, y, sx, sy []float64, cOf func(int) float64, m1, m2, b1, b2, b, w1, w2 float64, s11, s12 float64) []float64 {
	nf := float64(len(x))
	a1, a2 := m2-float64(b1*m1), m2-float64(b2*m1)
	d1, d2 := s11/nf, s12/nf
	xi := func(i int) float64 {
		u, v := x[i]-m1, y[i]-m2
		c := cOf(i)
		var t1, t2 float64
		if w1 != 0 {
			t1 = (float64(u*(y[i]-float64(b1*x[i])-a1)) + float64(b1*float64(sx[i]*sx[i])) - c) / d1
		}
		if w2 != 0 {
			t2 = (float64(v*(y[i]-float64(b2*x[i])-a2)) + float64(b2*c) - float64(sy[i]*sy[i])) / d2
		}
		return float64(w1*t1) + float64(w2*t2)
	}
	zeta := func(i int, xiI float64) float64 { return y[i] - float64(b*x[i]) - float64(m1*xiI) }
	var mx, mz float64
	for i := range x {
		k := xi(i)
		mx += k
		mz += zeta(i, k)
	}
	mx, mz = mx/nf, mz/nf
	var vxx, vzz, vxz float64
	for i := range x {
		k := xi(i)
		p, q := k-mx, zeta(i, k)-mz
		vxx += float64(p * p)
		vzz += float64(q * q)
		vxz += float64(p * q)
	}
	f := 1 / float64(nf*nf)
	return []float64{float64(vzz * f), float64(vxz * f), float64(vxz * f), float64(vxx * f)}
}

// lsBcesIntrinsic returns the intrinsic variance of the line (a, b).
func lsBcesIntrinsic(x, y, sx, sy []float64, cOf func(int) float64, a, b float64) float64 {
	nf := float64(len(x))
	var rss, known float64
	for i := range x {
		r := y[i] - a - float64(b*x[i])
		rss += float64(r * r)
		known += float64(sy[i]*sy[i]) + float64(float64(b*b)*float64(sx[i]*sx[i])) -
			float64(float64(2*b)*cOf(i))
	}
	return rss/nf - known/nf
}

// FitLineBces is the BCES line fit with errors in both variables (Akritas & Bershady 1996).
// It returns params [a, b] and cov [var a, cov ab, cov ab, var b]. Pass rho nil for no correlation.
// Rust: line_scatter::fit_line_bces.
func FitLineBces(x, y, sx, sy, rho []float64, line BcesLine) (params, cov []float64, stats BcesStats, err error) {
	if err := lsCheck(x, y, sx, sy, rho, 3, true); err != nil {
		return nil, nil, stats, err
	}
	cOf := func(i int) float64 { return lsCOf(rho, sx, sy, i) }
	m1, m2, s11, s22, s12 := lsBcesMoments(x, y, sx, sy, cOf)
	b1, b2, err := lsBcesSlopes(line, s11, s22, s12)
	if err != nil {
		return nil, nil, stats, err
	}
	b, w1, w2 := lsBcesCombine(line, b1, b2)
	a := m2 - float64(b*m1)
	cov = lsBcesCov(x, y, sx, sy, cOf, m1, m2, b1, b2, b, w1, w2, s11, s12)
	stats = BcesStats{MeanX: m1, MeanY: m2, IntrinsicVariance: lsBcesIntrinsic(x, y, sx, sy, cOf, a, b)}
	return []float64{a, b}, cov, stats, nil
}

func lsCheckLine(params []float64, intrinsicSD float64) error {
	if len(params) != 2 {
		return ErrFitDimensionMismatch
	}
	if math.IsNaN(params[0]) || math.IsInf(params[0], 0) || math.IsNaN(params[1]) || math.IsInf(params[1], 0) {
		return ErrFitNonFinite
	}
	if math.IsNaN(intrinsicSD) || math.IsInf(intrinsicSD, 0) || intrinsicSD < 0 {
		return ErrFitInvalidUncertainty
	}
	return nil
}

// LineChi2 returns the chi squared of the line params = [a, b] with intrinsic scatter intrinsicSD.
// Rust: line_scatter::line_chi2.
func LineChi2(x, y, sx, sy, rho, params []float64, intrinsicSD float64) (float64, error) {
	if err := lsCheck(x, y, sx, sy, rho, 2, false); err != nil {
		return 0, err
	}
	if err := lsCheckLine(params, intrinsicSD); err != nil {
		return 0, err
	}
	a, b, s := params[0], params[1], float64(intrinsicSD*intrinsicSD)
	var chi2 float64
	for i := range x {
		c := lsCOf(rho, sx, sy, i)
		v := float64(sy[i]*sy[i]) + float64(float64(b*b)*float64(sx[i]*sx[i])) - float64(float64(2*b)*c) + s
		r := y[i] - a - float64(b*x[i])
		chi2 += float64(r*r) / v
	}
	return chi2, nil
}

func lsLnLike(x, y, sx, sy, rho []float64, p [3]float64) float64 {
	var sum float64
	for i := range x {
		c := lsCOf(rho, sx, sy, i)
		v := float64(sy[i]*sy[i]) + float64(float64(p[1]*p[1])*float64(sx[i]*sx[i])) -
			float64(float64(2*p[1])*c) + p[2]
		r := y[i] - p[0] - float64(p[1]*x[i])
		sum += math.Log(float64(2*math.Pi)*v) + float64(r*r)/v
	}
	return -0.5 * sum
}

// LineLnLikelihood returns the natural logarithm of the likelihood
// -(1/2) sum (ln(2 pi V_i) + r_i^2 / V_i). Rust: line_scatter::line_ln_likelihood.
func LineLnLikelihood(x, y, sx, sy, rho, params []float64, intrinsicSD float64) (float64, error) {
	if err := lsCheck(x, y, sx, sy, rho, 2, false); err != nil {
		return 0, err
	}
	if err := lsCheckLine(params, intrinsicSD); err != nil {
		return 0, err
	}
	return lsLnLike(x, y, sx, sy, rho, [3]float64{params[0], params[1], float64(intrinsicSD * intrinsicSD)}), nil
}

// lsWlineCore is the weighted line with the variance s added to every sy^2.
func lsWlineCore(x, y, sy []float64, s float64) (b float64, err error) {
	var sw, sx, sy0 float64
	for i := range x {
		w := 1 / (float64(sy[i]*sy[i]) + s)
		sw += w
		sx += float64(w * x[i])
		sy0 += float64(w * y[i])
	}
	xbar, ybar := sx/sw, sy0/sw
	var stt, sty float64
	for i := range x {
		w := 1 / (float64(sy[i]*sy[i]) + s)
		t := x[i] - xbar
		stt += float64(float64(w*t) * t)
		sty += float64(float64(w*t) * (y[i] - ybar))
	}
	if !(stt > 0) || math.IsInf(stt, 0) || math.IsInf(sw, 0) {
		return 0, ErrFitSingular
	}
	return sty / stt, nil
}

// lsYorkCore is the York fit with the variance s added to every sy^2; it returns params, cov, chi2.
func lsYorkCore(x, y, sx, sy, rho []float64, s float64) (params, cov []float64, chi2 float64, err error) {
	n := len(x)
	rOf := func(i int) float64 {
		if rho == nil {
			return 0
		}
		return rho[i]
	}
	b, err := lsWlineCore(x, y, sy, s)
	if err != nil {
		return nil, nil, 0, err
	}
	vOf := func(i int, b float64) float64 {
		return float64(sy[i]*sy[i]) + s + float64(float64(b*b)*float64(sx[i]*sx[i])) -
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
		return nil, nil, 0, err
	}
	xbar, ybar := means(b)
	a := ybar - float64(b*xbar)
	chi2, cov, err = fitYorkCov(x, y, sx, sy, a, b, vOf, rOf)
	if err != nil {
		return nil, nil, 0, err
	}
	return []float64{a, b}, cov, chi2, nil
}

// FitLineScatter returns the intrinsic scatter in y for a reduced chi squared of 1
// (Tremaine et al. 2002, Section 2, approach (ii)). Rust: line_scatter::fit_line_scatter.
func FitLineScatter(x, y, sx, sy, rho []float64) (params, cov []float64, fit LineScatterFit, err error) {
	if err := lsCheck(x, y, sx, sy, rho, 3, false); err != nil {
		return nil, nil, fit, err
	}
	return LineScatterAtChi2(x, y, sx, sy, rho, float64(len(x)-2))
}

func lsResidualSumSquares(x, y []float64) (float64, error) {
	// Ordinary least squares: residual sum of squares.
	nf := float64(len(x))
	var sumx, sumy float64
	for i := range x {
		sumx += x[i]
		sumy += y[i]
	}
	xm, ym := sumx/nf, sumy/nf
	var sxx, sxy float64
	for i := range x {
		sxx += float64((x[i] - xm) * (x[i] - xm))
		sxy += float64((x[i] - xm) * (y[i] - ym))
	}
	if math.IsNaN(sxx) || sxx <= 0 {
		return 0, ErrFitSingular
	}
	bo := sxy / sxx
	var rss float64
	for i := range x {
		r := y[i] - ym - float64(bo*(x[i]-xm))
		rss += float64(r * r)
	}
	return rss, nil
}

// LineScatterAtChi2 returns the smallest scatter eps >= 0 for which the York fit has chi squared
// not above targetChi2. Rust: line_scatter::line_scatter_at_chi2.
func LineScatterAtChi2(x, y, sx, sy, rho []float64, targetChi2 float64) (params, cov []float64, fit LineScatterFit, err error) {
	err = lsCheck(x, y, sx, sy, rho, 3, false)
	if err != nil {
		return nil, nil, fit, err
	}
	if math.IsNaN(targetChi2) || math.IsInf(targetChi2, 0) || !(targetChi2 > 0) {
		return nil, nil, fit, ErrFitInvalidUncertainty
	}
	n := len(x)
	dof := n - 2
	params, cov, chi0, err := lsYorkCore(x, y, sx, sy, rho, 0)
	if err != nil {
		return nil, nil, fit, err
	}
	if chi0 <= targetChi2 {
		return params, cov, LineScatterFit{IntrinsicSD: 0, Chi2: chi0, DoF: dof}, nil
	}
	rss, err := lsResidualSumSquares(x, y)
	if err != nil {
		return nil, nil, fit, err
	}
	lo, hi := 0.0, rss/targetChi2
	relTol := 1e-15 // exact-ok: relative stop tolerance of the bisection
	for range 200 {
		if hi-lo <= float64(relTol*hi) {
			break
		}
		mid := (lo + hi) / 2
		_, _, m, e := lsYorkCore(x, y, sx, sy, rho, mid)
		if e != nil {
			return nil, nil, fit, e
		}
		if m <= targetChi2 {
			hi = mid
		} else {
			lo = mid
		}
	}
	params, cov, chi2, err := lsYorkCore(x, y, sx, sy, rho, hi)
	if err != nil {
		return nil, nil, fit, err
	}
	return params, cov, LineScatterFit{IntrinsicSD: math.Sqrt(hi), Chi2: chi2, DoF: dof}, nil
}

type lsMat [3][3]float64

// lsInvert inverts the leading k x k block by Gauss-Jordan elimination with pivoting.
func lsInvert(m *lsMat, k int) (lsMat, bool) {
	a := *m
	var inv lsMat
	for i := range k {
		inv[i][i] = 1
	}
	for c := range k {
		p := c
		for r := c + 1; r < k; r++ {
			if math.Abs(a[r][c]) > math.Abs(a[p][c]) {
				p = r
			}
		}
		if !(math.Abs(a[p][c]) > 0 && !math.IsInf(a[p][c], 0) && !math.IsNaN(a[p][c])) {
			return inv, false
		}
		a[c], a[p] = a[p], a[c]
		inv[c], inv[p] = inv[p], inv[c]
		d := a[c][c]
		for j := range k {
			a[c][j] /= d
			inv[c][j] /= d
		}
		for r := range k {
			if r != c {
				f := a[r][c]
				for j := range k {
					a[r][j] -= float64(f * a[c][j])
					inv[r][j] -= float64(f * inv[c][j])
				}
			}
		}
	}
	return inv, true
}

// lsMlProblem holds the data of the maximum-likelihood line fit, with x taken from its mean xm.
type lsMlProblem struct {
	x, y, sx, sy, rho []float64
	xm                float64
}

func (pr *lsMlProblem) cOf(i int) float64 { return lsCOf(pr.rho, pr.sx, pr.sy, i) }

func (pr *lsMlProblem) xc(i int) float64 { return pr.x[i] - pr.xm }

func (pr *lsMlProblem) vAt(q [3]float64, i int) float64 {
	return float64(pr.sy[i]*pr.sy[i]) + float64(float64(q[1]*q[1])*float64(pr.sx[i]*pr.sx[i])) -
		float64(float64(2*q[1])*pr.cOf(i)) + q[2]
}

func (pr *lsMlProblem) ll(q [3]float64) float64 {
	var sum float64
	for i := range pr.x {
		v := pr.vAt(q, i)
		r := pr.y[i] - q[0] - float64(q[1]*pr.xc(i))
		sum += math.Log(float64(2*math.Pi)*v) + float64(r*r)/v
	}
	return -0.5 * sum
}

// info adds the information matrix entries of point i at p to m.
func (pr *lsMlProblem) info(p [3]float64, m *lsMat, i int) (v, r, dd, u float64) {
	v = pr.vAt(p, i)
	r = pr.y[i] - p[0] - float64(p[1]*pr.xc(i))
	dd = 2 * (float64(p[1]*float64(pr.sx[i]*pr.sx[i])) - pr.cOf(i))
	u = pr.xc(i)
	m[0][0] += 1 / v
	m[0][1] += u / v
	m[1][1] += float64(u*u)/v + float64(dd*dd)/float64(2*float64(v*v))
	m[1][2] += dd / float64(2*float64(v*v))
	m[2][2] += 0.5 / float64(v*v)
	return v, r, dd, u
}

// infoMatrix returns the symmetric information matrix at p.
func (pr *lsMlProblem) infoMatrix(p [3]float64) lsMat {
	var m lsMat
	for i := range pr.x {
		pr.info(p, &m, i)
	}
	m[1][0] = m[0][1]
	m[2][1] = m[1][2]
	return m
}

// direction returns the Fisher scoring step at p, and whether it is small.
func (pr *lsMlProblem) direction(p [3]float64) (step [3]float64, small bool, err error) {
	var g [3]float64
	var m lsMat
	for i := range pr.x {
		v, r, dd, u := pr.info(p, &m, i)
		g[0] += r / v
		g[1] += float64(u*r)/v - dd/float64(2*v) + float64(float64(r*r)*dd)/float64(2*float64(v*v))
		g[2] += 0.5 * (float64(r*r)/float64(v*v) - 1/v)
	}
	m[1][0] = m[0][1]
	m[2][1] = m[1][2]
	inv, ok := lsInvert(&m, 3)
	if !ok {
		return step, false, ErrFitSingular
	}
	k := 3
	if p[2] == 0 && g[2] <= 0 {
		inv, ok = lsInvert(&m, 2)
		if !ok {
			return step, false, ErrFitSingular
		}
		k = 2
	}
	for i := range k {
		for j := range k {
			step[i] += float64(inv[i][j] * g[j])
		}
	}
	small = true
	newtonTol := 1e-9 // exact-ok: convergence tolerance of the Newton steps
	for i := range k {
		if !(math.Abs(step[i]) <= float64(newtonTol*math.Sqrt(math.Abs(inv[i][i])))) {
			small = false
		}
	}
	return step, small, nil
}

// lineSearch halves the step until the likelihood does not fall; moved is false when none is found.
func (pr *lsMlProblem) lineSearch(p [3]float64, cur float64, step [3]float64) (q [3]float64, l float64, moved bool) {
	t := 1.0
	for range 60 {
		q = [3]float64{p[0] + float64(t*step[0]), p[1] + float64(t*step[1]), p[2] + float64(t*step[2])}
		if q[2] < 0 {
			q[2] = 0
		}
		l = pr.ll(q)
		if !math.IsNaN(l) && !math.IsInf(l, 0) &&
			l >= cur-float64(float64(8*2.220446049250313e-16)*math.Max(math.Abs(cur), 1)) {
			return q, l, true
		}
		t *= 0.5
	}
	return p, cur, false
}

// solve runs the Fisher scoring from p and returns the maximum.
func (pr *lsMlProblem) solve(p [3]float64) ([3]float64, error) {
	cur := pr.ll(p)
	for range 200 {
		step, small, err := pr.direction(p)
		if err != nil {
			return p, err
		}
		q, l, moved := pr.lineSearch(p, cur, step)
		if moved {
			p, cur = q, l
		}
		if small || !moved {
			return p, nil
		}
	}
	return p, ErrFitNoConvergence
}

// FitLineScatterMl is the maximum-likelihood line with intrinsic scatter: the maximum of
// LineLnLikelihood over a, b and s = eps^2 >= 0. Rust: line_scatter::fit_line_scatter_ml.
func FitLineScatterMl(x, y, sx, sy, rho []float64) (params, cov []float64, fit LineScatterMlFit, err error) {
	err = lsCheck(x, y, sx, sy, rho, 4, false)
	if err != nil {
		return nil, nil, fit, err
	}
	nf := float64(len(x))
	var sumx float64
	for i := range x {
		sumx += x[i]
	}
	xm := sumx / nf
	pr := &lsMlProblem{x: x, y: y, sx: sx, sy: sy, rho: rho, xm: xm}
	// Start: the York fit at reduced chi squared 1, with x minus its mean.
	p0, _, start, err := LineScatterAtChi2(x, y, sx, sy, rho, nf-2)
	if err != nil {
		return nil, nil, fit, err
	}
	p, err := pr.solve([3]float64{p0[0] + float64(p0[1]*xm), p0[1], float64(start.IntrinsicSD * start.IntrinsicSD)})
	if err != nil {
		return nil, nil, fit, err
	}
	// Information and its inverse at the final point.
	m := pr.infoMatrix(p)
	inv, ok := lsInvert(&m, 3)
	if !ok {
		return nil, nil, fit, ErrFitSingular
	}
	va, cab, vb := inv[0][0], inv[0][1], inv[1][1]
	params = []float64{p[0] - float64(p[1]*xm), p[1]}
	varA := va - float64(float64(2*xm)*cab) + float64(float64(xm*xm)*vb)
	covAB := cab - float64(xm*vb)
	cov = []float64{varA, covAB, covAB, vb}
	s := p[2]
	fit = LineScatterMlFit{
		IntrinsicSD:       math.Sqrt(s),
		IntrinsicVariance: s,
		LnLikelihood:      lsLnLike(x, y, sx, sy, rho, [3]float64{params[0], params[1], s}),
	}
	if s > 0 {
		fit.IntrinsicVarianceSD, fit.HasVarianceSD = math.Sqrt(inv[2][2]), true
	}
	return params, cov, fit, nil
}
