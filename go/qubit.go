package lindblad

func writeQubit[T Float](out []Complex[T], ground T, coherence Complex[T], excited T) {
	set(out, 0, ComplexReal(ground))
	set(out, 1, coherence.Conj())
	set(out, 2, coherence)
	set(out, 3, ComplexReal(excited))
}

func hermitianAt[T Float](rho []Complex[T], i, j int) Complex[T] { return hermAt(rho, 2, i, j) }

// QubitRelaxation writes the row-major 2x2 state in the basis (|g>,|e>) after relaxation and dephasing for time t >= 0.
// gamma1 and gammaPhi are non-negative rates, omega an angular frequency, in inverse time units (hbar=1); coherence decays at gamma1/2+gammaPhi.
// InvalidInputError names gamma1, gammaPhi, omega, rho0 (not a finite Hermitian 2x2 matrix), t (negative), then out (shorter than 4), in that order.
func QubitRelaxation[T Float](gamma1, gammaPhi, omega T, rho0 []Complex[T], t T, out []Complex[T]) error {
	if err := qubitChecks(gamma1, gammaPhi, omega, rho0, t, out); err != nil {
		return err
	}
	x := T(gamma1 * t)
	decay, remain := exp(-x), -expM1(-x)
	envelope := exp(-T(T(gamma1/2+gammaPhi) * t))
	phase := T(omega * t)
	rotation := NewComplex(cos(phase), -sin(phase))
	ground0, excited0 := hermitianAt(rho0, 0, 0).Re, hermitianAt(rho0, 1, 1).Re
	writeQubit(out, ground0+T(excited0*remain), hermitianAt(rho0, 1, 0).Mul(rotation).Scale(envelope), T(excited0*decay))
	return checkResult(out[:4])
}

func qubitChecks[T Float](gamma1, gammaPhi, omega T, rho0 []Complex[T], t T, out []Complex[T]) error {
	return firstError(checkNonneg("gamma1", gamma1), checkNonneg("gamma_phi", gammaPhi), checkFinite("omega", omega),
		checkHermitian("rho0", 2, rho0), checkNonneg("t", t), checkRoom("out", len(out), 4))
}

// DrivenQubitSteadyState writes the row-major 2x2 steady state of a driven damped qubit (optical Bloch equations) in the basis (|g>,|e>).
// omegaRabi and detuning are angular frequencies, gamma1 > 0 and gammaPhi >= 0 rates, all in one inverse time unit (hbar=1).
// InvalidInputError names omega_rabi, detuning, gamma1 (not finite, negative or zero), gamma_phi, then out (shorter than 4), in that order.
func DrivenQubitSteadyState[T Float](omegaRabi, detuning, gamma1, gammaPhi T, out []Complex[T]) error {
	if err := firstError(checkFinite("omega_rabi", omegaRabi), checkFinite("detuning", detuning), checkNonneg("gamma1", gamma1)); err != nil {
		return err
	}
	if gamma1 <= 0 {
		return invalid("gamma1", "must be positive")
	}
	if err := firstError(checkNonneg("gamma_phi", gammaPhi), checkRoom("out", len(out), 4)); err != nil {
		return err
	}
	e := exponent(fmax(fmax(fmax(abs(omegaRabi), abs(detuning)), gamma1), gammaPhi))
	drive, delta := scalePow2(omegaRabi, -e), scalePow2(detuning, -e)
	decay, dephasing := scalePow2(gamma1, -e), scalePow2(gammaPhi, -e)
	gamma2 := decay/2 + dephasing
	quad := T(gamma2*gamma2) + T(delta*delta)
	weight := T(T(drive*drive) * gamma2)
	decayQuad := T(decay * quad)
	den := T(decayQuad+weight) * 2
	driveDecay := T(drive * decay)
	coherence := NewComplex(-(T(driveDecay*delta) / den), -(T(driveDecay*gamma2) / den))
	writeQubit(out, (T(decayQuad*2)+weight)/den, coherence, weight/den)
	return checkResult(out[:4])
}

// QubitThermalRelaxation writes the 2x2 state after relaxation toward a thermal bath, with down/up rates gamma1*(nbar+1) and gamma1*nbar; the real trace of rho0 is kept.
// Rates are inverse time units, nbar is dimensionless, omega an angular frequency, t >= 0 a time (hbar=1).
// InvalidInputError names gamma1, nbar, gamma_phi, omega, rho0, t, then out (shorter than 4), in that order; NoValueError reports a non-finite rate or result.
func QubitThermalRelaxation[T Float](gamma1, nbar, gammaPhi, omega T, rho0 []Complex[T], t T, out []Complex[T]) error {
	if err := firstError(checkNonneg("gamma1", gamma1), checkNonneg("nbar", nbar)); err != nil {
		return err
	}
	if err := qubitChecks(gamma1, gammaPhi, omega, rho0, t, out); err != nil {
		return err
	}
	factor := T(2*nbar) + 1
	rate := T(gamma1 * factor)
	q := nbar / factor
	decay, remain := exp(-T(rate*t)), -expM1(-T(rate*t))
	ground0, excited0 := hermitianAt(rho0, 0, 0).Re, hermitianAt(rho0, 1, 1).Re
	trace := ground0 + excited0
	ground := T(ground0*decay) + T(T(trace*(1-q))*remain)
	excited := T(excited0*decay) + T(T(trace*q)*remain)
	rotation := NewComplex(cos(T(omega*t)), -sin(T(omega*t)))
	envelope := exp(-T(T(rate/2+gammaPhi) * t))
	coherence := hermitianAt(rho0, 1, 0).Mul(rotation).Scale(envelope)
	if !isFinite(rate) || !isFinite(ground) || !isFinite(excited) || !coherence.IsFinite() {
		return &NoValueError{Reason: "thermal evolution is not finite"}
	}
	writeQubit(out, ground, coherence, excited)
	return nil
}

// BlochVector writes (2 Re rho10, 2 Im rho10, rho11-rho00), dimensionless, into out[:3]; it reads the lower triangle and real diagonal.
// InvalidInputError names rho (not a finite Hermitian 2x2 matrix), then out (shorter than 3).
func BlochVector[T Float](rho []Complex[T], out []T) error {
	if err := firstError(checkHermitian("rho", 2, rho), checkRoom("out", len(out), 3)); err != nil {
		return err
	}
	c := hermitianAt(rho, 1, 0)
	set(out, 0, 2*c.Re)
	set(out, 1, 2*c.Im)
	set(out, 2, hermitianAt(rho, 1, 1).Re-hermitianAt(rho, 0, 0).Re)
	return nil
}

// BlochState writes the trace-one 2x2 state with Bloch coordinates (x, y, z), dimensionless, with sigma_z = diag(-1, 1).
// InvalidInputError names x, y, z (not finite), then out (shorter than 4), in that order.
func BlochState[T Float](x, y, z T, out []Complex[T]) error {
	if err := firstError(checkFinite("x", x), checkFinite("y", y), checkFinite("z", z), checkRoom("out", len(out), 4)); err != nil {
		return err
	}
	writeQubit(out, (1-z)*0.5, NewComplex(x*0.5, y*0.5), (1+z)*0.5)
	return nil
}
