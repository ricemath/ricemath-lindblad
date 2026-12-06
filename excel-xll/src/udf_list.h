/* One line per UDF: X(C function, Excel id, type text, shape, argument names, help).
   The Excel name is LINDBLAD.<id>. Shapes: EXPM, RHS, LIOU, EFF. */
X(complex_expm, "COMPLEX_EXPM", "QBQB$", EXPM, "n,a,t",
  "Matrix exponential exp(t A). n: dimension 1..256; a: n*n complex entries (re, im, row by row); t: inverse unit of a.")
X(lindblad_rhs, "LINDBLAD_RHS", "QBQQQQ$", RHS, "d,h,jumps,rates,rho",
  "Lindblad derivative of rho, in state units per time. d: 1..16; h, rates: inverse time units (hbar=1).")
X(liouvillian, "LIOUVILLIAN", "QBQQQ$", LIOU, "d,h,jumps,rates",
  "Liouvillian with d^4 complex entries, in inverse time units (hbar=1). d: 1..16.")
X(effective_hamiltonian, "EFFECTIVE_HAMILTONIAN", "QBQQQ$", EFF, "d,h,jumps,rates",
  "Effective non-Hermitian Hamiltonian with d*d complex entries, in inverse time units (hbar=1). d: 1..16.")
