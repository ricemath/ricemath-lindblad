package lindblad

import (
	"math"
	"io/fs"
	"os"
	"regexp"
	"slices"
	"strings"
	"testing"
)

func trajectoryRow[T Float](jump bool, i []int, a []T) ([]T, error) {
	p := parts(i, a)
	m, err := p.model()
	if err != nil {
		return nil, err
	}
	d := i[0]
	ket, tail := splitTail(p.rest, 1)
	if jump {
		ket, tail = split(p.rest, 2*d)
	}
	out := zeros[T](d)
	var v T
	if jump {
		var n int
		n, err = JumpTrajectory(&m, cm(ket), get(tail, 0), get2(p.rest, 2*d+1), out, zeros[T](5*d*d))
		v = T(n)
	} else {
		v, err = NoJumpEvolve(&m, cm(ket), get(tail, 0), out, zeros[T](4*d*d))
	}
	return append([]T{v}, flat(out)...), err
}

func get2[T any](a []T, from int) []T { return a[min(from, len(a)):] }

func trajectoryReplay[T Float](t *testing.T) {
	for _, c := range []struct {
		name          string
		jump          bool
		rows, errs, x int
	}{{"no_jump_evolve", false, 14, 8, 6}, {"jump_trajectory", true, 18, 12, 6}} {
		r := replay[T](t, c.name, func(_ string, i []int, a []T) ([]T, error) { return trajectoryRow(c.jump, i, a) })
		t.Logf("%s: %+v", c.name, r)
		require(t, r.rows == c.rows && r.errorRows == c.errs && r.xRows == c.x)
	}
}

func TestNoJumpEvolveJumpTrajectoryReplay(t *testing.T) {
	t.Run("f64", trajectoryReplay[float64])
	t.Run("f32", trajectoryReplay[float32])
}

func decayModel[T Float](h []Complex[T]) Model[T] {
	z := ComplexZero[T]()
	return must(NewModel(2, h, []Complex[T]{z, ComplexOne[T](), z, z}, []T{1}))
}

func trajectoryProperties[T Float](t *testing.T) {
	z := ComplexZero[T]()
	m := decayModel(zeros[T](4))
	psi := []Complex[T]{z, ComplexOne[T]()}
	out, work := zeros[T](3), zeros[T](21)
	out[2] = ComplexReal(T(7))
	previous := T(1)
	for _, tm := range []T{0, .25, 1, 4} {
		q, err := NoJumpEvolve(&m, psi, tm, out, work)
		require(t, err == nil && q <= previous+epsilon[T]() && near(q, exp(-tm), 64))
		previous = q
	}
	for _, u := range [][]T{{.1, .2, .3}, {.9, .4, .5}} {
		_, err := JumpTrajectory(&m, psi, 1, u, out, work)
		require(t, err == nil && near(out[0].NormSqr()+out[1].NormSqr(), 1, 16) && out[2].Re == 7)
	}
	for _, u := range [][]T{nil, {.9}, {.9, .5}} {
		_, err := JumpTrajectory(&m, psi, 1, u, out, work)
		require(t, replayError("NoValue", err))
	}
	for _, u := range []T{0, 1, T(math.NaN()), T(math.Inf(1))} {
		_, err := JumpTrajectory(&m, psi, 0, []T{.5, u}, out, work)
		checkModelError(t, err, "uniforms")
	}
	h := []Complex[T]{ComplexOne[T](), z, z, ComplexReal(T(-1))}
	closed := must(NewModel(2, h, nil, nil))
	n, err := JumpTrajectory(&closed, []Complex[T]{ComplexReal(T(2)), z}, 1, []T{.5}, out, work)
	require(t, err == nil && n == 0 && near(out[0].Re, cos(T(1)), 16) && near(out[0].Im, -sin(T(1)), 16) && abs(out[1].Re) <= epsilon[T]())
}

func TestJumpTrajectoryDecayNormalizationClosedSystemAndErrors(t *testing.T) {
	trajectoryProperties[float32](t)
	trajectoryProperties[float64](t)
}

func TestJumpTrajectoryEnsembleMatchesDecayDensity(t *testing.T) {
	m := decayModel(zeros[float64](4))
	seed, rho := uint32(12345), zeros[float64](4)
	for range 2000 {
		var u [3]float64
		for k := range u {
			seed = seed*1664525 + 1013904223
			u[k] = (float64(seed) + .5) / 4294967296
		}
		out := zeros[float64](2)
		_, err := JumpTrajectory(&m, []Complex[float64]{{}, ComplexOne[float64]()}, 1, u[:], out, zeros[float64](20))
		require(t, err == nil)
		for i := range 4 {
			rho[i] = rho[i].Add(out[i/2].Mul(out[i%2].Conj()).Scale(1.0 / 2000))
		}
	}
	for i, want := range []float64{1 - math.Exp(-1), 0, 0, math.Exp(-1)} {
		require(t, rho[i].Sub(ComplexReal(want)).Abs() < .05)
	}
}

func TestJumpTrajectoryFixturePrecisionAgrees(t *testing.T) {
	for _, name := range []string{"no_jump_evolve", "jump_trajectory"} {
		jump := name == "jump_trajectory"
		var checked int
		replay[float64](t, name, func(_ string, i []int, a []float64) ([]float64, error) {
			x, err := trajectoryRow(jump, i, a)
			if err != nil {
				return x, err
			}
			y, err32 := trajectoryRow(jump, i, convert[float32](a))
			require(t, err32 == nil)
			checked++
			require(t, !jump || x[0] == float64(y[0]))
			for k, v := range x {
				require(t, within(math.Abs(v-float64(y[k])), 128*float64(epsilon[float32]())*math.Max(1, math.Abs(v))))
			}
			return x, err
		})
		require(t, checked > 0)
	}
}

// publicRustFunctions returns the top-level pub fn names of one source file before #[cfg(test)].
func publicRustFunctions(t *testing.T, file string) []string {
	src, err := fs.ReadFile(os.DirFS("../src"), file+".rs")
	require(t, err == nil)
	text, _, _ := strings.Cut(string(src), "#[cfg(test)]")
	found := regexp.MustCompile(`(?m)^pub fn (\w+)`).FindAllStringSubmatch(text, -1)
	names := make([]string, 0, len(found))
	for _, m := range found {
		names = append(names, m[1])
	}
	return names
}

func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	ports := map[string]any{}
	ports["evolve_adaptive"], ports["complex_expm"] = EvolveAdaptive[float64], ComplexExpm[float64]
	ports["lindblad_rhs"], ports["liouvillian"], ports["effective_hamiltonian"] = RHS[float64], Liouvillian[float64], EffectiveHamiltonian[float64]
	ports["normalize_ket"], ports["jump_probabilities"], ports["apply_jump"] = NormalizeKet[float64], JumpProbabilities[float64], ApplyJump[float64]
	ports["expectation"], ports["trace_of"], ports["hermiticity_defect"] = Expectation[float64], TraceOf[float64], HermiticityDefect[float64]
	ports["purity_of"], ports["hermitian_eigenvalues"], ports["von_neumann_entropy"] = PurityOf[float64], HermitianEigenvalues[float64], VonNeumannEntropy[float64]
	ports["trace_distance"], ports["hermitian_eigensystem"], ports["state_fidelity"] = TraceDistance[float64], HermitianEigensystem[float64], StateFidelity[float64]
	ports["destroy"], ports["create"], ports["number_operator"], ports["thermal_state"] = Destroy[float64], Create[float64], NumberOperator[float64], ThermalState[float64]
	ports["coherent_ket"], ports["spin_z"], ports["spin_raise"], ports["spin_lower"] = CoherentKet[float64], SpinZ[float64], SpinRaise[float64], SpinLower[float64]
	ports["spin_x"], ports["spin_y"] = SpinX[float64], SpinY[float64]
	ports["propagator"], ports["evolve_exact"] = Propagator[float64], EvolveExact[float64]
	ports["two_time_correlation"], ports["correlation_series"] = TwoTimeCorrelation[float64], CorrelationSeries[float64]
	ports["qubit_relaxation"], ports["driven_qubit_steady_state"] = QubitRelaxation[float64], DrivenQubitSteadyState[float64]
	ports["qubit_thermal_relaxation"], ports["bloch_vector"], ports["bloch_state"] = QubitThermalRelaxation[float64], BlochVector[float64], BlochState[float64]
	ports["evolve_rk4"], ports["evolve_rk4_driven"], ports["steady_state"] = EvolveRk4[float64], EvolveRk4Driven[float64], SteadyState[float64]
	ports["no_jump_evolve"], ports["jump_trajectory"] = NoJumpEvolve[float64], JumpTrajectory[float64]
	names := make([]string, 0, 41)
	for _, f := range []string{"adaptive", "expm", "generator", "jumps", "observe", "operators", "propagate", "qubit", "rk4", "steady", "trajectory"} {
		names = append(names, publicRustFunctions(t, f)...)
	}
	keys := make([]string, 0, len(ports))
	for k := range ports {
		keys = append(keys, k)
	}
	slices.Sort(names)
	slices.Sort(keys)
	require(t, len(names) == 41 && slices.Equal(names, keys))
}
