package lindblad

import (
	"fmt"
	"math"
	"testing"

	"github.com/ricemath/ricemath-lindblad-rust/go/internal/fixture"
)

func le[T Float](x T, bound float64) bool { return float64(x) <= bound }

// tableReplay replays a tests/data table: errors by kind and name, values by routes O and X.
func tableReplay[T Float](t *testing.T, file string, call func(string, []int, []T) ([]T, error)) replayReport {
	table := must(fixture.Read("../tests/data/" + file))
	var r replayReport
	for _, row := range table.Rows {
		col := func(name string) string { return row[table.Col(name)] }
		at := fmt.Sprintf("%s %s case=%s ints=%s", file, col("function"), col("case"), col("ints"))
		y, err := call(col("function"), ints(col("ints")), args[T](col("args")))
		r.rows++
		if want := col("error"); want != "-" {
			r.errorRows++
			if !replayError(want, err) {
				t.Errorf("%s: expected %s, got %v", at, want, err)
			}
			continue
		}
		o, x := nums(col("o")), nums(col("x"))
		unit := eps[T]() * num(col("scale"))
		bound, diff := num(col("k"))*unit, maxDiff(convert[float64](y), o)
		r.worst = math.Max(r.worst, diff/unit)
		if err != nil || !within(diff, bound) || !within(maxDiff(convert[float64](y), x), bound+maxDiff(x, o)) {
			t.Errorf("%s: err %v, route O error %e, bound %e", at, err, diff, bound)
		}
		r.xRows++
	}
	return r
}

func opRow[T Float](name string, d int, a []T) ([]T, error) {
	out := zeros[T](d * d)
	var err error
	switch name {
	case "destroy":
		err = Destroy(d, out)
	case "create":
		err = Create(d, out)
	case "number_operator":
		err = NumberOperator(d, out)
	case "thermal_state":
		err = ThermalState(d, a[0], out)
	default:
		out = out[:d]
		err = CoherentKet(d, NewComplex(a[0], a[1]), out)
	}
	return flat(out), err
}

func operatorsReplay[T Float](t *testing.T) {
	for _, c := range []struct {
		name          string
		rows, errs, x int
	}{{"destroy", 8, 2, 6}, {"create", 8, 2, 6}, {"number_operator", 8, 2, 6}, {"thermal_state", 26, 3, 23}, {"coherent_ket", 22, 3, 19}} {
		r := replay[T](t, c.name, func(_ string, i []int, a []T) ([]T, error) { return opRow(c.name, i[0], a) })
		t.Logf("%s: %+v", c.name, r)
		require(t, r.rows == c.rows && r.errorRows == c.errs && r.xRows == c.x)
	}
}

func TestDestroyCreateNumberOperatorThermalStateCoherentKetReplay(t *testing.T) {
	t.Run("f64", operatorsReplay[float64])
	t.Run("f32", operatorsReplay[float32])
}

func entry[T Float](d int, x, y []Complex[T], i, j int) Complex[T] {
	sum := ComplexZero[T]()
	for k := range d {
		sum = sum.Add(x[i*d+k].Mul(y[k*d+j]))
	}
	return sum
}

func algebraProperties[T Float](t *testing.T) {
	for d := 1; d <= 16; d++ {
		a, ad, num := zeros[T](d*d), zeros[T](d*d), zeros[T](d*d)
		require(t, Destroy(d, a) == nil && Create(d, ad) == nil && NumberOperator(d, num) == nil)
		e := eps[T]() * float64(d)
		for i := range d {
			for j := range d {
				adj := a[j*d+i].Conj()
				require(t, ad[i*d+j].Re == adj.Re && abs(ad[i*d+j].Im) == abs(adj.Im))
				prod := entry(d, ad, a, i, j)
				require(t, le(prod.Sub(num[i*d+j]).Abs(), 4*e))
				want := choose(i != j, 0., choose(i+1 == d, float64(1-d), 1.))
				rev := entry(d, a, ad, i, j)
				require(t, le(rev.Sub(prod).Sub(ComplexReal(T(want))).Abs(), 8*e))
			}
		}
	}
}

func thermalProperties[T Float](t *testing.T) {
	for d := 1; d <= 16; d++ {
		for _, nbar := range []float64{0, 0.5, 2, 1e30} {
			rho := zeros[T](d * d)
			require(t, ThermalState(d, T(nbar), rho) == nil)
			trace := T(0)
			for n := range d {
				trace += rho[n*d+n].Re
				require(t, n == 0 || rho[n*d+n].Re <= rho[(n-1)*d+n-1].Re)
			}
			require(t, le(abs(trace-1), float64(8*d)*eps[T]()))
			for i, z := range rho {
				require(t, nbar != 0 || (float64(z.Re) == choose(i == 0, 1., 0.) && z.Im == 0))
			}
		}
	}
}

func coherentProperties[T Float](t *testing.T) {
	for d := 1; d <= 16; d++ {
		for _, c := range [][2]float64{{0, 0}, {0.3, 0.4}, {-0.5, 0}, {0, 64}, {64, 0}} {
			alpha := NewComplex(T(c[0]), T(c[1]))
			ket := zeros[T](d)
			require(t, CoherentKet(d, alpha, ket) == nil)
			norm := T(0)
			for i, z := range ket {
				norm += z.NormSqr()
				require(t, z.IsFinite() && (c != [2]float64{} || (float64(z.Re) == choose(i == 0, 1., 0.) && z.Im == 0)))
			}
			require(t, le(abs(norm-1), float64(8*d)*eps[T]()))
			if d == 16 && math.Abs(c[0]) <= 0.5 && math.Abs(c[1]) <= 0.5 {
				a := zeros[T](d * d)
				require(t, Destroy(d, a) == nil)
				for n := range d - 1 {
					sum := ComplexZero[T]()
					for k := range d {
						sum = sum.Add(a[n*d+k].Mul(ket[k]))
					}
					require(t, le(sum.Sub(alpha.Mul(ket[n])).Abs(), 64*eps[T]()))
				}
			}
		}
	}
}

func TestDestroyCreateOscillatorProperties(t *testing.T) {
	for _, f := range []func(*testing.T){algebraProperties[float64], algebraProperties[float32], thermalProperties[float64], thermalProperties[float32], coherentProperties[float64], coherentProperties[float32]} {
		f(t)
	}
}

func TestDestroyCreateFloatTypesAgree(t *testing.T) {
	for _, d := range []int{1, 2, 8, 16} {
		for _, name := range []string{"destroy", "create", "number_operator", "thermal_state", "coherent_ket"} {
			a, errA := opRow(name, d, []float32{2, -0.5})
			b, errB := opRow(name, d, []float64{2, -0.5})
			require(t, errA == nil && errB == nil && len(a) == len(b))
			for i := range a {
				require(t, near(a[i], float32(b[i]), 256))
			}
		}
	}
}

func TestDestroyCreateChecksPrecedeWritesAndPreserveTails(t *testing.T) {
	sentinel := NewComplex(7., -3.)
	for _, op := range []func(int, []Complex[float64]) error{Destroy[float64], Create[float64], NumberOperator[float64]} {
		out := []Complex[float64]{sentinel, sentinel, sentinel, sentinel, sentinel}
		checkModelError(t, op(0, nil), "d")
		checkModelError(t, op(3, out), "out")
		require(t, out[0] == sentinel)
		require(t, op(2, out) == nil && out[4] == sentinel)
	}
}

func TestCoherentKetThermalStateChecksAndTails(t *testing.T) {
	sentinel := NewComplex(7., -3.)
	out := []Complex[float64]{sentinel, sentinel, sentinel, sentinel, sentinel}
	checkModelError(t, ThermalState(0, -1., nil), "d")
	checkModelError(t, ThermalState(2, math.NaN(), nil), "nbar")
	checkModelError(t, ThermalState(2, -1., nil), "nbar")
	checkModelError(t, ThermalState(2, 1., nil), "out")
	checkModelError(t, CoherentKet(0, NewComplex(math.NaN(), 0), nil), "d")
	for _, alpha := range []Complex[float64]{NewComplex(math.NaN(), 0), NewComplex(0, math.Inf(1)), NewComplex(64.0, 1.0)} {
		checkModelError(t, CoherentKet(2, alpha, nil), "alpha")
	}
	checkModelError(t, CoherentKet(2, ComplexZero[float64](), nil), "out")
	require(t, ThermalState(2, 1., out) == nil && out[4] == sentinel)
	require(t, CoherentKet(2, ComplexOne[float64](), out) == nil && out[4] == sentinel)
}

func spinReplay[T Float](t *testing.T) {
	ops := map[string]func(int, []Complex[T]) error{"spin_z": SpinZ[T], "spin_raise": SpinRaise[T], "spin_lower": SpinLower[T], "spin_x": SpinX[T], "spin_y": SpinY[T]}
	file := choose(is32[T](), "spin_f32.tsv", "spin.tsv")
	call := func(name string, i []int, _ []T) ([]T, error) {
		nan := NewComplex(T(math.NaN()), T(math.NaN()))
		out := make([]Complex[T], i[1])
		for k := range out {
			out[k] = nan
		}
		err := ops[name](i[0], out)
		n := min(i[0]*i[0], len(out))
		for _, z := range out[choose(err == nil, n, 0):] {
			require(t, isNaN(z.Re) && isNaN(z.Im))
		}
		return flat(out[:n]), err
	}
	r := tableReplay(t, file, call)
	t.Logf("%s: %+v", file, r)
	require(t, r.rows == 40)
	spinAlgebra(t, ops)
}

func spinAlgebra[T Float](t *testing.T, ops map[string]func(int, []Complex[T]) error) {
	for d := 1; d <= 16; d++ {
		m := map[string][]Complex[T]{}
		for name, op := range ops {
			m[name] = zeros[T](d * d)
			require(t, op(d, m[name]) == nil)
		}
		z, p, lo, x, y := m["spin_z"], m["spin_raise"], m["spin_lower"], m["spin_x"], m["spin_y"]
		j := float64(d-1) / 2
		bound := 64 * eps[T]() * math.Max(1, j*j)
		for i := range d {
			for k := range d {
				at := func(a, b []Complex[T]) Complex[T] { return entry(d, a, b, i, k).Sub(entry(d, b, a, i, k)) }
				require(t, le(at(z, p).Sub(p[i*d+k]).Abs(), bound))
				require(t, le(at(p, lo).Sub(z[i*d+k].Scale(2)).Abs(), bound))
				require(t, le(at(x, y).Sub(z[i*d+k].Mul(NewComplex[T](0, 1))).Abs(), bound))
				cas := entry(d, x, x, i, k).Add(entry(d, y, y, i, k)).Add(entry(d, z, z, i, k))
				want := choose(i == k, float64(d*d-1)/4, 0.)
				require(t, le(cas.Sub(ComplexReal(T(want))).Abs(), bound))
				require(t, le(x[i*d+k].Sub(x[k*d+i].Conj()).Abs(), bound) && le(y[i*d+k].Sub(y[k*d+i].Conj()).Abs(), bound))
				require(t, le(p[i*d+k].Sub(lo[k*d+i]).Abs(), bound))
			}
		}
		require(t, d != 2 || (z[0].Re == -0.5 && lo[1].Re == 1 && y[1].Im == 0.5))
	}
}

func TestSpinZSpinRaiseSpinLowerSpinXSpinYReplayCommutatorsCasimirAndConventions(t *testing.T) {
	t.Run("f64", spinReplay[float64])
	t.Run("f32", spinReplay[float32])
}

func TestDestroyRangeValidationBounds(t *testing.T) {
	// Exercise the shared range validator used by the operator dimension checks.
	for _, c := range []struct {
		value, lo, hi int
		valid         bool
	}{
		{0, 1, maxDim, false},
		{1, 1, maxDim, true},
		{maxDim, 1, maxDim, true},
		{maxDim + 1, 1, maxDim, false},
		{-1, 0, maxDim - 1, false},
		{0, 0, maxDim - 1, true},
		{maxDim - 1, 0, maxDim - 1, true},
		{maxDim, 0, maxDim - 1, false},
	} {
		err := checkRange("d", c.value, c.lo, c.hi)
		if c.valid {
			require(t, err == nil)
		} else {
			checkModelError(t, err, "d")
		}
	}
}
