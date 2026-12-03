package lindblad

// Expectation computes Tr(op rho) in row then column order, in op's units for a normalized state.
// InvalidInputError checks d, then exactly d*d finite op and rho entries; Hermiticity is unchecked.
func Expectation[T Float](d int, op, rho []Complex[T]) (Complex[T], error) {
	if err := checkObservationDimension(d); err != nil {
		return ComplexZero[T](), err
	}
	if err := checkValues("op", op, d*d); err != nil {
		return ComplexZero[T](), err
	}
	if err := checkValues("rho", rho, d*d); err != nil {
		return ComplexZero[T](), err
	}
	sum := ComplexZero[T]()
	for i := 0; i < d; i++ {
		for j := 0; j < d; j++ {
			sum = sum.Add(op[i*d+j].Mul(rho[j*d+i]))
		}
	}
	return sum, nil
}

// TraceOf computes sum_i a_ii in a's units, retaining imaginary diagonal parts.
// InvalidInputError checks d then exactly d*d finite a entries.
func TraceOf[T Float](d int, a []Complex[T]) (Complex[T], error) {
	if err := checkObservationDimension(d); err != nil {
		return ComplexZero[T](), err
	}
	if err := checkValues("a", a, d*d); err != nil {
		return ComplexZero[T](), err
	}
	sum := ComplexZero[T]()
	for i := 0; i < d; i++ {
		sum = sum.Add(a[i*d+i])
	}
	return sum, nil
}

// HermiticityDefect computes max_ij |a_ij-conj(a_ji)| in a's units.
// InvalidInputError checks d then exactly d*d finite a entries.
func HermiticityDefect[T Float](d int, a []Complex[T]) (T, error) {
	if err := checkObservationDimension(d); err != nil {
		return 0, err
	}
	if err := checkValues("a", a, d*d); err != nil {
		return 0, err
	}
	var defect T
	for i := 0; i < d; i++ {
		for j := 0; j < d; j++ {
			defect = fmax(defect, a[i*d+j].Sub(a[j*d+i].Conj()).Abs())
		}
	}
	return defect, nil
}

// PurityOf computes re Tr(rho rho), dimensionless for a dimensionless state.
// InvalidInputError checks d then exactly d*d finite rho entries; positivity and Hermiticity are unchecked.
func PurityOf[T Float](d int, rho []Complex[T]) (T, error) {
	if err := checkObservationDimension(d); err != nil {
		return 0, err
	}
	if err := checkValues("rho", rho, d*d); err != nil {
		return 0, err
	}
	sum := ComplexZero[T]()
	for i := 0; i < d; i++ {
		for j := 0; j < d; j++ {
			sum = sum.Add(rho[i*d+j].Mul(rho[j*d+i]))
		}
	}
	return sum.Re, nil
}

func checkObservationDimension(d int) error {
	return check("d", "is outside its range", d >= 1 && d <= maxDim)
}

func noSpectrum() error { return &NoValueError{Reason: "spectral overflow or nonconvergence"} }

// HermitianEigenvalues computes ascending eigenvalues of a in a's units using cyclic Jacobi.
// InvalidInputError checks d, C7 Hermitian a, out (d), then work (d*d); NoValueError reports overflow or nonconvergence.
// The C7 lower triangle is used and output and workspace tails are untouched.
func HermitianEigenvalues[T Float](d int, a []Complex[T], out []T, work []Complex[T]) error {
	if err := checkObservationDimension(d); err != nil {
		return err
	}
	if err := checkHermitian("a", d, a); err != nil {
		return err
	}
	if err := checkRoom("out", len(out), d); err != nil {
		return err
	}
	if err := checkRoom("work", len(work), d*d); err != nil {
		return err
	}
	copyHermitian(d, a, work)
	if err := observeJacobi(d, work, nil); err != nil {
		return err
	}
	for i := 0; i < d; i++ {
		out[i] = work[i*d+i].Re
	}
	sortSpectrum(d, out, nil)
	return nil
}

func copyHermitian[T Float](d int, a, out []Complex[T]) {
	for i := 0; i < d*d; i++ {
		out[i] = hermAt(a, d, i/d, i%d)
	}
}

func sortSpectrum[T Float](d int, values []T, vectors []Complex[T]) {
	for i := 1; i < d; i++ {
		for j := i; j > 0 && values[j] < values[j-1]; j-- {
			values[j], values[j-1] = values[j-1], values[j]
			if vectors != nil {
				for k := 0; k < d; k++ {
					vectors[k*d+j], vectors[k*d+j-1] = vectors[k*d+j-1], vectors[k*d+j]
				}
			}
		}
	}
}

func observeJacobi[T Float](d int, a, vectors []Complex[T]) error {
	if vectors != nil {
		for i := 0; i < d*d; i++ {
			vectors[i] = ComplexReal(choose(i/d == i%d, T(1), T(0)))
		}
	}
	scale := choose(is32[T](), T(0x1p-126), T(0x1p-1022))
	for _, z := range a[:d*d] {
		scale = fmax(scale, z.MaxPart())
	}
	var norm T
	for i := 0; i < d*d; i++ {
		a[i] = a[i].DivReal(scale)
		norm = hypot(norm, a[i].Abs())
	}
	for sweep := 0; sweep <= 64; sweep++ {
		var off T
		for i := 0; i < d*d; i++ {
			if i/d != i%d {
				off = hypot(off, a[i].Abs())
			}
		}
		if off <= T(epsilon[T]()*norm) {
			for i := 0; i < d; i++ {
				v := a[i*d+i].Re * scale
				if !isFinite(v) {
					return noSpectrum()
				}
				a[i*d+i] = ComplexReal(v)
			}
			return nil
		}
		if sweep == 64 {
			break
		}
		for p := 0; p < d; p++ {
			for q := p + 1; q < d; q++ {
				observeRotate(d, a, vectors, p, q)
			}
		}
	}
	return noSpectrum()
}

func observeRotate[T Float](d int, a, vectors []Complex[T], p, q int) {
	apq := a[p*d+q]
	b := apq.Abs()
	if b <= 0 {
		return
	}
	phase := apq.DivReal(b)
	app, aqq := a[p*d+p].Re, a[q*d+q].Re
	delta := (aqq - app) * T(.5)
	t := b / (abs(delta) + hypot(delta, b))
	if delta < 0 {
		t = -t
	}
	c := 1 / hypot(T(1), t)
	s := t * c
	if vectors != nil {
		for k := 0; k < d; k++ {
			x, y := vectors[k*d+p], vectors[k*d+q]
			vectors[k*d+p] = x.Scale(c).Sub(y.Mul(phase.Conj()).Scale(s))
			vectors[k*d+q] = x.Mul(phase).Scale(s).Add(y.Scale(c))
		}
	}
	for k := 0; k < d; k++ {
		if k == p || k == q {
			continue
		}
		x, y := a[k*d+p], a[k*d+q]
		u, v := x.Scale(c).Sub(y.Mul(phase.Conj()).Scale(s)), x.Mul(phase).Scale(s).Add(y.Scale(c))
		a[k*d+p], a[p*d+k] = u, u.Conj()
		a[k*d+q], a[q*d+k] = v, v.Conj()
	}
	a[p*d+p] = ComplexReal(app - T(t*b))
	a[q*d+q] = ComplexReal(aqq + T(t*b))
	a[p*d+q], a[q*d+p] = ComplexZero[T](), ComplexZero[T]()
}

// VonNeumannEntropy computes -sum(v ln v) for positive eigenvalues, in nats for normalized rho.
// InvalidInputError checks d, C7 Hermitian rho, then work (d*d+d); NoValueError reports spectral or result overflow.
// Positivity and unit trace are unchecked; workspace tails are untouched.
func VonNeumannEntropy[T Float](d int, rho, work []Complex[T]) (T, error) {
	if err := checkObservationDimension(d); err != nil {
		return 0, err
	}
	if err := checkHermitian("rho", d, rho); err != nil {
		return 0, err
	}
	if err := checkRoom("work", len(work), d*d+d); err != nil {
		return 0, err
	}
	var out [maxDim]T
	if err := HermitianEigenvalues(d, rho, out[:], work); err != nil {
		return 0, err
	}
	var sum T
	for _, v := range out {
		if v > 0 {
			sum -= T(v * ln(v))
		}
	}
	if !isFinite(sum) {
		return 0, noSpectrum()
	}
	return sum, nil
}

// TraceDistance computes half the absolute eigenvalue sum of rho-sigma, dimensionless for density states.
// InvalidInputError checks d, C7 Hermitian rho, sigma, then work (d*d+d); NoValueError reports overflow or nonconvergence.
// Workspace tails are untouched; positivity and unit trace are unchecked.
func TraceDistance[T Float](d int, rho, sigma, work []Complex[T]) (T, error) {
	if err := checkObservationDimension(d); err != nil {
		return 0, err
	}
	if err := checkHermitian("rho", d, rho); err != nil {
		return 0, err
	}
	if err := checkHermitian("sigma", d, sigma); err != nil {
		return 0, err
	}
	if err := checkRoom("work", len(work), d*d+d); err != nil {
		return 0, err
	}
	for i := 0; i < d*d; i++ {
		work[i] = hermAt(rho, d, i/d, i%d).Sub(hermAt(sigma, d, i/d, i%d))
		if !work[i].IsFinite() {
			return 0, noSpectrum()
		}
	}
	if err := observeJacobi(d, work, nil); err != nil {
		return 0, err
	}
	var sum T
	for i := 0; i < d; i++ {
		sum += T(abs(work[i*d+i].Re) * T(.5))
	}
	if !isFinite(sum) {
		return 0, noSpectrum()
	}
	return sum, nil
}

// HermitianEigensystem computes ascending eigenvalues in a's units and dimensionless orthonormal vector columns.
// InvalidInputError checks d, C7 Hermitian a, values (d), vectors (d*d), then work (d*d).
// NoValueError reports overflow or nonconvergence; C7 lower triangles are used and all tails are untouched.
func HermitianEigensystem[T Float](d int, a []Complex[T], values []T, vectors, work []Complex[T]) error {
	if err := checkObservationDimension(d); err != nil {
		return err
	}
	if err := checkHermitian("a", d, a); err != nil {
		return err
	}
	if err := checkRoom("values", len(values), d); err != nil {
		return err
	}
	if err := checkRoom("vectors", len(vectors), d*d); err != nil {
		return err
	}
	if err := checkRoom("work", len(work), d*d); err != nil {
		return err
	}
	copyHermitian(d, a, work)
	if err := observeJacobi(d, work, vectors); err != nil {
		return err
	}
	for i := 0; i < d; i++ {
		values[i] = work[i*d+i].Re
	}
	sortSpectrum(d, values, vectors)
	return nil
}

// StateFidelity computes (Tr sqrt(sqrt(rho) sigma sqrt(rho)))^2, dimensionless for density states.
// InvalidInputError checks d, C7 Hermitian rho, sigma, then work (4*d*d); NoValueError reports overflow or nonconvergence.
// Negative eigenvalues are clamped before roots; positivity and trace are unchecked. Workspace tails are untouched.
func StateFidelity[T Float](d int, rho, sigma, work []Complex[T]) (T, error) {
	if err := checkObservationDimension(d); err != nil {
		return 0, err
	}
	if err := checkHermitian("rho", d, rho); err != nil {
		return 0, err
	}
	if err := checkHermitian("sigma", d, sigma); err != nil {
		return 0, err
	}
	n := d * d
	if err := checkRoom("work", len(work), 4*n); err != nil {
		return 0, err
	}
	v, r, temp, a := work[:n], work[n:2*n], work[2*n:3*n], work[3*n:4*n]
	var values [maxDim]T
	if err := HermitianEigensystem(d, rho, values[:], v, a); err != nil {
		return 0, err
	}
	for index := range r {
		i, j := index/d, index%d
		sum := ComplexZero[T]()
		for k := 0; k < d; k++ {
			sum = sum.Add(v[i*d+k].Mul(v[j*d+k].Conj()).Scale(sqrt(fmax(values[k], 0))))
		}
		r[index] = sum
	}
	for index := range temp {
		i, j := index/d, index%d
		sum := ComplexZero[T]()
		for k := 0; k < d; k++ {
			sum = sum.Add(r[i*d+k].Mul(hermAt(sigma, d, k, j)))
		}
		temp[index] = sum
	}
	if err := fidelityProduct(d, temp, r, a); err != nil {
		return 0, err
	}
	if err := observeJacobi(d, a, nil); err != nil {
		return 0, err
	}
	var sum T
	for i := 0; i < d; i++ {
		sum += sqrt(fmax(a[i*d+i].Re, 0))
	}
	f := sum * sum
	if !isFinite(f) {
		return 0, noSpectrum()
	}
	return f, nil
}

func fidelityProduct[T Float](d int, temp, r, a []Complex[T]) error {
	for i := 0; i < d; i++ {
		for j := 0; j <= i; j++ {
			sum := ComplexZero[T]()
			for k := 0; k < d; k++ {
				sum = sum.Add(temp[i*d+k].Mul(r[k*d+j]))
			}
			if !sum.IsFinite() {
				return noSpectrum()
			}
			if i == j {
				sum = ComplexReal(sum.Re)
			}
			a[i*d+j], a[j*d+i] = sum, sum.Conj()
		}
	}
	return nil
}
