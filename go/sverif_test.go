package lindblad

import (
	"errors"
	"math"
	"os"
	"strconv"
	"strings"
	"testing"
)

// SVERIF D5.7, D5.8 and D5.12: Go contract checks on fresh inputs in both precisions.
func sverifState[T Float](t *testing.T, tol float64) {
	rho := zeros[T](9)
	if err := ThermalState(3, T(0.7), rho); err != nil {
		t.Fatal(err)
	}
	tr, err := TraceOf(3, rho)
	if err != nil {
		t.Fatal(err)
	}
	if math.Abs(float64(tr.Re)-1) > tol || math.Abs(float64(tr.Im)) > tol {
		t.Fatalf("trace %v", tr)
	}
	p, err := PurityOf(3, rho)
	if err != nil {
		t.Fatal(err)
	}
	if !(float64(p) > 1.0/3 && float64(p) < 1) {
		t.Fatalf("purity %v", p)
	}
	for i := 0; i < 3; i++ {
		if !(float64(rho[i*4].Re) > 0) || rho[i*4].Im != 0 {
			t.Fatalf("diagonal %d: %v", i, rho[i*4])
		}
	}
	// Invalid input: sentinel through errors.Is, concrete type through errors.As.
	err = ThermalState(0, T(0.7), rho)
	var bad *InvalidInputError
	if !errors.Is(err, ErrInvalidInput) || errors.Is(err, ErrNoValue) || !errors.As(err, &bad) {
		t.Fatalf("error %v", err)
	}
	if bad.Name == "" || bad.Reason == "" {
		t.Fatalf("empty detail %+v", bad)
	}
	// A wrong length is invalid input too.
	if _, err = TraceOf(3, rho[:8]); !errors.Is(err, ErrInvalidInput) {
		t.Fatalf("length error %v", err)
	}
}

func TestSverifFreshContract(t *testing.T) {
	t.Run("f64", func(t *testing.T) { sverifState[float64](t, 1e-14) })
	t.Run("f32", func(t *testing.T) { sverifState[float32](t, 1e-6) })
}

func TestSverifErrorTypesKeepKinds(t *testing.T) {
	nv := &NoValueError{Reason: "r"}
	if !errors.Is(nv, ErrNoValue) || errors.Is(nv, ErrInvalidInput) || nv.Error() == "" {
		t.Fatal("NoValueError mapping")
	}
	iv := &InvalidInputError{Name: "d", Reason: "r"}
	if !errors.Is(iv, ErrInvalidInput) || errors.Is(iv, ErrNoValue) || iv.Error() == "" {
		t.Fatal("InvalidInputError mapping")
	}
}

// replayIn reads one argument list in the binding transport layout of tests/sverif.rs.
type replayIn[T Float] struct {
	data []float64
	at   int
}

func (in *replayIn[T]) real() T  { in.at++; return T(in.data[in.at-1]) }
func (in *replayIn[T]) int() int { in.at++; return int(in.data[in.at-1]) }
func (in *replayIn[T]) reals(n int) []T {
	out := make([]T, n)
	for i := range out {
		out[i] = in.real()
	}
	return out
}

func (in *replayIn[T]) complexes(n int) []Complex[T] { return cm(in.reals(2 * n)) }
func (in *replayIn[T]) block() []Complex[T]          { return in.complexes(in.int()) }
func (in *replayIn[T]) rest() []Complex[T]           { return in.complexes((len(in.data) - in.at) / 2) }

func (in *replayIn[T]) model() (Model[T], error) {
	d := in.int()
	h := in.block()
	jumps := in.block()
	return NewModel(d, h, jumps, in.reals(in.int()))
}

func work[T Float](d int) []Complex[T] { return zeros[T](4*d*d*d*d + 12*d*d + 4*d) }

func buffer[T Float](n int, f func([]Complex[T]) error) ([]T, error) {
	out := zeros[T](n)
	err := f(out)
	return flat(out), err
}

func headed[T Float](head T, out []Complex[T], err error) ([]T, error) {
	return append([]T{head}, flat(out)...), err
}

func scalar[T Float](v T, err error) ([]T, error) { return []T{v}, err }

func pair[T Float](v Complex[T], err error) ([]T, error) { return []T{v.Re, v.Im}, err }

type goOp[T Float] func(*replayIn[T]) ([]T, error)

func operatorOps[T Float](ops map[string]goOp[T]) {
	for name, f := range map[string]func(int, []Complex[T]) error{
		"destroy": Destroy[T], "create": Create[T], "number_operator": NumberOperator[T], "spin_z": SpinZ[T],
		"spin_raise": SpinRaise[T], "spin_lower": SpinLower[T], "spin_x": SpinX[T], "spin_y": SpinY[T],
	} {
		ops[name] = func(in *replayIn[T]) ([]T, error) {
			d := in.int()
			return buffer(d*d, func(out []Complex[T]) error { return f(d, out) })
		}
	}
	ops["thermal_state"] = func(in *replayIn[T]) ([]T, error) {
		d, nbar := in.int(), in.real()
		return buffer(d*d, func(out []Complex[T]) error { return ThermalState(d, nbar, out) })
	}
	ops["coherent_ket"] = func(in *replayIn[T]) ([]T, error) {
		d, alpha := in.int(), in.complexes(1)[0]
		return buffer(d, func(out []Complex[T]) error { return CoherentKet(d, alpha, out) })
	}
}

func observeOps[T Float](ops map[string]goOp[T]) {
	ops["complex_expm"] = func(in *replayIn[T]) ([]T, error) {
		n, a, t := in.int(), in.block(), in.real()
		return buffer(n*n, func(out []Complex[T]) error { return ComplexExpm(n, a, t, out, zeros[T](4*n*n)) })
	}
	ops["expectation"] = func(in *replayIn[T]) ([]T, error) {
		d, a := in.int(), in.block()
		return pair(Expectation(d, a, in.rest()))
	}
	ops["trace_distance"] = func(in *replayIn[T]) ([]T, error) {
		d, a := in.int(), in.block()
		return scalar(TraceDistance(d, a, in.rest(), work[T](d)))
	}
	ops["state_fidelity"] = func(in *replayIn[T]) ([]T, error) {
		d, a := in.int(), in.block()
		return scalar(StateFidelity(d, a, in.rest(), work[T](d)))
	}
	ops["trace_of"] = func(in *replayIn[T]) ([]T, error) { d := in.int(); return pair(TraceOf(d, in.rest())) }
	ops["hermiticity_defect"] = func(in *replayIn[T]) ([]T, error) { d := in.int(); return scalar(HermiticityDefect(d, in.rest())) }
	ops["purity_of"] = func(in *replayIn[T]) ([]T, error) { d := in.int(); return scalar(PurityOf(d, in.rest())) }
	ops["von_neumann_entropy"] = func(in *replayIn[T]) ([]T, error) {
		d := in.int()
		return scalar(VonNeumannEntropy(d, in.rest(), work[T](d)))
	}
	ops["hermitian_eigenvalues"] = func(in *replayIn[T]) ([]T, error) {
		d := in.int()
		values := make([]T, d)
		err := HermitianEigenvalues(d, in.rest(), values, work[T](d))
		return values, err
	}
	ops["hermitian_eigensystem"] = func(in *replayIn[T]) ([]T, error) {
		d := in.int()
		values, vectors := make([]T, d, d+2*d*d), zeros[T](d*d)
		err := HermitianEigensystem(d, in.rest(), values, vectors, work[T](d))
		return append(values, flat(vectors)...), err
	}
	ops["normalize_ket"] = func(in *replayIn[T]) ([]T, error) {
		d := in.int()
		out := zeros[T](d)
		norm, err := NormalizeKet(d, in.rest(), out)
		return headed(norm, out, err)
	}
}

func qubitOps[T Float](ops map[string]goOp[T]) {
	ops["bloch_vector"] = func(in *replayIn[T]) ([]T, error) {
		out := make([]T, 3)
		err := BlochVector(in.rest(), out)
		return out, err
	}
	ops["bloch_state"] = func(in *replayIn[T]) ([]T, error) {
		g := in.reals(3)
		return buffer(4, func(out []Complex[T]) error { return BlochState(g[0], g[1], g[2], out) })
	}
	ops["driven_qubit_steady_state"] = func(in *replayIn[T]) ([]T, error) {
		g := in.reals(4)
		return buffer(4, func(out []Complex[T]) error { return DrivenQubitSteadyState(g[0], g[1], g[2], g[3], out) })
	}
	ops["qubit_relaxation"] = func(in *replayIn[T]) ([]T, error) {
		g, rho, t := in.reals(3), in.block(), in.real()
		return buffer(4, func(out []Complex[T]) error { return QubitRelaxation(g[0], g[1], g[2], rho, t, out) })
	}
	ops["qubit_thermal_relaxation"] = func(in *replayIn[T]) ([]T, error) {
		g, rho, t := in.reals(4), in.block(), in.real()
		return buffer(4, func(out []Complex[T]) error { return QubitThermalRelaxation(g[0], g[1], g[2], g[3], rho, t, out) })
	}
}

// withModel builds the model first, so a model error is the result of the operation.
func withModel[T Float](f func(*replayIn[T], *Model[T], int) ([]T, error)) goOp[T] {
	return func(in *replayIn[T]) ([]T, error) {
		m, err := in.model()
		if err != nil {
			return nil, err
		}
		return f(in, &m, m.Dim())
	}
}

func generatorOps[T Float](ops map[string]goOp[T]) {
	ops["lindblad_rhs"] = withModel(func(in *replayIn[T], m *Model[T], d int) ([]T, error) {
		return buffer(d*d, func(out []Complex[T]) error { return RHS(m, in.rest(), out, work[T](d)) })
	})
	ops["liouvillian"] = withModel(func(_ *replayIn[T], m *Model[T], d int) ([]T, error) {
		return buffer(d*d*d*d, func(out []Complex[T]) error { return Liouvillian(m, out, work[T](d)) })
	})
	ops["propagator"] = withModel(func(in *replayIn[T], m *Model[T], d int) ([]T, error) {
		return buffer(d*d*d*d, func(out []Complex[T]) error { return Propagator(m, in.real(), out, work[T](d)) })
	})
	ops["effective_hamiltonian"] = withModel(func(_ *replayIn[T], m *Model[T], d int) ([]T, error) {
		return buffer(d*d, func(out []Complex[T]) error { return EffectiveHamiltonian(m, out) })
	})
	ops["steady_state"] = withModel(func(_ *replayIn[T], m *Model[T], d int) ([]T, error) {
		return buffer(d*d, func(out []Complex[T]) error { return SteadyState(m, out, work[T](d)) })
	})
	ops["apply_jump"] = withModel(func(in *replayIn[T], m *Model[T], d int) ([]T, error) {
		which := in.int()
		return buffer(d, func(out []Complex[T]) error { return ApplyJump(m, which, in.rest(), out) })
	})
	ops["jump_probabilities"] = withModel(func(in *replayIn[T], m *Model[T], _ int) ([]T, error) {
		out := make([]T, m.JumpCount())
		total, err := JumpProbabilities(m, in.rest(), out)
		return append([]T{total}, out...), err
	})
	ops["two_time_correlation"] = withModel(func(in *replayIn[T], m *Model[T], d int) ([]T, error) {
		a, b, rho := in.block(), in.block(), in.block()
		return pair(TwoTimeCorrelation(m, a, b, rho, in.real(), work[T](d)))
	})
	ops["correlation_series"] = withModel(func(in *replayIn[T], m *Model[T], d int) ([]T, error) {
		a, b, rho, dtau := in.block(), in.block(), in.block(), in.real()
		return buffer(in.int(), func(out []Complex[T]) error { return CorrelationSeries(m, a, b, rho, dtau, out, work[T](d)) })
	})
}

func evolutionOps[T Float](ops map[string]goOp[T]) {
	ops["evolve_exact"] = withModel(func(in *replayIn[T], m *Model[T], d int) ([]T, error) {
		rho, t := in.block(), in.real()
		return buffer(d*d, func(out []Complex[T]) error { return EvolveExact(m, rho, t, out, work[T](d)) })
	})
	ops["evolve_rk4"] = withModel(func(in *replayIn[T], m *Model[T], d int) ([]T, error) {
		rho, t, steps := in.block(), in.real(), in.int()
		return buffer(d*d, func(out []Complex[T]) error { return EvolveRk4(m, rho, t, steps, out, work[T](d)) })
	})
	ops["evolve_rk4_driven"] = withModel(func(in *replayIn[T], m *Model[T], d int) ([]T, error) {
		h1, omega, rho, t, steps := in.block(), in.real(), in.block(), in.real(), in.int()
		return buffer(d*d, func(out []Complex[T]) error {
			return EvolveRk4Driven(m, h1, omega, rho, t, steps, out, work[T](d))
		})
	})
	ops["evolve_adaptive"] = withModel(func(in *replayIn[T], m *Model[T], d int) ([]T, error) {
		rho, t, tol := in.block(), in.real(), in.real()
		out := zeros[T](d * d)
		steps, err := EvolveAdaptive(m, rho, t, tol, out, work[T](d))
		return headed(T(steps), out, err)
	})
	ops["no_jump_evolve"] = withModel(func(in *replayIn[T], m *Model[T], d int) ([]T, error) {
		psi, t := in.block(), in.real()
		out := zeros[T](d)
		survival, err := NoJumpEvolve(m, psi, t, out, work[T](d))
		return headed(survival, out, err)
	})
	ops["jump_trajectory"] = withModel(func(in *replayIn[T], m *Model[T], d int) ([]T, error) {
		psi, t := in.block(), in.real()
		out := zeros[T](d)
		count, err := JumpTrajectory(m, psi, t, in.reals(len(in.data)-in.at), out, work[T](d))
		return headed(T(count), out, err)
	})
}

func hexReals(t *testing.T, text string) []float64 {
	if text == "-" {
		return nil
	}
	words := strings.Split(text, ";")
	out := make([]float64, len(words))
	for i, word := range words {
		bits, err := strconv.ParseUint(word, 16, 64)
		if err != nil {
			t.Fatal(err)
		}
		out[i] = math.Float64frombits(bits)
	}
	return out
}

func sameError(err error, kind, field, reason string) bool {
	var bad *InvalidInputError
	var none *NoValueError
	if kind == "1" {
		return errors.As(err, &bad) && bad.Name == field && bad.Reason == reason
	}
	return errors.As(err, &none) && none.Reason == reason
}

// coreParity replays the rows of one precision; Go is a separate implementation, so the bound is
// twice the fresh-row bound (each side may differ from the oracle by one bound).
func coreParity[T Float](t *testing.T, precision string, lines []string) {
	ops := map[string]goOp[T]{}
	operatorOps(ops)
	observeOps(ops)
	qubitOps(ops)
	generatorOps(ops)
	evolutionOps(ops)
	if len(ops) != 41 {
		t.Fatalf("%d operations", len(ops))
	}
	witnessed := map[string]bool{}
	for _, line := range lines {
		c := strings.Split(line, "\t")
		if c[0] != precision {
			continue
		}
		got, err := ops[c[1]](&replayIn[T]{data: hexReals(t, c[2])})
		witnessed[c[1]+" "+c[3]] = true
		if c[3] != "0" {
			if !sameError(err, c[3], c[4], c[5]) {
				t.Errorf("%s: error %v, core %s %s %s", c[1], err, c[3], c[4], c[5])
			}
			continue
		}
		want, bound := hexReals(t, c[6]), 2*hexReals(t, c[7])[0]
		if diff := maxDiff(convert[float64](got), want); err != nil || !within(diff, bound) {
			t.Errorf("%s: error %v, difference %e, bound %e", c[1], err, diff, bound)
		}
	}
	if len(witnessed) != 83 {
		t.Fatalf("%d witnesses", len(witnessed))
	}
}

func TestSverifCoreParity(t *testing.T) {
	text, err := repoFile(t, "target/sverif/core.tsv"), error(nil)
	if err != nil {
		t.Fatal("run cargo test --test sverif first: ", err)
	}
	lines := strings.Split(strings.TrimSpace(string(text)), "\n")
	t.Run("f64", func(t *testing.T) { coreParity[float64](t, "f64", lines) })
	t.Run("f32", func(t *testing.T) { coreParity[float32](t, "f32", lines) })
}

func TestSverifPublicSurface(t *testing.T) {
	z := NewComplex(2.0, 3.0)
	m, err := NewModel(1, []Complex[float64]{ComplexOne[float64]()}, []Complex[float64]{z}, []float64{0.5})
	if err != nil || Version == "" || ComplexReal(2.0).Im != 0 || ComplexZero[float64]() != ComplexReal(0.0) {
		t.Fatal(err)
	}
	if m.Dim() != 1 || m.JumpCount() != 1 || m.Rate(0) != 0.5 || m.Jump(0)[0] != z || len(m.Hamiltonian()) != 1 {
		t.Fatalf("accessors %+v", m)
	}
}
