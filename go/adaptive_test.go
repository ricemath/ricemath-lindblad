package lindblad

import (
	"math"
	"testing"
)

// Rust coverage map: evolve_adaptive -> EvolveAdaptive.
func adaptiveRow[T Float](_ string, i []int, a []T) ([]T, error) {
	p := parts(i, a)
	m, err := p.model()
	if err != nil {
		return nil, err
	}
	rho, tail := splitTail(p.rest, 2)
	dd := i[0] * i[0]
	out := zeros[T](dd)
	steps, err := EvolveAdaptive(&m, cm(rho), tail[0], tail[1], out, zeros[T](12*dd))
	if steps >= 100000 {
		panic("step count")
	}
	return flat(out), err
}

func adaptiveReplay[T Float](t *testing.T) {
	t.Helper()
	r := replay[T](t, "evolve_adaptive", adaptiveRow[T])
	t.Logf("evolve_adaptive: %+v", r)
	require(t, r.rows == 19 && r.errorRows == 10 && r.xRows == 9)
}
func TestEvolveAdaptiveReplayF64(t *testing.T) { adaptiveReplay[float64](t) }
func TestEvolveAdaptiveReplayF32(t *testing.T) { adaptiveReplay[float32](t) }
func decayGo[T Float](t *testing.T, rate, time, tol T) (int, []Complex[T]) {
	t.Helper()
	m := must(NewModel(2, zeros[T](4), []Complex[T]{{}, {1, 0}, {}, {}}, []T{rate}))
	out := zeros[T](4)
	n, err := EvolveAdaptive(&m, []Complex[T]{{}, {}, {}, {1, 0}}, time, tol, out, zeros[T](48))
	require(t, err == nil)
	return n, out
}

// Given a decaying qubit, when tolerance shrinks, then accuracy and step count improve.
func TestEvolveAdaptiveDecayAccuracyTraceAndStepControl(t *testing.T) {
	previous := 0
	for _, tol := range []float64{1e-6, 1e-10} {
		n, out := decayGo(t, 1.0, 2.0, tol)
		require(t, math.Abs(out[3].Re-math.Exp(-2)) <= 100*tol)
		require(t, out[0].Add(out[3]).Sub(ComplexOne[float64]()).Abs() <= 1e3*tol && n > previous)
		previous = n
	}
}

// Given zero time, when evolved, then state bits and unused tails survive.
func TestEvolveAdaptiveZeroTimeCopiesBitsAndPreservesTails(t *testing.T) {
	m := must(NewModel(2, zeros[float64](4), nil, []float64{}))
	rho := []Complex[float64]{{.75, math.Copysign(0, -1)}, {.125, -.25}, {.125, .25}, {.25, 0}}
	sentinel := NewComplex(17.0, -3.0)
	out, w := zeros[float64](5), zeros[float64](49)
	out[4], w[48] = sentinel, sentinel
	n, err := EvolveAdaptive(&m, rho, 0.0, 1e-6, out, w)
	require(t, err == nil && n == 0)
	for i, z := range rho {
		sameComplex(t, out[i], z)
	}
	_, err = EvolveAdaptive(&m, rho, 1.0, 1e-6, out, w)
	require(t, err == nil)
	sameComplex(t, out[4], sentinel)
	sameComplex(t, w[48], sentinel)
}

func TestEvolveAdaptiveStiffDecayAndFloatAgreement(t *testing.T) {
	n, stiff := decayGo(t, 1024.0, 2.0, 1e-6)
	require(t, n > 100 && n < 100000 && stiff[3].Abs() <= 1e-4)
	_, single := decayGo(t, float32(1), float32(2), float32(1e-4))
	_, double := decayGo(t, 1.0, 2.0, 1e-10)
	for i, z := range single {
		require(t, math.Abs(float64(z.Re)-double[i].Re) <= 1e-3 && math.Abs(float64(z.Im)-double[i].Im) <= 1e-3)
	}
}

func TestEvolveAdaptiveInputChecksFollowArgumentOrder(t *testing.T) {
	m := must(NewModel(2, zeros[float64](4), nil, []float64{}))
	rho := zeros[float64](4)
	out, w := zeros[float64](4), zeros[float64](48)
	for _, tol := range []float64{1, 32 * epsilon[float64](), math.NaN(), math.Inf(1)} {
		_, err := EvolveAdaptive(&m, rho, 0.0, tol, out, w)
		checkModelError(t, err, "tol")
	}
	for _, time := range []float64{-1, math.NaN(), math.Inf(1)} {
		_, err := EvolveAdaptive(&m, rho, time, 1.0, nil, nil)
		checkModelError(t, err, "t")
	}
	_, err := EvolveAdaptive(&m, rho[:3], -1.0, 1.0, nil, nil)
	checkModelError(t, err, "rho0")
	_, err = EvolveAdaptive(&m, rho, 0.0, 1e-6, out[:3], nil)
	checkModelError(t, err, "out")
	_, err = EvolveAdaptive(&m, rho, 0.0, 1e-6, out, w[:47])
	checkModelError(t, err, "work")
	for _, tol := range []float64{64 * epsilon[float64](), 1.0 / 16} {
		_, err = EvolveAdaptive(&m, rho, 0.0, tol, out, w)
		require(t, err == nil)
	}
}
