package uncertain

import (
	"math"
	"math/big"
	"os"
	"strings"
	"testing"
)

// Bits from libm 0.2.16 hypot / hypotf. Columns are x, y, result.
var hypotBits = [][3]uint64{
	{0x0, 0x0, 0x0},
	{0x0, 0x8000000000000000, 0x0},
	{0x8000000000000000, 0x0, 0x0},
	{0x8000000000000000, 0x8000000000000000, 0x0}, // zeros
	{0x3ff0000000000000, 0x0, 0x3ff0000000000000},
	{0x0, 0x3ff0000000000000, 0x3ff0000000000000},
	{0xbff0000000000000, 0x0, 0x3ff0000000000000},
	{0x4008000000000000, 0x4010000000000000, 0x4014000000000000}, // 3, 4
	{0xc008000000000000, 0x4010000000000000, 0x4014000000000000},
	{0x4008000000000000, 0xc010000000000000, 0x4014000000000000},
	{0xc008000000000000, 0xc010000000000000, 0x4014000000000000},
	{0x7e37e43c8800759c, 0x7e37e43c8800759c, 0x7e40e4d50f99b211}, // 1e300, 1e300
	{0x7e37e43c8800759c, 0xfe37e43c8800759c, 0x7e40e4d50f99b211},
	{0xfe37e43c8800759c, 0x7e37e43c8800759c, 0x7e40e4d50f99b211},
	{0x1, 0x0, 0x1},
	{0x1, 0x1, 0x1}, // subnormals
	{0x1, 0x8000000000000001, 0x1},
	{0x6bb0000000000000, 0x1430000000000000, 0x6bb0000000000000},
	{0x6bb0000000000000, 0x6bb0000000000000, 0x6bb6a09e667f3bcd},
	{0x1430000000000000, 0x1430000000000000, 0x1436a09e667f3bcd}, // 2^+-700
	{0xebb0000000000000, 0x1430000000000000, 0x6bb0000000000000},
	{0x7fefffffffffffff, 0x7fefffffffffffff, 0x7ff0000000000000},
	{0x10000000000000, 0x10000000000000, 0x16a09e667f3bcd},
	{0x3ff0000000000000, 0x3c32725dd1d243ac, 0x3ff0000000000000},
	{0x7ff0000000000000, 0x0, 0x7ff0000000000000},
	{0x7ff0000000000000, 0x3ff0000000000000, 0x7ff0000000000000},
	{0x7ff0000000000000, 0x7ff0000000000000, 0x7ff0000000000000},
	{0xfff0000000000000, 0x4008000000000000, 0x7ff0000000000000},
	{0x7ff8000000000001, 0x7ff0000000000000, 0x7ff0000000000000},
	{0x7ff0000000000000, 0x7ff8000000000001, 0x7ff0000000000000},
	{0xfff8000000000001, 0x7ff0000000000000, 0x7ff0000000000000},
	{0x7ff8000000000001, 0x3ff0000000000000, 0x7ff8000000000001}, // NaN, +Inf
	{0x3ff0000000000000, 0x7ff8000000000001, 0x7ff8000000000001},
	{0x7ff8000000000001, 0x7ff8000000000001, 0x7ff8000000000001},
	{0x5fd0000000000000, 0x3ff0000000000000, 0x5fd0000000000000},
	{0x5fe0000000000000, 0x3ff0000000000000, 0x5fe0000000000000},
	{0x3ff0000000000000, 0x23d0000000000000, 0x3ff0000000000000},
	{0x3ff0000000000000, 0x23c0000000000000, 0x3ff0000000000000},
	{0x7d00000000000000, 0x7900000000000000, 0x7d00000000000000},
	{0x7d00000000000000, 0x78f0000000000000, 0x7d00000000000000},
	{0x4014000000000000, 0x4028000000000000, 0x402a000000000000},
	{0x3ff0000000000000, 0x3ff0000000000000, 0x3ff6a09e667f3bcd},
}

var hypotfBits = [][3]uint32{
	{0x0, 0x0, 0x0},
	{0x0, 0x80000000, 0x0},
	{0x80000000, 0x0, 0x0},
	{0x80000000, 0x80000000, 0x0}, // zeros
	{0x3f800000, 0x0, 0x3f800000},
	{0x0, 0x3f800000, 0x3f800000},
	{0xbf800000, 0x0, 0x3f800000},
	{0x40400000, 0x40800000, 0x40a00000}, // 3, 4
	{0xc0400000, 0x40800000, 0x40a00000},
	{0x40400000, 0xc0800000, 0x40a00000},
	{0xc0400000, 0xc0800000, 0x40a00000},
	{0x7f800000, 0x7f800000, 0x7f800000}, // 1e300 -> +Inf
	{0x7f800000, 0xff800000, 0x7f800000},
	{0x1, 0x0, 0x1},
	{0x1, 0x1, 0x1},
	{0x1, 0x80000001, 0x1}, // subnormals
	{0x7f800000, 0x0, 0x7f800000},
	{0x7f800000, 0x7f800000, 0x7f800000},
	{0x0, 0x0, 0x0},
	{0x7f7fffff, 0x7f7fffff, 0x7f800000}, // 2^+-700 -> Inf, 0
	{0x800000, 0x800000, 0xb504f3},
	{0x3f800000, 0x219392ef, 0x3f800000},
	{0x7f800000, 0x3f800000, 0x7f800000},
	{0xff800000, 0x40400000, 0x7f800000},
	{0x7fc00001, 0x7f800000, 0x7f800000},
	{0x7f800000, 0x7fc00001, 0x7f800000},
	{0xffc00001, 0x7f800000, 0x7f800000},
	{0x7fc00001, 0x3f800000, 0x7fc00001}, // NaN, +Inf
	{0x3f800000, 0x7fc00001, 0x7fc00001},
	{0x7fc00001, 0x7fc00001, 0x7fc00001},
	{0x5d000000, 0x3f800000, 0x5d000000},
	{0x5d800000, 0x3f800000, 0x5d800000},
	{0x3f800000, 0x21800000, 0x3f800000},
	{0x3f800000, 0x21000000, 0x3f800000},
	{0x64000000, 0x58000000, 0x64000000},
	{0x64000000, 0x57800000, 0x64000000},
	{0x40a00000, 0x41400000, 0x41500000},
	{0x3f800000, 0x3f800000, 0x3fb504f3},
	{0x7e800000, 0x3f800000, 0x7e800000},
	{0xda24260, 0xda24260, 0xde57822},
}

func TestHypotLibmBits(t *testing.T) {
	if len(hypotBits) < 24 || len(hypotfBits) < 24 {
		t.Fatal("short table")
	}
	for i, row := range hypotBits {
		got := math.Float64bits(hypot(math.Float64frombits(row[0]), math.Float64frombits(row[1])))
		if got != row[2] {
			t.Fatalf("f64 %d: got %#x want %#x", i, got, row[2])
		}
	}
}

func TestHypotfLibmBits(t *testing.T) {
	for i, row := range hypotfBits {
		got := math.Float32bits(hypotf(math.Float32frombits(row[0]), math.Float32frombits(row[1])))
		if got != row[2] {
			t.Fatalf("f32 %d: got %#x want %#x", i, got, row[2])
		}
	}
}

func TestHypotWithinOneUlpOfOracle(t *testing.T) {
	differ, mathBeyondOne := 0, 0
	const n = 100001
	state := uint64(0x123456789abcdef)
	next := func() float64 {
		state = state*6364136223846793005 + 1
		return math.Float64frombits(state &^ (1 << 63))
	}
	for range n {
		x, y := next(), next()
		got, want := hypot(x, y), hypotOracle(x, y)
		if ulpDistance(got, want) > 1 {
			t.Fatalf("ulp %x %x -> %x vs %x", math.Float64bits(x), math.Float64bits(y), math.Float64bits(got), math.Float64bits(want))
		}
		standard := math.Hypot(x, y)
		if ulpDistance(standard, want) > 1 {
			mathBeyondOne++
		}
		if math.Float64bits(got) != math.Float64bits(standard) && !(math.IsNaN(got) && math.IsNaN(standard)) {
			differ++
		}
	}
	t.Logf("pairs whose bits differ from math.Hypot: %d of %d; math.Hypot more than 1 ulp from oracle: %d", differ, n, mathBeyondOne)
}

// hypotOracle rounds a 256-bit norm once to binary64 without intermediate overflow.
func hypotOracle(x, y float64) float64 {
	if math.IsInf(x, 0) || math.IsInf(y, 0) {
		return math.Inf(1)
	}
	if math.IsNaN(x) || math.IsNaN(y) {
		return math.NaN()
	}
	a := new(big.Float).SetPrec(256).SetFloat64(x)
	b := new(big.Float).SetPrec(256).SetFloat64(y)
	a.Mul(a, a)
	b.Mul(b, b)
	a.Add(a, b)
	a.Sqrt(a)
	result, _ := a.Float64()
	return result
}

func TestHypotLibmRegression(t *testing.T) {
	x, y := math.Float64frombits(0x6cdc85b80e148910), math.Float64frombits(0x6bb772cb2feb07d1)
	if got := math.Float64bits(hypot(x, y)); got != 0x6cdc85b80e152348 {
		t.Fatalf("got %#x, want 0x6cdc85b80e152348", got)
	}
}

func ulpDistance(a, b float64) uint64 {
	if math.IsNaN(a) || math.IsNaN(b) {
		if math.IsNaN(a) && math.IsNaN(b) {
			return 0
		}
		return math.MaxUint64
	}
	ab, bb := math.Float64bits(a), math.Float64bits(b)
	if ab < bb {
		return bb - ab
	}
	return ab - bb
}

func TestHypotSourceNotice(t *testing.T) {
	text, err := os.ReadFile("libm.go")
	if err != nil {
		t.Fatal(err)
	}
	body := string(text)
	for _, needle := range []string{"src/math/hypot.rs", "src/math/hypotf.rs", "Permission is hereby granted", "Apache-2.0"} {
		if !strings.Contains(body, needle) {
			t.Fatal(needle)
		}
	}
	for i, line := range strings.Split(body, "\n") {
		code, _, _ := strings.Cut(line, "//")
		if strings.Contains(code, "*") && strings.Contains(code, "+") && !strings.Contains(code, "float64(") {
			t.Fatalf("line %d: %s", i+1, line)
		}
	}
}
