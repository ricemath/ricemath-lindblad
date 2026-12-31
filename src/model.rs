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
///
/// # Examples
/// ```
/// use ricemath_lindblad::{Complex, Model};
/// let h = [Complex::<f32>::zero(); 4];
/// let model = Model::new(2, &h, &[], &[]).unwrap();
/// assert_eq!((model.dim(), model.jump_count()), (2, 0));
/// ```
///
/// # Notes
/// f32: a `Model<f32>` holds f32 slices and the functions compute in single precision.
/// Provenance: no text was read for this item; the equation is written from the standard
/// Lindblad form, with no citation.
#[derive(Clone, Copy, Debug)]
pub struct Model<'a, T> {
    d: usize,
    h: &'a [Complex<T>],
    jumps: &'a [Complex<T>],
    rates: &'a [T],
}

impl<'a, T: Float> Model<'a, T> {
    /// Validates and borrows the energy matrix and environmental channels.
    /// Use it to prepare a model before solving its dynamics.
    ///
    /// Checks the inputs and makes the model. The number of jump operators is
    /// `m = rates.len()` (0 is allowed: a closed system).
    ///
    /// # Usage
    ///
    /// Use to validate and borrow a model once before evolution or jump calculations.
    /// `d` is in `1..=MAX_DIM`; `h` has `d*d` finite Hermitian row-major entries.
    /// `jumps` has `rates.len()*d*d` finite entries, in consecutive row-major operator blocks;
    /// each rate is finite and nonnegative. No jumps is valid for a closed system.
    /// With `hbar = 1`, `h` and rates use inverse time units; the crate does not convert units.
    /// Hermiticity uses the `64 eps` scaled bound; calculations read the lower triangle and real diagonal.
    /// Keep the borrowed slices alive; use [`Self::hamiltonian`] to inspect the original input.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] `"d"` for `d` outside `1..=MAX_DIM`; `"h"` for a length other
    /// than `d*d`, a NaN or infinite entry, or a matrix that fails the Hermiticity check;
    /// `"jumps"` for a length other than `rates.len()*d*d` or a NaN or infinite entry;
    /// `"rates"` for a NaN, infinite, or negative rate. Checks follow argument order.
    ///
    /// # Examples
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
    ///
    /// # See also
    ///
    /// [`Self::hamiltonian`] returns the original Hamiltonian; [`Self::jump`] returns one
    /// operator block; [`crate::lindblad_rhs`] evaluates the model derivative.
    ///
    /// Use [`crate::evolve_exact`] to advance a state after constructing the model.
    /// Reading: [Wikipedia: Lindblad equation](https://en.wikipedia.org/wiki/Lindblad_equation).
    ///
    /// # Notes
    /// f32: the same checks in single precision; the Hermiticity bound uses the f32 epsilon.
    /// Provenance: no text was read for this item; it is a design choice of `PLAN.md` (C6).
    ///
    /// # References
    ///
    /// No outside source is needed: it is a definition or simple helper.
    /// Method: `docs/methods/model.md#modelnew`.
    /// Status: complete.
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

    /// Returns the number of basis levels in the model.
    /// Use it to size state matrices and kets.
    ///
    /// The dimension `d`.
    ///
    /// # Usage
    ///
    /// Use to size state matrices (`d*d` entries) or kets (`d` entries) for this model.
    /// The returned basis dimension is in `1..=MAX_DIM` and has no units.
    /// Do not confuse it with [`Self::jump_count`], which counts decay channels.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_lindblad::{Complex, Model};
    /// let h = [Complex::<f64>::zero(); 4];
    /// let model = Model::new(2, &h, &[], &[]).unwrap();
    /// assert_eq!(model.dim(), 2);
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::jump_count`] counts channels; [`Self::new`] validates the dimension.
    ///
    /// Use [`Self::new`] to validate the dimension when building the model.
    /// Reading: [Wikipedia: Basis (linear algebra)](https://en.wikipedia.org/wiki/Basis_(linear_algebra)).
    ///
    /// # Notes
    /// f32: the same count for f32 and f64.
    /// Provenance: no text was read for this item; it returns a stored value, with no citation.
    ///
    /// # References
    ///
    /// No outside source is needed: it is a definition or simple helper.
    /// Method: `docs/methods/model.md#model-accessors`.
    /// Status: complete.
    #[must_use]
    pub fn dim(&self) -> usize {
        self.d
    }

    /// Returns the number of environmental channels in the model.
    /// Use it to size channel arrays or iterate over channels.
    ///
    /// The number of jump operators `m`.
    ///
    /// # Usage
    ///
    /// Use to iterate over jump operators or size jump-rate output buffers.
    /// The returned count `m = rates.len()` has no units; zero is valid for a closed system.
    /// A channel with a zero rate still counts. Use [`Self::dim`] for the basis dimension.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_lindblad::{Complex, Model};
    /// let z = Complex::<f64>::zero();
    /// let h = [z; 4];
    /// let lower = [z, Complex::one(), z, z];
    /// let model = Model::new(2, &h, &lower, &[0.5]).unwrap();
    /// assert_eq!(model.jump_count(), 1);
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::jump`] gets an operator; [`Self::rate`] gets its coefficient.
    ///
    /// Use [`Self::jump`] to inspect each channel matrix.
    /// Reading: [Wikipedia: Lindblad equation](https://en.wikipedia.org/wiki/Lindblad_equation).
    ///
    /// # Notes
    /// f32: the same count for f32 and f64.
    /// Provenance: no text was read for this item; it returns a stored value, with no citation.
    ///
    /// # References
    ///
    /// No outside source is needed: it is a definition or simple helper.
    /// Method: `docs/methods/model.md#model-accessors`.
    /// Status: complete.
    #[must_use]
    pub fn jump_count(&self) -> usize {
        self.rates.len()
    }

    /// Borrows the original energy matrix of the model.
    /// Use it to inspect the energies and couplings supplied at construction.
    ///
    /// The Hamiltonian as given (`d * d` entries).
    ///
    /// # Usage
    ///
    /// Use to inspect the borrowed input Hamiltonian, with `d*d` row-major entries
    /// in inverse time units (`hbar = 1`). Use [`crate::effective_hamiltonian`] for jump evolution.
    /// This returns the original entries; calculations use only the lower triangle and real diagonal
    /// after the Hermiticity check. Do not interpret it as the effective non-Hermitian Hamiltonian.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_lindblad::{Complex, Model};
    /// let z = Complex::<f64>::zero();
    /// let h = [z, z, z, Complex::real(1.0)];
    /// let model = Model::new(2, &h, &[], &[]).unwrap();
    /// assert_eq!(model.hamiltonian()[3].re.to_bits(), 1.0_f64.to_bits());
    /// ```
    ///
    /// # See also
    ///
    /// [`crate::effective_hamiltonian`] includes the imaginary loss term; [`Self::jump`] gets one operator.
    ///
    /// Use [`crate::effective_hamiltonian`] to include survival loss between jumps.
    /// Reading: [Wikipedia: Hamiltonian (quantum mechanics)](https://en.wikipedia.org/wiki/Hamiltonian_(quantum_mechanics)).
    ///
    /// # Notes
    /// f32: a `Model<f32>` returns its f32 entries unchanged.
    /// Provenance: no text was read for this item; it returns a stored slice, with no citation.
    ///
    /// # References
    ///
    /// No outside source is needed: it is a definition or simple helper.
    /// Method: `docs/methods/model.md#model-accessors`.
    /// Status: complete.
    #[must_use]
    pub fn hamiltonian(&self) -> &'a [Complex<T>] {
        self.h
    }

    /// Borrows the matrix for one environmental channel.
    /// Use it to inspect how that channel changes a ket.
    ///
    /// The jump operator `k` (`d * d` entries); an empty slice for `k >= m`.
    ///
    /// # Usage
    ///
    /// Use to inspect channel `k`; use [`crate::apply_jump`] to apply and normalize it.
    /// For `k` in `0..model.jump_count()`, returns `d*d` row-major operator entries.
    /// The rate is separate: use [`Self::rate`] for the inverse time coefficient.
    /// `k` is a channel index, not a basis index; `k >= m` gives an empty slice.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_lindblad::{Complex, Model};
    /// let z = Complex::<f64>::zero();
    /// let h = [z; 4];
    /// let lower = [z, Complex::one(), z, z];
    /// let model = Model::new(2, &h, &lower, &[0.5]).unwrap();
    /// assert_eq!(model.jump(0)[1].re.to_bits(), 1.0_f64.to_bits());
    /// assert!(model.jump(1).is_empty());
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::jump_count`] bounds the channel index; [`Self::rate`] returns its coefficient;
    /// [`crate::apply_jump`] applies the operator and normalizes the result.
    ///
    /// Use [`Self::rate`] to inspect the coefficient of the same channel.
    /// Reading: [Wikipedia: Lindblad equation](https://en.wikipedia.org/wiki/Lindblad_equation).
    ///
    /// # Notes
    /// Units: the entries are dimensionless operator elements; the rate carries the unit.
    /// f32: a `Model<f32>` returns its f32 entries unchanged.
    /// Provenance: no text was read for this item; it returns a stored slice, with no citation.
    ///
    /// # References
    ///
    /// No outside source is needed: it is a definition or simple helper.
    /// Method: `docs/methods/model.md#model-accessors`.
    /// Status: complete.
    #[must_use]
    pub fn jump(&self, k: usize) -> &'a [Complex<T>] {
        if k >= self.jump_count() {
            return &[];
        }
        let dd = self.d * self.d;
        self.jumps.get(k * dd..(k + 1) * dd).unwrap_or(&[])
    }

    /// Returns the coefficient for one environmental channel.
    /// Use it to inspect how strongly that channel acts.
    ///
    /// The rate `gamma_k`; 0 for `k >= m`.
    ///
    /// # Usage
    ///
    /// Use to inspect the nonnegative inverse time coefficient of channel `k` (`hbar = 1`).
    /// For `k` in `0..model.jump_count()`, returns the finite rate supplied at construction;
    /// `k >= m` returns zero. Use [`crate::jump_probabilities`] for state-dependent jump rates.
    /// Zero can mean a disabled channel or an out-of-range index; check [`Self::jump_count`].
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_lindblad::{Complex, Model};
    /// let z = Complex::<f64>::zero();
    /// let h = [z; 4];
    /// let lower = [z, Complex::one(), z, z];
    /// let model = Model::new(2, &h, &lower, &[0.5]).unwrap();
    /// assert_eq!(model.rate(0).to_bits(), 0.5_f64.to_bits());
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::jump`] returns the corresponding operator; [`Self::jump_count`] bounds the index;
    /// [`crate::jump_probabilities`] includes the state-dependent operator norm.
    ///
    /// Use [`Self::jump`] to inspect the matrix of the same channel.
    /// Reading: [Wikipedia: Lindblad equation](https://en.wikipedia.org/wiki/Lindblad_equation).
    ///
    /// # Notes
    /// f32: a `Model<f32>` returns its f32 rate unchanged.
    /// Provenance: no text was read for this item; it returns a stored value, with no citation.
    ///
    /// # References
    ///
    /// No outside source is needed: it is a definition or simple helper.
    /// Method: `docs/methods/model.md#model-accessors`.
    /// Status: complete.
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
