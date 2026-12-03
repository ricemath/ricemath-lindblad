package lindblad

import (
	"math"
	"testing"

	"github.com/ricemath/ricemath-lindblad-rust/go/internal/fixture"
)

func observeRow[T Float](name string, i []int, a []T) ([]T, error) {
	d := i[0]
	if name == "expectation" {
		op, rho := split(a, 2*d*d)
		z, err := Expectation(d, cm(op), cm(rho))
		return flat([]Complex[T]{z}), err
	}
	switch name {
	case "trace_of":
		z, err := TraceOf(d, cm(a))
		return flat([]Complex[T]{z}), err
	case "hermiticity_defect":
		z, err := HermiticityDefect(d, cm(a))
		return []T{z}, err
	case "purity_of":
		z, err := PurityOf(d, cm(a))
		return []T{z}, err
	}
	rho, rest := split(a, 2*i[1])
	sigma, _ := split(rest, 2*i[2])
	wn := i[4]
	if len(i) == 6 {
		wn = i[5]
	}
	w, out := zeros[T](wn), make([]T, i[3])
	switch name {
	case "hermitian_eigenvalues":
		err := HermitianEigenvalues(d, cm(rho), out, w)
		return out[:min(d, len(out))], err
	case "hermitian_eigensystem":
		err := HermitianEigensystem(d, cm(rho), out, zeros[T](i[4]), w)
		return out[:min(d, len(out))], err
	case "von_neumann_entropy":
		z, err := VonNeumannEntropy(d, cm(rho), w)
		return []T{z}, err
	case "trace_distance":
		z, err := TraceDistance(d, cm(rho), cm(sigma), w)
		return []T{z}, err
	default:
		z, err := StateFidelity(d, cm(rho), cm(sigma), w)
		return []T{z}, err
	}
}

func observeReplay[T Float](t *testing.T) {
	t.Helper()
	names := []string{"expectation", "trace_of", "hermiticity_defect", "purity_of"}
	for j, name := range names {
		r := replay[T](t, name, func(_ string, i []int, a []T) ([]T, error) { return observeRow(name, i, a) })
		t.Logf("%s: %+v", name, r)
		want := choose(j == 0, 16, 12)
		require(t, r.rows == want && r.errorRows == 3 && r.xRows == want-3)
	}
	for _, family := range []string{"entropy", "fidelity"} {
		suffix := choose(is32[T](), "_f32.tsv", ".tsv")
		table := must(fixture.Read("../tests/data/" + family + suffix))
		r := replayReport{}
		for _, row := range table.Rows {
			col := func(name string) string { return row[table.Col(name)] }
			name, i, a := col("function"), ints(col("ints")), args[T](col("args"))
			y, err := observeRow(name, i, a)
			r.rows++
			if col("error") != "-" {
				r.errorRows++
				require(t, replayError(col("error"), err))
				continue
			}
			if err != nil {
				t.Fatalf("%s %s: %v", name, col("case"), err)
			}
			o, x := nums(col("o")), nums(col("x"))
			unit := eps[T]() * num(col("scale"))
			bound := num(col("k")) * unit
			diff := maxDiff(convert[float64](y), o)
			r.worst = math.Max(r.worst, diff/unit)
			if !within(diff, bound) {
				t.Fatalf("%s %s O: %g > %g", name, col("case"), diff, bound)
			}
			require(t, within(maxDiff(convert[float64](y), x), bound+maxDiff(x, o)))
			r.xRows++
			low, err := observeRow(name, i, convert[float32](a))
			require(t, err == nil)
			for k, v := range y {
				require(t, near(low[k], float32(v), 256))
			}
		}
		require(t, r.rows == choose(family == "entropy", 36, 26))
		t.Logf("%s %s: %+v", family, suffix, r)
	}
}

func TestExpectationTraceOfHermiticityDefectPurityOfHermitianEigenvaluesHermitianEigensystemStateFidelityTraceDistanceReplay(t *testing.T) {
	t.Run("f64", observeReplay[float64])
	t.Run("f32", observeReplay[float32])
}

func TestExpectationChecksInArgumentOrder(t *testing.T) {
	good := []Complex[float64]{ComplexOne[float64]()}
	for _, d := range []int{-1, 0, maxDim + 1, math.MaxInt} {
		_, e := Expectation[float64](d, nil, nil)
		checkModelError(t, e, "d")
		_, e = TraceOf[float64](d, nil)
		checkModelError(t, e, "d")
		_, e = HermiticityDefect[float64](d, nil)
		checkModelError(t, e, "d")
		_, e = PurityOf[float64](d, nil)
		checkModelError(t, e, "d")
	}
	for _, bad := range [][]Complex[float64]{nil, {good[0], good[0]}, {NewComplex(math.NaN(), 0.)}, {NewComplex(0., math.Inf(1))}} {
		_, e := Expectation(1, bad, bad)
		checkModelError(t, e, "op")
		_, e = Expectation(1, good, bad)
		checkModelError(t, e, "rho")
		_, e = TraceOf(1, bad)
		checkModelError(t, e, "a")
		_, e = HermiticityDefect(1, bad)
		checkModelError(t, e, "a")
		_, e = PurityOf(1, bad)
		checkModelError(t, e, "rho")
	}
}

func TestStateFidelityPureStatesAndWorkspaceTails(t *testing.T) {
	rho := cm([]float64{1, 0, 0, 0, 0, 0, 0, 0})
	sigma := cm([]float64{.5, 0, 0, -.5, 0, .5, .5, 0})
	w := make([]Complex[float64], 17)
	for i := range w {
		w[i] = ComplexReal(7.)
	}
	require(t, within(math.Abs(must(StateFidelity(2, rho, sigma, w))-.5), 1e-6) && near(w[16].Re, 7., 0))
	for i := range w {
		w[i] = ComplexReal(7.)
	}
	l := []float64{9, 9, 9}
	v := []Complex[float64]{ComplexReal(9.), ComplexReal(9.), ComplexReal(9.), ComplexReal(9.), ComplexReal(9.)}
	sigma[1].Im += epsilon[float64]()
	require(t, HermitianEigensystem(2, sigma, l, v, w[:5]) == nil)
	require(t, near(l[2], 9., 0) && near(v[4].Re, 9., 0) && near(w[4].Re, 7., 0))
}

