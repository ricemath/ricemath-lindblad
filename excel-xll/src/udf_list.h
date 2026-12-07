/* X(C function, Excel id, type text, shape, argument names, help); name LINDBLAD.<id>.
   shape: one letter per Excel argument. D dimension 1..256, d model dimension 1..16, n number, i count, c and R complex
   slice (re, im, row by row), r and u real slice. In the fixture results c and r come after a count; R and u take the rest.
   A model is "dccr": d, h, jumps, rates. The order of the rows is the order of the fixture function numbers. */
#ifndef UDF_PATTERNS
#define UDF_PATTERNS
#define PAT_Dcn(B, Q) B(0), Q(1), B(2)
#define PAT_dccrR(B, Q) B(0), Q(1), Q(2), Q(3), Q(4)
#define PAT_dccr(B, Q) B(0), Q(1), Q(2), Q(3)
#define PAT_dccrcnn(B, Q) B(0), Q(1), Q(2), Q(3), Q(4), B(5), B(6)
#define PAT_DR(B, Q) B(0), Q(1)
#define PAT_dccriR(B, Q) B(0), Q(1), Q(2), Q(3), B(4), Q(5)
#define PAT_DcR(B, Q) B(0), Q(1), Q(2)
#define PAT_D(B, Q) B(0)
#define PAT_Dn(B, Q) B(0), B(1)
#define PAT_Dnn(B, Q) B(0), B(1), B(2)
#define PAT_dccrn(B, Q) B(0), Q(1), Q(2), Q(3), B(4)
#define PAT_dccrcn(B, Q) B(0), Q(1), Q(2), Q(3), Q(4), B(5)
#define PAT_dccrcccn(B, Q) B(0), Q(1), Q(2), Q(3), Q(4), Q(5), Q(6), B(7)
#define PAT_dccrcccni(B, Q) B(0), Q(1), Q(2), Q(3), Q(4), Q(5), Q(6), B(7), B(8)
#define PAT_dccrcni(B, Q) B(0), Q(1), Q(2), Q(3), Q(4), B(5), B(6)
#define PAT_dccrcncni(B, Q) B(0), Q(1), Q(2), Q(3), Q(4), B(5), Q(6), B(7), B(8)
#define PAT_dccrcnu(B, Q) B(0), Q(1), Q(2), Q(3), Q(4), B(5), Q(6)
#define PAT_nnncn(B, Q) B(0), B(1), B(2), Q(3), B(4)
#define PAT_nnnn(B, Q) B(0), B(1), B(2), B(3)
#define PAT_nnnncn(B, Q) B(0), B(1), B(2), B(3), Q(4), B(5)
#define PAT_R(B, Q) Q(0)
#define PAT_nnn(B, Q) B(0), B(1), B(2)
#endif
X(complex_expm, "COMPLEX_EXPM", "QBQB$", Dcn, "n,a,t",
  "Matrix exponential exp(t A). n: dimension 1..256; a: n*n complex entries (re, im, row by row); t: inverse unit of a.")
X(lindblad_rhs, "LINDBLAD_RHS", "QBQQQQ$", dccrR, "d,h,jumps,rates,rho",
  "Lindblad derivative of rho, in state units per time. d: 1..16; h, rates: inverse time units (hbar=1).")
X(liouvillian, "LIOUVILLIAN", "QBQQQ$", dccr, "d,h,jumps,rates",
  "Liouvillian with d^4 complex entries, in inverse time units (hbar=1). d: 1..16.")
X(effective_hamiltonian, "EFFECTIVE_HAMILTONIAN", "QBQQQ$", dccr, "d,h,jumps,rates",
  "Effective non-Hermitian Hamiltonian with d*d complex entries, in inverse time units (hbar=1). d: 1..16.")
X(evolve_adaptive, "EVOLVE_ADAPTIVE", "QBQQQQBB$", dccrcnn, "d,h,jumps,rates,rho0,t,tol",
  "Adaptive evolution of rho0 to time t (time unit of 1/h). Result: accepted steps, then rho. tol: relative error.")
X(normalize_ket, "NORMALIZE_KET", "QBQ$", DR, "d,psi",
  "Normalized ket psi/|psi| (state units). Result: the norm, then d complex entries.")
X(jump_probabilities, "JUMP_PROBABILITIES", "QBQQQQ$", dccrR, "d,h,jumps,rates,psi",
  "Jump rates of the operators for psi, in inverse time units. Result: the sum, then one rate per operator.")
X(apply_jump, "APPLY_JUMP", "QBQQQBQ$", dccriR, "d,h,jumps,rates,which,psi",
  "Normalized ket after jump number which (from 0). Result: d complex entries.")
X(expectation, "EXPECTATION", "QBQQ$", DcR, "d,op,rho",
  "Expectation Tr(op rho), in the unit of op. Result: re, im.")
X(trace_of, "TRACE_OF", "QBQ$", DR, "d,a",
  "Trace of a d*d matrix, in the unit of a. Result: re, im.")
X(hermiticity_defect, "HERMITICITY_DEFECT", "QBQ$", DR, "d,a",
  "Largest entry of |a - a^H|, in the unit of a.")
X(purity_of, "PURITY_OF", "QBQ$", DR, "d,rho",
  "Purity Re Tr(rho rho), without unit; 1/d to 1.")
X(hermitian_eigenvalues, "HERMITIAN_EIGENVALUES", "QBQ$", DR, "d,a",
  "The d ascending eigenvalues of a Hermitian matrix, in the unit of a.")
X(von_neumann_entropy, "VON_NEUMANN_ENTROPY", "QBQ$", DR, "d,rho",
  "Von Neumann entropy of rho in nats.")
X(trace_distance, "TRACE_DISTANCE", "QBQQ$", DcR, "d,rho,sigma",
  "Trace distance of two states, without unit; 0 to 1.")
X(hermitian_eigensystem, "HERMITIAN_EIGENSYSTEM", "QBQ$", DR, "d,a",
  "Eigenvalues (d, ascending, unit of a), then the eigenvector columns (d*d complex entries).")
X(state_fidelity, "STATE_FIDELITY", "QBQQ$", DcR, "d,rho,sigma",
  "Fidelity of two states, without unit; 0 to 1.")
X(destroy, "DESTROY", "QB$", D, "d", "Oscillator annihilation operator, d*d complex entries, dimensionless.")
X(create, "CREATE", "QB$", D, "d", "Oscillator creation operator, d*d complex entries, dimensionless.")
X(number_operator, "NUMBER_OPERATOR", "QB$", D, "d", "Oscillator number operator, d*d complex entries, dimensionless.")
X(thermal_state, "THERMAL_STATE", "QBB$", Dn, "d,nbar",
  "Truncated thermal state, d*d complex entries, trace 1. nbar: mean quantum number (at least 0).")
X(coherent_ket, "COHERENT_KET", "QBBB$", Dnn, "d,alpha_re,alpha_im",
  "Truncated coherent ket, d complex entries, norm 1. alpha: dimensionless amplitude.")
X(spin_z, "SPIN_Z", "QB$", D, "d", "Spin operator J_z in units of hbar, d*d complex entries (d = 2j+1).")
X(spin_raise, "SPIN_RAISE", "QB$", D, "d", "Spin operator J_+ in units of hbar, d*d complex entries (d = 2j+1).")
X(spin_lower, "SPIN_LOWER", "QB$", D, "d", "Spin operator J_- in units of hbar, d*d complex entries (d = 2j+1).")
X(spin_x, "SPIN_X", "QB$", D, "d", "Spin operator J_x in units of hbar, d*d complex entries (d = 2j+1).")
X(spin_y, "SPIN_Y", "QB$", D, "d", "Spin operator J_y in units of hbar, d*d complex entries (d = 2j+1).")
X(propagator, "PROPAGATOR", "QBQQQB$", dccrn, "d,h,jumps,rates,t",
  "Propagator exp(t L) with d^4 complex entries. t: inverse unit of h (hbar=1).")
X(evolve_exact, "EVOLVE_EXACT", "QBQQQQB$", dccrcn, "d,h,jumps,rates,rho0,t",
  "Exact state at time t, d*d complex entries. t: inverse unit of h (hbar=1).")
X(two_time_correlation, "TWO_TIME_CORRELATION", "QBQQQQQQB$", dccrcccn, "d,h,jumps,rates,a,b,rho,tau",
  "Correlation Tr(a exp(tau L)(b rho)), in the unit of a*b. tau: inverse unit of h. Result: re, im.")
X(correlation_series, "CORRELATION_SERIES", "QBQQQQQQBB$", dccrcccni, "d,h,jumps,rates,a,b,rho,dtau,samples",
  "Correlation at samples times 0, dtau, ... (1..65536); dtau: inverse unit of h. Result: samples complex entries.")
X(evolve_rk4, "EVOLVE_RK4", "QBQQQQBB$", dccrcni, "d,h,jumps,rates,rho0,t,steps",
  "Fourth order Runge-Kutta state at time t (inverse unit of h) in steps equal steps; d*d complex entries.")
X(evolve_rk4_driven, "EVOLVE_RK4_DRIVEN", "QBQQQQBQBB$", dccrcncni, "d,h,jumps,rates,h1,omega,rho0,t,steps",
  "Runge-Kutta state at time t with drive h + h1 cos(omega t); omega, h, h1: inverse time units; t: time.")
X(steady_state, "STEADY_STATE", "QBQQQ$", dccr, "d,h,jumps,rates",
  "Steady state of the Liouvillian, d*d complex entries, trace 1; h, rates: inverse time units (hbar=1).")
X(no_jump_evolve, "NO_JUMP_EVOLVE", "QBQQQQB$", dccrcn, "d,h,jumps,rates,psi,t",
  "No-jump evolution of psi to time t (inverse unit of h). Result: the survival probability, then d complex entries.")
X(jump_trajectory, "JUMP_TRAJECTORY", "QBQQQQBQ$", dccrcnu, "d,h,jumps,rates,psi0,t,uniforms",
  "Jump trajectory of psi0 to time t (inverse unit of h); uniforms in [0,1). Result: the jump count, then d entries.")
X(qubit_relaxation, "QUBIT_RELAXATION", "QBBBQB$", nnncn, "gamma1,gamma_phi,omega,rho0,t",
  "Qubit state (2*2 complex entries) at time t. Rates and omega: inverse time units; t: time.")
X(driven_qubit_steady_state, "DRIVEN_QUBIT_STEADY_STATE", "QBBBB$", nnnn, "omega_rabi,detuning,gamma1,gamma_phi",
  "Steady state of a driven qubit (2*2 complex entries). All four numbers: inverse time units.")
X(qubit_thermal_relaxation, "QUBIT_THERMAL_RELAXATION", "QBBBBQB$", nnnncn, "gamma1,nbar,gamma_phi,omega,rho0,t",
  "Qubit state (2*2 complex entries) at time t. gamma1, gamma_phi, omega: inverse time units; nbar: mean number.")
X(bloch_vector, "BLOCH_VECTOR", "QQ$", R, "rho", "Bloch vector (x, y, z) of a qubit state, without unit.")
X(bloch_state, "BLOCH_STATE", "QBBB$", nnn, "x,y,z", "Qubit state (2*2 complex entries) of a Bloch vector; each of x, y, z without unit.")
