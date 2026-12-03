package lindblad

import "testing"

// Rust coverage map: lindblad_rhs -> LindbladRHS; liouvillian -> Liouvillian;
// effective_hamiltonian -> EffectiveHamiltonian. Replay covers routes O and X.
func generatorRow[T Float](name string, i []int, a []T) ([]T, error) {
	p := parts(i, a)
	m, err := p.model()
	if err != nil {
		return nil, err
	}
	dd := i[0] * i[0]
	out, work := zeros[T](dd), zeros[T](2*dd)
	switch name {
	case "lindblad_rhs":
		err = LindbladRHS(&m, cm(p.rest), out, work)
	case "liouvillian":
		out = zeros[T](dd * dd)
		err = Liouvillian(&m, out, work)
	default:
		err = EffectiveHamiltonian(&m, out)
	}
	return flat(out), err
}

func generatorReplay[T Float](t *testing.T) {
	t.Helper()
	for j, name := range []string{"lindblad_rhs", "liouvillian", "effective_hamiltonian"} {
		r := replay[T](t, name, func(_ string, i []int, a []T) ([]T, error) { return generatorRow(name, i, a) })
		t.Logf("%s: %+v", name, r)
		want := [][3]int{{23, 8, 15}, {16, 6, 10}, {18, 6, 12}}[j]
		require(t, r.rows == want[0] && r.errorRows == want[1] && r.xRows == want[2])
	}
}

func TestLindbladRHSLiouvillianEffectiveHamiltonianReplayF64(t *testing.T) {
	generatorReplay[float64](t)
}

func TestLindbladRHSLiouvillianEffectiveHamiltonianReplayF32(t *testing.T) {
	generatorReplay[float32](t)
}

func threeLevel[T Float]() Model[T] {
	h := cm(convert[T]([]float64{.5, 0, .25, -.125, 0, 0, .25, .125, -.25, 0, 0, .5, 0, 0, 0, -.5, 1, 0}))
	j := zeros[T](27)
	j[1] = ComplexOne[T]()
	j[14] = NewComplex(T(.5), T(.25))
	j[22] = ComplexOne[T]()
	j[26] = ComplexReal(T(2))
	return must(NewModel(3, h, j, []T{.75, .5, .125}))
}

func stateThree() []Complex[float64] {
	return cm([]float64{.5, 0, .125, .0625, 0, -.125, .125, -.0625, .25, 0, .0625, 0, 0, .125, .0625, 0, .25, 0})
}

// Given a driven three-level model, when RHS acts, then trace and Hermiticity are kept.
func TestLindbladRHSRightSideKeepsTraceAndHermiticity(t *testing.T) {
	m := threeLevel[float64]()
	out, work := zeros[float64](9), zeros[float64](18)
	require(t, LindbladRHS(&m, stateThree(), out, work) == nil)
	require(t, out[0].Add(out[4]).Add(out[8]).Abs() < 8*epsilon[float64]())
	for i := range 3 {
		for j := range 3 {
			require(t, out[i*3+j].Sub(out[j*3+i].Conj()).Abs() < 8*epsilon[float64]())
		}
	}
}

// Given basis matrices and a state, when Liouvillian acts, then it equals RHS.
func TestLiouvillianColumnsAndRightSide(t *testing.T) {
	m := threeLevel[float64]()
	s, out, w := zeros[float64](81), zeros[float64](9), zeros[float64](18)
	require(t, Liouvillian(&m, s, w) == nil)
	for col := range 9 {
		e := zeros[float64](9)
		e[col] = ComplexOne[float64]()
		require(t, LindbladRHS(&m, e, out, w) == nil)
		for r := range 9 {
			require(t, s[r*9+col].Sub(out[r]).Abs() < 8*epsilon[float64]())
		}
	}
	rho := stateThree()
	require(t, LindbladRHS(&m, rho, out, w) == nil)
	for r := range 9 {
		v := ComplexZero[float64]()
		for k := range 9 {
			v = v.Add(s[r*9+k].Mul(rho[k]))
		}
		require(t, v.Sub(out[r]).Abs() < 16*epsilon[float64]())
	}
}

// Given an open or closed model, when H_eff is built, then its two parts match H and decay.
func TestEffectiveHamiltonianPartsAndClosedSystem(t *testing.T) {
	m := threeLevel[float64]()
	out := zeros[float64](10)
	out[9] = ComplexReal(17.0)
	require(t, EffectiveHamiltonian(&m, out) == nil)
	small := threeLevel[float32]()
	narrow := zeros[float32](9)
	require(t, EffectiveHamiltonian(&small, narrow) == nil)
	for i := range 3 {
		for j := range 3 {
			n := ComplexZero[float64]()
			for k, g := range m.rates {
				for q := range 3 {
					n = n.Add(m.Jump(k)[q*3+i].Conj().Mul(m.Jump(k)[q*3+j]).Scale(g))
				}
			}
			anti := out[i*3+j].Sub(out[j*3+i].Conj())
			herm := out[i*3+j].Add(out[j*3+i].Conj()).Scale(.5)
			require(t, anti.Sub(n.MulNegI()).Abs() < 8*epsilon[float64]() && herm.Sub(m.h[i*3+j]).Abs() < 8*epsilon[float64]())
			require(t, near(narrow[i*3+j].Re, float32(out[i*3+j].Re), 16) && near(narrow[i*3+j].Im, float32(out[i*3+j].Im), 16))
		}
	}
	sameComplex(t, out[9], ComplexReal(17.0))
	closed := must(NewModel(3, m.h, nil, []float64{}))
	require(t, EffectiveHamiltonian(&closed, out) == nil)
	for i, z := range m.h {
		require(t, out[i].Sub(z).Abs() <= 0)
	}
}

func TestLindbladRHSLiouvillianEffectiveHamiltonianInputChecks(t *testing.T) {
	m := threeLevel[float64]()
	rho := stateThree()
	out, w := zeros[float64](9), zeros[float64](18)
	checkModelError(t, LindbladRHS(&m, rho[:8], nil, nil), "rho")
	rho[0].Re = num("nan")
	checkModelError(t, LindbladRHS(&m, rho, nil, nil), "rho")
	rho = stateThree()
	checkModelError(t, LindbladRHS(&m, rho, out[:8], nil), "out")
	checkModelError(t, LindbladRHS(&m, rho, out, w[:17]), "work")
	checkModelError(t, Liouvillian(&m, nil, nil), "out")
	checkModelError(t, Liouvillian(&m, zeros[float64](81), w[:8]), "work")
	checkModelError(t, EffectiveHamiltonian(&m, out[:8]), "out")
}
