# Methods: src/adaptive.rs

## evolve_adaptive

**What it calculates.** The density matrix rho(t) of a constant model, by steps of the embedded Dormand-Prince 5(4) pair. The step size changes after each trial. The return value is the number of accepted steps.

**Equation.** The state obeys d rho/dt = f(rho), the right side of the Lindblad equation (see `lindblad_rhs`), in units with hbar = 1 (time in 1/rate). One trial step of size h uses stages k1 = f(y), k_s = f(y + h sum_{j<s} a_sj k_j) for s = 2..6, the fifth-order result y5 = y + h sum_j b_j k_j and k7 = f(y5). The error estimate is err = h sum_{j=1..7} e_j k_j. The coefficients are the fractions a2 = [1/5]; a3 = [3/40, 9/40]; a4 = [44/45, -56/15, 32/9]; a5 = [19372/6561, -25360/2187, 64448/6561, -212/729]; a6 = [9017/3168, -355/33, 46732/5247, 49/176, -5103/18656]; b = [35/384, 0, 500/1113, 125/192, -2187/6784, 11/84]; e = [71/57600, 0, -71/16695, 71/1920, -17253/339200, 22/525, -1/40].

**Steps.**
1. Check rho0 (d*d finite entries), t (finite, not negative), tol (finite, from 64 eps to 1/16), out (at least d*d) and work (at least 12 d*d), in this order. A wrong value gives `InvalidInput` with the argument name.
2. Copy rho0 to out. Set h = t/64, tau = 0, accepted = 0, attempts = 0.
3. While tau < t: if attempts is 100000, return `NoValue` ("the step limit was reached"). Set last = (h >= t - tau); when last, set h = t - tau.
4. Make one trial step. The scale is sc = tol max(1, max |y_ij|), the ratio is r = max_ij |err_ij| / sc, where |.| is the modulus.
5. When r <= 1: copy y5 to the state, set tau = t when last, else tau + h; add 1 to accepted. A rejected step keeps the state.
6. The factor is 5 when r <= 0, else min(5, max(1/5, 0.9 r^(-1/5))). Set h = h * factor and add 1 to attempts.
7. Return accepted. For t = 0 the loop does not run and the result is 0.

**Range and errors.** `InvalidInput` for a bad argument as in step 1; `NoValue` after 100000 attempts. The error control is local: tol does not bound the error at time t.

**Source.** The pair and its coefficients are published in dormand1980 (read: none, locator missing). The step factor 0.9 r^(-1/5) with limits 1/5 and 5 is the rule of this code. No text was read, so this function stays in the gap list.
