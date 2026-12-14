package uncertain

import (
	"go/ast"
	"go/parser"
	"go/token"
	"io/fs"
	"os"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
)

func readGoDocument(t *testing.T) string {
	t.Helper()
	data, err := fs.ReadFile(repoDir(t, "docs"), "go.md")
	if err != nil {
		t.Fatal(err)
	}
	return string(data)
}

func markedExample(t *testing.T, body string) (head, tail string) {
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
		if !strings.Contains(document, "```go\n"+code+"\n```") {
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
	output, _, closed := strings.Cut(strings.TrimPrefix(after, "```text\n"), "\n```")
	if !closed {
		t.Fatal("docs/go.md: unclosed output block")
	}
	line := strings.Count(document[:len(document)-len(after)], "\n") + 2
	compareDocOutput(t, strings.Join(outputs, "\n"), output, line)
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

func readModuleFile(t *testing.T, name string) string {
	t.Helper()
	data, err := fs.ReadFile(os.DirFS("."), name)
	if err != nil {
		t.Fatal(err)
	}
	return string(data)
}

// TestReadmeSections checks the section order of go/README.md.
func TestReadmeSections(t *testing.T) {
	readme := readModuleFile(t, "README.md")
	pos := 0
	for _, heading := range []string{
		"# uncertain, for Go\n", "**Languages:**", "\n## Install\n", "\n## Quick start\n",
		"\n## Functions\n", "\n## Errors\n", "\n## Number types\n", "\n## Accuracy\n",
		"\n## Release notes\n", "\n## Help\n", "\n## Technical notes\n", "<!-- user-page -->",
	} {
		i := strings.Index(readme[pos:], heading)
		if i < 0 {
			t.Fatalf("README.md: missing or misplaced %q", strings.TrimSpace(heading))
		}
		pos += i + len(heading)
	}
}

// TestReadmeHoldsTheExample checks that the README program and output equal the first example.
func TestReadmeHoldsTheExample(t *testing.T) {
	readme := readModuleFile(t, "README.md")
	source := readModuleFile(t, "example_test.go")
	_, body, _ := strings.Cut(source, "func ExampleNew()")
	body, _, _ = strings.Cut(body, "\n}\n")
	body += "\n"
	code, output := markedExample(t, body)
	_, block, found := strings.Cut(readme, "```go\npackage main\n")
	if !found {
		t.Fatal("README.md: missing go block")
	}
	program, _, _ := strings.Cut(block, "\n```")
	text := program
	_, inner, found := strings.Cut(text, "func main() {\n")
	if !found {
		t.Fatal("README.md: missing func main")
	}
	inner = strings.TrimSuffix(inner, "}")
	lines := strings.Split(strings.TrimSuffix(inner, "\n"), "\n")
	for i := range lines {
		lines[i] = strings.TrimPrefix(lines[i], "\t")
	}
	inner = strings.Join(lines, "\n")
	if strings.TrimSpace(inner) != strings.TrimSpace(code) {
		t.Errorf("README.md: go block body differs from example_test.go:\n%s", inner)
	}
	before, textBlock, found := strings.Cut(readme, "```text\n")
	if !found {
		t.Fatal("README.md: missing text block")
	}
	got, _, _ := strings.Cut(textBlock, "\n```")
	start := strings.Count(before, "\n") + 2
	wanted, actual := strings.Split(output, "\n"), strings.Split(got, "\n")
	for i := 0; i < max(len(wanted), len(actual)); i++ {
		switch {
		case i >= len(actual):
			t.Errorf("README.md:%d: missing output line %q", start+i, wanted[i])
		case i >= len(wanted):
			t.Errorf("README.md:%d: unexpected output line %q", start+i, actual[i])
		case wanted[i] != actual[i]:
			t.Errorf("README.md:%d: output line got %q; want %q", start+i, actual[i], wanted[i])
		}
	}
}

// TestModuleDocLinks checks that each link is a relative file in go/ or an https link.
func TestModuleDocLinks(t *testing.T) {
	link := regexp.MustCompile(`\]\(([^)]*)\)`)
	for _, name := range []string{"README.md", "INSTALL.md", "CONTRIBUTING.md"} {
		text := regexp.MustCompile("`[^`\n]*`").ReplaceAllString(readModuleFile(t, name), "")
		for _, m := range link.FindAllStringSubmatch(text, -1) {
			target := m[1]
			if strings.HasPrefix(target, "#") {
				continue
			}
			if strings.HasPrefix(target, "https://") {
				continue
			}
			if strings.Contains(target, "://") || strings.HasPrefix(target, "/") || strings.HasPrefix(target, "..") {
				t.Errorf("%s: link %q is not relative or https", name, target)
				continue
			}
			if _, err := os.Stat(target); err != nil {
				t.Errorf("%s: link %q: %v", name, target, err)
			}
		}
	}
}

// TestChangelogTopVersion checks that the top changelog version equals Version.
func TestChangelogTopVersion(t *testing.T) {
	changelog := readModuleFile(t, "CHANGELOG.md")
	top := regexp.MustCompile(`(?m)^## \[([^\]]+)\]`).FindStringSubmatch(changelog)
	if len(top) < 2 || top[1] != Version {
		t.Fatalf("CHANGELOG.md: top version %v; want %s", top, Version)
	}
	if !strings.Contains(changelog, "`go/v"+Version+"`") && !strings.Contains(changelog, "`go/v<version>`") {
		t.Error("CHANGELOG.md: missing tag form go/v<version>")
	}
}

// TestNoReplaceLines checks that no file in go/ tells users to use a replace line.
func TestNoReplaceLines(t *testing.T) {
	banned := []string{"replace " + "ricemath.com/uncertain", "github.com/ricemath/" + "ricemath-uncertain-rust/go"}
	err := filepath.WalkDir(".", func(path string, d fs.DirEntry, err error) error {
		if err != nil || d.IsDir() {
			return err
		}
		data, err := fs.ReadFile(os.DirFS("."), path)
		if err != nil {
			return err
		}
		for _, b := range banned {
			if strings.Contains(string(data), b) {
				t.Errorf("%s: contains %q", path, b)
			}
		}
		return nil
	})
	if err != nil {
		t.Fatal(err)
	}
}
