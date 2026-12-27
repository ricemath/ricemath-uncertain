package main

import (
	"fmt"

	uncertain "ricemath.com/uncertain"
)

func main() {
	x, err := uncertain.New(3, 0.4)
	if err != nil {
		panic(err)
	}
	y, err := uncertain.New(2, 0.3)
	if err != nil {
		panic(err)
	}
	sum, product := x.Add(y), x.Mul(y)
	fmt.Printf("sum: %.3g +/- %.3g\n", sum.Nominal(), sum.StdDev())
	fmt.Printf("product: %.3g +/- %.3g\n", product.Nominal(), product.StdDev())
}