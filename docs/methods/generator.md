# Methods: src/generator.rs

## lindblad_rhs

**What it calculates.** The time derivative of the density matrix, L(rho), for a model with Hamiltonian H, jump matrices L_k and rates gamma_k (hbar = 1).

**Equation.** L(rho) = -i [H, rho] + sum_k gamma_k (L_k rho L_k^dagger - (1/2) {N_k, rho}), with N_k = L_k^dagger L_k and {X, Y} = X Y + Y X. Units: rho has no unit; H and gamma_k are rates (1/time).

**Steps.**
1. Check rho (d*d finite entries), out (at least d*d) and work (at least 2 d*d), in this order.
2. For each (i, j): out_ij = -i (sum_k H_ik rho_kj - sum_k rho_ik H_kj). H is read through the helper `herm_at`, which fixes the Hermitian symmetry. The product by -i is the exact move of `mul_neg_i`.
3. For each jump m, with g = gamma_m: P = L rho and N = L^dagger L (entry (i,j) is sum_k conj(L_ki) L_kj, k ascending).
4. Add to out_ij: g (A_ij - (1/2) B_ij), where A_ij = sum_k P_ik conj(L_jk) and B_ij = sum_k N_ik rho_kj + sum_k rho_ik N_kj.

**Range and errors.** `InvalidInput` for a wrong length or a non-finite rho. No other error. Overflow gives infinity in the result.

**Definition.** The master equation in this form is the model that the library solves; the function evaluates its right side. The form is the one published in lindblad1976 and gorini1976 and in breuer2002; those works were not read here (read: none), so they are see-also only.

## liouvillian

**What it calculates.** The d^2 x d^2 matrix S such that vec(L(rho)) = S vec(rho), where vec stacks the rows of rho (index i*d + j for entry (i,j)).

**Equation.** S = -i (H x I - I x H^T) + sum_k gamma_k (L_k x conj(L_k) - (1/2) N_k x I - (1/2) I x N_k^T), with x the Kronecker product and N_k = L_k^dagger L_k.

**Steps.**
1. Check out (at least d^4) and work (at least d*d).
2. For the indices i, j, k, l (row (i,j), column (k,l), entry at (i d + j) d^2 + k d + l): the Hamiltonian part is -i (delta_jl H_ik - delta_ik H_lj).
3. For each jump m: store N = L^dagger L in work. Add gamma (L_ik conj(L_jl) - (1/2)(delta_jl N_ik + delta_ik N_lj)).

**Range and errors.** `InvalidInput` for a short `out` or `work`. No other error.

**Derivation.** Start from the equation of lindblad_rhs and the row-stacking vec, vec(X)_{i d + j} = X_ij. For matrices A, X, B: vec(A X B)_{(i,j)} = sum_{k,l} A_ik X_kl B_lj. The Kronecker product (A x C)_{(i,j),(k,l)} = A_ik C_jl gives, with C = B^T, vec(A X B) = (A x B^T) vec(X). Now write each term of L(rho) in this form: H rho = H rho I gives H x I. rho H = I rho H gives I x H^T. L rho L^dagger gives L x (L^dagger)^T = L x conj(L), because (L^dagger)^T = conj(L). N rho gives N x I and rho N gives I x N^T. Add the terms with their factors: this is S above. Its entry ((i,j),(k,l)) is the formula of step 2 and 3, because (I x H^T)_{(i,j),(k,l)} = delta_ik H_lj.

## effective_hamiltonian

**What it calculates.** The non-Hermitian matrix H_eff = H - (i/2) sum_k gamma_k L_k^dagger L_k that drives the evolution between jumps.

**Equation.** H_eff = H - (i/2) sum_k gamma_k N_k, N_k = L_k^dagger L_k.

**Steps.**
1. Check out (at least d*d).
2. For each (i, j): acc = sum_k gamma_k N_k,ij (the jumps in order, each N entry is sum_m conj(L_mi) L_mj). Set out_ij = H_ij + (1/2) acc times (-i).

**Range and errors.** `InvalidInput` for a short `out`. No other error.

**Definition.** H_eff is defined by the formula above; it is the matrix that appears when the jump terms are split off in the quantum jump method of dalibard1992 (read: none, see-also).
