# Methods: src/jumps.rs

## normalize_ket

**What it calculates.** The unit-length copy of a ket psi, and its original norm.

**Equation.** out = psi / |psi|, with |psi| = sqrt(sum_i |psi_i|^2). The return value is |psi|.

**Steps.**
1. Check d in 1..=MAX_DIM, psi with d finite entries, out with room for d entries.
2. m = largest `max_part` over the entries. When m <= 0, return `NoValue` ("zero ket").
3. e = the binary exponent of m. Scale every part by 2^-e (exact), so that no square overflows. Sum the squared moduli, take the square root r, and divide every entry by r.
4. Return r * 2^e.

**Range and errors.** `InvalidInput` for a wrong d or psi or a short out. `NoValue` for the zero ket. The scaling by a power of two makes the result correct for very large or very small kets.

**Definition.** The norm and the unit vector are the standard definitions; the power of two only protects against overflow.

## jump_probabilities

**What it calculates.** For each jump k, the weight p_k = gamma_k |L_k psi|^2, and the sum of the weights.

**Equation.** p_k = gamma_k sum_i |(L_k psi)_i|^2. The return value is sum_k p_k.

**Steps.**
1. Check psi (d finite entries) and out (room for one value per jump).
2. For each jump k: v = L_k psi (sum over j ascending); squared = sum_i |v_i|^2; p_k = squared * gamma_k; store p_k; add it to the total.
3. Return the total.

**Range and errors.** `InvalidInput` for a bad psi or a short out. No other error. The ket need not have norm 1; the weights scale with |psi|^2.

**Definition.** The weights are the defined quantity of this function. In the quantum jump method they are the relative probabilities of the jumps (dalibard1992, plenio1998; read: none, see-also).

## apply_jump

**What it calculates.** The ket after jump `which`: L psi, scaled to length 1.

**Equation.** out = L_which psi / |L_which psi|.

**Steps.**
1. When `which` is not below the jump count, return `InvalidInput` ("which"). Check psi and out.
2. v = L_which psi. Normalise v as in `normalize_ket`, writing to out. When v is the zero ket, return `NoValue` ("zero jump ket").

**Range and errors.** `InvalidInput` for a bad `which`, psi or out. `NoValue` when L psi is zero.

**Definition.** A matrix product followed by the normalisation of `normalize_ket`. Its use as the state after a jump is in dalibard1992 and plenio1998 (read: none, see-also).
