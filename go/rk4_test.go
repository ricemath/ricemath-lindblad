package lindblad

import (
	"math"
	"testing"

	"github.com/ricemath/ricemath-lindblad-rust/go/internal/fixture"
)

func rk4Row[T Float](_ string, i []int, a []T) ([]T, error) {
	p := parts(i, a)
	m, err := p.model()
	if err != nil {
		return nil, err
	}
	dd := i[0] * i[0]
	ket, tail := split(p.rest, 2*dd)
	out := zeros[T](dd)
	err = EvolveRk4(&m, cm(ket), get(tail, 0), i[4], out, zeros[T](5*dd))
	return flat(out), err
}

func rk4Replay[T Float](t *testing.T) {
	r := replay[T](t, "evolve_rk4", rk4Row[T])
	t.Logf("evolve_rk4: %+v", r)
	require(t, r.rows == 17 && r.errorRows == 9 && r.xRows == 4)
}

func TestEvolveRk4Replay(t *testing.T) {
	t.Run("f64", rk4Replay[float64])
	t.Run("f32", rk4Replay[float32])
}

func drivenReplay[T Float](t *testing.T, file string) {
	table := must(fixture.Read(file))
	counts := [3]int{}
	var failures []string
	for _, row := range table.Rows {
		field := func(name string) string { return row[table.Col(name)] }
		i, a := ints(field("ints")), args[T](field("args"))
		p := parts(i, a)
		m := must(p.model())
		drive, rest := split(p.rest, 2*i[5])
		omega, rest := split(rest, 1)
		rho, rest := split(rest, 2*i[6])
		out, work := zeros[T](i[7]), zeros[T](i[8])
		err := EvolveRk4Driven(&m, cm(drive), omega[0], cm(rho), rest[len(rest)-1], i[4], out, work)
		counts[0]++
		if want := field("error"); want != "-" {
			counts[1]++
			if !replayError(want, err) {
				failures = append(failures, field("case")+": expected "+want)
			}
			continue
		}
		o, x := nums(field("o")), nums(field("x"))
		y := convert[float64](flat(out))
		bound := num(field("k")) * eps[T]() * num(field("scale"))
		if err != nil || len(y) != len(o) || len(x) != len(o) || !within(maxDiff(y, o), bound) || !within(maxDiff(y, x), bound+maxDiff(x, o)) {
			failures = append(failures, field("case")+": value mismatch")
		}
		counts[2]++
	}
	finish(t, failures)
	t.Logf("%s: rows, errors, values = %v", file, counts)
	require(t, counts == [3]int{16, 8, 8})
}

func TestEvolveRk4DrivenReplayBothPrecisions(t *testing.T) {
	drivenReplay[float64](t, "../tests/data/driven.tsv")
	drivenReplay[float32](t, "../tests/data/driven_f32.tsv")
}

func drivenProperties[T Float](t *testing.T) []T {
	z, half := ComplexZero[T](), ComplexReal(T(0.5))
	h := []Complex[T]{half.Neg(), z, z, half}
	q := ComplexReal(T(0.25))
	drive := []Complex[T]{z, q, q, z}
	m := drivenModel2(h, T(0.125))
	rho := []Complex[T]{half, half, half, half}
	a, b, work := zeros[T](4), zeros[T](4), zeros[T](20)
	// Zero drive agrees with the autonomous method within k=1.
	must(0, EvolveRk4(&m, rho, 2, 64, a, work))
	must(0, EvolveRk4Driven(&m, zeros[T](4), 1, rho, 2, 64, b, work))
	for i, v := range flat(a) {
		require(t, near(v, flat(b)[i], 1))
	}
	// omega = 0 agrees with the model of H+H1 within k=1024.
	sum := []Complex[T]{h[0].Add(drive[0]), h[1].Add(drive[1]), h[2].Add(drive[2]), h[3].Add(drive[3])}
	combined := drivenModel2(sum, T(0.125))
	must(0, EvolveRk4(&combined, rho, 2, 64, a, work))
	must(0, EvolveRk4Driven(&m, drive, 0, rho, 2, 64, b, work))
	for i, v := range flat(a) {
		require(t, near(v, flat(b)[i], 1024))
	}
	// A periodic drive keeps the trace for either time sign.
	for _, time := range []T{2, -0.5} {
		must(0, EvolveRk4Driven(&m, drive, 1, rho, time, 128, b, work))
		tr := b[0].Add(b[3])
		require(t, near(tr.Re, 1, 64) && near(tr.Im, 0, 64))
	}
	return flat(b)
}

func drivenModel2[T Float](h []Complex[T], rate T) Model[T] {
	z := ComplexZero[T]()
	return must(NewModel(2, h, []Complex[T]{z, ComplexOne[T](), z, z}, []T{rate}))
}

func TestEvolveRk4DrivenRouteP(t *testing.T) {
	b64, b32 := drivenProperties[float64](t), drivenProperties[float32](t)
	for i, v := range b32 {
		require(t, within(math.Abs(float64(v)-b64[i]), 1024*eps[float32]()))
	}
}

func threeLevel[T Float]() (h, jumps, rho []Complex[T]) {
	c := func(re, im float64) Complex[T] { return NewComplex(T(re), T(im)) }
	z := ComplexZero[T]()
	h = []Complex[T]{c(.5, 0), c(.25, -.125), z, c(.25, .125), c(-.25, 0), c(0, .5), z, c(0, -.5), c(1, 0)}
	jumps = zeros[T](18)
	jumps[1], jumps[14] = ComplexOne[T](), c(.5, .25)
	rho = []Complex[T]{c(.5, 0), c(.125, .0625), c(0, -.125), c(.125, -.0625), c(.25, 0), c(.0625, 0), c(0, .125), c(.0625, 0), c(.25, 0)}
	return
}

func rk4Stages[T Float](m *Model[T], rho []Complex[T], time T) []Complex[T] {
	stages, state, w := make([][]Complex[T], 4), rho, zeros[T](18)
	for s := range stages {
		stages[s] = zeros[T](9)
		must(0, RHS(m, state, stages[s], w))
		factor := choose(s < 2, time*T(0.5), time)
		state = zeros[T](9)
		for n := range 9 {
			state[n] = rho[n].Add(stages[s][n].Scale(factor))
		}
	}
	exp := zeros[T](9)
	for n := range 9 {
		sum := stages[0][n].Add(stages[1][n].Scale(2)).Add(stages[2][n].Scale(2)).Add(stages[3][n])
		exp[n] = rho[n].Add(sum.Scale(time / 6))
	}
	return exp
}

func rk4Properties[T Float](t *testing.T) {
	h, jumps, rho := threeLevel[T]()
	m := must(NewModel(3, h, jumps, []T{.75, .5}))
	out, work := zeros[T](9), zeros[T](45)
	rho[2] = NewComplex(T(math.Copysign(0, -1)), T(math.Copysign(0, -1)))
	for _, time := range []T{0, T(math.Copysign(0, -1))} {
		require(t, EvolveRk4(&m, rho, time, 1048576, out, work) == nil)
		for i, v := range flat(out) {
			require(t, math.Float64bits(float64(v)) == math.Float64bits(float64(flat(rho)[i])))
		}
	}
	for _, time := range []T{2, -.5} {
		require(t, EvolveRk4(&m, rho, time, 64, out, work) == nil)
		tr := out[0].Add(out[4]).Add(out[8]).Sub(ComplexOne[T]())
		require(t, within(float64(tr.Abs()), float64(64*64*epsilon[T]())))
	}
	want := rk4Stages(&m, rho, 0.125)
	require(t, EvolveRk4(&m, rho, 0.125, 1, out, work) == nil)
	for n, w := range want {
		require(t, within(float64(out[n].Sub(w).Abs()), float64(16*epsilon[T]())*math.Max(1, float64(w.Abs()))))
	}
	for _, steps := range []int{0, 1048577} {
		checkModelError(t, EvolveRk4(&m, rho, 1, steps, nil, nil), "steps")
	}
	for _, c := range []struct {
		in         []Complex[T]
		time       T
		o, w       int
		name       string
		steps      int

	}{
		{rho[:8], T(math.NaN()), 0, 0, "rho0", 0},
		{rho, T(math.Inf(1)), 0, 0, "t", 0},
		{rho, 1, 8, 0, "out", 1},
		{rho, 1, 9, 44, "work", 1},
	} {
		checkModelError(t, EvolveRk4(&m, c.in, c.time, c.steps, out[:c.o], work[:c.w]), c.name)
	}
	pad, padWork := zeros[T](11), zeros[T](47)
	for i := range pad {
		pad[i] = NewComplex[T](17, -3)
	}
	for i := range padWork {
		padWork[i] = pad[0]
	}
	require(t, EvolveRk4(&m, rho, 0.125, 1, pad, padWork) == nil)
	for _, v := range append(pad[9:], padWork[45:]...) {
		require(t, v == NewComplex[T](17, -3))
	}
}

func TestEvolveRk4RouteP(t *testing.T) {
	t.Run("f64", rk4Properties[float64])
	t.Run("f32", rk4Properties[float32])
}

func TestEvolveRk4FourthOrderConvergence(t *testing.T) {
	z := ComplexZero[float64]()
	m := drivenModel2(zeros[float64](4), 1)
	rho, out, work := []Complex[float64]{z, z, z, ComplexOne[float64]()}, zeros[float64](4), zeros[float64](20)
	var errs []float64
	for _, steps := range []int{16, 32} {
		require(t, EvolveRk4(&m, rho, 1, steps, out, work) == nil)
		errs = append(errs, math.Abs(out[3].Re-math.Exp(-1)))
	}
	require(t, errs[0]/errs[1] > 12 && errs[0]/errs[1] < 20)
}

func rk4Evolved[T Float]() []T {
	h, jumps, rho := threeLevel[T]()
	m := must(NewModel(3, h, jumps, []T{.75, .5}))
	out := zeros[T](9)
	must(0, EvolveRk4(&m, rho, 2, 64, out, zeros[T](45)))
	return flat(out)
}

func TestEvolveRk4PrecisionsAgree(t *testing.T) {
	b := rk4Evolved[float64]()
	for i, a := range rk4Evolved[float32]() {
		require(t, within(math.Abs(float64(a)-b[i]), 1024*eps[float32]()*math.Max(1, math.Abs(b[i]))))
	}
}
