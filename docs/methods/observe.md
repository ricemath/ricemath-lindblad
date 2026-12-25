# Methods: src/observe.rs

## expectation

**What it calculates.** The expectation value Tr(op rho) of an operator in a state.

**Equation.** Tr(op rho) = sum_ij op_ij rho_ji.

**Steps.**
1. Check d in 1..=MAX_DIM, op and rho with d*d finite entries, in this order.
2. sum = 0; for i, then j ascending: sum = sum + op_ij * rho_ji.
3. Return the complex sum.

**Range and errors.** `InvalidInput` for a bad d, op or rho. No other error; overflow gives infinity. The operator need not be Hermitian; the result is complex then.

**Definition.** The trace of a product of two matrices, written in components. See nielsen2000 (read: none, see-also) for the use as a mean value.

## trace_of

**What it calculates.** The trace of a square matrix.

**Equation.** Tr a = sum_i a_ii.

**Steps.**
1. Check d in 1..=MAX_DIM and a with d*d finite entries.
2. Add the diagonal entries in order i = 0..d-1.

**Range and errors.** `InvalidInput` for a bad d or a. No other error.

**Definition.** The sum of the diagonal entries is the definition of the trace.

## hermiticity_defect

**What it calculates.** The largest distance of a matrix from a Hermitian one.

**Equation.** defect = max_ij |a_ij - conj(a_ji)|.

**Steps.**
1. Check d in 1..=MAX_DIM and a with d*d finite entries.
2. For all i, j: defect = max(defect, |a_ij - conj(a_ji)|), with |.| the modulus by `hypot`.
3. Return defect.

**Range and errors.** `InvalidInput` for a bad d or a. The result is 0 for an exactly Hermitian matrix and is not negative.

**Definition.** The maximum norm of a - a^dagger; it is the definition of this measure.

## purity_of

**What it calculates.** The purity Tr(rho^2) of a density matrix, as its real part.

**Equation.** purity = Re sum_ij rho_ij rho_ji.

**Steps.**
1. Check d in 1..=MAX_DIM and rho with d*d finite entries.
2. sum = sum_{i,j} rho_ij * rho_ji, i then j ascending.
3. Return the real part of the sum.

**Range and errors.** `InvalidInput` for a bad d or rho. For a Hermitian rho the sum is real. The function does not test that rho is Hermitian or has trace 1.

**Definition.** Tr(rho^2) in components; the imaginary part is dropped.

## hermitian_eigenvalues

**What it calculates.** The eigenvalues of a Hermitian matrix, in rising order.

**Equation.** Find a unitary V with V^dagger A V diagonal; the diagonal is the result.

**Steps.**
1. Check d in 1..=MAX_DIM; a Hermitian (`check_hermitian`); out at least d; work at least d*d.
2. Copy A from its Hermitian entries into work.
3. Run the cyclic Jacobi sweeps in `work` (below).
4. Write the real diagonal to out and sort it upwards (an entry that cannot be ordered, a NaN, keeps its place).

**Range and errors.** `InvalidInput` for a bad argument. `NoValue` ("spectral overflow or nonconvergence") when the sweeps do not reach the stop rule in 64 sweeps, or a result is not finite. Jacobi sweeps: divide A by its largest part (scale); norm = Frobenius norm of the scaled matrix; before each sweep stop when the Frobenius norm of the off-diagonal entries is at most eps * norm. A sweep takes every pair p < q in row order; for a zero entry a_pq skip. Else phase = a_pq/|a_pq|, delta = (a_qq - a_pp)/2, t = |a_pq|/(|delta| + hypot(delta, |a_pq|)) with the sign of delta (positive at delta = 0), c = 1/hypot(1, t), s = t c. Rotate the columns p and q of the other rows with c, s and phase, set a_pp = a_pp - t |a_pq|, a_qq = a_qq + t |a_pq|, and a_pq = a_qp = 0.

**Source.** The cyclic Jacobi method for Hermitian matrices is described in golub2013 (read: none, locator missing). The code is written from the rotation above; no text was read, so this function stays in the gap list.

## von_neumann_entropy

**What it calculates.** The entropy S = -Tr(rho ln rho) of a density matrix.

**Equation.** S = - sum_{lambda > 0} lambda ln lambda, over the eigenvalues lambda of rho.

**Steps.**
1. Check d in 1..=MAX_DIM; rho Hermitian; work at least d*d + d.
2. Get the eigenvalues with `hermitian_eigenvalues`.
3. Add -lambda ln(lambda) for each eigenvalue above 0, in rising order; eigenvalues at or below 0 add nothing.
4. When the sum is not finite return `NoValue`.

**Range and errors.** `InvalidInput` for a bad argument. `NoValue` when the spectrum is not found or the sum is not finite. Eigenvalues slightly below 0 from rounding are ignored. The accuracy follows the Jacobi routine of `hermitian_eigenvalues`.

**Definition.** The formula is the definition of the von Neumann entropy (nielsen2000, read: none, see-also). It uses the convention 0 ln 0 = 0.

## trace_distance

**What it calculates.** The trace distance D(rho, sigma) = (1/2) |rho - sigma|_1.

**Equation.** D = (1/2) sum_k |mu_k|, mu_k the eigenvalues of rho - sigma.

**Steps.**
1. Check d in 1..=MAX_DIM; rho and sigma Hermitian; work at least d*d + d.
2. Form the difference in work; when an entry is not finite return `NoValue`.
3. Run the Jacobi sweeps of `hermitian_eigenvalues` on it.
4. Return the sum of |mu_k| / 2 over the diagonal.

**Range and errors.** `InvalidInput` for a bad argument. `NoValue` for a non-finite difference or nonconvergence. The result is not negative; it is 0 for equal states.

**Definition.** The half trace norm of the difference is the definition of the trace distance (nielsen2000, read: none, see-also). The accuracy follows the Jacobi routine.

## hermitian_eigensystem

**What it calculates.** Eigenvalues and eigenvectors of a Hermitian matrix, in rising order of the eigenvalues.

**Equation.** A v_k = lambda_k v_k; the columns of V are the v_k; A = V diag(lambda) V^dagger.

**Steps.**
1. Check d in 1..=MAX_DIM; a Hermitian; values at least d; vectors at least d*d; work at least d*d.
2. Run the Jacobi sweeps of `hermitian_eigenvalues`, starting with V = I and applying each rotation to the columns of V.
3. Write the diagonal to `values`.
4. Sort by insertion, swapping the values and the columns of V together.

**Range and errors.** `InvalidInput` for a bad argument. `NoValue` as for `hermitian_eigenvalues`. The phase of each eigenvector follows from the rotations.

**Source.** The same cyclic Jacobi method as `hermitian_eigenvalues`, with the vectors collected (golub2013, read: none, locator missing). No text was read, so this function stays in the gap list.

## state_fidelity

**What it calculates.** The fidelity F(rho, sigma) = (Tr sqrt(sqrt(rho) sigma sqrt(rho)))^2 of two density matrices.

**Equation.** R = sqrt(rho) = V diag(sqrt(max(lambda, 0))) V^dagger; M = R sigma R; F = (sum_k sqrt(max(mu_k, 0)))^2, mu_k the eigenvalues of M.

**Steps.**
1. Check d in 1..=MAX_DIM; rho and sigma Hermitian; work at least 4 d*d.
2. Get V and lambda from `hermitian_eigensystem` of rho.
3. Form R from V and sqrt(max(lambda, 0)).
4. Form temp = R sigma, then M = temp R using the lower triangle and the mirror of it (the diagonal is made real). A non-finite entry gives `NoValue`.
5. Get the eigenvalues mu of M by the Jacobi sweeps.
6. Return (sum sqrt(max(mu_k, 0)))^2; when it is not finite return `NoValue`.

**Range and errors.** `InvalidInput` for a bad argument. `NoValue` for non-finite values or nonconvergence. The result is in [0, 1] up to rounding.

**Source.** The quantity is the fidelity of Uhlmann, as used by Jozsa. The register holds no entry for either work and nobody read them, so this function stays in the gap list.
