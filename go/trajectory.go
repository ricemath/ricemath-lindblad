package lindblad

// NoJumpEvolve writes the unnormalized phi = exp(-i H_eff t) psi in out[:d] and returns |phi|^2; t is in time units (hbar=1), and a zero ket is accepted.
// InvalidInputError names psi (not d finite entries), t (not finite or negative), out (shorter than d), then work (shorter than 4 d*d); NoValueError reports a nonfinite norm of t*(-i H_eff) or a nonfinite exponential.
func NoJumpEvolve[T Float](model *Model[T], psi []Complex[T], t T, out, work []Complex[T]) (T, error) {
	d := model.d
	if err := firstError(checkValues("psi", psi, d), checkNonneg("t", t), checkRoom("out", len(out), d), checkRoom("work", len(work), 4*d*d)); err != nil {
		return 0, err
	}
	if err := trajGenerator(model, work); err != nil {
		return 0, err
	}
	return trajEvolve(d, psi, t, out, work)
}

// JumpTrajectory writes the normalized state at time t of one quantum jump trajectory in out[:d] and returns the jump count; each waiting time consumes one uniform number and each jump one more, all dimensionless in (0, 1).
// InvalidInputError names psi0 (not d finite entries), t (not finite or negative), uniforms (not finite or outside (0, 1)), out (shorter than d), then work (shorter than 5 d*d); NoValueError reports a zero ket, exhausted uniforms, zero jump weights, 4096 jumps or a failed exponential.
func JumpTrajectory[T Float](model *Model[T], psi0 []Complex[T], t T, uniforms []T, out, work []Complex[T]) (int, error) {
	d := model.d
	if err := firstError(checkValues("psi0", psi0, d), checkNonneg("t", t), checkUniforms(uniforms), checkRoom("out", len(out), d), checkRoom("work", len(work), 5*d*d)); err != nil {
		return 0, err
	}
	core, phi := work[:4*d*d], work[4*d*d:]
	if err := trajGenerator(model, core); err != nil {
		return 0, err
	}
	if err := trajNormalize(d, psi0, out); err != nil {
		return 0, err
	}
	var tau T
	for jumps := 0; ; jumps++ {
		r, rest, err := nextUniform(uniforms)
		if err != nil {
			return 0, err
		}
		rem := t - tau
		q, err := trajEvolve(d, out, rem, phi, core)
		if err != nil {
			return 0, err
		}
		if q > r {
			return jumps, trajNormalize(d, phi, out)
		}
		hi, err := waitingTime(d, out, rem, r, phi, core)
		if err != nil {
			return 0, err
		}
		if normErr := trajNormalize(d, phi, out); normErr != nil {
			return 0, normErr
		}
		tau += hi
		if uniforms, err = applyChosenJump(model, out, rest); err != nil {
			return 0, err
		}
		if jumps+1 == 4096 {
			return 0, &NoValueError{Reason: "jump limit"}
		}
	}
}

// applyChosenJump picks channel k from the next uniform and replaces y by the normalized L_k y; it returns the unused uniforms.
func applyChosenJump[T Float](model *Model[T], y []Complex[T], uniforms []T) ([]T, error) {
	var v [maxDim]Complex[T]
	var total T
	for k := range model.JumpCount() {
		total += jumpWeight(model, k, y, v[:])
	}
	r2, rest, err := nextUniform(uniforms)
	if err != nil {
		return nil, err
	}
	target := r2 * total
	var partial T
	chosen := -1
	for k := range model.JumpCount() {
		p := jumpWeight(model, k, y, v[:])
		if p > 0 {
			chosen = k
		}
		partial += p
		if partial > target {
			chosen = k
			break
		}
	}
	if chosen < 0 {
		return nil, &NoValueError{Reason: "zero jump weights"}
	}
	d := model.d
	multiplyInto(d, model.Jump(chosen), y, v[:])
	return rest, trajNormalize(d, v[:], y)
}

func checkUniforms[T Float](uniforms []T) error {
	for _, u := range uniforms {
		if !isFinite(u) || u <= 0 || u >= 1 {
			return invalid("uniforms", "must be finite and strictly between 0 and 1")
		}
	}
	return nil
}

func nextUniform[T Float](uniforms []T) (sample T, rest []T, err error) {
	if len(uniforms) == 0 {
		return 0, nil, &NoValueError{Reason: "uniforms exhausted"}
	}
	return uniforms[0], uniforms[1:], nil
}

func trajGenerator[T Float](model *Model[T], work []Complex[T]) error {
	g := work[:model.d*model.d]
	if err := EffectiveHamiltonian(model, g); err != nil {
		return err
	}
	for i, z := range g {
		g[i] = z.MulNegI()
	}
	return nil
}

func trajEvolve[T Float](d int, x []Complex[T], t T, phi, work []Complex[T]) (T, error) {
	g, e, scratch := work[:d*d], work[d*d:2*d*d], work[2*d*d:4*d*d]
	if err := expmInto(d, g, t, e, scratch); err != nil {
		return 0, err
	}
	multiplyInto(d, e, x, phi)
	var sum T
	for i := range d {
		sum += get(phi, i).NormSqr()
	}
	return sum, checkResult(phi[:d])
}

func trajNormalize[T Float](d int, psi, out []Complex[T]) error {
	if _, ok := normalizeInto(d, psi, out); !ok {
		return &NoValueError{Reason: "zero ket"}
	}
	return checkResult(out[:d])
}

func waitingTime[T Float](d int, x []Complex[T], rem, r T, phi, work []Complex[T]) (T, error) {
	var lo T
	hi := rem
	for range 200 {
		if hi-lo <= fromU32[T](4)*epsilon[T]()*rem {
			break
		}
		mid := lo + (hi-lo)/2
		q, err := trajEvolve(d, x, mid, phi, work)
		if err != nil {
			return 0, err
		}
		if q > r {
			lo = mid
		} else {
			hi = mid
		}
	}
	_, err := trajEvolve(d, x, hi, phi, work)
	return hi, err
}

func jumpWeight[T Float](model *Model[T], k int, x, v []Complex[T]) T {
	multiplyInto(model.d, model.Jump(k), x, v)
	var sum T
	for i := range model.d {
		sum += get(v, i).NormSqr()
	}
	return sum * model.Rate(k)
}
