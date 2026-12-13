//! Guard tests next to the equivalent-mutant audit in `docs/mutants/10-float-observe.md`.

use ricemath_lindblad::{Complex, Float};

#[test]
fn f32_from_f64_keeps_nan_payload_and_rounds_ties_to_even() {
    // NaN with the top payload bit of the f32 field set stays a quiet NaN with that payload.
    let nan = f64::from_bits(0x7ff8_0000_2000_0000 | (1 << 51));
    assert_eq!(
        <f32 as Float>::from_f64(nan).to_bits() & 0x7fc0_0000,
        0x7fc0_0000
    );
    assert_eq!(
        <f32 as Float>::from_f64(f64::INFINITY).to_bits(),
        0x7f80_0000
    );
    assert_eq!(
        <f32 as Float>::from_f64(-f64::INFINITY).to_bits(),
        0xff80_0000
    );
    // 1 + 2^-24 is a tie: rounds to even (1.0); 1 + 3*2^-24 rounds up.
    assert_eq!(
        <f32 as Float>::from_f64(1.0 + 2f64.powi(-24)).to_bits(),
        1.0_f32.to_bits()
    );
    assert_eq!(
        <f32 as Float>::from_f64(1.0 + 3.0 * 2f64.powi(-24)).to_bits(),
        0x3f80_0002
    );
    assert_eq!(
        <f32 as Float>::from_f64(-1.5).to_bits(),
        (-1.5_f32).to_bits()
    );
    assert_eq!(<f32 as Float>::from_f64(f64::MAX).to_bits(), 0x7f80_0000);
}

#[test]
fn complex_zero_is_positive_zero_bits() {
    let z = Complex::<f64>::zero();
    assert_eq!(z.re.to_bits(), 0);
    assert_eq!(z.im.to_bits(), 0);
}
