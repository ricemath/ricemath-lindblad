package lindblad

// ComplexExpm writes exp(t A) to out[:n*n], a dimensionless row-major matrix.
// Choose units so t*A is dimensionless; n must be in [1,256], a exactly n*n finite
// entries, t finite, out at least n*n and work at least 2*n*n entries.
// InvalidInputError names the first bad argument in that order. NoValueError
// reports overflow of the norm of t*A or of the exponential. Workspace is scratch.
func ComplexExpm[T Float](n int, a []Complex[T], t T, out, work []Complex[T]) error {
	if err := checkRange("n", n, 1, maxSuper); err != nil {
		return err
	}
	if err := checkValues("a", a, n*n); err != nil {
		return err
	}
	if err := checkFinite("t", t); err != nil {
		return err
	}
	if err := checkRoom("out", len(out), n*n); err != nil {
		return err
	}
	if err := checkRoom("work", len(work), 2*n*n); err != nil {
		return err
	}
	return expmInto(n, a, t, out, work)
}

func expmInto[T Float](n int, a []Complex[T], t T, out, work []Complex[T]) error {
	nn := n * n
	base, prod := work[:nn], work[nn:2*nn]
	for i := range nn {
		base[i] = a[i].Scale(t)
	}
	norm := columnNorm(n, base)
	if !isFinite(norm) {
		return &NoValueError{Reason: "the norm of t A overflows"}
	}
	s := 0
	for norm > T(.5) {
		norm /= T(2)
		s++
	}
	for i, z := range base {
		base[i] = NewComplex(scalePow2(z.Re, -s), scalePow2(z.Im, -s))
	}
	identity(n, out)
	for k := choose(is32[T](), 8, 16); k > 0; k-- {
		product(n, base, out, prod)
		for i := range nn {
			term := prod[i].DivReal(T(k))
			if i/n == i%n {
				term = ComplexOne[T]().Add(term)
			}
			out[i] = term
		}
	}
	for ; s > 0; s-- {
		product(n, out, out, prod)
		copy(out[:nn], prod)
	}
	for _, z := range out[:nn] {
		if !z.IsFinite() {
			return &NoValueError{Reason: "the exponential overflows"}
		}
	}
	return nil
}

func columnNorm[T Float](n int, a []Complex[T]) T {
	var norm T
	for j := range n {
		var sum T
		for i := range n {
			z := a[i*n+j]
			sum = T(sum+abs(z.Re)) + abs(z.Im)
		}
		norm = fmax(norm, sum)
	}
	return norm
}

// product sums k in ascending order, into a distinct output slice.
func product[T Float](n int, x, y, w []Complex[T]) {
	for i := range n {
		for j := range n {
			acc := ComplexZero[T]()
			for k := range n {
				acc = acc.Add(x[i*n+k].Mul(y[k*n+j]))
			}
			w[i*n+j] = acc
		}
	}
}

func identity[T Float](n int, p []Complex[T]) {
	for i := range n * n {
		p[i] = ComplexZero[T]()
	}
	for i := range n {
		p[i*n+i] = ComplexOne[T]()
	}
}
