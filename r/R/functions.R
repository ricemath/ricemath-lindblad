# Written by python3 -I tools/r/gen_r.py. Do not edit by hand.

complex_expm <- function(a, t, d = nrow(a), single = FALSE) {
  res <- .run("complex_expm", single, d, 0, -1,
              list(.cv(a)), c(t))
  .mat(res$out, d)
}

lindblad_rhs <- function(h, jumps, rates, rho, d = nrow(h), single = FALSE) {
  res <- .run("lindblad_rhs", single, d, 0, -1,
              list(.cv(h), .cv(jumps), .rv(rates), .cv(rho)), c())
  .mat(res$out, d)
}

liouvillian <- function(h, jumps, rates, d = nrow(h), single = FALSE) {
  res <- .run("liouvillian", single, d, 0, -1,
              list(.cv(h), .cv(jumps), .rv(rates)), c())
  .mat(res$out, d * d)
}

effective_hamiltonian <- function(h, jumps, rates, d = nrow(h), single = FALSE) {
  res <- .run("effective_hamiltonian", single, d, 0, -1,
              list(.cv(h), .cv(jumps), .rv(rates)), c())
  .mat(res$out, d)
}

evolve_adaptive <- function(h, jumps, rates, rho0, t, tol, d = nrow(h), single = FALSE) {
  res <- .run("evolve_adaptive", single, d, 0, -1,
              list(.cv(h), .cv(jumps), .rv(rates), .cv(rho0)), c(t, tol))
  list(rho = .mat(res$out, d), steps = res$size)
}

normalize_ket <- function(psi, d = length(psi), single = FALSE) {
  res <- .run("normalize_ket", single, d, 0, d,
              list(.cv(psi)), c())
  list(psi = res$out, norm = res$real)
}

jump_probabilities <- function(h, jumps, rates, psi, d = nrow(h), single = FALSE) {
  res <- .run("jump_probabilities", single, d, 0, length(rates),
              list(.cv(h), .cv(jumps), .rv(rates), .cv(psi)), c())
  list(probabilities = res$out, total = res$real)
}

apply_jump <- function(h, jumps, rates, which, psi, d = nrow(h), single = FALSE) {
  res <- .run("apply_jump", single, d, .count(which), d,
              list(.cv(h), .cv(jumps), .rv(rates), .cv(psi)), c())
  res$out
}

expectation <- function(op, rho, d = nrow(op), single = FALSE) {
  res <- .run("expectation", single, d, 0, 1,
              list(.cv(op), .cv(rho)), c())
  res$out[1]
}

trace_of <- function(a, d = nrow(a), single = FALSE) {
  res <- .run("trace_of", single, d, 0, 1,
              list(.cv(a)), c())
  res$out[1]
}

hermiticity_defect <- function(a, d = nrow(a), single = FALSE) {
  res <- .run("hermiticity_defect", single, d, 0, 1,
              list(.cv(a)), c())
  res$real
}

purity_of <- function(rho, d = nrow(rho), single = FALSE) {
  res <- .run("purity_of", single, d, 0, 1,
              list(.cv(rho)), c())
  res$real
}

hermitian_eigenvalues <- function(a, d = nrow(a), single = FALSE) {
  res <- .run("hermitian_eigenvalues", single, d, 0, d,
              list(.cv(a)), c())
  res$out
}

von_neumann_entropy <- function(rho, d = nrow(rho), single = FALSE) {
  res <- .run("von_neumann_entropy", single, d, 0, 1,
              list(.cv(rho)), c())
  res$real
}

trace_distance <- function(rho, sigma, d = nrow(rho), single = FALSE) {
  res <- .run("trace_distance", single, d, 0, 1,
              list(.cv(rho), .cv(sigma)), c())
  res$real
}

hermitian_eigensystem <- function(a, d = nrow(a), single = FALSE) {
  res <- .run("hermitian_eigensystem", single, d, 0, 1,
              list(.cv(a)), c())
  list(values = res$values, vectors = .mat(res$vectors, d))
}

state_fidelity <- function(rho, sigma, d = nrow(rho), single = FALSE) {
  res <- .run("state_fidelity", single, d, 0, 1,
              list(.cv(rho), .cv(sigma)), c())
  res$real
}

destroy <- function(d, single = FALSE) {
  res <- .run("destroy", single, d, 0, -1,
              list(), c())
  .mat(res$out, d)
}

create <- function(d, single = FALSE) {
  res <- .run("create", single, d, 0, -1,
              list(), c())
  .mat(res$out, d)
}

number_operator <- function(d, single = FALSE) {
  res <- .run("number_operator", single, d, 0, -1,
              list(), c())
  .mat(res$out, d)
}

thermal_state <- function(d, nbar, single = FALSE) {
  res <- .run("thermal_state", single, d, 0, -1,
              list(), c(nbar))
  .mat(res$out, d)
}

coherent_ket <- function(d, alpha, single = FALSE) {
  res <- .run("coherent_ket", single, d, 0, d,
              list(as.complex(alpha)), c())
  res$out
}

spin_z <- function(d, single = FALSE) {
  res <- .run("spin_z", single, d, 0, -1,
              list(), c())
  .mat(res$out, d)
}

spin_raise <- function(d, single = FALSE) {
  res <- .run("spin_raise", single, d, 0, -1,
              list(), c())
  .mat(res$out, d)
}

spin_lower <- function(d, single = FALSE) {
  res <- .run("spin_lower", single, d, 0, -1,
              list(), c())
  .mat(res$out, d)
}

spin_x <- function(d, single = FALSE) {
  res <- .run("spin_x", single, d, 0, -1,
              list(), c())
  .mat(res$out, d)
}

spin_y <- function(d, single = FALSE) {
  res <- .run("spin_y", single, d, 0, -1,
              list(), c())
  .mat(res$out, d)
}

propagator <- function(h, jumps, rates, t, d = nrow(h), single = FALSE) {
  res <- .run("propagator", single, d, 0, -1,
              list(.cv(h), .cv(jumps), .rv(rates)), c(t))
  .mat(res$out, d * d)
}

evolve_exact <- function(h, jumps, rates, rho0, t, d = nrow(h), single = FALSE) {
  res <- .run("evolve_exact", single, d, 0, -1,
              list(.cv(h), .cv(jumps), .rv(rates), .cv(rho0)), c(t))
  .mat(res$out, d)
}

two_time_correlation <- function(h, jumps, rates, a, b, rho, tau, d = nrow(h), single = FALSE) {
  res <- .run("two_time_correlation", single, d, 0, 1,
              list(.cv(h), .cv(jumps), .rv(rates), .cv(a), .cv(b), .cv(rho)), c(tau))
  res$out[1]
}

correlation_series <- function(h, jumps, rates, a, b, rho, dtau, samples, d = nrow(h), single = FALSE) {
  res <- .run("correlation_series", single, d, 0, .count(samples),
              list(.cv(h), .cv(jumps), .rv(rates), .cv(a), .cv(b), .cv(rho)), c(dtau))
  res$out
}

evolve_rk4 <- function(h, jumps, rates, rho0, t, steps, d = nrow(h), single = FALSE) {
  res <- .run("evolve_rk4", single, d, .count(steps), -1,
              list(.cv(h), .cv(jumps), .rv(rates), .cv(rho0)), c(t))
  .mat(res$out, d)
}

evolve_rk4_driven <- function(h, jumps, rates, h1, omega, rho0, t, steps, d = nrow(h), single = FALSE) {
  res <- .run("evolve_rk4_driven", single, d, .count(steps), -1,
              list(.cv(h), .cv(jumps), .rv(rates), .cv(h1), .cv(rho0)), c(omega, t))
  .mat(res$out, d)
}

steady_state <- function(h, jumps, rates, d = nrow(h), single = FALSE) {
  res <- .run("steady_state", single, d, 0, -1,
              list(.cv(h), .cv(jumps), .rv(rates)), c())
  .mat(res$out, d)
}

no_jump_evolve <- function(h, jumps, rates, psi, t, d = nrow(h), single = FALSE) {
  res <- .run("no_jump_evolve", single, d, 0, d,
              list(.cv(h), .cv(jumps), .rv(rates), .cv(psi)), c(t))
  list(psi = res$out, survival = res$real)
}

jump_trajectory <- function(h, jumps, rates, psi0, t, uniforms, d = nrow(h), single = FALSE) {
  res <- .run("jump_trajectory", single, d, 0, d,
              list(.cv(h), .cv(jumps), .rv(rates), .cv(psi0), .rv(uniforms)), c(t))
  list(psi = res$out, jumps = res$size)
}

qubit_relaxation <- function(gamma1, gamma_phi, omega, rho0, t, single = FALSE) {
  res <- .run("qubit_relaxation", single, 2, 0, 4,
              list(.cv(rho0)), c(gamma1, gamma_phi, omega, t))
  .mat(res$out, 2)
}

driven_qubit_steady_state <- function(omega_rabi, detuning, gamma1, gamma_phi, single = FALSE) {
  res <- .run("driven_qubit_steady_state", single, 2, 0, 4,
              list(), c(omega_rabi, detuning, gamma1, gamma_phi))
  .mat(res$out, 2)
}

qubit_thermal_relaxation <- function(gamma1, nbar, gamma_phi, omega, rho0, t, single = FALSE) {
  res <- .run("qubit_thermal_relaxation", single, 2, 0, 4,
              list(.cv(rho0)), c(gamma1, nbar, gamma_phi, omega, t))
  .mat(res$out, 2)
}

bloch_vector <- function(rho, single = FALSE) {
  res <- .run("bloch_vector", single, 2, 0, 3,
              list(.cv(rho)), c())
  res$out
}

bloch_state <- function(x, y, z, single = FALSE) {
  res <- .run("bloch_state", single, 2, 0, 4,
              list(), c(x, y, z))
  .mat(res$out, 2)
}
