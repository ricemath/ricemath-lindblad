# Methods: src/operators.rs

## destroy

**What it calculates.** The lowering matrix a of a harmonic oscillator with d levels.

**Equation.** a|n> = sqrt(n) |n-1>; entry (n-1, n) = sqrt(n).

**Steps.**
1. Check d in 1..=MAX_DIM and out with d*d entries.
2. Set all d*d entries to 0.
3. For n = 1..d-1 set out[(n-1) d + n] = sqrt(n).

**Range and errors.** `InvalidInput` for a bad d or a short out. The cut at d levels is exact for a|n>.

**Definition.** The matrix of the oscillator lowering operator in the number basis (walls1994, gerry2005; read: none, see-also).

## create

**What it calculates.** The raising matrix a^dagger of a harmonic oscillator with d levels.

**Equation.** a^dagger|n> = sqrt(n+1) |n+1>; entry (n, n-1) = sqrt(n).

**Steps.**
1. Check d in 1..=MAX_DIM and out with d*d entries.
2. Set all entries to 0.
3. For n = 1..d-1 set out[n d + n - 1] = sqrt(n).

**Range and errors.** `InvalidInput` for a bad d or a short out. The top level cannot be raised, so the cut matrix is the transpose of `destroy`, not the exact operator.

**Definition.** The transpose of `destroy` (walls1994, gerry2005; read: none, see-also).

## number_operator

**What it calculates.** The number matrix N = a^dagger a, with d levels.

**Equation.** N = diag(0, 1, ..., d-1).

**Steps.**
1. Check d in 1..=MAX_DIM and out with d*d entries.
2. Set all entries to 0.
3. For n = 0..d-1 set out[n d + n] = n.

**Range and errors.** `InvalidInput` for a bad d or a short out.

**Definition.** The diagonal matrix of the level numbers.

## thermal_state

**What it calculates.** The thermal density matrix of an oscillator cut at d levels, for a mean number nbar.

**Equation.** p_n = q^n / sum_{m<d} q^m, q = nbar/(1 + nbar); rho = diag(p_n).

**Steps.**
1. Check d in 1..=MAX_DIM; nbar finite and not negative; out with d*d entries.
2. Set all entries to 0.
3. q = nbar/(1 + nbar). For n = 0..d-1 store w_n = q^n on the diagonal (w_0 = 1, each next w times q) and add it to sum.
4. Divide each diagonal entry by sum.

**Range and errors.** `InvalidInput` for a bad d, nbar or out. The trace is 1 up to rounding. The mean number of the cut state is below nbar when d is small.

**Definition.** The geometric distribution of the Bose-Einstein occupation, cut at d levels and normalised (walls1994, gerry2005; read: none, see-also).

## coherent_ket

**What it calculates.** The coherent state |alpha> cut at d levels and normalised, as a ket.

**Equation.** c_n = alpha^n / sqrt(n!), then divide by sqrt(sum |c_n|^2).

**Steps.**
1. Check d in 1..=MAX_DIM; alpha finite with modulus at most 64; out with d entries.
2. c_0 = 1; for n = 1..d-1: c_n = c_{n-1} alpha / sqrt(n); keep the largest part m (at least 1).
3. e = the binary exponent of m. Scale all parts by 2^-e.
4. Divide by the square root of the sum of the squared moduli.

**Range and errors.** `InvalidInput` for a bad d, alpha or out. The recursion gives alpha^n / sqrt(n!) without a factorial. The scale by 2^e prevents overflow for large |alpha|.

**Definition.** The coherent state in the number basis without the factor exp(-|alpha|^2/2), which the normalisation replaces for the cut state (walls1994, gerry2005; read: none, see-also).

## spin_z

**What it calculates.** The spin matrix J_z of dimension d (spin j = (d-1)/2).

**Equation.** J_z[k,k] = k - j.

**Steps.**
1. Check d in 1..=MAX_DIM and out with d*d entries (checked by `number_operator`).
2. Write N = diag(0..d-1) with `number_operator`.
3. Subtract j = (d-1)/2 from each diagonal entry.

**Range and errors.** `InvalidInput` for a bad d or a short out.

**Definition.** The standard matrix of J_z in the basis ordered by rising m, with m = k - j.

## spin_raise

**What it calculates.** The raising matrix J_+ of dimension d.

**Equation.** J_+[k+1,k] = sqrt((k+1)(d-1-k)).

**Steps.**
1. Check d in 1..=MAX_DIM and out with d*d entries.
2. Set all entries to 0.
3. For k = 0..d-2 set out[(k+1) d + k] = sqrt((k+1)(d-1-k)).

**Range and errors.** `InvalidInput` for a bad d or a short out. For d = 1 the matrix is 0.

**Definition.** With j = (d-1)/2 and m = k - j, sqrt(j(j+1) - m(m+1)) = sqrt((k+1)(d-1-k)); this is the standard matrix element of J_+.

## spin_lower

**What it calculates.** The lowering matrix J_- of dimension d.

**Equation.** J_- = J_+^T; J_-[k,k+1] = sqrt((k+1)(d-1-k)).

**Steps.**
1. Check d in 1..=MAX_DIM; build J_+ with `spin_raise`.
2. For k = 0..d-2 copy entry (k+1,k) to (k,k+1) and set (k+1,k) to 0.

**Range and errors.** `InvalidInput` for a bad d or a short out.

**Definition.** The transpose of `spin_raise`; the matrix elements are real, so it is also the conjugate transpose.

## spin_x

**What it calculates.** The spin matrix J_x of dimension d.

**Equation.** J_x = (J_+ + J_-)/2.

**Steps.**
1. Check d in 1..=MAX_DIM; build J_+ with `spin_raise`.
2. For k = 0..d-2 halve the entry (k+1,k) and copy it to (k,k+1).

**Range and errors.** `InvalidInput` for a bad d or a short out.

**Definition.** J_x = (J_+ + J_-)/2 is the definition of J_x from the raising and lowering matrices.

## spin_y

**What it calculates.** The spin matrix J_y of dimension d.

**Equation.** J_y = (J_+ - J_-)/(2i); J_y[k,k+1] = i v/2, J_y[k+1,k] = -i v/2, v = sqrt((k+1)(d-1-k)).

**Steps.**
1. Check d in 1..=MAX_DIM; build J_x with `spin_x`, whose entries (k,k+1) and (k+1,k) are v/2.
2. For k = 0..d-2 set entry (k,k+1) to i times that value and entry (k+1,k) to -i times it.

**Range and errors.** `InvalidInput` for a bad d or a short out.

**Definition.** J_y = (J_+ - J_-)/(2i) is the definition of J_y; 1/(2i) = -i/2 gives the signs above.
