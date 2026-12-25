# Methods: src/rk4.rs

## evolve_rk4

**What it calculates.** The state rho(t) by the classical Runge-Kutta method of order 4, with a fixed number of steps.

**Equation.** y_{n+1} = y_n + (h/6)(k1 + 2 k2 + 2 k3 + k4); k1 = L(y), k2 = L(y + h k1/2), k3 = L(y + h k2/2), k4 = L(y + h k3); h = t/steps.

**Steps.**
1. Check rho0 (d*d finite entries), t finite, steps in 1..=1048576, out at least d*d, work at least 5 d*d.
2. Copy rho0 to out. When t = 0 return.
3. For each step: k1 = L(y); acc = k1; s = y + (h/2) k1; k2 = L(s), acc += 2 k2, s = y + (h/2) k2; k3 = L(s), acc += 2 k3, s = y + h k3; k4 = L(s); acc += k4; y += (h/6) acc.

**Range and errors.** `InvalidInput` for a bad argument. No `NoValue`: an overflow gives infinity in the result. A negative t is allowed.

**Source.** The method is the classical fourth-order Runge-Kutta method (butcher2016, read: none, locator missing). L is `lindblad_rhs`. No text was read, so this function stays in the gap list.

## evolve_rk4_driven

**What it calculates.** The state rho(t) of a model with the extra term cos(omega s) H1, by Runge-Kutta 4.

**Equation.** d rho/ds = L(rho) - i cos(omega s) [H1, rho]; the same four stages as `evolve_rk4`, with the time s = n h, n h + h/2, n h + h/2, n h + h.

**Steps.**
1. Check h1 a Hermitian d x d matrix and omega finite, then the checks of `evolve_rk4`.
2. At each stage compute L(y) and add -i cos(omega s) (H1 y - y H1) for the stage time s.
3. Combine the stages as in `evolve_rk4`.

**Range and errors.** `InvalidInput` for a bad argument. As `evolve_rk4`.

**Source.** The same fourth-order method for a right side that depends on time (butcher2016, read: none, locator missing). No text was read, so this function stays in the gap list.
