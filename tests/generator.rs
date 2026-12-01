//! Tests of the generator (seed): the replay of every fixture row of `lindblad_rhs`,
//! `liouvillian` and `effective_hamiltonian` with the routes O and X, and the route P
//! properties.

#[cfg(test)]
mod common;

use ricemath_lindblad::generator::{effective_hamiltonian, lindblad_rhs, liouvillian};
use ricemath_lindblad::{Complex, Error, Float, Model};

fn rhs<T: Float>(i: &[usize], a: &[T]) -> Result<Vec<T>, Error> {
    let p = common::parts(i, a);
    let m = p.model()?;
    let d = i[0];
    let mut out = common::zeros(d * d);
    let mut work = common::zeros(2 * d * d);
    lindblad_rhs(&m, &common::cm(&p.rest), &mut out, &mut work)?;
    Ok(common::flat(&out))
}

fn liou<T: Float>(i: &[usize], a: &[T]) -> Result<Vec<T>, Error> {
    let p = common::parts(i, a);
    let m = p.model()?;
    let d = i[0];
    let mut out = common::zeros(d * d * d * d);
    let mut work = common::zeros(d * d);
    liouvillian(&m, &mut out, &mut work)?;
    Ok(common::flat(&out))
}

fn heff<T: Float>(i: &[usize], a: &[T]) -> Result<Vec<T>, Error> {
    let p = common::parts(i, a);
    let m = p.model()?;
    let mut out = common::zeros(i[0] * i[0]);
    effective_hamiltonian(&m, &mut out)?;
    Ok(common::flat(&out))
}

fn replay_all<T: Float>() -> [(usize, usize, usize); 3] {
    let a = common::replay::<T, _>("lindblad_rhs", |_, i, a| rhs(i, a));
    let b = common::replay::<T, _>("liouvillian", |_, i, a| liou(i, a));
    let c = common::replay::<T, _>("effective_hamiltonian", |_, i, a| heff(i, a));
    [
        (a.rows, a.error_rows, a.x_rows),
        (b.rows, b.error_rows, b.x_rows),
        (c.rows, c.error_rows, c.x_rows),
    ]
}

#[test]
fn replay_f64() {
    assert_eq!(replay_all::<f64>(), [(23, 8, 15), (16, 6, 10), (18, 6, 12)]);
}

#[test]
fn replay_f32() {
    assert_eq!(replay_all::<f32>(), [(23, 8, 15), (16, 6, 10), (18, 6, 12)]);
}

fn c(re: f64, im: f64) -> Complex<f64> {
    Complex::new(re, im)
}

/// A 3-level model with a drive, a decay, a pumping and a dephasing (dyadic numbers).
fn three_level() -> (Vec<Complex<f64>>, Vec<Complex<f64>>, Vec<f64>) {
    let z = c(0.0, 0.0);
    let h = vec![
        c(0.5, 0.0),
        c(0.25, -0.125),
        z,
        c(0.25, 0.125),
        c(-0.25, 0.0),
        c(0.0, 0.5),
        z,
        c(0.0, -0.5),
        c(1.0, 0.0),
    ];
    let mut jumps = vec![z; 27];
    jumps[1] = c(1.0, 0.0); // |0><1|
    jumps[9 + 5] = c(0.5, 0.25); // |1><2|
    for (k, v) in [0.0, 1.0, 2.0].iter().enumerate() {
        jumps[18 + 4 * k] = c(*v, 0.0);
    }
    (h, jumps, vec![0.75, 0.5, 0.125])
}

fn state3() -> Vec<Complex<f64>> {
    vec![
        c(0.5, 0.0),
        c(0.125, 0.0625),
        c(0.0, -0.125),
        c(0.125, -0.0625),
        c(0.25, 0.0),
        c(0.0625, 0.0),
        c(0.0, 0.125),
        c(0.0625, 0.0),
        c(0.25, 0.0),
    ]
}

/// Route P: `L(rho)` keeps the trace (its trace is 0) and the Hermiticity (it is Hermitian
/// for a Hermitian `rho`).
#[test]
fn right_side_keeps_trace_and_hermiticity() {
    let (h, jumps, rates) = three_level();
    let m = Model::new(3, &h, &jumps, &rates).unwrap();
    let mut out = vec![c(0.0, 0.0); 9];
    let mut work = vec![c(0.0, 0.0); 18];
    lindblad_rhs(&m, &state3(), &mut out, &mut work).unwrap();
    let trace = out[0] + out[4] + out[8];
    assert!(trace.abs() < 8.0 * f64::EPSILON);
    for i in 0..3 {
        for j in 0..3 {
            assert!((out[i * 3 + j] - out[j * 3 + i].conj()).abs() < 8.0 * f64::EPSILON);
        }
    }
}

/// Route P: column `k d + l` of the Liouvillian is `vec(L(E_kl))`, and the Liouvillian
/// applied to `vec(rho)` is `vec(L(rho))`.
#[test]
fn liouvillian_columns_are_the_right_side_of_the_basis() {
    let (h, jumps, rates) = three_level();
    let m = Model::new(3, &h, &jumps, &rates).unwrap();
    let mut s = vec![c(0.0, 0.0); 81];
    let mut work = vec![c(0.0, 0.0); 18];
    liouvillian(&m, &mut s, &mut work).unwrap();
    for col in 0..9 {
        let mut e = vec![c(0.0, 0.0); 9];
        e[col] = c(1.0, 0.0);
        let mut out = vec![c(0.0, 0.0); 9];
        lindblad_rhs(&m, &e, &mut out, &mut work).unwrap();
        for r in 0..9 {
            assert!((s[r * 9 + col] - out[r]).abs() < 8.0 * f64::EPSILON);
        }
    }
    let rho = state3();
    let mut out = vec![c(0.0, 0.0); 9];
    lindblad_rhs(&m, &rho, &mut out, &mut work).unwrap();
    for r in 0..9 {
        let v = (0..9).fold(c(0.0, 0.0), |acc, k| acc + s[r * 9 + k] * rho[k]);
        assert!((v - out[r]).abs() < 16.0 * f64::EPSILON);
    }
}

/// Route P: `H_eff - H_eff^dagger = -i sum gamma L^dagger L` and the Hermitian part of
/// `H_eff` is `H`; f32 agrees with f64.
#[test]
fn effective_hamiltonian_parts() {
    let (h, jumps, rates) = three_level();
    let m = Model::new(3, &h, &jumps, &rates).unwrap();
    let mut out = vec![c(0.0, 0.0); 9];
    effective_hamiltonian(&m, &mut out).unwrap();
    let mut n = [c(0.0, 0.0); 9];
    for (k, g) in rates.iter().enumerate() {
        let l = &jumps[9 * k..9 * (k + 1)];
        for i in 0..3 {
            for j in 0..3 {
                let v = (0..3).fold(c(0.0, 0.0), |acc, q| {
                    acc + l[q * 3 + i].conj() * l[q * 3 + j]
                });
                n[i * 3 + j] = n[i * 3 + j] + v.scale(*g);
            }
        }
    }
    for i in 0..3 {
        for j in 0..3 {
            let anti = out[i * 3 + j] - out[j * 3 + i].conj();
            assert!((anti - n[i * 3 + j].mul_neg_i()).abs() < 8.0 * f64::EPSILON);
            let herm = (out[i * 3 + j] + out[j * 3 + i].conj()).scale(0.5);
            assert!((herm - h[i * 3 + j]).abs() < 8.0 * f64::EPSILON);
        }
    }
    let ham32: Vec<Complex<f32>> = h
        .iter()
        .map(|z| {
            Complex::new(
                <f32 as Float>::from_f64(z.re),
                <f32 as Float>::from_f64(z.im),
            )
        })
        .collect();
    let jmp32: Vec<Complex<f32>> = jumps
        .iter()
        .map(|z| {
            Complex::new(
                <f32 as Float>::from_f64(z.re),
                <f32 as Float>::from_f64(z.im),
            )
        })
        .collect();
    let rates32: Vec<f32> = rates.iter().map(|g| <f32 as Float>::from_f64(*g)).collect();
    let model32 = Model::new(3, &ham32, &jmp32, &rates32).unwrap();
    let mut out32 = vec![Complex::<f32>::zero(); 9];
    effective_hamiltonian(&model32, &mut out32).unwrap();
    for (a, b) in out32.iter().zip(&out) {
        assert!(common::close(a.re, <f32 as Float>::from_f64(b.re), 16.0));
        assert!(common::close(a.im, <f32 as Float>::from_f64(b.im), 16.0));
    }
}

/// The input checks come first, in the order of the arguments: the model is checked by
/// `Model::new`, then the state, then the output and work slices.
#[test]
fn errors_name_the_first_bad_argument() {
    let (h, jumps, rates) = three_level();
    assert!(matches!(
        Model::new(3, &h, &jumps[..26], &rates),
        Err(Error::InvalidInput { name: "jumps", .. })
    ));
    let m = Model::new(3, &h, &jumps, &rates).unwrap();
    let mut out = vec![c(0.0, 0.0); 9];
    let mut work = vec![c(0.0, 0.0); 17];
    let mut bad = state3();
    bad[4] = c(f64::NAN, 0.0);
    assert!(matches!(
        lindblad_rhs(&m, &bad, &mut out, &mut work),
        Err(Error::InvalidInput { name: "rho", .. })
    ));
    assert!(matches!(
        lindblad_rhs(&m, &state3(), &mut out, &mut work),
        Err(Error::InvalidInput { name: "work", .. })
    ));
}
