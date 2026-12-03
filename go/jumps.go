package lindblad

// NormalizeKet writes psi/|psi| and returns |psi|, for dimensionless amplitudes.
// InvalidInputError checks d in [1,16], exactly d finite psi entries, then at
// least d out entries. NoValueError reports a zero ket. Scaling avoids squared overflow.
func NormalizeKet[T Float](d int, psi, out []Complex[T]) (T, error) {
	if err := checkRange("d", d, 1, maxDim); err != nil {
		return 0, err
	}
	if err := checkValues("psi", psi, d); err != nil {
		return 0, err
	}
	if err := checkRoom("out", len(out), d); err != nil {
		return 0, err
	}
	norm, ok := normalizeInto(d, psi, out)
	if !ok {
		return 0, &NoValueError{Reason: "zero ket"}
	}
	return norm, nil
}

// JumpProbabilities writes p_k=gamma_k |L_k psi|^2 and returns sum p_k.
// For unit psi the rates have inverse time units. psi is not normalized.
// InvalidInputError checks exactly d finite psi entries, then at least m out
// entries. An empty model returns zero and leaves out untouched.
func JumpProbabilities[T Float](model *Model[T], psi []Complex[T], out []T) (T, error) {
	d := model.d
	if err := checkValues("psi", psi, d); err != nil {
		return 0, err
	}
	if err := checkRoom("out", len(out), model.JumpCount()); err != nil {
		return 0, err
	}
	var v [maxDim]Complex[T]
	var total T
	for k, g := range model.rates {
		multiplyInto(d, model.Jump(k), psi, v[:])
		var squared T
		for i := range d {
			squared += v[i].NormSqr()
		}
		p := squared * g
		out[k] = p
		total += p
	}
	return total, nil
}

// ApplyJump writes the dimensionless unit ket L_which psi/|L_which psi|.
// InvalidInputError checks which in [0,m), exactly d finite psi entries, then
// at least d out entries. NoValueError reports zero jump ket, independent of rate.
func ApplyJump[T Float](model *Model[T], which int, psi, out []Complex[T]) error {
	if which < 0 || which >= model.JumpCount() {
		return invalid("which", "is outside its range")
	}
	d := model.d
	if err := checkValues("psi", psi, d); err != nil {
		return err
	}
	if err := checkRoom("out", len(out), d); err != nil {
		return err
	}
	var v [maxDim]Complex[T]
	multiplyInto(d, model.Jump(which), psi, v[:])
	if _, ok := normalizeInto(d, v[:], out); !ok {
		return &NoValueError{Reason: "zero jump ket"}
	}
	return nil
}

func normalizeInto[T Float](d int, psi, out []Complex[T]) (T, bool) {
	var m T
	for i := range d {
		m = fmax(m, psi[i].MaxPart())
	}
	if m <= 0 {
		return 0, false
	}
	e := exponent(m)
	var squared T
	for i := range d {
		z := psi[i]
		u := NewComplex(scalePow2(z.Re, -e), scalePow2(z.Im, -e))
		out[i] = u
		squared += u.NormSqr()
	}
	r := sqrt(squared)
	for i := range d {
		out[i] = out[i].DivReal(r)
	}
	return scalePow2(r, e), true
}

func multiplyInto[T Float](d int, l, psi, out []Complex[T]) {
	for i := range d {
		v := ComplexZero[T]()
		for j := range d {
			v = v.Add(l[i*d+j].Mul(psi[j]))
		}
		out[i] = v
	}
}
