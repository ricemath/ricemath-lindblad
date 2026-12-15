//! Tests of the batch functions: each lane has the bits or the error of the scalar function.

#[cfg(test)]
mod common;

use ricemath_lindblad::batch::{
    BatchError, batch_kernel, bloch_state_batch, bloch_vector_batch,
    driven_qubit_steady_state_batch, force_scalar_kernel,
};
use ricemath_lindblad::qubit::{bloch_state, bloch_vector, driven_qubit_steady_state};
use ricemath_lindblad::{Complex, Error, Float};

fn bits<T: Float>(v: T) -> u64 {
    v.to_f64().to_bits()
}

fn same<T: Float>(a: &[Complex<T>], b: &[Complex<T>]) -> bool {
    a.len() == b.len()
        && a.iter()
            .zip(b)
            .all(|(p, q)| bits(p.re) == bits(q.re) && bits(p.im) == bits(q.im))
}

fn fixture_rows<T: Float>() {
    let steady = common::replay::<T, _>("driven_qubit_steady_state", |_, _, a| {
        let (mut one, mut many) = (common::zeros::<T>(4), common::zeros::<T>(4));
        let scalar = driven_qubit_steady_state(a[0], a[1], a[2], a[3], &mut one);
        let batch =
            driven_qubit_steady_state_batch(&a[0..1], &a[1..2], &a[2..3], &a[3..4], &mut many);
        match (scalar, batch) {
            (Ok(()), Ok(())) => assert!(same(&one, &many)),
            (Err(e), Err(BatchError::Lane { index: 0, error })) => assert_eq!(e, error),
            _ => panic!("scalar and batch disagree"),
        }
        scalar?;
        Ok(common::flat(&many))
    });
    assert!(steady.rows > 0);
}

#[test]
fn fixture_rows_f64() {
    fixture_rows::<f64>();
}

#[test]
fn fixture_rows_f32() {
    fixture_rows::<f32>();
}

fn inputs<T: Float>(n: usize) -> [Vec<T>; 4] {
    let make = |k: f64| -> Vec<T> {
        (0..n)
            .map(|i| T::from_f64(k + 0.03125 * f64::from(u8::try_from(i % 97).unwrap_or(0))))
            .collect()
    };
    [make(0.25), make(-0.5), make(1.0), make(0.125)]
}

fn lanes<T: Float>() {
    for n in [0_usize, 1, 63, 64, 65, 200] {
        let [w, d, g, p] = inputs::<T>(n);
        let mut got = common::zeros::<T>(4 * n);
        let mut want = common::zeros::<T>(4 * n);
        driven_qubit_steady_state_batch(&w, &d, &g, &p, &mut got).unwrap();
        for (i, o) in want.chunks_exact_mut(4).enumerate() {
            driven_qubit_steady_state(w[i], d[i], g[i], p[i], o).unwrap();
        }
        assert!(same(&got, &want), "driven, n = {n}");
        let x: Vec<T> = w.iter().map(|v| *v * T::HALF).collect();
        let y: Vec<T> = d.iter().map(|v| *v * T::HALF).collect();
        let z: Vec<T> = g.iter().map(|v| -*v * T::HALF).collect();
        bloch_state_batch(&x, &y, &z, &mut got).unwrap();
        for (i, o) in want.chunks_exact_mut(4).enumerate() {
            bloch_state(x[i], y[i], z[i], o).unwrap();
        }
        assert!(same(&got, &want), "state, n = {n}");
        let mut batch = vec![T::ZERO; 3 * n];
        bloch_vector_batch(&want, &mut batch).unwrap();
        for (r, o) in want.chunks_exact(4).zip(batch.chunks_exact(3)) {
            let mut one = [T::ZERO; 3];
            bloch_vector(r, &mut one).unwrap();
            assert!(o.iter().zip(&one).all(|(a, b)| bits(*a) == bits(*b)));
        }
    }
}

#[test]
fn lane_counts_f64() {
    lanes::<f64>();
}

#[test]
fn lane_counts_f32() {
    lanes::<f32>();
}

#[test]
fn bad_lane_is_alone() {
    for bad in [f64::NAN, f64::INFINITY, -1.0] {
        let n = 70;
        let [w, d, mut g, p] = inputs::<f64>(n);
        g[66] = bad;
        let mut got = common::zeros::<f64>(4 * n);
        let err = driven_qubit_steady_state_batch(&w, &d, &g, &p, &mut got).unwrap_err();
        let mut one = common::zeros::<f64>(4);
        let scalar = driven_qubit_steady_state(w[66], d[66], g[66], p[66], &mut one).unwrap_err();
        assert_eq!(
            err,
            BatchError::Lane {
                index: 66,
                error: scalar
            }
        );
        for i in (0..n).filter(|i| *i != 66) {
            driven_qubit_steady_state(w[i], d[i], g[i], p[i], &mut one).unwrap();
            assert!(same(&got[4 * i..4 * i + 4], &one));
        }
        assert!(same(&got[264..268], &[Complex::zero(); 4]));
    }
    let mut out = [Complex::<f64>::zero(); 4];
    let err = bloch_state_batch(&[f64::NAN], &[0.0], &[0.0], &mut out).unwrap_err();
    assert!(matches!(
        err,
        BatchError::Lane {
            index: 0,
            error: Error::InvalidInput { .. }
        }
    ));
}

#[test]
fn length_errors_write_nothing() {
    let sentinel = Complex::new(7.0_f64, 7.0);
    let mut out = [sentinel; 8];
    let one = [0.5_f64; 2];
    let short = [0.5_f64; 1];
    let cases = [
        bloch_state_batch(&one, &short, &one, &mut out),
        bloch_state_batch(&one, &one, &short, &mut out),
        bloch_state_batch(&one, &one, &one, &mut out[..7]),
        driven_qubit_steady_state_batch(&one, &short, &one, &one, &mut out),
        driven_qubit_steady_state_batch(&one, &one, &short, &one, &mut out),
        driven_qubit_steady_state_batch(&one, &one, &one, &short, &mut out),
        driven_qubit_steady_state_batch(&one, &one, &one, &one, &mut out[..4]),
    ];
    for c in cases {
        assert!(matches!(c, Err(BatchError::Length { .. })));
    }
    assert!(out.iter().all(|z| z.re.to_bits() == 7.0_f64.to_bits()));
    let mut v = [7.0_f64; 6];
    let e = bloch_vector_batch(&out[..4], &mut v);
    assert!(matches!(e, Err(BatchError::Length { name: "rho", .. })));
    let e = bloch_vector_batch(&out, &mut v[..5]);
    assert!(matches!(e, Err(BatchError::Length { name: "out", .. })));
    assert!(v.iter().all(|a| a.to_bits() == 7.0_f64.to_bits()));
}

/// The default kernel and the forced scalar kernel give the same bits, with and without AVX2.
#[test]
fn kernels_agree_bit_for_bit() {
    let [w, d, g, p] = inputs::<f64>(203);
    let run = || {
        let mut a = common::zeros::<f64>(4 * 203);
        driven_qubit_steady_state_batch(&w, &d, &g, &p, &mut a).unwrap();
        let mut s = common::zeros::<f64>(4 * 203);
        bloch_state_batch(&w, &d, &g, &mut s).unwrap();
        let mut v = vec![0.0; 3 * 203];
        bloch_vector_batch(&a, &mut v).unwrap();
        (a, s, v)
    };
    force_scalar_kernel(false);
    #[cfg(all(feature = "simd", target_arch = "x86_64", feature = "std"))]
    assert_eq!(
        batch_kernel() == "avx2",
        std::is_x86_feature_detected!("avx2")
    );
    let auto = run();
    force_scalar_kernel(true);
    assert_eq!(batch_kernel(), "scalar");
    let forced = run();
    force_scalar_kernel(false);
    assert!(same(&auto.0, &forced.0) && same(&auto.1, &forced.1));
    assert!(
        auto.2
            .iter()
            .zip(&forced.2)
            .all(|(a, b)| bits(*a) == bits(*b))
    );
}

/// A bad lane inside a group of four runs through the scalar path and the others stay complete.
#[test]
fn bad_lane_inside_a_group() {
    force_scalar_kernel(false);
    let [w, d, mut g, p] = inputs::<f64>(12);
    g[5] = f64::NAN;
    let mut got = common::zeros::<f64>(48);
    let err = driven_qubit_steady_state_batch(&w, &d, &g, &p, &mut got).unwrap_err();
    assert!(matches!(err, BatchError::Lane { index: 5, .. }));
    let mut one = common::zeros::<f64>(4);
    for i in (0..12).filter(|i| *i != 5) {
        driven_qubit_steady_state(w[i], d[i], g[i], p[i], &mut one).unwrap();
        assert!(same(&got[4 * i..4 * i + 4], &one));
    }
}

#[test]
fn kernel_name() {
    let name = batch_kernel();
    if cfg!(all(feature = "simd", target_arch = "x86_64")) {
        assert!(name == "avx2" || name == "scalar");
    } else if cfg!(all(feature = "simd", target_arch = "aarch64")) {
        assert_eq!(name, "neon");
    } else {
        assert_eq!(name, "scalar");
    }
}
