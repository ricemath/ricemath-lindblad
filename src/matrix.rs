//! Crate-internal access to the entries of row-major matrices and vectors in caller slices.
//!
//! Design point C5 (`PLAN.md`). Every length is checked before a function reads or writes a
//! slice, so the helpers never miss an entry; they use `get` instead of indexing (lint
//! standard v1 has `indexing_slicing`). A function row may call them, for complex and for
//! real slices.

use crate::complex::Complex;
use crate::float::Float;

/// Entry `i` of a slice (the default value, 0, when `i` is out of range, which the length
/// checks exclude).
pub(crate) fn get<X: Copy + Default>(a: &[X], i: usize) -> X {
    a.get(i).copied().unwrap_or_default()
}

/// Sets entry `i` of a slice (no effect when `i` is out of range).
pub(crate) fn set<X>(a: &mut [X], i: usize, v: X) {
    if let Some(x) = a.get_mut(i) {
        *x = v;
    }
}

/// Entry `(i, j)` of the Hermitian matrix of the lower triangle and the real diagonal of the
/// `d x d` matrix `a`: `a_ij` for `i > j`, `conj(a_ji)` for `i < j`, `re a_ii` on the diagonal.
pub(crate) fn herm_at<T: Float>(a: &[Complex<T>], d: usize, i: usize, j: usize) -> Complex<T> {
    match i.cmp(&j) {
        core::cmp::Ordering::Greater => get(a, i * d + j),
        core::cmp::Ordering::Less => get(a, j * d + i).conj(),
        core::cmp::Ordering::Equal => Complex::real(get(a, i * d + i).re),
    }
}

#[cfg(test)]
mod tests {
    use super::{get, herm_at, set};
    use crate::complex::Complex;

    #[test]
    fn access() {
        let mut a = [Complex::new(1.0_f64, 2.0), Complex::new(3.0, 4.0)];
        assert_eq!(get(&a, 1), Complex::new(3.0, 4.0));
        assert_eq!(get(&a, 9), Complex::zero());
        set(&mut a, 0, Complex::new(5.0, 0.0));
        set(&mut a, 9, Complex::new(7.0, 0.0));
        assert_eq!(get(&a, 0), Complex::new(5.0, 0.0));
        let mut r = [1.0_f32, 2.0];
        set(&mut r, 1, 3.0);
        set(&mut r, 5, 3.0);
        assert!(get(&r, 1) > 2.5 && get(&r, 7) <= 0.0);
    }

    #[test]
    fn hermitian_view() {
        // Upper triangle and the imaginary diagonal part are not read.
        let a = [
            Complex::new(1.0_f64, 9.0),
            Complex::new(99.0, 99.0),
            Complex::new(0.5, 0.25),
            Complex::new(2.0, 0.0),
        ];
        assert_eq!(herm_at(&a, 2, 0, 0), Complex::new(1.0, 0.0));
        assert_eq!(herm_at(&a, 2, 1, 0), Complex::new(0.5, 0.25));
        assert_eq!(herm_at(&a, 2, 0, 1), Complex::new(0.5, -0.25));
    }
}
