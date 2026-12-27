//! debug
use ricemath_lindblad::batch::*;
use ricemath_lindblad::Complex;
#[test]
fn d() {
    let x = [0.1, 0.2, 0.3, 0.4];
    let y = [0.5, 0.6, 0.7, 0.8];
    let z = [0.01, 0.02, 0.03, 0.04];
    let mut o = vec![Complex::<f64>::zero(); 16];
    bloch_state_batch(&x, &y, &z, &mut o).unwrap();
    println!("{:?}", &o[..8]);
}
