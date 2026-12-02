package lindblad

import "math"

// Abs, comparisons, conversions, Frexp and Ldexp give exact libm bits when
// representable; Sqrt is correctly rounded (float32 converts the float64 result).
// Other math wrappers use algorithms other than Rust libm, evaluating float32
// inputs in float64 before rounding; agreement is within fixture tolerances,
// rather than a promise of bit identity for transcendental functions or hypot.
func is32[T Float]() bool { return T(1)+T(0x1p-24) == T(1) }

func epsilon[T Float]() T {
	if is32[T]() {
		return T(0x1p-23)
	}
	return T(0x1p-52)
}
func fromF64[T Float](v float64) T { return T(v) }
func fromU32[T Float](v uint32) T  { return fromF64[T](float64(v)) }
func fromUsize[T Float](v uint) T {
	if v > math.MaxUint32 {
		return T(math.Inf(1))
	}
	return fromU32[T](uint32(v))
}
func toF64[T Float](x T) float64 { return float64(x) }
func fmin[T Float](x, y T) T {
	if x < y {
		return x
	}
	return y
}

func fmax[T Float](x, y T) T {
	if x > y {
		return x
	}
	return y
}
func isNaN[T Float](x T) bool    { return math.IsNaN(float64(x)) }
func isFinite[T Float](x T) bool { return !isNaN(x) && !math.IsInf(float64(x), 0) }
func abs[T Float](x T) T         { return T(math.Abs(float64(x))) }
func sqrt[T Float](x T) T        { return T(math.Sqrt(float64(x))) }
func hypot[T Float](x, y T) T    { return T(math.Hypot(float64(x), float64(y))) }
func exp[T Float](x T) T         { return T(math.Exp(float64(x))) }

//nolint:revive // Match the required Rust Float method name.
func exp_m1[T Float](x T) T             { return T(math.Expm1(float64(x))) }
func sin[T Float](x T) T                { return T(math.Sin(float64(x))) }
func cos[T Float](x T) T                { return T(math.Cos(float64(x))) }
func ln[T Float](x T) T                 { return T(math.Log(float64(x))) }
func log2[T Float](x T) T               { return T(math.Log2(float64(x))) }
func powf[T Float](x, y T) T            { return T(math.Pow(float64(x), float64(y))) }
func exponent[T Float](x T) int         { _, e := math.Frexp(float64(x)); return e }
func scalePow2[T Float](x T, n int) T   { return T(math.Ldexp(float64(x), n)) }
func invalid(name, reason string) error { return &InvalidInputError{Name: name, Reason: reason} }
func checkRange(name string, v, lo, hi int) error {
	if v < lo || v > hi {
		return invalid(name, "is outside its range")
	}
	return nil
}

func checkValues[T Float](name string, values []Complex[T], n int) error {
	if len(values) != n {
		return invalid(name, "has the wrong length")
	}
	for _, z := range values {
		if !z.IsFinite() {
			return invalid(name, "each entry must be finite")
		}
	}
	return nil
}

func checkHermitian[T Float](name string, d int, a []Complex[T]) error {
	if err := checkValues(name, a, d*d); err != nil {
		return err
	}
	var m T
	for _, z := range a {
		m = fmax(m, z.MaxPart())
	}
	tol := T(T(64)*epsilon[T]()) * m
	for i := range d {
		if abs(get(a, i*d+i).Im) > tol {
			return invalid(name, "must be Hermitian (the diagonal is not real)")
		}
		for j := 0; j < i; j++ {
			if get(a, i*d+j).Sub(get(a, j*d+i).Conj()).MaxPart() > tol {
				return invalid(name, "must be Hermitian")
			}
		}
	}
	return nil
}

func checkFinite[T Float](name string, x T) error {
	if !isFinite(x) {
		return invalid(name, "must be finite")
	}
	return nil
}

func checkNonneg[T Float](name string, x T) error {
	if err := checkFinite(name, x); err != nil {
		return err
	}
	if x < 0 {
		return invalid(name, "must not be negative")
	}
	return nil
}

func checkRoom(name string, n, need int) error {
	if n < need {
		return invalid(name, "is too short")
	}
	return nil
}
