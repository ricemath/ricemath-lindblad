//! The shared limits of the function modules.
//!
//! Design point C5 (`PLAN.md`). The seed defines them, so that the function rows and the
//! crate root share one definition.

/// The largest Hilbert-space dimension `d` that a function accepts (`d x d` complex
/// matrices; for example 4 qubits, or an oscillator truncated at 15 quanta). The functions
/// take caller slices; a work slice holds a stated multiple of `d * d` (or `d^4`) entries.
///
/// # Examples
/// ```
/// assert_eq!(ricemath_lindblad::MAX_DIM, 16);
/// ```
///
/// # Notes
/// Units: a dimensionless count of basis states. f32: the same limit holds for f32 and f64.
/// Provenance: no text was read for this item; it is a design choice of `PLAN.md` (C5).
pub const MAX_DIM: usize = 16;

/// The largest order `n` of a general matrix for the matrix exponential: `MAX_DIM^2`, the
/// order of the Liouvillian of a system of dimension `MAX_DIM`.
///
/// # Examples
/// ```
/// use ricemath_lindblad::{MAX_DIM, MAX_SUPER};
/// assert_eq!(MAX_SUPER, MAX_DIM * MAX_DIM);
/// ```
///
/// # Notes
/// Units: a dimensionless matrix order. f32: the same limit holds for f32 and f64.
/// Provenance: no text was read for this item; it follows from `MAX_DIM` (`PLAN.md`, C5).
pub const MAX_SUPER: usize = MAX_DIM * MAX_DIM;

#[cfg(test)]
mod tests {
    use super::{MAX_DIM, MAX_SUPER};

    #[test]
    fn limits() {
        assert_eq!(MAX_DIM, 16);
        assert_eq!(MAX_SUPER, 256);
    }
}
