//! A small complex number type for the entries of states, matrices and operators.
//!
//! Design point C2 (`PLAN.md`). The operations are the plain formulas, in the order written
//! here; the modulus uses `hypot`; the quotient uses the method of Smith (no overflow of
//! `|q|^2`). `tools/oracle/mirror.py` follows the same operations.

use core::ops::{Add, Div, Mul, Neg, Sub};

use crate::float::Float;

/// A complex number `re + i im`.
///
/// # Examples
/// ```
/// use ricemath_lindblad::Complex;
/// let z = Complex::new(1.0_f64, 2.0) * Complex::new(3.0, 4.0);
/// assert_eq!((z.re.to_bits(), z.im.to_bits()), ((-5.0_f64).to_bits(), 10.0_f64.to_bits()));
/// ```
///
/// # Notes
/// Units: each part has the unit of its use; the type attaches no unit.
/// f32: `Complex<f32>` runs the same operations in single precision.
/// Provenance: no text was read for this item; it is a design choice of `PLAN.md` (C2).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Complex<T> {
    /// The real part.
    pub re: T,
    /// The imaginary part.
    pub im: T,
}

impl<T: Float> Complex<T> {
    /// Builds a complex number from its real and imaginary parts.
    /// Use it to supply a matrix entry with both parts.
    ///
    /// `re + i im`.
    ///
    /// # Usage
    /// Construct a value from its real and imaginary parts.
    ///
    /// # Examples
    /// ```
    /// use ricemath_lindblad::Complex;
    /// let z = Complex::new(3.0_f64, 4.0);
    /// assert_eq!(z.re.to_bits(), 3.0_f64.to_bits());
    /// ```
    ///
    /// # See also
    /// [`Self::real`].
    ///
    /// Use [`Self::real`] to construct a value whose imaginary part is zero.
    /// Reading: [Wikipedia: Complex number](https://en.wikipedia.org/wiki/Complex_number).
    ///
    /// # Notes
    /// Units: each part keeps the unit of its input; no unit is attached.
    /// f32: the same operation in single precision.
    /// Provenance: no text was read for this item; it is the plain formula above, with no citation.
    ///
    /// # References
    ///
    /// No outside source is needed: it is a definition or simple helper.
    /// Method: `docs/methods/complex.md#complexnew`.
    /// Status: complete.
    #[must_use]
    pub const fn new(re: T, im: T) -> Self {
        Self { re, im }
    }

    /// Builds a complex number from a real value.
    /// Use it to supply a real matrix entry.
    ///
    /// The real number `re + i 0`.
    ///
    /// # Usage
    /// Construct a real value with a zero imaginary part.
    ///
    /// # Examples
    /// ```
    /// use ricemath_lindblad::Complex;
    /// let z = Complex::real(2.0_f64);
    /// assert_eq!(z.im.to_bits(), 0.0_f64.to_bits());
    /// ```
    ///
    /// # See also
    /// [`Self::new`].
    ///
    /// Use [`Self::new`] to supply both real and imaginary parts.
    /// Reading: [Wikipedia: Complex number](https://en.wikipedia.org/wiki/Complex_number).
    ///
    /// # Notes
    /// Units: each part keeps the unit of its input; no unit is attached.
    /// f32: the same operation in single precision.
    /// Provenance: no text was read for this item; it is the plain formula above, with no citation.
    ///
    /// # References
    ///
    /// No outside source is needed: it is a definition or simple helper.
    /// Method: `docs/methods/complex.md#complexreal`.
    /// Status: complete.
    #[must_use]
    pub fn real(re: T) -> Self {
        Self { re, im: T::ZERO }
    }

    /// Returns the complex additive identity.
    /// Use it to initialize zero entries in matrices and work buffers.
    ///
    /// 0.
    ///
    /// # Usage
    /// Construct the additive identity.
    ///
    /// # Examples
    /// ```
    /// use ricemath_lindblad::Complex;
    /// let z = Complex::<f64>::zero();
    /// assert_eq!(z.re.to_bits(), 0.0_f64.to_bits());
    /// ```
    ///
    /// # See also
    /// [`Self::one`].
    ///
    /// Use [`Self::one`] to construct the multiplicative identity.
    /// Reading: [Wikipedia: Complex number](https://en.wikipedia.org/wiki/Complex_number).
    ///
    /// # Notes
    /// Units: dimensionless; zero has the unit of its use.
    /// f32: the same value in single precision.
    /// Provenance: no text was read for this item; it is the plain formula above, with no citation.
    ///
    /// # References
    ///
    /// No outside source is needed: it is a definition or simple helper.
    /// Method: `docs/methods/complex.md#complexzero`.
    /// Status: complete.
    #[must_use]
    pub fn zero() -> Self {
        Self::real(T::ZERO)
    }

    /// Returns the complex multiplicative identity.
    /// Use it to build identity matrices or unit amplitudes.
    ///
    /// 1.
    ///
    /// # Usage
    /// Construct the multiplicative identity.
    ///
    /// # Examples
    /// ```
    /// use ricemath_lindblad::Complex;
    /// let z = Complex::<f64>::one();
    /// assert_eq!(z.re.to_bits(), 1.0_f64.to_bits());
    /// ```
    ///
    /// # See also
    /// [`Self::zero`].
    ///
    /// Use [`Self::zero`] to initialize the other matrix entries.
    /// Reading: [Wikipedia: Complex number](https://en.wikipedia.org/wiki/Complex_number).
    ///
    /// # Notes
    /// Units: dimensionless.
    /// f32: the same value in single precision.
    /// Provenance: no text was read for this item; it is the plain formula above, with no citation.
    ///
    /// # References
    ///
    /// No outside source is needed: it is a definition or simple helper.
    /// Method: `docs/methods/complex.md#complexone`.
    /// Status: complete.
    #[must_use]
    pub fn one() -> Self {
        Self::real(T::ONE)
    }

    /// Reverses the sign of the imaginary part.
    /// Use it to form conjugates in quantum-state calculations.
    ///
    /// The complex conjugate `re - i im`.
    ///
    /// # Usage
    /// Reverse the sign of the imaginary part.
    ///
    /// # Examples
    /// ```
    /// use ricemath_lindblad::Complex;
    /// let z = Complex::new(3.0_f64, 4.0).conj();
    /// assert_eq!(z.im.to_bits(), (-4.0_f64).to_bits());
    /// ```
    ///
    /// # See also
    /// [`Self::norm_sqr`].
    ///
    /// Use [`Self::norm_sqr`] to compute the corresponding squared magnitude.
    /// Reading: [Wikipedia: Complex conjugate](https://en.wikipedia.org/wiki/Complex_conjugate).
    ///
    /// # Notes
    /// Units: the result has the unit of `self`.
    /// f32: the same operation in single precision; it is exact.
    /// Provenance: no text was read for this item; it is the plain formula above, with no citation.
    ///
    /// # References
    ///
    /// No outside source is needed: it is a definition or simple helper.
    /// Method: `docs/methods/complex.md#complexconj`.
    /// Status: complete.
    #[must_use]
    pub fn conj(self) -> Self {
        Self {
            re: self.re,
            im: -self.im,
        }
    }

    /// Computes the squared magnitude of a complex number.
    /// Use it to sum probability weights when the squares remain representable.
    ///
    /// `re^2 + im^2`.
    ///
    /// # Usage
    /// Compute the squared modulus; large parts can overflow.
    ///
    /// # Examples
    /// ```
    /// use ricemath_lindblad::Complex;
    /// let n = Complex::new(3.0_f64, 4.0).norm_sqr();
    /// assert_eq!(n.to_bits(), 25.0_f64.to_bits());
    /// ```
    ///
    /// # See also
    /// [`Self::abs`].
    ///
    /// Use [`Self::abs`] to compute the magnitude while protecting the intermediate squares.
    /// Reading: [Wikipedia: Absolute value](https://en.wikipedia.org/wiki/Absolute_value).
    ///
    /// # Notes
    /// Units: the square of the unit of `self`.
    /// f32: the same operations in single precision; overflow starts near `2^64` in f32.
    /// Provenance: no text was read for this item; it is the plain formula above, with no citation.
    ///
    /// # References
    ///
    /// No outside source is needed: it is a definition or simple helper.
    /// Method: `docs/methods/complex.md#complexnorm_sqr`.
    /// Status: complete.
    #[must_use]
    pub fn norm_sqr(self) -> T {
        self.re * self.re + self.im * self.im
    }

    /// Computes the magnitude of a complex number.
    /// Use it to measure its size while avoiding overflow of intermediate squares.
    ///
    /// The modulus `|z|`, computed with `hypot`.
    ///
    /// # Usage
    /// Compute the modulus with scaling to avoid intermediate overflow.
    ///
    /// # Examples
    /// ```
    /// use ricemath_lindblad::Complex;
    /// let n = Complex::new(3.0_f64, 4.0).abs();
    /// assert_eq!(n.to_bits(), 5.0_f64.to_bits());
    /// ```
    ///
    /// # See also
    /// [`Self::norm_sqr`].
    ///
    /// Use [`Self::norm_sqr`] to obtain the squared magnitude directly.
    /// Reading: [Wikipedia: Hypot](https://en.wikipedia.org/wiki/Hypot).
    ///
    /// # Notes
    /// Units: the unit of `self`.
    /// f32: the same operation in single precision, through the f32 `hypot`.
    /// Provenance: no text was read for this item; it is the plain formula above, with no citation.
    ///
    /// # References
    ///
    /// No outside source is needed: it is a definition or simple helper.
    /// Method: `docs/methods/complex.md#complexabs`.
    /// Status: complete.
    #[must_use]
    pub fn abs(self) -> T {
        self.re.hypot(self.im)
    }

    /// Multiplies both parts of a complex number by a real factor.
    /// Use it to scale amplitudes or matrix entries.
    ///
    /// The product with a real number: `(re s, im s)`.
    ///
    /// # Usage
    /// Multiply both parts by the real factor.
    ///
    /// # Examples
    /// ```
    /// use ricemath_lindblad::Complex;
    /// let z = Complex::new(3.0_f64, 4.0).scale(2.0);
    /// assert_eq!(z.re.to_bits(), 6.0_f64.to_bits());
    /// ```
    ///
    /// # See also
    /// [`Self::div_real`].
    ///
    /// Use [`Self::div_real`] to divide both parts by a real factor.
    /// Reading: [Wikipedia: Complex number](https://en.wikipedia.org/wiki/Complex_number).
    ///
    /// # Notes
    /// Units: the unit of `self` times the unit of `s`.
    /// f32: the same operations in single precision.
    /// Provenance: no text was read for this item; it is the plain formula above, with no citation.
    ///
    /// # References
    ///
    /// No outside source is needed: it is a definition or simple helper.
    /// Method: `docs/methods/complex.md#complexscale`.
    /// Status: complete.
    #[must_use]
    pub fn scale(self, s: T) -> Self {
        Self {
            re: self.re * s,
            im: self.im * s,
        }
    }

    /// Divides both parts of a complex number by a real divisor.
    /// Use it to normalize amplitudes or matrix entries.
    ///
    /// The quotient by a real number: `(re / s, im / s)`.
    ///
    /// # Usage
    /// Divide both parts by the real divisor; zero follows floating-point rules.
    ///
    /// # Examples
    /// ```
    /// use ricemath_lindblad::Complex;
    /// let z = Complex::new(3.0_f64, 4.0).div_real(2.0);
    /// assert_eq!(z.im.to_bits(), 2.0_f64.to_bits());
    /// ```
    ///
    /// # See also
    /// [`Self::scale`].
    ///
    /// Use [`Self::scale`] to multiply both parts by a real factor.
    /// Reading: [Wikipedia: Complex number](https://en.wikipedia.org/wiki/Complex_number).
    ///
    /// # Notes
    /// Units: the unit of `self` divided by the unit of `s`.
    /// f32: the same operations in single precision.
    /// Provenance: no text was read for this item; it is the plain formula above, with no citation.
    ///
    /// # References
    ///
    /// No outside source is needed: it is a definition or simple helper.
    /// Method: `docs/methods/complex.md#complexdiv_real`.
    /// Status: complete.
    #[must_use]
    pub fn div_real(self, s: T) -> Self {
        Self {
            re: self.re / s,
            im: self.im / s,
        }
    }

    /// Rotates a complex number by a negative quarter turn.
    /// Use it to apply the energy term in a quantum evolution equation.
    ///
    /// The product with `-i`: `(im, -re)`. Exact.
    ///
    /// # Usage
    /// Rotate a complex value by a quarter turn clockwise.
    ///
    /// # Examples
    /// ```
    /// use ricemath_lindblad::Complex;
    /// let z = Complex::new(3.0_f64, 4.0).mul_neg_i();
    /// assert_eq!(z.re.to_bits(), 4.0_f64.to_bits());
    /// ```
    ///
    /// # See also
    /// [`Self::conj`].
    ///
    /// Use [`Self::conj`] to reverse the imaginary part instead.
    /// Reading: [Wikipedia: Complex number](https://en.wikipedia.org/wiki/Complex_number).
    ///
    /// # Notes
    /// Units: the unit of `self`.
    /// f32: the same operation in single precision; it is exact.
    /// Provenance: no text was read for this item; it is the plain formula above, with no citation.
    ///
    /// # References
    ///
    /// No outside source is needed: it is a definition or simple helper.
    /// Method: `docs/methods/complex.md#complexmul_neg_i`.
    /// Status: complete.
    #[must_use]
    pub fn mul_neg_i(self) -> Self {
        Self {
            re: self.im,
            im: -self.re,
        }
    }

    /// Returns the larger absolute component of a complex number.
    /// Use it to obtain a cheap size bound for scaling or pivot selection.
    ///
    /// The larger of `|re|` and `|im|` (a cheap modulus bound, used for pivots and scaling).
    ///
    /// # Usage
    /// Bound the modulus using the largest absolute component.
    ///
    /// # Examples
    /// ```
    /// use ricemath_lindblad::Complex;
    /// let n = Complex::new(-3.0_f64, 4.0).max_part();
    /// assert_eq!(n.to_bits(), 4.0_f64.to_bits());
    /// ```
    ///
    /// # See also
    /// [`Self::abs`].
    ///
    /// Use [`Self::abs`] to compute the full magnitude.
    /// Reading: [Wikipedia: Absolute value](https://en.wikipedia.org/wiki/Absolute_value).
    ///
    /// # Notes
    /// Units: the unit of `self`.
    /// f32: the same operation in single precision; it is exact.
    /// Provenance: no text was read for this item; it is the plain formula above, with no citation.
    ///
    /// # References
    ///
    /// No outside source is needed: it is a definition or simple helper.
    /// Method: `docs/methods/complex.md#complexmax_part`.
    /// Status: complete.
    #[must_use]
    pub fn max_part(self) -> T {
        self.re.abs().max(self.im.abs())
    }

    /// Checks that both components of a complex number are finite.
    /// Use it to validate a computed amplitude or matrix entry.
    ///
    /// True when both parts are finite.
    ///
    /// # Usage
    /// Check both parts before a calculation that requires finite values.
    ///
    /// # Examples
    /// ```
    /// use ricemath_lindblad::Complex;
    /// assert!(Complex::new(3.0_f64, 4.0).is_finite());
    /// assert!(!Complex::real(f64::INFINITY).is_finite());
    /// ```
    ///
    /// # See also
    /// [`Self::new`].
    ///
    /// Use [`Self::max_part`] to measure its component size.
    /// Reading: [Wikipedia: Floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic).
    ///
    /// # Notes
    /// Units: the result has no unit; it is a `bool`.
    /// f32: the same test on f32 parts.
    /// Provenance: no text was read for this item; it is the plain formula above, with no citation.
    ///
    /// # References
    ///
    /// No outside source is needed: it is a definition or simple helper.
    /// Method: `docs/methods/complex.md#complexis_finite`.
    /// Status: complete.
    #[must_use]
    pub fn is_finite(self) -> bool {
        self.re.is_finite() && self.im.is_finite()
    }
}

impl<T: Float> Add for Complex<T> {
    type Output = Self;
    fn add(self, q: Self) -> Self {
        Self::new(self.re + q.re, self.im + q.im)
    }
}

impl<T: Float> Sub for Complex<T> {
    type Output = Self;
    fn sub(self, q: Self) -> Self {
        Self::new(self.re - q.re, self.im - q.im)
    }
}

impl<T: Float> Mul for Complex<T> {
    type Output = Self;
    /// `(p.re q.re - p.im q.im) + i (p.re q.im + p.im q.re)`.
    fn mul(self, q: Self) -> Self {
        Self::new(
            self.re * q.re - self.im * q.im,
            self.re * q.im + self.im * q.re,
        )
    }
}

impl<T: Float> Div for Complex<T> {
    type Output = Self;
    /// The method of Smith: with `|q.re| >= |q.im|`, `r = q.im / q.re`, `t = q.re + q.im r`,
    /// the quotient is `((p.re + p.im r) / t, (p.im - p.re r) / t)`; else `r = q.re / q.im`,
    /// `t = q.re r + q.im`, `((p.re r + p.im) / t, (p.im r - p.re) / t)`.
    fn div(self, q: Self) -> Self {
        if q.re.abs() >= q.im.abs() {
            let r = q.im / q.re;
            let t = q.re + q.im * r;
            Self::new((self.re + self.im * r) / t, (self.im - self.re * r) / t)
        } else {
            let r = q.re / q.im;
            let t = q.re * r + q.im;
            Self::new((self.re * r + self.im) / t, (self.im * r - self.re) / t)
        }
    }
}

impl<T: Float> Neg for Complex<T> {
    type Output = Self;
    fn neg(self) -> Self {
        Self::new(-self.re, -self.im)
    }
}

#[cfg(test)]
mod tests {
    use super::Complex;
    use crate::float::Float;

    fn same(a: Complex<f64>, re: f64, im: f64) -> bool {
        a.re.to_bits() == re.to_bits() && a.im.to_bits() == im.to_bits()
    }

    #[test]
    fn arithmetic() {
        let p = Complex::new(1.0_f64, 2.0);
        let q = Complex::new(3.0_f64, -1.0);
        assert!(same(p + q, 4.0, 1.0));
        assert!(same(p - q, -2.0, 3.0));
        assert!(same(p * q, 5.0, 5.0));
        assert!(same(-p, -1.0, -2.0));
        assert!(same(p.conj(), 1.0, -2.0));
        assert!(same(p.scale(0.5), 0.5, 1.0));
        assert!(same(Complex::zero() + Complex::one(), 1.0, 0.0));
        assert!(same(Complex::real(2.5), 2.5, 0.0));
        assert!(same(p.div_real(2.0), 0.5, 1.0));
        assert!(same(p.mul_neg_i(), 2.0, -1.0));
        let five = Complex::new(5.0, 5.0);
        assert!(same(five / Complex::new(2.0, 1.0), 3.0, 1.0));
        assert!(same(five / Complex::new(1.0, 2.0), 3.0, -1.0));
        assert!(Float::abs(Complex::new(-3.0_f64, 2.0).max_part() - 3.0) <= 0.0);
    }

    #[test]
    fn division_does_not_overflow() {
        let big = Complex::new(3e30_f32, 4e30);
        let q = big / big;
        assert!(Float::abs(q.re - 1.0) < 1e-6 && Float::abs(q.im) < 1e-6);
    }

    #[test]
    fn modulus_and_flags() {
        let z = Complex::new(3.0_f32, 4.0);
        assert!(Float::abs(z.abs() - 5.0) <= 0.0);
        assert!(Float::abs(z.norm_sqr() - 25.0) <= 0.0);
        let big = Complex::new(3e30_f32, 4e30);
        assert!(big.abs().is_finite());
        assert!(z.is_finite());
        assert!(!Complex::new(1.0_f64, f64::NAN).is_finite());
        assert_eq!(Complex::<f64>::default(), Complex::zero());
    }
}
