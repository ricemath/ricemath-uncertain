package uncertain

import (
	"errors"
	"fmt"
	"math"
	"math/rand/v2"
	"testing"

	"github.com/ricemath/ricemath-uncertain-rust/go/internal/fixture"
)

type batchOperation[T Float] struct {
	name   string
	batch  func([]Fixed[T], []Fixed[T], []Fixed[T]) error
	scalar func(Fixed[T], Fixed[T]) Fixed[T]
}

func batchOperations[T Float]() []batchOperation[T] {
	return []batchOperation[T]{
		{"add", AddBatch[T], Fixed[T].Add},
		{"sub", SubBatch[T], Fixed[T].Sub},
		{"mul", MulBatch[T], Fixed[T].Mul},
		{"div", DivBatch[T], Fixed[T].Div},
	}
}

func batchBits[T Float](v T) uint64 {
	if T(1+0x1p-30) == 1 {
		return uint64(math.Float32bits(float32(v)))
	}
	return math.Float64bits(float64(v))
}

func checkBatchNumber[T Float](t *testing.T, got, want T) {
	t.Helper()
	if batchBits(got) != batchBits(want) {
		t.Fatalf("batch bits %x != scalar bits %x", batchBits(got), batchBits(want))
	}
}

func checkBatchFixed[T Float](t *testing.T, got, want Fixed[T]) {
	t.Helper()
	checkBatchNumber(t, got.Nominal(), want.Nominal())
	checkBatchNumber(t, got.StdDev(), want.StdDev())
	if len(got.derivatives) != len(want.derivatives) {
		t.Fatal("dimension mismatch")
	}
	for i := range want.derivatives {
		checkBatchNumber(t, got.derivatives[i], want.derivatives[i])
		checkBatchNumber(t, got.stdDevs[i], want.stdDevs[i])
	}
}

func checkBatchLanes[T Float](t *testing.T, a, b []Fixed[T]) {
	t.Helper()
	for _, op := range batchOperations[T]() {
		out := make([]Fixed[T], len(a))
		if err := op.batch(a, b, out); err != nil {
			t.Fatal(err)
		}
		for i := range out {
			checkBatchFixed(t, out[i], op.scalar(a[i], b[i]))
		}
	}
	out := make([]T, len(a))
	if err := CovarianceBatch(a, b, out); err != nil {
		t.Fatal(err)
	}
	for i := range out {
		checkBatchNumber(t, out[i], a[i].Covariance(b[i]))
	}
	if err := VarianceBatch(a, out); err != nil {
		t.Fatal(err)
	}
	for i := range out {
		checkBatchNumber(t, out[i], a[i].Variance())
	}
}

func testBatchSeeded[T Float](t *testing.T) {
	t.Helper()
	random := rand.New(rand.NewPCG(17, 29)) //nolint:gosec // Seeded test inputs must be reproducible.
	for dimension := 1; dimension <= 4; dimension++ {
		for _, length := range []int{0, 1, 63, 64, 65, 130} {
			a, b := make([]Fixed[T], length), make([]Fixed[T], length)
			for i := range a {
				x, _ := InputN(dimension, i%dimension, T(random.NormFloat64()), T(random.Float64()))
				y, _ := InputN(dimension, (i+1)%dimension, T(random.NormFloat64()), T(random.Float64()))
				a[i], b[i] = x.Add(y), x.Sub(y)
				switch i % 11 {
				case 0:
					a[i], _ = InputN[T](dimension, i%dimension, -1, 1)
					a[i] = a[i].Sqrt()
				case 1:
					b[i] = ExactN[T](dimension, 0)
				case 2:
					a[i] = x.Mul(ExactN[T](dimension, T(math.Inf(1))))
				case 3:
					b[i] = ExactN[T](dimension, T(math.Copysign(0, -1)))
				}
			}
			checkBatchLanes(t, a, b)
		}
	}
}

// Given seeded inputs, when batching, then all stored components match scalar bits.
func TestBatchSeeded(t *testing.T) {
	testBatchSeeded[float32](t)
	testBatchSeeded[float64](t)
}

func replayBatchNode[T Float](t *testing.T, node fixture.Node, inputs []Fixed[T], convert func(float64) T) {
	t.Helper()
	for _, arg := range node.Args {
		replayBatchNode(t, arg, inputs, convert)
	}
	value := evalFixed(node, inputs, convert)
	checkBatchLanes(t, []Fixed[T]{value}, []Fixed[T]{value})
	if len(node.Args) != 2 {
		return
	}
	for _, op := range batchOperations[T]() {
		if node.Op != op.name {
			continue
		}
		a, b := evalFixed(node.Args[0], inputs, convert), evalFixed(node.Args[1], inputs, convert)
		out := make([]Fixed[T], 1)
		if err := op.batch([]Fixed[T]{a}, []Fixed[T]{b}, out); err != nil {
			t.Fatal(err)
		}
		checkBatchFixed(t, out[0], value)
	}
}

func testBatchReplay[T Float](t *testing.T, convert func(float64) T) {
	t.Helper()
	for _, kind := range []string{"arith", "math"} {
		cases, _, _ := fixedCases(t, kind, "o")
		for _, c := range cases {
			if len(c.Nominals) > 4 {
				continue
			}
			nom, cov, units := make([]T, 4), make([][]T, 4), make([]Fixed[T], len(c.Nominals))
			for i := range cov {
				cov[i] = make([]T, 4)
				if i >= len(c.Nominals) {
					continue
				}
				nom[i] = convert(c.Nominals[i])
				for j, v := range c.Covariance[i] {
					cov[i][j] = convert(v)
				}
				units[i], _ = InputN[T](4, i, nom[i], 1)
			}
			inputs, ok := CorrelatedN(nom, cov)
			check(t, ok, c.ID)
			replayBatchNode(t, c.Expression, inputs, convert)
			replayBatchNode(t, c.Expression, units, convert)
		}
	}
}

// Given oracle expression trees, when replaying each arithmetic node, then batch bits match scalar replay.
func TestBatchReplay(t *testing.T) {
	testBatchReplay(t, func(v float64) float32 { return float32(v) })
	testBatchReplay(t, func(v float64) float64 { return v })
}

func checkBatchError(t *testing.T, err error, a, b, out int) {
	t.Helper()
	var mismatch *LengthMismatchError
	if !errors.As(err, &mismatch) {
		t.Fatalf("expected *LengthMismatchError, got %v", err)
	}
	if mismatch.A != a || mismatch.B != b || mismatch.Out != out {
		t.Fatalf("wrong lengths: %+v", mismatch)
	}
	if mismatch.Error() == "" {
		t.Fatal("empty error message")
	}
}

func testBatchMismatch[T Float](t *testing.T) {
	t.Helper()
	for a := 0; a <= 2; a++ {
		for b := 0; b <= 2; b++ {
			for n := 0; n <= 2; n++ {
				if a == b && b == n {
					continue
				}
				left, right := make([]Fixed[T], a), make([]Fixed[T], b)
				for _, op := range batchOperations[T]() {
					out := make([]Fixed[T], n)
					for i := range out {
						out[i] = ExactN[T](1, 7)
					}
					checkBatchError(t, op.batch(left, right, out), a, b, n)
					for _, v := range out {
						checkBatchFixed(t, v, ExactN[T](1, 7))
					}
				}
				out := make([]T, n)
				for i := range out {
					out[i] = 7
				}
				checkBatchError(t, CovarianceBatch(left, right, out), a, b, n)
				for _, v := range out {
					checkBatchNumber(t, v, T(7))
				}
				if a != n {
					checkBatchError(t, VarianceBatch(left, out), a, a, n)
					for _, v := range out {
						checkBatchNumber(t, v, T(7))
					}
				}
			}
		}
	}
}

// Given unequal lengths, when any batch runs, then it reports all lengths before writing.
func TestBatchMismatch(t *testing.T) {
	testBatchMismatch[float32](t)
	testBatchMismatch[float64](t)
}

func ExampleAddBatch() {
	a, b := []Fixed[float64]{ExactN[float64](1, 6)}, []Fixed[float64]{ExactN[float64](1, 2)}
	out := make([]Fixed[float64], 1)
	for _, op := range batchOperations[float64]() {
		if err := op.batch(a, b, out); err != nil {
			panic(err)
		}
		fmt.Println(out[0].Nominal())
	}
	// Output:
	// 8
	// 4
	// 12
	// 3
}

func ExampleCovarianceBatch() {
	x, _ := InputN[float64](1, 0, 6, 2)
	a, out := []Fixed[float64]{x}, make([]float64, 1)
	if err := CovarianceBatch(a, a, out); err != nil {
		panic(err)
	}
	fmt.Println(out)
	if err := VarianceBatch(a, out); err != nil {
		panic(err)
	}
	fmt.Println(out)
	// Output:
	// [4]
	// [4]
}
