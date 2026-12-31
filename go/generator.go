package lindblad

// RHS writes -i[H,rho]+sum gamma(L rho L†-{L†L,rho}/2).
// Units: rho/time, hbar=1. InvalidInputError checks finite rho[d*d], out>=d*d, work>=2*d*d.
func RHS[T Float](model *Model[T], rho, out, work []Complex[T]) error {
	dd := model.d * model.d
	if err := firstError(checkValues("rho", rho, dd), checkRoom("out", len(out), dd), checkRoom("work", len(work), 2*dd)); err != nil {
		return err
	}
	rhsInto(model, rho, out, work)
	return checkResult(out[:dd])
}

// Liouvillian writes S with vec(L(rho))=S vec(rho), using row-major vec.
// Units: 1/time. InvalidInputError checks out>=d^4, then work>=d*d; tails survive.
func Liouvillian[T Float](model *Model[T], out, work []Complex[T]) error {
	d, n := model.d, model.d*model.d
	if err := firstError(checkRoom("out", len(out), n*n), checkRoom("work", len(work), n)); err != nil {
		return err
	}
	for ij := range d * d {
		i, j := ij/d, ij%d
		for kl := range d * d {
			k, l := kl/d, kl%d
			v := choose(j == l, hermAt(model.h, d, i, k), ComplexZero[T]()).Sub(choose(i == k, hermAt(model.h, d, l, j), ComplexZero[T]()))
			out[(i*d+j)*n+k*d+l] = v.MulNegI()
		}
	}
	for m, g := range model.rates {
		lm := model.Jump(m)
		for ij := range d * d {
			i, j := ij/d, ij%d
			work[i*d+j] = daggerProduct(lm, d, i, j)
		}
		liouvillianJump(d, lm, g, out, work)
	}
	return checkResult(out[:n*n])
}

func liouvillianJump[T Float](d int, lm []Complex[T], g T, out, work []Complex[T]) {
	for ij := range d * d {
		i, j := ij/d, ij%d
		for kl := range d * d {
			k, l := kl/d, kl%d
			b := choose(j == l, work[i*d+k], ComplexZero[T]()).Add(choose(i == k, work[l*d+j], ComplexZero[T]()))
			a := lm[i*d+k].Mul(lm[j*d+l].Conj())
			at := (i*d+j)*d*d + k*d + l
			out[at] = out[at].Add(a.Sub(b.Scale(T(.5))).Scale(g))
		}
	}
}

// EffectiveHamiltonian writes H_eff=H-(i/2)sum gamma L†L, in inverse time units.
// InvalidInputError names out when it has fewer than d*d entries.
func EffectiveHamiltonian[T Float](model *Model[T], out []Complex[T]) error {
	d := model.d
	if err := checkRoom("out", len(out), d*d); err != nil {
		return err
	}
	for ij := range d * d {
		i, j := ij/d, ij%d
		acc := ComplexZero[T]()
		for m, g := range model.rates {
			acc = acc.Add(daggerProduct(model.Jump(m), d, i, j).Scale(g))
		}
		out[i*d+j] = hermAt(model.h, d, i, j).Add(acc.Scale(T(.5)).MulNegI())
	}
	return checkResult(out[:d*d])
}

func daggerProduct[T Float](l []Complex[T], d, i, j int) Complex[T] {
	s := ComplexZero[T]()
	for k := range d {
		s = s.Add(l[k*d+i].Conj().Mul(l[k*d+j]))
	}
	return s
}

func rhsInto[T Float](model *Model[T], rho, out, work []Complex[T]) {
	d, dd := model.d, model.d*model.d
	for ij := range d * d {
		i, j := ij/d, ij%d
		left, right := ComplexZero[T](), ComplexZero[T]()
		for k := range d {
			left = left.Add(hermAt(model.h, d, i, k).Mul(rho[k*d+j]))
		}
		for k := range d {
			right = right.Add(rho[i*d+k].Mul(hermAt(model.h, d, k, j)))
		}
		out[i*d+j] = left.Sub(right).MulNegI()
	}
	p, n := work[:dd], work[dd:2*dd]
	for m, g := range model.rates {
		l := model.Jump(m)
		product(d, l, rho, p)
		for ij := range d * d {
			i, j := ij/d, ij%d
			n[i*d+j] = daggerProduct(l, d, i, j)
		}
		rhsJump(d, l, g, rho, out, p, n)
	}
}

func rhsJump[T Float](d int, l []Complex[T], g T, rho, out, p, n []Complex[T]) {
	for ij := range d * d {
		i, j := ij/d, ij%d
		a, b := ComplexZero[T](), ComplexZero[T]()
		for k := range d {
			a = a.Add(p[i*d+k].Mul(l[j*d+k].Conj()))
		}
		for k := range d {
			b = b.Add(n[i*d+k].Mul(rho[k*d+j]))
		}
		for k := range d {
			b = b.Add(rho[i*d+k].Mul(n[k*d+j]))
		}
		out[i*d+j] = out[i*d+j].Add(a.Sub(b.Scale(T(.5))).Scale(g))
	}
}

func firstError(errs ...error) error {
	for _, err := range errs {
		if err != nil {
			return err
		}
	}
	return nil
}

// checkResult rejects NaN caused by arithmetic on otherwise valid finite inputs.
func checkResult[T Float](out []Complex[T]) error {
    for _, z := range out {
        if isNaN(z.Re) || isNaN(z.Im) { return &NoValueError{Reason: "the computed matrix contains NaN"} }
    }
    return nil
}
