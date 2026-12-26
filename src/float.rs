//! The float trait of the crate: the operations that the functions need, for `f32` and `f64`.
//!
//! Design point C1 (`PLAN.md`): the trait is sealed, so only `f32` and `f64` implement it.
//! Every function that is not exact in IEEE 754 arithmetic goes through the crate `libm`, so
//! a function gives the same bits on every platform.

use core::fmt::{Debug, Display};
use core::ops::{Add, Div, Mul, Neg, Sub};

mod private {
    pub trait Sealed {}
    impl Sealed for f32 {}
    impl Sealed for f64 {}
}

/// A binary floating-point type that the functions accept: `f32` or `f64`.
///
/// The trait is sealed: other crates cannot implement it.
///
/// This type has every public supertrait and item of `Float`. It does not compile, because
/// it cannot implement the private supertrait:
///
/// ```compile_fail,E0277
/// use ricemath_lindblad::Float;
/// #[derive(Clone, Copy, Debug, Default, PartialEq, PartialOrd)]
/// struct Mine;
/// impl std::fmt::Display for Mine {
///     fn fmt(&self, _: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { Ok(()) }
/// }
/// impl std::ops::Add for Mine {
///     type Output = Self;
///     fn add(self, _: Self) -> Self { self }
/// }
/// impl std::ops::Sub for Mine {
///     type Output = Self;
///     fn sub(self, _: Self) -> Self { self }
/// }
/// impl std::ops::Mul for Mine {
///     type Output = Self;
///     fn mul(self, _: Self) -> Self { self }
/// }
/// impl std::ops::Div for Mine {
///     type Output = Self;
///     fn div(self, _: Self) -> Self { self }
/// }
/// impl std::ops::Neg for Mine {
///     type Output = Self;
///     fn neg(self) -> Self { self }
/// }
/// impl Float for Mine {
///     const ZERO: Self = Mine;
///     const ONE: Self = Mine;
///     const TWO: Self = Mine;
///     const HALF: Self = Mine;
///     const NAN: Self = Mine;
///     const INFINITY: Self = Mine;
///     const EPSILON: Self = Mine;
///     const MAX: Self = Mine;
///     const MIN_POSITIVE: Self = Mine;
///     const MANTISSA_DIGITS: u32 = 0;
///     fn from_f64(_: f64) -> Self { Mine }
///     fn from_u32(_: u32) -> Self { Mine }
///     fn from_usize(_: usize) -> Self { Mine }
///     fn to_f64(self) -> f64 { 0.0 }
///     fn abs(self) -> Self { self }
///     fn sqrt(self) -> Self { self }
///     fn exp(self) -> Self { self }
///     fn exp_m1(self) -> Self { self }
///     fn sin(self) -> Self { self }
///     fn cos(self) -> Self { self }
///     fn ln(self) -> Self { self }
///     fn log2(self) -> Self { self }
///     fn min(self, _: Self) -> Self { self }
///     fn max(self, _: Self) -> Self { self }
///     fn hypot(self, _: Self) -> Self { self }
///     fn powf(self, _: Self) -> Self { self }
///     fn exponent(self) -> i32 { 0 }
///     fn scale_pow2(self, _: i32) -> Self { self }
///     fn is_nan(self) -> bool { false }
///     fn is_finite(self) -> bool { true }
/// }
/// ```
///
/// # Examples
/// ```
/// use ricemath_lindblad::Float;
/// fn half<T: Float>(x: T) -> T { x * T::HALF }
/// assert_eq!(half(3.0_f32).to_bits(), 1.5_f32.to_bits());
/// assert_eq!(half(3.0_f64).to_bits(), 1.5_f64.to_bits());
/// ```
///
/// # Notes
/// Units: none; the trait is a number type, and a value has the unit of its use.
/// Provenance: no text was read for this item; it is a design choice of `PLAN.md` (C1).
pub trait Float:
    Copy
    + Debug
    + Display
    + Default
    + PartialOrd
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + Neg<Output = Self>
    + private::Sealed
{
    /// 0.
    const ZERO: Self;
    /// 1.
    const ONE: Self;
    /// 2.
    const TWO: Self;
    /// 1/2.
    const HALF: Self;
    /// A quiet NaN.
    const NAN: Self;
    /// Positive infinity.
    const INFINITY: Self;
    /// The machine epsilon (the distance from 1 to the next larger value).
    const EPSILON: Self;
    /// The largest finite value.
    const MAX: Self;
    /// The smallest positive normal value.
    const MIN_POSITIVE: Self;
    /// The number of significand bits, the hidden bit included (24 or 53).
    const MANTISSA_DIGITS: u32;

    /// Converts a double-precision value to the chosen float type.
    /// Use it to bring a real parameter into a generic calculation.
    ///
    /// The value nearest to `v`.
    ///
    /// # See also
    /// Use [`Self::to_f64`] to convert a result back to double precision.
    /// Reading: [Wikipedia: Floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic).
    fn from_f64(v: f64) -> Self;
    /// Converts an unsigned integer to the chosen float type.
    /// Use it to turn an integer coefficient into a real factor.
    ///
    /// The value of an unsigned integer (exact for `f64`; nearest for `f32` when `v > 2^24`).
    ///
    /// # See also
    /// Use [`Self::from_usize`] to convert a slice count.
    /// Reading: [Wikipedia: Floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic).
    fn from_u32(v: u32) -> Self;
    /// Converts a count to the chosen float type.
    /// Use it to turn a dimension or loop count into a real factor.
    ///
    /// The value of a count (exact up to `2^24` for `f32`); infinity when `v > u32::MAX`.
    ///
    /// # See also
    /// Use [`Self::from_u32`] to convert a bounded unsigned integer.
    /// Reading: [Wikipedia: Floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic).
    fn from_usize(v: usize) -> Self;
    /// Converts the value to double precision exactly.
    /// Use it to inspect a generic result as a double-precision value.
    ///
    /// The value as `f64` (exact).
    ///
    /// # See also
    /// Use [`Self::from_f64`] to convert in the other direction.
    /// Reading: [Wikipedia: Floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic).
    fn to_f64(self) -> f64;
    /// Returns the magnitude of a real value.
    /// Use it to compare an error or coefficient without its sign.
    ///
    /// The absolute value.
    ///
    /// # See also
    /// Use [`Self::hypot`] to compute the magnitude of two components.
    /// Reading: [Wikipedia: Absolute value](https://en.wikipedia.org/wiki/Absolute_value).
    #[must_use]
    fn abs(self) -> Self;
    /// Selects the smaller of two real values.
    /// Use it to impose an upper bound in a calculation.
    ///
    /// The smaller of two values (`other` when `self` is NaN).
    ///
    /// # See also
    /// Use [`Self::max`] to impose a lower bound.
    /// Reading: [Wikipedia: Floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic).
    #[must_use]
    fn min(self, other: Self) -> Self;
    /// Selects the larger of two real values.
    /// Use it to impose a lower bound in a calculation.
    ///
    /// The larger of two values (`other` when `self` is NaN).
    ///
    /// # See also
    /// Use [`Self::min`] to impose an upper bound.
    /// Reading: [Wikipedia: Floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic).
    #[must_use]
    fn max(self, other: Self) -> Self;
    /// Computes the square root of a real value.
    /// Use it to recover a length from its square.
    ///
    /// The square root (libm).
    ///
    /// # See also
    /// Use [`Self::hypot`] to combine two components without squaring them directly.
    /// Reading: [Wikipedia: Square root](https://en.wikipedia.org/wiki/Square_root).
    #[must_use]
    fn sqrt(self) -> Self;
    /// Computes the length of a pair of real components.
    /// Use it to protect intermediate squares from overflow or underflow.
    ///
    /// `sqrt(self^2 + other^2)` without overflow or underflow of the squares (libm).
    ///
    /// # See also
    /// Use [`Self::sqrt`] to take the square root of an already computed value.
    /// Reading: [Wikipedia: Hypot](https://en.wikipedia.org/wiki/Hypot).
    #[must_use]
    fn hypot(self, other: Self) -> Self;
    /// Computes the real exponential.
    /// Use it to describe exponential growth or decay.
    ///
    /// `e` raised to the power `self` (libm).
    ///
    /// # See also
    /// Use [`Self::exp_m1`] to accurately subtract unity near zero.
    /// Reading: [Wikipedia: Exponential function](https://en.wikipedia.org/wiki/Exponential_function).
    #[must_use]
    fn exp(self) -> Self;
    /// Computes the real exponential minus unity.
    /// Use it to retain accuracy for small arguments.
    ///
    /// `e^self - 1`, accurate for small `self` (libm `expm1`).
    ///
    /// # See also
    /// Use [`Self::exp`] to obtain the exponential itself.
    /// Reading: [Wikipedia: Exponential function](https://en.wikipedia.org/wiki/Exponential_function).
    #[must_use]
    fn exp_m1(self) -> Self;
    /// Computes the sine of an angle.
    /// Use it to describe the imaginary part of a phase rotation.
    ///
    /// The sine (libm; the argument in radians).
    ///
    /// # See also
    /// Use [`Self::cos`] to compute the real part of the same rotation.
    /// Reading: [Wikipedia: Sine and cosine](https://en.wikipedia.org/wiki/Sine_and_cosine).
    #[must_use]
    fn sin(self) -> Self;
    /// Computes the cosine of an angle.
    /// Use it to describe the real part of a phase rotation.
    ///
    /// The cosine (libm; the argument in radians).
    ///
    /// # See also
    /// Use [`Self::sin`] to compute the imaginary part of the same rotation.
    /// Reading: [Wikipedia: Sine and cosine](https://en.wikipedia.org/wiki/Sine_and_cosine).
    #[must_use]
    fn cos(self) -> Self;
    /// Computes the natural logarithm.
    /// Use it to calculate entropy or invert a real exponential.
    ///
    /// The natural logarithm (libm).
    ///
    /// # See also
    /// Use [`Self::exp`] to apply the inverse real function.
    /// Reading: [Wikipedia: Natural logarithm](https://en.wikipedia.org/wiki/Natural_logarithm).
    #[must_use]
    fn ln(self) -> Self;
    /// Computes the logarithm to base two.
    /// Use it to estimate a binary scale for a calculation.
    ///
    /// The base-2 logarithm (libm).
    ///
    /// # See also
    /// Use [`Self::scale_pow2`] to apply an integer binary scale.
    /// Reading: [Wikipedia: Binary logarithm](https://en.wikipedia.org/wiki/Binary_logarithm).
    #[must_use]
    fn log2(self) -> Self;
    /// Raises a real value to a real power.
    /// Use it to evaluate powers with a noninteger exponent.
    ///
    /// `self` raised to the power `y` (libm).
    ///
    /// # See also
    /// Use [`Self::sqrt`] to compute a square root directly.
    /// Reading: [Wikipedia: Exponentiation](https://en.wikipedia.org/wiki/Exponentiation).
    #[must_use]
    fn powf(self, y: Self) -> Self;
    /// Extracts the binary exponent of a real value.
    /// Use it to choose a scale that keeps intermediate values representable.
    ///
    /// The exponent `e` with `self = f 2^e` and `|f|` in `[1/2, 1)` (libm `frexp`); 0 for 0.
    ///
    /// # See also
    /// Use [`Self::scale_pow2`] to apply the chosen scale.
    /// Reading: [Wikipedia: Floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic).
    fn exponent(self) -> i32;
    /// Scales a real value by an integer power of two.
    /// Use it to rescale intermediate values while limiting rounding.
    ///
    /// `self 2^n`, exact unless the result overflows or is subnormal (libm `scalbn`).
    ///
    /// # See also
    /// Use [`Self::exponent`] to inspect the current binary scale.
    /// Reading: [Wikipedia: Floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic).
    #[must_use]
    fn scale_pow2(self, n: i32) -> Self;
    /// Checks whether a real value is not a number.
    /// Use it to detect an undefined floating-point result.
    ///
    /// True for NaN.
    ///
    /// # See also
    /// Use [`Self::is_finite`] to also reject infinities.
    /// Reading: [Wikipedia: NaN](https://en.wikipedia.org/wiki/NaN).
    fn is_nan(self) -> bool;
    /// Checks whether a real value is finite.
    /// Use it to reject infinities and undefined results.
    ///
    /// True when the value is neither infinite nor NaN.
    ///
    /// # See also
    /// Use [`Self::is_nan`] to test specifically for a not-a-number result.
    /// Reading: [Wikipedia: Floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic).
    fn is_finite(self) -> bool;
}

macro_rules! impl_common {
    ($t:ty, $bits:ty) => {
        const ZERO: Self = 0.0;
        const ONE: Self = 1.0;
        const TWO: Self = 2.0;
        const HALF: Self = 0.5;
        const NAN: Self = <$t>::NAN;
        const INFINITY: Self = <$t>::INFINITY;
        const EPSILON: Self = <$t>::EPSILON;
        const MAX: Self = <$t>::MAX;
        const MIN_POSITIVE: Self = <$t>::MIN_POSITIVE;
        const MANTISSA_DIGITS: u32 = <$t>::MANTISSA_DIGITS;

        #[inline]
        fn from_u32(v: u32) -> Self {
            Self::from_f64(f64::from(v))
        }
        #[inline]
        fn from_usize(v: usize) -> Self {
            u32::try_from(v).map_or(Self::INFINITY, Self::from_u32)
        }
        #[inline]
        fn abs(self) -> Self {
            <$t>::from_bits(self.to_bits() & !(1 << (<$bits>::BITS - 1)))
        }
        #[inline]
        fn min(self, other: Self) -> Self {
            if self < other { self } else { other }
        }
        #[inline]
        fn max(self, other: Self) -> Self {
            if self > other { self } else { other }
        }
        #[inline]
        fn is_nan(self) -> bool {
            <$t>::is_nan(self)
        }
        #[inline]
        fn is_finite(self) -> bool {
            <$t>::is_finite(self)
        }
    };
}

macro_rules! impl_libm {
    ($sqrt:path, $hypot:path, $exp:path, $expm1:path, $sin:path, $cos:path, $ln:path,
     $log2:path, $pow:path, $frexp:path, $scalbn:path) => {
        #[inline]
        fn sqrt(self) -> Self {
            $sqrt(self)
        }
        #[inline]
        fn hypot(self, other: Self) -> Self {
            $hypot(self, other)
        }
        #[inline]
        fn exp(self) -> Self {
            $exp(self)
        }
        #[inline]
        fn exp_m1(self) -> Self {
            $expm1(self)
        }
        #[inline]
        fn sin(self) -> Self {
            $sin(self)
        }
        #[inline]
        fn cos(self) -> Self {
            $cos(self)
        }
        #[inline]
        fn ln(self) -> Self {
            $ln(self)
        }
        #[inline]
        fn log2(self) -> Self {
            $log2(self)
        }
        #[inline]
        fn powf(self, y: Self) -> Self {
            $pow(self, y)
        }
        #[inline]
        fn exponent(self) -> i32 {
            $frexp(self).1
        }
        #[inline]
        fn scale_pow2(self, n: i32) -> Self {
            $scalbn(self, n)
        }
    };
}

/// The `f32` nearest to `v` (ties to even), made with integer operations on the bit patterns:
/// the same bits as the `as` cast, without a lossy numeric cast.
fn f32_from_f64_bits(v: f64) -> f32 {
    let bits = v.to_bits();
    let sign = u32::try_from(bits >> 63).unwrap_or(0) << 31;
    let exp = u32::try_from((bits >> 52) & 0x7ff).unwrap_or(0);
    let frac = bits & ((1_u64 << 52) - 1);
    if exp == 0x7ff {
        // Infinity, or NaN with the quiet bit set and the top 22 payload bits kept.
        let payload = if frac == 0 {
            0
        } else {
            0x0040_0000 | u32::try_from(frac >> 29).unwrap_or(0)
        };
        return f32::from_bits(sign | 0x7f80_0000 | payload);
    }
    if exp == 0 {
        // Zero or an f64 subnormal: below half of the smallest f32 subnormal, so a signed zero.
        return f32::from_bits(sign);
    }
    // v = m * 2^(e - 52) with m of 53 bits and e the unbiased exponent.
    let m = (1_u64 << 52) | frac;
    let e = i64::from(exp) - 1023;
    if e >= 128 {
        return f32::from_bits(sign | 0x7f80_0000);
    }
    // f32 keeps 24 bits of m (shift 29); a subnormal result drops one more bit per step below 2^-126.
    let (base, shift) = if e >= -126 {
        (u64::try_from(e + 126).unwrap_or(0) << 23, 29_u32)
    } else {
        (0, u32::try_from(29 + (-126 - e)).unwrap_or(64))
    };
    if shift >= 64 {
        return f32::from_bits(sign);
    }
    let mut q = m >> shift;
    let rem = m & ((1_u64 << shift) - 1);
    let half = 1_u64 << (shift - 1);
    if rem > half || (rem == half && q & 1 == 1) {
        q += 1;
    }
    // A carry out of the significand moves into the exponent field, up to infinity.
    f32::from_bits(sign | u32::try_from(base + q).unwrap_or(0x7f80_0000))
}

impl Float for f32 {
    impl_common!(f32, u32);
    impl_libm!(
        libm::sqrtf,
        libm::hypotf,
        libm::expf,
        libm::expm1f,
        libm::sinf,
        libm::cosf,
        libm::logf,
        libm::log2f,
        libm::powf,
        libm::frexpf,
        libm::scalbnf
    );

    #[inline]
    fn from_f64(v: f64) -> Self {
        f32_from_f64_bits(v)
    }
    #[inline]
    fn to_f64(self) -> f64 {
        f64::from(self)
    }
}

impl Float for f64 {
    impl_common!(f64, u64);
    impl_libm!(
        libm::sqrt,
        libm::hypot,
        libm::exp,
        libm::expm1,
        libm::sin,
        libm::cos,
        libm::log,
        libm::log2,
        libm::pow,
        libm::frexp,
        libm::scalbn
    );

    #[inline]
    fn from_f64(v: f64) -> Self {
        v
    }
    #[inline]
    fn to_f64(self) -> f64 {
        self
    }
}

#[cfg(test)]
mod tests {
    use super::Float;

    fn same<T: Float>(a: T, b: T) -> bool {
        a.to_f64().to_bits() == b.to_f64().to_bits()
    }

    #[test]
    fn libm_functions_are_used() {
        assert!(same(Float::sqrt(4.0_f64), 2.0));
        assert!(same(Float::sqrt(9.0_f32), 3.0));
        assert!(same(Float::hypot(3.0_f64, 4.0), 5.0));
        assert!(same(Float::hypot(3e30_f32, 4e30), 5e30));
        assert!(same(Float::ln(1.0_f64), 0.0));
        assert!(same(Float::exp(0.0_f32), 1.0));
        assert!(same(Float::exp_m1(0.0_f64), 0.0));
        assert!(same(Float::exp_m1(0.0_f32), 0.0));
        assert!(same(Float::sin(0.0_f64), 0.0));
        assert!(same(Float::cos(0.0_f32), 1.0));
        assert!(same(Float::log2(8.0_f64), 3.0));
        assert!(same(Float::log2(0.25_f32), -2.0));
        assert!(same(Float::powf(2.0_f64, 10.0), 1024.0));
        assert!(same(Float::powf(2.0_f32, 3.0), 8.0));
    }

    #[test]
    fn exponent_and_scaling_are_exact() {
        assert_eq!(Float::exponent(1.0_f64), 1);
        assert_eq!(Float::exponent(0.75_f32), 0);
        assert_eq!(Float::exponent(-6.0_f64), 3);
        assert_eq!(Float::exponent(0.0_f64), 0);
        assert!(same(Float::scale_pow2(0.75_f64, 4), 12.0));
        assert!(same(Float::scale_pow2(3.0_f32, -2), 0.75));
        assert!(same(Float::scale_pow2(1.0_f32, 200), f32::INFINITY));
    }

    #[test]
    fn conversions_constants_and_flags() {
        assert!(same(<f32 as Float>::from_f64(0.5), 0.5_f32));
        assert!(same(<f64 as Float>::from_u32(7), 7.0));
        assert!(same(<f32 as Float>::from_u32(3), 3.0));
        assert!(same(<f64 as Float>::from_usize(64), 64.0));
        assert!(same(<f32 as Float>::from_usize(5), 5.0));
        assert!(same(Float::to_f64(0.5_f32), 0.5));
        assert!(Float::is_nan(<f32 as Float>::NAN));
        assert!(!Float::is_finite(<f64 as Float>::INFINITY));
        assert!(Float::is_finite(<f32 as Float>::MAX));
        assert_eq!(<f64 as Float>::MANTISSA_DIGITS, 53);
        assert_eq!(<f32 as Float>::MANTISSA_DIGITS, 24);
        assert!(same(<f64 as Float>::TWO * <f64 as Float>::HALF, 1.0));
        assert!(same(<f64 as Float>::MIN_POSITIVE, f64::MIN_POSITIVE));
        assert!(same(<f32 as Float>::EPSILON, f32::EPSILON));
        assert!(same(<f32 as Float>::ZERO + <f32 as Float>::ONE, 1.0));
        assert!(same(Float::abs(-2.5_f32), 2.5));
        assert!(same(Float::abs(-0.0_f64), 0.0));
        assert!(same(Float::min(1.0_f64, 2.0), 1.0));
        assert!(same(Float::max(1.0_f32, 2.0), 2.0));
    }

    #[test]
    fn from_f64_f32_matches_the_hardware_rounding() {
        let mut x: u64 = 0x9e37_79b9_7f4a_7c15;
        for e in [
            0_u64, 1, 2, 800, 896, 897, 898, 920, 950, 969, 970, 971, 1000, 1023, 1150, 1151, 1152,
            1500, 2046, 2047,
        ] {
            for f in [
                0_u64,
                1,
                0x1f_ffff_ffff,
                0x2000_0000,
                0x1fff_ffff,
                0x2000_0001,
                0xf_ffff_ffff_ffff,
                0xf_ffff_e000_0000,
                1 << 51,
            ] {
                for s in [0_u64, 1] {
                    check_rounding((s << 63) | (e << 52) | f);
                }
            }
        }
        for _ in 0..200_000 {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            check_rounding(x);
        }
    }

    #[test]
    fn from_f64_f32_nan_is_nan_and_zero_keeps_its_sign() {
        // IEEE 754 leaves the sign and payload of a NaN from a conversion open,
        // so only the NaN class is checked (RISC-V and x86-64 differ in bits).
        let nan = <f32 as Float>::from_f64(f64::from_bits(0xfff0_0000_0000_0001));
        assert!(nan.is_nan());
        let neg_zero = <f32 as Float>::from_f64(-0.0);
        assert!(neg_zero.is_sign_negative() && neg_zero == 0.0);
        let pos_zero = <f32 as Float>::from_f64(0.0);
        assert!(pos_zero.is_sign_positive() && pos_zero == 0.0);
    }

    fn check_rounding(b: u64) {
        {
            let v = f64::from_bits(b);
            let got = <f32 as Float>::from_f64(v);
            if v.is_nan() {
                assert!(got.is_nan(), "{b:#x}");
                return;
            }
            assert!(got.is_sign_negative() == v.is_sign_negative(), "{b:#x}");
            if v.is_infinite() || v.abs() >= 3.402_823_567_797_336_6e38 {
                // At or above the midpoint between f32::MAX and 2^128 the result is infinity.
                assert!(got.is_infinite(), "{b:#x}");
                return;
            }
            assert!(got.is_finite(), "{b:#x}");
            // Nearest: no f32 neighbour is closer to v; on a tie the significand is even.
            let d = (v - f64::from(got)).abs();
            for n in [got, next_up(got), next_down(got)] {
                let dn = (v - f64::from(n)).abs();
                assert!(d <= dn, "{b:#x}");
                if n.to_bits() != got.to_bits() && d.to_bits() == dn.to_bits() {
                    assert!(got.to_bits() & 1 == 0, "{b:#x}");
                }
            }
        }
    }

    fn next_up(x: f32) -> f32 {
        let b = x.to_bits();
        if b << 1 == 0 {
            f32::from_bits(1)
        } else if x.is_sign_positive() {
            f32::from_bits(b + 1)
        } else {
            f32::from_bits(b - 1)
        }
    }

    fn next_down(x: f32) -> f32 {
        -next_up(-x)
    }
}
