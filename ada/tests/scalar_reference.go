// Independent scalar reference at the points used by the Go math tests.
package main

import (
	"fmt"
	"math"
)

func main() {
	unary := map[string]func(float64) float64{
		"exp": math.Exp, "exp2": math.Exp2, "exp_m1": math.Expm1,
		"ln": math.Log, "ln_1p": math.Log1p, "log10": math.Log10,
		"log2": math.Log2, "sqrt": math.Sqrt, "cbrt": math.Cbrt,
		"sin": math.Sin, "cos": math.Cos, "tan": math.Tan,
		"asin": math.Asin, "acos": math.Acos, "atan": math.Atan,
		"sinh": math.Sinh, "cosh": math.Cosh, "tanh": math.Tanh,
		"asinh": math.Asinh, "acosh": math.Acosh, "atanh": math.Atanh,
		"abs": math.Abs, "erf": math.Erf, "erfc": math.Erfc,
		"gamma": math.Gamma, "floor": math.Floor, "round": math.Round,
		"lgamma": func(x float64) float64 { v, _ := math.Lgamma(x); return v },
	}
	for name, f := range unary {
		x := 0.5
		if name == "acosh" {
			x = 1.5
		}
		if name == "abs" || name == "floor" || name == "round" {
			x = -0.5
		}
		fmt.Printf("%s %.17g 0 %.17g\n", name, x, f(x))
	}
	for name, f := range map[string]func(float64, float64) float64{
		"pow": math.Pow, "atan2": math.Atan2, "hypot": math.Hypot,
		"copysign": math.Copysign, "fmax": math.Max,
	} {
		fmt.Printf("%s 3.2 1.3 %.17g\n", name, f(3.2, 1.3))
	}
	for _, x := range []float64{math.Inf(1), math.Inf(-1), math.NaN(), 1000, -1000} {
		for name, f := range map[string]func(float64) float64{
			"exp": math.Exp, "sinh": math.Sinh, "cosh": math.Cosh,
		} {
			fmt.Printf("%s %.17g 0 %.17g\n", name, x, f(x))
		}
	}

}
