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
	for _, row := range []struct {
		name            string
		rows, errors, x int
	}{
		{"lindblad_rhs", 23, 8, 15}, {"liouvillian", 16, 6, 10}, {"effective_hamiltonian", 18, 6, 12},
		{"evolve_adaptive", 19, 10, 9}, {"normalize_ket", 11, 4, 7}, {"jump_probabilities", 11, 7, 4}, {"apply_jump", 18, 9, 9},
	} {
		r := replay[T](t, row.name, dynamicsRow[T])
		t.Logf("%s: %+v", row.name, r)
		require(t, r.rows == row.rows && r.errorRows == row.errors && r.xRows == row.x)
	}
}
func TestLindbladRHSLiouvillianEffectiveHamiltonianEvolveAdaptiveNormalizeKetJumpProbabilitiesApplyJumpReplayF64(t *testing.T) {
	dynamicsReplay[float64](t)
}
func TestLindbladRHSLiouvillianEffectiveHamiltonianEvolveAdaptiveNormalizeKetJumpProbabilitiesApplyJumpReplayF32(t *testing.T) {
	dynamicsReplay[float32](t)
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
