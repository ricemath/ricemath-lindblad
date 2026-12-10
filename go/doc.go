// Package lindblad calculates the Lindblad master equation for small open
// quantum systems. It is a port of the Rust crate ricemath-lindblad.
//
// The package is pure Go. It uses the standard library only. It needs no cgo
// and no other module.
//
// # Calculations
//
// The package holds 41 functions. They evolve a density matrix with
// [EvolveAdaptive], [EvolveRk4] and [EvolveExact]. They build the generator
// with [RHS], [Liouvillian] and [EffectiveHamiltonian]. They find a steady
// state with [SteadyState]. They make jump trajectories with [JumpTrajectory].
// They also give the matrix exponential [ComplexExpm], observations such as
// [Expectation], [PurityOf] and [VonNeumannEntropy], the oscillator and spin
// operators, and the closed forms for a qubit.
//
// # Types
//
// [Float] is the type set ~float32 | ~float64. [Complex] and [Model] are
// generic over [Float]. Use one float type for a whole calculation. Matrices
// are row-major slices of [Complex] with d*d entries. The dimension is
// between 1 and 16. Units use hbar = 1. The package converts no units.
//
// # Errors
//
// Functions return an error as the last result. Allocate the output and work
// slices before the call. Check the error before you use a result.
// [ErrInvalidInput] and [ErrNoValue] are the two categories. Test them with
// [errors.Is]. Use [errors.As] with [InvalidInputError] or [NoValueError] to
// read the details.
//
// # Examples
//
// The examples are in example_test.go. They show on pkg.go.dev with each
// function. The file docs/go.md of the repository has the full API table.
package lindblad
