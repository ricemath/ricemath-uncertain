package uncertain

import (
	"fmt"
	"math"
	"os"
	"reflect"
	"strings"
	"testing"
)

// Given either scalar type, input validation, identities, endpoints and storage are preserved.
func testFixedInputs[T Float](t *testing.T) {
	x, ok := InputN[T](3, 0, 3, 0.5)
	check(t, ok, "input")
	y, _ := InputN[T](3, 1, 4, 0.25)
	check(t, x.Sub(x).Nominal() == 0 && x.Sub(x).StdDev() == 0 && x.Div(x).StdDev() == 0, "identities")
	check(t, x.Covariance(y) == 0 && x.Correlation(x.Neg()) == -1 && x.Add(y).Variance() == 0.3125, "independent inputs")
	d := x.Derivatives()
	d[0] = 99
	check(t, x.Derivatives()[0] == 1 && x.Mul(y).Nominal() == 12, "copy and multiplication")
	check(t, x.AddFloat(2).SubFloat(2).MulFloat(2).DivFloat(2).StdDev() == 0.5, "scalar operations")
	for _, c := range [][2]int{{4, 4}, {4, -1}, {-1, 0}, {0, 0}} {
		_, ok = InputN[T](c[0], c[1], 0, 1)
		check(t, !ok, c)
	}
	for _, dev := range []T{-1, T(math.NaN())} {
		_, ok = InputN[T](4, 0, 0, dev)
		check(t, !ok, dev)
	}
	z, _ := InputN[T](2, 0, 0, 0)
	check(t, isNaN(z.Sqrt().StdDev()) && ExactN[T](2, 0).Sqrt().StdDev() == 0, "endpoints")
	inf, _ := InputN[T](2, 1, 1, T(math.Inf(1)))
	check(t, isNaN(z.Sqrt().Add(inf).StdDev()), "NaN beats infinity")
}
func TestUncertainNInputs(t *testing.T) {
	testFixedInputs[float32](t)
	testFixedInputs[float64](t)
	text, err := os.ReadFile("../docs/f32.md")
	check(t, err == nil, err)
	_, after, _ := strings.Cut(string(text), "f32 rule factor ")
	var factor float64
	_, err = fmt.Sscanf(after, "%f", &factor)
	check(t, err == nil, err)
	x, _ := InputN[float32](2, 0, 1.5, 0.25)
	var got float32 = x.Sin().StdDev()
	want := math.Abs(math.Cos(1.5)) * 0.25
	check(t, math.Abs(float64(got)-want)/want <= factor*0x1p-23, "f32 rule")
}

// Given PSD and invalid matrices, covariance round trips or construction rejects them.
func TestCorrelatedN(t *testing.T) {
	for _, cov := range [][][]float64{{{4, 2}, {2, 1}}, {{2, 0.3}, {0.3, 3}}, {{0, 0}, {0, 0}}} {
		v, ok := CorrelatedN([]float64{1, 2}, cov)
		check(t, ok, cov)
		for i := range v {
			for j := range v {
				closeTo(t, v[i].Covariance(v[j]), cov[i][j])
			}
		}
	}
	for _, cov := range [][][]float32{nil, {{1}}, {{1, 0}, {0}}, {{1, 0.5}, {0.4, 1}}, {{1, 2}, {2, 1}}, {{-1, 0}, {0, 1}}, {{float32(math.NaN()), 0}, {0, 1}}, {{float32(math.Inf(1)), 0}, {0, 1}}} {
		_, ok := CorrelatedN([]float32{0, 0}, cov)
		check(t, !ok, cov)
	}
	empty, ok := CorrelatedN([]float64{}, [][]float64{})
	check(t, ok && len(empty) == 0, "empty")
}

// Given n=1, reuse the independently validated oracle operation maps to check every function's bits.
func TestFixedFunctions(t *testing.T) {
	ops := make(map[string]func(Uncertain) Uncertain)
	for name, op := range unaryOps {
		ops[name] = op
	}
	for name, op := range binaryOps {
		ops[name] = func(u Uncertain) Uncertain { return op(u, u) }
	}
	for name, op := range ops {
		t.Run(name, func(t *testing.T) {
			nominal := 0.5
			if name == "acosh" {
				nominal = 1.5
			}
			x, _ := InputN[float64](1, 0, nominal, 0.25)
			method := strings.ToUpper(name[:1]) + name[1:]
			if name == "exp_m1" {
				method = "ExpM1"
			}
			if name == "ln_1p" {
				method = "Ln1p"
			}
			args := []reflect.Value{}
			if _, ok := binaryOps[name]; ok {
				arg := reflect.ValueOf(x)
				if name == "log" || name == "powf" {
					arg = reflect.ValueOf(nominal)
				}
				if name == "powi" {
					arg = reflect.ValueOf(int32(nominal))
				}
				args = append(args, arg)
			}
			a := reflect.ValueOf(x).MethodByName(method).Call(args)[0].Interface().(UncertainN[float64])
			b := op(mustNew(t, nominal, 0.25))
			d := 0.0
			if ds := b.Derivatives(); len(ds) > 0 {
				d = ds[0].Value
			}
			check(t, math.Float64bits(a.Nominal()) == math.Float64bits(b.Nominal()) && math.Float64bits(a.Derivatives()[0]) == math.Float64bits(d), name)
		})
	}
}
func TestFixedDimensionMismatch(t *testing.T) {
	defer func() { check(t, recover() == "UncertainN: dimension mismatch", "panic") }()
	ExactN[float64](2, 1).Add(ExactN[float64](3, 1))
}
