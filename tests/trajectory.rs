//! Replay and property tests for quantum jump trajectories.
#[cfg(test)]
mod common;
use ricemath_lindblad::trajectory::{jump_trajectory, no_jump_evolve};
use ricemath_lindblad::{Complex, Error, Float, Model};

fn replay_value<T: Float>(jump: bool, i: &[usize], a: &[T]) -> Result<Vec<T>, Error> {
    let p = common::parts(i, a);
    let m = p.model()?;
    let d = i[0];
    let (ket, tail) = if jump {
        common::split(&p.rest, 2 * d)
    } else {
        common::split_tail(&p.rest, 1)
    };
    let psi = common::cm(ket);
    let t = tail[0];
    let mut out = common::zeros(d);
    let mut work = common::zeros(if jump { 5 * d * d } else { 4 * d * d });
    let v = if jump {
        T::from_usize(jump_trajectory(
            &m,
            &psi,
            t,
            &p.rest[2 * d + 1..],
            &mut out,
            &mut work,
        )?)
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
fn replay_f64() {
    replay_all::<f64>();
}
#[test]
fn replay_f32() {
    replay_all::<f32>();
}

fn properties<T: Float>() {
    let z = Complex::zero();
    let h = [z; 4];
    let lower = [z, Complex::one(), z, z];
    let rates = [T::ONE];
    let m = Model::new(2, &h, &lower, &rates).unwrap();
    let psi = [z, Complex::one()];
    let mut out = [z; 3];
    let mut work = [z; 21];
    out[2] = Complex::real(T::from_usize(7));
    let mut previous = T::ONE;
    for time in [0.0, 0.25, 1.0, 4.0] {
        let t = T::from_f64(time);
        let q = no_jump_evolve(&m, &psi, t, &mut out, &mut work).unwrap();
        assert!(q <= previous + T::EPSILON);
        assert!(common::close(q, (-t).exp(), 64.0));
        previous = q;
    }
    for uniforms in [[0.1, 0.2, 0.3], [0.9, 0.4, 0.5]] {
        let u = uniforms.map(T::from_f64);
        jump_trajectory(&m, &psi, T::ONE, &u, &mut out, &mut work).unwrap();
        assert!(common::close(
            out[0].norm_sqr() + out[1].norm_sqr(),
            T::ONE,
            16.0
        ));
        assert!(common::close(out[2].re, T::from_usize(7), 0.0));
    }
    for u in [
        vec![],
        vec![T::from_f64(0.9)],
        vec![T::from_f64(0.9), T::HALF],
    ] {
        assert!(matches!(
            jump_trajectory(&m, &psi, T::ONE, &u, &mut out, &mut work),
            Err(Error::NoValue { .. })
        ));
    }
    for u in [T::ZERO, T::ONE, T::NAN, T::INFINITY] {
        assert!(matches!(
            jump_trajectory(&m, &psi, T::ZERO, &[T::HALF, u], &mut out, &mut work),
            Err(Error::InvalidInput {
                name: "uniforms",
                ..
            })
        ));
    }
    let h = [Complex::real(T::ONE), z, z, Complex::real(-T::ONE)];
    let closed = Model::new(2, &h, &[], &[]).unwrap();
    let initial = [Complex::real(T::from_usize(2)), z];
    let count =
        jump_trajectory(&closed, &initial, T::ONE, &[T::HALF], &mut out, &mut work).unwrap();
    assert_eq!(count, 0);
    assert!(common::close(out[0].re, T::ONE.cos(), 16.0));
    assert!(common::close(out[0].im, -T::ONE.sin(), 16.0));
    assert!(out[1].abs() <= T::EPSILON);
}
#[test]
fn decay_normalization_closed_system_and_errors() {
    properties::<f32>();
    properties::<f64>();
}

#[test]
fn ensemble_matches_decay_density() {
    let z = Complex::zero();
    let h = [z; 4];
    let lower = [z, Complex::one(), z, z];
    let m = Model::new(2, &h, &lower, &[1.0_f64]).unwrap();
    let mut seed = 12345_u32;
    let mut rho = [z; 4];
    for _ in 0..2000 {
        let u = core::array::from_fn::<_, 3, _>(|_| {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (f64::from(seed) + 0.5) / 4_294_967_296.0
        });
        let mut out = [z; 2];
        jump_trajectory(&m, &[z, Complex::one()], 1.0, &u, &mut out, &mut [z; 20]).unwrap();
        for i in 0..2 {
            for j in 0..2 {
                rho[2 * i + j] = rho[2 * i + j] + (out[i] * out[j].conj()).scale(1.0 / 2000.0);
            }
        }
    }
    let excited = Float::exp(-1.0_f64);
    for (actual, expected) in rho.iter().zip([1.0 - excited, 0.0, 0.0, excited]) {
        assert!((*actual - Complex::real(expected)).abs() < 0.05);
    }
}

#[test]
fn fixture_precision_agrees() {
    let table = common::Table::read::<f64>();
    for row in &table.rows {
        if row[table.col("error")] != "-" {
            continue;
        }
        let name = &row[table.col("function")];
        if name != "no_jump_evolve" && name != "jump_trajectory" {
            continue;
        }
        let ints = common::ints(&row[table.col("ints")]);
        let args = &row[table.col("args")];
        let a = replay_value::<f64>(name == "jump_trajectory", &ints, &common::args(args)).unwrap();
        let b = replay_value::<f32>(name == "jump_trajectory", &ints, &common::args(args)).unwrap();
        if name == "jump_trajectory" {
            assert!(common::close(a[0], f64::from(b[0]), 0.0));
        }
        for (x, y) in a.iter().zip(&b) {
            assert!(
                (x - f64::from(*y)).abs() <= 128.0 * f64::from(f32::EPSILON) * x.abs().max(1.0)
            );
        }
    }
}
