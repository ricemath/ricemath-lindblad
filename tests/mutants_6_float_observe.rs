//! Tests for the mutation audit of `src/float.rs`: the NaN payload that `f32::from_f64` keeps.

#[cfg(test)]
mod common;

use ricemath_lindblad::Float;

/// An f64 NaN with the f64 fraction bits `frac` and the sign bit `sign`.
fn f64_nan(sign: u64, frac: u64) -> f64 {
    f64::from_bits((sign << 63) | (0x7ff_u64 << 52) | frac)
}

// Given an f64 NaN whose payload has a bit at fraction position 29 (the lowest bit that f32 keeps),
// when it is converted to f32, then that bit is bit 0 of the f32 payload and the quiet bit is set.
// The bit layouts come from IEEE 754 binary64 (52 fraction bits) and binary32 (23 fraction bits):
// the conversion keeps the top 23 fraction bits, that is a right shift by 52 - 23 = 29.
#[test]
fn nan_payload_keeps_top_fraction_bits() {
    let quiet64 = 1_u64 << 51;
    let quiet32 = 1_u32 << 22;
    let exp32 = 0xff_u32 << 23;
    let low_kept = 1_u64 << 29;
    let cases = [
        // Quiet NaN with the lowest kept payload bit.
        (0_u64, quiet64 | low_kept, exp32 | quiet32 | 1),
        // Negative quiet NaN with the lowest kept payload bit.
        (1, quiet64 | low_kept, (1 << 31) | exp32 | quiet32 | 1),
        // Signalling NaN: the result is quiet and keeps the payload bit.
        (0, low_kept, exp32 | quiet32 | 1),
        // A payload bit below position 29 is dropped.
        (0, quiet64 | (low_kept >> 1), exp32 | quiet32),
        // The top payload bit under the quiet bit goes to bit 21 of the f32.
        (0, quiet64 | (1 << 50), exp32 | quiet32 | (1 << 21)),
    ];
    for (sign, frac, want) in cases {
        let got = <f32 as Float>::from_f64(f64_nan(sign, frac)).to_bits();
        assert_eq!(got, want, "sign {sign} frac {frac:#x}");
    }
}

// Given f64 infinities, when they are converted to f32, then the result is the f32 infinity
// of the same sign (fraction zero, so no payload).
#[test]
fn infinities_keep_their_sign() {
    let pos = <f32 as Float>::from_f64(f64::INFINITY).to_bits();
    let neg = <f32 as Float>::from_f64(f64::NEG_INFINITY).to_bits();
    assert_eq!(pos, f32::INFINITY.to_bits());
    assert_eq!(neg, f32::NEG_INFINITY.to_bits());
}
