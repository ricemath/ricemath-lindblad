// Package lindblad implements the Lindblad master equation for small open quantum
// systems. It ports the Rust crate ricemath-lindblad in this repository.
// Units use hbar = 1; time is measured in the inverse unit of the Hamiltonian
// and rates. The package does not convert units.
package lindblad

// Version is the library version shared with the Rust crate.
const Version = "0.1.0"

// Float is a supported floating-point type.
type Float interface {
	~float32 | ~float64
}
