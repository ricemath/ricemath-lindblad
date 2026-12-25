# Methods: src/qubit.rs

## qubit_relaxation

**What it calculates.** The state of a two-level system with decay and dephasing, at time t, from a start state.

**Equation.** With gamma2 = gamma1/2 + gamma_phi: rho_ee(t) = rho_ee e^(-gamma1 t); rho_gg(t) = rho_gg + rho_ee (1 - e^(-gamma1 t)); rho_eg(t) = rho_eg e^(-gamma2 t) e^(-i omega t) (entry (1,0) of the matrix, level 1 excited).

**Steps.**
1. Check gamma1 and gamma_phi not negative, omega finite, rho0 a 2x2 Hermitian matrix, t not negative, out at least 4.
2. Compute decay = e^(-gamma1 t), remain = -expm1(-gamma1 t), envelope = e^(-gamma2 t), rotation = cos(omega t) - i sin(omega t).
3. Write ground = rho_gg + rho_ee * remain, excited = rho_ee * decay, coherence = rho_10 * rotation * envelope; entry (0,1) is its conjugate.

**Range and errors.** `InvalidInput` for a bad argument. No `NoValue`. Units: rates in 1/time, omega in 1/time (hbar = 1).

**Source.** A closed form of the Lindblad equation with the jump sqrt(gamma1) sigma_minus and a dephasing rate gamma_phi, from the books breuer2002 and allen1975 (read: none, locator missing). It is not derived here, so this function stays in the gap list.

## driven_qubit_steady_state

**What it calculates.** The steady state of a driven two-level system.

**Equation.** With gamma2 = gamma1/2 + gamma_phi, W the Rabi frequency, D the detuning: rho_ee = W^2 gamma2 / (2 gamma1 (gamma2^2 + D^2) + 2 W^2 gamma2); rho_gg = 1 - rho_ee; rho_eg = -W gamma1 (D + i gamma2) / (2 gamma1 (gamma2^2 + D^2) + 2 W^2 gamma2).

**Steps.**
1. Check omega_rabi and detuning finite, gamma1 finite and positive (`InvalidInput` "gamma1" when 0), gamma_phi not negative, out at least 4.
2. Find the largest of |omega_rabi|, |detuning|, gamma1, gamma_phi; scale all four by 2^-exponent (exact).
3. Compute quad = gamma2^2 + D^2, weight = W^2 gamma2, denominator = 2 (gamma1 quad + weight).
4. Write excited = weight/denominator, ground = (2 gamma1 quad + weight)/denominator, coherence = -(W gamma1 D + i W gamma1 gamma2)/denominator.

**Range and errors.** `InvalidInput` for a bad argument. The scaling makes the result independent of the unit; the formulas are homogeneous of degree 0.

**Source.** The steady state of the optical Bloch equations (allen1975, breuer2002; read: none, locator missing). It is not derived here, so this function stays in the gap list.

## qubit_thermal_relaxation

**What it calculates.** The state of a two-level system with decay and absorption at a mean photon number nbar, at time t.

**Equation.** G = gamma1 (2 nbar + 1), q = nbar/(2 nbar + 1), tau = rho_gg + rho_ee: rho_gg(t) = rho_gg e^(-G t) + tau (1 - q)(1 - e^(-G t)); rho_ee(t) = rho_ee e^(-G t) + tau q (1 - e^(-G t)); rho_eg(t) = rho_eg e^(-i omega t) e^(-(G/2 + gamma_phi) t).

**Steps.**
1. Check gamma1, nbar, gamma_phi not negative, omega finite, rho0 a 2x2 Hermitian matrix, t not negative, out at least 4.
2. Compute G, q, decay = e^(-G t), remain = -expm1(-G t), rotation, envelope = e^(-(G/2 + gamma_phi) t).
3. Write ground, excited and coherence by the formulas. When G or a result is not finite return `NoValue`.

**Range and errors.** `InvalidInput` for a bad argument; `NoValue` ("thermal evolution is not finite") for a non-finite result.

**Source.** A closed form of the Lindblad equation with a thermal bath, in the form of breuer2002 (read: none, locator missing). It is not derived here, so this function stays in the gap list.

## bloch_vector

**What it calculates.** The Bloch vector (x, y, z) of a 2x2 density matrix.

**Equation.** x = 2 Re rho_10, y = 2 Im rho_10, z = rho_11 - rho_00.

**Steps.**
1. Check rho a 2x2 Hermitian matrix and out at least 3.
2. Write the three values.

**Range and errors.** `InvalidInput` for a bad argument. No `NoValue`. The trace is not checked.

**Definition.** The definition of the Bloch vector for the level order (ground, excited), with z = +1 for the excited state.

## bloch_state

**What it calculates.** The 2x2 density matrix of a Bloch vector (x, y, z).

**Equation.** rho_00 = (1 - z)/2, rho_11 = (1 + z)/2, rho_10 = (x + i y)/2, rho_01 = conj(rho_10).

**Steps.**
1. Check x, y, z finite and out at least 4.
2. Write the four entries.

**Range and errors.** `InvalidInput` for a bad argument. A vector longer than 1 gives a matrix that is not a state; the function does not check the length.

**Definition.** The inverse of `bloch_vector` for a Hermitian matrix of trace 1.
