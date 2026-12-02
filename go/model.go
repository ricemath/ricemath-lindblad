package lindblad

// Model holds H, jump operators L_k and rates gamma_k for
// d(rho)/dt = -i[H,rho] + sum gamma_k (L_k rho L_k† - {L_k†L_k,rho}/2).
// H and rates have inverse time units (hbar=1); jumps are dimensionless.
// Slices are borrowed: callers must keep them unchanged after NewModel validates them.
// Calculations read H's lower triangle and real diagonal. Accessors return no errors.
type Model[T Float] struct {
	d        int
	h, jumps []Complex[T]
	rates    []T
}

// NewModel validates d, h, jumps, then rates and borrows their slices, copying no data.
// H has d*d Hermitian entries; jumps has len(rates)*d*d entries, and rates >= 0.
// H and rates use inverse time units. InvalidInputError names the first invalid
// argument: d outside [1,16], h with wrong length, nonfinite or non-Hermitian
// entries, jumps with wrong length or nonfinite entries, or nonfinite/negative rates.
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
