package uncertain

import (
	"testing"

	"github.com/ricemath/ricemath-uncertain-rust/go/internal/fixture"
)

// unaryOps and binaryOps use the operation names of tests/replay_math.rs.
var unaryOps = map[string]func(Uncertain) Uncertain{
	"neg": Uncertain.Neg, "exp": Uncertain.Exp, "exp2": Uncertain.Exp2, "exp_m1": Uncertain.ExpM1,
	"ln": Uncertain.Ln, "ln_1p": Uncertain.Ln1p, "log10": Uncertain.Log10, "log2": Uncertain.Log2,
	"sqrt": Uncertain.Sqrt, "cbrt": Uncertain.Cbrt, "sin": Uncertain.Sin, "cos": Uncertain.Cos,
	"tan": Uncertain.Tan, "asin": Uncertain.Asin, "acos": Uncertain.Acos, "atan": Uncertain.Atan,
	"sinh": Uncertain.Sinh, "cosh": Uncertain.Cosh, "tanh": Uncertain.Tanh, "asinh": Uncertain.Asinh,
	"acosh": Uncertain.Acosh, "atanh": Uncertain.Atanh, "abs": Uncertain.Abs,
	"erf": Erf, "erfc": Erfc, "gamma": Gamma,
}

var binaryOps = map[string]func(Uncertain, Uncertain) Uncertain{
	"add": Uncertain.Add, "sub": Uncertain.Sub, "mul": Uncertain.Mul, "div": Uncertain.Div,
	"pow": Uncertain.Pow, "atan2": Uncertain.Atan2, "hypot": Uncertain.Hypot,
	"log":  func(a, b Uncertain) Uncertain { return a.Log(b.Nominal()) },
	"powf": func(a, b Uncertain) Uncertain { return a.Powf(b.Nominal()) },
}

func evaluate(node fixture.Node, inputs []Uncertain) Uncertain {
	if node.Input != nil {
		return inputs[*node.Input]
	}
	if node.Constant != nil {
		return Exact(*node.Constant)
	}
	// Reject unknown operations before accessing their arguments.
	if op, ok := unaryOps[node.Op]; ok {
		return op(evaluate(node.Args[0], inputs))
	}
	if node.Op == "powi" {
		return evaluate(node.Args[0], inputs).Powi(int32(*node.Args[1].Constant))
	}
	if op, ok := binaryOps[node.Op]; ok {
		return op(evaluate(node.Args[0], inputs), evaluate(node.Args[1], inputs))
	}
	panic("unknown fixture operation: " + node.Op)
}

func TestEvaluateUnknownOperation(t *testing.T) {
	defer func() {
		if recover() != "unknown fixture operation: unknown" {
			t.Fatal("unknown operation did not fail explicitly")
		}
	}()
	evaluate(fixture.Node{Op: "unknown"}, nil)
}

// TestEvaluateMathCases runs every expression of the math cases without a panic.
func TestEvaluateMathCases(t *testing.T) {
	cases, err := fixture.ReadCases("../tools/oracle/cases_math.json")
	check(t, err == nil && len(cases) > 0, err)
	for _, c := range cases {
		inputs, err := CorrelatedValues(c.Nominals, c.Covariance)
		check(t, err == nil, c.ID)
		evaluate(c.Expression, inputs)
	}
}
