//! Checks of the fixture files themselves: both files hold every function of the plan, the
//! tolerance factors have their floor, and the hard cases of `PLAN.md` have rows.

#[cfg(test)]
mod common;

use common::{Table, num, nums};
use ricemath_lindblad::Float;

const PLAN: [&str; 25] = [
    "apply_jump",
    "coherent_ket",
    "complex_expm",
    "create",
    "destroy",
    "driven_qubit_steady_state",
    "effective_hamiltonian",
    "evolve_adaptive",
    "evolve_exact",
    "evolve_rk4",
    "expectation",
    "hermiticity_defect",
    "jump_probabilities",
    "jump_trajectory",
    "lindblad_rhs",
    "liouvillian",
    "no_jump_evolve",
    "normalize_ket",
    "number_operator",
    "propagator",
    "purity_of",
    "qubit_relaxation",
    "steady_state",
    "thermal_state",
    "trace_of",
];

fn names<T: Float>() -> Vec<String> {
    let t = Table::read::<T>();
    let c = t.col("function");
    let mut v: Vec<String> = t.rows.iter().map(|r| r[c].clone()).collect();
    v.sort();
    v.dedup();
    v
}

#[test]
fn both_files_hold_the_plan() {
    assert_eq!(names::<f64>(), PLAN, "values.tsv");
    assert_eq!(names::<f32>(), PLAN, "values_f32.tsv");
}

#[test]
fn value_rows_have_a_bound_and_error_rows_have_none() {
    for t in [Table::read::<f64>(), Table::read::<f32>()] {
        let (e, o, s, k) = (t.col("error"), t.col("o"), t.col("scale"), t.col("k"));
        for r in &t.rows {
            if r[e] == "-" {
                assert!(num(&r[k]) >= 32.0, "{}: {r:?}", t.name);
                let top = nums(&r[o]).iter().fold(1.0_f64, |m, v| m.max(v.abs()));
                assert!(num(&r[s]) >= top, "{}: {r:?}", t.name);
            } else {
                assert!(r[o] == "-" && r[k] == "-", "{}: {r:?}", t.name);
                assert!(
                    r[e] == "NoValue" || r[e].starts_with("InvalidInput:"),
                    "{}: {r:?}",
                    t.name
                );
            }
        }
    }
}

/// True when `function` has a value row (or an error row when `error` is set) of `case`.
fn has_case(t: &Table, function: &str, case: &str, error: bool) -> bool {
    let (f, c, e) = (t.col("function"), t.col("case"), t.col("error"));
    t.rows
        .iter()
        .any(|r| r[f] == function && r[c] == case && (r[e] != "-") == error)
}

/// The hard cases of `PLAN.md` have rows in both files: the right side at a steady state
/// (cancellation) and with scaled rates; the exponential of a unitary generator, of a stiff
/// Liouvillian and of a large norm, and its overflow; a steady state that is not unique; a
/// ket of tiny and huge entries; large coherent amplitudes; the driven qubit with rates of
/// 2^70; small and long relaxation times; a stiff adaptive evolution; jump trajectories with
/// and without a jump, and with too few uniforms.
#[test]
fn the_hard_cases_have_rows() {
    for t in [Table::read::<f64>(), Table::read::<f32>()] {
        let n = &t.name;
        for (function, case, error) in [
            ("lindblad_rhs", "steady", false),
            ("lindblad_rhs", "scaled", false),
            ("complex_expm", "unitary", false),
            ("complex_expm", "stiff", false),
            ("complex_expm", "large_norm", false),
            ("complex_expm", "overflow", true),
            ("steady_state", "not_unique", true),
            ("steady_state", "ratio", false),
            ("normalize_ket", "tiny", false),
            ("normalize_ket", "huge", false),
            ("coherent_ket", "large", false),
            ("thermal_state", "large", false),
            ("driven_qubit_steady_state", "scaled", false),
            ("qubit_relaxation", "small", false),
            ("qubit_relaxation", "long", false),
            ("evolve_adaptive", "stiff", false),
            ("evolve_exact", "stiff", false),
            ("jump_trajectory", "no_jump", false),
            ("jump_trajectory", "one_jump", false),
            ("jump_trajectory", "ran_out", true),
        ] {
            assert!(has_case(&t, function, case, error), "{n} {function} {case}");
        }
    }
}
