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
	doc := readDocFile(t, "../docs/go.md")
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
	doc := readDocFile(t, "../docs/go.md")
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
		ast.Inspect(fn.Body, func(node ast.Node) bool {
			assign, ok := node.(*ast.AssignStmt)
			if !ok {
				return true
			}
			for _, rhs := range assign.Rhs {
				indexed, ok := rhs.(*ast.IndexExpr)
				if !ok {
					continue
				}
				name, ok := indexed.X.(*ast.Ident)
				if !ok {
					continue
				}
				count++
				if !strings.Contains(doc, "`"+name.Name+"`") {
					t.Errorf("docs/go.md: missing Go function %s", name.Name)
				}
			}
			return true
		})
	}
	if count != 41 {
		t.Errorf("coverage map yielded %d functions, want 41", count)
	}
}
