package lindblad

import (
	"fmt"
	"go/ast"
	"go/parser"
	"go/token"
	"os"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
)

func readDocFile(t *testing.T, name string) string {
	t.Helper()
	data, err := os.ReadFile(filepath.Clean(name))
	if err != nil {
		t.Fatal(err)
	}
	return string(data)
}

func docOutputDifference(doc, want string) string {
	const marker = "<!-- expected output of go/example_test.go -->\n\n```text\n"
	_, rest, ok := strings.Cut(doc, marker)
	if !ok {
		return "docs/go.md: missing expected output block"
	}
	got, _, closed := strings.Cut(rest, "\n```")
	if !closed {
		return "docs/go.md: unclosed expected output block"
	}
	gotLines, wantLines := strings.Split(got, "\n"), strings.Split(want, "\n")
	line := strings.Count(doc[:len(doc)-len(rest)], "\n") + 1
	for i := 0; i < max(len(gotLines), len(wantLines)); i++ {
		if i >= len(gotLines) || i >= len(wantLines) {
			return fmt.Sprintf("docs/go.md:%d: output line count differs", line+i)
		}
		if gotLines[i] != wantLines[i] {
			return fmt.Sprintf("docs/go.md:%d: got %q, want %q", line+i, gotLines[i], wantLines[i])
		}
	}
	return ""
}

func TestDocsGoHoldsTheExample(t *testing.T) {
	doc := string(repoFile(t, "docs/go.md"))
	source := readDocFile(t, "example_test.go")
	examples := regexp.MustCompile(`(?s)func (Example\w*)\(\) \{\n(.*?)\n\}`).FindAllStringSubmatch(source, -1)
	outputs := make([]string, 0, 2)
	for _, example := range examples {
		_, body, marked := strings.Cut(example[2], "\t// docs:start\n")
		if !marked {
			continue
		}
		code, tail, ended := strings.Cut(body, "\t// docs:end")
		if !ended {
			t.Fatalf("%s: missing docs:end", example[1])
		}
		code = strings.TrimPrefix(strings.ReplaceAll(code, "\n\t", "\n"), "\t")
		if !strings.Contains(doc, "```go\n"+code+"```") {
			t.Errorf("docs/go.md: Go block differs from %s", example[1])
		}
		_, output, ok := strings.Cut(tail, "\t// Output:\n")
		if !ok {
			t.Fatalf("%s: missing Output", example[1])
		}
		output = strings.TrimPrefix(strings.ReplaceAll(output, "\n\t// ", "\n"), "\t// ")
		outputs = append(outputs, output)
	}
	if len(outputs) != 2 {
		t.Fatalf("got %d marked examples, want 2", len(outputs))
	}
	if diff := docOutputDifference(doc, strings.Join(outputs, "\n")); diff != "" {
		t.Error(diff)
	}
}

func TestDocsGoNamesEveryFunction(t *testing.T) {
	doc := string(repoFile(t, "docs/go.md"))
	file, err := parser.ParseFile(token.NewFileSet(), "trajectory_test.go", nil, 0)
	if err != nil {
		t.Fatal(err)
	}
	count := 0
	for _, decl := range file.Decls {
		fn, ok := decl.(*ast.FuncDecl)
		if !ok || fn.Name.Name != "TestEveryRustFunctionHasAGoFunction" {
			continue
		}
		for node := range ast.Preorder(fn.Body) {
			indexed, ok := node.(*ast.IndexExpr)
			if !ok {
				continue
			}
			name, ok := indexed.X.(*ast.Ident)
			if !ok || !ast.IsExported(name.Name) {
				continue
			}
			count++
			if !strings.Contains(doc, "`"+name.Name+"`") {
				t.Errorf("docs/go.md: missing Go function %s", name.Name)
			}
		}
	}
	if count != 41 {
		t.Errorf("coverage map yielded %d functions, want 41", count)
	}
}

func TestGoReadmeSections(t *testing.T) {
	doc := readDocFile(t, "README.md")
	pos := 0
	for _, s := range []string{
		"# lindblad, for Go\n", "[![Go Reference](https://pkg.go.dev/badge/ricemath.com/lindblad.svg)](https://pkg.go.dev/ricemath.com/lindblad)",
		"\n## Install\n", "\n## Quick start\n", "\n## Functions\n", "\n## Errors\n", "\n## Number types\n", "\n## Accuracy\n",
		"\n## Release notes\n", "\n## Help\n", "\n## Technical notes\n",
	} {
		i := strings.Index(doc[pos:], s)
		if i < 0 {
			t.Fatalf("README.md: missing or out of order: %q", strings.TrimSpace(s))
		}
		pos += i + len(s)
	}
}

func TestGoReadmeHoldsTheExample(t *testing.T) {
	doc := readDocFile(t, "README.md")
	source := readDocFile(t, "example_test.go")
	m := regexp.MustCompile(`(?s)func Example\w*\(\) \{\n(.*?)\n\}`).FindAllStringSubmatch(source, -1)
	var code, output string
	for _, ex := range m {
		_, body, ok := strings.Cut(ex[1], "\t// docs:start\n")
		if !ok {
			continue
		}
		c, tail, _ := strings.Cut(body, "\t// docs:end")
		_, o, _ := strings.Cut(tail, "\t// Output:\n")
		code = c
		output = strings.TrimPrefix(strings.ReplaceAll(o, "\n\t// ", "\n"), "\t// ")
		break
	}
	if code == "" {
		t.Fatal("example_test.go: no marked example")
	}
	_, rest, ok := strings.Cut(doc, "```go\n")
	if !ok {
		t.Fatal("README.md: no go block")
	}
	block, _, _ := strings.Cut(rest, "```")
	_, body, ok := strings.Cut(block, "func main() {\n")
	if !ok || !strings.HasPrefix(block, "package main\n") {
		t.Fatal("README.md: go block is not a main program")
	}
	body = strings.TrimSuffix(body, "}\n")
	if body != code {
		t.Error("README.md: go block differs from the first marked example")
	}
	_, rest, ok = strings.Cut(doc, "```text\n")
	if !ok {
		t.Fatal("README.md: no text block")
	}
	got, _, _ := strings.Cut(rest, "\n```")
	gotLines, wantLines := strings.Split(got, "\n"), strings.Split(strings.TrimRight(output, "\n"), "\n")
	for i := 0; i < max(len(gotLines), len(wantLines)); i++ {
		if i >= len(gotLines) || i >= len(wantLines) {
			t.Fatalf("README.md output block: line %d: line count differs", i+1)
		}
		if gotLines[i] != wantLines[i] {
			t.Fatalf("README.md output block: line %d: got %q, want %q", i+1, gotLines[i], wantLines[i])
		}
	}
}

func TestGoDocLinksResolve(t *testing.T) {
	link := regexp.MustCompile(`\]\(([^)]+)\)`)
	for _, name := range []string{"README.md", "INSTALL.md", "CONTRIBUTING.md"} {
		for _, m := range link.FindAllStringSubmatch(readDocFile(t, name), -1) {
			target := m[1]
			// Anchors in the page, and Go generic code such as Complex[T](...), are not links to files.
			if strings.HasPrefix(target, "https://") || strings.HasPrefix(target, "#") || strings.ContainsAny(target, " ,") {
				continue
			}
			if _, err := os.Stat(filepath.Clean(target)); err != nil {
				t.Errorf("%s: link %q is not an https link or a file in go/", name, target)
			}
		}
	}
}

func TestGoChangelogTopVersion(t *testing.T) {
	text := readDocFile(t, "CHANGELOG.md")
	m := regexp.MustCompile(`(?m)^## \[([^\]]+)\]`).FindStringSubmatch(text)
	if len(m) < 2 || m[1] != Version {
		t.Fatalf("CHANGELOG.md: top version %v, want %s", m, Version)
	}
	if !strings.Contains(text, "go/v"+Version) {
		t.Error("CHANGELOG.md: tag form go/v<version> missing")
	}
}

func TestGoFilesHaveNoReplaceLine(t *testing.T) {
	bad := "github.com/ricemath/ricemath-lindblad-rust" + "/go"
	err := filepath.WalkDir(".", func(path string, d os.DirEntry, err error) error {
		if err != nil || d.IsDir() || path == "docs_test.go" || (!strings.HasSuffix(path, ".md") && !strings.HasSuffix(path, ".go") && path != "go.mod") {
			return err
		}
		text := readDocFile(t, path)
		if strings.Contains(text, bad) {
			t.Errorf("%s: names %s", path, bad)
		}
		for _, line := range strings.Split(text, "\n") {
			if strings.Contains(line, "replace") && strings.Contains(line, "ricemath.com/lindblad") {
				t.Errorf("%s: replace line for the module: %q", path, line)
			}
		}
		return nil
	})
	if err != nil {
		t.Fatal(err)
	}
}
