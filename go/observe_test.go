package lindblad

import (
	"errors"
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
			spectralProperties(t, name, i, a, y, bound)
		}
		require(t, r.rows == choose(family == "entropy", 36, 26))
		t.Logf("%s %s: %+v", family, suffix, r)
	}
}

func spectralProperties[T Float](t *testing.T, name string, i []int, a, y []T, bound float64) {
	t.Helper()
	d := i[0]
	rho := cm(a[:2*i[1]])
	switch name {
	case "hermitian_eigenvalues", "hermitian_eigensystem":
		var sum, trace T
		for k, v := range y {
			sum += v
			trace += rho[k*d+k].Re
			if k > 0 {
				require(t, y[k-1] <= v)
			}
		}
		require(t, within(float64(abs(sum-trace)), bound*float64(d)))
		if name == "hermitian_eigensystem" {
			values, vectors := make([]T, d), zeros[T](d*d)
			require(t, HermitianEigensystem(d, rho, values, vectors, zeros[T](d*d)) == nil)
			observeVectors(t, d, rho, values, vectors)
		}
	case "state_fidelity":
		sigma := cm(a[2*i[1] : 2*(i[1]+i[2])])
		w := zeros[T](4 * d * d)
		require(t, near(y[0], must(StateFidelity(d, sigma, rho, w)), 256))
		tr := must(TraceOf(d, rho)).Re
		require(t, near(must(StateFidelity(d, rho, rho, w)), T(tr*tr), 256))
		distance := must(TraceDistance(d, rho, sigma, w))
		slack := T(256) * epsilon[T]()
		require(t, 1-sqrt(y[0]) <= distance+slack && distance <= sqrt(fmax(1-y[0], 0))+slack)
	}
}

func observeVectors[T Float](t *testing.T, d int, a []Complex[T], l []T, v []Complex[T]) {
	t.Helper()
	var norm, orthogonal T
	for _, z := range a {
		norm = hypot(norm, z.Abs())
	}
	bound := 64 * float64(d) * eps[T]() * math.Max(1, float64(norm))
	for k := 0; k < d; k++ {
		var residual T
		for i := 0; i < d; i++ {
			av, dot := ComplexZero[T](), ComplexZero[T]()
			for j := 0; j < d; j++ {
				av = av.Add(a[i*d+j].Mul(v[j*d+k]))
				dot = dot.Add(v[j*d+i].Conj().Mul(v[j*d+k]))
			}
			residual = hypot(residual, av.Sub(v[i*d+k].Scale(l[k])).Abs())
			orthogonal = hypot(orthogonal, dot.Sub(ComplexReal(choose(i == k, T(1), T(0)))).Abs())
		}
		require(t, within(float64(residual), bound))
	}
	require(t, within(float64(orthogonal), bound))
}

func TestExpectationTraceOfHermiticityDefectPurityOfHermitianEigenvaluesHermitianEigensystemStateFidelityTraceDistanceReplay(t *testing.T) {
	t.Run("f64", observeReplay[float64])
	t.Run("f32", observeReplay[float32])
}

func observeProperties[T Float](t *testing.T) {
	t.Helper()
	z, one := ComplexZero[T](), ComplexOne[T]()
	c := func(re, im float64) Complex[T] { return NewComplex(T(re), T(im)) }
	identity := []Complex[T]{one, z, z, one}
	states := [][]Complex[T]{{one, z, z, z}, {c(.5, 0), c(0, -.5), c(0, .5), c(.5, 0)}, {c(.75, 0), c(.125, .25), c(.125, -.25), c(.25, 0)}}
	for _, rho := range states {
		e, tr := must(Expectation(2, identity, rho)), must(TraceOf(2, rho))
		require(t, math.Float64bits(float64(e.Re)) == math.Float64bits(float64(tr.Re)) && math.Float64bits(float64(e.Im)) == math.Float64bits(float64(tr.Im)))
		require(t, math.Float64bits(float64(must(HermiticityDefect(2, rho)))) == 0)
	}
	require(t, near(must(HermiticityDefect(2, []Complex[T]{z, one, z, z})), T(1), 0))
	observeStateLimits[T](t)

	a := []Complex[T]{c(.3, .2), c(-.7, .1), c(.5, -.4), c(.8, .6)}
	b := []Complex[T]{c(.1, -.6), c(.9, .2), c(-.3, .8), c(.4, -.1)}
	alpha, beta := c(.7, -.2), c(-.4, .3)
	combined := zeros[T](4)
	for k := range combined {
		combined[k] = alpha.Mul(a[k]).Add(beta.Mul(b[k]))
	}
	for _, rho := range states {
		want := alpha.Mul(must(Expectation(2, a, rho))).Add(beta.Mul(must(Expectation(2, b, rho))))
		got := must(Expectation(2, combined, rho))
		require(t, near(got.Re, want.Re, 16) && near(got.Im, want.Im, 16))
	}
	rho := []Complex[T]{c(0, 1), c(2, 0), c(3, 0), z}
	e := must(Expectation(2, identity, rho))
	require(t, near(e.Re, T(0), 0) && near(e.Im, T(1), 0))
	require(t, near(must(PurityOf(2, rho)), T(11), 0))
	require(t, near(must(HermiticityDefect(2, rho)), T(2), 0))
}

func observeStateLimits[T Float](t *testing.T) {
	t.Helper()
	for d := 1; d <= maxDim; d++ {
		psi, rho, mixed, pure := zeros[T](d), zeros[T](d*d), zeros[T](d*d), zeros[T](d*d)
		n := T(d)
		for i := range psi {
			psi[i] = NewComplex(cos(T(i)), sin(T(i))).DivReal(sqrt(n))
		}
		for k := range rho {
			rho[k] = psi[k/d].Mul(psi[k%d].Conj())
		}
		for i := 0; i < d; i++ {
			mixed[i*d+i] = ComplexReal(1 / n)
		}
		pure[0] = ComplexOne[T]()
		require(t, near(must(PurityOf(d, rho)), T(1), 8*float64(d)) && near(must(PurityOf(d, mixed)), 1/n, 4))
		w := zeros[T](d*d + d)
		ab := must(TraceDistance(d, pure, mixed, w))
		got := []T{must(VonNeumannEntropy(d, pure, w)), must(VonNeumannEntropy(d, mixed, w)), must(TraceDistance(d, pure, pure, w)), must(TraceDistance(d, mixed, pure, w))}
		want := []T{0, ln(n), 0, ab}
		for k, v := range got {
			require(t, near(v, want[k], 32))
		}
		require(t, ab >= 0 && ab <= 1)
	}
}

func TestExpectationPurityOfTraceDistanceProperties(t *testing.T) {
	t.Run("f64", observeProperties[float64])
	t.Run("f32", observeProperties[float32])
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
	observeVectors(t, 2, sigma, l, v)
	require(t, near(l[2], 9., 0) && near(v[4].Re, 9., 0) && near(w[4].Re, 7., 0))
}

func observeOverflow[T Float](t *testing.T) {
	t.Helper()
	maxValue := T(num("1.7976931348623157e308"))
	if is32[T]() {
		maxValue = T(math.MaxFloat32)
	}
	a := []Complex[T]{ComplexReal(maxValue), ComplexReal(maxValue), ComplexReal(maxValue), ComplexReal(maxValue)}
	w := zeros[T](16)
	errs := make([]error, 0, 3)
	errs = append(errs, HermitianEigensystem(2, a, make([]T, 2), zeros[T](4), w))
	_, e := StateFidelity(2, a, a, w)
	errs = append(errs, e)
	_, e = StateFidelity(1, a[:1], a[:1], w)
	errs = append(errs, e)
	for _, err := range errs {
		var nv *NoValueError
		require(t, errors.As(err, &nv))
	}
}

func TestHermitianEigensystemStateFidelityOverflow(t *testing.T) {
	t.Run("f64", observeOverflow[float64])
	t.Run("f32", observeOverflow[float32])
}

func TestExpectationTraceOfPurityOfF32AgreesWithF64(t *testing.T) {
	a := cm([]float64{.3, .2, -.7, .1, .5, -.4, .8, .6})
	b := cm([]float64{.1, -.6, .9, .2, -.3, .8, .4, -.1})
	a32, b32 := cm(convert[float32](flat(a))), cm(convert[float32](flat(b)))
	e, e32 := must(Expectation(2, a, b)), must(Expectation(2, a32, b32))
	tr, tr32 := must(TraceOf(2, b)), must(TraceOf(2, b32))
	hi := []float64{e.Re, e.Im, tr.Re, tr.Im, must(HermiticityDefect(2, b)), must(PurityOf(2, b))}
	lo := []float32{e32.Re, e32.Im, tr32.Re, tr32.Im, must(HermiticityDefect(2, b32)), must(PurityOf(2, b32))}
	for i, v := range lo {
		require(t, near(v, float32(hi[i]), 64))
	}
}
