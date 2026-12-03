package lindblad

func operatorSetup[T Float](d int, out []Complex[T], need int) error {
	if err := checkRange("d", d, 1, maxDim); err != nil {
		return err
	}
	return checkRoom("out", len(out), need)
}

func zeroFill[T Float](out []Complex[T], n int) {
	for i := range n {
		out[i] = ComplexZero[T]()
	}
}

func matrixSetup[T Float](d int, out []Complex[T]) error {
	if err := operatorSetup(d, out, d*d); err != nil {
		return err
	}
	zeroFill(out, d*d)
	return nil
}

// Destroy writes a[n-1,n] = sqrt(n), the dimensionless annihilation operator, row-major, other entries zero.
// InvalidInputError names d (outside 1..16), then out (shorter than d*d); entries past d*d are kept.
func Destroy[T Float](d int, out []Complex[T]) error {
	if err := matrixSetup(d, out); err != nil {
		return err
	}
	for n := 1; n < d; n++ {
		set(out, (n-1)*d+n, ComplexReal(sqrt(fromUsize[T](uint(n)))))
	}
	return nil
}

// Create writes a†[n,n-1] = sqrt(n), the dimensionless creation operator, row-major, other entries zero.
// InvalidInputError names d (outside 1..16), then out (shorter than d*d); entries past d*d are kept.
func Create[T Float](d int, out []Complex[T]) error {
	if err := matrixSetup(d, out); err != nil {
		return err
	}
	for n := 1; n < d; n++ {
		set(out, n*d+n-1, ComplexReal(sqrt(fromUsize[T](uint(n)))))
	}
	return nil
}

// NumberOperator writes diag(0,1,...,d-1), counting quanta (dimensionless).
// InvalidInputError names d (outside 1..16), then out (shorter than d*d).
func NumberOperator[T Float](d int, out []Complex[T]) error {
	if err := matrixSetup(d, out); err != nil {
		return err
	}
	for n := range d {
		set(out, n*d+n, ComplexReal(fromUsize[T](uint(n))))
	}
	return nil
}

// ThermalState writes the diagonal p_n = q^n / sum_m q^m, q = nbar/(1+nbar); nbar is dimensionless occupation.
// InvalidInputError names d (outside 1..16), nbar (not finite or negative), then out (shorter than d*d), in that order.
func ThermalState[T Float](d int, nbar T, out []Complex[T]) error {
	if err := checkRange("d", d, 1, maxDim); err != nil {
		return err
	}
	if err := checkNonneg("nbar", nbar); err != nil {
		return err
	}
	if err := matrixSetup(d, out); err != nil {
		return err
	}
	q := nbar / (1 + nbar)
	w, sum := T(1), T(0)
	for n := range d {
		set(out, n*d+n, ComplexReal(w))
		sum += w
		w = T(w * q)
	}
	for n := range d {
		set(out, n*d+n, get(out, n*d+n).DivReal(sum))
	}
	return nil
}

// CoherentKet writes c_n proportional to alpha^n/sqrt(n!), normalized to unit modulus over d levels (dimensionless).
// InvalidInputError names d (outside 1..16), alpha (not finite or |alpha| > 64), then out (shorter than d), in that order.
func CoherentKet[T Float](d int, alpha Complex[T], out []Complex[T]) error {
	if err := checkRange("d", d, 1, maxDim); err != nil {
		return err
	}
	if !alpha.IsFinite() || alpha.Abs() > 64 {
		return invalid("alpha", "must be finite with modulus at most 64")
	}
	if err := checkRoom("out", len(out), d); err != nil {
		return err
	}
	c, m := ComplexOne[T](), T(1)
	set(out, 0, c)
	for n := 1; n < d; n++ {
		c = c.Mul(alpha).DivReal(sqrt(fromUsize[T](uint(n))))
		set(out, n, c)
		m = fmax(m, c.MaxPart())
	}
	e, sum := exponent(m), T(0)
	for i := range d {
		z := out[i]
		out[i] = NewComplex(scalePow2(z.Re, -e), scalePow2(z.Im, -e))
		sum += out[i].NormSqr()
	}
	norm := sqrt(sum)
	for i := range d {
		out[i] = out[i].DivReal(norm)
	}
	return nil
}

// SpinZ writes J_z[k,k] = k-(d-1)/2 in ascending magnetic order (dimensionless, hbar=1).
// InvalidInputError names d (outside 1..16), then out (shorter than d*d).
func SpinZ[T Float](d int, out []Complex[T]) error {
	if err := NumberOperator(d, out); err != nil {
		return err
	}
	j := T(fromUsize[T](uint(d-1)) * 0.5)
	for k := range d {
		set(out, k*d+k, ComplexReal(get(out, k*d+k).Re-j))
	}
	return nil
}

// SpinRaise writes J_+[k+1,k] = sqrt((k+1)(d-1-k)), dimensionless.
// InvalidInputError names d (outside 1..16), then out (shorter than d*d).
func SpinRaise[T Float](d int, out []Complex[T]) error {
	if err := matrixSetup(d, out); err != nil {
		return err
	}
	for k := range d - 1 {
		set(out, (k+1)*d+k, ComplexReal(sqrt(fromUsize[T](uint((k+1)*(d-1-k))))))
	}
	return nil
}

// SpinLower writes J_-, the transpose of J_+, dimensionless.
// InvalidInputError names d (outside 1..16), then out (shorter than d*d).
func SpinLower[T Float](d int, out []Complex[T]) error {
	if err := SpinRaise(d, out); err != nil {
		return err
	}
	for k := range d - 1 {
		set(out, k*d+k+1, get(out, (k+1)*d+k))
		set(out, (k+1)*d+k, ComplexZero[T]())
	}
	return nil
}

// SpinX writes J_x = (J_+ + J_-)/2, dimensionless.
// InvalidInputError names d (outside 1..16), then out (shorter than d*d).
func SpinX[T Float](d int, out []Complex[T]) error {
	if err := SpinRaise(d, out); err != nil {
		return err
	}
	for k := range d - 1 {
		v := get(out, (k+1)*d+k).Scale(0.5)
		set(out, k*d+k+1, v)
		set(out, (k+1)*d+k, v)
	}
	return nil
}

// SpinY writes J_y = (J_+ - J_-)/(2i), dimensionless; the upper entry is +i/2 at d = 2.
// InvalidInputError names d (outside 1..16), then out (shorter than d*d).
func SpinY[T Float](d int, out []Complex[T]) error {
	if err := SpinX(d, out); err != nil {
		return err
	}
	for k := range d - 1 {
		v := get(out, k*d+k+1).Re
		set(out, k*d+k+1, NewComplex(T(0), v))
		set(out, (k+1)*d+k, NewComplex(T(0), -v))
	}
	return nil
}
