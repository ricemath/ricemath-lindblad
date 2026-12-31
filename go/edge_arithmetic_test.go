package lindblad

import (
	"errors"
	"math"
	"testing"
)

// TestEdgeArithmeticErrors covers the NaN regressions shared with the Rust core.
func TestEdgeArithmeticErrors(t *testing.T) {
	z := ComplexZero[float64]()
	rho := []Complex[float64]{ComplexReal(0.4), z, z, ComplexReal(0.6)}
	out, work := zeros[float64](16), zeros[float64](80)
	h := []Complex[float64]{ComplexReal(0.137), z, z, ComplexReal(-0.293)}
	huge := NewComplex(math.MaxFloat64, math.MaxFloat64)
	m, err := NewModel(2, h, []Complex[float64]{huge, z, z, z}, []float64{0.7})
	if err != nil {
		t.Fatal(err)
	}
	cases := []struct {
		name string
		call func() error
	}{
		{"RHS", func() error { return RHS(&m, rho, out, work) }},
		{"Liouvillian", func() error { return Liouvillian(&m, out, work) }},
		{"EffectiveHamiltonian", func() error { return EffectiveHamiltonian(&m, out) }},
		{"SteadyState", func() error { return SteadyState(&m, out, work) }},
		{"QubitRelaxation", func() error { return QubitRelaxation(0.7, 0.2, math.MaxFloat64, rho, math.MaxFloat64, out) }},
		{"DrivenQubitSteadyState", func() error { return DrivenQubitSteadyState(0.0, 0.5, math.SmallestNonzeroFloat64, 0.25, out) }},
		{"Expectation", func() error { _, e := Expectation(1, []Complex[float64]{huge}, []Complex[float64]{huge}); return e }},
		{"PurityOf", func() error { _, e := PurityOf(1, []Complex[float64]{huge}); return e }},
		{"ApplyJump", func() error { return ApplyJump(&m, 0, []Complex[float64]{huge, z}, out) }},
	}
	for _, c := range cases {
		t.Run(c.name, func(t *testing.T) {
			if err := c.call(); !errors.Is(err, ErrNoValue) {
				t.Fatalf("want ErrNoValue, got %v", err)
			}
		})
	}
	plain, err := NewModel(2, h, []Complex[float64]{z, ComplexOne[float64](), z, z}, []float64{0.7})
	if err != nil {
		t.Fatal(err)
	}
	if err := EvolveRk4(&plain, rho, math.MaxFloat64, 3, out, work); !errors.Is(err, ErrNoValue) {
		t.Fatalf("RK4: %v", err)
	}
	if _, err := EvolveAdaptive(&plain, rho, math.SmallestNonzeroFloat64, 1e-8, out, work); !errors.Is(err, ErrNoValue) {
		t.Fatalf("adaptive: %v", err)
	}
}
