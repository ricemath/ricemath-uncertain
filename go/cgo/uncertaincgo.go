//go:build cgo

package uncertaincgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_uncertain_capi.a -ldl -lpthread -lm
#include "ricemath_uncertain.h"
extern double goMonteCarlo(double *, size_t, void *);
static double callback(const double *x, size_t n, void *data) { return goMonteCarlo((double *)x, n, data); }
typedef struct { rm_uncertain_mc_result result; int32_t status; } mc_result;
static mc_result monte_carlo(rm_uncertain *const *inputs, size_t n, uintptr_t token, size_t samples, uint64_t seed) { mc_result r = {0}; r.status = rm_uncertain_monte_carlo(inputs, n, callback, &token, samples, seed, &r.result); return r; }
typedef int32_t (*unary_fn)(const rm_uncertain *, rm_uncertain **);
typedef int32_t (*binary_fn)(const rm_uncertain *, const rm_uncertain *, rm_uncertain **);
static const unary_fn unary_ops[] = {rm_uncertain_clone,rm_uncertain_neg,rm_uncertain_exp,rm_uncertain_exp2,rm_uncertain_exp_m1,rm_uncertain_ln,rm_uncertain_ln_1p,rm_uncertain_log10,rm_uncertain_log2,rm_uncertain_sqrt,rm_uncertain_cbrt,rm_uncertain_sin,rm_uncertain_cos,rm_uncertain_tan,rm_uncertain_asin,rm_uncertain_acos,rm_uncertain_atan,rm_uncertain_sinh,rm_uncertain_cosh,rm_uncertain_tanh,rm_uncertain_asinh,rm_uncertain_acosh,rm_uncertain_atanh,rm_uncertain_abs,rm_uncertain_erf,rm_uncertain_erfc,rm_uncertain_gamma};
static const binary_fn binary_ops[] = {rm_uncertain_add,rm_uncertain_sub,rm_uncertain_mul,rm_uncertain_div,rm_uncertain_pow,rm_uncertain_atan2,rm_uncertain_hypot};
typedef struct { rm_uncertain *p; int32_t status; } value_result;
static value_result apply(int op, const rm_uncertain *a, const rm_uncertain *b, double x, double y) { value_result r = {NULL, RM_UNCERTAIN_UNKNOWN_ERROR}; if (op >= 0 && op < 27) r.status = unary_ops[op](a, &r.p); else if (op >= 100 && op < 107) r.status = binary_ops[op-100](a, b, &r.p); else if (op == 200) r.status = rm_uncertain_log(a, x, &r.p); else if (op == 201) r.status = rm_uncertain_powf(a, x, &r.p); else if (op == 202) r.status = rm_uncertain_powi(a, (int32_t)x, &r.p); else if (op == 300) r.status = rm_uncertain_new(x, y, &r.p); else if (op == 301) r.status = rm_uncertain_exact(x, &r.p); return r; }
static int32_t inspect(int op, const rm_uncertain *x, const rm_uncertain *y, double *out) { if (op == 0) return rm_uncertain_nominal(x, out); if (op == 1) return rm_uncertain_std_dev(x, out); if (op == 2) return rm_uncertain_variance(x, out); return op == 3 ? rm_uncertain_covariance(x,y,out) : rm_uncertain_correlation(x,y,out); }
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
// Its promoted methods match the pure Go arithmetic and math API and return separately owned results.
// The zero value is closed. Synchronize Close with all uses of any copy.
type (
	Value struct{ *value }
	value struct {
		p       *C.rm_uncertain
		cleanup runtime.Cleanup
	}
)

var statusErrors = [...]error{nil, uncertain.ErrInvalidStdDev, uncertain.ErrDimensionMismatch, uncertain.ErrNonFiniteCovariance, uncertain.ErrNotSymmetric, nil, nil, nil, uncertain.ErrNotPositiveSemidefinite, uncertain.ErrVarIDExhausted}

func statusError(code C.int32_t) error {
	if code >= 0 && int(code) < len(statusErrors) {
		if code == C.RM_UNCERTAIN_OK || statusErrors[code] != nil {
			return statusErrors[code]
		}
	}
	return fmt.Errorf("rm_uncertain: %s", C.GoString(C.rm_uncertain_status_name(code)))
}
func check(code C.int32_t) { must(0, statusError(code)) }
func adopt(p *C.rm_uncertain) Value {
	o := &value{p: p}
	o.cleanup = runtime.AddCleanup(o, func(p *C.rm_uncertain) { C.rm_uncertain_free(p) }, p)
	return Value{o}
}

func (v *value) pointer() *C.rm_uncertain {
	if v == nil {
		return nil
	}
	return v.p
}

// Close releases the handle immediately. Repeated calls, including on copies, do nothing.
func (v *value) Close() {
	if v != nil && v.p != nil {
		v.cleanup.Stop()
		C.rm_uncertain_free(v.p)
		v.p = nil
	}
}

// New constructs an independent input, or returns the corresponding uncertain error.
func New(nominal, stdDev float64) (Value, error) { return Value{}.call(300, Value{}, nominal, stdDev) }

// Exact constructs a value without uncertain inputs.
func Exact(x float64) Value { return must(Value{}.call(301, Value{}, x, 0)) }

func must[T any](v T, err error) T {
	if err != nil {
		panic(err)
	}
	return v
}

func (v *value) call(op C.int, b Value, x, y float64) (Value, error) {
	defer runtime.KeepAlive(v)
	defer runtime.KeepAlive(b)
	r := C.apply(op, v.pointer(), b.pointer(), C.double(x), C.double(y))
	if err := statusError(r.status); err != nil {
		return Value{}, err
	}
	return adopt(r.p), nil
}
func (v *value) operation(op C.int, b Value, x float64) Value { return must(v.call(op, b, x, 0)) }
func inspect(op C.int, v, b Value) float64 {
	defer runtime.KeepAlive(v)
	defer runtime.KeepAlive(b)
	var out C.double
	check(C.inspect(op, v.pointer(), b.pointer(), &out))
	return float64(out)
}
func (v *value) Clone() Value                { return v.operation(0, Value{}, 0) }
func (v *value) Neg() Value                  { return v.operation(1, Value{}, 0) }
func (v *value) Exp() Value                  { return v.operation(2, Value{}, 0) }
func (v *value) Exp2() Value                 { return v.operation(3, Value{}, 0) }
func (v *value) ExpM1() Value                { return v.operation(4, Value{}, 0) }
func (v *value) Ln() Value                   { return v.operation(5, Value{}, 0) }
func (v *value) Ln1p() Value                 { return v.operation(6, Value{}, 0) }
func (v *value) Log10() Value                { return v.operation(7, Value{}, 0) }
func (v *value) Log2() Value                 { return v.operation(8, Value{}, 0) }
func (v *value) Sqrt() Value                 { return v.operation(9, Value{}, 0) }
func (v *value) Cbrt() Value                 { return v.operation(10, Value{}, 0) }
func (v *value) Sin() Value                  { return v.operation(11, Value{}, 0) }
func (v *value) Cos() Value                  { return v.operation(12, Value{}, 0) }
func (v *value) Tan() Value                  { return v.operation(13, Value{}, 0) }
func (v *value) Asin() Value                 { return v.operation(14, Value{}, 0) }
func (v *value) Acos() Value                 { return v.operation(15, Value{}, 0) }
func (v *value) Atan() Value                 { return v.operation(16, Value{}, 0) }
func (v *value) Sinh() Value                 { return v.operation(17, Value{}, 0) }
func (v *value) Cosh() Value                 { return v.operation(18, Value{}, 0) }
func (v *value) Tanh() Value                 { return v.operation(19, Value{}, 0) }
func (v *value) Asinh() Value                { return v.operation(20, Value{}, 0) }
func (v *value) Acosh() Value                { return v.operation(21, Value{}, 0) }
func (v *value) Atanh() Value                { return v.operation(22, Value{}, 0) }
func (v *value) Abs() Value                  { return v.operation(23, Value{}, 0) }
func (v *value) Erf() Value                  { return v.operation(24, Value{}, 0) }
func (v *value) Erfc() Value                 { return v.operation(25, Value{}, 0) }
func (v *value) Gamma() Value                { return v.operation(26, Value{}, 0) }
func (v *value) Add(b Value) Value           { return v.operation(100, b, 0) }
func (v *value) Sub(b Value) Value           { return v.operation(101, b, 0) }
func (v *value) Mul(b Value) Value           { return v.operation(102, b, 0) }
func (v *value) Div(b Value) Value           { return v.operation(103, b, 0) }
func (v *value) Pow(b Value) Value           { return v.operation(104, b, 0) }
func (v *value) Atan2(b Value) Value         { return v.operation(105, b, 0) }
func (v *value) Hypot(b Value) Value         { return v.operation(106, b, 0) }
func (v *value) Log(base float64) Value      { return v.operation(200, Value{}, base) }
func (v *value) Powf(exponent float64) Value { return v.operation(201, Value{}, exponent) }
func (v *value) Powi(exponent int32) Value   { return v.operation(202, Value{}, float64(exponent)) }
func (v *value) Nominal() float64            { return inspect(0, Value{v}, Value{}) }
func (v *value) StdDev() float64             { return inspect(1, Value{v}, Value{}) }
func (v *value) Variance() float64           { return inspect(2, Value{v}, Value{}) }

// Covariance returns the corresponding C library result.
func Covariance(a, b Value) float64 { return inspect(3, a, b) }

// Correlation returns the corresponding C library result.
func Correlation(a, b Value) float64 { return inspect(4, a, b) }

// Erf returns the corresponding C library result.
func Erf(v Value) Value { return v.Erf() }

// Erfc returns the corresponding C library result.
func Erfc(v Value) Value { return v.Erfc() }

// Gamma returns the corresponding C library result.
func Gamma(v Value) Value { return v.Gamma() }

// CorrelatedValues constructs separately owned values from a nested covariance matrix.
func CorrelatedValues(nominals []float64, covariance [][]float64) ([]Value, error) {
	n := len(nominals)
	if len(covariance) != n {
		return nil, uncertain.ErrDimensionMismatch
	}
	xs, cov := append(append([]float64{}, nominals...), 0), make([]float64, max(1, n*n))
	for i := range nominals {
		if len(covariance[i]) != n {
			return nil, uncertain.ErrDimensionMismatch
		}
		copy(cov[i*n:], covariance[i])
	}
	handles := make([]*C.rm_uncertain, max(1, n))
	if err := statusError(C.rm_uncertain_correlated_values((*C.double)(unsafe.Pointer(&xs[0])), (*C.double)(unsafe.Pointer(&cov[0])), C.size_t(n), &handles[0])); err != nil {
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
	handles, flat := pointers(values), make([]float64, max(1, n*n))
	check(C.rm_uncertain_covariance_matrix(&handles[0], C.size_t(n), (*C.double)(unsafe.Pointer(&flat[0]))))
	out := make([][]float64, n)
	for i := range out {
		out[i] = flat[i*n : (i+1)*n : (i+1)*n]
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
	r := C.monte_carlo(unsafe.SliceData(values), C.size_t(len(inputs)), token, C.size_t(samples), C.uint64_t(seed))
	check(r.status)
	result := r.result
	if state.panicValue != nil {
		panic(state.panicValue)
	}
	return uncertain.McResult{Samples: int(result.samples), Mean: float64(result.mean), StdDev: float64(result.std_dev), Low: float64(result.low), High: float64(result.high)}
}

// Version returns the linked C library's core version.
func Version() string { return C.GoString(C.rm_uncertain_version()) }
