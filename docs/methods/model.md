# Methods: src/model.rs

## Model::new

**What it calculates.** Checks and stores the data of a model: dimension d, Hamiltonian H, jump matrices and rates. The model only borrows the slices.

**Equation.** None. The checks are: H is d x d and finite, with a real diagonal and H_ij = conj(H_ji) within 64 eps times the largest part (`check_hermitian`); the jump slice holds n_rates * d * d finite entries; each rate is finite and not negative.

**Steps.**
1. Check d in 1..=MAX_DIM.
2. Check H with `check_hermitian` (length d*d, finite, Hermitian).
3. Check the jump slice has rates.len() * d * d finite entries.
4. Check each rate with `check_nonneg`.
5. Return the model, which holds d and the three slices.

**Range and errors.** `InvalidInput` with the name of the first bad argument ("d", "h", "jumps" or "rates"), in the order above.

**Definition.** The function is a constructor with input checks. The Lindblad form requires Hermitian H and non-negative rates; the checks write down this requirement.

## Model accessors

**What it calculates.** `Model::dim`, `Model::jump_count`, `Model::hamiltonian`, `Model::jump` and `Model::rate` return a stored value: the dimension, the number of jumps, the Hamiltonian slice, the d*d slice of jump k and the rate of jump k.

**Equation.** None. jump_count = rates.len(); jump(k) is entries k d^2 .. (k+1) d^2 of the jump slice; rate(k) is entry k of the rates.

**Steps.**
1. dim, jump_count and hamiltonian return the stored field.
2. jump(k) returns the sub-slice, or an empty slice when k is not below the jump count.
3. rate(k) returns the entry from the helper `get`, which gives zero outside the slice.

**Range and errors.** No error. An index outside the range gives an empty slice or zero, not a failure.

**Definition.** These are plain accessors of the stored fields.
