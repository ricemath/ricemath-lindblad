package lindblad_test

import (
	"errors"
	"fmt"

	lindblad "github.com/ricemath/ricemath-lindblad-rust/go"
)

// ExampleComplexExpm uses the first successful complex_expm row of values.tsv.
func ExampleComplexExpm() {
	// docs:start
	a := []lindblad.Complex[float64]{{Re: 0.7113844752311707, Im: -0.48732098937034607}}
	out := make([]lindblad.Complex[float64], 1)
	work := make([]lindblad.Complex[float64], 2)
	if err := lindblad.ComplexExpm(1, a, 1.0, out, work); err != nil {
		panic(err)
	}
	fmt.Printf("exp(t A): %.10g %.10g\n", out[0].Re, out[0].Im)
	// docs:end

	// Output:
	// exp(t A): 1.799705282 -0.9537571467
}

// ExampleRHS uses the first successful lindblad_rhs row of values.tsv.
func ExampleRHS() {
	h := []lindblad.Complex[float64]{{Re: -0.022545522078871727, Im: 0.0}}
	jumps := []lindblad.Complex[float64]{{Re: 0.8273604512214661, Im: -0.8707357048988342}}
	model, err := lindblad.NewModel(1, h, jumps, []float64{0.4317513406276703})
	if err != nil {
		panic(err)
	}
	rho := []lindblad.Complex[float64]{{Re: 0.32036325335502625, Im: -0.035189058631658554}}
	out := make([]lindblad.Complex[float64], 1)
	work := make([]lindblad.Complex[float64], 2)
	if err := lindblad.RHS(&model, rho, out, work); err != nil {
		panic(err)
	}
	fmt.Printf("L(rho): %.10g %.10g\n", out[0].Re, out[0].Im)
	// Output:
	// L(rho): 0 -5.991753491e-18
}

// ExampleExpectation uses the first successful expectation row of values.tsv.
func ExampleExpectation() {
	op := []lindblad.Complex[float64]{{Re: 0.25566035509109497, Im: -0.7718732953071594}}
	rho := []lindblad.Complex[float64]{{Re: -0.8731037378311157, Im: 0.802282452583313}}
	value, err := lindblad.Expectation(1, op, rho)
	if err != nil {
		panic(err)
	}
	fmt.Printf("expectation: %.10g %.10g\n", value.Re, value.Im)
	// Output:
	// expectation: 0.3960423888 0.879037276
}

// ExampleDestroy uses the first successful destroy row of values.tsv.
func ExampleDestroy() {
	out := make([]lindblad.Complex[float64], 1)
	if err := lindblad.Destroy(1, out); err != nil {
		panic(err)
	}
	fmt.Printf("destroy: %.10g %.10g\n", out[0].Re, out[0].Im)
	// Output:
	// destroy: 0 0
}

// Example_errors uses the first lindblad_rhs error row of values.tsv.
// Model construction rejects d before RHS can run, as in the fixture replay.
func Example_errors() {
	// docs:start
	_, err := lindblad.NewModel[float64](0, nil, nil, nil)
	fmt.Printf("invalid input: %t\n", errors.Is(err, lindblad.ErrInvalidInput))
	var detail *lindblad.InvalidInputError
	if errors.As(err, &detail) {
		fmt.Printf("argument: %s; reason: %s\n", detail.Name, detail.Reason)
	}
	fmt.Printf("error: %v\n", err)
	// docs:end

	// Output:
	// invalid input: true
	// argument: d; reason: is outside its range
	// error: invalid input d: is outside its range
}
