# C library

`ricemath-lindblad-capi` is a thin C boundary around the Rust library. It has
no formulas of its own: successful numerical results preserve the bits of the
Rust result at the selected precision. The unpublished library exports 85 C
functions: 41 numerical operations with `double` and `float` variants, and three
fixed helpers. It allocates no memory and adds no stored error state.

## Build and link

From the repository root, build the static and shared libraries:

```sh
cargo build --release -p ricemath-lindblad-capi
```

The header is [ricemath_lindblad.h](../capi/include/ricemath_lindblad.h).
The commands below target Linux, as does the C library gate. They place the
executables under `target/capi/`; the shared executable's runtime search path
finds the library in the adjacent `target/release/` directory.

```sh
mkdir -p target/capi
cc -std=c99 -I capi/include capi/examples/example.c \
  target/release/libricemath_lindblad_capi.a -ldl -lpthread -lm \
  -o target/capi/example-static
target/capi/example-static
cc -std=c99 -I capi/include capi/examples/example.c \
  -L target/release -lricemath_lindblad_capi \
  -Wl,-rpath,'$ORIGIN/../release' -o target/capi/example-shared
target/capi/example-shared
```

The static link uses `libricemath_lindblad_capi.a`; the shared link loads
`libricemath_lindblad_capi.so`. Other platforms need their native library names
and system link options. Keep the header and library from the same checkout.

The repository's header generator reads the C boundary declarations:

```sh
python3 -I tools/gen_capi.py
python3 -I tools/gen_capi.py --check
```

Do not edit the generated header. The gate checks generation, C99 and C++11
header compatibility, and equality of declared and exported symbol names.

## Names, buffers and threads

A numerical Rust function `name` becomes `rm_lindblad_name` for `double` and
`rm_lindblad_name_f32` for `float`. The fixed helpers have no precision suffix.
`RmLindbladComplex` has two `double` fields, `re` then `im`;
`RmLindbladComplex_f32` has two `float` fields in the same order. These are
structs, not C `_Complex` values. A complex scalar argument is passed by value.

Dimensions, lengths and result counts use `size_t`. Lengths count entries,
not bytes. Matrices are row-major; kets have `d` entries. A model is passed
as `d, h, h_len, jumps, jumps_len, rates, rates_len`: `h` has `d*d` entries,
and `jumps` holds `rates_len` consecutive `d*d` blocks. The boundary constructs
and checks the Rust `Model` on each call. Dimensions are at most 16; the general
matrix exponential permits order 256. `correlation_series` supports at most
65536 samples. See the [Rust specifications](../spec/) for input domains and
required output and workspace lengths.

The caller owns input, output, workspace and optional detail storage. Every
pointer except `detail` must be non-null, even for a zero-length buffer: pass a
valid dummy object for empty jumps, rates or uniforms. Non-null pointers must
be aligned and valid for the stated entry counts; inputs must be initialized.
Buffers and detail must be disjoint. Output buffers are written only after
success; their unused tails stay untouched. Workspace is scratch storage,
not a numerical result. Large matrices require at least 16 MiB of stack, also
when called from a worker thread.

Calls are independent and can run concurrently with separate caller buffers
and details. There is no stored state, thread-local error or allocation.
Version and kind-name strings are immutable static strings: do not modify or
free them. The default `std` build catches internal Rust panics at the boundary;
this does not validate dangling, overlapping or otherwise invalid pointers.

## Return codes and error details

Numerical functions return `int32_t`: zero means success. For a failed call,
the low byte is the kind, obtained with `rm_lindblad_error_kind(code)`.
`rm_lindblad_error_kind_name(code)` accepts the full code and returns its
null-terminated kind name.

| Kind | Constant | Name | Meaning |
|---:|---|---|---|
| 0 | `RM_LINDBLAD_OK` | `ok` | Success |
| 1 | `RM_LINDBLAD_INVALID_INPUT` | `invalid_input` | Core input validation failed |
| 2 | `RM_LINDBLAD_NO_VALUE` | `no_value` | Core could not produce a value |
| 3 | `RM_LINDBLAD_NULL_POINTER` | `null_pointer` | A required pointer was null |
| 4 | `RM_LINDBLAD_PANIC` | `panic` | An internal panic was caught |
| 5 | `RM_LINDBLAD_UNKNOWN_ERROR` | `unknown_error` | An unrecognized core error |

Unrecognized low-byte kinds have the name `unknown`. When an argument position
is available, `code = 256 * (position + 1) + kind`, where `position` is zero-based
in the C signature, including length arguments. Decode it as `code / 256 - 1`.
When the upper bits are zero, there is no position (the expression gives -1).
For example, a bad first argument with kind 1 has code 257.

The last numerical-function argument is `RmLindbladErrorDetail *detail`;
`NULL` discards details. The three fixed helpers omit it. Supply a separate
writable struct when details are needed; it need not be initialized. Each
completed numerical call writes the whole struct once, clearing it on success
and zeroing absent fields on failure.

| Struct field | C type | Meaning |
|---|---|---|
| `code` | `int32_t` | Full return code |
| `set` | `uint32_t` | Bitmask of present numeric fields |
| `expected`, `found`, `index` | `uint64_t` | Optional integer values |
| `expected_value`, `found_value` | `double` | Optional real values, including for `_f32` |
| `field` | `char[32]` | Core field name, or C argument name for a null pointer |
| `reason` | `char[128]` | Explanation |

`field` and `reason` are null-terminated and may be empty. Presence flags are
`RM_LINDBLAD_DETAIL_EXPECTED` (1), `RM_LINDBLAD_DETAIL_FOUND` (2),
`RM_LINDBLAD_DETAIL_INDEX` (4), `RM_LINDBLAD_DETAIL_EXPECTED_VALUE` (8), and
`RM_LINDBLAD_DETAIL_FOUND_VALUE` (16). Test a flag before reading its value;
numeric details come only from fields present in the core error variant.
The current core `InvalidInput { name, reason }` and `NoValue { reason }`
variants carry no numeric fields, so these calls leave `set` zero.

## Function table

Each numerical row names both precision variants. Arguments are listed in
signature order, including output pointers and lengths; the final `detail`
is common and omitted here. The linked header gives their exact C types.
Unless stated otherwise, `out` is complex storage; the result column identifies
real outputs and additional scalar result pointers. `work` is caller scratch.
Output types shown are for `double`; `_f32` substitutes `float` and
`RmLindbladComplex_f32`. The Rust column names the corresponding function in
`ricemath_lindblad`.

| C functions | Arguments (before `detail`) | Outputs | Rust function |
|---|---|---|---|
| `rm_lindblad_complex_expm`, `rm_lindblad_complex_expm_f32` | `n, a, a_len, t, out, out_len, work, work_len` | Compute exp(t A); t has the inverse unit of A. `RmLindbladComplex * out` | `complex_expm` |
| `rm_lindblad_lindblad_rhs`, `rm_lindblad_lindblad_rhs_f32` | `d, h, h_len, jumps, jumps_len, rates, rates_len, rho, rho_len, out, out_len, work, work_len` | Evaluate the Lindblad right-hand side for the model and state rho. `RmLindbladComplex * out` | `lindblad_rhs` |
| `rm_lindblad_liouvillian`, `rm_lindblad_liouvillian_f32` | `d, h, h_len, jumps, jumps_len, rates, rates_len, out, out_len, work, work_len` | Write the Liouvillian of the model; out has d^4 entries. `RmLindbladComplex * out` | `liouvillian` |
| `rm_lindblad_effective_hamiltonian`, `rm_lindblad_effective_hamiltonian_f32` | `d, h, h_len, jumps, jumps_len, rates, rates_len, out, out_len` | Write the effective non-Hermitian Hamiltonian of the model. `RmLindbladComplex * out` | `effective_hamiltonian` |
| `rm_lindblad_evolve_adaptive`, `rm_lindblad_evolve_adaptive_f32` | `d, h, h_len, jumps, jumps_len, rates, rates_len, rho0, rho0_len, t, tol, out, out_len, work, work_len, steps` | Integrate rho0 to time t with step control; steps gets the accepted step count. `RmLindbladComplex * out`; `size_t * steps` | `evolve_adaptive` |
| `rm_lindblad_normalize_ket`, `rm_lindblad_normalize_ket_f32` | `d, psi, psi_len, out, out_len, norm` | Write psi / abs(psi) and its norm. `RmLindbladComplex * out`; `double * norm` | `normalize_ket` |
| `rm_lindblad_jump_probabilities`, `rm_lindblad_jump_probabilities_f32` | `d, h, h_len, jumps, jumps_len, rates, rates_len, psi, psi_len, out, out_len, total` | Write the jump rates (one per operator) and their sum. `double * out`; `double * total` | `jump_probabilities` |
| `rm_lindblad_apply_jump`, `rm_lindblad_apply_jump_f32` | `d, h, h_len, jumps, jumps_len, rates, rates_len, which, psi, psi_len, out, out_len` | Write the normalized state after jump `which`. `RmLindbladComplex * out` | `apply_jump` |
| `rm_lindblad_expectation`, `rm_lindblad_expectation_f32` | `d, op, op_len, rho, rho_len, out` | Write Tr(op rho). `RmLindbladComplex * out` | `expectation` |
| `rm_lindblad_trace_of`, `rm_lindblad_trace_of_f32` | `d, a, a_len, out` | Write the trace of a. `RmLindbladComplex * out` | `trace_of` |
| `rm_lindblad_hermiticity_defect`, `rm_lindblad_hermiticity_defect_f32` | `d, a, a_len, out` | Write the largest entry of abs(a - a^H). `double * out` | `hermiticity_defect` |
| `rm_lindblad_purity_of`, `rm_lindblad_purity_of_f32` | `d, rho, rho_len, out` | Write the purity Re Tr(rho rho). `double * out` | `purity_of` |
| `rm_lindblad_hermitian_eigenvalues`, `rm_lindblad_hermitian_eigenvalues_f32` | `d, a, a_len, out, out_len, work, work_len` | Write the d ascending eigenvalues of a Hermitian matrix. `double * out` | `hermitian_eigenvalues` |
| `rm_lindblad_von_neumann_entropy`, `rm_lindblad_von_neumann_entropy_f32` | `d, rho, rho_len, work, work_len, out` | Write the von Neumann entropy of rho. `double * out` | `von_neumann_entropy` |
| `rm_lindblad_trace_distance`, `rm_lindblad_trace_distance_f32` | `d, rho, rho_len, sigma, sigma_len, work, work_len, out` | Write the trace distance of two states. `double * out` | `trace_distance` |
| `rm_lindblad_hermitian_eigensystem`, `rm_lindblad_hermitian_eigensystem_f32` | `d, a, a_len, work, work_len, values, values_len, vectors, vectors_len` | Write the eigenvalues and eigenvectors (columns) of a Hermitian matrix. `double * values`; `RmLindbladComplex * vectors` | `hermitian_eigensystem` |
| `rm_lindblad_state_fidelity`, `rm_lindblad_state_fidelity_f32` | `d, rho, rho_len, sigma, sigma_len, work, work_len, out` | Write the fidelity of two states. `double * out` | `state_fidelity` |
| `rm_lindblad_destroy`, `rm_lindblad_destroy_f32` | `d, out, out_len` | Write the oscillator annihilation operator. `RmLindbladComplex * out` | `destroy` |
| `rm_lindblad_create`, `rm_lindblad_create_f32` | `d, out, out_len` | Write the oscillator creation operator. `RmLindbladComplex * out` | `create` |
| `rm_lindblad_number_operator`, `rm_lindblad_number_operator_f32` | `d, out, out_len` | Write the oscillator number operator. `RmLindbladComplex * out` | `number_operator` |
| `rm_lindblad_thermal_state`, `rm_lindblad_thermal_state_f32` | `d, nbar, out, out_len` | Write a normalized truncated thermal state. `RmLindbladComplex * out` | `thermal_state` |
| `rm_lindblad_coherent_ket`, `rm_lindblad_coherent_ket_f32` | `d, alpha, out, out_len` | Write a normalized truncated coherent ket. `RmLindbladComplex * out` | `coherent_ket` |
| `rm_lindblad_spin_z`, `rm_lindblad_spin_z_f32` | `d, out, out_len` | Write J_z in ascending magnetic order. `RmLindbladComplex * out` | `spin_z` |
| `rm_lindblad_spin_raise`, `rm_lindblad_spin_raise_f32` | `d, out, out_len` | Write J_+ in ascending magnetic order. `RmLindbladComplex * out` | `spin_raise` |
| `rm_lindblad_spin_lower`, `rm_lindblad_spin_lower_f32` | `d, out, out_len` | Write J_- in ascending magnetic order. `RmLindbladComplex * out` | `spin_lower` |
| `rm_lindblad_spin_x`, `rm_lindblad_spin_x_f32` | `d, out, out_len` | Write J_x in ascending magnetic order. `RmLindbladComplex * out` | `spin_x` |
| `rm_lindblad_spin_y`, `rm_lindblad_spin_y_f32` | `d, out, out_len` | Write J_y in ascending magnetic order. `RmLindbladComplex * out` | `spin_y` |
| `rm_lindblad_propagator`, `rm_lindblad_propagator_f32` | `d, h, h_len, jumps, jumps_len, rates, rates_len, t, out, out_len, work, work_len` | Call core propagator; scratch is caller-owned and outputs are written on success. `RmLindbladComplex * out` | `propagator` |
| `rm_lindblad_evolve_exact`, `rm_lindblad_evolve_exact_f32` | `d, h, h_len, jumps, jumps_len, rates, rates_len, rho0, rho0_len, t, out, out_len, work, work_len` | Call core evolve_exact; scratch is caller-owned and outputs are written on success. `RmLindbladComplex * out` | `evolve_exact` |
| `rm_lindblad_two_time_correlation`, `rm_lindblad_two_time_correlation_f32` | `d, h, h_len, jumps, jumps_len, rates, rates_len, a, a_len, b, b_len, rho, rho_len, tau, work, work_len, out` | Call core two_time_correlation; scratch is caller-owned and outputs are written on success. `RmLindbladComplex * out` | `two_time_correlation` |
| `rm_lindblad_correlation_series`, `rm_lindblad_correlation_series_f32` | `d, h, h_len, jumps, jumps_len, rates, rates_len, a, a_len, b, b_len, rho, rho_len, dtau, out, out_len, work, work_len` | Call core correlation_series; scratch is caller-owned and outputs are written on success. At most 65536 samples are supported. `RmLindbladComplex * out` | `correlation_series` |
| `rm_lindblad_evolve_rk4`, `rm_lindblad_evolve_rk4_f32` | `d, h, h_len, jumps, jumps_len, rates, rates_len, rho0, rho0_len, t, steps, out, out_len, work, work_len` | Call core evolve_rk4; scratch is caller-owned and outputs are written on success. `RmLindbladComplex * out` | `evolve_rk4` |
| `rm_lindblad_evolve_rk4_driven`, `rm_lindblad_evolve_rk4_driven_f32` | `d, h, h_len, jumps, jumps_len, rates, rates_len, h1, h1_len, omega, rho0, rho0_len, t, steps, out, out_len, work, work_len` | Call core evolve_rk4_driven; scratch is caller-owned and outputs are written on success. `RmLindbladComplex * out` | `evolve_rk4_driven` |
| `rm_lindblad_steady_state`, `rm_lindblad_steady_state_f32` | `d, h, h_len, jumps, jumps_len, rates, rates_len, out, out_len, work, work_len` | Call core steady_state; scratch is caller-owned and outputs are written on success. `RmLindbladComplex * out` | `steady_state` |
| `rm_lindblad_no_jump_evolve`, `rm_lindblad_no_jump_evolve_f32` | `d, h, h_len, jumps, jumps_len, rates, rates_len, psi, psi_len, t, out, out_len, work, work_len, survival` | Call core no_jump_evolve; scratch is caller-owned and outputs are written on success. `RmLindbladComplex * out`; `double * survival` | `no_jump_evolve` |
| `rm_lindblad_jump_trajectory`, `rm_lindblad_jump_trajectory_f32` | `d, h, h_len, jumps, jumps_len, rates, rates_len, psi0, psi0_len, t, uniforms, uniforms_len, out, out_len, work, work_len, count` | Call core jump_trajectory; scratch is caller-owned and outputs are written on success. `RmLindbladComplex * out`; `size_t * count` | `jump_trajectory` |
| `rm_lindblad_qubit_relaxation`, `rm_lindblad_qubit_relaxation_f32` | `gamma1, gamma_phi, omega, rho0, rho0_len, t, out, out_len` | Call core qubit_relaxation; output tails are untouched. `RmLindbladComplex * out` | `qubit_relaxation` |
| `rm_lindblad_driven_qubit_steady_state`, `rm_lindblad_driven_qubit_steady_state_f32` | `omega_rabi, detuning, gamma1, gamma_phi, out, out_len` | Call core driven_qubit_steady_state; output tails are untouched. `RmLindbladComplex * out` | `driven_qubit_steady_state` |
| `rm_lindblad_qubit_thermal_relaxation`, `rm_lindblad_qubit_thermal_relaxation_f32` | `gamma1, nbar, gamma_phi, omega, rho0, rho0_len, t, out, out_len` | Call core qubit_thermal_relaxation; output tails are untouched. `RmLindbladComplex * out` | `qubit_thermal_relaxation` |
| `rm_lindblad_bloch_vector`, `rm_lindblad_bloch_vector_f32` | `rho, rho_len, out, out_len` | Call core bloch_vector; output tails are untouched. `double * out` | `bloch_vector` |
| `rm_lindblad_bloch_state`, `rm_lindblad_bloch_state_f32` | `x, y, z, out, out_len` | Call core bloch_state; output tails are untouched. `RmLindbladComplex * out` | `bloch_state` |

| Fixed C function | Arguments | Result | Rust counterpart |
|---|---|---|---|
| `rm_lindblad_error_kind` | `int32_t code` | `int32_t` low-byte kind | C boundary helper |
| `rm_lindblad_error_kind_name` | `int32_t code` | Static `const char *` kind name | C boundary helper |
| `rm_lindblad_version` | `void` | Static `const char *` version | `VERSION` |

## Prebuilt archives

Prebuilt archives are on the release page: https://github.com/ricemath/ricemath-lindblad/releases

The archive name is `ricemath-lindblad-capi-<version>-<target>.tar.gz`. On Windows the archive is `.zip`.

These targets are supported:

- `x86_64-unknown-linux-gnu`
- `aarch64-unknown-linux-gnu`
- `x86_64-apple-darwin`
- `aarch64-apple-darwin`
- `x86_64-pc-windows-msvc`

Each archive holds `include/ricemath_lindblad.h`, the shared and static libraries in `lib/`, and the license files.

To verify the files, download `SHA256SUMS.txt` and the archive. Then run `sha256sum -c SHA256SUMS.txt`.

## Example

[example.c](../capi/examples/example.c) calls oscillator, observation, jump,
exponential and qubit modules, then reports an invalid dimension. The example
checks success before reading results and explicitly promotes the `float`
result to `double` for `printf`. It uses `%.15g` for `double` and `%.6g` for
`float`. Run it with the build and link commands above.

Given a C compiler, the final example step in `tools/gate.sh` builds both
executables and compares each output with the following block. Given one
changed number in this block, the same step must fail. Without `cc`, it reports
`SKIPPED`. The gate also compiles the example under the C lint rules.

<!-- expected output of capi/examples/example.c -->
```text
destroy_f32: a[1,2] = 1.41421
purity: 0.625
normalize: norm = 5, ket = (0.6, 0.8)
expm: 0.367879441171442
relaxation: excited = 0.0919698602928606
error: code = 257, kind = 1 (invalid_input), position = 0, field = d, reason = is outside its range
```
