//! debug
use ricemath_lindblad::batch::*;
use ricemath_lindblad::Complex;
#[test]
fn d() {
    let n = 63;
    let mk = |k: f64| -> Vec<f64> { (0..n).map(|i| k + 0.03125 * i as f64).collect() };
    let (w, d, g) = (mk(0.25), mk(-0.5), mk(1.0));
    let x: Vec<f64> = w.iter().map(|v| v * 0.5).collect();
    let y: Vec<f64> = d.iter().map(|v| v * 0.5).collect();
    let z: Vec<f64> = g.iter().map(|v| -v * 0.5).collect();
    let mut a = vec![Complex::<f64>::zero(); 4 * n];
    let mut b = a.clone();
    bloch_state_batch(&x, &y, &z, &mut a).unwrap();
    force_scalar_kernel(true);
    bloch_state_batch(&x, &y, &z, &mut b).unwrap();
    for i in 0..4 * n {
        if a[i].re.to_bits() != b[i].re.to_bits() || a[i].im.to_bits() != b[i].im.to_bits() {
            println!("{i} {:?} {:?}", a[i], b[i]);
        }
    }
}
