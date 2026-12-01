//! Fixture replay and oscillator algebra checks for both float types.
#[cfg(test)]
mod common;

use ricemath_lindblad::operators::{coherent_ket, create, destroy, number_operator, thermal_state};
use ricemath_lindblad::{Complex, Error, Float};

fn replay_all<T: Float>() {
    for (name, counts) in [("destroy", (8, 2, 6)), ("create", (8, 2, 6)), ("number_operator", (8, 2, 6)), ("thermal_state", (26, 3, 23)), ("coherent_ket", (22, 3, 19))] {
        let r = common::replay::<T, _>(name, |_, i, a| {
            let d = i[0];
            let mut out = common::zeros(if name == "coherent_ket" { d } else { d * d });
            match name {
                "destroy" => destroy(d, &mut out)?,
                "create" => create(d, &mut out)?,
                "number_operator" => number_operator(d, &mut out)?,
                "thermal_state" => thermal_state(d, a[0], &mut out)?,
                _ => coherent_ket(d, Complex::new(a[0], a[1]), &mut out)?,
            }
            Ok::<Vec<T>, Error>(common::flat(&out))
        });
        assert_eq!((r.rows, r.error_rows, r.x_rows), counts);
    }
}

#[test]
fn replay_f64() { replay_all::<f64>(); }
#[test]
fn replay_f32() { replay_all::<f32>(); }
