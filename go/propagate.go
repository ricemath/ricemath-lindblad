package lindblad

// Propagator writes exp(S t) for the Liouvillian S, row-major, n = d*d, in out[:n*n]; t uses inverse units of S (hbar=1) and may be negative.
// InvalidInputError names t (not finite), out (shorter than d^4), then work (shorter than 3 d^4); NoValueError reports overflow of the norm of S t.
func Propagator[T Float](model *Model[T], t T, out, work []Complex[T]) error {
	n := model.d * model.d
	size := n * n
	if err := firstError(checkFinite("t", t), checkRoom("out", len(out), size), checkRoom("work", len(work), 3*size)); err != nil {
		return err
	}
	s, scratch := work[:size], work[size:3*size]
	if err := Liouvillian(model, s, out[:n]); err != nil {
		return err
	}
	return expmInto(n, s, t, out[:size], scratch)
}

// EvolveExact writes rho(t) with vec(rho(t)) = exp(S t) vec(rho0), row-major, in out[:d*d]; t may be negative.
// InvalidInputError names rho0 (not d*d finite entries), t (not finite), out (shorter than d*d), then work (shorter than 4 d^4); NoValueError reports overflow.
func EvolveExact[T Float](model *Model[T], rho0 []Complex[T], t T, out, work []Complex[T]) error {
	n := model.d * model.d
	size := n * n
	if err := firstError(checkValues("rho0", rho0, n), checkFinite("t", t), checkRoom("out", len(out), n), checkRoom("work", len(work), 4*size)); err != nil {
		return err
	}
	p := work[:size]
	if err := Propagator(model, t, p, work[size:4*size]); err != nil {
		return err
	}
	for r := range n {
		sum := ComplexZero[T]()
		for c := range n {
			sum = sum.Add(get(p, r*n+c).Mul(get(rho0, c)))
		}
		set(out, r, sum)
	}
	return checkResult(out[:n])
}

// TwoTimeCorrelation evaluates Tr(A exp(S tau) vec(B rho)) by quantum regression, in the units of A B rho; tau is in time units.
// InvalidInputError names a, b, rho (each not d*d finite entries), tau (not finite or negative), then work (shorter than 4 d^4 + 2 d^2); NoValueError comes from the propagator.
func TwoTimeCorrelation[T Float](model *Model[T], a, b, rho []Complex[T], tau T, work []Complex[T]) (Complex[T], error) {
	if err := correlationCheck(model, a, b, rho, "tau", tau); err != nil {
		return ComplexZero[T](), err
	}
	out := make([]Complex[T], 2)
	if err := CorrelationSeries(model, a, b, rho, tau, out, work); err != nil {
		return ComplexZero[T](), err
	}
	return out[1], nil
}

// CorrelationSeries writes the correlations at delays m*dtau for m = 0..len(out)-1 with one propagator; units as TwoTimeCorrelation.
// InvalidInputError names a, b, rho (each not d*d finite entries), dtau (not finite or negative), out (empty), then work (shorter than 4 d^4 + 2 d^2); NoValueError comes from the propagator.
func CorrelationSeries[T Float](model *Model[T], a, b, rho []Complex[T], dtau T, out, work []Complex[T]) error {
	if err := correlationCheck(model, a, b, rho, "dtau", dtau); err != nil {
		return err
	}
	d := model.d
	n := d * d
	if err := firstError(checkRoom("out", len(out), 1), checkRoom("work", len(work), 4*n*n+2*n)); err != nil {
		return err
	}
	p, scratch, x, y := work[:n*n], work[n*n:4*n*n], work[4*n*n:4*n*n+n], work[4*n*n+n:4*n*n+2*n]
	if err := Propagator(model, dtau, p, scratch); err != nil {
		return err
	}
	matMul(d, b, rho, x)
	for i := range out {
		out[i] = correlationTrace(d, a, x)
		if err := checkResult(out[i : i+1]); err != nil {
			return err
		}
		matMul(n, p, x, y)
		x, y = y, x
	}
	return nil
}

func correlationCheck[T Float](model *Model[T], a, b, rho []Complex[T], name string, time T) error {
	n := model.d * model.d
	return firstError(checkValues("a", a, n), checkValues("b", b, n), checkValues("rho", rho, n), checkNonneg(name, time))
}

func matMul[T Float](d int, a, b, out []Complex[T]) {
	cols := len(b) / d
	for r := range min(d*cols, len(out)) {
		sum := ComplexZero[T]()
		for k := range d {
			sum = sum.Add(get(a, r/cols*d+k).Mul(get(b, k*cols+r%cols)))
		}
		out[r] = sum
	}
}

func correlationTrace[T Float](d int, a, x []Complex[T]) Complex[T] {
	sum := ComplexZero[T]()
	for k := range d * d {
		sum = sum.Add(get(a, k).Mul(get(x, k%d*d+k/d)))
	}
	return sum
}
