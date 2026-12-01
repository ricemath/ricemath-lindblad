//! Replay and property tests for quantum jump trajectories.
#[cfg(test)]
mod common;
use ricemath_lindblad::trajectory::{jump_trajectory, no_jump_evolve};
use ricemath_lindblad::{Complex, Error, Float, Model};

fn replay_value<T: Float>(jump: bool, i: &[usize], a: &[T]) -> Result<Vec<T>, Error> {
    let p = common::parts(i, a);
    let m = p.model()?;
    let d = i[0];
    let psi = common::cm(&p.rest[..2 * d]);
    let t = p.rest[2 * d];
    let mut out = common::zeros(d);
    let mut work = common::zeros(if jump { 5 * d * d } else { 4 * d * d });
    let v = if jump {
        T::from_usize(jump_trajectory(&m, &psi, t, &p.rest[2 * d + 1..], &mut out, &mut work)?)
    } else {
        no_jump_evolve(&m, &psi, t, &mut out, &mut work)?
    };
    let mut result = vec![v];
    result.extend(common::flat(&out));
    Ok(result)
}
fn replay_all<T: Float>() {
    let r = common::replay::<T, _>("no_jump_evolve", |_, i, a| replay_value(false, i, a));
    assert_eq!((r.rows, r.error_rows, r.x_rows), (14, 8, 6));
    let r = common::replay::<T, _>("jump_trajectory", |_, i, a| replay_value(true, i, a));
    assert_eq!((r.rows, r.error_rows, r.x_rows), (18, 12, 6));
}
#[test]
fn replay_f64() { replay_all::<f64>(); }
#[test]
fn replay_f32() { replay_all::<f32>(); }
