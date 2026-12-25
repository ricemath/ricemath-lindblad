# Methods: src/trajectory.rs

## no_jump_evolve

**What it calculates.** The ket phi after a time t with no jump, not normalized, and its squared length. For a normalized psi the squared length is the chance that no jump happened in the time t.

**Equation.** phi = exp(G t) psi with G = -i H_eff. The return value is q = sum_i |phi_i|^2. Units: t in the inverse unit of H and the rates (hbar = 1); q is dimensionless.

**Steps.**
1. Check psi (d finite entries), t (finite, not negative), out (room for d entries) and work (room for 4 d d entries), in this order.
2. Build H_eff with `heff_into` in the first d d entries of work, then multiply every entry by -i (`mul_neg_i`). This is G.
3. Call `expm_into(d, G, t)`; it writes E = exp(G t) and uses the rest of work.
4. phi_i = sum_j E_ij psi_j (j ascending), written to out.
5. Return the sum of `norm_sqr` of phi_i, i ascending.

**Range and errors.** `InvalidInput` for a bad psi, t, out or work. `NoValue` when `expm_into` fails (a nonfinite norm of G t, or a nonfinite result). A zero psi is accepted and gives q = 0.

**Source.** The conditional evolution with the non-Hermitian H_eff is the first step of the quantum jump method (dalibard1992; read: none, missing). The matrix exponential is `expm_into`. No text was read for this function; it stays in `docs/missing-citations.txt`.

## jump_trajectory

**What it calculates.** One quantum jump (Monte Carlo wave function) trajectory to the time t, driven by uniform numbers that the caller supplies. It writes the normalized ket at t and returns the number of jumps.

**Equation.** Between jumps phi(s) = exp(G s) x with G = -i H_eff. The waiting time s solves |phi(s)|^2 = r with r the next uniform number. At the jump, p_k = gamma_k |L_k y|^2 with y = phi(s)/|phi(s)|, and the jump k is the first with p_0 + ... + p_k > r2 (p_0 + ... + p_last), with r2 the next uniform number. The new ket is L_k y / |L_k y|. Units: t as for `no_jump_evolve`; the uniforms are dimensionless.

**Steps.**
1. Check psi0 (d finite entries), t, each uniform (finite, 0 < u < 1), out (d entries) and work (5 d d entries), in this order.
2. Build G in the first 4 d d entries of work (as in `no_jump_evolve`). The last d entries hold phi. Normalize psi0 into out; a zero psi0 gives `NoValue`.
3. Set tau = 0 and jumps = 0. Loop:
   1. Take the next uniform r (none left: `NoValue`, "uniforms exhausted"). rem = t - tau.
   2. Evolve out over rem. If |phi(rem)|^2 > r, no jump happens before t: write the normalized phi to out and return jumps. (With t = 0 one uniform is still used.)
   3. Otherwise find the waiting time by bisection on [0, rem]: at most 200 times, while hi - lo > 4 eps rem, take mid = lo + (hi - lo)/2; if |phi(mid)|^2 > r then lo = mid, else hi = mid. Use hi. Normalize phi(hi) into out; tau = tau + hi.
   4. Compute p_k = gamma_k sum_i |(L_k out)_i|^2 for each k, and the sum total. Take the next uniform r2 (none left: `NoValue`); target = r2 total.
   5. Add the p_k for k ascending; choose the first k with the partial sum > target. If no k does (rounding), use the last k with p_k > 0. If every p_k is 0: `NoValue` ("zero jump weights").
   6. out = normalize(L_k out) (a zero ket: `NoValue`). jumps = jumps + 1; at 4096 jumps return `NoValue` ("jump limit").

**Range and errors.** `InvalidInput` for a bad psi0, t, uniforms, out or work. `NoValue` for a zero psi0 or a zero intermediate ket, exhausted uniforms, zero jump weights, 4096 jumps, or a failing `expm_into`. The crate has no random generator. The average of |psi><psi| over many trajectories approaches rho(t); this is checked in `tests/trajectory.rs` with a stated bound. The waiting time is found to the precision of 4 eps rem, not exactly.

**Source.** The method is the quantum jump or Monte Carlo wave function method (dalibard1992; see also dum1992; both read: none, missing). The bisection and the choice of the jump are written for this code from the equations above. No text was read for this function; it stays in `docs/missing-citations.txt`.
