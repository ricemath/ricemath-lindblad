# Methods: src/complex.rs

## Complex::new

**What it calculates.** Builds the complex number re + i im from two parts.

**Equation.** z = re + i im.

**Steps.**
1. Store re and im.

**Range and errors.** Any values; no check, no error.

**Definition.** The pair (re, im) is the definition of the number.

## Complex::real

**What it calculates.** Builds the complex number with a given real part and zero imaginary part.

**Equation.** z = re + 0 i.

**Steps.**
1. Store re and zero.

**Range and errors.** Any value; no error.

**Definition.** The embedding of the reals in the complex numbers.

## Complex::zero

**What it calculates.** The complex number 0.

**Equation.** z = 0 + 0 i.

**Steps.**
1. Store zero and zero.

**Range and errors.** No input; no error.

**Definition.** The additive identity.

## Complex::one

**What it calculates.** The complex number 1.

**Equation.** z = 1 + 0 i.

**Steps.**
1. Store one and zero.

**Range and errors.** No input; no error.

**Definition.** The multiplicative identity.

## Complex::conj

**What it calculates.** The complex conjugate.

**Equation.** conj(a + i b) = a - i b.

**Steps.**
1. Keep re; negate im.

**Range and errors.** Any value; no error. A NaN stays a NaN.

**Definition.** The definition of the conjugate.

## Complex::norm_sqr

**What it calculates.** The squared modulus.

**Equation.** |z|^2 = re^2 + im^2.

**Steps.**
1. Compute re*re + im*im, in this order.

**Range and errors.** Any value; no error. It may overflow to infinity or underflow, because the parts are squared without scaling; `abs` uses `hypot` and does not.

**Definition.** The definition of the squared modulus.

## Complex::abs

**What it calculates.** The modulus.

**Equation.** |z| = sqrt(re^2 + im^2).

**Steps.**
1. Call `hypot(re, im)` of the float type, which avoids overflow of the squares.

**Range and errors.** Any value; no error. The result is not negative; a NaN part gives NaN.

**Definition.** The definition of the modulus; `hypot` is the float helper of the crate.

## Complex::scale

**What it calculates.** Multiplies by a real number.

**Equation.** s (a + i b) = s a + i s b.

**Steps.**
1. Multiply re and im by s.

**Range and errors.** Any value; no error.

**Definition.** The definition of the product with a real number.

## Complex::div_real

**What it calculates.** Divides by a real number.

**Equation.** (a + i b)/s = a/s + i b/s.

**Steps.**
1. Divide re and im by s, each separately.

**Range and errors.** s = 0 gives infinity or NaN; the function does not check s.

**Definition.** The definition of the quotient by a real number.

## Complex::mul_neg_i

**What it calculates.** Multiplies by -i.

**Equation.** -i (a + i b) = b - i a.

**Steps.**
1. The new re is the old im; the new im is the negated old re.

**Range and errors.** Any value; no error. No rounding occurs: the parts are only moved.

**Definition.** From i^2 = -1: -i a + b.

## Complex::max_part

**What it calculates.** The larger of the two absolute parts.

**Equation.** max(|re|, |im|).

**Steps.**
1. Take |re| and |im|; return the larger one.

**Range and errors.** Any value; no error. Used as a cheap size measure.

**Definition.** The definition of the maximum norm of the pair.

## Complex::is_finite

**What it calculates.** Tests that both parts are finite.

**Equation.** finite(re) and finite(im).

**Steps.**
1. Test re, then im, with the float `is_finite`.

**Range and errors.** Any value; returns a boolean.

**Definition.** The definition: both parts are neither NaN nor infinite.
