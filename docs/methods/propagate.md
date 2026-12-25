# Methods: src/propagate.rs

## propagator

**What it calculates.** The d^2 x d^2 matrix P(t) = exp(t S) that moves vec(rho) forward by the time t.

**Equation.** vec(rho(t)) = P(t) vec(rho(0)), P(t) = exp(t S), S the matrix of `liouvillian`.

**Steps.**
1. Check t finite, out at least n*n and work at least 3 n*n, with n = d*d.
2. Build S in work with `liouvillian` (the first n entries of out serve as scratch).
3. Compute exp(t S) into out with the routine of `complex_expm` (without a second input check).

**Range and errors.** `InvalidInput` for a non-finite t or short slices. `NoValue` when the norm of t S or the exponential overflows. A negative t is allowed.

**Derivation.** Start from the master equation in the vec form, d vec(rho)/dt = S vec(rho), a linear equation with constant matrix S (see `liouvillian`), and exp(M) = sum_k M^k/k!. The series converges for every square matrix. Term by term, d/dt exp(t S) = sum_{k>=1} t^(k-1) S^k/(k-1)! = S exp(t S), and exp(0) = I. So v(t) = exp(t S) v(0) satisfies the equation and the start value; a linear equation with constant coefficients has one solution for a given start value, so it is the solution. The matrix P(t) is exp(t S). The numbers come from `complex_expm`, whose method is still open; the derivation covers the formula, not the digits of that routine. Breuer and Petruccione (breuer2002, read: none) is see-also.

## evolve_exact

**What it calculates.** The state rho(t) of a constant model, from rho0, by the exact propagator.

**Equation.** vec(rho(t)) = exp(t S) vec(rho0).

**Steps.**
1. Check rho0 (d*d finite entries), t finite, out at least d*d, work at least 4 n*n with n = d*d, in this order.
2. Build P = exp(t S) with `propagator` in work.
3. For each row r: out_r = sum_c P_rc rho0_c, c ascending.

**Range and errors.** `InvalidInput` for a bad argument; `NoValue` as in `propagator`.

**Derivation.** Same derivation as `propagator`: the solution of d v/dt = S v with start value v(0) is v(t) = exp(t S) v(0). The function applies the matrix P(t) to the start vector by the sums above. The digits depend on `complex_expm`, whose method is open.

## two_time_correlation

**What it calculates.** The two-time correlation C(tau) = Tr(A exp(L tau)(B rho)), at one delay tau.

**Equation.** C(tau) = Tr(A Y), vec(Y) = exp(S tau) vec(B rho), the product B rho taken first.

**Steps.**
1. Check a, b and rho (d*d finite entries each) and tau not negative (name "tau").
2. Call `correlation_series` with the step tau and two output places.
3. Return the second sample, the one at the delay tau.

**Range and errors.** `InvalidInput` for a bad a, b, rho or tau, or short work (at least 4 n*n + 2 n with n = d*d); `NoValue` as in `propagator`.

**Source.** The rule that a correlation <A(tau) B(0)> is the trace of A with the evolved B rho is the quantum regression rule in breuer2002 (read: none, locator missing). It is not derived here, because it needs the assumptions of the book. No text was read, so this function stays in the gap list.

## correlation_series

**What it calculates.** The series C(m dtau), m = 0, 1, ..., len(out) - 1.

**Equation.** C(m dtau) = Tr(A Y_m), Y_0 = B rho, vec(Y_{m+1}) = exp(S dtau) vec(Y_m).

**Steps.**
1. Check a, b, rho and dtau not negative (name "dtau"); out at least 1; work at least 4 n*n + 2 n.
2. P = exp(dtau S) with `propagator`. X = B rho (a matrix product).
3. For each output place: write Tr(A X) = sum_ij A_ij X_ji; then X = P X (matrix-vector product).

**Range and errors.** As `two_time_correlation`. The first sample is at the delay 0.

**Source.** The same quantity as `two_time_correlation` for many delays; it is the bulk form and shares its open source (breuer2002, read: none).
