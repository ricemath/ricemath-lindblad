package lindblad

import (
	"errors"
	"fmt"
	"math"
	"strconv"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-lindblad-rust/go/internal/fixture"
)

// Numeric fields accept nan, inf, -inf and round-trip decimals; '-' is an empty list.
func num(s string) float64    { return must(strconv.ParseFloat(s, 64)) }
func nums(s string) []float64 { return must(fixture.Floats(s, ";")) }
func must[T any](v T, err error) T {
	if err != nil {
		panic(err)
	}
	return v
}

func ints(s string) []int {
	if s == "-" {
		return nil
	}
	fields := strings.Split(s, ";")
	out := make([]int, len(fields))
	for i, field := range fields {
		v, err := strconv.Atoi(field)
		if err != nil || v < 0 {
			panic("bad integer: " + field)
		}
		out[i] = v
	}
	return out
}

// args rounds to T; every fixture argument is an f32 value.
func args[T Float](s string) []T {
	v := nums(s)
	out := make([]T, len(v))
	for i, x := range v {
		out[i] = T(x)
	}
	return out
}
func within(err, bound float64) bool { return err <= bound }
func eps[T Float]() float64          { return float64(epsilon[T]()) }

// cm drops a last odd value; flat emits row-major re, im pairs.
func cm[T Float](a []T) []Complex[T] {
	z := zeros[T](len(a) / 2)
	for i := range z {
		z[i] = NewComplex(a[2*i], a[2*i+1])
	}
	return z
}

func flat[T Float](z []Complex[T]) []T {
	a := make([]T, 2*len(z))
	for i, v := range z {
		a[2*i], a[2*i+1] = v.Re, v.Im
	}
	return a
}

// split and splitTail cut n to the available length.
func split[T any](a []T, n int) ([]T, []T)     { n = min(n, len(a)); return a[:n], a[n:] }
func splitTail[T any](a []T, n int) ([]T, []T) { return split(a, len(a)-min(n, len(a))) }
func zeros[T Float](n int) []Complex[T]        { return make([]Complex[T], n) }

type replayParts[T Float] struct {
	d           int
	h, jumps    []Complex[T]
	rates, rest []T
}

func (p replayParts[T]) model() (Model[T], error) { return NewModel(p.d, p.h, p.jumps, p.rates) }

// parts preserves short model slices, so validation names the argument.
func parts[T Float](i []int, a []T) replayParts[T] {
	h, a := split(a, 2*i[1])
	j, a := split(a, 2*i[2])
	r, rest := split(a, i[3])
	return replayParts[T]{i[0], cm(h), cm(j), r, rest}
}

func near[T Float](a, b T, k float64) bool {
	return within(math.Abs(float64(a)-float64(b)), k*eps[T]()*math.Max(1, math.Abs(float64(b))))
}

// maxDiff returns infinity for length mismatch and preserves NaN differences.
func maxDiff(a, b []float64) float64 {
	if len(a) != len(b) {
		return math.Inf(1)
	}
	m := 0.0
	for i, x := range a {
		e := math.Abs(x - b[i])
		if math.IsNaN(e) || e > m {
			m = e
		}
	}
	return m
}

type replayReport struct {
	rows, errorRows, xRows int
	worst                  float64 // Route O error in units of eps*scale, with row bound k.
}

func finish(t interface{ Errorf(string, ...any) }, failures []string) {
	if len(failures) > 0 {
		t.Errorf("failed rows:\n%s", strings.Join(failures, "\n"))
	}
}

func replayError(want string, err error) bool {
	if name, ok := strings.CutPrefix(want, "InvalidInput:"); ok {
		var e *InvalidInputError
		return errors.As(err, &e) && e.Name == name
	}
	return want == "NoValue" && errors.Is(err, ErrNoValue)
}

// replay accepts every argument shape through a row adapter returning flattened reals.
// O: max|y-o| <= k*eps*scale. X: max|y-x| <= k*eps*scale + max|x-o|.
// Errors must match kind and input name. All failures are reported together.
func replay[T Float](t interface{ Errorf(string, ...any) }, function string, f func(string, []int, []T) ([]T, error)) replayReport {
	file := choose(is32[T](), "values_f32.tsv", "values.tsv")
	table, err := fixture.Read("../tests/fixtures/" + file)
	if err != nil {
		panic(err)
	}
	var report replayReport
	failures := make([]string, 0)
	for _, row := range table.Rows {
		col := func(name string) string { return row[table.Col(name)] }
		if col("function") != function {
			continue
		}
		report.rows++
		at := fmt.Sprintf("%s %s variant=%s case=%s ints=%s", file, function, col("variant"), col("case"), col("ints"))
		got, err := f(col("variant"), ints(col("ints")), args[T](col("args")))
		if want := col("error"); want != "-" {
			report.errorRows++
			if !replayError(want, err) {
				failures = append(failures, fmt.Sprintf("%s: expected %s, got %v", at, want, err))
			}
			continue
		}
		if err != nil {
			failures = append(failures, fmt.Sprintf("%s: expected a value, got %v", at, err))
			continue
		}
		y, o := widen(got), nums(col("o"))
		unit := eps[T]() * num(col("scale"))
		bound, diff := num(col("k"))*unit, maxDiff(y, o)
		report.worst = math.Max(report.worst, choose(math.IsNaN(diff/unit), 0, diff/unit))
		if !within(diff, bound) {
			failures = append(failures, fmt.Sprintf("%s: route O: error %e, bound %e (%d values, oracle %d)", at, diff, bound, len(y), len(o)))
		}
		if col("x") != "-" {
			report.xRows++
			x := nums(col("x"))
			if !within(maxDiff(y, x), bound+maxDiff(x, o)) {
				failures = append(failures, fmt.Sprintf("%s: route X: error %e", at, maxDiff(y, x)))
			}
		}
	}
	if report.rows == 0 {
		failures = append(failures, file+": no rows of "+function)
	}
	finish(t, failures)
	return report
}

// A recorder proves rejection without marking the containing test as failed.
type replayRecorder struct{ messages []string }

func (r *replayRecorder) Errorf(f string, a ...any) {
	r.messages = append(r.messages, fmt.Sprintf(f, a...))
}

func TestReplayRejectsChangedValues(t *testing.T) {
	r := &replayRecorder{}
	replay[float64](r, "complex_expm", func(v string, i []int, a []float64) ([]float64, error) {
		out, err := expmRow(v, i, a)
		for j := range out {
			out[j] *= 1 + 1e-6
		}
		return out, err
	})
	require(t, len(r.messages) == 1 && strings.HasPrefix(r.messages[0], "failed rows") && strings.Contains(r.messages[0], "route O"))
}

func TestReplayHelpers(t *testing.T) {
	p := parts([]int{2, 4, 0, 0}, []float64{1, 0, 0, 0, 0, 0, -1, 0, .5})
	m, err := p.model()
	require(t, err == nil && m.Dim() == 2 && len(p.rest) == 1)
	h, tail := splitTail([]int{1}, 5)
	require(t, len(h) == 0 && len(tail) == 1 && len(cm([]float64{1, 2, 3})) == 1)
	require(t, len(nums("-"))+len(ints("-")) == 0 && math.IsInf(maxDiff(nil, []float64{0}), 1))
	require(t, !within(maxDiff([]float64{math.NaN(), 0}, []float64{0, 0}), 1))
	r := &replayRecorder{}
	replay[float32](r, "missing", expmRow[float32])
	require(t, len(r.messages) == 1 && strings.Contains(r.messages[0], "no rows"))
	require(t, !replayError("InvalidInput:a", invalid("t", "finite")) && !replayError("NoValue", invalid("a", "finite")))
}

func widen[T Float](a []T) []float64 {
	out := make([]float64, len(a))
	for i, v := range a {
		out[i] = float64(v)
	}
	return out
}
