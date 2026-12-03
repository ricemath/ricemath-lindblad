package lindblad

import (
	"errors"
	"testing"
)

// Rust coverage map: normalize_ket -> NormalizeKet; jump_probabilities ->
// JumpProbabilities; apply_jump -> ApplyJump.
func jumpsRow[T Float](name string, i []int, a []T) ([]T, error) {
	if name == "normalize_ket" {
		out := zeros[T](i[0])
		norm, err := NormalizeKet(i[0], cm(a), out)
		return append([]T{norm}, flat(out)...), err
	}
	p := parts(i, a)
	m, err := p.model()
	if err != nil {
		return nil, err
	}
	if name == "jump_probabilities" {
		out := make([]T, m.JumpCount())
		total, err := JumpProbabilities(&m, cm(p.rest), out)
		return append([]T{total}, out...), err
	}
	out := zeros[T](i[0])
	err = ApplyJump(&m, i[4], cm(p.rest), out)
	return flat(out), err
}

func jumpsReplay[T Float](t *testing.T) {
	t.Helper()
	for j, name := range []string{"normalize_ket", "jump_probabilities", "apply_jump"} {
		r := replay[T](t, name, func(_ string, i []int, a []T) ([]T, error) { return jumpsRow(name, i, a) })
		t.Logf("%s: %+v", name, r)
		want := [][3]int{{11, 4, 7}, {11, 7, 4}, {18, 9, 9}}[j]
		require(t, r.rows == want[0] && r.errorRows == want[1] && r.xRows == want[2])
	}
}
func TestNormalizeKetJumpProbabilitiesApplyJumpReplayF64(t *testing.T) { jumpsReplay[float64](t) }
func TestNormalizeKetJumpProbabilitiesApplyJumpReplayF32(t *testing.T) { jumpsReplay[float32](t) }
func normalizationGo[T Float](t *testing.T) {
	t.Helper()
	for _, d := range []int{1, 2, 7, 16} {
		psi, out := zeros[T](d), zeros[T](d+1)
		for i := range psi {
			psi[i] = NewComplex(T(i+1), T(.5))
		}
		out[d] = ComplexReal(T(7))
		norm, err := NormalizeKet(d, psi, out)
		require(t, err == nil && norm > 0)
		var sq T
		for i, z := range out[:d] {
			sq += z.NormSqr()
			require(t, near(T(z.Re*norm), psi[i].Re, 4) && near(T(z.Im*norm), psi[i].Im, 4))
		}
		require(t, near(sq, T(1), float64(4*d)))
		sameComplex(t, out[d], ComplexReal(T(7)))
	}
}

func TestNormalizeKetPositiveUnitMultiples(t *testing.T) {
	normalizationGo[float32](t)
	normalizationGo[float64](t)
}

func TestNormalizeKetTinyAndHugeF32(t *testing.T) {
	for _, e := range []int{-100, 100} {
		scale := scalePow2(float32(1), e)
		psi := []Complex[float32]{{scale, -scale}, {scale, 0}}
		out := zeros[float32](2)
		norm, err := NormalizeKet(2, psi, out)
		require(t, err == nil && isFinite(norm) && norm > 0)
		require(t, near(out[0].NormSqr()+out[1].NormSqr(), float32(1), 8))
		for i, z := range out {
			require(t, z.IsFinite() && near(Times(z.Re, norm/scale), psi[i].Re/scale, 8))
		}
	}
}
func Times[T Float](a, b T) T { return a * b }
func jumpProperties[T Float](t *testing.T) []T {
	t.Helper()
	j := cm(convert[T]([]float64{.25, .5, 1, -.25, -.5, .25, .75, 0, 0, 1, 0, 0, 0, 0, 0, -1}))
	rates := []T{.75, .5}
	m := must(NewModel(2, zeros[T](4), j, rates))
	psi := cm(convert[T]([]float64{.75, -.5, -.25, .125}))
	out := []T{0, 0, 9}
	total, err := JumpProbabilities(&m, psi, out)
	require(t, err == nil)
	expected := ComplexZero[T]()
	for i := range 2 {
		for q := range 2 {
			entry := ComplexZero[T]()
			for k := range 2 {
				for r := range 2 {
					entry = entry.Add(j[k*4+r*2+i].Conj().Mul(j[k*4+r*2+q]).Scale(rates[k]))
				}
			}
			expected = expected.Add(psi[i].Conj().Mul(entry).Mul(psi[q]))
		}
	}
	require(t, near(total, expected.Re, 16) && near(expected.Im, T(0), 16) && near(total, out[0]+out[1], 16) && near(out[2], T(9), 0))
	ket := zeros[T](3)
	ket[2] = ComplexReal(T(7))
	require(t, ApplyJump(&m, 0, psi, ket) == nil)
	result := append([]T{total, out[0], out[1]}, flat(ket[:2])...)
	norm, err := NormalizeKet(2, psi, ket)
	require(t, err == nil)
	result = append(result, norm)
	result = append(result, flat(ket[:2])...)
	require(t, ApplyJump(&m, 1, []Complex[T]{{1, 0}, {}}, ket) == nil)
	require(t, near(ket[0].Re, T(0), 8) && near(ket[0].Im, T(1), 8) && near(ket[1].Abs(), T(0), 8))
	sameComplex(t, ket[2], ComplexReal(T(7)))
	return result
}

func TestJumpProbabilitiesApplyJumpQuadraticFormEigenvectorPrecision(t *testing.T) {
	a, b := jumpProperties[float32](t), jumpProperties[float64](t)
	for i, v := range a {
		require(t, near(v, float32(b[i]), 64))
	}
}

func TestNormalizeKetJumpProbabilitiesApplyJumpErrorsAndArgumentOrder(t *testing.T) {
	m := must(NewModel(2, zeros[float64](4), []Complex[float64]{{}, {1, 0}, {}, {}}, []float64{0}))
	psi, out := zeros[float64](2), zeros[float64](2)
	_, err := NormalizeKet(2, psi, out)
	require(t, errors.Is(err, ErrNoValue))
	require(t, errors.Is(ApplyJump(&m, 0, []Complex[float64]{{1, 0}, {}}, out), ErrNoValue))
	checkModelError(t, ApplyJump(&m, 1, nil, nil), "which")
	checkModelError(t, ApplyJump(&m, -1, nil, nil), "which")
	_, err = NormalizeKet[float64](0, nil, nil)
	checkModelError(t, err, "d")
	_, err = NormalizeKet[float64](2, nil, nil)
	checkModelError(t, err, "psi")
	_, err = NormalizeKet(2, psi, nil)
	checkModelError(t, err, "out")
	_, err = JumpProbabilities[float64](&m, nil, nil)
	checkModelError(t, err, "psi")
	_, err = JumpProbabilities(&m, psi, nil)
	checkModelError(t, err, "out")
	checkModelError(t, ApplyJump(&m, 0, nil, nil), "psi")
	checkModelError(t, ApplyJump(&m, 0, psi, nil), "out")
	require(t, ApplyJump(&m, 0, []Complex[float64]{{}, {1, 0}}, out) == nil)
	require(t, near(out[0].Re, 1.0, 0))
	empty := must(NewModel(2, zeros[float64](4), nil, []float64{}))
	total, err := JumpProbabilities(&empty, psi, nil)
	require(t, err == nil && near(total, 0.0, 0))
}
