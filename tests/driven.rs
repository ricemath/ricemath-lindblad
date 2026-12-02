//! Periodic-drive RK4 fixture replay and route P checks.
#[cfg(test)]
mod common;

use ricemath_lindblad::rk4::{evolve_rk4, evolve_rk4_driven};
use ricemath_lindblad::{Complex, Model};

// Given zero drive, when evolved, then the autonomous RK4 result is preserved.
#[test]
fn zero_drive() {
    let z = Complex::<f64>::zero();
    let h = [Complex::real(-0.5), z, z, Complex::real(0.5)];
    let model = Model::new(2, &h, &[], &[]).unwrap();
    let rho = [Complex::real(0.5); 4];
    let (mut a, mut b, mut work) = ([z; 4], [z; 4], [z; 20]);
    evolve_rk4(&model, &rho, 2.0, 64, &mut a, &mut work).unwrap();
    evolve_rk4_driven(&model, &[z; 4], 1.0, &rho, 2.0, 64, &mut b, &mut work).unwrap();
    for (a, b) in common::flat(&a).into_iter().zip(common::flat(&b)) {
        assert!(common::close(a, b, 1.0));
    }
}
