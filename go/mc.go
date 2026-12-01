package uncertain

import (
	"cmp"
	"math"
	"math/bits"
	"slices"
)

// McResult summarizes output draws, with sample deviation and nearest-rank 2.5% and 97.5% quantiles.
type McResult struct {
	Samples                 int
	Mean, StdDev, Low, High float64
}

// AgreesWith checks |linear deviation - sampled deviation| <= relTol * sampled deviation.
// NaN operands give false. The tolerance is a dimensionless fraction.
func (r McResult) AgreesWith(linear Uncertain, relTol float64) bool {
	return math.Abs(linear.StdDev()-r.StdDev) <= relTol*r.StdDev
}

// MonteCarlo draws normally distributed inputs with their covariance and evaluates f.
// The xoshiro256** integers and uniforms match Rust. Box-Muller uses Go math:
// results reproduce for a seed in Go, but may differ from Rust libm in the last bits.
// The callback receives a reused slice which it must not keep. Zero samples or an
// unfactorable covariance give NaN fields; one sample gives a NaN deviation.
func MonteCarlo(inputs []Uncertain, f func(x []float64) float64, samples int, seed uint64) McResult {
	r := McResult{samples, math.NaN(), math.NaN(), math.NaN(), math.NaN()}
	lower, err := cholesky(CovarianceMatrix(inputs))
	if err != nil || samples <= 0 {
		return r
	}
	rng := newMcRng(seed)
	z, x, ys := make([]float64, len(inputs)), make([]float64, len(inputs)), make([]float64, samples)
	for draw := range ys {
		for i := range z {
			z[i] = rng.normal()
		}
		for i, input := range inputs {
			offset := 0.0
			for j, l := range lower[i][:i+1] {
				offset += float64(l * z[j])
			}
			x[i] = input.Nominal() + offset
		}
		ys[draw] = f(x)
	}
	sum := 0.0
	for _, y := range ys {
		sum += y
	}
	r.Mean = sum / float64(samples)
	squares := 0.0
	for _, y := range ys {
		d := y - r.Mean
		squares += float64(d * d)
	}
	r.StdDev = math.Sqrt(squares / (float64(samples) - 1))
	slices.SortFunc(ys, func(a, b float64) int { return cmp.Compare(mcOrder(a), mcOrder(b)) })
	r.Low, r.High = ys[mcRank(samples, 25)], ys[mcRank(samples, 975)]
	return r
}

// mcOrder maps IEEE bit patterns to total_cmp order, including signed zeros and NaNs.
func mcOrder(x float64) uint64 {
	b := math.Float64bits(x)
	if b>>63 != 0 {
		return ^b
	}
	return b | 1<<63
}

func mcRank(samples int, perMille uint64) int {
	if samples <= 0 || perMille > 1000 {
		return 0
	}
	hi, lo := bits.Mul64(uint64(samples), perMille)
	q, remainder := bits.Div64(hi, lo, 1000)
	if remainder != 0 {
		q++
	}
	if q > math.MaxInt {
		return samples - 1
	}
	return max(1, min(int(q), samples)) - 1
}

type mcRng struct {
	s        [4]uint64
	spare    float64
	hasSpare bool
}

func newMcRng(seed uint64) mcRng {
	var rng mcRng
	for i := range rng.s {
		seed += 0x9E3779B97F4A7C15
		z := seed
		z = (z ^ (z >> 30)) * 0xBF58476D1CE4E5B9
		z = (z ^ (z >> 27)) * 0x94D049BB133111EB
		rng.s[i] = z ^ (z >> 31)
	}
	return rng
}

func (r *mcRng) next() uint64 {
	s := &r.s
	result := bits.RotateLeft64(s[1]*5, 7) * 9
	t := s[1] << 17
	s[2], s[3] = s[2]^s[0], s[3]^s[1]
	s[1], s[0] = s[1]^s[2], s[0]^s[3]
	s[2], s[3] = s[2]^t, bits.RotateLeft64(s[3], 45)
	return result
}
func (r *mcRng) uniform() float64 { return float64((r.next()>>11)+1) / 0x1p53 }
func (r *mcRng) normal() float64 {
	if r.hasSpare {
		r.hasSpare = false
		return r.spare
	}
	u, v := r.uniform(), r.uniform()
	radius, angle := math.Sqrt(-2*math.Log(u)), 2*math.Pi*v
	r.spare, r.hasSpare = radius*math.Sin(angle), true
	return radius * math.Cos(angle)
}
