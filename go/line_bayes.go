package uncertain

import "math"

// LineBayesData is the data of FitLineBayes. X, Y, Sx and Sy are required; Rho (correlation per
// point) and UpperLimit (flag per point, y is then the upper limit) may be nil.
// Rust: line_bayes::LineBayesData.
type LineBayesData struct {
	X, Y, Sx, Sy []float64
	Rho          []float64
	UpperLimit   []bool
}

// LineBayesOptions are the sampler options. Rust: line_bayes::LineBayesOptions.
type LineBayesOptions struct {
	Components int
	BurnIn     int
	Samples    int
	Thin       int
	Seed       uint64
}

// DefaultLineBayesOptions returns components 3, burn-in 5000, samples 20000, thin 1 and seed 0.
func DefaultLineBayesOptions() LineBayesOptions {
	return LineBayesOptions{Components: 3, BurnIn: 5000, Samples: 20000, Thin: 1, Seed: 0}
}

// LineBayesFit is the summary of the scatter sigma. Rust: line_bayes::LineBayesFit.
type LineBayesFit struct {
	ScatterMean float64
	ScatterSD   float64
	Samples     int
}

// LineBayesWorkLen returns 4 n + 7 components, the work length of the Rust function.
// Rust: line_bayes::line_bayes_work_len.
func LineBayesWorkLen(n, components int) int { return 4*n + 7*components }

func lbLnU(r *mcRng) float64 { return math.Log(r.uniform()) }

func lbChi2(r *mcRng, m int) float64 {
	var s float64
	for range m / 2 {
		s += lbLnU(r)
	}
	out := -2 * s
	if m%2 == 1 {
		z := r.normal()
		out += float64(z * z)
	}
	return out
}

func lbGammaInt(r *mcRng, j int) float64 {
	var s float64
	for range j {
		s += lbLnU(r)
	}
	return -s
}

func lbTruncatedBelow(r *mcRng, t float64) float64 {
	if t >= 0 {
		for {
			z := r.normal()
			if z < t {
				return z
			}
		}
	}
	h := -t
	g := (h + math.Sqrt(float64(h*h)+4)) / 2
	for {
		v := h - lbLnU(r)/g
		u2 := r.uniform()
		if u2 <= math.Exp(-(v-g)*(v-g)/2) {
			return -v
		}
	}
}

type lbMoments struct{ k, ma, mb, ms, saa, sab, sbb, sss float64 }

func (m *lbMoments) push(a, b, s float64) {
	m.k++
	da, db, ds := a-m.ma, b-m.mb, s-m.ms
	m.ma += da / m.k
	m.mb += db / m.k
	m.ms += ds / m.k
	m.saa += float64(da * (a - m.ma))
	m.sab += float64(da * (b - m.mb))
	m.sbb += float64(db * (b - m.mb))
	m.sss += float64(ds * (s - m.ms))
}

func lbValidate(d *LineBayesData, o *LineBayesOptions) error { //nolint:gocyclo // Input checks follow the Rust function one by one.
	n := len(d.X)
	if len(d.Y) != n || len(d.Sx) != n || len(d.Sy) != n ||
		(d.Rho != nil && len(d.Rho) != n) || (d.UpperLimit != nil && len(d.UpperLimit) != n) {
		return ErrFitDimensionMismatch
	}
	limit := func(i int) bool { return len(d.UpperLimit) > i && d.UpperLimit[i] }
	free := 0
	for i := range n {
		if !limit(i) {
			free++
		}
	}
	if free < 5 {
		return ErrFitTooFewPoints
	}
	for _, v := range [][]float64{d.X, d.Y, d.Sx, d.Sy} {
		if err := fitAllFinite(v); err != nil {
			return err
		}
	}
	for _, v := range [][]float64{d.Sx, d.Sy} {
		for _, s := range v {
			if s < 0 {
				return ErrFitInvalidUncertainty
			}
		}
	}
	for _, r := range d.Rho {
		if !(r > -1 && r < 1) {
			return ErrFitInvalidUncertainty
		}
	}
	for i := range n {
		if limit(i) && (d.Sy[i] <= 0 || (len(d.Rho) > 0 && d.Rho[i] != 0)) {
			return ErrFitInvalidUncertainty
		}
	}
	if o.Components <= 0 || o.Thin <= 0 || o.Samples < 2 || o.BurnIn < 0 {
		return ErrFitNoDegreesOfFreedom
	}
	return nil
}

func lbSumSq(a, b []float64, ma, mb float64) (sum float64) {
	for i := range a {
		sum += float64((a[i] - ma) * (b[i] - mb))
	}
	return sum
}

func lbRss(x, y []float64, alpha, beta float64) (sum float64) {
	for i := range x {
		r := y[i] - alpha - float64(beta*x[i])
		sum += float64(r * r)
	}
	return sum
}

// FitLineBayes runs the Gibbs sampler of Kelly 2007 for a line with errors in both variables,
// intrinsic scatter and upper limits in y. It returns the posterior means params [alpha, beta],
// their covariance cov, the summary of sigma, and the chain (alpha, beta, sigma^2 per kept
// sweep, 3 * Samples values). Rust: line_bayes::fit_line_bayes.
func FitLineBayes(data *LineBayesData, opt LineBayesOptions) (params, cov, chain []float64, fit LineBayesFit, err error) { //nolint:funlen,gocyclo // The Gibbs sweep follows the Rust function branch for branch.
	if err := lbValidate(data, &opt); err != nil {
		return nil, nil, nil, fit, err
	}
	n, kk := len(data.X), opt.Components
	nf := float64(n)
	x, sx, sy := data.X, data.Sx, data.Sy
	limit := func(i int) bool { return len(data.UpperLimit) > 0 && data.UpperLimit[i] }
	rho := func(i int) float64 {
		if data.Rho == nil {
			return 0
		}
		return data.Rho[i]
	}
	yv := append([]float64(nil), data.Y...)
	xi := append([]float64(nil), x...)
	eta := append([]float64(nil), data.Y...)
	lab := make([]int, n)
	pi, mu, tau2 := make([]float64, kk), make([]float64, kk), make([]float64, kk)
	nk, sumXi, lw, ss := make([]float64, kk), make([]float64, kk), make([]float64, kk), make([]float64, kk)
	// Start.
	var sumx, sumy float64
	for i := range n {
		sumx += x[i]
		sumy += yv[i]
	}
	mx, my := sumx/nf, sumy/nf
	sxx0 := lbSumSq(x, x, mx, mx)
	cxy0 := lbSumSq(x, yv, mx, my)
	if sxx0 <= 0 || math.IsNaN(sxx0) {
		return nil, nil, nil, fit, ErrFitSingular
	}
	beta := cxy0 / sxx0
	alpha := my - float64(beta*mx)
	rss := lbRss(x, yv, alpha, beta)
	sigma2 := rss / (nf - 2)
	if sigma2 <= 0 {
		var t float64
		for _, s := range sy {
			t += float64(s * s)
		}
		sigma2 = t / nf
	}
	if sigma2 <= 0 || math.IsNaN(sigma2) {
		return nil, nil, nil, fit, ErrFitSingular
	}
	v0 := sxx0 / nf
	mu0, u2, w2 := mx, v0, v0
	for i := range lab {
		lab[i] = i % kk
	}
	kf := float64(kk)
	for k := range kk {
		pi[k], mu[k], tau2[k] = 1/kf, mx, v0
	}
	rng := newMcRng(opt.Seed)
	var mom lbMoments
	total := opt.BurnIn + opt.Samples*opt.Thin
	chain = make([]float64, 3*opt.Samples)
	kept := 0
	for sweep := range total {
		// 1. Upper limits.
		for i := range n {
			if limit(i) {
				t := (data.Y[i] - eta[i]) / sy[i]
				z := lbTruncatedBelow(&rng, t)
				yv[i] = eta[i] + float64(sy[i]*z)
			}
		}
		// 2. xi.
		for i := range n {
			if sx[i] == 0 {
				xi[i] = x[i]
				continue
			}
			k := lab[i]
			sxy := float64(float64(rho(i)*sx[i]) * sy[i])
			om := 1 - float64(rho(i)*rho(i))
			px := 1 / float64(float64(sx[i]*sx[i])*om)
			xhatXY := x[i]
			if sy[i] > 0 {
				xhatXY = x[i] + float64(sxy/float64(sy[i]*sy[i])*(eta[i]-yv[i]))
			}
			s := 1 / (px + float64(beta*beta)/sigma2 + 1/tau2[k])
			m := s * (float64(xhatXY*px) + float64(beta*(eta[i]-alpha))/sigma2 + mu[k]/tau2[k])
			xi[i] = m + float64(math.Sqrt(s)*rng.normal())
		}
		// 3. eta.
		for i := range n {
			if sy[i] == 0 {
				eta[i] = yv[i]
				continue
			}
			sxy := float64(float64(rho(i)*sx[i]) * sy[i])
			om := 1 - float64(rho(i)*rho(i))
			py := 1 / float64(float64(sy[i]*sy[i])*om)
			shift := 0.0
			if sx[i] > 0 {
				shift = float64(sxy*(xi[i]-x[i])) / float64(sx[i]*sx[i])
			}
			e := 1 / (py + 1/sigma2)
			m := e * (float64((yv[i]+shift)*py) + (alpha+float64(beta*xi[i]))/sigma2)
			eta[i] = m + float64(math.Sqrt(e)*rng.normal())
		}
		// 4. Labels.
		for i := range n {
			best := math.Inf(-1)
			for k := range kk {
				d := xi[i] - mu[k]
				lw[k] = math.Log(pi[k]) - float64(0.5*math.Log(tau2[k])) - float64(float64(0.5*d)*d)/tau2[k]
				best = math.Max(best, lw[k])
			}
			var tot float64
			for k := range lw {
				lw[k] = math.Exp(lw[k] - best)
				tot += lw[k]
			}
			u := rng.uniform()
			var cum float64
			pick := kk - 1
			for k := range kk {
				cum += lw[k] / tot
				if cum >= u {
					pick = k
					break
				}
			}
			lab[i] = pick
		}
		// 5. alpha, beta.
		var sxi, seta float64
		for i := range n {
			sxi += xi[i]
			seta += eta[i]
		}
		mxi, meta := sxi/nf, seta/nf
		sxx := lbSumSq(xi, xi, mxi, mxi)
		if sxx <= 0 || math.IsNaN(sxx) {
			return nil, nil, nil, fit, ErrFitSingular
		}
		sxe := lbSumSq(xi, eta, mxi, meta)
		beta = sxe/sxx + float64(math.Sqrt(sigma2/sxx)*rng.normal())
		e := meta + float64(math.Sqrt(sigma2/nf)*rng.normal())
		alpha = e - float64(beta*mxi)
		// 6. sigma^2.
		sigma2 = lbRss(xi, eta, alpha, beta) / lbChi2(&rng, n-2)
		// 7. pi, mu, tau^2.
		for k := range kk {
			nk[k], sumXi[k], ss[k] = 0, 0, 0
		}
		for i := range n {
			nk[lab[i]]++
			sumXi[lab[i]] += xi[i]
		}
		var gsum float64
		for k := range kk {
			pi[k] = lbGammaInt(&rng, int(nk[k])+1)
			gsum += pi[k]
		}
		for k := range pi {
			pi[k] /= gsum
		}
		for k := range kk {
			sm := 1 / (1/u2 + nk[k]/tau2[k])
			mh := sm * (mu0/u2 + sumXi[k]/tau2[k])
			mu[k] = mh + float64(math.Sqrt(sm)*rng.normal())
		}
		for i := range n {
			k := lab[i]
			ss[k] += float64((xi[i] - mu[k]) * (xi[i] - mu[k]))
		}
		for k := range kk {
			tau2[k] = (w2 + ss[k]) / lbChi2(&rng, int(nk[k])+1)
		}
		// 8. mu0, u^2, w^2.
		var smu float64
		for _, m := range mu {
			smu += m
		}
		mu0 = smu/kf + float64(math.Sqrt(u2/kf)*rng.normal())
		var dev float64
		for _, m := range mu {
			dev += float64((m - mu0) * (m - mu0))
		}
		u2 = (w2 + dev) / lbChi2(&rng, kk+1)
		rate := 1 / u2
		for _, t := range tau2 {
			rate += 1 / t
		}
		w2 = lbChi2(&rng, kk+3) / rate
		if !lbHealthy(alpha, beta, sigma2, mu0, u2, w2, pi, tau2) {
			return nil, nil, nil, fit, ErrFitSingular
		}
		if sweep >= opt.BurnIn && (sweep-opt.BurnIn+1)%opt.Thin == 0 {
			chain[3*kept], chain[3*kept+1], chain[3*kept+2] = alpha, beta, sigma2
			mom.push(alpha, beta, math.Sqrt(sigma2))
			kept++
		}
	}
	d := mom.k - 1
	params = []float64{mom.ma, mom.mb}
	cov = []float64{mom.saa / d, mom.sab / d, mom.sab / d, mom.sbb / d}
	return params, cov, chain, LineBayesFit{ScatterMean: mom.ms, ScatterSD: math.Sqrt(mom.sss / d), Samples: kept}, nil
}

func lbHealthy(alpha, beta, sigma2, mu0, u2, w2 float64, pi, tau2 []float64) bool {
	fin := func(v float64) bool { return !math.IsNaN(v) && !math.IsInf(v, 0) }
	if !(fin(alpha) && fin(beta) && fin(sigma2) && sigma2 > 0 && fin(mu0) && fin(u2) && fin(w2)) {
		return false
	}
	for _, p := range pi {
		if !fin(p) {
			return false
		}
	}
	for _, t := range tau2 {
		if !(fin(t) && t > 0) {
			return false
		}
	}
	return true
}
