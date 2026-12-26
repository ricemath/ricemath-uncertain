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

// lbValidateShape checks the lengths and the number of free points.
func lbValidateShape(d *LineBayesData) error {
	n := len(d.X)
	if len(d.Y) != n || len(d.Sx) != n || len(d.Sy) != n ||
		(d.Rho != nil && len(d.Rho) != n) || (d.UpperLimit != nil && len(d.UpperLimit) != n) {
		return ErrFitDimensionMismatch
	}
	free := 0
	for i := range n {
		if !(len(d.UpperLimit) > i && d.UpperLimit[i]) {
			free++
		}
	}
	if free < 5 {
		return ErrFitTooFewPoints
	}
	return nil
}

// lbValidateValues checks the values of the data.
func lbValidateValues(d *LineBayesData) error {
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
	for i := range d.X {
		limit := len(d.UpperLimit) > i && d.UpperLimit[i]
		if limit && (d.Sy[i] <= 0 || (len(d.Rho) > 0 && d.Rho[i] != 0)) {
			return ErrFitInvalidUncertainty
		}
	}
	return nil
}

func lbValidate(d *LineBayesData, o *LineBayesOptions) error {
	if err := lbValidateShape(d); err != nil {
		return err
	}
	if err := lbValidateValues(d); err != nil {
		return err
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

// lbSampler is the state of one Gibbs run.
type lbSampler struct {
	data                         *LineBayesData
	n, kk                        int
	nf, kf                       float64
	yv, xi, eta                  []float64
	lab                          []int
	pi, mu, tau2                 []float64
	nk, sumXi, lw, ss            []float64
	alpha, beta, sigma2          float64
	mu0, u2, w2                  float64
	rng                          mcRng
}

func (s *lbSampler) limit(i int) bool { return len(s.data.UpperLimit) > 0 && s.data.UpperLimit[i] }

func (s *lbSampler) rho(i int) float64 {
	if s.data.Rho == nil {
		return 0
	}
	return s.data.Rho[i]
}

// lbNewSampler computes the start values.
func lbNewSampler(data *LineBayesData, opt *LineBayesOptions) (*lbSampler, error) {
	n, kk := len(data.X), opt.Components
	s := &lbSampler{data: data, n: n, kk: kk, nf: float64(n), kf: float64(kk)}
	x, sy := data.X, data.Sy
	s.yv = append([]float64(nil), data.Y...)
	s.xi = append([]float64(nil), x...)
	s.eta = append([]float64(nil), data.Y...)
	s.lab = make([]int, n)
	s.pi, s.mu, s.tau2 = make([]float64, kk), make([]float64, kk), make([]float64, kk)
	s.nk, s.sumXi, s.lw, s.ss = make([]float64, kk), make([]float64, kk), make([]float64, kk), make([]float64, kk)
	var sumx, sumy float64
	for i := range n {
		sumx += x[i]
		sumy += s.yv[i]
	}
	mx, my := sumx/s.nf, sumy/s.nf
	sxx0 := lbSumSq(x, x, mx, mx)
	cxy0 := lbSumSq(x, s.yv, mx, my)
	if sxx0 <= 0 || math.IsNaN(sxx0) {
		return nil, ErrFitSingular
	}
	s.beta = cxy0 / sxx0
	s.alpha = my - float64(s.beta*mx)
	rss := lbRss(x, s.yv, s.alpha, s.beta)
	s.sigma2 = rss / (s.nf - 2)
	if s.sigma2 <= 0 {
		var t float64
		for _, v := range sy {
			t += float64(v * v)
		}
		s.sigma2 = t / s.nf
	}
	if s.sigma2 <= 0 || math.IsNaN(s.sigma2) {
		return nil, ErrFitSingular
	}
	v0 := sxx0 / s.nf
	s.mu0, s.u2, s.w2 = mx, v0, v0
	for i := range s.lab {
		s.lab[i] = i % kk
	}
	for k := range kk {
		s.pi[k], s.mu[k], s.tau2[k] = 1/s.kf, mx, v0
	}
	s.rng = newMcRng(opt.Seed)
	return s, nil
}

// stepLimits draws the upper limits (step 1).
func (s *lbSampler) stepLimits() {
	sy := s.data.Sy
	for i := range s.n {
		if s.limit(i) {
			t := (s.data.Y[i] - s.eta[i]) / sy[i]
			z := lbTruncatedBelow(&s.rng, t)
			s.yv[i] = s.eta[i] + float64(sy[i]*z)
		}
	}
}

// stepXi draws xi (step 2).
func (s *lbSampler) stepXi() {
	x, sx, sy := s.data.X, s.data.Sx, s.data.Sy
	for i := range s.n {
		if sx[i] == 0 {
			s.xi[i] = x[i]
			continue
		}
		k := s.lab[i]
		sxy := float64(float64(s.rho(i)*sx[i]) * sy[i])
		om := 1 - float64(s.rho(i)*s.rho(i))
		px := 1 / float64(float64(sx[i]*sx[i])*om)
		xhatXY := x[i]
		if sy[i] > 0 {
			xhatXY = x[i] + float64(sxy/float64(sy[i]*sy[i])*(s.eta[i]-s.yv[i]))
		}
		v := 1 / (px + float64(s.beta*s.beta)/s.sigma2 + 1/s.tau2[k])
		m := v * (float64(xhatXY*px) + float64(s.beta*(s.eta[i]-s.alpha))/s.sigma2 + s.mu[k]/s.tau2[k])
		s.xi[i] = m + float64(math.Sqrt(v)*s.rng.normal())
	}
}

// stepEta draws eta (step 3).
func (s *lbSampler) stepEta() {
	x, sx, sy := s.data.X, s.data.Sx, s.data.Sy
	for i := range s.n {
		if sy[i] == 0 {
			s.eta[i] = s.yv[i]
			continue
		}
		sxy := float64(float64(s.rho(i)*sx[i]) * sy[i])
		om := 1 - float64(s.rho(i)*s.rho(i))
		py := 1 / float64(float64(sy[i]*sy[i])*om)
		shift := 0.0
		if sx[i] > 0 {
			shift = float64(sxy*(s.xi[i]-x[i])) / float64(sx[i]*sx[i])
		}
		e := 1 / (py + 1/s.sigma2)
		m := e * (float64((s.yv[i]+shift)*py) + (s.alpha+float64(s.beta*s.xi[i]))/s.sigma2)
		s.eta[i] = m + float64(math.Sqrt(e)*s.rng.normal())
	}
}

// stepLabels draws the mixture labels (step 4).
func (s *lbSampler) stepLabels() {
	kk := s.kk
	for i := range s.n {
		best := math.Inf(-1)
		for k := range kk {
			d := s.xi[i] - s.mu[k]
			s.lw[k] = math.Log(s.pi[k]) - float64(0.5*math.Log(s.tau2[k])) - float64(float64(0.5*d)*d)/s.tau2[k]
			best = math.Max(best, s.lw[k])
		}
		var tot float64
		for k := range s.lw {
			s.lw[k] = math.Exp(s.lw[k] - best)
			tot += s.lw[k]
		}
		u := s.rng.uniform()
		var cum float64
		pick := kk - 1
		for k := range kk {
			cum += s.lw[k] / tot
			if cum >= u {
				pick = k
				break
			}
		}
		s.lab[i] = pick
	}
}

// stepLine draws alpha and beta (step 5) and sigma^2 (step 6).
func (s *lbSampler) stepLine() error {
	var sxi, seta float64
	for i := range s.n {
		sxi += s.xi[i]
		seta += s.eta[i]
	}
	mxi, meta := sxi/s.nf, seta/s.nf
	sxx := lbSumSq(s.xi, s.xi, mxi, mxi)
	if sxx <= 0 || math.IsNaN(sxx) {
		return ErrFitSingular
	}
	sxe := lbSumSq(s.xi, s.eta, mxi, meta)
	s.beta = sxe/sxx + float64(math.Sqrt(s.sigma2/sxx)*s.rng.normal())
	e := meta + float64(math.Sqrt(s.sigma2/s.nf)*s.rng.normal())
	s.alpha = e - float64(s.beta*mxi)
	s.sigma2 = lbRss(s.xi, s.eta, s.alpha, s.beta) / lbChi2(&s.rng, s.n-2)
	return nil
}

// stepMixture draws pi, mu and tau^2 (step 7).
func (s *lbSampler) stepMixture() {
	kk := s.kk
	for k := range kk {
		s.nk[k], s.sumXi[k], s.ss[k] = 0, 0, 0
	}
	for i := range s.n {
		s.nk[s.lab[i]]++
		s.sumXi[s.lab[i]] += s.xi[i]
	}
	var gsum float64
	for k := range kk {
		s.pi[k] = lbGammaInt(&s.rng, int(s.nk[k])+1)
		gsum += s.pi[k]
	}
	for k := range s.pi {
		s.pi[k] /= gsum
	}
	for k := range kk {
		sm := 1 / (1/s.u2 + s.nk[k]/s.tau2[k])
		mh := sm * (s.mu0/s.u2 + s.sumXi[k]/s.tau2[k])
		s.mu[k] = mh + float64(math.Sqrt(sm)*s.rng.normal())
	}
	for i := range s.n {
		k := s.lab[i]
		s.ss[k] += float64((s.xi[i] - s.mu[k]) * (s.xi[i] - s.mu[k]))
	}
	for k := range kk {
		s.tau2[k] = (s.w2 + s.ss[k]) / lbChi2(&s.rng, int(s.nk[k])+1)
	}
}

// stepHyper draws mu0, u^2 and w^2 (step 8).
func (s *lbSampler) stepHyper() {
	var smu float64
	for _, m := range s.mu {
		smu += m
	}
	s.mu0 = smu/s.kf + float64(math.Sqrt(s.u2/s.kf)*s.rng.normal())
	var dev float64
	for _, m := range s.mu {
		dev += float64((m - s.mu0) * (m - s.mu0))
	}
	s.u2 = (s.w2 + dev) / lbChi2(&s.rng, s.kk+1)
	rate := 1 / s.u2
	for _, t := range s.tau2 {
		rate += 1 / t
	}
	s.w2 = lbChi2(&s.rng, s.kk+3) / rate
}

// sweep runs one full Gibbs sweep.
func (s *lbSampler) sweep() error {
	s.stepLimits()
	s.stepXi()
	s.stepEta()
	s.stepLabels()
	if err := s.stepLine(); err != nil {
		return err
	}
	s.stepMixture()
	s.stepHyper()
	if !lbHealthy(s.alpha, s.beta, s.sigma2, s.mu0, s.u2, s.w2, s.pi, s.tau2) {
		return ErrFitSingular
	}
	return nil
}

// FitLineBayes runs the Gibbs sampler of Kelly 2007 for a line with errors in both variables,
// intrinsic scatter and upper limits in y. It returns the posterior means params [alpha, beta],
// their covariance cov, the summary of sigma, and the chain (alpha, beta, sigma^2 per kept
// sweep, 3 * Samples values). Rust: line_bayes::fit_line_bayes.
func FitLineBayes(data *LineBayesData, opt LineBayesOptions) (params, cov, chain []float64, fit LineBayesFit, err error) {
	if err := lbValidate(data, &opt); err != nil {
		return nil, nil, nil, fit, err
	}
	s, err := lbNewSampler(data, &opt)
	if err != nil {
		return nil, nil, nil, fit, err
	}
	var mom lbMoments
	total := opt.BurnIn + opt.Samples*opt.Thin
	chain = make([]float64, 3*opt.Samples)
	kept := 0
	for sweep := range total {
		if err := s.sweep(); err != nil {
			return nil, nil, nil, fit, err
		}
		if sweep >= opt.BurnIn && (sweep-opt.BurnIn+1)%opt.Thin == 0 {
			chain[3*kept], chain[3*kept+1], chain[3*kept+2] = s.alpha, s.beta, s.sigma2
			mom.push(s.alpha, s.beta, math.Sqrt(s.sigma2))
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
