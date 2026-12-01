package uncertain

import "math"

// Port of Rust crate libm 0.2.16, used under MIT OR Apache-2.0.
// hypot: src/math/hypot.rs (origin musl src/math/hypot.c).
// hypotf: src/math/hypotf.rs (origin musl src/math/hypotf.c).
// sq: splitting helper in src/math/hypot.rs.
//
// Copyright (c) 2018 Jorge Aparicio
// Copyright (c) 2005-2020 Rich Felker, et al.
//
// Permission is hereby granted, free of charge, to any person obtaining a copy
// of this software and associated documentation files (the "Software"), to deal
// in the Software without restriction, including without limitation the rights
// to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
// copies of the Software, and to permit persons to whom the Software is
// furnished to do so, subject to the following conditions:
//
// The above copyright notice and this permission notice shall be included in all
// copies or substantial portions of the Software.
//
// THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
// IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
// FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
// AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
// LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
// OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
// SOFTWARE.

const hypotSplit = 134217728.0 + 1.0 // 0x1p27 + 1

// sq splits x*x into (hi, lo). Each product that feeds a sum is rounded first.
func sq(x float64) (float64, float64) {
	xc := x * hypotSplit
	xh := x - xc + xc
	xl := x - xh
	hi := x * x
	lo := float64(xh*xh) + (-hi)
	lo = float64(2*xh*xl) + lo
	lo = float64(xl*xl) + lo
	return hi, lo
}

// hypot is src/math/hypot.rs. Signs are cleared; NaN beside Inf follows musl.
func hypot(x, y float64) float64 {
	x1p700 := math.Float64frombits(0x6bb0000000000000)  // 2^700
	x1pM700 := math.Float64frombits(0x1430000000000000) // 2^-700
	uxi := math.Float64bits(x)
	uyi := math.Float64bits(y)
	uxi &= ^uint64(0) >> 1 // -1i64 as u64 >> 1
	uyi &= ^uint64(0) >> 1
	if uxi < uyi {
		uxi, uyi = uyi, uxi
	}
	ex := int64(uxi >> 52)
	ey := int64(uyi >> 52)
	x = math.Float64frombits(uxi)
	y = math.Float64frombits(uyi)
	if ey == 0x7ff {
		return y
	}
	if ex == 0x7ff || uyi == 0 {
		return x
	}
	if ex-ey > 64 {
		return x + y
	}
	z := 1.0
	if ex > 0x3ff+510 {
		z = x1p700
		x *= x1pM700
		y *= x1pM700
	} else if ey < 0x3ff-450 {
		z = x1pM700
		x *= x1p700
		y *= x1p700
	}
	hx, lx := sq(x)
	hy, ly := sq(y)
	sum := ly + lx
	sum += hy
	sum += hx
	return z * math.Sqrt(sum)
}

// hypotf is src/math/hypotf.rs. The square root argument is rounded to float32.
func hypotf(x, y float32) float32 {
	x1p90 := math.Float32frombits(0x6c800000)  // 2^90
	x1pM90 := math.Float32frombits(0x12800000) // 2^-90
	uxi := math.Float32bits(x)
	uyi := math.Float32bits(y)
	uxi &= ^uint32(0) >> 1 // -1i32 as u32 >> 1
	uyi &= ^uint32(0) >> 1
	if uxi < uyi {
		uxi, uyi = uyi, uxi
	}
	x = math.Float32frombits(uxi)
	y = math.Float32frombits(uyi)
	if uyi == 0xff<<23 {
		return y
	}
	if uxi >= 0xff<<23 || uyi == 0 || uxi-uyi >= 25<<23 {
		return x + y
	}
	z := float32(1)
	if uxi >= (0x7f+60)<<23 {
		z = x1p90
		x *= x1pM90
		y *= x1pM90
	} else if uyi < (0x7f-60)<<23 {
		z = x1pM90
		x *= x1p90
		y *= x1p90
	}
	sum := float64(float64(x)*float64(x)) + float64(float64(y)*float64(y))
	return z * float32(math.Sqrt(float64(float32(sum))))
}
