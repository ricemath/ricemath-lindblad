# Methods: src/expm.rs

## complex_expm

**What it calculates.** The matrix exponential exp(t A) of a complex n x n matrix A, for a real number t.

**Equation.** exp(M) = sum_{k>=0} M^k / k!. With B = t A and the integer s >= 0 chosen so that |B|_1 / 2^s <= 1/2, exp(B) = (exp(B / 2^s))^(2^s). The Taylor polynomial of degree q replaces the series: P = I + B(I + B/2 (I + B/3 (... (I + B/q)))). Here q = 16 for f64 and q = 8 for f32. |.|_1 is the largest column sum of |re| + |im|.

**Steps.**
1. Check n in 1..=MAX_SUPER, a with n*n finite entries, t finite, out at least n*n, work at least 2 n*n, in this order (`InvalidInput` with the argument name).
2. B = t A, entry by entry (`scale`). Compute v = the largest column sum of |re B_ij| + |im B_ij|. When v is not finite, return `NoValue` ("the norm of t A overflows").
3. s = 0; while v > 1/2: v = v/2, s = s + 1. Multiply each part of B by 2^-s (exact).
4. P = I. For k = q down to 1: W = B P (each sum over the inner index ascending), then P = I + W / k.
5. Repeat s times: W = P P, then P = W.
6. When an entry of P is not finite, return `NoValue` ("the exponential overflows"). Else the result is in `out`.

**Range and errors.** `InvalidInput` as in step 1. `NoValue` at step 2 or 6. For |B| <= 1/2 the cut-off remainder of the Taylor series is below the machine epsilon for both degrees. For a large norm the many squarings can lose digits when the matrix is far from normal.

**Source.** The method of scaling and squaring with a Taylor polynomial is described in moler2003 and higham2005 (read: none, locator missing). The degrees 16 and 8 and the bound 1/2 are the choice of this code. No text was read, so this function stays in the gap list.
