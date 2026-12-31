//! Fixed-seed laws for every calculating module, with 2000 cases per law.
#[cfg(test)]
mod common;
use ricemath_lindblad::*;
const CASES: u32 = 2000;
struct Random(u64);
impl Random {
    fn number(&mut self, low: f64, high: f64) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        let top = u32::try_from(self.0 >> 32).unwrap();
        low + (high - low) * f64::from(top) / 4_294_967_296.0
    }
}
fn law<const N: usize>(seed: u64, limits: [(f64, f64); N], check: impl Fn([f64; N])) {
    let mut random = Random(seed);
    for _ in 0..CASES {
        check(limits.map(|(low, high)| random.number(low, high)));
    }
}
fn close(what: &str, got: f64, want: f64, tolerance: f64) {
    assert!(
        (got - want).abs() <= tolerance * want.abs().max(1.0),
        "{what}: {got:e}, not {want:e}"
    );
}
// C8 uses eps*max(1, term size); 32 eps is the observe/operator/qubit fixture bound
// in docs/validation-report.json. All tested states and parameters below have scale <= 1.
const ROUNDING: f64 = 32.0 * f64::EPSILON;
#[test]
fn float_complex_model_and_operator_identities() {
    law(13, [(0.01, 0.9), (-0.4, 0.4)], |[x, y]| {
        let z = Complex::new(x, y);
        assert_eq!(z.conj().conj(), z);
        close("Float log/exp", Float::exp(Float::ln(x)), x, ROUNDING);
        close("complex norm", z.abs() * z.abs(), z.norm_sqr(), ROUNDING);
        let mut ket = [Complex::zero(); 4];
        coherent_ket(4, z, &mut ket).unwrap();
        close(
            "coherent norm",
            ket.iter().map(|v| v.norm_sqr()).sum(),
            1.0,
            ROUNDING,
        );
        let mut rho = [Complex::zero(); 16];
        thermal_state(4, x, &mut rho).unwrap();
        close(
            "thermal trace",
            trace_of(4, &rho).unwrap().re,
            1.0,
            ROUNDING,
        );
        let mut lower = [Complex::<f64>::zero(); 16];
        let mut upper = lower;
        destroy(4, &mut lower).unwrap();
        create(4, &mut upper).unwrap();
        for i in 0..4 {
            for j in 0..4 {
                assert_eq!(lower[i * 4 + j], upper[j * 4 + i].conj());
            }
        }
        let h = [Complex::real(x)];
        let rates = [x];
        let jumps = [z];
        let m = Model::new(1, &h, &jumps, &rates).unwrap();
        assert_eq!(m.dim(), 1);
        assert_eq!(m.jump_count(), 1);
        assert_eq!(m.rate(0).to_bits(), x.to_bits());
    });
}
#[test]
fn qubit_observe_and_batch_round_trips() {
    law(29, [(-0.4, 0.4); 3], |[x, y, z]| {
        let mut rho = [Complex::zero(); 4];
        bloch_state(x, y, z, &mut rho).unwrap();
        let mut vector = [0.0; 3];
        bloch_vector(&rho, &mut vector).unwrap();
        for (got, want) in vector.into_iter().zip([x, y, z]) {
            close("Bloch inverse", got, want, ROUNDING);
        }
        close(
            "purity",
            purity_of(2, &rho).unwrap(),
            (1.0 + x * x + y * y + z * z) / 2.0,
            ROUNDING,
        );
        close(
            "Hermiticity",
            hermiticity_defect(2, &rho).unwrap(),
            0.0,
            ROUNDING,
        );
        let mut batch = [Complex::zero(); 4];
        batch::bloch_state_batch(&[x], &[y], &[z], &mut batch).unwrap();
        assert_eq!(batch, rho);
    });
}
#[test]
fn exponential_and_propagation_semigroups() {
    law(43, [(0.01, 0.3), (0.01, 0.3), (-0.4, 0.4)], |[t, s, a]| {
        let z = Complex::zero();
        let h = [Complex::real(a), z, z, Complex::real(-a)];
        let m = Model::new(2, &h, &[], &[]).unwrap();
        let input = [
            Complex::real(0.6),
            Complex::new(0.1, 0.2),
            Complex::new(0.1, -0.2),
            Complex::real(0.4),
        ];
        let (mut first, mut twice, mut once) = ([z; 4], [z; 4], [z; 4]);
        evolve_exact(&m, &input, t, &mut first, &mut [z; 64]).unwrap();
        evolve_exact(&m, &first, s, &mut twice, &mut [z; 64]).unwrap();
        evolve_exact(&m, &input, t + s, &mut once, &mut [z; 64]).unwrap();
        // Three propagator evaluations accumulate the per-call 32 eps bound.
        for (p, q) in twice.iter().zip(once) {
            close("propagate semigroup", (*p - q).abs(), 0.0, 3.0 * ROUNDING);
        }
        let matrix = [Complex::new(a, a * 0.3)];
        let mut out = [z];
        complex_expm(1, &matrix, t, &mut out, &mut [z; 2]).unwrap();
        let e = out[0];
        complex_expm(1, &matrix, -t, &mut out, &mut [z; 2]).unwrap();
        close(
            "expm inverse",
            (e * out[0] - Complex::one()).abs(),
            0.0,
            2.0 * ROUNDING,
        );
    });
}
#[test]
fn generator_integrators_and_steady_state_keep_trace() {
    law(
        61,
        [(0.1, 0.8), (0.01, 0.3), (0.1, 0.9)],
        |[rate, t, population]| {
            let z = Complex::zero();
            let h = [z; 4];
            let jump = [z, Complex::one(), z, z];
            let rates = [rate];
            let m = Model::new(2, &h, &jump, &rates).unwrap();
            let rho = [
                Complex::real(1.0 - population),
                z,
                z,
                Complex::real(population),
            ];
            let mut out = [z; 4];
            lindblad_rhs(&m, &rho, &mut out, &mut [z; 8]).unwrap();
            close(
                "generator trace",
                trace_of(2, &out).unwrap().abs(),
                0.0,
                ROUNDING,
            );
            evolve_rk4(&m, &rho, t, 4, &mut out, &mut [z; 20]).unwrap();
            close("RK4 trace", trace_of(2, &out).unwrap().re, 1.0, ROUNDING);
            evolve_adaptive(&m, &rho, t, 1e-8, &mut out, &mut [z; 48]).unwrap();
            close(
                "adaptive trace",
                trace_of(2, &out).unwrap().re,
                1.0,
                ROUNDING,
            );
            steady_state(&m, &mut out, &mut [z; 20]).unwrap();
            let stationary = out;
            lindblad_rhs(&m, &stationary, &mut out, &mut [z; 8]).unwrap();
            for v in out {
                close("steady residual", v.abs(), 0.0, ROUNDING);
            }
        },
    );
}
#[test]
fn jump_normalization_and_survival_laws() {
    law(83, [(0.1, 0.8), (0.01, 0.3), (0.1, 0.9)], |[rate, t, a]| {
        let z = Complex::zero();
        let h = [z; 4];
        let lower = [z, Complex::one(), z, z];
        let rates = [rate];
        let m = Model::new(2, &h, &lower, &rates).unwrap();
        let psi = [Complex::new(a, -a * 0.3), Complex::one()];
        let mut out = [z; 2];
        normalize_ket(2, &psi, &mut out).unwrap();
        close(
            "normalization",
            out.iter().map(|v| v.norm_sqr()).sum(),
            1.0,
            ROUNDING,
        );
        let survival = no_jump_evolve(&m, &[z, Complex::one()], t, &mut out, &mut [z; 16]).unwrap();
        close("survival", survival, Float::exp(-rate * t), 2.0 * ROUNDING);
        apply_jump(&m, 0, &psi, &mut out).unwrap();
        close("jump norm", out[0].norm_sqr(), 1.0, ROUNDING);
        let closed = Model::new(2, &h, &[], &[]).unwrap();
        let count =
            jump_trajectory(&closed, &psi, t, &[0.317, 0.719], &mut out, &mut [z; 20]).unwrap();
        assert_eq!(count, 0);
        close(
            "trajectory norm",
            out.iter().map(|v| v.norm_sqr()).sum(),
            1.0,
            ROUNDING,
        );
    });
}
