package uncertain

import (
	"math"
	"testing"
)

func TestProbeTmp(t *testing.T) {
	t.Errorf("%.17g", math.Log(16))
	var c float64
	for x := 1.0; x < 16; x++ {
		c -= 1 / x
	}
	t.Errorf("%.17g", c)
}
