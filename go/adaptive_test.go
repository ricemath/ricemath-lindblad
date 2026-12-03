package lindblad

import (
	"math"
	"testing"
)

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
