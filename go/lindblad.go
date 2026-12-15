package lindblad

// Version is the library version shared with the Rust crate.
const Version = "0.1.2"

// Float is a supported floating-point type.
type Float interface {
	~float32 | ~float64
}
