package uncertain

import (
	"go/ast"
	"go/parser"
	"go/token"
	"os"
	"strings"
	"testing"
)

type docBlock struct {
	text string
	line int
}

func fencedBlocks(t *testing.T, document, language string) []docBlock {
	t.Helper()
	var blocks []docBlock
	lines := strings.Split(document, "\n")
	for i := 0; i < len(lines); i++ {
		if lines[i] != "```"+language {
			continue
		}
		start := i + 1
		i++
		for i < len(lines) && lines[i] != "```" {
			i++
		}
		if i == len(lines) {
			t.Fatalf("docs/go.md:%d: unclosed %s block", start, language)
		}
		blocks = append(blocks, docBlock{strings.Join(lines[start:i], "\n"), start + 1})
	}
	return blocks
}

func readGoDocument(t *testing.T) string {
	t.Helper()
	data, err := os.ReadFile("../docs/go.md")
	if err != nil {
		t.Fatal(err)
	}
	return string(data)
}

func markedExample(t *testing.T, body string) (string, string) {
	t.Helper()
	_, marked, found := strings.Cut(body, "\t// docs:start\n")
	if !found {
		t.Fatal("missing docs:start")
	}
	code, rest, found := strings.Cut(marked, "\t// docs:end\n")
	if !found {
		t.Fatal("missing docs:end")
	}
	lines := strings.Split(strings.TrimSuffix(code, "\n"), "\n")
	for i := range lines {
		lines[i] = strings.TrimPrefix(lines[i], "\t")
	}
	_, output, found := strings.Cut(rest, "\t// Output:\n")
	if !found {
		t.Fatal("missing Output comment")
	}
	outputLines := strings.Split(strings.TrimSuffix(output, "\n"), "\n")
	for i := range outputLines {
		outputLines[i] = strings.TrimPrefix(outputLines[i], "\t// ")
	}
	return strings.Join(lines, "\n"), strings.Join(outputLines, "\n")
}

// TestDocsGoHoldsTheExample proves that marked executable code and its output stay in the guide.
func TestDocsGoHoldsTheExample(t *testing.T) {
	document := readGoDocument(t)
	blocks := fencedBlocks(t, document, "go")
	source, err := os.ReadFile("example_test.go")
	if err != nil {
		t.Fatal(err)
	}
	positions := token.NewFileSet()
	file, err := parser.ParseFile(positions, "example_test.go", source, 0)
	if err != nil {
		t.Fatal(err)
	}
	outputs := make([]string, 0, 2)
	for _, declaration := range file.Decls {
		function, ok := declaration.(*ast.FuncDecl)
		if !ok || (function.Name.Name != "ExampleNew" && function.Name.Name != "Example_errors") {
			continue
		}
		body := string(source[positions.Position(function.Body.Lbrace).Offset+1 : positions.Position(function.Body.Rbrace).Offset])
		code, output := markedExample(t, body)
		found := false
		for _, block := range blocks {
			found = found || block.text == code
		}
		if !found {
			t.Errorf("docs/go.md: missing exact Go block for %s:\n%s", function.Name.Name, code)
		}
		outputs = append(outputs, output)
	}
	if len(outputs) != 2 {
		t.Fatalf("expected two marked examples, got %d", len(outputs))
	}
	marker := "<!-- expected output of go/example_test.go -->\n"
	_, after, found := strings.Cut(document, marker)
	if !found || !strings.HasPrefix(after, "```text\n") {
		t.Fatal("docs/go.md: missing output marker followed by text block")
	}
	textBlocks := fencedBlocks(t, after, "text")
	if len(textBlocks) != 1 {
		t.Fatal("docs/go.md: expected one output block after marker")
	}
	line := strings.Count(document[:len(document)-len(after)], "\n") + textBlocks[0].line
	compareDocOutput(t, strings.Join(outputs, "\n"), textBlocks[0].text, line)
}

func compareDocOutput(t *testing.T, want, got string, firstLine int) {
	t.Helper()
	wanted, actual := strings.Split(want, "\n"), strings.Split(got, "\n")
	for i := 0; i < max(len(wanted), len(actual)); i++ {
		switch {
		case i >= len(actual):
			t.Errorf("docs/go.md:%d: missing output line %q", firstLine+i, wanted[i])
		case i >= len(wanted):
			t.Errorf("docs/go.md:%d: unexpected output line %q", firstLine+i, actual[i])
		case wanted[i] != actual[i]:
			t.Errorf("docs/go.md:%d: output line got %q; want %q", firstLine+i, actual[i], wanted[i])
		}
	}
}

// TestDocsGoNamesEveryFunction keeps the entry points discoverable, including the Rust type mapping.
func TestDocsGoNamesEveryFunction(t *testing.T) {
	document := readGoDocument(t)
	for _, name := range []string{
		"New", "Exact", "CorrelatedValues", "Covariance", "Correlation", "CovarianceMatrix",
		"Erf", "Erfc", "Gamma", "MonteCarlo", "Fixed", "UncertainN", "InputN", "ExactN", "CorrelatedN",
	} {
		if !strings.Contains(document, name) {
			t.Errorf("docs/go.md: missing API name %s", name)
		}
	}
}
