package lindblad

import (
	"errors"
	"fmt"
	"math"
	"os"
	"path/filepath"
	"slices"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-lindblad-rust/go/internal/fixture"
)

func TestVersion(t *testing.T) {
	data, err := os.ReadFile("../Cargo.toml")
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(data), "\nversion = \""+Version+"\"\n") {
		t.Fatal("Version differs from Cargo.toml")
	}
}

func TestModule(t *testing.T) {
	data, err := os.ReadFile("go.mod")
	if err != nil {
		t.Fatal(err)
	}
	if string(data) != "module github.com/ricemath/ricemath-lindblad-rust/go\n\ngo 1.24\n" {
		t.Fatalf("unexpected module: %s", data)
	}
	if _, err := os.Stat("go.sum"); !errors.Is(err, os.ErrNotExist) {
		t.Fatalf("go.sum must be absent: %v", err)
	}
}

func TestErrors(t *testing.T) {
	invalid := &InvalidInputError{Name: "d", Reason: "is outside its range"}
	absent := &NoValueError{Reason: "not unique"}
	for _, tc := range []struct {
		err, sentinel, other error
		text                 string
	}{
		{invalid, ErrInvalidInput, ErrNoValue, "invalid input d: is outside its range"},
		{absent, ErrNoValue, ErrInvalidInput, "no value: not unique"},
	} {
		wrapped := fmt.Errorf("context: %w", tc.err)
		if !errors.Is(wrapped, tc.sentinel) || errors.Is(wrapped, tc.other) || errors.Is(wrapped, nil) {
			t.Fatalf("wrong identity: %v", wrapped)
		}
		if tc.err.Error() != tc.text {
			t.Fatalf("wrong text: %v", tc.err)
		}
	}
	var gotInvalid *InvalidInputError
	if !errors.As(fmt.Errorf("context: %w", invalid), &gotInvalid) || *gotInvalid != *invalid {
		t.Fatal("InvalidInputError fields lost")
	}
	var gotAbsent *NoValueError
	if !errors.As(fmt.Errorf("context: %w", absent), &gotAbsent) || *gotAbsent != *absent {
		t.Fatal("NoValueError fields lost")
	}
}

func TestFixtureTables(t *testing.T) {
	columns := strings.Split("function\tvariant\tcase\tints\targs\terror\to\tscale\tk\tx", "\t")
	for _, name := range []string{"values.tsv", "values_f32.tsv"} {
		table, err := fixture.Read("../tests/fixtures/" + name)
		if err != nil {
			t.Fatal(err)
		}
		if len(table.Rows) != 381 || !slices.Equal(table.Columns, columns) {
			t.Fatalf("%s: %d rows, columns %v", name, len(table.Rows), table.Columns)
		}
		for i, col := range columns {
			if table.Col(col) != i {
				t.Fatalf("column %s", col)
			}
		}
		if table.Col("missing") != -1 {
			t.Fatal("missing column found")
		}
	}
}

func TestFixtureReadErrors(t *testing.T) {
	path := filepath.Join(t.TempDir(), "table.tsv")
	for _, text := range []string{"a\tb\n1\n", "a\tb\n1\t2\t3\n", "# only comment\n"} {
		if err := os.WriteFile(path, []byte(text), 0o600); err != nil {
			t.Fatal(err)
		}
		if _, err := fixture.Read(path); err == nil {
			t.Fatalf("accepted malformed table %q", text)
		}
	}
	if _, err := fixture.Read(path + ".missing"); err == nil {
		t.Fatal("accepted missing file")
	}
	if err := os.WriteFile(path, []byte("# comment\na\tb\n1\t\n"), 0o600); err != nil {
		t.Fatal(err)
	}
	table, err := fixture.Read(path)
	if err != nil || len(table.Rows) != 1 || table.Rows[0][1] != "" {
		t.Fatalf("empty field: %v, %v", table, err)
	}
}

func TestFixtureFloats(t *testing.T) {
	for _, tc := range []struct {
		field string
		ok    bool
		want  float64
	}{
		{"-", false, 0}, {"nan", true, math.NaN()}, {"inf", true, math.Inf(1)}, {"-inf", true, math.Inf(-1)}, {"1.25", true, 1.25},
	} {
		got, ok, err := fixture.Float(tc.field)
		if err != nil || ok != tc.ok || (math.Float64bits(got) != math.Float64bits(tc.want) && !(math.IsNaN(got) && math.IsNaN(tc.want))) {
			t.Fatalf("Float(%q): %v, %v, %v", tc.field, got, ok, err)
		}
	}
	if _, _, err := fixture.Float("bad"); err == nil {
		t.Fatal("accepted invalid float")
	}
	values, err := fixture.Floats("1.25;-inf;nan", ";")
	if err != nil || len(values) != 3 || math.Float64bits(values[0]) != math.Float64bits(1.25) || !math.IsInf(values[1], -1) || !math.IsNaN(values[2]) {
		t.Fatalf("list: %v, %v", values, err)
	}
	values, err = fixture.Floats("-", ";")
	if err != nil || len(values) != 0 {
		t.Fatalf("absent list: %v, %v", values, err)
	}
	for _, field := range []string{"bad", "1;-"} {
		if _, err := fixture.Floats(field, ";"); err == nil {
			t.Fatalf("accepted list %q", field)
		}
	}
}
