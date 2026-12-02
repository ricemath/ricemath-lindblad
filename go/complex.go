package lindblad

// Complex is Re + i Im, with the units of its components; arithmetic uses IEEE errors, not error values.
type Complex[T Float] struct{ Re, Im T }

// NewComplex returns re + i im in the supplied units, without validation or errors.
func NewComplex[T Float](re, im T) Complex[T] { return Complex[T]{re, im} }

// ComplexReal returns re + i 0 in re's units, without errors.
func ComplexReal[T Float](re T) Complex[T] { return NewComplex(re, T(0)) }

// ComplexZero returns the additive identity 0, dimensionless, without errors.
func ComplexZero[T Float]() Complex[T] { return ComplexReal(T(0)) }

// ComplexOne returns the multiplicative identity 1, dimensionless, without errors.
func ComplexOne[T Float]() Complex[T] { return ComplexReal(T(1)) }

// Conj returns Re - i Im in the original units, without errors.
func (z Complex[T]) Conj() Complex[T] { return NewComplex(z.Re, -z.Im) }

// NormSqr returns Re^2 + Im^2 in squared units; overflow yields infinity.
func (z Complex[T]) NormSqr() T { return T(z.Re*z.Re) + T(z.Im*z.Im) }

// Abs returns hypot(Re, Im) in the original units, without error values.
func (z Complex[T]) Abs() T { return hypot(z.Re, z.Im) }

// Scale returns (Re*s, Im*s) in product units; IEEE overflow yields infinity.
func (z Complex[T]) Scale(s T) Complex[T] { return NewComplex(z.Re*s, z.Im*s) }

// DivReal returns (Re/s, Im/s) in quotient units; zero divisors follow IEEE rules.
func (z Complex[T]) DivReal(s T) Complex[T] { return NewComplex(z.Re/s, z.Im/s) }

// MulNegI returns (Im, -Re) in the original units, exactly and without errors.
func (z Complex[T]) MulNegI() Complex[T] { return NewComplex(z.Im, -z.Re) }

// MaxPart returns max(abs(Re), abs(Im)) in the original units, without errors.
func (z Complex[T]) MaxPart() T { return fmax(abs(z.Re), abs(z.Im)) }

// IsFinite reports whether both components are finite; unitless, without errors.
func (z Complex[T]) IsFinite() bool { return isFinite(z.Re) && isFinite(z.Im) }

// Add returns z + q in their common units, with IEEE arithmetic and no error value.
func (z Complex[T]) Add(q Complex[T]) Complex[T] { return NewComplex(z.Re+q.Re, z.Im+q.Im) }

// Sub returns z - q in their common units, with IEEE arithmetic and no error value.
func (z Complex[T]) Sub(q Complex[T]) Complex[T] { return NewComplex(z.Re-q.Re, z.Im-q.Im) }

// Neg returns -z in the original units, exactly and without errors.
func (z Complex[T]) Neg() Complex[T] { return NewComplex(-z.Re, -z.Im) }

// Mul returns z*q in product units, with IEEE arithmetic and no error value.
func (z Complex[T]) Mul(q Complex[T]) Complex[T] {
	return NewComplex(T(z.Re*q.Re)-T(z.Im*q.Im), T(z.Re*q.Im)+T(z.Im*q.Re))
}

// Div returns z/q in quotient units by Smith's method; zero follows IEEE rules.
func (z Complex[T]) Div(q Complex[T]) Complex[T] {
	if abs(q.Re) >= abs(q.Im) {
		r := q.Im / q.Re
		d := q.Re + T(q.Im*r)
		return NewComplex((z.Re+T(z.Im*r))/d, (z.Im-T(z.Re*r))/d)
	}
	r := q.Re / q.Im
	d := T(q.Re*r) + q.Im
	return NewComplex((T(z.Re*r)+z.Im)/d, (T(z.Im*r)-z.Re)/d)
}
