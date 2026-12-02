package lindblad

// Model borrows H, L_k and gamma_k for d(rho)/dt=-i[H,rho]+sum gamma_k(L_k rho L_k†-{L_k†L_k,rho}/2).
// H and rates have inverse time units (hbar=1); jumps are dimensionless. Keep slices unchanged.
// Calculations read H's lower triangle and real diagonal; accessors return no errors.
type Model[T Float] struct {
	d        int
	h, jumps []Complex[T]
	rates    []T
}

// NewModel borrows slices after checking d in [1,16], finite Hermitian d*d H,
// finite len(rates)*d*d jumps, then finite nonnegative rates; InvalidInputError names the first failure.
// H and rates use inverse time units; jumps are dimensionless. No input data is copied.
func NewModel[T Float](d int, h, jumps []Complex[T], rates []T) (Model[T], error) {
	var zero Model[T]
	if err := checkRange("d", d, 1, maxDim); err != nil {
		return zero, err
	}
	if err := checkHermitian("h", d, h); err != nil {
		return zero, err
	}
	if err := checkValues("jumps", jumps, len(rates)*d*d); err != nil {
		return zero, err
	}
	for _, g := range rates {
		if err := checkNonneg("rates", g); err != nil {
			return zero, err
		}
	}
	return Model[T]{d, h, jumps, rates}, nil
}

// Dim returns the unitless Hilbert dimension d, without errors.
func (m Model[T]) Dim() int { return m.d }

// JumpCount returns the unitless channel count len(rates), without errors.
func (m Model[T]) JumpCount() int { return len(m.rates) }

// Hamiltonian returns the original row-major H, in inverse time units, without errors.
func (m Model[T]) Hamiltonian() []Complex[T] { return m.h }

// Jump returns the dimensionless d*d operator L_k; an invalid index gives an empty slice, without errors.
func (m Model[T]) Jump(k int) []Complex[T] {
	if k < 0 || k >= len(m.rates) {
		return nil
	}
	dd := m.d * m.d
	return m.jumps[k*dd : (k+1)*dd]
}

// Rate returns gamma_k in inverse time units; an invalid index gives zero, without errors.
func (m Model[T]) Rate(k int) T { return get(m.rates, k) }
