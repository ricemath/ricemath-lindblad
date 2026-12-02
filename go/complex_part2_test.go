package lindblad

import (
	"errors"
	"math"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-lindblad-rust/go/internal/fixture"
)

func sameComplex[T Float](t *testing.T, got, want Complex[T]) {
	t.Helper()
	if math.Float64bits(float64(got.Re)) != math.Float64bits(float64(want.Re)) || math.Float64bits(float64(got.Im)) != math.Float64bits(float64(want.Im)) {
		t.Fatalf("got %v, want %v", got, want)
	}
}

func TestComplexArithmetic(t *testing.T) {
	p, q := NewComplex(1.0, 2.0), NewComplex(3.0, -1.0)
	for _, c := range []struct{ got, want Complex[float64] }{
		{p.Add(q), NewComplex(4.0, 1.0)},
		{p.Sub(q), NewComplex(-2.0, 3.0)},
		{p.Mul(q), NewComplex(5.0, 5.0)},
		{p.Neg(), NewComplex(-1.0, -2.0)},
		{p.Conj(), NewComplex(1.0, -2.0)},
		{p.Scale(0.5), NewComplex(0.5, 1.0)},
		{ComplexZero[float64]().Add(ComplexOne[float64]()), ComplexReal(1.0)},
		{ComplexReal(2.5), NewComplex(2.5, 0.0)},
		{p.DivReal(2), NewComplex(0.5, 1.0)},
		{p.MulNegI(), NewComplex(2.0, -1.0)},
		{NewComplex(5.0, 5.0).Div(NewComplex(2.0, 1.0)), NewComplex(3.0, 1.0)},
		{NewComplex(5.0, 5.0).Div(NewComplex(1.0, 2.0)), NewComplex(3.0, -1.0)},
	} {
		sameComplex(t, c.got, c.want)
	}
	if math.Abs(NewComplex(-3.0, 2.0).MaxPart()-3) > 0 {
		t.Fatal("max part")
	}
}

func TestComplexDivisionDoesNotOverflow(t *testing.T) {
	big := NewComplex(float32(3e30), float32(4e30))
	q := big.Div(big)
	if math.Abs(float64(q.Re)-1) >= 1e-6 || math.Abs(float64(q.Im)) >= 1e-6 {
		t.Fatal(q)
	}
}

func TestComplexModulusAndFlags(t *testing.T) {
	z := NewComplex(float32(3), float32(4))
	if math.Abs(float64(z.Abs())-5) > 0 || math.Abs(float64(z.NormSqr())-25) > 0 || !z.IsFinite() || !isFinite(NewComplex(float32(3e30), float32(4e30)).Abs()) || NewComplex(1.0, math.NaN()).IsFinite() {
		t.Fatal("modulus or flags")
	}
	var zero Complex[float64]
	sameComplex(t, zero, ComplexZero[float64]())
}

func TestModelAccessors(t *testing.T) {
	h := []Complex[float64]{ComplexReal(1.0), {}, {}, ComplexReal(-1.0)}
	jumps := []Complex[float64]{{}, ComplexOne[float64](), {}, {}, ComplexOne[float64](), {}, {}, ComplexOne[float64]()}
	m, err := NewModel(2, h, jumps, []float64{0.5, 0})
	if err != nil {
		t.Fatal(err)
	}
	if m.Dim() != 2 || m.JumpCount() != 2 || len(m.Hamiltonian()) != 4 || len(m.Jump(2)) != 0 || len(m.Jump(-1)) != 0 || math.Abs(m.Rate(0)-0.5) > 0 || math.Abs(m.Rate(5)) > 0 {
		t.Fatal("accessors")
	}
	sameComplex(t, m.Jump(1)[0], ComplexOne[float64]())
	if &m.Hamiltonian()[0] != &h[0] || &m.Jump(0)[0] != &jumps[0] {
		t.Fatal("must borrow slices")
	}
	if _, err := NewModel(1, h[:1], nil, nil); err != nil {
		t.Fatal(err)
	}
}

func TestModelInputChecksInArgumentOrder(t *testing.T) {
	z := make([]Complex[float32], 4)
	bad := append([]Complex[float32](nil), z...)
	bad[1] = ComplexOne[float32]()
	for _, c := range []struct {
		d     int
		h, l  []Complex[float32]
		rates []float32
		name  string
	}{
		{0, bad, nil, []float32{-1}, "d"},
		{17, z, z, []float32{1}, "d"},
		{2, bad, z, []float32{1}, "h"},
		{2, z, z, []float32{1, 2}, "jumps"},
		{2, z, z, []float32{-1}, "rates"},
	} {
		_, err := NewModel(c.d, c.h, c.l, c.rates)
		checkModelError(t, err, c.name)
	}
}

func checkModelError(t *testing.T, err error, name string) {
	t.Helper()
	var invalid *InvalidInputError
	if !errors.Is(err, ErrInvalidInput) || !errors.As(err, &invalid) || invalid.Name != name {
		t.Fatalf("want %s, got %v", name, err)
	}
}

func TestModelFixtureReplay(t *testing.T) {
	replayModels[float64](t, "values.tsv")
	replayModels[float32](t, "values_f32.tsv")
}

func replayModels[T Float](t *testing.T, file string) {
	t.Helper()
	table, err := fixture.Read("../tests/fixtures/" + file)
	if err != nil {
		t.Fatal(err)
	}
	count, rejected := 0, 0
	for _, row := range table.Rows {
		if !strings.Contains("|lindblad_rhs|liouvillian|effective_hamiltonian|evolve_rk4|evolve_adaptive|steady_state|propagator|evolve_exact|jump_probabilities|apply_jump|no_jump_evolve|jump_trajectory|", "|"+row[0]+"|") {
			continue
		}
		ints, e := fixture.Floats(row[3], ";")
		if e != nil {
			t.Fatal(e)
		}
		args, e := fixture.Floats(row[4], ";")
		if e != nil {
			t.Fatal(e)
		}
		d, hn, jn, rn := int(ints[0]), int(ints[1]), int(ints[2]), int(ints[3])
		entries := make([]Complex[T], hn+jn)
		for i := range entries {
			entries[i] = NewComplex(T(args[2*i]), T(args[2*i+1]))
		}
		rates := make([]T, rn)
		for i := range rates {
			rates[i] = T(args[2*(hn+jn)+i])
		}
		m, e := NewModel(d, entries[:hn], entries[hn:], rates)
		name := strings.TrimPrefix(row[5], "InvalidInput:")
		if name == "d" || name == "h" || name == "jumps" || name == "rates" {
			checkModelError(t, e, name)
			rejected++
			continue
		}
		if e != nil {
			t.Fatalf("%s %s: %v", row[0], row[2], e)
		}
		if m.Dim() != d || m.JumpCount() != rn {
			t.Fatal("fixture counts")
		}
		for i, z := range m.Hamiltonian() {
			sameComplex(t, z, entries[i])
		}
		for k := range rn {
			for i, z := range m.Jump(k) {
				sameComplex(t, z, entries[hn+k*d*d+i])
			}
			if math.Float64bits(float64(m.Rate(k))) != math.Float64bits(float64(rates[k])) {
				t.Fatal("fixture rate")
			}
		}
		count++
	}
	if count == 0 || rejected == 0 {
		t.Fatal("empty replay")
	}
	t.Logf("%s model replay: %d values, %d argument errors", file, count, rejected)
}

func TestComplexMatrixAndLimits(t *testing.T) {
	a := []Complex[float64]{NewComplex(1.0, 2.0), NewComplex(3.0, 4.0)}
	sameComplex(t, get(a, 1), a[1])
	sameComplex(t, get(a, 9), ComplexZero[float64]())
	set(a, 0, ComplexReal(5.0))
	set(a, 9, ComplexReal(7.0))
	sameComplex(t, get(a, 0), ComplexReal(5.0))
	r := []float32{1, 2}
	set(r, 1, 3)
	set(r, 5, 3)
	if get(r, 1) <= 2.5 || get(r, 7) > 0 {
		t.Fatal("real access")
	}
	h := []Complex[float64]{NewComplex(1.0, 9.0), NewComplex(99.0, 99.0), NewComplex(0.5, 0.25), ComplexReal(2.0)}
	sameComplex(t, hermAt(h, 2, 0, 0), ComplexReal(1.0))
	sameComplex(t, hermAt(h, 2, 1, 0), NewComplex(0.5, 0.25))
	sameComplex(t, hermAt(h, 2, 0, 1), NewComplex(0.5, -0.25))
	if maxDim != 16 || maxSuper != 256 {
		t.Fatal("limits")
	}
}
