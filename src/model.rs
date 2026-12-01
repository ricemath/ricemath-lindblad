//! The open-system model: the Hamiltonian, the jump operators and their rates.
//!
//! Design point C6 (`PLAN.md`). [`Model::new`] checks the inputs once; every function that
//! takes a `&Model` trusts them. The model holds caller slices and copies nothing.

use crate::complex::Complex;
use crate::error::{Error, check_hermitian, check_nonneg, check_range, check_values};
use crate::float::Float;
use crate::matrix::get;
use crate::types::MAX_DIM;

/// A Lindblad model of dimension `d`: the Hamiltonian `H` (Hermitian, `d x d`, row-major),
/// `m` jump operators `L_k` (each `d x d`, row-major, one block after the other) and their
/// rates `gamma_k >= 0`. The master equation is
///
/// `d rho / dt = -i [H, rho] + sum_k gamma_k (L_k rho L_k^dagger - (1/2) {L_k^dagger L_k, rho})`
///
/// with `hbar = 1`: the time unit is the inverse of the unit of `H` and of the rates.
///
/// The functions read only the lower triangle and the real diagonal of `H` (design point C7).
#[derive(Clone, Copy, Debug)]
pub struct Model<'a, T> {
    d: usize,
    h: &'a [Complex<T>],
    jumps: &'a [Complex<T>],
    rates: &'a [T],
}

impl<'a, T: Float> Model<'a, T> {
    /// Checks the inputs and makes the model. The number of jump operators is
    /// `m = rates.len()` (0 is allowed: a closed system).
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] `"d"` for `d` outside `1..=MAX_DIM`; `"h"` for a length other
    /// than `d * d`, a NaN or infinite entry, or a matrix that is not Hermitian; `"jumps"` for a
    /// length other than `m * d * d` or a NaN or infinite entry; `"rates"` for a NaN, infinite
    /// or negative rate.
    ///
    /// # Example
    ///
    /// ```
    /// use ricemath_lindblad::{Complex, Model};
    /// // A qubit (basis |g>, |e>) with H = 0 and the decay |e> -> |g> at the rate 0.5.
    /// let z = Complex::zero();
    /// let h = [z; 4];
    /// let lower = [z, Complex::one(), z, z];
    /// let model = Model::new(2, &h, &lower, &[0.5_f64]).unwrap();
    /// assert_eq!(model.jump_count(), 1);
    /// ```
    pub fn new(
        d: usize,
        h: &'a [Complex<T>],
        jumps: &'a [Complex<T>],
        rates: &'a [T],
    ) -> Result<Self, Error> {
        check_range("d", d, 1, MAX_DIM)?;
        check_hermitian("h", d, h)?;
        check_values("jumps", jumps, rates.len() * d * d)?;
        for g in rates {
            check_nonneg("rates", *g)?;
        }
        Ok(Self { d, h, jumps, rates })
    }

    /// The dimension `d`.
    #[must_use]
    pub fn dim(&self) -> usize {
        self.d
    }

    /// The number of jump operators `m`.
    #[must_use]
    pub fn jump_count(&self) -> usize {
        self.rates.len()
    }

    /// The Hamiltonian as given (`d * d` entries).
    #[must_use]
    pub fn hamiltonian(&self) -> &'a [Complex<T>] {
        self.h
    }

    /// The jump operator `k` (`d * d` entries); an empty slice for `k >= m`.
    #[must_use]
    pub fn jump(&self, k: usize) -> &'a [Complex<T>] {
        let dd = self.d * self.d;
        self.jumps.get(k * dd..(k + 1) * dd).unwrap_or(&[])
    }

    /// The rate `gamma_k`; 0 for `k >= m`.
    #[must_use]
    pub fn rate(&self, k: usize) -> T {
        get(self.rates, k)
    }
}

#[cfg(test)]
mod tests {
    use super::Model;
    use crate::complex::Complex;
    use crate::error::Error;
    use crate::float::Float;

    #[test]
    fn accessors() {
        let z = Complex::<f64>::zero();
        let h = [Complex::real(1.0), z, z, Complex::real(-1.0)];
        let jumps = [
            z,
            Complex::one(),
            z,
            z,
            Complex::one(),
            z,
            z,
            Complex::one(),
        ];
        let m = Model::new(2, &h, &jumps, &[0.5, 0.0]).unwrap();
        assert_eq!(m.dim(), 2);
        assert_eq!(m.jump_count(), 2);
        assert_eq!(m.hamiltonian().len(), 4);
        assert_eq!(m.jump(1)[0], Complex::one());
        assert_eq!(m.jump(2).len(), 0);
        assert!(Float::abs(m.rate(0) - 0.5) <= 0.0 && Float::abs(m.rate(5)) <= 0.0);
        assert!(Model::new(1, &[z], &[], &[]).is_ok());
    }

    #[test]
    fn input_checks_in_argument_order() {
        let z = Complex::<f32>::zero();
        let h = [z; 4];
        let l = [z; 4];
        assert!(matches!(
            Model::new(0, &h, &l, &[1.0]),
            Err(Error::InvalidInput { name: "d", .. })
        ));
        assert!(matches!(
            Model::new(17, &h, &l, &[1.0]),
            Err(Error::InvalidInput { name: "d", .. })
        ));
        let bad_h = [z, Complex::one(), z, z];
        assert!(matches!(
            Model::new(2, &bad_h, &l, &[1.0]),
            Err(Error::InvalidInput { name: "h", .. })
        ));
        assert!(matches!(
            Model::new(2, &h, &l, &[1.0, 2.0]),
            Err(Error::InvalidInput { name: "jumps", .. })
        ));
        assert!(matches!(
            Model::new(2, &h, &l, &[-1.0]),
            Err(Error::InvalidInput { name: "rates", .. })
        ));
    }
}
