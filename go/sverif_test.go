package lindblad

import (
	"errors"
	"math"
	"testing"
)

// SVERIF D5.7, D5.8 and D5.12: Go contract checks on fresh inputs in both precisions.
func sverifState[T Float](t *testing.T, tol float64) {
	rho := zeros[T](9)
	if err := ThermalState(3, T(0.7), rho); err != nil {
		t.Fatal(err)
	}
	tr, err := TraceOf(3, rho)
	if err != nil {
		t.Fatal(err)
	}
	if math.Abs(float64(tr.Re)-1) > tol || math.Abs(float64(tr.Im)) > tol {
		t.Fatalf("trace %v", tr)
	}
	p, err := PurityOf(3, rho)
	if err != nil {
		t.Fatal(err)
	}
	if !(float64(p) > 1.0/3 && float64(p) < 1) {
		t.Fatalf("purity %v", p)
	}
	for i := 0; i < 3; i++ {
		if !(float64(rho[i*4].Re) > 0) || rho[i*4].Im != 0 {
			t.Fatalf("diagonal %d: %v", i, rho[i*4])
		}
	}
	// Invalid input: sentinel through errors.Is, concrete type through errors.As.
	err = ThermalState(0, T(0.7), rho)
	var bad *InvalidInputError
	if !errors.Is(err, ErrInvalidInput) || errors.Is(err, ErrNoValue) || !errors.As(err, &bad) {
		t.Fatalf("error %v", err)
	}
	if bad.Name == "" || bad.Reason == "" {
		t.Fatalf("empty detail %+v", bad)
	}
	// A wrong length is invalid input too.
	if _, err = TraceOf(3, rho[:8]); !errors.Is(err, ErrInvalidInput) {
		t.Fatalf("length error %v", err)
	}
}

func TestSverifFreshContract(t *testing.T) {
	t.Run("f64", func(t *testing.T) { sverifState[float64](t, 1e-14) })
	t.Run("f32", func(t *testing.T) { sverifState[float32](t, 1e-6) })
}

func TestSverifErrorTypesKeepKinds(t *testing.T) {
	nv := &NoValueError{Reason: "r"}
	if !errors.Is(nv, ErrNoValue) || errors.Is(nv, ErrInvalidInput) || nv.Error() == "" {
		t.Fatal("NoValueError mapping")
	}
	iv := &InvalidInputError{Name: "d", Reason: "r"}
	if !errors.Is(iv, ErrInvalidInput) || errors.Is(iv, ErrNoValue) || iv.Error() == "" {
		t.Fatal("InvalidInputError mapping")
	}
}
