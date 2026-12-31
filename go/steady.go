package lindblad

// SteadyState writes the unique rho with L(rho) = 0 and Tr rho = 1, row-major and dimensionless, in out[:d*d], by Gaussian elimination with partial pivoting on S vec(rho) = 0 with the trace row; rates and frequencies share one inverse-time unit (hbar=1).
// InvalidInputError names out (shorter than d*d), then work (shorter than d^4 + d*d); NoValueError reports a pivot with |re|+|im| at or below d*d*eps*max(|re|+|im|), so the state is not unique.
func SteadyState[T Float](model *Model[T], out, work []Complex[T]) error {
	d := model.d
	n := d * d
	if err := firstError(checkRoom("out", len(out), n), checkRoom("work", len(work), n*n+n)); err != nil {
		return err
	}
	matrix, right := work[:n*n], work[n*n:n*n+n]
	if err := Liouvillian(model, matrix, right); err != nil {
		return err
	}
	writeTraceRow(d, n, matrix, right)
	var amax T
	for _, z := range matrix {
		amax = fmax(amax, l1(z))
	}
	tiny := fromUsize[T](uint(n)) * epsilon[T]() * amax
	for c := range n {
		p := pivotRow(matrix, n, c)
		if l1(get(matrix, p*n+c)) <= tiny {
			return &NoValueError{Reason: "the steady state is not unique"}
		}
		swapRows(matrix, right, n, p, c)
		eliminateBelow(matrix, right, n, c)
	}
	backSubstitute(matrix, right, n)
	for i := range n {
		set(out, i, get(right, i))
	}
	return checkResult(out[:n])
}

func l1[T Float](z Complex[T]) T { return abs(z.Re) + abs(z.Im) }

func writeTraceRow[T Float](d, n int, matrix, right []Complex[T]) {
	for col := range n {
		set(matrix, col, ComplexZero[T]())
		set(right, col, ComplexZero[T]())
	}
	for k := range d {
		set(matrix, k*d+k, ComplexOne[T]())
	}
	set(right, 0, ComplexOne[T]())
}

func pivotRow[T Float](matrix []Complex[T], n, col int) int {
	p := col
	best := l1(get(matrix, col*n+col))
	for row := col + 1; row < n; row++ {
		if v := l1(get(matrix, row*n+col)); v > best {
			best, p = v, row
		}
	}
	return p
}

func swapRows[T Float](matrix, right []Complex[T], n, p, c int) {
	if p == c {
		return
	}
	for j := range n {
		fromP, fromC := get(matrix, p*n+j), get(matrix, c*n+j)
		set(matrix, p*n+j, fromC)
		set(matrix, c*n+j, fromP)
	}
	fromP, fromC := get(right, p), get(right, c)
	set(right, p, fromC)
	set(right, c, fromP)
}

func eliminateBelow[T Float](matrix, right []Complex[T], n, c int) {
	pivot := get(matrix, c*n+c)
	for row := c + 1; row < n; row++ {
		factor := get(matrix, row*n+c).Div(pivot)
		for j := c + 1; j < n; j++ {
			set(matrix, row*n+j, get(matrix, row*n+j).Sub(factor.Mul(get(matrix, c*n+j))))
		}
		set(right, row, get(right, row).Sub(factor.Mul(get(right, c))))
	}
}

func backSubstitute[T Float](matrix, right []Complex[T], n int) {
	for c := n - 1; c >= 0; c-- {
		sum := get(right, c)
		for j := c + 1; j < n; j++ {
			sum = sum.Sub(get(matrix, c*n+j).Mul(get(right, j)))
		}
		set(right, c, sum.Div(get(matrix, c*n+c)))
	}
}
