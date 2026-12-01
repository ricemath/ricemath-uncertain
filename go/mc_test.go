package uncertain

import (
	"math"
	"os"
	"regexp"
	"strconv"
	"strings"
	"testing"
)

func mcSpec(t *testing.T, path, marker string) float64 {
	t.Helper()
	data, err := os.ReadFile(path)
	check(t, err == nil, err)
	_, tail, found := strings.Cut(string(data), marker)
	check(t, found, marker)
	value, err := strconv.ParseFloat(strings.Trim(strings.Fields(tail)[0], "`,."), 64)
	check(t, err == nil, err)
	return value
}

// Given the Rust stream pins, integer and uniform draws match exactly; normals allow 4 ULP.
func TestStream(t *testing.T) {
	data, err := os.ReadFile("../src/mc.rs")
	check(t, err == nil, err)
	arrays := regexp.MustCompile(`let expected = \[([^]]+)\]`).FindAllStringSubmatch(string(data), -1)
	check(t, len(arrays) == 6, "Rust pin arrays")
	for group, array := range arrays {
		seed := uint64(0)
		if group >= 3 {
			seed = math.MaxUint64
		}
		rng := newMcRng(seed)
		equal := 0
		for _, word := range strings.Split(strings.TrimSpace(array[1]), ",") {
			if strings.TrimSpace(word) == "" {
				continue
			}
			expected, err := strconv.ParseUint(strings.ReplaceAll(strings.TrimSpace(word), "_", ""), 10, 64)
			check(t, err == nil, err)
			actual := rng.next()
			// Restart before consuming the first floating-point draw.
			if group%3 != 0 {
				break
			}
			check(t, actual == expected, "integer stream")
		}
		if group%3 == 0 {
			continue
		}
		rng = newMcRng(seed)
		for _, word := range strings.Split(strings.TrimSpace(array[1]), ",") {
			if strings.TrimSpace(word) == "" {
				continue
			}
			expected, err := strconv.ParseUint(strings.ReplaceAll(strings.TrimSpace(word), "_", ""), 10, 64)
			check(t, err == nil, err)
			var actual uint64
			if group%3 == 1 {
				actual = math.Float64bits(rng.uniform())
			} else {
				actual = math.Float64bits(rng.normal())
			}
			distance := max(actual, expected) - min(actual, expected)
			if actual == expected {
				equal++
			}
			limit := uint64(0)
			if group%3 == 2 {
				limit = 4
			}
			check(t, distance <= limit, []uint64{actual, expected, distance})
		}
		t.Logf("seed %d group %d: %d/16 equal bits", seed, group%3, equal)
	}
}

func TestMcExactAndBoundaries(t *testing.T) {
	calls := 0
	r := MonteCarlo(nil, func([]float64) float64 { v := []float64{-1, 1, 3}[calls]; calls++; return v }, 3, 0)
	check(t, calls == 3 && r == (McResult{3, 1, 2, -1, 3}), r)
	x := mustNew(t, 3, 0)
	check(t, MonteCarlo([]Uncertain{x}, func(v []float64) float64 { return float64(2*v[0]) - 1 }, 3, 0) == (McResult{3, 5, 0, 5, 5}), "constant input")
	for _, tc := range []struct {
		inputs []Uncertain
		n      int
	}{{nil, 0}, {[]Uncertain{mustNew(t, 0, math.Inf(1))}, 3}, {[]Uncertain{mustNew(t, 0, 1).Sqrt()}, 3}} {
		r = MonteCarlo(tc.inputs, func([]float64) float64 { t.Fatal("invalid callback"); return 0 }, tc.n, 0)
		check(t, r.Samples == tc.n && math.IsNaN(r.Mean) && math.IsNaN(r.StdDev) && math.IsNaN(r.Low) && math.IsNaN(r.High), r)
	}
	r = MonteCarlo(nil, func([]float64) float64 { return 7 }, 1, 0)
	check(t, r.Samples == 1 && r.Mean == 7 && r.Low == 7 && r.High == 7 && math.IsNaN(r.StdDev), r)
	for _, sd := range []float64{1, 3} {
		x = mustNew(t, 0, sd)
		r.StdDev = 2
		check(t, r.AgreesWith(x, .5) && !r.AgreesWith(x, math.Nextafter(.5, 0)), "agreement boundary")
	}
	for _, tol := range []float64{-1, math.NaN()} {
		check(t, !r.AgreesWith(x, tol), tol)
	}
	r.StdDev = math.NaN()
	check(t, !r.AgreesWith(x, 1), "NaN agreement")
	r.StdDev = 0
	check(t, r.AgreesWith(Exact(1), 0) && !r.AgreesWith(x, 1), "zero spread")
}

func TestMcRanksAndSharedInput(t *testing.T) {
	for _, tc := range [][3]int{{1, 0, 0}, {2, 0, 1}, {39, 0, 38}, {40, 0, 38}, {41, 1, 39}, {79, 1, 77}, {80, 1, 77}, {81, 2, 78}, {1000, 24, 974}} {
		n := tc[0]
		calls := 0
		r := MonteCarlo(nil, func([]float64) float64 { calls++; return float64(n - calls) }, n, 0)
		check(t, calls == n && mcRank(n, 25) == tc[1] && mcRank(n, 975) == tc[2] && r.Low == float64(tc[1]) && r.High == float64(tc[2]), tc)
	}
	largest := int(^uint(0) >> 1)
	check(t, mcRank(largest, 1000) == largest-1 && mcRank(largest, 0) == 0, "overflow-free ranks")
	x := mustNew(t, 3, 2)
	calls := 0
	r := MonteCarlo([]Uncertain{x, x}, func(v []float64) float64 {
		calls++
		check(t, math.Float64bits(v[0]) == math.Float64bits(v[1]), v)
		return v[1] - v[0]
	}, 17, 7)
	check(t, calls == 17 && r == (McResult{Samples: 17}), r)
}

func TestMonteCarloAgreement(t *testing.T) {
	spec := func(marker string) float64 { return mcSpec(t, "../docs/monte-carlo.md", marker) }
	tol, seed := spec("agreement tolerance "), uint64(spec("seed value "))
	bc, err := CorrelatedValues([]float64{1, -.5}, [][]float64{{.04, .012}, {.012, .09}})
	check(t, err == nil, err)
	a := mustNew(t, 2, .3)
	linear := a.MulFloat(3).Sub(bc[0].MulFloat(2)).Add(bc[1].MulFloat(.5)).AddFloat(1)
	r := MonteCarlo([]Uncertain{a, bc[0], bc[1]}, func(v []float64) float64 { return float64(3*v[0]) - float64(2*v[1]) + float64(.5*v[2]) + 1 }, int(spec("linear sample count ")), seed)
	check(t, r.AgreesWith(linear, tol) && math.Abs(r.Mean-linear.Nominal()) <= tol*linear.StdDev() && r.Low < linear.Nominal() && r.High > linear.Nominal(), r)
	x := mustNew(t, 1, .5)
	r = MonteCarlo([]Uncertain{x}, func(v []float64) float64 { return math.Exp(v[0]) }, int(spec("exp sample count ")), seed)
	mean := math.Exp(1.125)
	sd := mean * math.Sqrt(math.Expm1(.25))
	check(t, math.Abs(r.Mean/mean-1) <= tol && math.Abs(r.StdDev/sd-1) <= tol && !r.AgreesWith(x.Exp(), tol) && x.Exp().StdDev() < r.StdDev/(1+tol), r)
	inputs := []Uncertain{mustNew(t, 1, .2), mustNew(t, -3, 1.5)}
	run := func(seed uint64) [4]uint64 {
		r := MonteCarlo(inputs, func(v []float64) float64 { return math.Sin(v[0]) * v[1] }, 10000, seed)
		return [4]uint64{math.Float64bits(r.Mean), math.Float64bits(r.StdDev), math.Float64bits(r.Low), math.Float64bits(r.High)}
	}
	check(t, run(7) == run(7) && run(7) != run(8), "seed reproducibility")
	check(t, MonteCarlo(nil, func([]float64) float64 { return 4 }, 100, 1) == (McResult{100, 4, 0, 4, 4}), "degenerate")
}
