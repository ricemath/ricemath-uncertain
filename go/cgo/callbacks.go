//go:build cgo && ricemath_capi

package uncertaincgo

// #include "ricemath_uncertain.h"
import "C"

import (
	"runtime/cgo"
	"unsafe"
)

//export goMonteCarlo
func goMonteCarlo(x *C.double, n C.size_t, data unsafe.Pointer) C.double {
	f := cgo.Handle(*(*C.uintptr_t)(data)).Value().(func([]float64) float64)
	// C owns the slice; it is valid only during this call.
	return C.double(f(unsafe.Slice((*float64)(unsafe.Pointer(x)), int(n))))
}
