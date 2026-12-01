//! The replay helper accepts the oracle and rejects wrong results: each `should_panic` test
//! gives the helper a broken result and expects the panic with the list of failed rows. The
//! accept tests feed the helper the fixture values themselves (no function of the crate), so
//! they prove that the bounds of the fixtures hold for exact data, for every function of the
//! plan.

#[cfg(test)]
mod common;

use std::collections::HashMap;

use common::Table;
use ricemath_lindblad::generator::{effective_hamiltonian, lindblad_rhs};
use ricemath_lindblad::{Complex, Error, Float};

fn rhs<T: Float>(i: &[usize], a: &[T]) -> Result<Vec<T>, Error> {
    let p = common::parts(i, a);
    let m = p.model()?;
    let d = i[0];
    let mut out = common::zeros(d * d);
    let mut work = common::zeros(2 * d * d);
    lindblad_rhs(&m, &common::cm(&p.rest), &mut out, &mut work)?;
    Ok(common::flat(&out))
}

fn heff<T: Float>(i: &[usize], a: &[T]) -> Result<Vec<T>, Error> {
    let p = common::parts(i, a);
    let m = p.model()?;
    let mut out = common::zeros(i[0] * i[0]);
    effective_hamiltonian(&m, &mut out)?;
    Ok(common::flat(&out))
}

fn bad(name: &'static str) -> Error {
    Error::InvalidInput {
        name,
        reason: "test",
    }
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_value_off_by_a_small_factor() {
    common::replay::<f64, _>("lindblad_rhs", |_, i, a| {
        rhs(i, a).map(|v| v.iter().map(|x| x * (1.0 + 1e-12)).collect())
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_an_f32_value_off_by_a_small_factor() {
    common::replay::<f32, _>("effective_hamiltonian", |_, i, a| {
        heff(i, a).map(|v| v.iter().map(|x| x * (1.0 + 1e-5)).collect())
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_missing_input_check() {
    common::replay::<f64, _>("lindblad_rhs", |_, i, a| {
        if i[0] == 0 {
            return Ok(vec![0.0]);
        }
        rhs(i, a)
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_wrong_error_name() {
    common::replay::<f64, _>("effective_hamiltonian", |_, i, a| {
        heff(i, a).map_err(|_| bad("x"))
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_result_of_the_wrong_length() {
    common::replay::<f64, _>("lindblad_rhs", |_, i, a| {
        rhs(i, a).map(|mut v| {
            v.push(0.0);
            v
        })
    });
}

/// The norm of a ket by `sqrt(sum |psi_i|^2)` without the scaling by a power of two of the
/// stub doc of `jumps`: in `f32` the squares of the rows `huge` overflow and those of `tiny`
/// underflow, so the replay rejects it (the input checks are the stated ones).
#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_the_unscaled_norm_in_f32() {
    common::replay::<f32, _>("normalize_ket", |_, i, a| {
        let d = i[0];
        if d == 0 {
            return Err(bad("d"));
        }
        if a.len() != 2 * d || a.iter().any(|v| !v.is_finite()) {
            return Err(bad("psi"));
        }
        let s: f32 = a.iter().map(|v| v * v).sum();
        if s <= 0.0 {
            return Err(Error::NoValue { reason: "test" });
        }
        let r = s.sqrt();
        let mut out = vec![r];
        out.extend(a.iter().map(|v| v / r));
        Ok(out)
    });
}

/// The steady state of the driven qubit without the scaling of the stub doc of `qubit`: in
/// `f32` the rows `scaled` (rates of 2^70 and 2^-70) overflow or underflow.
#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_the_unscaled_driven_qubit_in_f32() {
    common::replay::<f32, _>("driven_qubit_steady_state", |_, _, a| {
        let (w, de, g1, gp) = (a[0], a[1], a[2], a[3]);
        if !w.is_finite() {
            return Err(bad("omega_rabi"));
        }
        if !de.is_finite() {
            return Err(bad("detuning"));
        }
        if g1.is_nan() || g1 <= 0.0 || g1.is_infinite() {
            return Err(bad("gamma1"));
        }
        if gp.is_nan() || gp < 0.0 || gp.is_infinite() {
            return Err(bad("gamma_phi"));
        }
        let g2 = g1 / 2.0 + gp;
        let q = g2 * g2 + de * de;
        let ww = w * w * g2;
        let den = (g1 * q + ww) * 2.0;
        let (re, im) = (-(w * g1 * de) / den, -(w * g1 * g2) / den);
        Ok(vec![
            (g1 * q * 2.0 + ww) / den,
            0.0,
            re,
            -im,
            re,
            im,
            ww / den,
            0.0,
        ])
    });
}

type Key = (String, String, String, Vec<u64>);

/// The fixture result of each row, by (function, variant, ints, bits of the arguments).
struct Oracle {
    map: HashMap<Key, Result<Vec<f64>, String>>,
}

impl Oracle {
    fn new<T: Float>() -> Self {
        let t = Table::read::<T>();
        let (f, v, i, a, e, o) = (
            t.col("function"),
            t.col("variant"),
            t.col("ints"),
            t.col("args"),
            t.col("error"),
            t.col("o"),
        );
        let mut map = HashMap::new();
        for r in &t.rows {
            let key: Vec<u64> = common::args::<T>(&r[a])
                .iter()
                .map(|x| x.to_f64().to_bits())
                .collect();
            let want = if r[e] == "-" {
                Ok(common::nums(&r[o]))
            } else {
                Err(r[e].clone())
            };
            map.insert((r[f].clone(), r[v].clone(), r[i].clone(), key), want);
        }
        Self { map }
    }

    fn get<T: Float>(
        &self,
        function: &str,
        variant: &str,
        ints: &[usize],
        args: &[T],
    ) -> Result<Vec<T>, Error> {
        let ints = if ints.is_empty() {
            "-".to_string()
        } else {
            ints.iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join(";")
        };
        let key = (
            function.to_string(),
            variant.to_string(),
            ints,
            args.iter().map(|x| x.to_f64().to_bits()).collect(),
        );
        match self.map.get(&key) {
            Some(Ok(x)) => Ok(x.iter().map(|v| T::from_f64(*v)).collect()),
            Some(Err(e)) => match e.strip_prefix("InvalidInput:") {
                Some(name) => Err(Error::InvalidInput {
                    name: Box::leak(name.to_string().into_boxed_str()),
                    reason: "fixture",
                }),
                None => Err(Error::NoValue { reason: "fixture" }),
            },
            None => panic!("no fixture row {key:?}"),
        }
    }
}

fn helpers_accept_the_oracle<T: Float>() -> (usize, usize) {
    let oracle = Oracle::new::<T>();
    let t = Table::read::<T>();
    let fcol = t.col("function");
    let mut names: Vec<String> = t.rows.iter().map(|r| r[fcol].clone()).collect();
    names.sort();
    names.dedup();
    let mut rows = 0;
    for function in &names {
        let r = common::replay::<T, _>(function, |v, i, a| oracle.get(function, v, i, a));
        rows += r.rows;
        // The f64 file holds the oracle as f64 values; the rounding to f32 is half a unit.
        assert!(r.worst <= 0.5, "{function}: {}", r.worst);
    }
    (names.len(), rows)
}

#[test]
fn helpers_accept_the_f64_oracle() {
    let (functions, rows) = helpers_accept_the_oracle::<f64>();
    assert_eq!(functions, 25);
    assert_eq!(rows, Table::read::<f64>().rows.len());
}

#[test]
fn helpers_accept_the_f32_oracle() {
    let (functions, rows) = helpers_accept_the_oracle::<f32>();
    assert_eq!(functions, 25);
    assert_eq!(rows, Table::read::<f32>().rows.len());
}

/// A row of the f32 file holds f32 values: the arguments round-trip through f32.
#[test]
fn f32_arguments_are_f32_values() {
    let t = Table::read::<f32>();
    let a = t.col("args");
    for r in &t.rows {
        for v in common::args::<f64>(&r[a]) {
            let back = <f32 as Float>::from_f64(v).to_f64();
            assert!(v.is_nan() || back.to_bits() == v.to_bits(), "{v}");
        }
    }
}

/// Every row of this crate has the variant `-`; the closures of the test files ignore it.
#[test]
fn variants_are_empty() {
    let t = Table::read::<f64>();
    let v = t.col("variant");
    assert!(t.rows.iter().all(|r| r[v] == "-"));
    assert!(Complex::<f64>::one().is_finite());
}
