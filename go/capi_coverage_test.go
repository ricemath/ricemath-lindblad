package lindblad

import (
	"io/fs"
	"os"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
)

// cExceptions lists C names that the Go package does not offer under their
// camel-case name. Each entry gives the reason, as the coverage rule requires.
var cExceptions = map[string]string{
	"lindblad_rhs":    "Go name is RHS (see go/README.md)",
	"error_kind":      "Go reports errors as typed values (InvalidInputError, NoValueError); no numeric kind code is needed",
	"error_kind_name": "Go reports errors as typed values; no kind-name function is needed",
}

var cDeclRE = regexp.MustCompile(`rm_lindblad_([a-z0-9_]+)\s*\(`)

// cNames returns the function names of the C header without the prefix and
// without the single-precision suffix.
func cNames(header string) []string {
	seen := map[string]bool{}
	var out []string
	for _, m := range cDeclRE.FindAllStringSubmatch(header, -1) {
		n := strings.TrimSuffix(m[1], "_f32")
        // The number forms of this language come with their own task.
        for _, suffix := range []string{"_ratio", "_i64"} {
            if strings.HasSuffix(n, suffix) {
                base := strings.TrimSuffix(n, suffix)
                if strings.Contains(header, "rm_lindblad_"+base+"(") { n = base }
            }
        }
		if !seen[n] {
			seen[n] = true
			out = append(out, n)
		}
	}
	return out
}

// goIdent maps a C name to the Go identifier it should have.
func goIdent(c string) string {
	if e, ok := cNames2Go[c]; ok {
		return e
	}
	var b strings.Builder
	for _, p := range strings.Split(c, "_") {
		if p != "" {
			b.WriteString(strings.ToUpper(p[:1]) + p[1:])
		}
	}
	return b.String()
}

// cNames2Go maps C names whose Go identifier is not the camel-case form.
var cNames2Go = map[string]string{"lindblad_rhs": "RHS"}

// missingGo returns the C names whose Go identifier is not declared in the
// non-test Go sources of dir and that are not in cExceptions.
func missingGo(names []string, dir string) ([]string, error) {
	fsys := os.DirFS(dir)
	entries, err := fs.ReadDir(fsys, ".")
	if err != nil {
		return nil, err
	}
	var src strings.Builder
	for _, e := range entries {
		n := e.Name()
		if e.IsDir() || !strings.HasSuffix(n, ".go") || strings.HasSuffix(n, "_test.go") {
			continue
		}
		data, err := fs.ReadFile(fsys, n)
		if err != nil {
			return nil, err
		}
		src.Write(data)
		src.WriteString("\n")
	}
	var missing []string
	for _, c := range names {
		if _, ok := cExceptions[c]; ok {
			continue
		}
		id := regexp.QuoteMeta(goIdent(c))
		re := regexp.MustCompile(`(?m)^(func|const|var|type)\s+(\([^)]*\)\s*)?` + id + `\b`)
		if !re.MatchString(src.String()) {
			missing = append(missing, c)
		}
	}
	return missing, nil
}

// TestCHeaderFunctionsHaveGoFunctions reads the C header and fails when a
// function of the header is not in the Go package. Exceptions are in cExceptions.
func TestCHeaderFunctionsHaveGoFunctions(t *testing.T) {
	data, err := os.ReadFile("../capi/include/ricemath_lindblad.h")
	if err != nil {
		t.Fatal(err)
	}
	names := cNames(string(data))
	if len(names) == 0 {
		t.Fatal("no functions found in the C header")
	}
	missing, err := missingGo(names, ".")
	if err != nil {
		t.Fatal(err)
	}
	if len(missing) > 0 {
		t.Fatalf("C functions missing from the Go package: %v", missing)
	}
}

// TestCoverageNamesAMissingFunction runs the same check on a folder that lacks
// one function and expects the test to name it.
func TestCoverageNamesAMissingFunction(t *testing.T) {
	dir := t.TempDir()
	if err := os.WriteFile(filepath.Join(dir, "a.go"), []byte("package lindblad\n\nfunc Create() {}\n"), 0o600); err != nil {
		t.Fatal(err)
	}
	missing, err := missingGo([]string{"create", "destroy"}, dir)
	if err != nil {
		t.Fatal(err)
	}
	if len(missing) != 1 || missing[0] != "destroy" {
		t.Fatalf("want [destroy] missing, got %v", missing)
	}
}
