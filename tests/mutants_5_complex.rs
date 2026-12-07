//! Tests for the mutation audit of `src/complex.rs`: the bits of `Complex::zero`.

#[cfg(test)]
mod common;

use ricemath_lindblad::Complex;

/// `zero()` is `+0 + i(+0)` for both float types: the sign bit is clear in both parts.
/// This is the fact that makes the mutant `zero -> Default::default()` equivalent
/// (see `docs/mutants/5-complex.md`).
#[test]
fn zero_has_positive_zero_bits_in_both_parts() {
    let z64 = Complex::<f64>::zero();
    assert_eq!(z64.re.to_bits(), 0_u64);
    assert_eq!(z64.im.to_bits(), 0_u64);
    let z32 = Complex::<f32>::zero();
    assert_eq!(z32.re.to_bits(), 0_u32);
    assert_eq!(z32.im.to_bits(), 0_u32);
}

/// `zero()` and the derived `Default` give the same bits.
#[test]
fn zero_matches_default_bits() {
    let z: Complex<f64> = Complex::zero();
    let d: Complex<f64> = Complex::default();
    assert_eq!(z.re.to_bits(), d.re.to_bits());
    assert_eq!(z.im.to_bits(), d.im.to_bits());
    let z: Complex<f32> = Complex::zero();
    let d: Complex<f32> = Complex::default();
    assert_eq!(z.re.to_bits(), d.re.to_bits());
    assert_eq!(z.im.to_bits(), d.im.to_bits());
}

/// `zero()` is the additive identity: adding it to `-0 + i(-0)` gives `+0 + i(+0)`
/// (round to nearest: `-0 + +0 = +0`), and adding it to a finite value keeps its bits.
#[test]
fn zero_is_the_additive_identity_with_signed_zeros() {
    let neg = Complex::new(-0.0_f64, -0.0);
    let s = neg + Complex::zero();
    assert_eq!(s.re.to_bits(), 0_u64);
    assert_eq!(s.im.to_bits(), 0_u64);
    let x = Complex::new(3.0_f64, -4.0);
    let t = x + Complex::zero();
    assert_eq!(t.re.to_bits(), 3.0_f64.to_bits());
    assert_eq!(t.im.to_bits(), (-4.0_f64).to_bits());
}
