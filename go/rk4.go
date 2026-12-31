package lindblad

// EvolveRk4 writes the classical RK4 approximation of rho(t) after steps equal steps h = t/steps of d rho/dt = L(rho), row-major, in out[:d*d]; t uses inverse units of the model (hbar=1) and may be negative.
// InvalidInputError names rho0 (not d*d finite entries), t (not finite), steps (outside 1..1048576), out (shorter than d*d), then work (shorter than 5 d*d); t = 0 copies rho0 exactly.
func EvolveRk4[T Float](model *Model[T], rho0 []Complex[T], t T, steps int, out, work []Complex[T]) error {
	return rk4With(model, rho0, t, steps, out, work, func(_ T, y, k, w []Complex[T]) {
		rhsInto(model, y, k, w)
	})
}

// EvolveRk4Driven evolves with H(s) = H + cos(omega s) H1 by classical RK4 with stage times n h, n h + h/2, n h + h/2 and n h + h; h1 and omega are in inverse time units, t in time units.
// InvalidInputError names h1 (not d*d finite Hermitian entries), omega (not finite), then the names of EvolveRk4 in its order.
func EvolveRk4Driven[T Float](model *Model[T], h1 []Complex[T], omega T, rho0 []Complex[T], t T, steps int, out, work []Complex[T]) error {
	d := model.d
	if err := firstError(checkHermitian("h1", d, h1), checkFinite("omega", omega)); err != nil {
		return err
	}
	return rk4With(model, rho0, t, steps, out, work, func(time T, y, k, w []Complex[T]) {
		rhsInto(model, y, k, w)
		c := cos(omega * time)
		for i := range d {
			for j := range d {
				left, right := ComplexZero[T](), ComplexZero[T]()
				for l := range d {
					left = left.Add(hermAt(h1, d, i, l).Mul(get(y, l*d+j)))
					right = right.Add(get(y, i*d+l).Mul(hermAt(h1, d, l, j)))
				}
				pos := i*d + j
				set(k, pos, get(k, pos).Add(left.Sub(right).MulNegI().Scale(c)))
			}
		}
	})
}

func rk4With[T Float](model *Model[T], rho0 []Complex[T], t T, steps int, out, work []Complex[T], rhs func(T, []Complex[T], []Complex[T], []Complex[T])) error {
	dd := model.d * model.d
	if err := firstError(checkValues("rho0", rho0, dd), checkFinite("t", t), checkRange("steps", steps, 1, 1048576), checkRoom("out", len(out), dd), checkRoom("work", len(work), 5*dd)); err != nil {
		return err
	}
	y := out[:dd]
	copy(y, rho0)
	if abs(t) <= 0 {
		return nil
	}
	acc, k, s, w := work[:dd], work[dd:2*dd], work[2*dd:3*dd], work[3*dd:5*dd]
	h := t / fromUsize[T](uint(steps))
	h2 := h * T(0.5)
	h6 := h / fromUsize[T](6)
	for n := range steps {
		time := fromUsize[T](uint(n)) * h
		rhs(time, y, k, w)
		copy(acc, k)
		for i := range dd {
			set(s, i, get(y, i).Add(get(k, i).Scale(h2)))
		}
		for _, factor := range [2]T{h2, h} {
			rhs(time+h2, s, k, w)
			for i := range dd {
				v := get(k, i)
				set(acc, i, get(acc, i).Add(v.Add(v)))
				set(s, i, get(y, i).Add(v.Scale(factor)))
			}
		}
		rhs(time+h, s, k, w)
		for i := range dd {
			set(acc, i, get(acc, i).Add(get(k, i)))
			set(y, i, get(y, i).Add(get(acc, i).Scale(h6)))
		}
		if err := checkResult(y); err != nil {
			return err
		}
	}
	return nil
}
