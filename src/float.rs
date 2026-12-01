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

    /// The value nearest to `v`.
    fn from_f64(v: f64) -> Self;
    /// The value of an unsigned integer (exact for `f64`; nearest for `f32` when `v > 2^24`).
    fn from_u32(v: u32) -> Self;
    /// The value of a count (exact up to `2^24` for `f32`); infinity when `v > u32::MAX`.
    fn from_usize(v: usize) -> Self;
    /// The value as `f64` (exact).
    fn to_f64(self) -> f64;
    /// The absolute value.
    #[must_use]
    fn abs(self) -> Self;
    /// The smaller of two values (`other` when `self` is NaN).
    #[must_use]
    fn min(self, other: Self) -> Self;
    /// The larger of two values (`other` when `self` is NaN).
    #[must_use]
    fn max(self, other: Self) -> Self;
    /// The square root (libm).
    #[must_use]
    fn sqrt(self) -> Self;
    /// `sqrt(self^2 + other^2)` without overflow or underflow of the squares (libm).
    #[must_use]
    fn hypot(self, other: Self) -> Self;
    /// `e` raised to the power `self` (libm).
    #[must_use]
    fn exp(self) -> Self;
    /// `e^self - 1`, accurate for small `self` (libm `expm1`).
    #[must_use]
    fn exp_m1(self) -> Self;
    /// The sine (libm; the argument in radians).
    #[must_use]
    fn sin(self) -> Self;
    /// The cosine (libm; the argument in radians).
    #[must_use]
    fn cos(self) -> Self;
    /// The natural logarithm (libm).
    #[must_use]
    fn ln(self) -> Self;
    /// The base-2 logarithm (libm).
    #[must_use]
    fn log2(self) -> Self;
    /// `self` raised to the power `y` (libm).
    #[must_use]
    fn powf(self, y: Self) -> Self;
    /// The exponent `e` with `self = f 2^e` and `|f|` in `[1/2, 1)` (libm `frexp`); 0 for 0.
    fn exponent(self) -> i32;
    /// `self 2^n`, exact unless the result overflows or is subnormal (libm `scalbn`).
    #[must_use]
    fn scale_pow2(self, n: i32) -> Self;
    /// True for NaN.
    fn is_nan(self) -> bool;
    /// True when the value is neither infinite nor NaN.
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
    #[expect(
        clippy::cast_possible_truncation,
        reason = "the rounding of f64 to the nearest f32 is the purpose of this function"
    )]
    fn from_f64(v: f64) -> Self {
        v as f32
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
}
