package lindblad

// EvolveAdaptive approximates rho(t)=exp(S*t)rho0 with Dormand-Prince 5(4),
// returning accepted steps; t uses inverse H/rate units, tol is unitless.
// InvalidInputError checks finite rho0[d*d], nonnegative finite t, finite tol in
// [64 eps,1/16], out>=d*d, work>=12*d*d. NoValueError: 100000 attempts. Tails survive.
func EvolveAdaptive[T Float](model *Model[T], rho0 []Complex[T], t, tol T, out, work []Complex[T]) (int, error) {
	dd := model.d * model.d
	if err := firstError(checkValues("rho0", rho0, dd), checkNonneg("t", t)); err != nil {
		return 0, err
	}
	if !isFinite(tol) || tol < T(64)*epsilon[T]() || tol > T(1.0/16) {
		return 0, invalid("tol", "must be finite and in [64 eps, 1/16]")
	}
	if err := firstError(checkRoom("out", len(out), dd), checkRoom("work", len(work), 12*dd)); err != nil {
		return 0, err
	}
	y := out[:dd]
	copy(y, rho0)
	h, tau, accepted := t/T(64), T(0), 0
	for attempts := 0; tau < t; attempts++ {
		if attempts == 100000 {
			return 0, &NoValueError{Reason: "the step limit was reached"}
		}
		if tau+h <= tau {
			return 0, &NoValueError{Reason: "the step cannot advance time"}
		}
		last := h >= t-tau
		if last {
			h = t - tau
		}
		estimate := trialStep(model, y, h, work)
		scale := T(1)
		for _, z := range y {
			scale = fmax(scale, z.Abs())
		}
		r := estimate / T(tol*scale)
		if r <= T(1) {
			copy(y, work[8*dd:9*dd])
			tau = choose(last, t, tau+h)
			if err := checkResult(y); err != nil {
				return 0, err
			}
			accepted++
		}
		h *= choose(r <= 0, T(5), fmin(T(5), fmax(T(1.0/5), T(T(9.0/10)*powf(r, T(-1.0/5))))))
	}
	return accepted, nil
}

func trialStep[T Float](model *Model[T], y []Complex[T], h T, work []Complex[T]) T {
	dd := len(y)
	ks, stage, y5, errs, rw := work[:7*dd], work[7*dd:8*dd], work[8*dd:9*dd], work[9*dd:10*dd], work[10*dd:12*dd]
	rhsInto(model, y, ks[:dd], rw)
	// Fractions round first to binary64, then to T, matching Rust from_f64.
	tableau := [...][]float64{
		{1.0 / 5},
		{3.0 / 40, 9.0 / 40},
		{44.0 / 45, -56.0 / 15, 32.0 / 9},
		{19372.0 / 6561, -25360.0 / 2187, 64448.0 / 6561, -212.0 / 729},
		{9017.0 / 3168, -355.0 / 33, 46732.0 / 5247, 49.0 / 176, -5103.0 / 18656},
		{35.0 / 384, 0, 500.0 / 1113, 125.0 / 192, -2187.0 / 6784, 11.0 / 84},
	}
	for s, coefficients := range tableau {
		for i := range dd {
			sum := ComplexZero[T]()
			for j, a := range coefficients {
				sum = sum.Add(ks[j*dd+i].Scale(T(a)))
			}
			stage[i] = y[i].Add(sum.Scale(h))
		}
		rhsInto(model, stage, ks[(s+1)*dd:(s+2)*dd], rw)
	}
	copy(y5, stage)
	weights := [...]float64{71.0 / 57600, 0, -71.0 / 16695, 71.0 / 1920, -17253.0 / 339200, 22.0 / 525, -1.0 / 40}
	norm := T(0)
	for i := range dd {
		sum := ComplexZero[T]()
		for j, e := range weights {
			sum = sum.Add(ks[j*dd+i].Scale(T(e)))
		}
		value := sum.Scale(h)
		errs[i] = value
		norm = fmax(norm, value.Abs())
	}
	return norm
}
