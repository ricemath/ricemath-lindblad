package lindblad

import (
	"math"
	"testing"
)

func expmRow[T Float](_ string, i []int, a []T) ([]T, error) {
	n := i[0]
	mat, tail := split(a, 2*n*n)
	out, work := zeros[T](n*n), zeros[T](2*n*n)
	err := ComplexExpm(n, cm(mat), get(tail, 0), out, work)
	return flat(out), err
}

func testExpmReplay[T Float](t *testing.T) {
	t.Helper()
	r := replay[T](t, "complex_expm", expmRow[T])
	t.Logf("complex_expm: %+v", r)
	require(t, r.rows == 22 && r.errorRows == 6 && r.xRows == 16)
}
func TestComplexExpmReplayF64(t *testing.T) { testExpmReplay[float64](t) }
func TestComplexExpmReplayF32(t *testing.T) { testExpmReplay[float32](t) }
func expmPair() []Complex[float64] {
	return []Complex[float64]{{.25, -.125}, {.5, .25}, {-.25, .125}, {-.125, .5}}
}

func callExpm[T Float](t *testing.T, n int, a []Complex[T], time T) []Complex[T] {
	t.Helper()
	out := zeros[T](n * n)
	require(t, ComplexExpm(n, a, time, out, zeros[T](2*n*n)) == nil)
	return out
}

func nearIdentity(t *testing.T, n int, p []Complex[float64], k float64) {
	t.Helper()
	for i := range n {
		for j := range n {
			require(t, close(p[i*n+j].Re, choose(i == j, 1.0, 0.0), k) && close(p[i*n+j].Im, 0.0, k))
		}
	}
}

func TestComplexExpmZeroTimeIsIdentityByBits(t *testing.T) {
	out := callExpm(t, 2, expmPair(), 0.0)
	for i, z := range out {
		sameComplex(t, z, ComplexReal(choose(i%3 == 0, 1.0, 0.0)))
	}
}

func TestComplexExpmExponentialsOfOppositeTimesAreInverse(t *testing.T) {
	mats := [][]Complex[float64]{{{.5, 0}}, expmPair(), {{-.125, .25}, {.0625, 0}, {0, .125}, {.25, -.125}}}
	for i, a := range mats {
		n, time := choose(len(a) == 1, 1, 2), []float64{.5, 1, .25}[i]
		p := zeros[float64](n * n)
		product(n, callExpm(t, n, a, time), callExpm(t, n, a, -time), p)
		nearIdentity(t, n, p, float64(64*n))
	}
}

func TestComplexExpmDiagonalExponentialIsScalarExponentials(t *testing.T) {
	a := []Complex[float64]{{.5, 0}, {}, {}, {}, {-.25, 0}, {}, {}, {}, {.125, 0}}
	out := callExpm(t, 3, a, 1.0)
	for i, z := range out {
		want := ComplexZero[float64]()
		if i%4 == 0 {
			v := a[i]
			want = NewComplex(math.Exp(v.Re)*math.Cos(v.Im), math.Exp(v.Re)*math.Sin(v.Im))
		}
		require(t, close(z.Re, want.Re, 16) && close(z.Im, want.Im, 16))
	}
}

func TestComplexExpmImaginaryHermitianExponentialIsUnitary(t *testing.T) {
	a := []Complex[float64]{{0, -.5}, {-.125, -.25}, {.125, -.25}, {0, .25}}
	p := callExpm(t, 2, a, 64.0)
	adj := []Complex[float64]{p[0].Conj(), p[2].Conj(), p[1].Conj(), p[3].Conj()}
	w := zeros[float64](4)
	product(2, adj, p, w)
	nearIdentity(t, 2, w, 128)
}

func TestComplexExpmDeterminantIsExpTrace(t *testing.T) {
	a := []Complex[float64]{{.25, -.5}, {.5, .25}, {-.125, .0625}, {-.125, .25}}
	p := callExpm(t, 2, a, 1.0)
	det, tr := p[0].Mul(p[3]).Sub(p[1].Mul(p[2])), a[0].Add(a[3])
	require(t, close(det.Re, math.Exp(tr.Re)*math.Cos(tr.Im), 64) && close(det.Im, math.Exp(tr.Re)*math.Sin(tr.Im), 64))
}

func TestComplexExpmShortSliceNamesTheArgument(t *testing.T) {
	a := []Complex[float64]{{.5, -.25}}
	checkModelError(t, ComplexExpm(1, a, 1.0, nil, zeros[float64](2)), "out")
	checkModelError(t, ComplexExpm(1, a, 1.0, zeros[float64](1), zeros[float64](1)), "work")
}

func TestComplexExpmF32AgreesWithF64(t *testing.T) {
	for i, a := range [][]Complex[float64]{{{.5, -.25}}, expmPair()} {
		n, time := choose(i == 0, 1, 2), choose(i == 0, 1.0, .5)
		narrow := make([]Complex[float32], len(a))
		for j, z := range a {
			narrow[j] = NewComplex(float32(z.Re), float32(z.Im))
		}
		wide, small := callExpm(t, n, a, time), callExpm(t, n, narrow, float32(time))
		for j, z := range small {
			require(t, close(z.Re, float32(wide[j].Re), 512) && close(z.Im, float32(wide[j].Im), 512))
		}
	}
}
