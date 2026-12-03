package lindblad

import (
	"math"
	"testing"
)

func steadyRow[T Float](_ string, i []int, a []T) ([]T, error) {
	m, err := parts(i, a).model()
	if err != nil {
		return nil, err
	}
	d := i[0]
	out := zeros[T](d * d)
	err = SteadyState(&m, out, zeros[T](d*d*d*d+d*d))
	return flat(out), err
}

func steadyReplay[T Float](t *testing.T) {
	r := replay[T](t, "steady_state", steadyRow[T])
	t.Logf("steady_state: %+v", r)
	require(t, r.rows == 18 && r.errorRows == 8 && r.xRows == 10)
}

func TestSteadyStateReplay(t *testing.T) {
	t.Run("f64", steadyReplay[float64])
	t.Run("f32", steadyReplay[float32])
}

func realC[T Float](x float64) Complex[T] { return ComplexReal(T(x)) }

// drivenQubit is H = 0.5 sigma_z + 0.25 sigma_x with decay 0.75 and dephasing 0.125.
func drivenQubit[T Float]() (h, jumps []Complex[T], rates []T) {
	h = []Complex[T]{realC[T](-.5), realC[T](.25), realC[T](.25), realC[T](.5)}
	jumps = zeros[T](8)
	jumps[1], jumps[4], jumps[7] = ComplexOne[T](), realC[T](-1), ComplexOne[T]()
	return h, jumps, []T{.75, .125}
}

func solveSteady[T Float](d int, h, jumps []Complex[T], rates []T) []Complex[T] {
	m, n := must(NewModel(d, h, jumps, rates)), d*d
	out := zeros[T](n)
	must(0, SteadyState(&m, out, zeros[T](n*n+n)))
	return out
}

func frobenius[T Float](a []Complex[T]) T {
	var sum T
	for _, z := range a {
		sum += z.NormSqr()
	}
	return sqrt(sum)
}

func steadyDriven[T Float](t *testing.T) {
	h, jumps, rates := drivenQubit[T]()
	rho := solveSteady(2, h, jumps, rates)
	tr := rho[0].Add(rho[3]).Sub(ComplexOne[T]())
	require(t, within(float64(tr.Abs()), float64(16*epsilon[T]()*4)))
	for i := range 2 {
		for j := range 2 {
			defect := rho[i*2+j].Sub(rho[j*2+i].Conj())
			require(t, within(float64(defect.Abs()), float64(64*epsilon[T]()*4)))
		}
	}
	m := must(NewModel(2, h, jumps, rates))
	rhs := zeros[T](4)
	require(t, RHS(&m, rho, rhs, zeros[T](8)) == nil)
	term := frobenius(h) * frobenius(rho)
	for k, g := range rates {
		ln := frobenius(jumps[k*4 : k*4+4])
		term += g * ln * ln * frobenius(rho)
	}
	limit := float64(64 * epsilon[T]() * 4 * fmax(term, 1))
	for _, z := range rhs {
		require(t, within(float64(z.Abs()), limit))
	}
}

func steadyThermal[T Float](t *testing.T) {
	const d = 4
	nbar := T(.5)
	number, lower, raise := zeros[T](d*d), zeros[T](d*d), zeros[T](d*d)
	for l := range d {
		number[l*d+l] = realC[T](float64(l))
	}
	for l := 1; l < d; l++ {
		lower[(l-1)*d+l] = ComplexReal(sqrt(T(l)))
		raise[l*d+l-1] = ComplexReal(sqrt(T(l)))
	}
	rho := solveSteady(d, number, append(lower, raise...), []T{1 + nbar, nbar})
	q, sum, w := nbar/(1+nbar), T(0), make([]T, d)
	for l, next := 0, T(1); l < d; l++ {
		w[l], sum, next = next, sum+next, next*q
	}
	for i := range d * d {
		want := choose(i/d == i%d, ComplexReal(w[i/d]/sum), ComplexZero[T]())
		require(t, within(float64(rho[i].Sub(want).Abs()), float64(256*epsilon[T]())))
	}
}

func steadyErrors[T Float](t *testing.T) {
	z := ComplexZero[T]()
	closed := must(NewModel(2, []Complex[T]{realC[T](-.5), z, z, realC[T](.5)}, nil, nil))
	sz := []Complex[T]{realC[T](-1), z, z, ComplexOne[T]()}
	dephase := must(NewModel(2, zeros[T](4), sz, []T{1}))
	for _, m := range []Model[T]{closed, dephase} {
		err := SteadyState(&m, zeros[T](4), zeros[T](20))
		require(t, err != nil && replayError("NoValue", err))
	}
	h, jumps, rates := drivenQubit[T]()
	m := must(NewModel(2, h, jumps, rates))
	checkModelError(t, SteadyState(&m, zeros[T](4), zeros[T](19)), "work")
	checkModelError(t, SteadyState(&m, zeros[T](3), zeros[T](20)), "out")
}

func TestSteadyStateRouteP(t *testing.T) {
	for _, f := range []func(*testing.T){steadyDriven[float64], steadyThermal[float64], steadyErrors[float64]} {
		f(t)
	}
	for _, f := range []func(*testing.T){steadyDriven[float32], steadyThermal[float32], steadyErrors[float32]} {
		f(t)
	}
}

func TestSteadyStatePrecisionsAgree(t *testing.T) {
	h, j, r := drivenQubit[float64]()
	h32, j32, r32 := drivenQubit[float32]()
	b := flat(solveSteady(2, h, j, r))
	for i, a := range flat(solveSteady(2, h32, j32, r32)) {
		require(t, within(math.Abs(float64(a)-b[i]), 4096*eps[float32]()*math.Max(1, math.Abs(b[i]))))
	}
}
