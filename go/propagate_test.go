package lindblad

import (
	"math"
	"testing"
)

func propagateRow[T Float](name string, i []int, a []T) ([]T, error) {
	p := parts(i, a)
	m, err := p.model()
	if err != nil {
		return nil, err
	}
	n := i[0] * i[0]
	if name == "propagator" {
		out := zeros[T](n * n)
		err = Propagator(&m, p.rest[0], out, zeros[T](3*n*n))
		return flat(out), err
	}
	out := zeros[T](n)
	err = EvolveExact(&m, cm(p.rest[:2*n]), p.rest[2*n], out, zeros[T](4*n*n))
	return flat(out), err
}

func propagateReplay[T Float](t *testing.T) {
	for _, c := range []struct {
		name          string
		rows, errs, x int
	}{
		{"propagator", 13, 7, 6},
		{"evolve_exact", 14, 8, 6},
	} {
		r := replay[T](t, c.name, func(_ string, i []int, a []T) ([]T, error) { return propagateRow(c.name, i, a) })
		t.Logf("%s: %+v", c.name, r)
		require(t, r.rows == c.rows && r.errorRows == c.errs && r.xRows == c.x)
	}
}

func TestEvolveExactPropagatorReplay(t *testing.T) {
	t.Run("f64", propagateReplay[float64])
	t.Run("f32", propagateReplay[float32])
}

func drivenModel[T Float](h []Complex[T]) Model[T] {
	j := []Complex[T]{ComplexZero[T](), ComplexOne[T](), ComplexZero[T](), ComplexZero[T]()}
	return must(NewModel(2, h, j, []T{1}))
}

func drivenH[T Float]() []Complex[T] {
	return []Complex[T]{ComplexReal[T](0.5), NewComplex[T](0.25, -0.125), NewComplex[T](0.25, 0.125), ComplexReal[T](-0.5)}
}

func prop[T Float](m *Model[T], tm T) []Complex[T] {
	n := m.Dim() * m.Dim()
	out := zeros[T](n * n)
	must(0, Propagator(m, tm, out, zeros[T](3*n*n)))
	return out
}

func evolve[T Float](m *Model[T], rho []Complex[T], tm T) []Complex[T] {
	n := m.Dim() * m.Dim()
	out := zeros[T](n)
	must(0, EvolveExact(m, rho, tm, out, zeros[T](4*n*n)))
	return out
}

func nearC[T Float](a, b Complex[T], k float64) bool {
	return near(a.Re, b.Re, k) && near(a.Im, b.Im, k)
}

func routeP[T Float](t *testing.T) {
	m := drivenModel(drivenH[T]())
	for i, z := range prop(&m, 0) {
		require(t, z.Re == choose(i/4 == i%4, T(1), 0) && z.Im == 0)
	}
	for _, c := range [][2]float64{{0.25, 0.5}, {-0.125, 0.375}} {
		p, q, total := prop(&m, T(c[0])), prop(&m, T(c[1])), prop(&m, T(c[0]+c[1]))
		for col := range 4 {
			target := choose(col == 0 || col == 3, ComplexOne[T](), ComplexZero[T]())
			require(t, nearC(p[col].Add(p[12+col]), target, 256))
		}
		for i := range 16 {
			require(t, nearC(entry(4, p, q, i/4, i%4), total[i], 1024))
		}
	}
	cold := drivenModel(zeros[T](4))
	ground := []Complex[T]{ComplexOne[T](), ComplexZero[T](), ComplexZero[T](), ComplexZero[T]()}
	excited := []Complex[T]{ComplexZero[T](), ComplexZero[T](), ComplexZero[T](), ComplexOne[T]()}
	for _, tm := range []float64{0, 0.125, 1, 4, -0.25} {
		ee := exp(-T(tm))
		for i, z := range evolve(&cold, ground, T(tm)) {
			require(t, nearC(z, ground[i], 64))
		}
		rho := evolve(&cold, excited, T(tm))
		require(t, nearC(rho[3], ComplexReal(ee), 64) && nearC(rho[0], ComplexReal(1-ee), 64))
		require(t, nearC(rho[1], ComplexZero[T](), 64) && nearC(rho[2], ComplexZero[T](), 64))
	}
}

func TestEvolveExactPropagatorRouteP(t *testing.T) {
	t.Run("f64", routeP[float64])
	t.Run("f32", routeP[float32])
}

func TestEvolveExactPropagatorF32AgreesWithF64(t *testing.T) {
	m64, m32 := drivenModel(drivenH[float64]()), drivenModel(drivenH[float32]())
	rho64 := []Complex[float64]{ComplexReal(.5), NewComplex(.125, -.25), NewComplex(.125, .25), ComplexReal(.5)}
	rho32 := cm(convert[float32](flat(rho64)))
	for _, tm := range []float64{-0.25, 0, 0.5, 2} {
		a, b := flat(prop(&m32, float32(tm))), convert[float32](flat(prop(&m64, tm)))
		c, d := flat(evolve(&m32, rho32, float32(tm))), convert[float32](flat(evolve(&m64, rho64, tm)))
		for i := range a {
			require(t, near(a[i], b[i], 2048))
		}
		for i := range c {
			require(t, near(c[i], d[i], 2048))
		}
	}
}

func TestEvolveExactChecksPrecedeWritesAndNameFirstBadArgument(t *testing.T) {
	h := zeros[float64](4)
	m := must(NewModel(2, h, nil, nil))
	fill := func(n int, v float64) []Complex[float64] {
		s := make([]Complex[float64], n)
		for i := range s {
			s[i] = ComplexReal(v)
		}
		return s
	}
	out, work, nan := fill(17, 7), fill(65, 9), math.NaN()
	for _, c := range []struct {
		n          int
		t          float64
		o, w       int
		name       string
		isPropagat bool
	}{
		{3, nan, 0, 0, "rho0", false},
		{4, nan, 0, 0, "t", false},
		{4, 0, 3, 0, "out", false},
		{4, 0, 4, 63, "work", false},
		{4, nan, 0, 0, "t", true},
		{4, 0, 15, 0, "out", true},
		{4, 0, 16, 47, "work", true},
	} {
		if c.isPropagat {
			checkModelError(t, Propagator(&m, c.t, out[:c.o], work[:c.w]), c.name)
		} else {
			checkModelError(t, EvolveExact(&m, h[:c.n], c.t, out[:c.o], work[:c.w]), c.name)
		}
	}
	for _, z := range out {
		require(t, z.Re == 7)
	}
	for _, z := range work {
		require(t, z.Re == 9)
	}
	require(t, Propagator(&m, 0, out, work) == nil && out[16].Re == 7)
	require(t, EvolveExact(&m, h, 0, out, work) == nil && out[4].Re == 0 && out[0].Re == 0 && work[64].Re == 9)
}

func TestCorrelationSeriesAndTwoTimeCorrelation(t *testing.T) {
	proj := []Complex[float64]{ComplexZero[float64](), ComplexZero[float64](), ComplexZero[float64](), ComplexOne[float64]()}
	m := must(NewModel(2, zeros[float64](4), []Complex[float64]{{}, ComplexOne[float64](), {}, {}}, []float64{1}))
	work := zeros[float64](4*16 + 8)
	out := zeros[float64](4)
	require(t, CorrelationSeries(&m, proj, proj, proj, 0.5, out, work) == nil)
	for k, z := range out {
		require(t, nearC(z, ComplexReal(math.Exp(-0.5*float64(k))), 64))
	}
	v, err := TwoTimeCorrelation(&m, proj, proj, proj, 1.5, work)
	require(t, err == nil && nearC(v, ComplexReal(math.Exp(-1.5)), 64))
	_, err = TwoTimeCorrelation(&m, proj, proj, proj, -1, work)
	checkModelError(t, err, "tau")
	checkModelError(t, CorrelationSeries(&m, proj[:3], proj, proj, 1, out, work), "a")
	checkModelError(t, CorrelationSeries(&m, proj, proj, proj, 1, out[:0], work), "out")
	checkModelError(t, CorrelationSeries(&m, proj, proj, proj, 1, out, work[:71]), "work")
}
