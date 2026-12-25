package uncertain_test

import (
	"fmt"

	uncertain "ricemath.com/uncertain"
)

func ExampleFormatUncertain() {
	text, err := uncertain.FormatUncertain(1.234, 0.056, uncertain.FormatOptions{Style: uncertain.StyleParenthesis})
	if err != nil {
		panic(err)
	}
	value, u, err := uncertain.ParseUncertain(text, uncertain.ParseOptions{})
	if err != nil {
		panic(err)
	}
	fmt.Println(text, value, u)
	// Output: 1.234(56) 1.234 0.056
}

func ExampleWeightedMean() {
	r, err := uncertain.WeightedMean([]float64{10, 12}, []float64{1, 2})
	if err != nil {
		panic(err)
	}
	fmt.Printf("mean=%.4f u=%.4f chi2=%.4f birge=%.4f u_ext=%.4f dof=%d\n", r.Mean, r.UInternal, r.Chi2, r.BirgeRatio, r.UExternal, r.Dof)
	// Output: mean=10.4000 u=0.8944 chi2=0.8000 birge=0.8944 u_ext=0.8000 dof=1
}
