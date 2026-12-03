package lindblad

import "testing"

// Rust-to-Go coverage: lindblad_rhs -> LindbladRHS; liouvillian -> Liouvillian;
// effective_hamiltonian -> EffectiveHamiltonian; evolve_adaptive -> EvolveAdaptive;
// normalize_ket -> NormalizeKet; jump_probabilities -> JumpProbabilities; apply_jump -> ApplyJump.
func dynamicsRow[T Float](name string, i []int, a []T) ([]T, error) {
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
	dd := i[0] * i[0]
	out, work := zeros[T](dd), zeros[T](12*dd)
	switch name {
	case "lindblad_rhs":
		err = LindbladRHS(&m, cm(p.rest), out, work)
	case "liouvillian":
		out = zeros[T](dd * dd)
		err = Liouvillian(&m, out, work)
	case "effective_hamiltonian":
		err = EffectiveHamiltonian(&m, out)
	case "evolve_adaptive":
		rho, tail := splitTail(p.rest, 2)
		_, err = EvolveAdaptive(&m, cm(rho), tail[0], tail[1], out, work)
	case "jump_probabilities":
		rates := make([]T, m.JumpCount())
		total, e := JumpProbabilities(&m, cm(p.rest), rates)
		return append([]T{total}, rates...), e
	case "apply_jump":
		out = out[:i[0]]
		err = ApplyJump(&m, i[4], cm(p.rest), out)
	}
	return flat(out), err
}

func dynamicsReplay[T Float](t *testing.T) {
	t.Helper()
	names := []string{"lindblad_rhs", "liouvillian", "effective_hamiltonian", "evolve_adaptive", "normalize_ket", "jump_probabilities", "apply_jump"}
	counts := [][3]int{{23, 8, 15}, {16, 6, 10}, {18, 6, 12}, {19, 10, 9}, {11, 4, 7}, {11, 7, 4}, {18, 9, 9}}
	for j, name := range names {
		r := replay[T](t, name, func(_ string, i []int, a []T) ([]T, error) { return dynamicsRow(name, i, a) })
		t.Logf("%s: %+v", name, r)
		want := counts[j]
		require(t, r.rows == want[0] && r.errorRows == want[1] && r.xRows == want[2])
	}
}

func TestLindbladRHSLiouvillianEffectiveHamiltonianInputChecks(t *testing.T) {
	m := must(NewModel(2, zeros[float64](4), nil, []float64{}))
	rho := zeros[float64](4)
	out, w := zeros[float64](4), zeros[float64](8)
	checkModelError(t, LindbladRHS(&m, rho[:3], nil, nil), "rho")
	rho[0].Re = num("nan")
	checkModelError(t, LindbladRHS(&m, rho, nil, nil), "rho")
	rho = zeros[float64](4)
	checkModelError(t, LindbladRHS(&m, rho, out[:3], nil), "out")
	checkModelError(t, LindbladRHS(&m, rho, out, w[:7]), "work")
	checkModelError(t, Liouvillian(&m, nil, nil), "out")
	checkModelError(t, Liouvillian(&m, zeros[float64](16), w[:3]), "work")
	checkModelError(t, EffectiveHamiltonian(&m, out[:3]), "out")
}
