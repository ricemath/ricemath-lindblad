package lindblad

import (
	"math"
	"testing"
)

func qubitReplay[T Float](t *testing.T) {
	relax := replay[T](t, "qubit_relaxation", func(_ string, _ []int, a []T) ([]T, error) {
		out := zeros[T](4)
		err := QubitRelaxation(a[0], a[1], a[2], cm(a[3:11]), a[11], out)
		return flat(out), err
	})
	steady := replay[T](t, "driven_qubit_steady_state", func(_ string, _ []int, a []T) ([]T, error) {
		out := zeros[T](4)
		err := DrivenQubitSteadyState(a[0], a[1], a[2], a[3], out)
		return flat(out), err
	})
	t.Logf("qubit_relaxation: %+v; driven_qubit_steady_state: %+v", relax, steady)
	require(t, relax.rows == 13 && relax.errorRows == 5 && relax.xRows == 8)
	require(t, steady.rows == 12 && steady.errorRows == 4 && steady.xRows == 8)
}

func TestDrivenQubitSteadyStateQubitRelaxationReplay(t *testing.T) {
	t.Run("f64", qubitReplay[float64])
	t.Run("f32", qubitReplay[float32])
}

func sampleRho() []Complex[float64] {
	c := NewComplex(0.2, -0.15)
	return []Complex[float64]{ComplexReal(0.25), c.Conj(), c, ComplexReal(0.75)}
}

func hermitianByBits(t *testing.T, s []Complex[float64]) {
	bits := math.Float64bits
	require(t, bits(s[0].Im) == 0 && bits(s[3].Im) == 0 && bits(s[1].Re) == bits(s[2].Re) && bits(s[1].Im) == bits(-s[2].Im))
}

func TestQubitRelaxationZeroTimeReturnsRho0ByBits(t *testing.T) {
	rho0, out := sampleRho(), zeros[float64](4)
	require(t, QubitRelaxation(0.5, 0.25, -1.7, rho0, 0, out) == nil)
	require(t, out[0].Re == rho0[0].Re && out[3].Re == rho0[3].Re && out[2] == rho0[2])
	hermitianByBits(t, out)
}

func TestQubitRelaxationTraceIsOneAndMatrixIsHermitian(t *testing.T) {
	for _, tm := range []float64{0, 1e-6, 0.5, 2, 60} {
		out := zeros[float64](4)
		require(t, QubitRelaxation(0.3, 0.1, 1.5, sampleRho(), tm, out) == nil)
		require(t, near(out[0].Re+out[3].Re, 1, 8))
		hermitianByBits(t, out)
	}
	for _, r := range [][4]float64{{0, 1, 1, 0}, {1, -0.5, 0.25, 0.125}, {8, 3, 0.5, 1}} {
		out := zeros[float64](4)
		require(t, DrivenQubitSteadyState(r[0], r[1], r[2], r[3], out) == nil)
		require(t, near(out[0].Re+out[3].Re, 1, 8))
		hermitianByBits(t, out)
	}
}

func TestQubitRelaxationLongTimePopulationsAreTheGroundState(t *testing.T) {
	out := zeros[float64](4)
	require(t, QubitRelaxation(1, 0.25, 2, sampleRho(), 60, out) == nil)
	require(t, math.Abs(out[0].Re-1) <= 1e-20 && math.Abs(out[3].Re) <= 1e-20 && out[0].Im == 0 && out[3].Im == 0)
}

func TestQubitRelaxationCoherenceModulusFollowsTheDecay(t *testing.T) {
	initial := sampleRho()[2].Abs()
	for _, s := range [][4]float64{{0.5, 0.25, 1, 1.5}, {0, 0.5, -2, 1}, {2, 0.125, 10, 0.5}} {
		out := zeros[float64](4)
		require(t, QubitRelaxation(s[0], s[1], s[2], sampleRho(), s[3], out) == nil)
		require(t, near(out[2].Abs(), initial*math.Exp(-(s[0]/2+s[1])*s[3]), 64))
	}
}

func TestDrivenQubitSteadyStateExcitationRisesAndScalingKeepsState(t *testing.T) {
	previous := -1.0
	for _, drive := range []float64{0, 0.25, 1, 4, 16} {
		out := zeros[float64](4)
		require(t, DrivenQubitSteadyState(drive, 0.5, 1, 0.25, out) == nil)
		require(t, out[3].Re < 0.5 && out[3].Re > previous)
		previous = out[3].Re
	}
	plain, scaled := zeros[float64](4), zeros[float64](4)
	require(t, DrivenQubitSteadyState(1.25, -0.5, 0.75, 0.125, plain) == nil)
	s := scalePow2[float64]
	require(t, DrivenQubitSteadyState(s(1.25, 40), s(-0.5, 40), s(0.75, 40), s(0.125, 40), scaled) == nil)
	for i := range plain {
		require(t, nearC(plain[i], scaled[i], 16))
	}
	checkModelError(t, DrivenQubitSteadyState(1, 0, 0, 0.5, plain), "gamma1")
}

func TestDrivenQubitSteadyStateQubitRelaxationF32AgreesWithF64(t *testing.T) {
	rho64 := sampleRho()
	rho32 := cm(convert[float32](flat(rho64)))
	wide, narrow := zeros[float64](4), zeros[float32](4)
	require(t, QubitRelaxation(1e-6, 1e-7, 3, rho64, 0.5, wide) == nil)
	require(t, QubitRelaxation[float32](1e-6, 1e-7, 3, rho32, 0.5, narrow) == nil)
	for i, v := range flat(narrow) {
		require(t, near(v, float32(flat(wide)[i]), 256))
	}
	require(t, DrivenQubitSteadyState(1.25, -0.5, 0.75, 0.125, wide) == nil)
	require(t, DrivenQubitSteadyState[float32](1.25, -0.5, 0.75, 0.125, narrow) == nil)
	for i, v := range flat(narrow) {
		require(t, near(v, float32(flat(wide)[i]), 256))
	}
}

func thermalRow[T Float](name string, i []int, a []T) ([]T, error) {
	if name == "bloch_vector" {
		v := make([]T, i[1])
		err := BlochVector(cm(a[:2*i[0]]), v)
		return v[:min(3, len(v))], err
	}
	out := zeros[T](i[1])
	var err error
	if name == "bloch_state" {
		err = BlochState(a[0], a[1], a[2], out)
	} else {
		err = QubitThermalRelaxation(a[0], a[1], a[2], a[3], cm(a[4:4+2*i[0]]), a[12], out)
	}
	return flat(out[:min(4, len(out))]), err
}

func thermalReplay[T Float](t *testing.T) {
	file := choose(is32[T](), "qubit_thermal_f32.tsv", "qubit_thermal.tsv")
	r := tableReplay(t, file, thermalRow[T])
	t.Logf("%s: %+v", file, r)
	require(t, r.rows >= 27)
}

func TestBlochStateBlochVectorQubitThermalRelaxationReplayBothPrecisions(t *testing.T) {
	t.Run("f64", thermalReplay[float64])
	t.Run("f32", thermalReplay[float32])
}

func thermalProps[T Float](t *testing.T) {
	rho := zeros[T](4)
	require(t, BlochState[T](0.5, -0.5, 0.5, rho) == nil)
	vector := []T{0, 0, 0, 2}
	require(t, BlochVector(rho, vector) == nil)
	for i, want := range []T{0.5, -0.5, 0.5, 2} {
		require(t, near(vector[i], want, 32))
	}
	for i := range rho {
		rho[i] = rho[i].Scale(2)
	}
	for _, tm := range []T{0, 1e-6, 1, 40} {
		out, cold := []Complex[T]{{2, 0}, {2, 0}, {2, 0}, {2, 0}, {2, 0}}, zeros[T](4)
		require(t, QubitThermalRelaxation[T](1, 0, 0.5, -1, rho, tm, out) == nil)
		require(t, QubitRelaxation[T](1, 0.5, -1, rho, tm, cold) == nil)
		for i := range cold {
			require(t, nearC(out[i], cold[i], 64))
		}
		require(t, out[4].Re == 2)
		for _, n := range []T{0.5, 3, 1e6} {
			require(t, QubitThermalRelaxation[T](1, n, 0.5, 1, rho, tm, out) == nil)
			require(t, near(out[0].Re+out[3].Re, 2, 64))
			require(t, tm < 40 || near(out[3].Re, 2*n/(2*n+1), 64))
		}
	}
	checkModelError(t, QubitThermalRelaxation[T](1, -1, 0, 0, rho, 1, rho), "nbar")
	require(t, QubitThermalRelaxation[T](1, 1, 0, 0, rho, T(math.Inf(1)), rho) != nil)
}

func TestBlochStateBlochVectorLimitsTraceRoundtripAndTails(t *testing.T) {
	thermalProps[float64](t)
	thermalProps[float32](t)
}
