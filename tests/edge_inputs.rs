//! Every plain numerical call handles special scalars, slice elements and wrong lengths without panic or NaN.
#[cfg(test)]
mod common;
use core::fmt::Debug;
use core::panic::AssertUnwindSafe;
use ricemath_lindblad::qubit::{
    driven_qubit_steady_state as driven, qubit_relaxation as relax,
    qubit_thermal_relaxation as thermal_relax,
};
use ricemath_lindblad::*;
use std::panic::catch_unwind;
const SPECIAL: [f64; 12] = [
    f64::NAN,
    f64::INFINITY,
    f64::NEG_INFINITY,
    0.0,
    -0.0,
    5.0e-324,
    -5.0e-324,
    f64::MIN_POSITIVE,
    f64::MAX,
    f64::MIN,
    1.0,
    -1.0,
];
fn run<R: Debug, E: Debug>(name: &str, a: &[f64], call: impl FnOnce() -> Result<R, E>) {
    let result = catch_unwind(AssertUnwindSafe(call));
    let result = result.unwrap_or_else(|_| panic!("panic in {name}{a:?}"));
    if let Ok(value) = result {
        assert!(
            !a.iter().any(|x| x.is_nan()),
            "{name}{a:?}: NaN was accepted"
        );
        let text = format!("{value:?}");
        assert!(!text.contains("NaN"), "{name}{a:?} gave {text}");
    }
}
type Cn<T> = Complex<T>;
/// Inputs of one call. Each probe changes one field of a valid base.
#[derive(Clone)]
struct V<T: Float> {
    d: usize,
    steps: usize,
    which: usize,
    s: Vec<T>,
    h: Vec<Cn<T>>,
    l: Vec<Cn<T>>,
    h1: Vec<Cn<T>>,
    rho: Vec<Cn<T>>,
    a: Vec<Cn<T>>,
    b: Vec<Cn<T>>,
    psi: Vec<Cn<T>>,
    rates: Vec<T>,
    u: Vec<T>,
}
/// name, scalars (name, valid value, must not be negative), slices, out, rout, work sizes at d = 2.
type Row = (
    &'static str,
    &'static [(&'static str, f64, bool)],
    &'static [&'static str],
    [usize; 3],
    usize,
);
const R: [&str; 1] = ["rho"];
const MODEL: [&str; 3] = ["h", "l", "rates"];
#[rustfmt::skip]
const FUNCTIONS: [Row; 41] = [
    ("qubit_relaxation", &[("gamma1", 0.5, true), ("gamma_phi", 0.25, true), ("omega", 1.0, false), ("t", 1.0, true)], &R, [4, 0, 0], 0),
    ("driven_qubit_steady_state", &[("omega_rabi", 1.0, false), ("detuning", 0.5, false), ("gamma1", 1.0, true), ("gamma_phi", 0.25, true)], &[], [4, 0, 0], 0),
    ("qubit_thermal_relaxation", &[("gamma1", 0.5, true), ("nbar", 0.5, true), ("gamma_phi", 0.25, true), ("omega", 1.0, false), ("t", 1.0, true)], &R, [4, 0, 0], 0),
    ("bloch_vector", &[], &R, [0, 3, 0], 0),
    ("bloch_state", &[("x", 0.0, false), ("y", 0.0, false), ("z", 0.5, false)], &[], [4, 0, 0], 0),
    ("destroy", &[], &[], [4, 0, 0], 1),
    ("create", &[], &[], [4, 0, 0], 1),
    ("number_operator", &[], &[], [4, 0, 0], 1),
    ("spin_z", &[], &[], [4, 0, 0], 1),
    ("spin_raise", &[], &[], [4, 0, 0], 1),
    ("spin_lower", &[], &[], [4, 0, 0], 1),
    ("spin_x", &[], &[], [4, 0, 0], 1),
    ("spin_y", &[], &[], [4, 0, 0], 1),
    ("thermal_state", &[("nbar", 0.5, true)], &[], [4, 0, 0], 1),
    ("coherent_ket", &[("alpha_re", 0.5, false), ("alpha_im", 0.25, false)], &[], [2, 0, 0], 1),
    ("complex_expm", &[("t", 1.0, false)], &["a"], [4, 0, 8], 1),
    ("expectation", &[], &["a", "rho"], [0, 0, 0], 1),
    ("trace_of", &[], &R, [0, 0, 0], 1),
    ("hermiticity_defect", &[], &R, [0, 0, 0], 1),
    ("purity_of", &[], &R, [0, 0, 0], 1),
    ("hermitian_eigenvalues", &[], &["a"], [0, 2, 4], 1),
    ("hermitian_eigensystem", &[], &["a"], [4, 2, 4], 1),
    ("von_neumann_entropy", &[], &R, [0, 0, 6], 1),
    ("trace_distance", &[], &["rho", "b"], [0, 0, 6], 1),
    ("state_fidelity", &[], &["rho", "b"], [0, 0, 16], 1),
    ("lindblad_rhs", &[], &["rho", "h", "l", "rates"], [4, 0, 8], 1),
    ("liouvillian", &[], &MODEL, [16, 0, 4], 1),
    ("effective_hamiltonian", &[], &MODEL, [4, 0, 0], 1),
    ("steady_state", &[], &MODEL, [4, 0, 20], 1),
    ("propagator", &[("t", 1.0, false)], &MODEL, [16, 0, 48], 1),
    ("evolve_exact", &[("t", 1.0, false)], &["rho", "h", "l", "rates"], [4, 0, 64], 1),
    ("evolve_rk4", &[("t", 1.0, false)], &["rho", "h", "l", "rates"], [4, 0, 20], 1),
    ("evolve_rk4_driven", &[("omega", 1.0, false), ("t", 1.0, false)], &["h1", "rho", "h", "l", "rates"], [4, 0, 20], 1),
    ("evolve_adaptive", &[("t", 1.0, true), ("tol", 1.0e-2, true)], &["rho", "h", "l", "rates"], [4, 0, 48], 1),
    ("jump_probabilities", &[], &["psi", "h", "l", "rates"], [0, 1, 0], 1),
    ("apply_jump", &[], &["psi", "h", "l", "rates"], [2, 0, 0], 1),
    ("normalize_ket", &[], &["psi"], [2, 0, 0], 1),
    ("no_jump_evolve", &[("t", 1.0, true)], &["psi", "h", "l", "rates"], [2, 0, 16], 1),
    ("jump_trajectory", &[("t", 1.0, true)], &["psi", "h", "l", "rates", "u"], [2, 0, 20], 1),
    ("two_time_correlation", &[("tau", 1.0, true)], &["a", "b", "rho", "h", "l", "rates"], [0, 0, 72], 1),
    ("correlation_series", &[("dtau", 1.0, true)], &["a", "b", "rho", "h", "l", "rates"], [1, 0, 72], 1),
];
fn base<T: Float>(name: &str) -> V<T> {
    let row = FUNCTIONS.iter().find(|r| r.0 == name).expect("row");
    let m = |x: &[f64]| x.iter().map(|&v| Complex::real(T::from_f64(v))).collect();
    V {
        d: 2,
        steps: 3,
        which: 0,
        s: row.1.iter().map(|s| T::from_f64(s.1)).collect(),
        h: m(&[0.137, 0.0, 0.0, -0.293]),
        l: m(&[0.0, 1.0, 0.0, 0.0]),
        h1: m(&[1.0, 0.0, 0.0, -1.0]),
        rho: m(&[0.0, 0.0, 0.0, 1.0]),
        a: m(&[0.0, 1.0, 1.0, 0.0]),
        b: m(&[0.5, 0.0, 0.0, 0.5]),
        psi: m(&[0.0, 1.0]),
        rates: vec![T::ONE],
        u: vec![T::HALF; 4],
    }
}
fn slice<'a, T: Float>(v: &'a mut V<T>, name: &str) -> &'a mut Vec<Cn<T>> {
    match name {
        "h" => &mut v.h,
        "l" => &mut v.l,
        "a" => &mut v.a,
        "b" => &mut v.b,
        "h1" => &mut v.h1,
        "psi" => &mut v.psi,
        _ => &mut v.rho,
    }
}
type Out<'a, T> = (&'a mut [Cn<T>], &'a mut [T], &'a mut [Cn<T>]);
fn invoke<T: Float>(f: &str, v: &V<T>, (out, rout, work): Out<'_, T>) -> Result<String, Error> {
    use ricemath_lindblad::propagate::{correlation_series, two_time_correlation};
    use ricemath_lindblad::rk4::evolve_rk4_driven;
    use ricemath_lindblad::{
        effective_hamiltonian, evolve_exact, lindblad_rhs, liouvillian, propagator,
    };
    let (d, s) = (v.d, &v.s);
    let m = || Model::new(d, &v.h, &v.l, &v.rates);
    let mut scalar = String::new();
    let result = match f {
        "qubit_relaxation" => relax(s[0], s[1], s[2], &v.rho, s[3], out),
        "qubit_thermal_relaxation" => thermal_relax(s[0], s[1], s[2], s[3], &v.rho, s[4], out),
        "driven_qubit_steady_state" => driven(s[0], s[1], s[2], s[3], out),
        "bloch_vector" => bloch_vector(&v.rho, rout),
        "bloch_state" => bloch_state(s[0], s[1], s[2], out),
        "destroy" => destroy(d, out),
        "create" => create(d, out),
        "number_operator" => number_operator(d, out),
        "spin_z" => spin_z(d, out),
        "spin_raise" => spin_raise(d, out),
        "spin_lower" => spin_lower(d, out),
        "spin_x" => spin_x(d, out),
        "spin_y" => spin_y(d, out),
        "thermal_state" => thermal_state(d, s[0], out),
        "coherent_ket" => coherent_ket(d, Complex::new(s[0], s[1]), out),
        "complex_expm" => complex_expm(d, &v.a, s[0], out, work),
        "expectation" => expectation(d, &v.a, &v.rho).map(|value| scalar = format!("{value:?}")),
        "trace_of" => trace_of(d, &v.rho).map(|value| scalar = format!("{value:?}")),
        "hermiticity_defect" => {
            hermiticity_defect(d, &v.rho).map(|value| scalar = format!("{value:?}"))
        }
        "purity_of" => purity_of(d, &v.rho).map(|value| scalar = format!("{value:?}")),
        "hermitian_eigenvalues" => hermitian_eigenvalues(d, &v.a, rout, work),
        "hermitian_eigensystem" => hermitian_eigensystem(d, &v.a, rout, out, work),
        "von_neumann_entropy" => {
            von_neumann_entropy(d, &v.rho, work).map(|value| scalar = format!("{value:?}"))
        }
        "trace_distance" => {
            trace_distance(d, &v.rho, &v.b, work).map(|value| scalar = format!("{value:?}"))
        }
        "state_fidelity" => {
            state_fidelity(d, &v.rho, &v.b, work).map(|value| scalar = format!("{value:?}"))
        }
        "lindblad_rhs" => lindblad_rhs(&m()?, &v.rho, out, work),
        "liouvillian" => liouvillian(&m()?, out, work),
        "effective_hamiltonian" => effective_hamiltonian(&m()?, out),
        "steady_state" => steady_state(&m()?, out, work),
        "propagator" => propagator(&m()?, s[0], out, work),
        "evolve_exact" => evolve_exact(&m()?, &v.rho, s[0], out, work),
        "evolve_rk4" => evolve_rk4(&m()?, &v.rho, s[0], v.steps, out, work),
        "evolve_rk4_driven" => {
            evolve_rk4_driven(&m()?, &v.h1, s[0], &v.rho, s[1], v.steps, out, work)
        }
        "evolve_adaptive" => evolve_adaptive(&m()?, &v.rho, s[0], s[1], out, work)
            .map(|value| scalar = format!("{value:?}")),
        "jump_probabilities" => {
            jump_probabilities(&m()?, &v.psi, rout).map(|value| scalar = format!("{value:?}"))
        }
        "apply_jump" => apply_jump(&m()?, v.which, &v.psi, out),
        "normalize_ket" => normalize_ket(d, &v.psi, out).map(|value| scalar = format!("{value:?}")),
        "no_jump_evolve" => no_jump_evolve(&m()?, &v.psi, s[0], out, work)
            .map(|value| scalar = format!("{value:?}")),
        "jump_trajectory" => jump_trajectory(&m()?, &v.psi, s[0], &v.u, out, work)
            .map(|value| scalar = format!("{value:?}")),
        "two_time_correlation" => two_time_correlation(&m()?, &v.a, &v.b, &v.rho, s[0], work)
            .map(|value| scalar = format!("{value:?}")),
        "correlation_series" => correlation_series(&m()?, &v.a, &v.b, &v.rho, s[0], out, work),
        other => panic!("not in the dispatcher: {other}"),
    };
    result?;
    Ok(format!("{scalar} {out:?} {rout:?}"))
}

fn probe<T: Float>(row: &Row, v: &V<T>, args: &[f64]) {
    let [o, r, w] = row.3;
    run(row.0, args, || {
        invoke(
            row.0,
            v,
            (
                &mut common::zeros(o),
                &mut vec![T::ZERO; r],
                &mut common::zeros(w),
            ),
        )
    });
}
fn numerical_edges<T: Float>(names: &[&str]) {
    let tiny = T::MIN_POSITIVE * T::EPSILON;
    let special = [
        T::NAN,
        T::INFINITY,
        -T::INFINITY,
        T::ZERO,
        -T::ZERO,
        tiny,
        -tiny,
        T::MIN_POSITIVE,
        T::MAX,
        -T::MAX,
        T::ONE,
        -T::ONE,
    ]
    .map(Float::to_f64);
    for row in FUNCTIONS.iter().filter(|row| names.contains(&row.0)) {
        let good = base::<T>(row.0);
        let [o, r, w] = row.3;
        assert!(
            invoke(
                row.0,
                &good,
                (
                    &mut common::zeros(o),
                    &mut vec![T::ZERO; r],
                    &mut common::zeros(w)
                )
            )
            .is_ok(),
            "{} baseline",
            row.0
        );
        for i in 0..good.s.len() {
            for j in i..good.s.len() {
                for x in special {
                    for (yi, y) in special.into_iter().enumerate() {
                        if i == j && yi != 0 {
                            continue;
                        }
                        let mut v = good.clone();
                        v.s[j] = T::from_f64(y);
                        v.s[i] = T::from_f64(x);
                        let args = if i == j { vec![x] } else { vec![x, y] };
                        probe(row, &v, &args);
                    }
                }
            }
        }
        slice_edges(row, &good, &special);
    }
}
fn slice_edges<T: Float>(row: &Row, good: &V<T>, special: &[f64; 12]) {
    for name in row.2 {
        let n = if *name == "rates" {
            good.rates.len()
        } else if *name == "u" {
            good.u.len()
        } else {
            2 * slice(&mut good.clone(), name).len()
        };
        for i in 0..n {
            for &x in special {
                let mut v = good.clone();
                if *name == "rates" {
                    v.rates[i] = T::from_f64(x);
                } else if *name == "u" {
                    v.u[i] = T::from_f64(x);
                } else {
                    let z = &mut slice(&mut v, name)[i / 2];
                    if i % 2 == 0 {
                        z.re = T::from_f64(x);
                    } else {
                        z.im = T::from_f64(x);
                    }
                }
                probe(row, &v, &[x]);
            }
        }
    }
    for name in row
        .2
        .iter()
        .filter(|name| **name != "rates" && **name != "u")
    {
        let n = slice(&mut good.clone(), name).len();
        for i in 0..n {
            for sign in [-1.0, 1.0] {
                let mut v = good.clone();
                slice(&mut v, name)[i] = Complex::new(T::MAX, T::MAX * T::from_f64(sign));
                probe(row, &v, &[]);
            }
        }
    }
}
#[test]
fn scalar_and_operator_edges() {
    let names = [
        "destroy",
        "create",
        "number_operator",
        "spin_z",
        "spin_raise",
        "spin_lower",
        "spin_x",
        "spin_y",
        "thermal_state",
        "coherent_ket",
        "qubit_relaxation",
        "qubit_thermal_relaxation",
        "driven_qubit_steady_state",
        "bloch_vector",
        "bloch_state",
    ];
    numerical_edges::<f64>(&names);
    numerical_edges::<f32>(&names);
}
#[test]
fn observation_edges() {
    let names = [
        "expectation",
        "trace_of",
        "hermiticity_defect",
        "purity_of",
        "hermitian_eigenvalues",
        "hermitian_eigensystem",
        "von_neumann_entropy",
        "trace_distance",
        "state_fidelity",
    ];
    numerical_edges::<f64>(&names);
    numerical_edges::<f32>(&names);
}
#[test]
fn dynamics_edges() {
    let names = [
        "lindblad_rhs",
        "liouvillian",
        "effective_hamiltonian",
        "steady_state",
        "propagator",
        "evolve_exact",
        "evolve_rk4",
        "evolve_rk4_driven",
        "evolve_adaptive",
        "complex_expm",
        "two_time_correlation",
        "correlation_series",
    ];
    numerical_edges::<f64>(&names);
    numerical_edges::<f32>(&names);
}
#[test]
fn jump_edges() {
    let names = [
        "normalize_ket",
        "jump_probabilities",
        "apply_jump",
        "no_jump_evolve",
        "jump_trajectory",
    ];
    numerical_edges::<f64>(&names);
    numerical_edges::<f32>(&names);
}
#[test]
fn integer_edges_and_wrong_lengths() {
    for row in &FUNCTIONS {
        let good = base::<f64>(row.0);
        if row.4 != 0 {
            for d in [usize::MIN, usize::MAX, 1, MAX_DIM + 1] {
                probe(row, &V { d, ..good.clone() }, &[]);
            }
        }
        if row.0.contains("rk4") {
            for steps in [usize::MIN, usize::MAX, 1_048_577] {
                probe(
                    row,
                    &V {
                        steps,
                        ..good.clone()
                    },
                    &[],
                );
            }
        }
        if row.0 == "apply_jump" {
            for which in [usize::MIN, usize::MAX, 1] {
                probe(
                    row,
                    &V {
                        which,
                        ..good.clone()
                    },
                    &[],
                );
            }
        }
        for name in row.2 {
            for length in [0, 1, 5] {
                let mut v = good.clone();
                if *name == "rates" {
                    v.rates.resize(length, 1.0);
                } else if *name == "u" {
                    v.u.resize(length, 0.5);
                } else {
                    slice(&mut v, name).resize(length, Complex::zero());
                }
                probe(row, &v, &[]);
            }
        }
        for k in 0..3 {
            for length in [0, 1] {
                let [mut o, mut r, mut w] = row.3;
                match k {
                    0 => o = length,
                    1 => r = length,
                    _ => w = length,
                }
                run(row.0, &[], || {
                    invoke(
                        row.0,
                        &good,
                        (
                            &mut common::zeros(o),
                            &mut vec![0.0; r],
                            &mut common::zeros(w),
                        ),
                    )
                });
            }
        }
    }
}
#[test]
fn model_methods() {
    let h = [Complex::<f64>::zero(); 4];
    let m = Model::new(2, &h, &[], &[]).unwrap();
    assert_eq!(m.dim(), 2);
    assert_eq!(m.jump_count(), 0);
    assert_eq!(m.hamiltonian(), h);
    for k in [usize::MIN, usize::MAX, usize::MAX / 4] {
        run("Model::jump", &[], || Ok::<_, Error>(m.jump(k)));
        run("Model::rate", &[], || Ok::<_, Error>(m.rate(k)));
    }
    for x in SPECIAL {
        run("Model::new", &[x], || {
            Model::new(1, &[Complex::real(x)], &[], &[]).map(|m| m.dim())
        });
        run("Model::new", &[x], || {
            Model::new(1, &[Complex::zero()], &[Complex::real(x)], &[0.7]).map(|m| m.dim())
        });
        run("Model::new", &[x], || {
            Model::new(1, &[Complex::zero()], &[Complex::one()], &[x]).map(|m| m.dim())
        });
    }
}
// not here: batch_kernel: reports the selected kernel name without numerical input.
// not here: force_scalar_kernel: boolean control, exercised in tests/batch.rs.

// not here: version: C metadata has no numerical input; capi/tests/replay.rs checks it.
// not here: error_kind: C status classification; capi/tests/replay.rs checks its integer domain.
// not here: error_kind_name: C status text; capi/tests/replay.rs checks it.
// Complex operations deliberately follow unchecked IEEE arithmetic, as documented in
// docs/methods/complex.md (each Range and errors paragraph); only these calls permit NaN.
#[test]
fn complex_ieee_edges() {
    for x in SPECIAL {
        for y in SPECIAL {
            for s in SPECIAL {
                let result = catch_unwind(|| {
                    let a = Complex::new(x, y);
                    (
                        Complex::real(x),
                        Complex::<f64>::zero(),
                        Complex::<f64>::one(),
                        a.conj(),
                        a.norm_sqr(),
                        a.abs(),
                        a.scale(s),
                        a.div_real(s),
                        a.mul_neg_i(),
                        a.max_part(),
                        a.is_finite(),
                    )
                });
                assert!(
                    result.is_ok(),
                    "complex methods panicked: {x:?},{y:?},{s:?}"
                );
            }
        }
    }
}
#[test]
fn batch_edges() {
    for x in SPECIAL {
        for y in SPECIAL {
            for z in SPECIAL {
                run("bloch_state_batch", &[x, y, z], || {
                    let mut out = [Complex::zero(); 4];
                    batch::bloch_state_batch(&[x], &[y], &[z], &mut out).map(|()| out)
                });
            }
        }
    }
    for row in &FUNCTIONS {
        if row.0 == "driven_qubit_steady_state" {
            for i in 0..4 {
                for x in SPECIAL {
                    let mut a = [0.713, 0.319, 0.617, 0.193];
                    a[i] = x;
                    run("driven_qubit_steady_state_batch", &a, || {
                        let mut out = [Complex::zero(); 4];
                        batch::driven_qubit_steady_state_batch(
                            &[a[0]],
                            &[a[1]],
                            &[a[2]],
                            &[a[3]],
                            &mut out,
                        )
                        .map(|()| out)
                    });
                }
            }
        }
    }
    for i in 0..8 {
        for x in SPECIAL {
            run("bloch_vector_batch", &[x], || {
                let mut rho = [
                    Complex::real(0.5),
                    Complex::zero(),
                    Complex::zero(),
                    Complex::real(0.5),
                ];
                if i % 2 == 0 {
                    rho[i / 2].re = x;
                } else {
                    rho[i / 2].im = x;
                }
                let mut out = [0.0; 3];
                batch::bloch_vector_batch(&rho, &mut out).map(|()| out)
            });
        }
    }
    run(
        "driven_qubit_steady_state_batch",
        &[0.0, f64::from_bits(1)],
        || {
            let mut out = [Complex::zero(); 32];
            batch::driven_qubit_steady_state_batch(
                &[0.0; 8],
                &[0.5; 8],
                &[f64::from_bits(1); 8],
                &[0.25; 8],
                &mut out,
            )
            .map(|()| out)
        },
    );
    assert!(batch::bloch_state_batch(&[0.1], &[], &[0.3], &mut []).is_err());
    assert!(batch::bloch_vector_batch::<f64>(&[], &mut [0.0; 3]).is_err());
    assert!(batch::driven_qubit_steady_state_batch(&[0.1], &[], &[0.3], &[0.2], &mut []).is_err());
}

#[test]
fn finite_products_cannot_leak_nan() {
    let z = Complex::<f64>::zero();
    let huge = Complex::new(f64::MAX, f64::MAX);
    assert!(matches!(
        expectation(1, &[huge], &[huge]),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(purity_of(1, &[huge]), Err(Error::NoValue { .. })));
    let h = [z];
    let jumps = [huge];
    let rates = [0.0];
    let model = Model::new(1, &h, &jumps, &rates).unwrap();
    assert!(matches!(
        jump_probabilities(&model, &[huge], &mut [0.0]),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        apply_jump(&model, 0, &[huge], &mut [z]),
        Err(Error::NoValue { .. })
    ));
    let closed = Model::new(1, &h, &[], &[]).unwrap();
    assert!(matches!(
        two_time_correlation(&closed, &[huge], &[huge], &[huge], 0.317, &mut [z; 6]),
        Err(Error::NoValue { .. })
    ));
}
