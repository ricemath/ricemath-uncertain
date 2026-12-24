package uncertain_test

import (
	"errors"
	"fmt"

	uncertain "ricemath.com/uncertain"
)

func ExampleNew() {
	// docs:start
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
	// docs:end

	// Output:
	// sum: 5 +/- 0.5
	// product: 6 +/- 1.2
}

func ExampleCorrelatedValues() {
	values, err := uncertain.CorrelatedValues(
		[]float64{3, 2},
		[][]float64{{0.16, 0.06}, {0.06, 0.09}},
	)
	if err != nil {
		panic(err)
	}
	fmt.Printf("correlation: %.3g\n", uncertain.Correlation(values[0], values[1]))
	// Output:
	// correlation: 0.5
}

func ExampleUncertain_Sin() {
	x, err := uncertain.New(0, 0.1)
	if err != nil {
		panic(err)
	}
	y := x.Sin()
	fmt.Printf("sin: %.3g +/- %.3g\n", y.Nominal(), y.StdDev())
	// Output:
	// sin: 0 +/- 0.1
}

func ExampleInputN() {
	x, ok := uncertain.InputN[float32](2, 0, 3, 0.4)
	if !ok {
		panic("invalid input")
	}
	y, ok := uncertain.InputN[float32](2, 1, 2, 0.3)
	if !ok {
		panic("invalid input")
	}
	sum := x.Add(y)
	fmt.Printf("float32 sum: %.3g +/- %.3g\n", sum.Nominal(), sum.StdDev())
	// Output:
	// float32 sum: 5 +/- 0.5
}

func ExampleMonteCarlo() {
	x, err := uncertain.New(2, 0.1)
	if err != nil {
		panic(err)
	}
	result := uncertain.MonteCarlo([]uncertain.Uncertain{x}, func(v []float64) float64 {
		return v[0] * v[0]
	}, 10000, 20261129)
	fmt.Printf("Monte Carlo: %.3g +/- %.3g\n", result.Mean, result.StdDev)
	// Output:
	// Monte Carlo: 4.01 +/- 0.398
}

func Example_errors() {
	// docs:start
	_, err := uncertain.New(1, -0.1)
	fmt.Println("invalid deviation:", errors.Is(err, uncertain.ErrInvalidStdDev))
	// docs:end

	// Output:
	// invalid deviation: true
}

func ExampleFitLineWeighted() {
	x := []float64{0, 1, 2, 3}
	y := []float64{1, 3, 5, 7}
	sy := []float64{0.1, 0.1, 0.1, 0.1}
	r, err := uncertain.FitLineWeighted(x, y, sy, false)
	if err != nil {
		panic(err)
	}
	value, stdDev := uncertain.LinePredict(r.Params, r.Cov, 4)
	fmt.Printf("a=%.4f b=%.4f dof=%d\n", r.Params[0], r.Params[1], r.DoF)
	fmt.Printf("at 4: %.4f +/- %.4f\n", value, stdDev)
	_, err = uncertain.FitLineWeighted(x, y, []float64{0.1, 0, 0.1, 0.1}, false)
	fmt.Println("zero uncertainty:", err)
	// Output:
	// a=1.0000 b=2.0000 dof=2
	// at 4: 9.0000 +/- 0.1225
	// zero uncertainty: invalid standard deviation or correlation
}
