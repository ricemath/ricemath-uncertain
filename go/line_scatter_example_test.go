package uncertain_test

import (
	"fmt"

	uncertain "ricemath.com/uncertain"
)

func ExampleFitLineScatter() {
	x := []float64{0, 1, 2, 3, 4}
	y := []float64{0, 1.5, 1.5, 3.5, 3}
	sx := []float64{0, 0, 0, 0, 0}
	sy := []float64{0.1, 0.1, 0.1, 0.1, 0.1}
	params, _, fit, err := uncertain.FitLineScatter(x, y, sx, sy, nil)
	if err != nil {
		panic(err)
	}
	fmt.Printf("a=%.3f b=%.3f scatter=%.3f chi2=%.3f dof=%d\n", params[0], params[1], fit.IntrinsicSD, fit.Chi2, fit.DoF)
	// Output: a=0.300 b=0.800 scatter=0.651 chi2=3.000 dof=3
}

func ExampleFitLineBces() {
	x := []float64{0, 1, 2, 3, 4}
	y := []float64{1, 3.1, 4.9, 7.2, 8.8}
	sx := []float64{0.1, 0.1, 0.1, 0.1, 0.1}
	sy := []float64{0.2, 0.2, 0.2, 0.2, 0.2}
	params, _, _, err := uncertain.FitLineBces(x, y, sx, sy, nil, uncertain.BcesYOnX)
	if err != nil {
		panic(err)
	}
	fmt.Printf("a=%.3f b=%.3f\n", params[0], params[1])
	// Output: a=1.040 b=1.980
}

func ExampleFitLineBayes() {
	x := []float64{0, 1, 2, 3, 4, 5, 6, 7}
	y := []float64{0.1, 1.2, 1.9, 3.2, 3.9, 5.1, 6.2, 6.8}
	sx := []float64{0.1, 0.1, 0.1, 0.1, 0.1, 0.1, 0.1, 0.1}
	sy := []float64{0.2, 0.2, 0.2, 0.2, 0.2, 0.2, 0.2, 0.2}
	opt := uncertain.DefaultLineBayesOptions()
	opt.BurnIn, opt.Samples, opt.Seed = 200, 400, 7
	params, _, _, fit, err := uncertain.FitLineBayes(&uncertain.LineBayesData{X: x, Y: y, Sx: sx, Sy: sy}, opt)
	if err != nil {
		panic(err)
	}
	fmt.Printf("slope=%.1f samples=%d scatter>0:%t\n", params[1], fit.Samples, fit.ScatterMean > 0)
	// Output: slope=1.0 samples=400 scatter>0:true
}
