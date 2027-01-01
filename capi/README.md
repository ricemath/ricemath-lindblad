# C library

See [the C API guide](../docs/c-api.md) for installation and the full API.

## Number types

The `_f32` ending uses `float` inputs and outputs. The `_ratio` ending accepts
`rm_ratio { int64_t num; int64_t den; }` for each scalar real input; `_i64` accepts
`int64_t` there. Both give the plain double precision outputs: the index marks
these formulas as rounded. An exact integer that double cannot hold is an error,
including a ratio that reduces to that integer. A zero denominator is an error.
Errors leave output buffers unchanged and use the usual caller-owned detail.
C changes an `int64_t` to `double` with no message, also above 2^53, so `_i64`
is necessary to check that conversion. An `int32_t` goes into `_i64` with no loss.

For example, with output buffers of four complex entries:

```c
RmLindbladComplex_f32 single[4];
RmLindbladComplex value[4];
rm_lindblad_thermal_state_f32(2, 0.5f, single, 4, NULL);
rm_lindblad_thermal_state_ratio(2, (rm_ratio){1, 2}, value, 4, NULL);
rm_lindblad_thermal_state_i64(2, 1, value, 4, NULL);
```

The first two calls return code 0 and diagonal entries approximately 0.75 and
0.25. The last returns code 0 and diagonal entries approximately 2/3 and 1/3.
All off-diagonal entries are zero. A value above the range of `float` becomes
infinite when converted by C and is rejected by the `_f32` input checks.

Every existing C operation has an `_f32` form. Ratio and integer forms convert
scalar real inputs only; matrices, complex values, model arrays and the trajectory
uniform array keep their double precision layout without library allocation.
The dimension-only operators (`destroy`, `create`, `number_operator`, `spin_z`,
`spin_raise`, `spin_lower`, `spin_x`, `spin_y`) already accept integer dimensions.
`coherent_ket` takes a complex amplitude. `lindblad_rhs`, `liouvillian`,
`effective_hamiltonian`, `normalize_ket`, `jump_probabilities`, `apply_jump`,
`expectation`, `trace_of`, `hermiticity_defect`, `purity_of`,
`hermitian_eigenvalues`, `von_neumann_entropy`, `trace_distance`,
`hermitian_eigensystem`, `state_fidelity`, `bloch_vector` and `steady_state`
have no scalar real input and no ratio or integer twin.
The batch operations (`bloch_state_batch`, `bloch_vector_batch`,
`driven_qubit_steady_state_batch`) have no plain C binding; their array forms
are unavailable here. The complete generated inventory and reasons are in
[the C number-form table](../docs/c-number-forms.tsv).


The `double` form uses `double` and `RmLindbladComplex` (two `double` fields, `re` and `im`). The `float` form uses `float` and `RmLindbladComplex_f32`. These are structs, not C `_Complex` values. Sizes and counts use `size_t`. Matrices are stored row by row. A complex scalar is passed by value. The error detail always uses `double` for real values.
