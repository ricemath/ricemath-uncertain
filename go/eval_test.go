package uncertain

import (
	"testing"

	"github.com/ricemath/ricemath-uncertain-rust/go/internal/fixture"
)

func evaluate(node fixture.Node, inputs []Uncertain) Uncertain {
	if node.Input != nil {
		return inputs[*node.Input]
	}
	if node.Constant != nil {
		return Exact(*node.Constant)
	}
	// Reject unknown operations before accessing their arguments.
	switch node.Op {
	case "neg":
		return evaluate(node.Args[0], inputs).Neg()
	case "add":
		return evaluate(node.Args[0], inputs).Add(evaluate(node.Args[1], inputs))
	case "sub":
		return evaluate(node.Args[0], inputs).Sub(evaluate(node.Args[1], inputs))
	case "mul":
		return evaluate(node.Args[0], inputs).Mul(evaluate(node.Args[1], inputs))
	case "div":
		return evaluate(node.Args[0], inputs).Div(evaluate(node.Args[1], inputs))
	default:
		panic("unknown fixture operation: " + node.Op)
	}
}

func TestEvaluateUnknownOperation(t *testing.T) {
	defer func() {
		if recover() != "unknown fixture operation: unknown" {
			t.Fatal("unknown operation did not fail explicitly")
		}
	}()
	evaluate(fixture.Node{Op: "unknown"}, nil)
}
