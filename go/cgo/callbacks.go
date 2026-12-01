//go:build cgo

package uncertaincgo

/*
#include "ricemath_uncertain.h"
*/
import "C"

import (
	"math"
	"runtime/cgo"
	"unsafe"
)

type callbackState struct {
	f          func([]float64) float64
	panicValue any
}

//export goMonteCarlo
func goMonteCarlo(x *C.double, n C.size_t, data unsafe.Pointer) (result C.double) {
	state := cgo.Handle(*(*C.uintptr_t)(data)).Value().(*callbackState)
	result = C.double(math.NaN())
	if state.panicValue != nil {
		return result
	}
	defer func() {
		if p := recover(); p != nil {
			state.panicValue = p
		}
	}()
	// The C-owned array contains doubles and is valid only during this callback.
	values := unsafe.Slice((*float64)(unsafe.Pointer(x)), int(n))
	return C.double(state.f(values))
}
