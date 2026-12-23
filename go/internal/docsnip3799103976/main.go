package main

import (
	"fmt"

	uncertain "ricemath.com/uncertain"
)

func ex0() {
	x, err := uncertain.New(3, 0.4)
	if err != nil {
		panic(err)
	}
	fmt.Printf("%.3g +/- %.3g\n", x.Nominal(), x.StdDev())
}

func ex1() {
	c := uncertain.Exact(2.5)
	fmt.Printf("%.3g +/- %.3g\n", c.Nominal(), c.StdDev())
}

func ex2() {
	x, _ := uncertain.New(3, 0.4)
	fmt.Println(x.Nominal())
}

func ex3() {
	x, _ := uncertain.New(3, 0.4)
	fmt.Printf("%.3g\n", x.StdDev())
}

func ex4() {
	x, _ := uncertain.New(3, 0.4)
	fmt.Printf("%.3g\n", x.Variance())
}

func ex5() {
	x, _ := uncertain.New(3, 0.4)
	y := x.MulFloat(2)
	fmt.Println(y.Derivatives()[0].Value)
}

func ex6() {
	x, _ := uncertain.New(3, 0.4)
	w, _ := uncertain.New(2, 0.3)
	z := x.Add(w)
	fmt.Printf("%.4g +/- %.2g\n", z.Nominal(), z.StdDev())
}

func ex7() {
	x, _ := uncertain.New(3, 0.4)
	w, _ := uncertain.New(2, 0.3)
	z := x.Sub(w)
	fmt.Printf("%.4g +/- %.2g\n", z.Nominal(), z.StdDev())
}

func ex8() {
	x, _ := uncertain.New(3, 0.4)
	w, _ := uncertain.New(2, 0.3)
	z := x.Mul(w)
	fmt.Printf("%.4g +/- %.2g\n", z.Nominal(), z.StdDev())
}

func ex9() {
	x, _ := uncertain.New(3, 0.4)
	w, _ := uncertain.New(2, 0.3)
	z := x.Div(w)
	fmt.Printf("%.4g +/- %.2g\n", z.Nominal(), z.StdDev())
}

func ex10() {
	x, _ := uncertain.New(3, 0.4)
	y := x.Neg()
	fmt.Printf("%.4g +/- %.2g\n", y.Nominal(), y.StdDev())
}

func ex11() {
	x, _ := uncertain.New(3, 0.4)
	y := x.AddFloat(2)
	fmt.Printf("%.4g +/- %.2g\n", y.Nominal(), y.StdDev())
}

func ex12() {
	x, _ := uncertain.New(3, 0.4)
	y := x.SubFloat(2)
	fmt.Printf("%.4g +/- %.2g\n", y.Nominal(), y.StdDev())
}

func ex13() {
	x, _ := uncertain.New(3, 0.4)
	y := x.MulFloat(2)
	fmt.Printf("%.4g +/- %.2g\n", y.Nominal(), y.StdDev())
}

func ex14() {
	x, _ := uncertain.New(3, 0.4)
	y := x.DivFloat(2)
	fmt.Printf("%.4g +/- %.2g\n", y.Nominal(), y.StdDev())
}

func ex15() {
	x, _ := uncertain.New(1, 0.01)
	y := x.Exp()
	fmt.Printf("%.4g +/- %.2g\n", y.Nominal(), y.StdDev())
}

func ex16() {
	x, _ := uncertain.New(3, 0.01)
	y := x.Exp2()
	fmt.Printf("%.4g +/- %.2g\n", y.Nominal(), y.StdDev())
}

func ex17() {
	x, _ := uncertain.New(0.1, 0.01)
	y := x.ExpM1()
	fmt.Printf("%.4g +/- %.2g\n", y.Nominal(), y.StdDev())
}

func ex18() {
	x, _ := uncertain.New(2, 0.01)
	y := x.Ln()
	fmt.Printf("%.4g +/- %.2g\n", y.Nominal(), y.StdDev())
}

func ex19() {
	x, _ := uncertain.New(0.5, 0.01)
	y := x.Ln1p()
	fmt.Printf("%.4g +/- %.2g\n", y.Nominal(), y.StdDev())
}

func ex20() {
	x, _ := uncertain.New(100, 0.01)
	y := x.Log10()
	fmt.Printf("%.4g +/- %.2g\n", y.Nominal(), y.StdDev())
}

func ex21() {
	x, _ := uncertain.New(8, 0.01)
	y := x.Log2()
	fmt.Printf("%.4g +/- %.2g\n", y.Nominal(), y.StdDev())
}

func ex22() {
	x, _ := uncertain.New(4, 0.01)
	y := x.Sqrt()
	fmt.Printf("%.4g +/- %.2g\n", y.Nominal(), y.StdDev())
}

func ex23() {
	x, _ := uncertain.New(8, 0.01)
	y := x.Cbrt()
	fmt.Printf("%.4g +/- %.2g\n", y.Nominal(), y.StdDev())
}

func ex24() {
	x, _ := uncertain.New(0.5, 0.01)
	y := x.Sin()
	fmt.Printf("%.4g +/- %.2g\n", y.Nominal(), y.StdDev())
}

func ex25() {
	x, _ := uncertain.New(0.5, 0.01)
	y := x.Cos()
	fmt.Printf("%.4g +/- %.2g\n", y.Nominal(), y.StdDev())
}

func ex26() {
	x, _ := uncertain.New(0.5, 0.01)
	y := x.Tan()
	fmt.Printf("%.4g +/- %.2g\n", y.Nominal(), y.StdDev())
}

func ex27() {
	x, _ := uncertain.New(0.5, 0.01)
	y := x.Asin()
	fmt.Printf("%.4g +/- %.2g\n", y.Nominal(), y.StdDev())
}

func ex28() {
	x, _ := uncertain.New(0.5, 0.01)
	y := x.Acos()
	fmt.Printf("%.4g +/- %.2g\n", y.Nominal(), y.StdDev())
}

func ex29() {
	x, _ := uncertain.New(0.5, 0.01)
	y := x.Atan()
	fmt.Printf("%.4g +/- %.2g\n", y.Nominal(), y.StdDev())
}

func ex30() {
	x, _ := uncertain.New(0.5, 0.01)
	y := x.Sinh()
	fmt.Printf("%.4g +/- %.2g\n", y.Nominal(), y.StdDev())
}

func ex31() {
	x, _ := uncertain.New(0.5, 0.01)
	y := x.Cosh()
	fmt.Printf("%.4g +/- %.2g\n", y.Nominal(), y.StdDev())
}

func ex32() {
	x, _ := uncertain.New(0.5, 0.01)
	y := x.Tanh()
	fmt.Printf("%.4g +/- %.2g\n", y.Nominal(), y.StdDev())
}

func ex33() {
	x, _ := uncertain.New(0.5, 0.01)
	y := x.Asinh()
	fmt.Printf("%.4g +/- %.2g\n", y.Nominal(), y.StdDev())
}

func ex34() {
	x, _ := uncertain.New(2, 0.01)
	y := x.Acosh()
	fmt.Printf("%.4g +/- %.2g\n", y.Nominal(), y.StdDev())
}

func ex35() {
	x, _ := uncertain.New(0.5, 0.01)
	y := x.Atanh()
	fmt.Printf("%.4g +/- %.2g\n", y.Nominal(), y.StdDev())
}

func ex36() {
	x, _ := uncertain.New(-3, 0.01)
	y := x.Abs()
	fmt.Printf("%.4g +/- %.2g\n", y.Nominal(), y.StdDev())
}

func ex37() {
	x, _ := uncertain.New(0.5, 0.01)
	y := uncertain.Erf(x)
	fmt.Printf("%.4g +/- %.2g\n", y.Nominal(), y.StdDev())
}

func ex38() {
	x, _ := uncertain.New(0.5, 0.01)
	y := uncertain.Erfc(x)
	fmt.Printf("%.4g +/- %.2g\n", y.Nominal(), y.StdDev())
}

func ex39() {
	x, _ := uncertain.New(3, 0.01)
	y := uncertain.Gamma(x)
	fmt.Printf("%.4g +/- %.2g\n", y.Nominal(), y.StdDev())
}

func ex40() {
	x, _ := uncertain.New(8, 0.01)
	y := x.Log(2)
	fmt.Printf("%.4g +/- %.2g\n", y.Nominal(), y.StdDev())
}

func ex41() {
	x, _ := uncertain.New(3, 0.01)
	y := x.Powi(2)
	fmt.Printf("%.4g +/- %.2g\n", y.Nominal(), y.StdDev())
}

func ex42() {
	x, _ := uncertain.New(4, 0.01)
	y := x.Powf(0.5)
	fmt.Printf("%.4g +/- %.2g\n", y.Nominal(), y.StdDev())
}

func ex43() {
	x, _ := uncertain.New(3, 0.01)
	w, _ := uncertain.New(4, 0.01)
	y := x.Pow(w)
	fmt.Printf("%.4g +/- %.2g\n", y.Nominal(), y.StdDev())
}

func ex44() {
	x, _ := uncertain.New(3, 0.01)
	w, _ := uncertain.New(4, 0.01)
	y := x.Atan2(w)
	fmt.Printf("%.4g +/- %.2g\n", y.Nominal(), y.StdDev())
}

func ex45() {
	x, _ := uncertain.New(3, 0.01)
	w, _ := uncertain.New(4, 0.01)
	y := x.Hypot(w)
	fmt.Printf("%.4g +/- %.2g\n", y.Nominal(), y.StdDev())
}

func ex46() {
	x, _ := uncertain.New(3, 0.4)
	y := x.MulFloat(2)
	fmt.Printf("%.3g\n", uncertain.Covariance(x, y))
}

func ex47() {
	x, _ := uncertain.New(3, 0.4)
	y := x.MulFloat(2)
	fmt.Printf("%.3g\n", uncertain.Correlation(x, y))
}

func ex48() {
	x, _ := uncertain.New(3, 0.4)
	y := x.MulFloat(2)
	fmt.Println(uncertain.CovarianceMatrix([]uncertain.Uncertain{x, y}))
}

func ex49() {
	v, err := uncertain.CorrelatedValues([]float64{1, 2}, [][]float64{{1, 0.5}, {0.5, 1}})
	if err != nil {
		panic(err)
	}
	fmt.Printf("%.3g\n", uncertain.Correlation(v[0], v[1]))
}

func ex50() {
	x, ok := uncertain.InputN(2, 0, float32(3), float32(0.4))
	fmt.Println(ok, x.Nominal(), x.StdDev())
}

func ex51() {
	c := uncertain.ExactN(2, float32(2.5))
	fmt.Println(c.Nominal(), c.StdDev())
}

func ex52() {
	v, ok := uncertain.CorrelatedN([]float64{1, 2}, [][]float64{{1, 0.5}, {0.5, 1}})
	fmt.Println(ok, v[0].Correlation(v[1]))
}

func ex53() {
	a, _ := uncertain.InputN(2, 0, 3.0, 0.4)
	b, _ := uncertain.InputN(2, 1, 2.0, 0.3)
	x := []uncertain.Fixed[float64]{a}
	w := []uncertain.Fixed[float64]{b}
	out := make([]uncertain.Fixed[float64], 1)
	if err := uncertain.AddBatch(x, w, out); err != nil {
		panic(err)
	}
	fmt.Printf("%.3g +/- %.3g\n", out[0].Nominal(), out[0].StdDev())
}

func ex54() {
	a, _ := uncertain.InputN(2, 0, 3.0, 0.4)
	b, _ := uncertain.InputN(2, 1, 2.0, 0.3)
	x := []uncertain.Fixed[float64]{a}
	w := []uncertain.Fixed[float64]{b}
	out := make([]uncertain.Fixed[float64], 1)
	if err := uncertain.SubBatch(x, w, out); err != nil {
		panic(err)
	}
	fmt.Printf("%.3g +/- %.3g\n", out[0].Nominal(), out[0].StdDev())
}

func ex55() {
	a, _ := uncertain.InputN(2, 0, 3.0, 0.4)
	b, _ := uncertain.InputN(2, 1, 2.0, 0.3)
	x := []uncertain.Fixed[float64]{a}
	w := []uncertain.Fixed[float64]{b}
	out := make([]uncertain.Fixed[float64], 1)
	if err := uncertain.MulBatch(x, w, out); err != nil {
		panic(err)
	}
	fmt.Printf("%.3g +/- %.3g\n", out[0].Nominal(), out[0].StdDev())
}

func ex56() {
	a, _ := uncertain.InputN(2, 0, 3.0, 0.4)
	b, _ := uncertain.InputN(2, 1, 2.0, 0.3)
	x := []uncertain.Fixed[float64]{a}
	w := []uncertain.Fixed[float64]{b}
	out := make([]uncertain.Fixed[float64], 1)
	if err := uncertain.DivBatch(x, w, out); err != nil {
		panic(err)
	}
	fmt.Printf("%.3g +/- %.3g\n", out[0].Nominal(), out[0].StdDev())
}

func ex57() {
	a, _ := uncertain.InputN(2, 0, 3.0, 0.4)
	b, _ := uncertain.InputN(2, 1, 2.0, 0.3)
	x := []uncertain.Fixed[float64]{a}
	w := []uncertain.Fixed[float64]{b}
	out := make([]float64, 1)
	if err := uncertain.CovarianceBatch(x, w, out); err != nil {
		panic(err)
	}
	fmt.Printf("%.3g\n", out[0])
}

func ex58() {
	a, _ := uncertain.InputN(2, 0, 3.0, 0.4)
	x := []uncertain.Fixed[float64]{a}
	out := make([]float64, 1)
	if err := uncertain.VarianceBatch(x, out); err != nil {
		panic(err)
	}
	fmt.Printf("%.3g\n", out[0])
}

func ex59() {
	x, _ := uncertain.New(2, 0.1)
	r := uncertain.MonteCarlo([]uncertain.Uncertain{x}, func(v []float64) float64 { return v[0] * v[0] }, 10000, 20261129)
	fmt.Printf("%.3g +/- %.3g\n", r.Mean, r.StdDev)
}

func ex60() {
	x, _ := uncertain.New(2, 0.1)
	r := uncertain.MonteCarlo([]uncertain.Uncertain{x}, func(v []float64) float64 { return v[0] * v[0] }, 10000, 20261129)
	fmt.Println(r.AgreesWith(x.Mul(x), 0.1))
}

func main() {
	fmt.Println("--- 0")
	ex0()
	fmt.Println("--- 1")
	ex1()
	fmt.Println("--- 2")
	ex2()
	fmt.Println("--- 3")
	ex3()
	fmt.Println("--- 4")
	ex4()
	fmt.Println("--- 5")
	ex5()
	fmt.Println("--- 6")
	ex6()
	fmt.Println("--- 7")
	ex7()
	fmt.Println("--- 8")
	ex8()
	fmt.Println("--- 9")
	ex9()
	fmt.Println("--- 10")
	ex10()
	fmt.Println("--- 11")
	ex11()
	fmt.Println("--- 12")
	ex12()
	fmt.Println("--- 13")
	ex13()
	fmt.Println("--- 14")
	ex14()
	fmt.Println("--- 15")
	ex15()
	fmt.Println("--- 16")
	ex16()
	fmt.Println("--- 17")
	ex17()
	fmt.Println("--- 18")
	ex18()
	fmt.Println("--- 19")
	ex19()
	fmt.Println("--- 20")
	ex20()
	fmt.Println("--- 21")
	ex21()
	fmt.Println("--- 22")
	ex22()
	fmt.Println("--- 23")
	ex23()
	fmt.Println("--- 24")
	ex24()
	fmt.Println("--- 25")
	ex25()
	fmt.Println("--- 26")
	ex26()
	fmt.Println("--- 27")
	ex27()
	fmt.Println("--- 28")
	ex28()
	fmt.Println("--- 29")
	ex29()
	fmt.Println("--- 30")
	ex30()
	fmt.Println("--- 31")
	ex31()
	fmt.Println("--- 32")
	ex32()
	fmt.Println("--- 33")
	ex33()
	fmt.Println("--- 34")
	ex34()
	fmt.Println("--- 35")
	ex35()
	fmt.Println("--- 36")
	ex36()
	fmt.Println("--- 37")
	ex37()
	fmt.Println("--- 38")
	ex38()
	fmt.Println("--- 39")
	ex39()
	fmt.Println("--- 40")
	ex40()
	fmt.Println("--- 41")
	ex41()
	fmt.Println("--- 42")
	ex42()
	fmt.Println("--- 43")
	ex43()
	fmt.Println("--- 44")
	ex44()
	fmt.Println("--- 45")
	ex45()
	fmt.Println("--- 46")
	ex46()
	fmt.Println("--- 47")
	ex47()
	fmt.Println("--- 48")
	ex48()
	fmt.Println("--- 49")
	ex49()
	fmt.Println("--- 50")
	ex50()
	fmt.Println("--- 51")
	ex51()
	fmt.Println("--- 52")
	ex52()
	fmt.Println("--- 53")
	ex53()
	fmt.Println("--- 54")
	ex54()
	fmt.Println("--- 55")
	ex55()
	fmt.Println("--- 56")
	ex56()
	fmt.Println("--- 57")
	ex57()
	fmt.Println("--- 58")
	ex58()
	fmt.Println("--- 59")
	ex59()
	fmt.Println("--- 60")
	ex60()
}
