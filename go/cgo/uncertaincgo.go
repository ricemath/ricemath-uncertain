//go:build cgo

package uncertaincgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_uncertain_capi.a -ldl -lpthread -lm
#include "ricemath_uncertain.h"
extern double goMonteCarlo(double *, size_t, void *);
static double callback(const double *x, size_t n, void *data) { return goMonteCarlo((double *)x, n, data); }
static int32_t unary(int op, const rm_uncertain *x, rm_uncertain **out) {
 switch (op) {
 case 0: return rm_uncertain_clone(x, out);
 case 1: return rm_uncertain_neg(x, out);
 case 2: return rm_uncertain_exp(x, out);
 case 3: return rm_uncertain_exp2(x, out);
 case 4: return rm_uncertain_exp_m1(x, out);
 case 5: return rm_uncertain_ln(x, out);
 case 6: return rm_uncertain_ln_1p(x, out);
 case 7: return rm_uncertain_log10(x, out);
 case 8: return rm_uncertain_log2(x, out);
 case 9: return rm_uncertain_sqrt(x, out);
 case 10: return rm_uncertain_cbrt(x, out);
 case 11: return rm_uncertain_sin(x, out);
 case 12: return rm_uncertain_cos(x, out);
 case 13: return rm_uncertain_tan(x, out);
 case 14: return rm_uncertain_asin(x, out);
 case 15: return rm_uncertain_acos(x, out);
 case 16: return rm_uncertain_atan(x, out);
 case 17: return rm_uncertain_sinh(x, out);
 case 18: return rm_uncertain_cosh(x, out);
 case 19: return rm_uncertain_tanh(x, out);
 case 20: return rm_uncertain_asinh(x, out);
 case 21: return rm_uncertain_acosh(x, out);
 case 22: return rm_uncertain_atanh(x, out);
 case 23: return rm_uncertain_abs(x, out);
 case 24: return rm_uncertain_erf(x, out);
 case 25: return rm_uncertain_erfc(x, out);
 case 26: return rm_uncertain_gamma(x, out);
 default: return RM_UNCERTAIN_UNKNOWN_ERROR;
 }
}
static int32_t binary(int op, const rm_uncertain *x, const rm_uncertain *y, rm_uncertain **out) {
 switch (op) {
 case 0: return rm_uncertain_add(x, y, out);
 case 1: return rm_uncertain_sub(x, y, out);
 case 2: return rm_uncertain_mul(x, y, out);
 case 3: return rm_uncertain_div(x, y, out);
 case 4: return rm_uncertain_pow(x, y, out);
 case 5: return rm_uncertain_atan2(x, y, out);
 case 6: return rm_uncertain_hypot(x, y, out);
 default: return RM_UNCERTAIN_UNKNOWN_ERROR;
 }
}
static int32_t scalar(int op, const rm_uncertain *x, double a, rm_uncertain **out) {
 switch (op) {
 case 0: return rm_uncertain_log(x, a, out);
 case 1: return rm_uncertain_powf(x, a, out);
 default: return rm_uncertain_powi(x, (int32_t)a, out);
 }
}
static int32_t inspect(int op, const rm_uncertain *x, const rm_uncertain *y, double *out) {
 switch (op) {
 case 0: return rm_uncertain_nominal(x, out);
 case 1: return rm_uncertain_std_dev(x, out);
 case 2: return rm_uncertain_variance(x, out);
 case 3: return rm_uncertain_covariance(x, y, out);
 default: return rm_uncertain_correlation(x, y, out);
 }
}
*/
import "C"

import (
	"fmt"
	"math"
	"runtime"
	"runtime/cgo"
	"unsafe"

	uncertain "github.com/ricemath/ricemath-uncertain-rust/go"
)

// Value owns a C handle. Copies share ownership; Clone creates a separate owner.
// The zero value is closed. Synchronize Close with all uses of any copy.
type (
	Value struct{ owner *owned }
	owned struct {
		p       *C.rm_uncertain
		cleanup runtime.Cleanup
	}
)

func statusError(code C.int32_t) error {
	switch code {
	case C.RM_UNCERTAIN_OK:
		return nil
	case C.RM_UNCERTAIN_INVALID_STD_DEV:
		return uncertain.ErrInvalidStdDev
	case C.RM_UNCERTAIN_DIMENSION_MISMATCH:
		return uncertain.ErrDimensionMismatch
	case C.RM_UNCERTAIN_NON_FINITE_COVARIANCE:
		return uncertain.ErrNonFiniteCovariance
	case C.RM_UNCERTAIN_NOT_SYMMETRIC:
		return uncertain.ErrNotSymmetric
	case C.RM_UNCERTAIN_NOT_POSITIVE_SEMIDEFINITE:
		return uncertain.ErrNotPositiveSemidefinite
	case C.RM_UNCERTAIN_VAR_ID_EXHAUSTED:
		return uncertain.ErrVarIDExhausted
	default:
		return fmt.Errorf("rm_uncertain: %s", C.GoString(C.rm_uncertain_status_name(code)))
	}
}

func check(code C.int32_t) {
	if err := statusError(code); err != nil {
		panic(err)
	}
}

func adopt(p *C.rm_uncertain) Value {
	o := &owned{p: p}
	o.cleanup = runtime.AddCleanup(o, func(p *C.rm_uncertain) { C.rm_uncertain_free(p) }, p)
	return Value{o}
}

func (v Value) pointer() *C.rm_uncertain {
	if v.owner == nil || v.owner.p == nil {
		panic("rm_uncertain: closed Value")
	}
	return v.owner.p
}

// Close releases the handle immediately. Repeated calls, including on copies, do nothing.
func (v Value) Close() {
	if v.owner != nil && v.owner.p != nil {
		v.owner.cleanup.Stop()
		C.rm_uncertain_free(v.owner.p)
		v.owner.p = nil
	}
}

// New constructs an independent input, or returns the corresponding uncertain error.
func New(nominal, stdDev float64) (Value, error) {
	var p *C.rm_uncertain
	if err := statusError(C.rm_uncertain_new(C.double(nominal), C.double(stdDev), &p)); err != nil {
		return Value{}, err
	}
	return adopt(p), nil
}

// Exact constructs a value without uncertain inputs.
func Exact(x float64) Value {
	var p *C.rm_uncertain
	check(C.rm_uncertain_exact(C.double(x), &p))
	return adopt(p)
}

func (v Value) unary(op C.int) Value {
	defer runtime.KeepAlive(v)
	var p *C.rm_uncertain
	check(C.unary(op, v.pointer(), &p))
	return adopt(p)
}

func (v Value) binary(op C.int, b Value) Value {
	defer runtime.KeepAlive(v)
	defer runtime.KeepAlive(b)
	var p *C.rm_uncertain
	check(C.binary(op, v.pointer(), b.pointer(), &p))
	return adopt(p)
}

func (v Value) scalar(op C.int, x float64) Value {
	defer runtime.KeepAlive(v)
	var p *C.rm_uncertain
	check(C.scalar(op, v.pointer(), C.double(x), &p))
	return adopt(p)
}

func inspect(op C.int, v, b Value) float64 {
	defer runtime.KeepAlive(v)
	defer runtime.KeepAlive(b)
	var out C.double
	var other *C.rm_uncertain
	if op >= 3 {
		other = b.pointer()
	}
	check(C.inspect(op, v.pointer(), other, &out))
	return float64(out)
}

// Clone returns the C library clone result with separate ownership.
func (v Value) Clone() Value { return v.unary(0) }

// Neg returns the C library neg result with separate ownership.
func (v Value) Neg() Value { return v.unary(1) }

// Exp returns the C library exp result with separate ownership.
func (v Value) Exp() Value { return v.unary(2) }

// Exp2 returns the C library exp2 result with separate ownership.
func (v Value) Exp2() Value { return v.unary(3) }

// ExpM1 returns the C library exp_m1 result with separate ownership.
func (v Value) ExpM1() Value { return v.unary(4) }

// Ln returns the C library ln result with separate ownership.
func (v Value) Ln() Value { return v.unary(5) }

// Ln1p returns the C library ln_1p result with separate ownership.
func (v Value) Ln1p() Value { return v.unary(6) }

// Log10 returns the C library log10 result with separate ownership.
func (v Value) Log10() Value { return v.unary(7) }

// Log2 returns the C library log2 result with separate ownership.
func (v Value) Log2() Value { return v.unary(8) }

// Sqrt returns the C library sqrt result with separate ownership.
func (v Value) Sqrt() Value { return v.unary(9) }

// Cbrt returns the C library cbrt result with separate ownership.
func (v Value) Cbrt() Value { return v.unary(10) }

// Sin returns the C library sin result with separate ownership.
func (v Value) Sin() Value { return v.unary(11) }

// Cos returns the C library cos result with separate ownership.
func (v Value) Cos() Value { return v.unary(12) }

// Tan returns the C library tan result with separate ownership.
func (v Value) Tan() Value { return v.unary(13) }

// Asin returns the C library asin result with separate ownership.
func (v Value) Asin() Value { return v.unary(14) }

// Acos returns the C library acos result with separate ownership.
func (v Value) Acos() Value { return v.unary(15) }

// Atan returns the C library atan result with separate ownership.
func (v Value) Atan() Value { return v.unary(16) }

// Sinh returns the C library sinh result with separate ownership.
func (v Value) Sinh() Value { return v.unary(17) }

// Cosh returns the C library cosh result with separate ownership.
func (v Value) Cosh() Value { return v.unary(18) }

// Tanh returns the C library tanh result with separate ownership.
func (v Value) Tanh() Value { return v.unary(19) }

// Asinh returns the C library asinh result with separate ownership.
func (v Value) Asinh() Value { return v.unary(20) }

// Acosh returns the C library acosh result with separate ownership.
func (v Value) Acosh() Value { return v.unary(21) }

// Atanh returns the C library atanh result with separate ownership.
func (v Value) Atanh() Value { return v.unary(22) }

// Abs returns the C library abs result with separate ownership.
func (v Value) Abs() Value { return v.unary(23) }

// Erf returns the C library erf result with separate ownership.
func (v Value) Erf() Value { return v.unary(24) }

// Erfc returns the C library erfc result with separate ownership.
func (v Value) Erfc() Value { return v.unary(25) }

// Gamma returns the C library gamma result with separate ownership.
func (v Value) Gamma() Value { return v.unary(26) }

// Add returns the C library add result with separate ownership.
func (v Value) Add(b Value) Value { return v.binary(0, b) }

// Sub returns the C library sub result with separate ownership.
func (v Value) Sub(b Value) Value { return v.binary(1, b) }

// Mul returns the C library mul result with separate ownership.
func (v Value) Mul(b Value) Value { return v.binary(2, b) }

// Div returns the C library div result with separate ownership.
func (v Value) Div(b Value) Value { return v.binary(3, b) }

// Pow returns the C library pow result with separate ownership.
func (v Value) Pow(b Value) Value { return v.binary(4, b) }

// Atan2 returns the C library atan2 result with separate ownership.
func (v Value) Atan2(b Value) Value { return v.binary(5, b) }

// Hypot returns the C library hypot result with separate ownership.
func (v Value) Hypot(b Value) Value { return v.binary(6, b) }

// Log returns the corresponding C library result.
func (v Value) Log(base float64) Value { return v.scalar(0, base) }

// Powf returns the corresponding C library result.
func (v Value) Powf(exponent float64) Value { return v.scalar(1, exponent) }

// Powi returns the corresponding C library result.
func (v Value) Powi(exponent int32) Value { return v.scalar(2, float64(exponent)) }

// Nominal inspects the C value.
func (v Value) Nominal() float64 { return inspect(0, v, Value{}) }

// StdDev inspects the C value.
func (v Value) StdDev() float64 { return inspect(1, v, Value{}) }

// Variance inspects the C value.
func (v Value) Variance() float64 { return inspect(2, v, Value{}) }

// Covariance returns the shared-input covariance.
func Covariance(a, b Value) float64 { return inspect(3, a, b) }

// Correlation returns the shared-input correlation.
func Correlation(a, b Value) float64 { return inspect(4, a, b) }

// Erf applies the C special function.
func Erf(v Value) Value { return v.Erf() }

// Erfc applies the C special function.
func Erfc(v Value) Value { return v.Erfc() }

// Gamma applies the C special function.
func Gamma(v Value) Value { return v.Gamma() }

// CorrelatedValues constructs separately owned values from a nested covariance matrix.
func CorrelatedValues(nominals []float64, covariance [][]float64) ([]Value, error) {
	n := len(nominals)
	if len(covariance) != n {
		return nil, uncertain.ErrDimensionMismatch
	}
	xs, cov := make([]C.double, max(1, n)), make([]C.double, max(1, n*n))
	for i, x := range nominals {
		if len(covariance[i]) != n {
			return nil, uncertain.ErrDimensionMismatch
		}
		xs[i] = C.double(x)
		for j, c := range covariance[i] {
			cov[i*n+j] = C.double(c)
		}
	}
	handles := make([]*C.rm_uncertain, max(1, n))
	if err := statusError(C.rm_uncertain_correlated_values(&xs[0], &cov[0], C.size_t(n), &handles[0])); err != nil {
		return nil, err
	}
	out := make([]Value, n)
	for i := range out {
		out[i] = adopt(handles[i])
	}
	return out, nil
}

func pointers(values []Value) []*C.rm_uncertain {
	out := make([]*C.rm_uncertain, max(1, len(values)))
	for i, v := range values {
		out[i] = v.pointer()
	}
	return out
}

// CovarianceMatrix returns a nested symmetric covariance matrix.
func CovarianceMatrix(values []Value) [][]float64 {
	defer runtime.KeepAlive(values)
	n := len(values)
	handles, flat := pointers(values), make([]C.double, max(1, n*n))
	check(C.rm_uncertain_covariance_matrix(&handles[0], C.size_t(n), &flat[0]))
	out := make([][]float64, n)
	for i := range out {
		out[i] = make([]float64, n)
		for j := range out[i] {
			out[i][j] = float64(flat[i*n+j])
		}
	}
	return out
}

// MonteCarlo samples through a Go callback. The callback must not retain its slice.
// Callback panics are rethrown after C returns; subsequent samples skip the callback.
func MonteCarlo(inputs []Value, f func([]float64) float64, samples int, seed uint64) uncertain.McResult {
	if samples <= 0 {
		return uncertain.McResult{Samples: samples, Mean: math.NaN(), StdDev: math.NaN(), Low: math.NaN(), High: math.NaN()}
	}
	defer runtime.KeepAlive(inputs)
	state := &callbackState{f: f}
	handle := cgo.NewHandle(state)
	defer handle.Delete()
	token := C.uintptr_t(handle)
	values := pointers(inputs)
	var result C.rm_uncertain_mc_result
	check(C.rm_uncertain_monte_carlo(&values[0], C.size_t(len(inputs)), C.rm_uncertain_mc_fn(C.callback), unsafe.Pointer(&token), C.size_t(samples), C.uint64_t(seed), &result))
	if state.panicked {
		panic(state.panicValue)
	}
	return uncertain.McResult{Samples: int(result.samples), Mean: float64(result.mean), StdDev: float64(result.std_dev), Low: float64(result.low), High: float64(result.high)}
}

// Version returns the linked C library's core version.
func Version() string { return C.GoString(C.rm_uncertain_version()) }
