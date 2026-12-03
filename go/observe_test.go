package lindblad

import (
	"math"
	"testing"

	"github.com/ricemath/ricemath-lindblad-rust/go/internal/fixture"
)

func observeRow[T Float](name string, i []int, a []T) ([]T, error) {
	d := i[0]
	var z Complex[T]
	var v T
	var err error
	switch name {
	case "expectation":
		op, rho := split(a, 2*d*d)
		z, err = Expectation(d, cm(op), cm(rho))
	case "trace_of":
		z, err = TraceOf(d, cm(a))
	case "hermiticity_defect":
		v, err = HermiticityDefect(d, cm(a))
	case "purity_of":
		v, err = PurityOf(d, cm(a))
	default:
		rho, rest := split(a, 2*i[1])
		sigma, _ := split(rest, 2*i[2])
		w, out := zeros[T](i[len(i)-1]), make([]T, i[3])
		switch name {
		case "hermitian_eigenvalues":
			err = HermitianEigenvalues(d, cm(rho), out, w)
		case "hermitian_eigensystem":
			err = HermitianEigensystem(d, cm(rho), out, zeros[T](i[4]), w)
		case "von_neumann_entropy":
			v, err = VonNeumannEntropy(d, cm(rho), w)
		case "trace_distance":
			v, err = TraceDistance(d, cm(rho), cm(sigma), w)
		case "state_fidelity":
			v, err = StateFidelity(d, cm(rho), cm(sigma), w)
		}
		if name == "hermitian_eigenvalues" || name == "hermitian_eigensystem" {
			return out[:min(d, len(out))], err
		}
	}
	return choose(name == "expectation" || name == "trace_of", []T{z.Re, z.Im}, []T{v}), err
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
		for _, name := range []string{"expectation", "trace_of", "hermiticity_defect", "purity_of"} {
			_, e := observeRow[float64](name, []int{d}, nil)
			checkModelError(t, e, "d")
		}
	}
	for _, bad := range [][]Complex[float64]{nil, {good[0], good[0]}, {NewComplex(math.NaN(), 0.)}, {NewComplex(0., math.Inf(1))}} {
		_, e := Expectation(1, bad, bad)
		checkModelError(t, e, "op")
		_, e = Expectation(1, good, bad)
		checkModelError(t, e, "rho")
		for name, input := range map[string]string{"trace_of": "a", "hermiticity_defect": "a", "purity_of": "rho"} {
			_, e = observeRow(name, []int{1}, flat(bad))
			checkModelError(t, e, input)
		}
	}
}
