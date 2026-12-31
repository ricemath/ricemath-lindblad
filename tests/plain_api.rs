//! Plain-call results captured before implementation changes, in both precisions.
#[cfg(test)]
mod common;
use core::fmt::Debug;
use ricemath_lindblad::batch::{
    bloch_state_batch, bloch_vector_batch, driven_qubit_steady_state_batch,
};
use ricemath_lindblad::*;
use std::collections::BTreeMap;

macro_rules! pins {
    ($($call:expr;)+) => { [$((stringify!($call), text(&$call))),+] };
}
fn text(value: &impl Debug) -> String {
    format!("{value:?}")
}
fn with<T: Clone, R>(out: &[T], call: impl FnOnce(&mut [T]) -> R) -> (R, Vec<T>) {
    let mut out = out.to_vec();
    (call(&mut out), out)
}
fn table(text: &str) -> BTreeMap<String, String> {
    text.lines()
        .filter_map(|line| line.split_once('\t'))
        .map(|(call, result)| (call.to_string(), result.to_string()))
        .collect()
}
fn changes(old: &str, new: &str) -> Vec<String> {
    let new = table(new);
    table(old)
        .into_iter()
        .filter(|(call, result)| new.get(call) != Some(result))
        .map(|(call, result)| format!("{call}: was {result}, is {:?}", new.get(&call)))
        .collect()
}
fn first_calls<T: Float>() -> Vec<(&'static str, String)> {
    let f = T::from_f64;
    let z = Complex::<T>::zero();
    let a = Complex::new(f(0.317), f(-0.219));
    let h = [
        Complex::real(f(0.137)),
        a,
        a.conj(),
        Complex::real(f(-0.293)),
    ];
    let lower = [z, Complex::real(f(0.813)), z, z];
    let rates = [f(0.713)];
    let m = Model::new(2, &h, &lower, &rates).unwrap();
    let rho = [
        Complex::real(f(0.613)),
        a.scale(f(0.3)),
        a.conj().scale(f(0.3)),
        Complex::real(f(0.387)),
    ];
    let psi = [a, Complex::new(f(-0.413), f(0.719))];
    pins! {
        Model::new(2, &h, &lower, &rates);
        m.dim();
        m.jump_count();
        m.hamiltonian();
        m.jump(0);
        m.rate(0);
        with(&[z; 9], |out| destroy(3, out));
        with(&[z; 9], |out| create(3, out));
        with(&[z; 9], |out| number_operator(3, out));
        with(&[z; 9], |out| spin_z(3, out));
        with(&[z; 9], |out| spin_raise(3, out));
        with(&[z; 9], |out| spin_lower(3, out));
        with(&[z; 9], |out| spin_x(3, out));
        with(&[z; 9], |out| spin_y(3, out));
        with(&[z; 9], |out| thermal_state(3, f(0.713), out));
        with(&[z; 3], |out| coherent_ket(3, a, out));
        expectation(2, &h, &rho);
        trace_of(2, &rho);
        hermiticity_defect(2, &rho);
        purity_of(2, &rho);
        with(&[T::ZERO; 2], |out| hermitian_eigenvalues(2, &h, out, &mut [z; 4]));
        with(&[z; 4], |out| { let mut values = [T::ZERO; 2]; let result = hermitian_eigensystem(2, &h, &mut values, out, &mut [z; 4]); (result, values) });
        von_neumann_entropy(2, &rho, &mut [z; 6]);
        trace_distance(2, &rho, &h, &mut [z; 6]);
        state_fidelity(2, &rho, &rho, &mut [z; 16]);
        with(&[z; 4], |out| lindblad_rhs(&m, &rho, out, &mut [z; 8]));
        with(&[z; 16], |out| liouvillian(&m, out, &mut [z; 4]));
        with(&[z; 4], |out| effective_hamiltonian(&m, out));
        with(&[z; 4], |out| complex_expm(2, &h, f(0.173), out, &mut [z; 8]));
        with(&[z; 16], |out| propagator(&m, f(0.173), out, &mut [z; 64]));
        with(&[z; 4], |out| evolve_exact(&m, &rho, f(0.173), out, &mut [z; 64]));
        with(&[z; 4], |out| evolve_rk4(&m, &rho, f(0.173), 7, out, &mut [z; 20]));
        with(&[z; 4], |out| evolve_rk4_driven(&m, &h, f(0.319), &rho, f(0.173), 7, out, &mut [z; 20]));
        with(&[z; 4], |out| evolve_adaptive(&m, &rho, f(0.173), f(0.0001), out, &mut [z; 48]));
        with(&[z; 4], |out| steady_state(&m, out, &mut [z; 20]));
        two_time_correlation(&m, &h, &h, &rho, f(0.173), &mut [z; 72]);
        with(&[z; 3], |out| correlation_series(&m, &h, &h, &rho, f(0.173), out, &mut [z; 72]));
        with(&[z; 4], |out| qubit_relaxation(f(0.713), f(0.193), f(-0.319), &rho, f(0.173), out));
        with(&[z; 4], |out| qubit_thermal_relaxation(f(0.713), f(0.217), f(0.193), f(-0.319), &rho, f(0.173), out));
        with(&[z; 4], |out| driven_qubit_steady_state(f(0.731), f(-0.319), f(0.713), f(0.193), out));
        with(&[z; 4], |out| bloch_state(f(0.137), f(-0.293), f(0.317), out));
        with(&[T::ZERO; 3], |out| bloch_vector(&rho, out));
        with(&[z; 2], |out| normalize_ket(2, &psi, out));
        with(&[T::ZERO; 1], |out| jump_probabilities(&m, &psi, out));
        with(&[z; 2], |out| apply_jump(&m, 0, &psi, out));
        with(&[z; 2], |out| no_jump_evolve(&m, &psi, f(0.173), out, &mut [z; 16]));
        with(&[z; 2], |out| jump_trajectory(&m, &psi, f(0.173), &[f(0.019), f(0.317), f(0.219)], out, &mut [z; 22]));
        with(&[z; 4], |out| bloch_state_batch(&[f(0.137)], &[f(-0.293)], &[f(0.317)], out));
        with(&[T::ZERO; 3], |out| bloch_vector_batch(&rho, out));
        with(&[z; 4], |out| driven_qubit_steady_state_batch(&[f(0.731)], &[f(-0.319)], &[f(0.713)], &[f(0.193)], out));
    }.to_vec()
}
fn other_calls<T: Float>() -> Vec<(&'static str, String)> {
    let f = T::from_f64;
    let a = Complex::new(f(0.317), f(-0.219));
    pins! {
        Complex::new(f(0.317), f(-0.219));
        Complex::real(f(-0.713));
        Complex::<T>::zero();
        Complex::<T>::one();
        a.conj();
        a.norm_sqr();
        a.abs();
        a.scale(f(0.731));
        a.div_real(f(-0.337));
        a.mul_neg_i();
        a.max_part();
        a.is_finite();
    }
    .to_vec()
}
fn calls() -> String {
    let mut out = String::new();
    for (precision, calls) in [
        ("f64", [first_calls::<f64>(), other_calls::<f64>()].concat()),
        ("f32", [first_calls::<f32>(), other_calls::<f32>()].concat()),
    ] {
        for (call, result) in calls {
            let call: Vec<&str> = call.split_whitespace().collect();
            out += &(precision.to_string() + " " + &call.join(" ") + "\t" + &result + "\n");
        }
    }
    out
}
#[test]
fn the_plain_calls_and_their_bits_are_unchanged() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/plain_api.tsv");
    if std::env::var_os("WRITE_PINS").is_some() {
        std::fs::write(path, calls()).unwrap();
    }
    let old = std::fs::read_to_string(path).unwrap();
    assert!(
        table(&old).len() > 80,
        "the baseline must contain more than 80 distinct calls"
    );
    let changed = changes(&old, &calls());
    assert!(changed.is_empty(), "{}", changed.join("\n"));
}
#[test]
fn a_changed_or_absent_call_is_named() {
    assert_eq!(
        changes("f(1.0)\t2.0\n", "f(1.0)\t2.0\ng(1.0)\t3.0\n"),
        [""; 0]
    );
    for new in ["f(1.0)\t2.0000000000000004\n", ""] {
        assert!(changes("f(1.0)\t2.0\n", new)[0].starts_with("f(1.0): was 2.0"));
    }
}
#[test]
fn the_version_of_libm_is_exact() {
    let cargo = include_str!("../Cargo.toml");
    assert!(
        cargo.contains("\"=0.2.16\""),
        "libm needs `=0.2.16` in Cargo.toml"
    );
}

// not here: batch_kernel: returns a kernel name; tests/batch.rs checks it.
// not here: force_scalar_kernel: boolean control tested in tests/batch.rs.
// not here: version: C ABI metadata; capi/tests/replay.rs checks it.
// not here: error_kind: C status classification tested in capi/tests/replay.rs.
// not here: error_kind_name: C status text tested in capi/tests/replay.rs.
