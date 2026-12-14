package uncertain

import (
	"fmt"
	"os"
	"os/exec"
	"regexp"
	"strings"
	"testing"
)

// readmePair is a Go block of go/README.md and the text block that follows it.
type readmePair struct {
	code, want string
}

func readmePairs(t *testing.T) []readmePair {
	t.Helper()
	pattern := regexp.MustCompile("(?s)```go\n((?:[^`]|`[^`]|``[^`])*?)\n```\n\n```text\n(.*?)\n```")
	matches := pattern.FindAllStringSubmatch(readModuleFile(t, "README.md"), -1)
	pairs := make([]readmePair, 0, len(matches))
	for _, m := range matches {
		pairs = append(pairs, readmePair{code: m[1], want: m[2]})
	}
	return pairs
}

func runGoProgram(t *testing.T, name, source string) string {
	t.Helper()
	dir, err := os.MkdirTemp("internal", name)
	if err != nil {
		t.Fatal(err)
	}
	defer func() {
		if cleanupErr := os.RemoveAll(dir); cleanupErr != nil {
			t.Error(cleanupErr)
		}
	}()
	if err = os.WriteFile(dir+"/main.go", []byte(source), 0o600); err != nil {
		t.Fatal(err)
	}
	cmd := exec.Command("go", "run", ".")
	cmd.Dir = dir
	out, err := cmd.CombinedOutput()
	if err != nil {
		t.Fatalf("go run failed: %v\n%s\n%s", err, out, source)
	}
	return strings.TrimRight(string(out), "\n")
}

// TestReadmeExamplesRun runs each example of go/README.md and compares its output with the block after it.
// A complete program runs alone. The short calls of the function sections run together in one program.
func TestReadmeExamplesRun(t *testing.T) {
	pairs := readmePairs(t)
	var snippets []readmePair
	programs := 0
	for _, p := range pairs {
		if strings.HasPrefix(p.code, "package main\n") {
			programs++
			if got := runGoProgram(t, "docrun", p.code); got != p.want {
				t.Errorf("README.md program %d: output\n%s\nwant\n%s", programs, got, p.want)
			}
			continue
		}
		if strings.Contains(p.code, "uncertain.") {
			snippets = append(snippets, p)
		}
	}
	if programs < 2 {
		t.Fatalf("README.md: want two complete programs, got %d", programs)
	}
	if len(snippets) < 60 {
		t.Fatalf("README.md: want an example for each function, got %d", len(snippets))
	}
	var src strings.Builder
	src.WriteString("package main\n\nimport (\n\t\"fmt\"\n\n\tuncertain \"ricemath.com/uncertain\"\n)\n\n")
	for i, p := range snippets {
		fmt.Fprintf(&src, "func ex%d() {\n\t%s\n}\n\n", i, strings.ReplaceAll(p.code, "\n", "\n\t"))
	}
	src.WriteString("func main() {\n")
	for i := range snippets {
		fmt.Fprintf(&src, "\tfmt.Println(\"--- %d\")\n\tex%d()\n", i, i)
	}
	src.WriteString("}\n")
	got := runGoProgram(t, "docsnip", src.String())
	parts := strings.Split(got, "--- ")[1:]
	if len(parts) != len(snippets) {
		t.Fatalf("README.md: %d outputs for %d examples", len(parts), len(snippets))
	}
	for i, part := range parts {
		_, output, _ := strings.Cut(part, "\n")
		if strings.TrimRight(output, "\n") != snippets[i].want {
			t.Errorf("README.md example:\n%s\noutput:\n%s\nwant:\n%s", snippets[i].code, output, snippets[i].want)
		}
	}
}

// TestReadmeHasASectionForEachFunction checks that the function index links to a section for each name.
func TestReadmeHasASectionForEachFunction(t *testing.T) {
	readme := readModuleFile(t, "README.md")
	for _, name := range []string{
		"New", "Exact", "Nominal", "StdDev", "Variance", "Derivatives", "Add", "Sub", "Mul", "Div", "Neg",
		"AddFloat", "SubFloat", "MulFloat", "DivFloat", "Exp", "Ln", "Sqrt", "Pow", "Powi", "Powf", "Log", "Sin", "Cos", "Atan2", "Hypot",
		"Erf", "Erfc", "Gamma", "Covariance", "Correlation", "CovarianceMatrix", "CorrelatedValues",
		"InputN", "ExactN", "CorrelatedN", "AddBatch", "SubBatch", "MulBatch", "DivBatch", "CovarianceBatch", "VarianceBatch",
		"MonteCarlo", "AgreesWith",
	} {
		section := "\n### `" + name + "`\n"
		_, after, found := strings.Cut(readme, section)
		if !found {
			t.Errorf("README.md: no section for %s", name)
			continue
		}
		after, _, _ = strings.Cut(after, "\n### ")
		for _, label := range []string{"**In plain words:**", "**Call:**", "**Inputs:**", "**Result:**", "**Errors:**", "**Example:**", "**Method:**"} {
			if !strings.Contains(after, label) {
				t.Errorf("README.md: section %s has no %s", name, label)
			}
		}
	}
}
