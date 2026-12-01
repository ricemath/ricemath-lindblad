//! Steady-state fixture replay and route P checks.
#[cfg(test)]
mod common;

use ricemath_lindblad::generator::lindblad_rhs;
use ricemath_lindblad::steady::steady_state;
use ricemath_lindblad::{Complex, Error, Float, Model};

fn replay_all<T: Float>() {
    let r = common::replay::<T, _>("steady_state", |_, i, a| {
        let p = common::parts(i, a);
        let m = p.model()?;
        let d = i[0];
        let mut out = common::zeros(d * d);
        let mut work = common::zeros(d * d * d * d + d * d);
        steady_state(&m, &mut out, &mut work)?;
        Ok(common::flat(&out))
    });
    assert_eq!((r.rows, r.error_rows, r.x_rows), (18, 8, 10));
}

#[test]
fn replay_f64() {
    replay_all::<f64>();
}

#[test]
fn replay_f32() {
    replay_all::<f32>();
}

fn real<T: Float>(x: f64) -> Complex<T> {
    Complex::real(T::from_f64(x))
}

/// Driven damped qubit: `H = 0.5 sigma_z + 0.25 sigma_x`, decay 0.75, dephasing 0.125.
fn driven_qubit<T: Float>() -> (Vec<Complex<T>>, Vec<Complex<T>>, Vec<T>) {
    let z = Complex::zero();
    let h = vec![real(-0.5), real(0.25), real(0.25), real(0.5)];
    let mut jumps = vec![z; 8];
    jumps[1] = Complex::one();
    jumps[4] = real(-1.0);
    jumps[7] = Complex::one();
    let rates = vec![T::from_f64(0.75), T::from_f64(0.125)];
    (h, jumps, rates)
}

fn solve<T: Float>(
    d: usize,
    h: &[Complex<T>],
    jumps: &[Complex<T>],
    rates: &[T],
) -> Vec<Complex<T>> {
    let model = Model::new(d, h, jumps, rates).unwrap();
    let n = d * d;
    let mut out = common::zeros(n);
    let mut work = common::zeros(n * n + n);
    steady_state(&model, &mut out, &mut work).unwrap();
    out
}

fn frobenius<T: Float>(a: &[Complex<T>]) -> T {
    let mut sum = T::ZERO;
    for z in a {
        sum = sum + z.norm_sqr();
    }
    sum.sqrt()
}

/// Term size `|H| |rho| + sum gamma |L|^2 |rho|`, and at least 1.
fn term_scale<T: Float>(
    h: &[Complex<T>],
    jumps: &[Complex<T>],
    rates: &[T],
    rho: &[Complex<T>],
) -> T {
    let rho_norm = frobenius(rho);
    let mut term = frobenius(h) * rho_norm;
    let dd = rho.len();
    for (k, rate) in rates.iter().enumerate() {
        let ln = frobenius(&jumps[k * dd..(k + 1) * dd]);
        term = term + *rate * ln * ln * rho_norm;
    }
    term.max(T::ONE)
}

/// Given a driven qubit, when the steady state is computed, then `L(rho)`, the trace and
/// Hermiticity meet the route P bounds.
fn driven_properties<T: Float>() {
    let (h, jumps, rates) = driven_qubit::<T>();
    let rho = solve(2, &h, &jumps, &rates);
    let n = T::from_usize(4);
    let trace = rho[0] + rho[3];
    let trace_bound = (T::from_usize(16) * T::EPSILON * n).to_f64();
    assert!(common::within(
        (trace - Complex::one()).abs().to_f64(),
        trace_bound
    ));
    let herm_bound = (T::from_usize(64) * T::EPSILON * n).to_f64();
    for i in 0..2 {
        for j in 0..2 {
            let defect = (rho[i * 2 + j] - rho[j * 2 + i].conj()).abs();
            assert!(common::within(defect.to_f64(), herm_bound));
        }
    }
    let model = Model::new(2, &h, &jumps, &rates).unwrap();
    let mut rhs = common::zeros(4);
    let mut rhs_work = common::zeros(8);
    lindblad_rhs(&model, &rho, &mut rhs, &mut rhs_work).unwrap();
    let limit =
        (T::from_usize(64) * T::EPSILON * n * term_scale(&h, &jumps, &rates, &rho)).to_f64();
    for z in &rhs {
        assert!(common::within(z.abs().to_f64(), limit));
    }
}

/// Weights `w_n = q^n`, `q = nbar / (1 + nbar)`, normalized over `d` levels.
fn thermal_weights<T: Float>(d: usize, nbar: T) -> Vec<T> {
    let q = nbar / (T::ONE + nbar);
    let mut w = vec![T::ONE; d];
    let mut sum = T::ZERO;
    let mut next = T::ONE;
    for weight in &mut w {
        *weight = next;
        sum = sum + *weight;
        next = next * q;
    }
    for weight in &mut w {
        *weight = *weight / sum;
    }
    w
}

/// Number operator, `a` and `a^dagger`, rates `gamma(nbar+1)` and `gamma nbar`.
fn damped_oscillator<T: Float>(d: usize, nbar: T) -> (Vec<Complex<T>>, Vec<Complex<T>>, Vec<T>) {
    let mut number = common::zeros(d * d);
    let mut lower = common::zeros(d * d);
    let mut raise = common::zeros(d * d);
    for level in 0..d {
        number[level * d + level] = Complex::real(T::from_usize(level));
    }
    for level in 1..d {
        let s = Complex::real(T::from_usize(level).sqrt());
        lower[(level - 1) * d + level] = s;
        raise[level * d + (level - 1)] = s;
    }
    let mut jumps = lower;
    jumps.extend_from_slice(&raise);
    let gamma = T::ONE;
    let rates = vec![gamma * (T::ONE + nbar), gamma * nbar];
    (number, jumps, rates)
}

/// Given a damped oscillator at occupation `nbar`, when solved, then the state matches the
/// truncated thermal formula within `256 eps`.
fn thermal_matches_formula<T: Float>() {
    let d = 4;
    let nbar = T::HALF;
    let (h, jumps, rates) = damped_oscillator::<T>(d, nbar);
    let rho = solve(d, &h, &jumps, &rates);
    let p = thermal_weights::<T>(d, nbar);
    let bound = (T::from_usize(256) * T::EPSILON).to_f64();
    for i in 0..d {
        for j in 0..d {
            let expect = if i == j {
                Complex::real(p[i])
            } else {
                Complex::zero()
            };
            assert!(common::within(
                (rho[i * d + j] - expect).abs().to_f64(),
                bound
            ));
        }
    }
}

fn assert_no_value<T: Float>(model: &Model<'_, T>) {
    let n = model.dim() * model.dim();
    let mut out = common::zeros(n);
    let mut work = common::zeros(n * n + n);
    let err = steady_state(model, &mut out, &mut work).unwrap_err();
    assert!(matches!(err, Error::NoValue { .. }));
}

/// Given a closed qubit and pure dephasing, when solved, then the steady state is not unique.
fn singular_models<T: Float>() {
    let z = Complex::<T>::zero();
    let closed_h = [Complex::real(-T::HALF), z, z, Complex::real(T::HALF)];
    assert_no_value(&Model::new(2, &closed_h, &[], &[]).unwrap());
    let sz = [Complex::real(-T::ONE), z, z, Complex::one()];
    assert_no_value(&Model::new(2, &[z; 4], &sz, &[T::ONE]).unwrap());
}

/// Given a short `work` or `out`, when solved, then the error names that argument.
fn short_slices<T: Float>() {
    let (h, jumps, rates) = driven_qubit::<T>();
    let model = Model::new(2, &h, &jumps, &rates).unwrap();
    let mut out = common::zeros(4);
    let mut short_work = common::zeros(19);
    let err = steady_state(&model, &mut out, &mut short_work).unwrap_err();
    assert!(matches!(err, Error::InvalidInput { name: "work", .. }));
    let mut long_work = common::zeros(20);
    let err = steady_state(&model, &mut out[..3], &mut long_work).unwrap_err();
    assert!(matches!(err, Error::InvalidInput { name: "out", .. }));
}

fn properties<T: Float>() {
    driven_properties::<T>();
    thermal_matches_formula::<T>();
    singular_models::<T>();
    short_slices::<T>();
}

#[test]
fn route_p_f64() {
    properties::<f64>();
}

#[test]
fn route_p_f32() {
    properties::<f32>();
}

fn qubit_flat<T: Float>() -> Vec<T> {
    let (h, jumps, rates) = driven_qubit::<T>();
    common::flat(&solve(2, &h, &jumps, &rates))
}

/// Given the driven qubit, when solved in `f32` and `f64`, then they agree within `4096 eps`
/// of `f32`.
#[test]
fn precisions_agree() {
    for (a, b) in qubit_flat::<f32>().iter().zip(qubit_flat::<f64>()) {
        let scale = b.abs().max(1.0);
        assert!(common::within(
            (a.to_f64() - b).abs(),
            4096.0 * common::eps::<f32>() * scale
        ));
    }
}
