# Methods: src/steady.rs

## steady_state

**What it calculates.** The density matrix with S vec(rho) = 0 and trace 1.

**Equation.** S vec(rho) = 0, Tr rho = 1: row 0 of S is replaced by vec(I)^T and the right side is e_0 (1 in place 0).

**Steps.**
1. Check out at least n and work at least n*n + n with n = d*d.
2. Build S in work with `liouvillian` and set the right side to zero; replace row 0 by the entries 1 at the diagonal places k d + k, and set the right side 0 to 1.
3. amax = largest |re| + |im| over the matrix; tiny = n eps amax.
4. For each column c: choose the row p >= c with the largest |re| + |im| (the first one on a tie); when that value is at most tiny return `NoValue` ("the steady state is not unique"); swap rows p and c; subtract multiples of row c from the rows below.
5. Back substitution from the last row; copy the result to out.

**Range and errors.** `InvalidInput` for short slices. `NoValue` when a pivot is at most tiny: the model has no unique steady state or the matrix is too ill-conditioned.

**Source.** Gaussian elimination with partial pivoting (golub2013, read: none, locator missing). The steady-state equation and the trace condition follow breuer2002 (read: none, see-also). The replacement of row 0 is the choice of this code; it is not derived here. No text was read, so this function stays in the gap list.
