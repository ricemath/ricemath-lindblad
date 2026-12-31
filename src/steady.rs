//! The steady state of a Lindblad model: the density matrix with `L(rho) = 0` and trace 1.
//!
//! Status: implemented.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn steady_state<T: Float>(model: &Model<'_, T>, out: &mut [Complex<T>], work: &mut [Complex<T>]) -> Result<(), Error>
//! ```
//!
//! Convention: the unique `rho` with `S vec(rho) = 0` and `Tr rho = 1` (the Liouvillian `S` of
//! `crate::generator`). When the steady state is not unique (for example pure dephasing: every
//! diagonal state is steady) the function gives `NoValue`.
//!
//! Inputs, checked first in the order of the arguments: `out` at least `d * d` and `work` at
//! least `d^4 + d * d` entries (`check_room`, `"out"`, `"work"`).
//!
//! Method (the tolerance factors of the fixture rows were measured for it,
//! `tools/oracle/mirror.py`; use `crate::matrix::{get, set}`, not indexing). `n = d * d`;
//! `A = work[..n*n]`, `b = work[n*n..n*n+n]`. `|z|_1` is `|re z| + |im z|`.
//!
//! ```text
//! 1. A = S by crate::generator::liouvillian_into(model, A, b)   (b as its d*d work)
//! 2. row 0 of A: A_0c = 1 for c = k d + k (k = 0..d-1), else 0; b = e_0 (b_0 = 1, else 0)
//! 3. amax = max over all entries of |A_rc|_1; tiny = T::from_usize(n) * eps * amax
//! 4. for c = 0..n-1:
//!      p = the first row r >= c with the largest |A_rc|_1; |A_pc|_1 <= tiny: NoValue
//!      ("the steady state is not unique"); swap rows p and c of A and of b
//!      for r = c+1..n-1: f = A_rc / A_cc (Complex division); A_rj = A_rj - f A_cj for
//!        j = c+1..n-1; b_r = b_r - f b_c
//! 5. for c = n-1 down to 0: x_c = (b_c - sum_{j = c+1..n-1} A_cj x_j) / A_cc (j ascending;
//!    x_c overwrites b_c)
//! 6. out_ij = x_{i d + j}
//! ```
//!
//! Hard cases in the fixtures: a damped oscillator at a temperature (the thermal state),
//! a driven damped qubit (a closed form), pure dephasing and a closed system (`NoValue`),
//! rates with a ratio of 2^20.

use crate::complex::Complex;
use crate::error::{Error, check_room};
use crate::float::Float;
use crate::generator::liouvillian_into;
use crate::matrix::{get, set};
use crate::model::Model;

/// `|re z| + |im z|`.
fn l1<T: Float>(z: Complex<T>) -> T {
    z.re.abs() + z.im.abs()
}

/// Replaces row 0 by the trace row and sets the right side to `e_0`.
fn write_trace_row<T: Float>(
    d: usize,
    n: usize,
    matrix: &mut [Complex<T>],
    right: &mut [Complex<T>],
) {
    for col in 0..n {
        set(matrix, col, Complex::zero());
        set(right, col, Complex::zero());
    }
    for k in 0..d {
        set(matrix, k * d + k, Complex::one());
    }
    set(right, 0, Complex::one());
}

/// The first row at or below `col` with the largest `|A_r,col|_1`.
fn pivot_row<T: Float>(matrix: &[Complex<T>], n: usize, col: usize) -> usize {
    let mut p = col;
    let mut best = l1(get(matrix, col * n + col));
    for row in (col + 1)..n {
        let v = l1(get(matrix, row * n + col));
        // A strict comparison keeps the earliest row when the norms tie.
        if v > best {
            best = v;
            p = row;
        }
    }
    p
}

/// Swaps rows `p` and `c` of the matrix and of the right side.
fn swap_rows<T: Float>(
    matrix: &mut [Complex<T>],
    right: &mut [Complex<T>],
    n: usize,
    p: usize,
    c: usize,
) {
    if p == c {
        return;
    }
    for j in 0..n {
        let from_p = get(matrix, p * n + j);
        let from_c = get(matrix, c * n + j);
        set(matrix, p * n + j, from_c);
        set(matrix, c * n + j, from_p);
    }
    let from_p = get(right, p);
    let from_c = get(right, c);
    set(right, p, from_c);
    set(right, c, from_p);
}

/// Eliminates entries below the pivot. Column `c` is left unchanged.
fn eliminate_below<T: Float>(
    matrix: &mut [Complex<T>],
    right: &mut [Complex<T>],
    n: usize,
    c: usize,
) {
    let pivot = get(matrix, c * n + c);
    for row in (c + 1)..n {
        let factor = get(matrix, row * n + c) / pivot;
        for j in (c + 1)..n {
            let updated = get(matrix, row * n + j) - factor * get(matrix, c * n + j);
            set(matrix, row * n + j, updated);
        }
        set(right, row, get(right, row) - factor * get(right, c));
    }
}

/// Back-substitution. `x_c` overwrites `right_c`, and `j` runs ascending.
fn back_substitute<T: Float>(matrix: &[Complex<T>], right: &mut [Complex<T>], n: usize) {
    for c in (0..n).rev() {
        let mut sum = get(right, c);
        for j in (c + 1)..n {
            sum = sum - get(matrix, c * n + j) * get(right, j);
        }
        set(right, c, sum / get(matrix, c * n + c));
    }
}

/// Finds the unique normalized state that no longer changes.
/// Use it to solve for the long-time destination without time stepping.
///
/// The unique steady state of `model`: `L(rho) = 0` and `Tr rho = 1`.
///
/// # Usage
///
/// Use elimination to find a stationary density matrix for a checked [`Model`];
/// use [`crate::driven_qubit_steady_state`] for its closed-form qubit model.
/// For dimension `d`, provide `d*d` output and `d^4 + d*d` scratch entries;
/// the output is row-major and dimensionless. Model frequencies and rates must
/// share one inverse-time unit (`hbar = 1`). Pure dephasing need not select a unique state.
/// Small pivots are rejected at `d*d * eps * max(|re A| + |im A|)`;
/// prefer `f64` when disparate rates make this threshold limiting in `f32`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `out` shorter than `d*d`, then `work` shorter
/// than `d^4 + d*d`. [`Error::NoValue`] if a pivot is at or below the Usage
/// threshold: the steady state is not unique or cannot be resolved at this precision.
///
/// # Examples
///
/// ```
/// use ricemath_lindblad::{steady_state, Complex, Model};
/// let z = Complex::<f64>::zero();
/// let h = [z; 4];
/// let lower = [z, Complex::one(), z, z];
/// let model = Model::new(2, &h, &lower, &[1.0]).unwrap();
/// let (mut out, mut work) = ([z; 4], [z; 20]);
/// steady_state(&model, &mut out, &mut work).unwrap();
/// // Pure decay has the ground state as its unique steady state.
/// assert_eq!(out[0].re.to_bits(), 1.0_f64.to_bits());
/// assert!(out[3].abs() <= 0.0);
/// ```
///
/// # See also
///
/// - [`crate::driven_qubit_steady_state`]: the analytic driven-qubit solution.
/// - [`crate::lindblad_rhs`]: check that the computed state's derivative vanishes.
/// - [`crate::thermal_state`]: a reference state for a thermal oscillator.
///
/// Use [`crate::lindblad_rhs`] to check the residual rate of change.
/// Reading: [Wikipedia: Gaussian elimination](https://en.wikipedia.org/wiki/Gaussian_elimination).
///
/// # Notes
/// Provenance: no text was read for this item; it is written from the stated method, with no citation.
///
/// # References
///
/// - Golub, G. H. and Van Loan, C. F. (2013), Matrix Computations, Johns Hopkins University Press. Role: algorithm. Locator: missing. Read: none.
/// - Breuer, H.-P. and Petruccione, F. (2002), The Theory of Open Quantum Systems, Oxford University Press. Role: see-also. Locator: missing. Read: none.
///
/// Method: `docs/methods/steady.md#steady_state`.
/// Status: open: algorithm (Gaussian elimination with pivoting); the books were not read (read: none).
pub fn steady_state<T: Float>(
    model: &Model<'_, T>,
    out: &mut [Complex<T>],
    work: &mut [Complex<T>],
) -> Result<(), Error> {
    let d = model.dim();
    let n = d * d;
    check_room("out", out.len(), n)?;
    check_room("work", work.len(), n * n + n)?;
    let (matrix, rest) = work.split_at_mut(n * n);
    let (right, _) = rest.split_at_mut(n);
    liouvillian_into(model, matrix, right);
    write_trace_row(d, n, matrix, right);
    let amax = matrix.iter().fold(T::ZERO, |m, &z| m.max(l1(z)));
    let tiny = T::from_usize(n) * T::EPSILON * amax;
    for c in 0..n {
        let p = pivot_row(matrix, n, c);
        if l1(get(matrix, p * n + c)) <= tiny {
            return Err(Error::NoValue {
                reason: "the steady state is not unique",
            });
        }
        swap_rows(matrix, right, n, p, c);
        eliminate_below(matrix, right, n, c);
    }
    back_substitute(matrix, right, n);
    crate::generator::check_result(n, right)?;
    for i in 0..n {
        set(out, i, get(right, i));
    }
    Ok(())
}

#[cfg(test)]
mod mutant_tests {
    use super::*;

    // Given a nonzero pivot column, when norms tie, then the earliest maximum wins.
    #[test]
    fn pivot_uses_column_and_first_maximum() {
        let r = Complex::real;
        let a = [20.0_f64, 9.0, 8.0, 7.0, 2.0, 30.0, 6.0, 3.0, 5.0].map(r);
        assert_eq!(pivot_row(&a, 3, 1), 2);
        let a = [
            r(20.0),
            r(9.0),
            r(8.0),
            r(7.0),
            r(3.0),
            r(30.0),
            r(6.0),
            Complex::new(1.0, -2.0),
            r(5.0),
        ];
        assert_eq!(pivot_row(&a, 3, 1), 1);
    }

    // Given distinct rows, when swapped, then both the matrix and right side move.
    #[test]
    fn swap_and_eliminate_nonzero_column() {
        let r = Complex::real;
        let mut a = [1.0_f64, 2.0, 3.0, 4.0, 2.0, 6.0, 7.0, 4.0, 14.0].map(r);
        let mut b = [r(1.0), r(3.0), r(8.0)];
        swap_rows(&mut a, &mut b, 3, 1, 2);
        assert!((get(&a, 5) - r(14.0)).abs() <= 0.0);
        assert!((get(&b, 1) - r(8.0)).abs() <= 0.0);
        swap_rows(&mut a, &mut b, 3, 1, 2);
        eliminate_below(&mut a, &mut b, 3, 1);
        assert!((get(&a, 8) - r(2.0)).abs() <= 0.0);
        assert!((get(&a, 7) - r(4.0)).abs() <= 0.0);
        assert!((get(&b, 2) - r(2.0)).abs() <= 0.0);
        assert!((get(&a, 2) - r(3.0)).abs() <= 0.0);
    }
}
