# ricemath-lindblad: C user guide

**Languages:** [Rust](https://github.com/ricemath/ricemath-lindblad/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-lindblad/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-lindblad/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-lindblad/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-lindblad/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-lindblad/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#ada) | [Kotlin](https://github.com/ricemath/ricemath-lindblad/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-lindblad/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-lindblad/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-lindblad/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-lindblad/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-lindblad/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-lindblad/blob/main/cobol/README.md)

This library helps you work out how a small quantum system changes when it is not alone. Such a system leaks energy to its surroundings. For example, an atom in an excited state sends out light and falls to its ground state. The library takes a description of the system and gives you the state at a later time, or the state it settles into at the end. It also gives you a way to follow one random history of the system. Physicists, students and engineers who build quantum devices use it. A concrete example: you give it a two-level atom that decays at the rate 1. It tells you that after one unit of time the chance to find the atom still excited is about 0.37. The library works for `f32` and `f64` numbers. It uses no heap memory, and it has no other dependency.

This page is for people who write C. The library has one C function for each Rust function. Each function comes in a `double` form and a `float` form. The header also compiles as C++11.

## Install

This version works on Linux with a C99 compiler. Prebuilt archives also exist for macOS and Windows. The library has no package manager entry. Build it from the repository, or use a prebuilt archive.

From the repository root, build the static and shared libraries:

```sh
cargo build --release -p ricemath-lindblad-capi
```

Include the header in your code:

```c
#include "ricemath_lindblad.h"
```

Compile and link a program on Linux like this. Replace `quick.c` with your file name:

```sh
cc -std=c99 -I capi/include quick.c target/release/libricemath_lindblad_capi.a -ldl -lpthread -lm -o quick
```

### Prebuilt archives

Prebuilt archives are on the release page: https://github.com/ricemath/ricemath-lindblad/releases

The normal archive is `ricemath-lindblad-capi-<version>-<target>.tar.gz`. On Windows the archive is `.zip`. Use the normal archive unless you need a build for a fixed processor level.

| Archive | Target | Processor level | Use |
| --- | --- | --- | --- |
| `ricemath-lindblad-capi-<version>-x86_64-unknown-linux-gnu` | Linux, x86-64 | baseline | Normal. Recommended. |
| `ricemath-lindblad-capi-<version>-aarch64-unknown-linux-gnu` | Linux, ARM64 | baseline | Normal. Recommended. |
| `ricemath-lindblad-capi-<version>-x86_64-apple-darwin` | macOS, Intel | baseline | Normal. Recommended. |
| `ricemath-lindblad-capi-<version>-aarch64-apple-darwin` | macOS, Apple silicon | baseline | Normal. Recommended. |
| `ricemath-lindblad-capi-<version>-x86_64-pc-windows-msvc` | Windows, x86-64 | baseline | Normal. Recommended. |
| `ricemath-lindblad-capi-<version>-aarch64-pc-windows-msvc` | Windows, ARM64 | baseline | Normal. Recommended. |
| `ricemath-lindblad-capi-<version>-<target>-x86-64-v3` | Linux or Windows, x86-64 | x86-64-v3 | Only for a processor with AVX2. |
| `ricemath-lindblad-capi-<version>-<target>-x86-64-v4` | Linux or Windows, x86-64 | x86-64-v4 | Only for a processor with AVX-512. |

The level archives are built with `-C target-feature=-fma`, so that no fused multiply-add can change a result bit. They give the same bits as the normal archive. A level build that the release runner could not run has the line `<target> <level>: built and not run` in the release text.

To see the level of a processor on Linux, run `/lib64/ld-linux-x86-64.so.2 --help`. The list at the end shows the levels that the processor supports, for example `x86-64-v3 (supported, searched)`.

A program stops on a processor below the level of its archive. Do not use a level archive on a processor that you have not checked.

These targets are supported:

- `x86_64-unknown-linux-gnu`
- `aarch64-unknown-linux-gnu`
- `x86_64-apple-darwin`
- `aarch64-apple-darwin`
- `x86_64-pc-windows-msvc`
- `aarch64-pc-windows-msvc`

Each archive holds `include/ricemath_lindblad.h`, the shared and static libraries in `lib/`, and the license files.

The shared library names itself by its file name, not by the folder it was built in, so a program finds it where it is installed: link it with an rpath (`-Wl,-rpath,<folder>/lib`), or put it in a folder that the loader searches.

To verify the files, download `SHA256SUMS.txt` and the archive. Then run `sha256sum -c SHA256SUMS.txt`.

## Quick start

This program finds the purity of a qubit state. The state has a 75 percent chance in level 0 and a 25 percent chance in level 1.

```c
#include "ricemath_lindblad.h"
#include <stdio.h>

int main(void)
{
    const RmLindbladComplex rho[4] = {{0.75, 0}, {0, 0}, {0, 0}, {0.25, 0}};
    double purity;
    int32_t code = rm_lindblad_purity_of(2, rho, 4, &purity, NULL);

    if (code != RM_LINDBLAD_OK) {
        return 1;
    }
    printf("purity = %.6g\n", purity);
    return 0;
}
```

Output:

```text
purity = 0.625
```

This program shows how to catch an error. It asks for a matrix of size 0. That is not allowed.

```c
#include "ricemath_lindblad.h"
#include <stdio.h>

int main(void)
{
    RmLindbladErrorDetail detail;
    RmLindbladComplex out[4];
    int32_t code = rm_lindblad_destroy(0, out, 4, &detail);

    if (code != RM_LINDBLAD_OK) {
        printf("kind = %d (%s)\n", (int)rm_lindblad_error_kind(code), rm_lindblad_error_kind_name(code));
        printf("argument = %d\n", (int)(code / 256 - 1));
        printf("field = %s, reason = %s\n", detail.field, detail.reason);
        return 1;
    }
    return 0;
}
```

Output:

```text
kind = 1 (invalid_input)
argument = 0
field = d, reason = is outside its range
```

## Functions

Each section below covers one C function. The `float` form has the suffix `_f32`. Arguments that are not `detail` come first. Pass `NULL` as `detail` if you do not need error detail.

| Function | C name | What it does |
|---|---|---|
| [`evolve_adaptive`](#evolve_adaptive) | `rm_lindblad_evolve_adaptive` | Gives the state after a time t, and picks the step size for you to meet an error limit. |
| [`complex_expm`](#complex_expm) | `rm_lindblad_complex_expm` | Computes e to the power of a matrix times a number. |
| [`effective_hamiltonian`](#effective_hamiltonian) | `rm_lindblad_effective_hamiltonian` | Gives the energy matrix with the losses added as a decay. |
| [`lindblad_rhs`](#lindblad_rhs) | `rm_lindblad_lindblad_rhs` | Tells you how fast each entry of a state changes right now. |
| [`liouvillian`](#liouvillian) | `rm_lindblad_liouvillian` | Builds one big matrix that does the same job as the rule above. |
| [`apply_jump`](#apply_jump) | `rm_lindblad_apply_jump` | Gives the state right after one loss channel fired. |
| [`jump_probabilities`](#jump_probabilities) | `rm_lindblad_jump_probabilities` | Tells you how likely each loss channel is to fire now. |
| [`normalize_ket`](#normalize_ket) | `rm_lindblad_normalize_ket` | Scales a state vector so its length is 1. |
| [`expectation`](#expectation) | `rm_lindblad_expectation` | Tells you the average value that a measurement gives on a state. |
| [`hermitian_eigensystem`](#hermitian_eigensystem) | `rm_lindblad_hermitian_eigensystem` | Gives the eigenvalues and the matching eigenvectors of a Hermitian matrix. |
| [`hermitian_eigenvalues`](#hermitian_eigenvalues) | `rm_lindblad_hermitian_eigenvalues` | Gives the basic energy-like numbers of a Hermitian matrix, smallest first. |
| [`hermiticity_defect`](#hermiticity_defect) | `rm_lindblad_hermiticity_defect` | Tells you how far a matrix is from being Hermitian. |
| [`purity_of`](#purity_of) | `rm_lindblad_purity_of` | Tells you if a state is pure or mixed. |
| [`state_fidelity`](#state_fidelity) | `rm_lindblad_state_fidelity` | Tells you how close two states are. |
| [`trace_distance`](#trace_distance) | `rm_lindblad_trace_distance` | Tells you how well you can tell two states apart. |
| [`trace_of`](#trace_of) | `rm_lindblad_trace_of` | Tells you the total of the diagonal. |
| [`von_neumann_entropy`](#von_neumann_entropy) | `rm_lindblad_von_neumann_entropy` | Tells you how mixed a state is, in one number. |
| [`coherent_ket`](#coherent_ket) | `rm_lindblad_coherent_ket` | Builds the state of a mode that acts most like a classical wave. |
| [`create`](#create) | `rm_lindblad_create` | Builds the matrix that adds one quantum to a mode. |
| [`destroy`](#destroy) | `rm_lindblad_destroy` | Builds the matrix that removes one quantum from a mode. |
| [`number_operator`](#number_operator) | `rm_lindblad_number_operator` | Builds the matrix that counts the quanta. |
| [`spin_lower`](#spin_lower) | `rm_lindblad_spin_lower` | Builds the spin matrix that lowers the spin value by one step. |
| [`spin_raise`](#spin_raise) | `rm_lindblad_spin_raise` | Builds the spin matrix that raises the spin value by one step. |
| [`spin_x`](#spin_x) | `rm_lindblad_spin_x` | Builds the spin matrix for the x direction. |
| [`spin_y`](#spin_y) | `rm_lindblad_spin_y` | Builds the spin matrix for the y direction. |
| [`spin_z`](#spin_z) | `rm_lindblad_spin_z` | Builds the spin matrix for the z direction, for spin j = (d-1)/2. |
| [`thermal_state`](#thermal_state) | `rm_lindblad_thermal_state` | Builds the state of a mode in heat balance. |
| [`correlation_series`](#correlation_series) | `rm_lindblad_correlation_series` | Does the same for many equally spaced delays. |
| [`evolve_exact`](#evolve_exact) | `rm_lindblad_evolve_exact` | Gives the state after a time t, with no step error. |
| [`propagator`](#propagator) | `rm_lindblad_propagator` | Builds the matrix that moves any state forward by a time t. |
| [`two_time_correlation`](#two_time_correlation) | `rm_lindblad_two_time_correlation` | Tells you how a measurement now relates to a measurement after a delay. |
| [`bloch_state`](#bloch_state) | `rm_lindblad_bloch_state` | Turns three ball coordinates into a qubit state. |
| [`bloch_vector`](#bloch_vector) | `rm_lindblad_bloch_vector` | Turns a qubit state into three coordinates on a ball. |
| [`driven_qubit_steady_state`](#driven_qubit_steady_state) | `rm_lindblad_driven_qubit_steady_state` | Tells you the state that a qubit reaches under a steady drive with loss. |
| [`qubit_relaxation`](#qubit_relaxation) | `rm_lindblad_qubit_relaxation` | Tells you how a free qubit decays and loses its phase over time. |
| [`qubit_thermal_relaxation`](#qubit_thermal_relaxation) | `rm_lindblad_qubit_thermal_relaxation` | Tells you how a qubit in a warm bath moves to heat balance. |
| [`evolve_rk4`](#evolve_rk4) | `rm_lindblad_evolve_rk4` | Gives the state after a time t, by a fixed number of equal steps. |
| [`evolve_rk4_driven`](#evolve_rk4_driven) | `rm_lindblad_evolve_rk4_driven` | Does the same as `evolve_rk4`, but the energy changes with a cosine drive. |
| [`steady_state`](#steady_state) | `rm_lindblad_steady_state` | Tells you the state that the system reaches after a long time. |
| [`jump_trajectory`](#jump_trajectory) | `rm_lindblad_jump_trajectory` | Follows one random history of the system up to time t. |
| [`no_jump_evolve`](#no_jump_evolve) | `rm_lindblad_no_jump_evolve` | Tells you how a state evolves while no jump happens, and how likely that is. |
| [`rm_lindblad_error_kind`](#rm_lindblad_error_kind) | `rm_lindblad_error_kind` | Tells you the kind of an error code. |
| [`rm_lindblad_error_kind_name`](#rm_lindblad_error_kind_name) | `rm_lindblad_error_kind_name` | Gives the name of an error kind as text. |
| [`rm_lindblad_version`](#rm_lindblad_version) | `rm_lindblad_version` | Gives the version of the library as text. |

### `evolve_adaptive`

**In plain words:** Gives the state after a time t, and picks the step size for you to meet an error limit. Use it when you do not know a good step size.

**Call:** the `double` form is `rm_lindblad_evolve_adaptive`. The `float` form is `rm_lindblad_evolve_adaptive_f32`. It has the same arguments with `float` and `RmLindbladComplex_f32`. The call returns `0` on success. Pass `NULL` as `detail` to drop the error detail.

```c
int32_t rm_lindblad_evolve_adaptive(size_t d, const RmLindbladComplex * h, size_t h_len, const RmLindbladComplex * jumps, size_t jumps_len, const double * rates, size_t rates_len, const RmLindbladComplex * rho0, size_t rho0_len, double t, double tol, RmLindbladComplex * out, size_t out_len, RmLindbladComplex * work, size_t work_len, size_t * steps, RmLindbladErrorDetail * detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `size_t` | count | Matrix size. The state has d rows and d columns. | 1 to 16. |
| `h` | `const RmLindbladComplex *` | energy | Energy matrix (Hamiltonian), d*d entries, row by row. | Not NULL. |
| `h_len` | `size_t` | count | Entry count of `h`. | At least the size that the function needs. |
| `jumps` | `const RmLindbladComplex *` | rate-free | Loss matrices, one d*d block after the other. | Not NULL. |
| `jumps_len` | `size_t` | count | Entry count of `jumps`. | At least the size that the function needs. |
| `rates` | `const double *` | 1/time | Loss rates, one per jump matrix. | Finite, not negative. |
| `rates_len` | `size_t` | count | Entry count of `rates`. | At least the size that the function needs. |
| `rho0` | `const RmLindbladComplex *` | none | Start state, d*d entries, row by row, or the qubit start state. | Not NULL. |
| `rho0_len` | `size_t` | count | Entry count of `rho0`. | At least the size that the function needs. |
| `t` | `double` | time | Time. Same unit as 1/energy. | Finite numbers. |
| `tol` | `double` | none | Error limit for the step control. | Finite numbers. |
| `out` | `RmLindbladComplex *` | as result | Result storage. Written only on success. | Not NULL. |
| `out_len` | `size_t` | count | Entry count of `out`. | At least the size that the function needs. |
| `work` | `RmLindbladComplex *` | scratch | Scratch storage. Its content is not a result. | Not NULL. |
| `work_len` | `size_t` | count | Entry count of `work`. | At least the size that the function needs. |
| `steps` | `size_t *` | count | Number of Runge-Kutta steps, or the accepted step count output. | Not NULL. |
| `detail` | `RmLindbladErrorDetail *` | none | Optional error detail. NULL discards it. | May be NULL. |

**Result:** `out` holds the state at time t. The function returns the number of accepted steps. The return value is an `int32_t` status code. `0` means success. The output buffers change only on success.

**Errors:** The call returns a non-zero code when it fails. Read the kind with `rm_lindblad_error_kind(code)`. It fails when: `t` is negative; `tol` is out of range; `rho0` is not finite; a slice is too short; the method needs more than 100000 attempts. Kind 3 (`RM_LINDBLAD_NULL_POINTER`) means that a required pointer is `NULL`. To fix an error, correct the input that the code position names. See the table in [Errors](#errors).

**Example:** Save this as `evolve_adaptive.c`. Build it as shown in [Install](#install).

```c
#include "ricemath_lindblad.h"
#include <stdio.h>

int main(void)
{
    RmLindbladErrorDetail detail;
    const RmLindbladComplex h[4] = {{0, 0}, {0, 0}, {0, 0}, {1, 0}};
    const RmLindbladComplex jumps[4] = {{0, 0}, {1, 0}, {0, 0}, {0, 0}};
    const double rates[1] = {0.5};
    const RmLindbladComplex rho[4] = {{0.25, 0}, {0, 0}, {0, 0}, {0.75, 0}};
    RmLindbladComplex out[4];
    RmLindbladComplex work[256];
    size_t steps;
    int32_t code = rm_lindblad_evolve_adaptive(2, h, 4, jumps, 4, rates, 1, rho, 4, 1.0, 1e-8, out, 4, work, 256, &steps, &detail);

    if (code != RM_LINDBLAD_OK) {
        printf("error: code = %d, reason = %s\n", (int)code, detail.reason);
        return 1;
    }
    printf("steps = %zu\n", steps);
    for (size_t i = 0; i < 4; i++) printf("out[%zu] = (%.6g, %.6g)\n", i, out[i].re, out[i].im);
    return 0;
}
```

Output:

```text
steps = 7
out[0] = (0.545102, 0)
out[1] = (0, 0)
out[2] = (0, 0)
out[3] = (0.454898, 0)
```

**Method:** It uses the Dormand-Prince 5(4) pair and changes the step size from the error estimate.

### `complex_expm`

**In plain words:** Computes e to the power of a matrix times a number. Use it for exact evolution or for your own linear systems.

**Call:** the `double` form is `rm_lindblad_complex_expm`. The `float` form is `rm_lindblad_complex_expm_f32`. It has the same arguments with `float` and `RmLindbladComplex_f32`. The call returns `0` on success. Pass `NULL` as `detail` to drop the error detail.

```c
int32_t rm_lindblad_complex_expm(size_t n, const RmLindbladComplex * a, size_t a_len, double t, RmLindbladComplex * out, size_t out_len, RmLindbladComplex * work, size_t work_len, RmLindbladErrorDetail * detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `size_t` | count | Matrix size. | 1 to 256. |
| `a` | `const RmLindbladComplex *` | any | Matrix, d*d entries, row by row. | Not NULL. |
| `a_len` | `size_t` | count | Entry count of `a`. | At least the size that the function needs. |
| `t` | `double` | time | Time. Same unit as 1/energy. | Finite numbers. |
| `out` | `RmLindbladComplex *` | as result | Result storage. Written only on success. | Not NULL. |
| `out_len` | `size_t` | count | Entry count of `out`. | At least the size that the function needs. |
| `work` | `RmLindbladComplex *` | scratch | Scratch storage. Its content is not a result. | Not NULL. |
| `work_len` | `size_t` | count | Entry count of `work`. | At least the size that the function needs. |
| `detail` | `RmLindbladErrorDetail *` | none | Optional error detail. NULL discards it. | May be NULL. |

**Result:** `out` holds exp(t a). The return value is an `int32_t` status code. `0` means success. The output buffers change only on success.

**Errors:** The call returns a non-zero code when it fails. Read the kind with `rm_lindblad_error_kind(code)`. It fails when: `n` is 0 or above 256; `a` or `t` is not finite; a slice is too short; the size of t a or of the result overflows. Kind 3 (`RM_LINDBLAD_NULL_POINTER`) means that a required pointer is `NULL`. To fix an error, correct the input that the code position names. See the table in [Errors](#errors).

**Example:** Save this as `complex_expm.c`. Build it as shown in [Install](#install).

```c
#include "ricemath_lindblad.h"
#include <stdio.h>

int main(void)
{
    RmLindbladErrorDetail detail;
    const RmLindbladComplex a[1] = {{-1, 0}};
    RmLindbladComplex out[1];
    RmLindbladComplex work[2];
    int32_t code = rm_lindblad_complex_expm(1, a, 1, 1.0, out, 1, work, 2, &detail);

    if (code != RM_LINDBLAD_OK) {
        printf("error: code = %d, reason = %s\n", (int)code, detail.reason);
        return 1;
    }
    for (size_t i = 0; i < 1; i++) printf("out[%zu] = (%.6g, %.6g)\n", i, out[i].re, out[i].im);
    return 0;
}
```

Output:

```text
out[0] = (0.367879, 0)
```

**Method:** It scales the matrix down, sums a Taylor polynomial and squares the result back.

### `effective_hamiltonian`

**In plain words:** Gives the energy matrix with the losses added as a decay. Use it for quantum jump work.

**Call:** the `double` form is `rm_lindblad_effective_hamiltonian`. The `float` form is `rm_lindblad_effective_hamiltonian_f32`. It has the same arguments with `float` and `RmLindbladComplex_f32`. The call returns `0` on success. Pass `NULL` as `detail` to drop the error detail.

```c
int32_t rm_lindblad_effective_hamiltonian(size_t d, const RmLindbladComplex * h, size_t h_len, const RmLindbladComplex * jumps, size_t jumps_len, const double * rates, size_t rates_len, RmLindbladComplex * out, size_t out_len, RmLindbladErrorDetail * detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `size_t` | count | Matrix size. The state has d rows and d columns. | 1 to 16. |
| `h` | `const RmLindbladComplex *` | energy | Energy matrix (Hamiltonian), d*d entries, row by row. | Not NULL. |
| `h_len` | `size_t` | count | Entry count of `h`. | At least the size that the function needs. |
| `jumps` | `const RmLindbladComplex *` | rate-free | Loss matrices, one d*d block after the other. | Not NULL. |
| `jumps_len` | `size_t` | count | Entry count of `jumps`. | At least the size that the function needs. |
| `rates` | `const double *` | 1/time | Loss rates, one per jump matrix. | Finite, not negative. |
| `rates_len` | `size_t` | count | Entry count of `rates`. | At least the size that the function needs. |
| `out` | `RmLindbladComplex *` | as result | Result storage. Written only on success. | Not NULL. |
| `out_len` | `size_t` | count | Entry count of `out`. | At least the size that the function needs. |
| `detail` | `RmLindbladErrorDetail *` | none | Optional error detail. NULL discards it. | May be NULL. |

**Result:** The effective energy matrix (not Hermitian when a rate is above 0). The return value is an `int32_t` status code. `0` means success. The output buffers change only on success.

**Errors:** The call returns a non-zero code when it fails. Read the kind with `rm_lindblad_error_kind(code)`. It fails when: `out` is too short. Kind 3 (`RM_LINDBLAD_NULL_POINTER`) means that a required pointer is `NULL`. To fix an error, correct the input that the code position names. See the table in [Errors](#errors).

**Example:** Save this as `effective_hamiltonian.c`. Build it as shown in [Install](#install).

```c
#include "ricemath_lindblad.h"
#include <stdio.h>

int main(void)
{
    RmLindbladErrorDetail detail;
    const RmLindbladComplex h[4] = {{0, 0}, {0, 0}, {0, 0}, {1, 0}};
    const RmLindbladComplex jumps[4] = {{0, 0}, {1, 0}, {0, 0}, {0, 0}};
    const double rates[1] = {0.5};
    RmLindbladComplex out[4];
    int32_t code = rm_lindblad_effective_hamiltonian(2, h, 4, jumps, 4, rates, 1, out, 4, &detail);

    if (code != RM_LINDBLAD_OK) {
        printf("error: code = %d, reason = %s\n", (int)code, detail.reason);
        return 1;
    }
    for (size_t i = 0; i < 4; i++) printf("out[%zu] = (%.6g, %.6g)\n", i, out[i].re, out[i].im);
    return 0;
}
```

Output:

```text
out[0] = (0, 0)
out[1] = (0, -0)
out[2] = (0, 0)
out[3] = (1, -0.25)
```

**Method:** It subtracts half of i times each rate times jump-dagger-jump from the energy matrix.

### `lindblad_rhs`

**In plain words:** Tells you how fast each entry of a state changes right now. Use it when you write your own time-step loop.

**Call:** the `double` form is `rm_lindblad_lindblad_rhs`. The `float` form is `rm_lindblad_lindblad_rhs_f32`. It has the same arguments with `float` and `RmLindbladComplex_f32`. The call returns `0` on success. Pass `NULL` as `detail` to drop the error detail.

```c
int32_t rm_lindblad_lindblad_rhs(size_t d, const RmLindbladComplex * h, size_t h_len, const RmLindbladComplex * jumps, size_t jumps_len, const double * rates, size_t rates_len, const RmLindbladComplex * rho, size_t rho_len, RmLindbladComplex * out, size_t out_len, RmLindbladComplex * work, size_t work_len, RmLindbladErrorDetail * detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `size_t` | count | Matrix size. The state has d rows and d columns. | 1 to 16. |
| `h` | `const RmLindbladComplex *` | energy | Energy matrix (Hamiltonian), d*d entries, row by row. | Not NULL. |
| `h_len` | `size_t` | count | Entry count of `h`. | At least the size that the function needs. |
| `jumps` | `const RmLindbladComplex *` | rate-free | Loss matrices, one d*d block after the other. | Not NULL. |
| `jumps_len` | `size_t` | count | Entry count of `jumps`. | At least the size that the function needs. |
| `rates` | `const double *` | 1/time | Loss rates, one per jump matrix. | Finite, not negative. |
| `rates_len` | `size_t` | count | Entry count of `rates`. | At least the size that the function needs. |
| `rho` | `const RmLindbladComplex *` | none | State (density matrix), d*d entries, row by row. | Not NULL. |
| `rho_len` | `size_t` | count | Entry count of `rho`. | At least the size that the function needs. |
| `out` | `RmLindbladComplex *` | as result | Result storage. Written only on success. | Not NULL. |
| `out_len` | `size_t` | count | Entry count of `out`. | At least the size that the function needs. |
| `work` | `RmLindbladComplex *` | scratch | Scratch storage. Its content is not a result. | Not NULL. |
| `work_len` | `size_t` | count | Entry count of `work`. | At least the size that the function needs. |
| `detail` | `RmLindbladErrorDetail *` | none | Optional error detail. NULL discards it. | May be NULL. |

**Result:** `out` holds the rate of change of `rho`, per unit time. The return value is an `int32_t` status code. `0` means success. The output buffers change only on success.

**Errors:** The call returns a non-zero code when it fails. Read the kind with `rm_lindblad_error_kind(code)`. It fails when: an input has a NaN or infinite entry, or `out` or `work` is too short. Kind 3 (`RM_LINDBLAD_NULL_POINTER`) means that a required pointer is `NULL`. To fix an error, correct the input that the code position names. See the table in [Errors](#errors).

**Example:** Save this as `lindblad_rhs.c`. Build it as shown in [Install](#install).

```c
#include "ricemath_lindblad.h"
#include <stdio.h>

int main(void)
{
    RmLindbladErrorDetail detail;
    const RmLindbladComplex h[4] = {{0, 0}, {0, 0}, {0, 0}, {1, 0}};
    const RmLindbladComplex jumps[4] = {{0, 0}, {1, 0}, {0, 0}, {0, 0}};
    const double rates[1] = {0.5};
    const RmLindbladComplex rho[4] = {{0.25, 0}, {0, 0}, {0, 0}, {0.75, 0}};
    RmLindbladComplex out[4];
    RmLindbladComplex work[64];
    int32_t code = rm_lindblad_lindblad_rhs(2, h, 4, jumps, 4, rates, 1, rho, 4, out, 4, work, 64, &detail);

    if (code != RM_LINDBLAD_OK) {
        printf("error: code = %d, reason = %s\n", (int)code, detail.reason);
        return 1;
    }
    for (size_t i = 0; i < 4; i++) printf("out[%zu] = (%.6g, %.6g)\n", i, out[i].re, out[i].im);
    return 0;
}
```

Output:

```text
out[0] = (0.375, 0)
out[1] = (0, 0)
out[2] = (0, 0)
out[3] = (-0.375, 0)
```

**Method:** It adds the energy term and one loss term for each jump matrix.

### `liouvillian`

**In plain words:** Builds one big matrix that does the same job as the rule above. Use it when you want to study the rule with linear algebra.

**Call:** the `double` form is `rm_lindblad_liouvillian`. The `float` form is `rm_lindblad_liouvillian_f32`. It has the same arguments with `float` and `RmLindbladComplex_f32`. The call returns `0` on success. Pass `NULL` as `detail` to drop the error detail.

```c
int32_t rm_lindblad_liouvillian(size_t d, const RmLindbladComplex * h, size_t h_len, const RmLindbladComplex * jumps, size_t jumps_len, const double * rates, size_t rates_len, RmLindbladComplex * out, size_t out_len, RmLindbladComplex * work, size_t work_len, RmLindbladErrorDetail * detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `size_t` | count | Matrix size. The state has d rows and d columns. | 1 to 16. |
| `h` | `const RmLindbladComplex *` | energy | Energy matrix (Hamiltonian), d*d entries, row by row. | Not NULL. |
| `h_len` | `size_t` | count | Entry count of `h`. | At least the size that the function needs. |
| `jumps` | `const RmLindbladComplex *` | rate-free | Loss matrices, one d*d block after the other. | Not NULL. |
| `jumps_len` | `size_t` | count | Entry count of `jumps`. | At least the size that the function needs. |
| `rates` | `const double *` | 1/time | Loss rates, one per jump matrix. | Finite, not negative. |
| `rates_len` | `size_t` | count | Entry count of `rates`. | At least the size that the function needs. |
| `out` | `RmLindbladComplex *` | as result | Result storage. Written only on success. | Not NULL. |
| `out_len` | `size_t` | count | Entry count of `out`. | At least the size that the function needs. |
| `work` | `RmLindbladComplex *` | scratch | Scratch storage. Its content is not a result. | Not NULL. |
| `work_len` | `size_t` | count | Entry count of `work`. | At least the size that the function needs. |
| `detail` | `RmLindbladErrorDetail *` | none | Optional error detail. NULL discards it. | May be NULL. |

**Result:** The Liouvillian matrix, row by row, for the row-by-row layout of the state. The return value is an `int32_t` status code. `0` means success. The output buffers change only on success.

**Errors:** The call returns a non-zero code when it fails. Read the kind with `rm_lindblad_error_kind(code)`. It fails when: `out` or `work` is too short. Kind 3 (`RM_LINDBLAD_NULL_POINTER`) means that a required pointer is `NULL`. To fix an error, correct the input that the code position names. See the table in [Errors](#errors).

**Example:** Save this as `liouvillian.c`. Build it as shown in [Install](#install).

```c
#include "ricemath_lindblad.h"
#include <stdio.h>

int main(void)
{
    RmLindbladErrorDetail detail;
    const RmLindbladComplex h[4] = {{0, 0}, {0, 0}, {0, 0}, {1, 0}};
    const RmLindbladComplex jumps[4] = {{0, 0}, {1, 0}, {0, 0}, {0, 0}};
    const double rates[1] = {0.5};
    RmLindbladComplex out[16];
    RmLindbladComplex work[64];
    int32_t code = rm_lindblad_liouvillian(2, h, 4, jumps, 4, rates, 1, out, 16, work, 64, &detail);

    if (code != RM_LINDBLAD_OK) {
        printf("error: code = %d, reason = %s\n", (int)code, detail.reason);
        return 1;
    }
    for (size_t i = 0; i < 16; i++) printf("out[%zu] = (%.6g, %.6g)\n", i, out[i].re, out[i].im);
    return 0;
}
```

Output:

```text
out[0] = (0, 0)
out[1] = (0, 0)
out[2] = (0, 0)
out[3] = (0.5, 0)
out[4] = (0, 0)
out[5] = (-0.25, 1)
out[6] = (0, 0)
out[7] = (0, 0)
out[8] = (0, 0)
out[9] = (0, 0)
out[10] = (-0.25, -1)
out[11] = (0, 0)
out[12] = (0, 0)
out[13] = (0, 0)
out[14] = (0, 0)
out[15] = (-0.5, 0)
```

**Method:** It sums the Kronecker products (see Words to know) of the energy and jump matrices.

### `apply_jump`

**In plain words:** Gives the state right after one loss channel fired.

**Call:** the `double` form is `rm_lindblad_apply_jump`. The `float` form is `rm_lindblad_apply_jump_f32`. It has the same arguments with `float` and `RmLindbladComplex_f32`. The call returns `0` on success. Pass `NULL` as `detail` to drop the error detail.

```c
int32_t rm_lindblad_apply_jump(size_t d, const RmLindbladComplex * h, size_t h_len, const RmLindbladComplex * jumps, size_t jumps_len, const double * rates, size_t rates_len, size_t which, const RmLindbladComplex * psi, size_t psi_len, RmLindbladComplex * out, size_t out_len, RmLindbladErrorDetail * detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `size_t` | count | Matrix size. The state has d rows and d columns. | 1 to 16. |
| `h` | `const RmLindbladComplex *` | energy | Energy matrix (Hamiltonian), d*d entries, row by row. | Not NULL. |
| `h_len` | `size_t` | count | Entry count of `h`. | At least the size that the function needs. |
| `jumps` | `const RmLindbladComplex *` | rate-free | Loss matrices, one d*d block after the other. | Not NULL. |
| `jumps_len` | `size_t` | count | Entry count of `jumps`. | At least the size that the function needs. |
| `rates` | `const double *` | 1/time | Loss rates, one per jump matrix. | Finite, not negative. |
| `rates_len` | `size_t` | count | Entry count of `rates`. | At least the size that the function needs. |
| `which` | `size_t` | count | Index of the jump matrix, from 0. | Finite numbers. |
| `psi` | `const RmLindbladComplex *` | none | Ket, d entries. | Not NULL. |
| `psi_len` | `size_t` | count | Entry count of `psi`. | At least the size that the function needs. |
| `out` | `RmLindbladComplex *` | as result | Result storage. Written only on success. | Not NULL. |
| `out_len` | `size_t` | count | Entry count of `out`. | At least the size that the function needs. |
| `detail` | `RmLindbladErrorDetail *` | none | Optional error detail. NULL discards it. | May be NULL. |

**Result:** `out` holds the new vector with length 1. The return value is an `int32_t` status code. `0` means success. The output buffers change only on success.

**Errors:** The call returns a non-zero code when it fails. Read the kind with `rm_lindblad_error_kind(code)`. It fails when: `which` is too large; `psi` is not finite; `out` is too short; the channel gives the zero vector. Kind 3 (`RM_LINDBLAD_NULL_POINTER`) means that a required pointer is `NULL`. To fix an error, correct the input that the code position names. See the table in [Errors](#errors).

**Example:** Save this as `apply_jump.c`. Build it as shown in [Install](#install).

```c
#include "ricemath_lindblad.h"
#include <stdio.h>

int main(void)
{
    RmLindbladErrorDetail detail;
    const RmLindbladComplex h[4] = {{0, 0}, {0, 0}, {0, 0}, {1, 0}};
    const RmLindbladComplex jumps[4] = {{0, 0}, {1, 0}, {0, 0}, {0, 0}};
    const double rates[1] = {0.5};
    const RmLindbladComplex psi[2] = {{0, 0}, {1, 0}};
    RmLindbladComplex out[2];
    int32_t code = rm_lindblad_apply_jump(2, h, 4, jumps, 4, rates, 1, 0, psi, 2, out, 2, &detail);

    if (code != RM_LINDBLAD_OK) {
        printf("error: code = %d, reason = %s\n", (int)code, detail.reason);
        return 1;
    }
    for (size_t i = 0; i < 2; i++) printf("out[%zu] = (%.6g, %.6g)\n", i, out[i].re, out[i].im);
    return 0;
}
```

Output:

```text
out[0] = (1, 0)
out[1] = (0, 0)
```

**Method:** It applies the jump matrix and scales the result to length 1.

### `jump_probabilities`

**In plain words:** Tells you how likely each loss channel is to fire now.

**Call:** the `double` form is `rm_lindblad_jump_probabilities`. The `float` form is `rm_lindblad_jump_probabilities_f32`. It has the same arguments with `float` and `RmLindbladComplex_f32`. The call returns `0` on success. Pass `NULL` as `detail` to drop the error detail.

```c
int32_t rm_lindblad_jump_probabilities(size_t d, const RmLindbladComplex * h, size_t h_len, const RmLindbladComplex * jumps, size_t jumps_len, const double * rates, size_t rates_len, const RmLindbladComplex * psi, size_t psi_len, double * out, size_t out_len, double * total, RmLindbladErrorDetail * detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `size_t` | count | Matrix size. The state has d rows and d columns. | 1 to 16. |
| `h` | `const RmLindbladComplex *` | energy | Energy matrix (Hamiltonian), d*d entries, row by row. | Not NULL. |
| `h_len` | `size_t` | count | Entry count of `h`. | At least the size that the function needs. |
| `jumps` | `const RmLindbladComplex *` | rate-free | Loss matrices, one d*d block after the other. | Not NULL. |
| `jumps_len` | `size_t` | count | Entry count of `jumps`. | At least the size that the function needs. |
| `rates` | `const double *` | 1/time | Loss rates, one per jump matrix. | Finite, not negative. |
| `rates_len` | `size_t` | count | Entry count of `rates`. | At least the size that the function needs. |
| `psi` | `const RmLindbladComplex *` | none | Ket, d entries. | Not NULL. |
| `psi_len` | `size_t` | count | Entry count of `psi`. | At least the size that the function needs. |
| `out` | `double *` | as result | Result storage. Written only on success. | Not NULL. |
| `out_len` | `size_t` | count | Entry count of `out`. | At least the size that the function needs. |
| `total` | `double *` | 1/time | Output: sum of the jump rates. | Not NULL. |
| `detail` | `RmLindbladErrorDetail *` | none | Optional error detail. NULL discards it. | May be NULL. |

**Result:** `out[k]` is the rate of channel k, in 1 per unit time. The function returns the total. The return value is an `int32_t` status code. `0` means success. The output buffers change only on success.

**Errors:** The call returns a non-zero code when it fails. Read the kind with `rm_lindblad_error_kind(code)`. It fails when: `psi` is not finite, or `out` is too short. Kind 3 (`RM_LINDBLAD_NULL_POINTER`) means that a required pointer is `NULL`. To fix an error, correct the input that the code position names. See the table in [Errors](#errors).

**Example:** Save this as `jump_probabilities.c`. Build it as shown in [Install](#install).

```c
#include "ricemath_lindblad.h"
#include <stdio.h>

int main(void)
{
    RmLindbladErrorDetail detail;
    const RmLindbladComplex h[4] = {{0, 0}, {0, 0}, {0, 0}, {1, 0}};
    const RmLindbladComplex jumps[4] = {{0, 0}, {1, 0}, {0, 0}, {0, 0}};
    const double rates[1] = {0.5};
    const RmLindbladComplex psi[2] = {{0, 0}, {1, 0}};
    double out[1];
    double total;
    int32_t code = rm_lindblad_jump_probabilities(2, h, 4, jumps, 4, rates, 1, psi, 2, out, 1, &total, &detail);

    if (code != RM_LINDBLAD_OK) {
        printf("error: code = %d, reason = %s\n", (int)code, detail.reason);
        return 1;
    }
    for (size_t i = 0; i < 1; i++) printf("out[%zu] = %.6g\n", i, out[i]);
    printf("total = %.6g\n", total);
    return 0;
}
```

Output:

```text
out[0] = 0.5
total = 0.5
```

**Method:** It takes rate k times the squared length of jump matrix k applied to `psi`.

### `normalize_ket`

**In plain words:** Scales a state vector so its length is 1.

**Call:** the `double` form is `rm_lindblad_normalize_ket`. The `float` form is `rm_lindblad_normalize_ket_f32`. It has the same arguments with `float` and `RmLindbladComplex_f32`. The call returns `0` on success. Pass `NULL` as `detail` to drop the error detail.

```c
int32_t rm_lindblad_normalize_ket(size_t d, const RmLindbladComplex * psi, size_t psi_len, RmLindbladComplex * out, size_t out_len, double * norm, RmLindbladErrorDetail * detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `size_t` | count | Matrix size. The state has d rows and d columns. | 1 to 16. |
| `psi` | `const RmLindbladComplex *` | none | Ket, d entries. | Not NULL. |
| `psi_len` | `size_t` | count | Entry count of `psi`. | At least the size that the function needs. |
| `out` | `RmLindbladComplex *` | as result | Result storage. Written only on success. | Not NULL. |
| `out_len` | `size_t` | count | Entry count of `out`. | At least the size that the function needs. |
| `norm` | `double *` | none | Output: length of the ket. | Not NULL. |
| `detail` | `RmLindbladErrorDetail *` | none | Optional error detail. NULL discards it. | May be NULL. |

**Result:** `out` holds the scaled vector. The function returns the old length. The return value is an `int32_t` status code. `0` means success. The output buffers change only on success.

**Errors:** The call returns a non-zero code when it fails. Read the kind with `rm_lindblad_error_kind(code)`. It fails when: `d` is out of range; `psi` is not finite; `out` is too short; `psi` is the zero vector. Kind 3 (`RM_LINDBLAD_NULL_POINTER`) means that a required pointer is `NULL`. To fix an error, correct the input that the code position names. See the table in [Errors](#errors).

**Example:** Save this as `normalize_ket.c`. Build it as shown in [Install](#install).

```c
#include "ricemath_lindblad.h"
#include <stdio.h>

int main(void)
{
    RmLindbladErrorDetail detail;
    const RmLindbladComplex psi[2] = {{3, 0}, {4, 0}};
    RmLindbladComplex out[2];
    double norm;
    int32_t code = rm_lindblad_normalize_ket(2, psi, 2, out, 2, &norm, &detail);

    if (code != RM_LINDBLAD_OK) {
        printf("error: code = %d, reason = %s\n", (int)code, detail.reason);
        return 1;
    }
    printf("norm = %.6g\n", norm);
    for (size_t i = 0; i < 2; i++) printf("out[%zu] = (%.6g, %.6g)\n", i, out[i].re, out[i].im);
    return 0;
}
```

Output:

```text
norm = 5
out[0] = (0.6, 0)
out[1] = (0.8, 0)
```

**Method:** It divides the vector by its length.

### `expectation`

**In plain words:** Tells you the average value that a measurement gives on a state. Use it to read out a number such as the mean energy.

**Call:** the `double` form is `rm_lindblad_expectation`. The `float` form is `rm_lindblad_expectation_f32`. It has the same arguments with `float` and `RmLindbladComplex_f32`. The call returns `0` on success. Pass `NULL` as `detail` to drop the error detail.

```c
int32_t rm_lindblad_expectation(size_t d, const RmLindbladComplex * op, size_t op_len, const RmLindbladComplex * rho, size_t rho_len, RmLindbladComplex * out, RmLindbladErrorDetail * detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `size_t` | count | Matrix size. The state has d rows and d columns. | 1 to 16. |
| `op` | `const RmLindbladComplex *` | any | Operator matrix, d*d entries. | Not NULL. |
| `op_len` | `size_t` | count | Entry count of `op`. | At least the size that the function needs. |
| `rho` | `const RmLindbladComplex *` | none | State (density matrix), d*d entries, row by row. | Not NULL. |
| `rho_len` | `size_t` | count | Entry count of `rho`. | At least the size that the function needs. |
| `out` | `RmLindbladComplex *` | as result | Result storage. Written only on success. | Not NULL. |
| `detail` | `RmLindbladErrorDetail *` | none | Optional error detail. NULL discards it. | May be NULL. |

**Result:** One complex number, Tr(op rho). For a Hermitian `op` the imaginary part is near 0. The return value is an `int32_t` status code. `0` means success. The output buffers change only on success.

**Errors:** The call returns a non-zero code when it fails. Read the kind with `rm_lindblad_error_kind(code)`. It fails when: `d` is 0 or above 16, or an entry is NaN or infinite. Kind 3 (`RM_LINDBLAD_NULL_POINTER`) means that a required pointer is `NULL`. To fix an error, correct the input that the code position names. See the table in [Errors](#errors).

**Example:** Save this as `expectation.c`. Build it as shown in [Install](#install).

```c
#include "ricemath_lindblad.h"
#include <stdio.h>

int main(void)
{
    RmLindbladErrorDetail detail;
    const RmLindbladComplex op[4] = {{1, 0}, {0, 0}, {0, 0}, {-1, 0}};
    const RmLindbladComplex rho[4] = {{0.25, 0}, {0, 0}, {0, 0}, {0.75, 0}};
    RmLindbladComplex out[1];
    int32_t code = rm_lindblad_expectation(2, op, 4, rho, 4, out, &detail);

    if (code != RM_LINDBLAD_OK) {
        printf("error: code = %d, reason = %s\n", (int)code, detail.reason);
        return 1;
    }
    for (size_t i = 0; i < 1; i++) printf("out[%zu] = (%.6g, %.6g)\n", i, out[i].re, out[i].im);
    return 0;
}
```

Output:

```text
out[0] = (-0.5, 0)
```

**Method:** It sums op[i][j] times rho[j][i].

### `hermitian_eigensystem`

**In plain words:** Gives the eigenvalues and the matching eigenvectors of a Hermitian matrix. Use it when you need the directions too.

**Call:** the `double` form is `rm_lindblad_hermitian_eigensystem`. The `float` form is `rm_lindblad_hermitian_eigensystem_f32`. It has the same arguments with `float` and `RmLindbladComplex_f32`. The call returns `0` on success. Pass `NULL` as `detail` to drop the error detail.

```c
int32_t rm_lindblad_hermitian_eigensystem(size_t d, const RmLindbladComplex * a, size_t a_len, RmLindbladComplex * work, size_t work_len, double * values, size_t values_len, RmLindbladComplex * vectors, size_t vectors_len, RmLindbladErrorDetail * detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `size_t` | count | Matrix size. The state has d rows and d columns. | 1 to 16. |
| `a` | `const RmLindbladComplex *` | any | Matrix, d*d entries, row by row. | Not NULL. |
| `a_len` | `size_t` | count | Entry count of `a`. | At least the size that the function needs. |
| `work` | `RmLindbladComplex *` | scratch | Scratch storage. Its content is not a result. | Not NULL. |
| `work_len` | `size_t` | count | Entry count of `work`. | At least the size that the function needs. |
| `values` | `double *` | energy | Output: eigenvalues, ascending. | Not NULL. |
| `values_len` | `size_t` | count | Entry count of `values`. | At least the size that the function needs. |
| `vectors` | `RmLindbladComplex *` | none | Output: eigenvectors as columns. | Not NULL. |
| `vectors_len` | `size_t` | count | Entry count of `vectors`. | At least the size that the function needs. |
| `detail` | `RmLindbladErrorDetail *` | none | Optional error detail. NULL discards it. | May be NULL. |

**Result:** `values` in rising order; column k of `vectors` belongs to value k. The return value is an `int32_t` status code. `0` means success. The output buffers change only on success.

**Errors:** The call returns a non-zero code when it fails. Read the kind with `rm_lindblad_error_kind(code)`. It fails when: the same causes as `hermitian_eigenvalues`, or `vectors` is too short. Kind 3 (`RM_LINDBLAD_NULL_POINTER`) means that a required pointer is `NULL`. To fix an error, correct the input that the code position names. See the table in [Errors](#errors).

**Example:** Save this as `hermitian_eigensystem.c`. Build it as shown in [Install](#install).

```c
#include "ricemath_lindblad.h"
#include <stdio.h>

int main(void)
{
    RmLindbladErrorDetail detail;
    const RmLindbladComplex a[4] = {{2, 0}, {0, 1}, {0, -1}, {2, 0}};
    RmLindbladComplex work[64];
    double values[2];
    RmLindbladComplex vectors[4];
    int32_t code = rm_lindblad_hermitian_eigensystem(2, a, 4, work, 64, values, 2, vectors, 4, &detail);

    if (code != RM_LINDBLAD_OK) {
        printf("error: code = %d, reason = %s\n", (int)code, detail.reason);
        return 1;
    }
    for (size_t i = 0; i < 2; i++) printf("values[%zu] = %.6g\n", i, values[i]);
    for (size_t i = 0; i < 4; i++) printf("vectors[%zu] = (%.6g, %.6g)\n", i, vectors[i].re, vectors[i].im);
    return 0;
}
```

Output:

```text
values[0] = 1
values[1] = 3
vectors[0] = (0.707107, 0)
vectors[1] = (0, 0.707107)
vectors[2] = (0, 0.707107)
vectors[3] = (0.707107, 0)
```

**Method:** It uses the cyclic Jacobi method and keeps the rotations.

### `hermitian_eigenvalues`

**In plain words:** Gives the basic energy-like numbers of a Hermitian matrix, smallest first. Use it to see the spectrum.

**Call:** the `double` form is `rm_lindblad_hermitian_eigenvalues`. The `float` form is `rm_lindblad_hermitian_eigenvalues_f32`. It has the same arguments with `float` and `RmLindbladComplex_f32`. The call returns `0` on success. Pass `NULL` as `detail` to drop the error detail.

```c
int32_t rm_lindblad_hermitian_eigenvalues(size_t d, const RmLindbladComplex * a, size_t a_len, double * out, size_t out_len, RmLindbladComplex * work, size_t work_len, RmLindbladErrorDetail * detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `size_t` | count | Matrix size. The state has d rows and d columns. | 1 to 16. |
| `a` | `const RmLindbladComplex *` | any | Matrix, d*d entries, row by row. | Not NULL. |
| `a_len` | `size_t` | count | Entry count of `a`. | At least the size that the function needs. |
| `out` | `double *` | as result | Result storage. Written only on success. | Not NULL. |
| `out_len` | `size_t` | count | Entry count of `out`. | At least the size that the function needs. |
| `work` | `RmLindbladComplex *` | scratch | Scratch storage. Its content is not a result. | Not NULL. |
| `work_len` | `size_t` | count | Entry count of `work`. | At least the size that the function needs. |
| `detail` | `RmLindbladErrorDetail *` | none | Optional error detail. NULL discards it. | May be NULL. |

**Result:** `out` holds the eigenvalues in rising order. The return value is an `int32_t` status code. `0` means success. The output buffers change only on success.

**Errors:** The call returns a non-zero code when it fails. Read the kind with `rm_lindblad_error_kind(code)`. It fails when: `d` is 0 or above 16; `a` is not Hermitian or has a NaN or infinite entry; a slice is too short; the method does not converge. Kind 3 (`RM_LINDBLAD_NULL_POINTER`) means that a required pointer is `NULL`. To fix an error, correct the input that the code position names. See the table in [Errors](#errors).

**Example:** Save this as `hermitian_eigenvalues.c`. Build it as shown in [Install](#install).

```c
#include "ricemath_lindblad.h"
#include <stdio.h>

int main(void)
{
    RmLindbladErrorDetail detail;
    const RmLindbladComplex a[4] = {{2, 0}, {0, 1}, {0, -1}, {2, 0}};
    double out[2];
    RmLindbladComplex work[64];
    int32_t code = rm_lindblad_hermitian_eigenvalues(2, a, 4, out, 2, work, 64, &detail);

    if (code != RM_LINDBLAD_OK) {
        printf("error: code = %d, reason = %s\n", (int)code, detail.reason);
        return 1;
    }
    for (size_t i = 0; i < 2; i++) printf("out[%zu] = %.6g\n", i, out[i]);
    return 0;
}
```

Output:

```text
out[0] = 1
out[1] = 3
```

**Method:** It uses the cyclic Jacobi method with at most 64 sweeps.

### `hermiticity_defect`

**In plain words:** Tells you how far a matrix is from being Hermitian. Use it to find rounding damage in a state.

**Call:** the `double` form is `rm_lindblad_hermiticity_defect`. The `float` form is `rm_lindblad_hermiticity_defect_f32`. It has the same arguments with `float` and `RmLindbladComplex_f32`. The call returns `0` on success. Pass `NULL` as `detail` to drop the error detail.

```c
int32_t rm_lindblad_hermiticity_defect(size_t d, const RmLindbladComplex * a, size_t a_len, double * out, RmLindbladErrorDetail * detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `size_t` | count | Matrix size. The state has d rows and d columns. | 1 to 16. |
| `a` | `const RmLindbladComplex *` | any | Matrix, d*d entries, row by row. | Not NULL. |
| `a_len` | `size_t` | count | Entry count of `a`. | At least the size that the function needs. |
| `out` | `double *` | as result | Result storage. Written only on success. | Not NULL. |
| `detail` | `RmLindbladErrorDetail *` | none | Optional error detail. NULL discards it. | May be NULL. |

**Result:** A real number at least 0; 0 means Hermitian. The return value is an `int32_t` status code. `0` means success. The output buffers change only on success.

**Errors:** The call returns a non-zero code when it fails. Read the kind with `rm_lindblad_error_kind(code)`. It fails when: `d` is 0 or above 16, or an entry is NaN or infinite. Kind 3 (`RM_LINDBLAD_NULL_POINTER`) means that a required pointer is `NULL`. To fix an error, correct the input that the code position names. See the table in [Errors](#errors).

**Example:** Save this as `hermiticity_defect.c`. Build it as shown in [Install](#install).

```c
#include "ricemath_lindblad.h"
#include <stdio.h>

int main(void)
{
    RmLindbladErrorDetail detail;
    const RmLindbladComplex a[4] = {{1, 0}, {0, 2}, {0, 0}, {1, 0}};
    double out[1];
    int32_t code = rm_lindblad_hermiticity_defect(2, a, 4, out, &detail);

    if (code != RM_LINDBLAD_OK) {
        printf("error: code = %d, reason = %s\n", (int)code, detail.reason);
        return 1;
    }
    for (size_t i = 0; i < 1; i++) printf("out[%zu] = %.6g\n", i, out[i]);
    return 0;
}
```

Output:

```text
out[0] = 2
```

**Method:** It takes the largest size of a[i][j] minus the conjugate of a[j][i].

### `purity_of`

**In plain words:** Tells you if a state is pure or mixed. 1 means pure; a lower number means more mixed.

**Call:** the `double` form is `rm_lindblad_purity_of`. The `float` form is `rm_lindblad_purity_of_f32`. It has the same arguments with `float` and `RmLindbladComplex_f32`. The call returns `0` on success. Pass `NULL` as `detail` to drop the error detail.

```c
int32_t rm_lindblad_purity_of(size_t d, const RmLindbladComplex * rho, size_t rho_len, double * out, RmLindbladErrorDetail * detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `size_t` | count | Matrix size. The state has d rows and d columns. | 1 to 16. |
| `rho` | `const RmLindbladComplex *` | none | State (density matrix), d*d entries, row by row. | Not NULL. |
| `rho_len` | `size_t` | count | Entry count of `rho`. | At least the size that the function needs. |
| `out` | `double *` | as result | Result storage. Written only on success. | Not NULL. |
| `detail` | `RmLindbladErrorDetail *` | none | Optional error detail. NULL discards it. | May be NULL. |

**Result:** A real number, 1/d to 1 for a true state. The return value is an `int32_t` status code. `0` means success. The output buffers change only on success.

**Errors:** The call returns a non-zero code when it fails. Read the kind with `rm_lindblad_error_kind(code)`. It fails when: `d` is 0 or above 16, or an entry is NaN or infinite. Kind 3 (`RM_LINDBLAD_NULL_POINTER`) means that a required pointer is `NULL`. To fix an error, correct the input that the code position names. See the table in [Errors](#errors).

**Example:** Save this as `purity_of.c`. Build it as shown in [Install](#install).

```c
#include "ricemath_lindblad.h"
#include <stdio.h>

int main(void)
{
    RmLindbladErrorDetail detail;
    const RmLindbladComplex rho[4] = {{0.25, 0}, {0, 0}, {0, 0}, {0.75, 0}};
    double out[1];
    int32_t code = rm_lindblad_purity_of(2, rho, 4, out, &detail);

    if (code != RM_LINDBLAD_OK) {
        printf("error: code = %d, reason = %s\n", (int)code, detail.reason);
        return 1;
    }
    for (size_t i = 0; i < 1; i++) printf("out[%zu] = %.6g\n", i, out[i]);
    return 0;
}
```

Output:

```text
out[0] = 0.625
```

**Method:** It sums rho[i][j] times rho[j][i] and takes the real part.

### `state_fidelity`

**In plain words:** Tells you how close two states are. 1 means equal; 0 means fully different.

**Call:** the `double` form is `rm_lindblad_state_fidelity`. The `float` form is `rm_lindblad_state_fidelity_f32`. It has the same arguments with `float` and `RmLindbladComplex_f32`. The call returns `0` on success. Pass `NULL` as `detail` to drop the error detail.

```c
int32_t rm_lindblad_state_fidelity(size_t d, const RmLindbladComplex * rho, size_t rho_len, const RmLindbladComplex * sigma, size_t sigma_len, RmLindbladComplex * work, size_t work_len, double * out, RmLindbladErrorDetail * detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `size_t` | count | Matrix size. The state has d rows and d columns. | 1 to 16. |
| `rho` | `const RmLindbladComplex *` | none | State (density matrix), d*d entries, row by row. | Not NULL. |
| `rho_len` | `size_t` | count | Entry count of `rho`. | At least the size that the function needs. |
| `sigma` | `const RmLindbladComplex *` | none | Second state, d*d entries. | Not NULL. |
| `sigma_len` | `size_t` | count | Entry count of `sigma`. | At least the size that the function needs. |
| `work` | `RmLindbladComplex *` | scratch | Scratch storage. Its content is not a result. | Not NULL. |
| `work_len` | `size_t` | count | Entry count of `work`. | At least the size that the function needs. |
| `out` | `double *` | as result | Result storage. Written only on success. | Not NULL. |
| `detail` | `RmLindbladErrorDetail *` | none | Optional error detail. NULL discards it. | May be NULL. |

**Result:** A real number from 0 to 1 for true states (the squared Uhlmann fidelity). The return value is an `int32_t` status code. `0` means success. The output buffers change only on success.

**Errors:** The call returns a non-zero code when it fails. Read the kind with `rm_lindblad_error_kind(code)`. It fails when: `d` is 0 or above 16; an input is not Hermitian or has a NaN or infinite entry; `work` is too short; the method does not converge. Kind 3 (`RM_LINDBLAD_NULL_POINTER`) means that a required pointer is `NULL`. To fix an error, correct the input that the code position names. See the table in [Errors](#errors).

**Example:** Save this as `state_fidelity.c`. Build it as shown in [Install](#install).

```c
#include "ricemath_lindblad.h"
#include <stdio.h>

int main(void)
{
    RmLindbladErrorDetail detail;
    const RmLindbladComplex rho[4] = {{0.25, 0}, {0, 0}, {0, 0}, {0.75, 0}};
    const RmLindbladComplex sigma[4] = {{0.5, 0}, {0, 0}, {0, 0}, {0.5, 0}};
    RmLindbladComplex work[64];
    double out[1];
    int32_t code = rm_lindblad_state_fidelity(2, rho, 4, sigma, 4, work, 64, out, &detail);

    if (code != RM_LINDBLAD_OK) {
        printf("error: code = %d, reason = %s\n", (int)code, detail.reason);
        return 1;
    }
    for (size_t i = 0; i < 1; i++) printf("out[%zu] = %.6g\n", i, out[i]);
    return 0;
}
```

Output:

```text
out[0] = 0.933013
```

**Method:** It computes the square of the sum of the square roots of the eigenvalues of sqrt(rho) sigma sqrt(rho).

### `trace_distance`

**In plain words:** Tells you how well you can tell two states apart. 0 means equal; 1 means fully different.

**Call:** the `double` form is `rm_lindblad_trace_distance`. The `float` form is `rm_lindblad_trace_distance_f32`. It has the same arguments with `float` and `RmLindbladComplex_f32`. The call returns `0` on success. Pass `NULL` as `detail` to drop the error detail.

```c
int32_t rm_lindblad_trace_distance(size_t d, const RmLindbladComplex * rho, size_t rho_len, const RmLindbladComplex * sigma, size_t sigma_len, RmLindbladComplex * work, size_t work_len, double * out, RmLindbladErrorDetail * detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `size_t` | count | Matrix size. The state has d rows and d columns. | 1 to 16. |
| `rho` | `const RmLindbladComplex *` | none | State (density matrix), d*d entries, row by row. | Not NULL. |
| `rho_len` | `size_t` | count | Entry count of `rho`. | At least the size that the function needs. |
| `sigma` | `const RmLindbladComplex *` | none | Second state, d*d entries. | Not NULL. |
| `sigma_len` | `size_t` | count | Entry count of `sigma`. | At least the size that the function needs. |
| `work` | `RmLindbladComplex *` | scratch | Scratch storage. Its content is not a result. | Not NULL. |
| `work_len` | `size_t` | count | Entry count of `work`. | At least the size that the function needs. |
| `out` | `double *` | as result | Result storage. Written only on success. | Not NULL. |
| `detail` | `RmLindbladErrorDetail *` | none | Optional error detail. NULL discards it. | May be NULL. |

**Result:** A real number from 0 to 1 for true states. The return value is an `int32_t` status code. `0` means success. The output buffers change only on success.

**Errors:** The call returns a non-zero code when it fails. Read the kind with `rm_lindblad_error_kind(code)`. It fails when: `d` is 0 or above 16; an input is not Hermitian or has a NaN or infinite entry; `work` is too short; the method does not converge. Kind 3 (`RM_LINDBLAD_NULL_POINTER`) means that a required pointer is `NULL`. To fix an error, correct the input that the code position names. See the table in [Errors](#errors).

**Example:** Save this as `trace_distance.c`. Build it as shown in [Install](#install).

```c
#include "ricemath_lindblad.h"
#include <stdio.h>

int main(void)
{
    RmLindbladErrorDetail detail;
    const RmLindbladComplex rho[4] = {{0.25, 0}, {0, 0}, {0, 0}, {0.75, 0}};
    const RmLindbladComplex sigma[4] = {{0.5, 0}, {0, 0}, {0, 0}, {0.5, 0}};
    RmLindbladComplex work[64];
    double out[1];
    int32_t code = rm_lindblad_trace_distance(2, rho, 4, sigma, 4, work, 64, out, &detail);

    if (code != RM_LINDBLAD_OK) {
        printf("error: code = %d, reason = %s\n", (int)code, detail.reason);
        return 1;
    }
    for (size_t i = 0; i < 1; i++) printf("out[%zu] = %.6g\n", i, out[i]);
    return 0;
}
```

Output:

```text
out[0] = 0.25
```

**Method:** It takes half of the sum of the sizes of the eigenvalues of rho minus sigma.

### `trace_of`

**In plain words:** Tells you the total of the diagonal. Use it to check that a state still has total 1.

**Call:** the `double` form is `rm_lindblad_trace_of`. The `float` form is `rm_lindblad_trace_of_f32`. It has the same arguments with `float` and `RmLindbladComplex_f32`. The call returns `0` on success. Pass `NULL` as `detail` to drop the error detail.

```c
int32_t rm_lindblad_trace_of(size_t d, const RmLindbladComplex * a, size_t a_len, RmLindbladComplex * out, RmLindbladErrorDetail * detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `size_t` | count | Matrix size. The state has d rows and d columns. | 1 to 16. |
| `a` | `const RmLindbladComplex *` | any | Matrix, d*d entries, row by row. | Not NULL. |
| `a_len` | `size_t` | count | Entry count of `a`. | At least the size that the function needs. |
| `out` | `RmLindbladComplex *` | as result | Result storage. Written only on success. | Not NULL. |
| `detail` | `RmLindbladErrorDetail *` | none | Optional error detail. NULL discards it. | May be NULL. |

**Result:** One complex number. The return value is an `int32_t` status code. `0` means success. The output buffers change only on success.

**Errors:** The call returns a non-zero code when it fails. Read the kind with `rm_lindblad_error_kind(code)`. It fails when: `d` is 0 or above 16, or an entry is NaN or infinite. Kind 3 (`RM_LINDBLAD_NULL_POINTER`) means that a required pointer is `NULL`. To fix an error, correct the input that the code position names. See the table in [Errors](#errors).

**Example:** Save this as `trace_of.c`. Build it as shown in [Install](#install).

```c
#include "ricemath_lindblad.h"
#include <stdio.h>

int main(void)
{
    RmLindbladErrorDetail detail;
    const RmLindbladComplex a[4] = {{0.25, 0}, {0, 0}, {0, 0}, {0.75, 0}};
    RmLindbladComplex out[1];
    int32_t code = rm_lindblad_trace_of(2, a, 4, out, &detail);

    if (code != RM_LINDBLAD_OK) {
        printf("error: code = %d, reason = %s\n", (int)code, detail.reason);
        return 1;
    }
    for (size_t i = 0; i < 1; i++) printf("out[%zu] = (%.6g, %.6g)\n", i, out[i].re, out[i].im);
    return 0;
}
```

Output:

```text
out[0] = (1, 0)
```

**Method:** It sums the diagonal.

### `von_neumann_entropy`

**In plain words:** Tells you how mixed a state is, in one number. 0 means pure; larger means more mixed.

**Call:** the `double` form is `rm_lindblad_von_neumann_entropy`. The `float` form is `rm_lindblad_von_neumann_entropy_f32`. It has the same arguments with `float` and `RmLindbladComplex_f32`. The call returns `0` on success. Pass `NULL` as `detail` to drop the error detail.

```c
int32_t rm_lindblad_von_neumann_entropy(size_t d, const RmLindbladComplex * rho, size_t rho_len, RmLindbladComplex * work, size_t work_len, double * out, RmLindbladErrorDetail * detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `size_t` | count | Matrix size. The state has d rows and d columns. | 1 to 16. |
| `rho` | `const RmLindbladComplex *` | none | State (density matrix), d*d entries, row by row. | Not NULL. |
| `rho_len` | `size_t` | count | Entry count of `rho`. | At least the size that the function needs. |
| `work` | `RmLindbladComplex *` | scratch | Scratch storage. Its content is not a result. | Not NULL. |
| `work_len` | `size_t` | count | Entry count of `work`. | At least the size that the function needs. |
| `out` | `double *` | as result | Result storage. Written only on success. | Not NULL. |
| `detail` | `RmLindbladErrorDetail *` | none | Optional error detail. NULL discards it. | May be NULL. |

**Result:** A real number from 0 to ln(d), in natural units. The return value is an `int32_t` status code. `0` means success. The output buffers change only on success.

**Errors:** The call returns a non-zero code when it fails. Read the kind with `rm_lindblad_error_kind(code)`. It fails when: `d` is 0 or above 16; `rho` is not Hermitian or has a NaN or infinite entry; `work` is too short; the method does not converge. Kind 3 (`RM_LINDBLAD_NULL_POINTER`) means that a required pointer is `NULL`. To fix an error, correct the input that the code position names. See the table in [Errors](#errors).

**Example:** Save this as `von_neumann_entropy.c`. Build it as shown in [Install](#install).

```c
#include "ricemath_lindblad.h"
#include <stdio.h>

int main(void)
{
    RmLindbladErrorDetail detail;
    const RmLindbladComplex rho[4] = {{0.25, 0}, {0, 0}, {0, 0}, {0.75, 0}};
    RmLindbladComplex work[64];
    double out[1];
    int32_t code = rm_lindblad_von_neumann_entropy(2, rho, 4, work, 64, out, &detail);

    if (code != RM_LINDBLAD_OK) {
        printf("error: code = %d, reason = %s\n", (int)code, detail.reason);
        return 1;
    }
    for (size_t i = 0; i < 1; i++) printf("out[%zu] = %.6g\n", i, out[i]);
    return 0;
}
```

Output:

```text
out[0] = 0.562335
```

**Method:** It finds the eigenvalues and sums minus lambda times ln(lambda).

### `coherent_ket`

**In plain words:** Builds the state of a mode that acts most like a classical wave. Use it as a start state.

**Call:** the `double` form is `rm_lindblad_coherent_ket`. The `float` form is `rm_lindblad_coherent_ket_f32`. It has the same arguments with `float` and `RmLindbladComplex_f32`. The call returns `0` on success. Pass `NULL` as `detail` to drop the error detail.

```c
int32_t rm_lindblad_coherent_ket(size_t d, RmLindbladComplex alpha, RmLindbladComplex * out, size_t out_len, RmLindbladErrorDetail * detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `size_t` | count | Matrix size. The state has d rows and d columns. | 1 to 16. |
| `alpha` | `RmLindbladComplex` | none | Complex amplitude, passed by value. | Finite numbers. |
| `out` | `RmLindbladComplex *` | as result | Result storage. Written only on success. | Not NULL. |
| `out_len` | `size_t` | count | Entry count of `out`. | At least the size that the function needs. |
| `detail` | `RmLindbladErrorDetail *` | none | Optional error detail. NULL discards it. | May be NULL. |

**Result:** `out` holds a vector with length 1. The return value is an `int32_t` status code. `0` means success. The output buffers change only on success.

**Errors:** The call returns a non-zero code when it fails. Read the kind with `rm_lindblad_error_kind(code)`. It fails when: `d` is 0 or above 16, `alpha` is not finite or larger than 64, or `out` is too short. Kind 3 (`RM_LINDBLAD_NULL_POINTER`) means that a required pointer is `NULL`. To fix an error, correct the input that the code position names. See the table in [Errors](#errors).

**Example:** Save this as `coherent_ket.c`. Build it as shown in [Install](#install).

```c
#include "ricemath_lindblad.h"
#include <stdio.h>

int main(void)
{
    RmLindbladErrorDetail detail;
    const RmLindbladComplex alpha = {0.5, 0};
    RmLindbladComplex out[4];
    int32_t code = rm_lindblad_coherent_ket(4, alpha, out, 4, &detail);

    if (code != RM_LINDBLAD_OK) {
        printf("error: code = %d, reason = %s\n", (int)code, detail.reason);
        return 1;
    }
    for (size_t i = 0; i < 4; i++) printf("out[%zu] = (%.6g, %.6g)\n", i, out[i].re, out[i].im);
    return 0;
}
```

Output:

```text
out[0] = (0.882556, 0)
out[1] = (0.441278, 0)
out[2] = (0.156015, 0)
out[3] = (0.0450377, 0)
```

**Method:** It uses alpha^n / sqrt(n!) and scales the vector to length 1 over the `d` levels.

### `create`

**In plain words:** Builds the matrix that adds one quantum to a mode. Use it with `destroy` to build drive terms.

**Call:** the `double` form is `rm_lindblad_create`. The `float` form is `rm_lindblad_create_f32`. It has the same arguments with `float` and `RmLindbladComplex_f32`. The call returns `0` on success. Pass `NULL` as `detail` to drop the error detail.

```c
int32_t rm_lindblad_create(size_t d, RmLindbladComplex * out, size_t out_len, RmLindbladErrorDetail * detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `size_t` | count | Matrix size. The state has d rows and d columns. | 1 to 16. |
| `out` | `RmLindbladComplex *` | as result | Result storage. Written only on success. | Not NULL. |
| `out_len` | `size_t` | count | Entry count of `out`. | At least the size that the function needs. |
| `detail` | `RmLindbladErrorDetail *` | none | Optional error detail. NULL discards it. | May be NULL. |

**Result:** `out` holds the matrix, row by row. The return value is an `int32_t` status code. `0` means success. The output buffers change only on success.

**Errors:** The call returns a non-zero code when it fails. Read the kind with `rm_lindblad_error_kind(code)`. It fails when: `d` is 0 or above 16, or `out` is too short. Kind 3 (`RM_LINDBLAD_NULL_POINTER`) means that a required pointer is `NULL`. To fix an error, correct the input that the code position names. See the table in [Errors](#errors).

**Example:** Save this as `create.c`. Build it as shown in [Install](#install).

```c
#include "ricemath_lindblad.h"
#include <stdio.h>

int main(void)
{
    RmLindbladErrorDetail detail;
    RmLindbladComplex out[9];
    int32_t code = rm_lindblad_create(3, out, 9, &detail);

    if (code != RM_LINDBLAD_OK) {
        printf("error: code = %d, reason = %s\n", (int)code, detail.reason);
        return 1;
    }
    for (size_t i = 0; i < 9; i++) printf("out[%zu] = (%.6g, %.6g)\n", i, out[i].re, out[i].im);
    return 0;
}
```

Output:

```text
out[0] = (0, 0)
out[1] = (0, 0)
out[2] = (0, 0)
out[3] = (1, 0)
out[4] = (0, 0)
out[5] = (0, 0)
out[6] = (0, 0)
out[7] = (1.41421, 0)
out[8] = (0, 0)
```

**Method:** It puts the square root of n on the line just below the diagonal.

### `destroy`

**In plain words:** Builds the matrix that removes one quantum from a mode. Use it as a loss channel or to build other operators.

**Call:** the `double` form is `rm_lindblad_destroy`. The `float` form is `rm_lindblad_destroy_f32`. It has the same arguments with `float` and `RmLindbladComplex_f32`. The call returns `0` on success. Pass `NULL` as `detail` to drop the error detail.

```c
int32_t rm_lindblad_destroy(size_t d, RmLindbladComplex * out, size_t out_len, RmLindbladErrorDetail * detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `size_t` | count | Matrix size. The state has d rows and d columns. | 1 to 16. |
| `out` | `RmLindbladComplex *` | as result | Result storage. Written only on success. | Not NULL. |
| `out_len` | `size_t` | count | Entry count of `out`. | At least the size that the function needs. |
| `detail` | `RmLindbladErrorDetail *` | none | Optional error detail. NULL discards it. | May be NULL. |

**Result:** `out` holds the matrix, row by row. The return value is an `int32_t` status code. `0` means success. The output buffers change only on success.

**Errors:** The call returns a non-zero code when it fails. Read the kind with `rm_lindblad_error_kind(code)`. It fails when: `d` is 0 or above 16, or `out` is too short. Kind 3 (`RM_LINDBLAD_NULL_POINTER`) means that a required pointer is `NULL`. To fix an error, correct the input that the code position names. See the table in [Errors](#errors).

**Example:** Save this as `destroy.c`. Build it as shown in [Install](#install).

```c
#include "ricemath_lindblad.h"
#include <stdio.h>

int main(void)
{
    RmLindbladErrorDetail detail;
    RmLindbladComplex out[9];
    int32_t code = rm_lindblad_destroy(3, out, 9, &detail);

    if (code != RM_LINDBLAD_OK) {
        printf("error: code = %d, reason = %s\n", (int)code, detail.reason);
        return 1;
    }
    for (size_t i = 0; i < 9; i++) printf("out[%zu] = (%.6g, %.6g)\n", i, out[i].re, out[i].im);
    return 0;
}
```

Output:

```text
out[0] = (0, 0)
out[1] = (1, 0)
out[2] = (0, 0)
out[3] = (0, 0)
out[4] = (0, 0)
out[5] = (1.41421, 0)
out[6] = (0, 0)
out[7] = (0, 0)
out[8] = (0, 0)
```

**Method:** It puts the square root of n on the line just above the diagonal.

### `number_operator`

**In plain words:** Builds the matrix that counts the quanta. Use it to read the mean number of quanta with `expectation`.

**Call:** the `double` form is `rm_lindblad_number_operator`. The `float` form is `rm_lindblad_number_operator_f32`. It has the same arguments with `float` and `RmLindbladComplex_f32`. The call returns `0` on success. Pass `NULL` as `detail` to drop the error detail.

```c
int32_t rm_lindblad_number_operator(size_t d, RmLindbladComplex * out, size_t out_len, RmLindbladErrorDetail * detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `size_t` | count | Matrix size. The state has d rows and d columns. | 1 to 16. |
| `out` | `RmLindbladComplex *` | as result | Result storage. Written only on success. | Not NULL. |
| `out_len` | `size_t` | count | Entry count of `out`. | At least the size that the function needs. |
| `detail` | `RmLindbladErrorDetail *` | none | Optional error detail. NULL discards it. | May be NULL. |

**Result:** `out` holds the matrix, row by row. The return value is an `int32_t` status code. `0` means success. The output buffers change only on success.

**Errors:** The call returns a non-zero code when it fails. Read the kind with `rm_lindblad_error_kind(code)`. It fails when: `d` is 0 or above 16, or `out` is too short. Kind 3 (`RM_LINDBLAD_NULL_POINTER`) means that a required pointer is `NULL`. To fix an error, correct the input that the code position names. See the table in [Errors](#errors).

**Example:** Save this as `number_operator.c`. Build it as shown in [Install](#install).

```c
#include "ricemath_lindblad.h"
#include <stdio.h>

int main(void)
{
    RmLindbladErrorDetail detail;
    RmLindbladComplex out[9];
    int32_t code = rm_lindblad_number_operator(3, out, 9, &detail);

    if (code != RM_LINDBLAD_OK) {
        printf("error: code = %d, reason = %s\n", (int)code, detail.reason);
        return 1;
    }
    for (size_t i = 0; i < 9; i++) printf("out[%zu] = (%.6g, %.6g)\n", i, out[i].re, out[i].im);
    return 0;
}
```

Output:

```text
out[0] = (0, 0)
out[1] = (0, 0)
out[2] = (0, 0)
out[3] = (0, 0)
out[4] = (1, 0)
out[5] = (0, 0)
out[6] = (0, 0)
out[7] = (0, 0)
out[8] = (2, 0)
```

**Method:** It puts 0, 1, 2 and so on on the diagonal.

### `spin_lower`

**In plain words:** Builds the spin matrix that lowers the spin value by one step. Use it as a loss channel for a spin.

**Call:** the `double` form is `rm_lindblad_spin_lower`. The `float` form is `rm_lindblad_spin_lower_f32`. It has the same arguments with `float` and `RmLindbladComplex_f32`. The call returns `0` on success. Pass `NULL` as `detail` to drop the error detail.

```c
int32_t rm_lindblad_spin_lower(size_t d, RmLindbladComplex * out, size_t out_len, RmLindbladErrorDetail * detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `size_t` | count | Matrix size. The state has d rows and d columns. | 1 to 16. |
| `out` | `RmLindbladComplex *` | as result | Result storage. Written only on success. | Not NULL. |
| `out_len` | `size_t` | count | Entry count of `out`. | At least the size that the function needs. |
| `detail` | `RmLindbladErrorDetail *` | none | Optional error detail. NULL discards it. | May be NULL. |

**Result:** `out` holds the matrix, row by row. The return value is an `int32_t` status code. `0` means success. The output buffers change only on success.

**Errors:** The call returns a non-zero code when it fails. Read the kind with `rm_lindblad_error_kind(code)`. It fails when: `d` is 0 or above 16, or `out` is too short. Kind 3 (`RM_LINDBLAD_NULL_POINTER`) means that a required pointer is `NULL`. To fix an error, correct the input that the code position names. See the table in [Errors](#errors).

**Example:** Save this as `spin_lower.c`. Build it as shown in [Install](#install).

```c
#include "ricemath_lindblad.h"
#include <stdio.h>

int main(void)
{
    RmLindbladErrorDetail detail;
    RmLindbladComplex out[9];
    int32_t code = rm_lindblad_spin_lower(3, out, 9, &detail);

    if (code != RM_LINDBLAD_OK) {
        printf("error: code = %d, reason = %s\n", (int)code, detail.reason);
        return 1;
    }
    for (size_t i = 0; i < 9; i++) printf("out[%zu] = (%.6g, %.6g)\n", i, out[i].re, out[i].im);
    return 0;
}
```

Output:

```text
out[0] = (0, 0)
out[1] = (1.41421, 0)
out[2] = (0, 0)
out[3] = (0, 0)
out[4] = (0, 0)
out[5] = (1.41421, 0)
out[6] = (0, 0)
out[7] = (0, 0)
out[8] = (0, 0)
```

**Method:** It is the transpose of `spin_raise`.

### `spin_raise`

**In plain words:** Builds the spin matrix that raises the spin value by one step. Use it to build `spin_x` and `spin_y`, or as a drive.

**Call:** the `double` form is `rm_lindblad_spin_raise`. The `float` form is `rm_lindblad_spin_raise_f32`. It has the same arguments with `float` and `RmLindbladComplex_f32`. The call returns `0` on success. Pass `NULL` as `detail` to drop the error detail.

```c
int32_t rm_lindblad_spin_raise(size_t d, RmLindbladComplex * out, size_t out_len, RmLindbladErrorDetail * detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `size_t` | count | Matrix size. The state has d rows and d columns. | 1 to 16. |
| `out` | `RmLindbladComplex *` | as result | Result storage. Written only on success. | Not NULL. |
| `out_len` | `size_t` | count | Entry count of `out`. | At least the size that the function needs. |
| `detail` | `RmLindbladErrorDetail *` | none | Optional error detail. NULL discards it. | May be NULL. |

**Result:** `out` holds the matrix, row by row. The return value is an `int32_t` status code. `0` means success. The output buffers change only on success.

**Errors:** The call returns a non-zero code when it fails. Read the kind with `rm_lindblad_error_kind(code)`. It fails when: `d` is 0 or above 16, or `out` is too short. Kind 3 (`RM_LINDBLAD_NULL_POINTER`) means that a required pointer is `NULL`. To fix an error, correct the input that the code position names. See the table in [Errors](#errors).

**Example:** Save this as `spin_raise.c`. Build it as shown in [Install](#install).

```c
#include "ricemath_lindblad.h"
#include <stdio.h>

int main(void)
{
    RmLindbladErrorDetail detail;
    RmLindbladComplex out[9];
    int32_t code = rm_lindblad_spin_raise(3, out, 9, &detail);

    if (code != RM_LINDBLAD_OK) {
        printf("error: code = %d, reason = %s\n", (int)code, detail.reason);
        return 1;
    }
    for (size_t i = 0; i < 9; i++) printf("out[%zu] = (%.6g, %.6g)\n", i, out[i].re, out[i].im);
    return 0;
}
```

Output:

```text
out[0] = (0, 0)
out[1] = (0, 0)
out[2] = (0, 0)
out[3] = (1.41421, 0)
out[4] = (0, 0)
out[5] = (0, 0)
out[6] = (0, 0)
out[7] = (1.41421, 0)
out[8] = (0, 0)
```

**Method:** It fills the line below the diagonal with sqrt((k+1)(d-1-k)).

### `spin_x`

**In plain words:** Builds the spin matrix for the x direction. Use it as a drive term.

**Call:** the `double` form is `rm_lindblad_spin_x`. The `float` form is `rm_lindblad_spin_x_f32`. It has the same arguments with `float` and `RmLindbladComplex_f32`. The call returns `0` on success. Pass `NULL` as `detail` to drop the error detail.

```c
int32_t rm_lindblad_spin_x(size_t d, RmLindbladComplex * out, size_t out_len, RmLindbladErrorDetail * detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `size_t` | count | Matrix size. The state has d rows and d columns. | 1 to 16. |
| `out` | `RmLindbladComplex *` | as result | Result storage. Written only on success. | Not NULL. |
| `out_len` | `size_t` | count | Entry count of `out`. | At least the size that the function needs. |
| `detail` | `RmLindbladErrorDetail *` | none | Optional error detail. NULL discards it. | May be NULL. |

**Result:** `out` holds the matrix, row by row. The return value is an `int32_t` status code. `0` means success. The output buffers change only on success.

**Errors:** The call returns a non-zero code when it fails. Read the kind with `rm_lindblad_error_kind(code)`. It fails when: `d` is 0 or above 16, or `out` is too short. Kind 3 (`RM_LINDBLAD_NULL_POINTER`) means that a required pointer is `NULL`. To fix an error, correct the input that the code position names. See the table in [Errors](#errors).

**Example:** Save this as `spin_x.c`. Build it as shown in [Install](#install).

```c
#include "ricemath_lindblad.h"
#include <stdio.h>

int main(void)
{
    RmLindbladErrorDetail detail;
    RmLindbladComplex out[9];
    int32_t code = rm_lindblad_spin_x(3, out, 9, &detail);

    if (code != RM_LINDBLAD_OK) {
        printf("error: code = %d, reason = %s\n", (int)code, detail.reason);
        return 1;
    }
    for (size_t i = 0; i < 9; i++) printf("out[%zu] = (%.6g, %.6g)\n", i, out[i].re, out[i].im);
    return 0;
}
```

Output:

```text
out[0] = (0, 0)
out[1] = (0.707107, 0)
out[2] = (0, 0)
out[3] = (0.707107, 0)
out[4] = (0, 0)
out[5] = (0.707107, 0)
out[6] = (0, 0)
out[7] = (0.707107, 0)
out[8] = (0, 0)
```

**Method:** It is half of the sum of `spin_raise` and `spin_lower`.

### `spin_y`

**In plain words:** Builds the spin matrix for the y direction. Use it as a drive term.

**Call:** the `double` form is `rm_lindblad_spin_y`. The `float` form is `rm_lindblad_spin_y_f32`. It has the same arguments with `float` and `RmLindbladComplex_f32`. The call returns `0` on success. Pass `NULL` as `detail` to drop the error detail.

```c
int32_t rm_lindblad_spin_y(size_t d, RmLindbladComplex * out, size_t out_len, RmLindbladErrorDetail * detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `size_t` | count | Matrix size. The state has d rows and d columns. | 1 to 16. |
| `out` | `RmLindbladComplex *` | as result | Result storage. Written only on success. | Not NULL. |
| `out_len` | `size_t` | count | Entry count of `out`. | At least the size that the function needs. |
| `detail` | `RmLindbladErrorDetail *` | none | Optional error detail. NULL discards it. | May be NULL. |

**Result:** `out` holds the matrix, row by row. The return value is an `int32_t` status code. `0` means success. The output buffers change only on success.

**Errors:** The call returns a non-zero code when it fails. Read the kind with `rm_lindblad_error_kind(code)`. It fails when: `d` is 0 or above 16, or `out` is too short. Kind 3 (`RM_LINDBLAD_NULL_POINTER`) means that a required pointer is `NULL`. To fix an error, correct the input that the code position names. See the table in [Errors](#errors).

**Example:** Save this as `spin_y.c`. Build it as shown in [Install](#install).

```c
#include "ricemath_lindblad.h"
#include <stdio.h>

int main(void)
{
    RmLindbladErrorDetail detail;
    RmLindbladComplex out[9];
    int32_t code = rm_lindblad_spin_y(3, out, 9, &detail);

    if (code != RM_LINDBLAD_OK) {
        printf("error: code = %d, reason = %s\n", (int)code, detail.reason);
        return 1;
    }
    for (size_t i = 0; i < 9; i++) printf("out[%zu] = (%.6g, %.6g)\n", i, out[i].re, out[i].im);
    return 0;
}
```

Output:

```text
out[0] = (0, 0)
out[1] = (0, 0.707107)
out[2] = (0, 0)
out[3] = (0, -0.707107)
out[4] = (0, 0)
out[5] = (0, 0.707107)
out[6] = (0, 0)
out[7] = (0, -0.707107)
out[8] = (0, 0)
```

**Method:** It is the difference of `spin_raise` and `spin_lower`, divided by 2i.

### `spin_z`

**In plain words:** Builds the spin matrix for the z direction, for spin j = (d-1)/2. Use it as an energy term in a magnetic field.

**Call:** the `double` form is `rm_lindblad_spin_z`. The `float` form is `rm_lindblad_spin_z_f32`. It has the same arguments with `float` and `RmLindbladComplex_f32`. The call returns `0` on success. Pass `NULL` as `detail` to drop the error detail.

```c
int32_t rm_lindblad_spin_z(size_t d, RmLindbladComplex * out, size_t out_len, RmLindbladErrorDetail * detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `size_t` | count | Matrix size. The state has d rows and d columns. | 1 to 16. |
| `out` | `RmLindbladComplex *` | as result | Result storage. Written only on success. | Not NULL. |
| `out_len` | `size_t` | count | Entry count of `out`. | At least the size that the function needs. |
| `detail` | `RmLindbladErrorDetail *` | none | Optional error detail. NULL discards it. | May be NULL. |

**Result:** `out` holds the matrix, row by row. The return value is an `int32_t` status code. `0` means success. The output buffers change only on success.

**Errors:** The call returns a non-zero code when it fails. Read the kind with `rm_lindblad_error_kind(code)`. It fails when: `d` is 0 or above 16, or `out` is too short. Kind 3 (`RM_LINDBLAD_NULL_POINTER`) means that a required pointer is `NULL`. To fix an error, correct the input that the code position names. See the table in [Errors](#errors).

**Example:** Save this as `spin_z.c`. Build it as shown in [Install](#install).

```c
#include "ricemath_lindblad.h"
#include <stdio.h>

int main(void)
{
    RmLindbladErrorDetail detail;
    RmLindbladComplex out[9];
    int32_t code = rm_lindblad_spin_z(3, out, 9, &detail);

    if (code != RM_LINDBLAD_OK) {
        printf("error: code = %d, reason = %s\n", (int)code, detail.reason);
        return 1;
    }
    for (size_t i = 0; i < 9; i++) printf("out[%zu] = (%.6g, %.6g)\n", i, out[i].re, out[i].im);
    return 0;
}
```

Output:

```text
out[0] = (-1, 0)
out[1] = (0, 0)
out[2] = (0, 0)
out[3] = (0, 0)
out[4] = (0, 0)
out[5] = (0, 0)
out[6] = (0, 0)
out[7] = (0, 0)
out[8] = (1, 0)
```

**Method:** It puts the values from -j to +j on the diagonal.

### `thermal_state`

**In plain words:** Builds the state of a mode in heat balance. Use it as a start state, or to compare with a steady state.

**Call:** the `double` form is `rm_lindblad_thermal_state`. The `float` form is `rm_lindblad_thermal_state_f32`. It has the same arguments with `float` and `RmLindbladComplex_f32`. The call returns `0` on success. Pass `NULL` as `detail` to drop the error detail.

```c
int32_t rm_lindblad_thermal_state(size_t d, double nbar, RmLindbladComplex * out, size_t out_len, RmLindbladErrorDetail * detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `size_t` | count | Matrix size. The state has d rows and d columns. | 1 to 16. |
| `nbar` | `double` | count | Mean number of quanta. | Finite numbers. |
| `out` | `RmLindbladComplex *` | as result | Result storage. Written only on success. | Not NULL. |
| `out_len` | `size_t` | count | Entry count of `out`. | At least the size that the function needs. |
| `detail` | `RmLindbladErrorDetail *` | none | Optional error detail. NULL discards it. | May be NULL. |

**Result:** `out` holds a diagonal matrix with trace 1. The return value is an `int32_t` status code. `0` means success. The output buffers change only on success.

**Errors:** The call returns a non-zero code when it fails. Read the kind with `rm_lindblad_error_kind(code)`. It fails when: `d` is 0 or above 16, `nbar` is negative or not finite, or `out` is too short. Kind 3 (`RM_LINDBLAD_NULL_POINTER`) means that a required pointer is `NULL`. To fix an error, correct the input that the code position names. See the table in [Errors](#errors).

**Example:** Save this as `thermal_state.c`. Build it as shown in [Install](#install).

```c
#include "ricemath_lindblad.h"
#include <stdio.h>

int main(void)
{
    RmLindbladErrorDetail detail;
    RmLindbladComplex out[16];
    int32_t code = rm_lindblad_thermal_state(4, 0.5, out, 16, &detail);

    if (code != RM_LINDBLAD_OK) {
        printf("error: code = %d, reason = %s\n", (int)code, detail.reason);
        return 1;
    }
    for (size_t i = 0; i < 16; i++) printf("out[%zu] = (%.6g, %.6g)\n", i, out[i].re, out[i].im);
    return 0;
}
```

Output:

```text
out[0] = (0.675, 0)
out[1] = (0, 0)
out[2] = (0, 0)
out[3] = (0, 0)
out[4] = (0, 0)
out[5] = (0.225, 0)
out[6] = (0, 0)
out[7] = (0, 0)
out[8] = (0, 0)
out[9] = (0, 0)
out[10] = (0.075, 0)
out[11] = (0, 0)
out[12] = (0, 0)
out[13] = (0, 0)
out[14] = (0, 0)
out[15] = (0.025, 0)
```

**Method:** It uses weights q^n with q = nbar/(1+nbar) and scales them to sum 1.

### `correlation_series`

**In plain words:** Does the same for many equally spaced delays. Use it to draw a whole curve.

**Call:** the `double` form is `rm_lindblad_correlation_series`. The `float` form is `rm_lindblad_correlation_series_f32`. It has the same arguments with `float` and `RmLindbladComplex_f32`. The call returns `0` on success. Pass `NULL` as `detail` to drop the error detail.

```c
int32_t rm_lindblad_correlation_series(size_t d, const RmLindbladComplex * h, size_t h_len, const RmLindbladComplex * jumps, size_t jumps_len, const double * rates, size_t rates_len, const RmLindbladComplex * a, size_t a_len, const RmLindbladComplex * b, size_t b_len, const RmLindbladComplex * rho, size_t rho_len, double dtau, RmLindbladComplex * out, size_t out_len, RmLindbladComplex * work, size_t work_len, RmLindbladErrorDetail * detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `size_t` | count | Matrix size. The state has d rows and d columns. | 1 to 16. |
| `h` | `const RmLindbladComplex *` | energy | Energy matrix (Hamiltonian), d*d entries, row by row. | Not NULL. |
| `h_len` | `size_t` | count | Entry count of `h`. | At least the size that the function needs. |
| `jumps` | `const RmLindbladComplex *` | rate-free | Loss matrices, one d*d block after the other. | Not NULL. |
| `jumps_len` | `size_t` | count | Entry count of `jumps`. | At least the size that the function needs. |
| `rates` | `const double *` | 1/time | Loss rates, one per jump matrix. | Finite, not negative. |
| `rates_len` | `size_t` | count | Entry count of `rates`. | At least the size that the function needs. |
| `a` | `const RmLindbladComplex *` | any | Matrix, d*d entries, row by row. | Not NULL. |
| `a_len` | `size_t` | count | Entry count of `a`. | At least the size that the function needs. |
| `b` | `const RmLindbladComplex *` | any | Second matrix, d*d entries. | Not NULL. |
| `b_len` | `size_t` | count | Entry count of `b`. | At least the size that the function needs. |
| `rho` | `const RmLindbladComplex *` | none | State (density matrix), d*d entries, row by row. | Not NULL. |
| `rho_len` | `size_t` | count | Entry count of `rho`. | At least the size that the function needs. |
| `dtau` | `double` | time | Time step of the series. | Finite numbers. |
| `out` | `RmLindbladComplex *` | as result | Result storage. Written only on success. | Not NULL. |
| `out_len` | `size_t` | count | Entry count of `out`. | At least the size that the function needs. |
| `work` | `RmLindbladComplex *` | scratch | Scratch storage. Its content is not a result. | Not NULL. |
| `work_len` | `size_t` | count | Entry count of `work`. | At least the size that the function needs. |
| `detail` | `RmLindbladErrorDetail *` | none | Optional error detail. NULL discards it. | May be NULL. |

**Result:** `out[m]` holds C(m times dtau). The return value is an `int32_t` status code. `0` means success. The output buffers change only on success.

**Errors:** The call returns a non-zero code when it fails. Read the kind with `rm_lindblad_error_kind(code)`. It fails when: an input is not finite; `dtau` is negative; `out` is empty; `work` is too short; the exponential overflows. Kind 3 (`RM_LINDBLAD_NULL_POINTER`) means that a required pointer is `NULL`. To fix an error, correct the input that the code position names. See the table in [Errors](#errors).

**Example:** Save this as `correlation_series.c`. Build it as shown in [Install](#install).

```c
#include "ricemath_lindblad.h"
#include <stdio.h>

int main(void)
{
    RmLindbladErrorDetail detail;
    const RmLindbladComplex h[4] = {{0, 0}, {0, 0}, {0, 0}, {1, 0}};
    const RmLindbladComplex jumps[4] = {{0, 0}, {1, 0}, {0, 0}, {0, 0}};
    const double rates[1] = {0.5};
    const RmLindbladComplex a[4] = {{0, 0}, {0, 0}, {1, 0}, {0, 0}};
    const RmLindbladComplex b[4] = {{0, 0}, {1, 0}, {0, 0}, {0, 0}};
    const RmLindbladComplex rho[4] = {{0.25, 0}, {0, 0}, {0, 0}, {0.75, 0}};
    RmLindbladComplex work[512];
    RmLindbladComplex out[5];
    int32_t code = rm_lindblad_correlation_series(2, h, 4, jumps, 4, rates, 1, a, 4, b, 4, rho, 4, 0.1, out, 5, work, 512, &detail);

    if (code != RM_LINDBLAD_OK) {
        printf("error: code = %d, reason = %s\n", (int)code, detail.reason);
        return 1;
    }
    for (size_t i = 0; i < 5; i++) printf("out[%zu] = (%.6g, %.6g)\n", i, out[i].re, out[i].im);
    return 0;
}
```

Output:

```text
out[0] = (0.75, 0)
out[1] = (0.727828, 0.0730264)
out[2] = (0.699201, 0.141735)
out[3] = (0.66473, 0.205625)
out[4] = (0.625058, 0.26427)
```

**Method:** It computes the propagator for `dtau` once and applies it again for each next delay.

### `evolve_exact`

**In plain words:** Gives the state after a time t, with no step error. Use it for small systems when you want the best answer.

**Call:** the `double` form is `rm_lindblad_evolve_exact`. The `float` form is `rm_lindblad_evolve_exact_f32`. It has the same arguments with `float` and `RmLindbladComplex_f32`. The call returns `0` on success. Pass `NULL` as `detail` to drop the error detail.

```c
int32_t rm_lindblad_evolve_exact(size_t d, const RmLindbladComplex * h, size_t h_len, const RmLindbladComplex * jumps, size_t jumps_len, const double * rates, size_t rates_len, const RmLindbladComplex * rho0, size_t rho0_len, double t, RmLindbladComplex * out, size_t out_len, RmLindbladComplex * work, size_t work_len, RmLindbladErrorDetail * detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `size_t` | count | Matrix size. The state has d rows and d columns. | 1 to 16. |
| `h` | `const RmLindbladComplex *` | energy | Energy matrix (Hamiltonian), d*d entries, row by row. | Not NULL. |
| `h_len` | `size_t` | count | Entry count of `h`. | At least the size that the function needs. |
| `jumps` | `const RmLindbladComplex *` | rate-free | Loss matrices, one d*d block after the other. | Not NULL. |
| `jumps_len` | `size_t` | count | Entry count of `jumps`. | At least the size that the function needs. |
| `rates` | `const double *` | 1/time | Loss rates, one per jump matrix. | Finite, not negative. |
| `rates_len` | `size_t` | count | Entry count of `rates`. | At least the size that the function needs. |
| `rho0` | `const RmLindbladComplex *` | none | Start state, d*d entries, row by row, or the qubit start state. | Not NULL. |
| `rho0_len` | `size_t` | count | Entry count of `rho0`. | At least the size that the function needs. |
| `t` | `double` | time | Time. Same unit as 1/energy. | Finite numbers. |
| `out` | `RmLindbladComplex *` | as result | Result storage. Written only on success. | Not NULL. |
| `out_len` | `size_t` | count | Entry count of `out`. | At least the size that the function needs. |
| `work` | `RmLindbladComplex *` | scratch | Scratch storage. Its content is not a result. | Not NULL. |
| `work_len` | `size_t` | count | Entry count of `work`. | At least the size that the function needs. |
| `detail` | `RmLindbladErrorDetail *` | none | Optional error detail. NULL discards it. | May be NULL. |

**Result:** `out` holds the state at time t. The return value is an `int32_t` status code. `0` means success. The output buffers change only on success.

**Errors:** The call returns a non-zero code when it fails. Read the kind with `rm_lindblad_error_kind(code)`. It fails when: `rho0` or `t` is not finite; a slice is too short; the result overflows. Kind 3 (`RM_LINDBLAD_NULL_POINTER`) means that a required pointer is `NULL`. To fix an error, correct the input that the code position names. See the table in [Errors](#errors).

**Example:** Save this as `evolve_exact.c`. Build it as shown in [Install](#install).

```c
#include "ricemath_lindblad.h"
#include <stdio.h>

int main(void)
{
    RmLindbladErrorDetail detail;
    const RmLindbladComplex h[4] = {{0, 0}, {0, 0}, {0, 0}, {1, 0}};
    const RmLindbladComplex jumps[4] = {{0, 0}, {1, 0}, {0, 0}, {0, 0}};
    const double rates[1] = {0.5};
    const RmLindbladComplex rho0[4] = {{0.25, 0}, {0, 0}, {0, 0}, {0.75, 0}};
    RmLindbladComplex out[4];
    RmLindbladComplex work[256];
    int32_t code = rm_lindblad_evolve_exact(2, h, 4, jumps, 4, rates, 1, rho0, 4, 1.0, out, 4, work, 256, &detail);

    if (code != RM_LINDBLAD_OK) {
        printf("error: code = %d, reason = %s\n", (int)code, detail.reason);
        return 1;
    }
    for (size_t i = 0; i < 4; i++) printf("out[%zu] = (%.6g, %.6g)\n", i, out[i].re, out[i].im);
    return 0;
}
```

Output:

```text
out[0] = (0.545102, 0)
out[1] = (0, 0)
out[2] = (0, 0)
out[3] = (0.454898, 0)
```

**Method:** It applies the propagator to the start state.

### `propagator`

**In plain words:** Builds the matrix that moves any state forward by a time t. Use it when you move many states by the same time.

**Call:** the `double` form is `rm_lindblad_propagator`. The `float` form is `rm_lindblad_propagator_f32`. It has the same arguments with `float` and `RmLindbladComplex_f32`. The call returns `0` on success. Pass `NULL` as `detail` to drop the error detail.

```c
int32_t rm_lindblad_propagator(size_t d, const RmLindbladComplex * h, size_t h_len, const RmLindbladComplex * jumps, size_t jumps_len, const double * rates, size_t rates_len, double t, RmLindbladComplex * out, size_t out_len, RmLindbladComplex * work, size_t work_len, RmLindbladErrorDetail * detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `size_t` | count | Matrix size. The state has d rows and d columns. | 1 to 16. |
| `h` | `const RmLindbladComplex *` | energy | Energy matrix (Hamiltonian), d*d entries, row by row. | Not NULL. |
| `h_len` | `size_t` | count | Entry count of `h`. | At least the size that the function needs. |
| `jumps` | `const RmLindbladComplex *` | rate-free | Loss matrices, one d*d block after the other. | Not NULL. |
| `jumps_len` | `size_t` | count | Entry count of `jumps`. | At least the size that the function needs. |
| `rates` | `const double *` | 1/time | Loss rates, one per jump matrix. | Finite, not negative. |
| `rates_len` | `size_t` | count | Entry count of `rates`. | At least the size that the function needs. |
| `t` | `double` | time | Time. Same unit as 1/energy. | Finite numbers. |
| `out` | `RmLindbladComplex *` | as result | Result storage. Written only on success. | Not NULL. |
| `out_len` | `size_t` | count | Entry count of `out`. | At least the size that the function needs. |
| `work` | `RmLindbladComplex *` | scratch | Scratch storage. Its content is not a result. | Not NULL. |
| `work_len` | `size_t` | count | Entry count of `work`. | At least the size that the function needs. |
| `detail` | `RmLindbladErrorDetail *` | none | Optional error detail. NULL discards it. | May be NULL. |

**Result:** The matrix exp(S t) of the Liouvillian S. The return value is an `int32_t` status code. `0` means success. The output buffers change only on success.

**Errors:** The call returns a non-zero code when it fails. Read the kind with `rm_lindblad_error_kind(code)`. It fails when: `t` is not finite; a slice is too short; the result overflows. Kind 3 (`RM_LINDBLAD_NULL_POINTER`) means that a required pointer is `NULL`. To fix an error, correct the input that the code position names. See the table in [Errors](#errors).

**Example:** Save this as `propagator.c`. Build it as shown in [Install](#install).

```c
#include "ricemath_lindblad.h"
#include <stdio.h>

int main(void)
{
    RmLindbladErrorDetail detail;
    const RmLindbladComplex h[4] = {{0, 0}, {0, 0}, {0, 0}, {1, 0}};
    const RmLindbladComplex jumps[4] = {{0, 0}, {1, 0}, {0, 0}, {0, 0}};
    const double rates[1] = {0.5};
    RmLindbladComplex out[16];
    RmLindbladComplex work[256];
    int32_t code = rm_lindblad_propagator(2, h, 4, jumps, 4, rates, 1, 1.0, out, 16, work, 256, &detail);

    if (code != RM_LINDBLAD_OK) {
        printf("error: code = %d, reason = %s\n", (int)code, detail.reason);
        return 1;
    }
    for (size_t i = 0; i < 16; i++) printf("out[%zu] = (%.6g, %.6g)\n", i, out[i].re, out[i].im);
    return 0;
}
```

Output:

```text
out[0] = (1, 0)
out[1] = (0, 0)
out[2] = (0, 0)
out[3] = (0.393469, 0)
out[4] = (0, 0)
out[5] = (0.420788, 0.655338)
out[6] = (0, 0)
out[7] = (0, 0)
out[8] = (0, 0)
out[9] = (0, 0)
out[10] = (0.420788, -0.655338)
out[11] = (0, 0)
out[12] = (0, 0)
out[13] = (0, 0)
out[14] = (0, 0)
out[15] = (0.606531, 0)
```

**Method:** It takes the matrix exponential of the Liouvillian times t.

### `two_time_correlation`

**In plain words:** Tells you how a measurement now relates to a measurement after a delay. Use it for spectra and decay times.

**Call:** the `double` form is `rm_lindblad_two_time_correlation`. The `float` form is `rm_lindblad_two_time_correlation_f32`. It has the same arguments with `float` and `RmLindbladComplex_f32`. The call returns `0` on success. Pass `NULL` as `detail` to drop the error detail.

```c
int32_t rm_lindblad_two_time_correlation(size_t d, const RmLindbladComplex * h, size_t h_len, const RmLindbladComplex * jumps, size_t jumps_len, const double * rates, size_t rates_len, const RmLindbladComplex * a, size_t a_len, const RmLindbladComplex * b, size_t b_len, const RmLindbladComplex * rho, size_t rho_len, double tau, RmLindbladComplex * work, size_t work_len, RmLindbladComplex * out, RmLindbladErrorDetail * detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `size_t` | count | Matrix size. The state has d rows and d columns. | 1 to 16. |
| `h` | `const RmLindbladComplex *` | energy | Energy matrix (Hamiltonian), d*d entries, row by row. | Not NULL. |
| `h_len` | `size_t` | count | Entry count of `h`. | At least the size that the function needs. |
| `jumps` | `const RmLindbladComplex *` | rate-free | Loss matrices, one d*d block after the other. | Not NULL. |
| `jumps_len` | `size_t` | count | Entry count of `jumps`. | At least the size that the function needs. |
| `rates` | `const double *` | 1/time | Loss rates, one per jump matrix. | Finite, not negative. |
| `rates_len` | `size_t` | count | Entry count of `rates`. | At least the size that the function needs. |
| `a` | `const RmLindbladComplex *` | any | Matrix, d*d entries, row by row. | Not NULL. |
| `a_len` | `size_t` | count | Entry count of `a`. | At least the size that the function needs. |
| `b` | `const RmLindbladComplex *` | any | Second matrix, d*d entries. | Not NULL. |
| `b_len` | `size_t` | count | Entry count of `b`. | At least the size that the function needs. |
| `rho` | `const RmLindbladComplex *` | none | State (density matrix), d*d entries, row by row. | Not NULL. |
| `rho_len` | `size_t` | count | Entry count of `rho`. | At least the size that the function needs. |
| `tau` | `double` | time | Delay between the two times. | Finite numbers. |
| `work` | `RmLindbladComplex *` | scratch | Scratch storage. Its content is not a result. | Not NULL. |
| `work_len` | `size_t` | count | Entry count of `work`. | At least the size that the function needs. |
| `out` | `RmLindbladComplex *` | as result | Result storage. Written only on success. | Not NULL. |
| `detail` | `RmLindbladErrorDetail *` | none | Optional error detail. NULL discards it. | May be NULL. |

**Result:** One complex number, C(tau). The return value is an `int32_t` status code. `0` means success. The output buffers change only on success.

**Errors:** The call returns a non-zero code when it fails. Read the kind with `rm_lindblad_error_kind(code)`. It fails when: an input is not finite; `tau` is negative; `work` is too short; the exponential overflows. Kind 3 (`RM_LINDBLAD_NULL_POINTER`) means that a required pointer is `NULL`. To fix an error, correct the input that the code position names. See the table in [Errors](#errors).

**Example:** Save this as `two_time_correlation.c`. Build it as shown in [Install](#install).

```c
#include "ricemath_lindblad.h"
#include <stdio.h>

int main(void)
{
    RmLindbladErrorDetail detail;
    const RmLindbladComplex h[4] = {{0, 0}, {0, 0}, {0, 0}, {1, 0}};
    const RmLindbladComplex jumps[4] = {{0, 0}, {1, 0}, {0, 0}, {0, 0}};
    const double rates[1] = {0.5};
    const RmLindbladComplex a[4] = {{0, 0}, {0, 0}, {1, 0}, {0, 0}};
    const RmLindbladComplex b[4] = {{0, 0}, {1, 0}, {0, 0}, {0, 0}};
    const RmLindbladComplex rho[4] = {{0.25, 0}, {0, 0}, {0, 0}, {0.75, 0}};
    RmLindbladComplex work[512];
    RmLindbladComplex out[1];
    int32_t code = rm_lindblad_two_time_correlation(2, h, 4, jumps, 4, rates, 1, a, 4, b, 4, rho, 4, 0.5, work, 512, out, &detail);

    if (code != RM_LINDBLAD_OK) {
        printf("error: code = %d, reason = %s\n", (int)code, detail.reason);
        return 1;
    }
    for (size_t i = 0; i < 1; i++) printf("out[%zu] = (%.6g, %.6g)\n", i, out[i].re, out[i].im);
    return 0;
}
```

Output:

```text
out[0] = (0.580848, 0.317319)
```

**Method:** It uses the quantum regression rule with the propagator.

### `bloch_state`

**In plain words:** Turns three ball coordinates into a qubit state. It is the reverse of `bloch_vector`.

**Call:** the `double` form is `rm_lindblad_bloch_state`. The `float` form is `rm_lindblad_bloch_state_f32`. It has the same arguments with `float` and `RmLindbladComplex_f32`. The call returns `0` on success. Pass `NULL` as `detail` to drop the error detail.

```c
int32_t rm_lindblad_bloch_state(double x, double y, double z, RmLindbladComplex * out, size_t out_len, RmLindbladErrorDetail * detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` | none | Bloch x. | Finite numbers. |
| `y` | `double` | none | Bloch y. | Finite numbers. |
| `z` | `double` | none | Bloch z. | Finite numbers. |
| `out` | `RmLindbladComplex *` | as result | Result storage. Written only on success. | Not NULL. |
| `out_len` | `size_t` | count | Entry count of `out`. | At least the size that the function needs. |
| `detail` | `RmLindbladErrorDetail *` | none | Optional error detail. NULL discards it. | May be NULL. |

**Result:** `out` holds the state. The return value is an `int32_t` status code. `0` means success. The output buffers change only on success.

**Errors:** The call returns a non-zero code when it fails. Read the kind with `rm_lindblad_error_kind(code)`. It fails when: a coordinate is not finite, or `out` is too short. Kind 3 (`RM_LINDBLAD_NULL_POINTER`) means that a required pointer is `NULL`. To fix an error, correct the input that the code position names. See the table in [Errors](#errors).

**Example:** Save this as `bloch_state.c`. Build it as shown in [Install](#install).

```c
#include "ricemath_lindblad.h"
#include <stdio.h>

int main(void)
{
    RmLindbladErrorDetail detail;
    RmLindbladComplex out[4];
    int32_t code = rm_lindblad_bloch_state(0.0, 0.6, 0.8, out, 4, &detail);

    if (code != RM_LINDBLAD_OK) {
        printf("error: code = %d, reason = %s\n", (int)code, detail.reason);
        return 1;
    }
    for (size_t i = 0; i < 4; i++) printf("out[%zu] = (%.6g, %.6g)\n", i, out[i].re, out[i].im);
    return 0;
}
```

Output:

```text
out[0] = (0.1, 0)
out[1] = (0, -0.3)
out[2] = (0, 0.3)
out[3] = (0.9, 0)
```

**Method:** It puts (1-z)/2 and (1+z)/2 on the diagonal and (x + i y)/2 below it.

### `bloch_vector`

**In plain words:** Turns a qubit state into three coordinates on a ball. Use it to draw the state.

**Call:** the `double` form is `rm_lindblad_bloch_vector`. The `float` form is `rm_lindblad_bloch_vector_f32`. It has the same arguments with `float` and `RmLindbladComplex_f32`. The call returns `0` on success. Pass `NULL` as `detail` to drop the error detail.

```c
int32_t rm_lindblad_bloch_vector(const RmLindbladComplex * rho, size_t rho_len, double * out, size_t out_len, RmLindbladErrorDetail * detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rho` | `const RmLindbladComplex *` | none | State (density matrix), d*d entries, row by row. | Not NULL. |
| `rho_len` | `size_t` | count | Entry count of `rho`. | At least the size that the function needs. |
| `out` | `double *` | as result | Result storage. Written only on success. | Not NULL. |
| `out_len` | `size_t` | count | Entry count of `out`. | At least the size that the function needs. |
| `detail` | `RmLindbladErrorDetail *` | none | Optional error detail. NULL discards it. | May be NULL. |

**Result:** `out` holds x, y and z. The return value is an `int32_t` status code. `0` means success. The output buffers change only on success.

**Errors:** The call returns a non-zero code when it fails. Read the kind with `rm_lindblad_error_kind(code)`. It fails when: `rho` is not Hermitian or not finite, or `out` is too short. Kind 3 (`RM_LINDBLAD_NULL_POINTER`) means that a required pointer is `NULL`. To fix an error, correct the input that the code position names. See the table in [Errors](#errors).

**Example:** Save this as `bloch_vector.c`. Build it as shown in [Install](#install).

```c
#include "ricemath_lindblad.h"
#include <stdio.h>

int main(void)
{
    RmLindbladErrorDetail detail;
    const RmLindbladComplex rho[4] = {{0.25, 0}, {0, 0}, {0, 0}, {0.75, 0}};
    double out[3];
    int32_t code = rm_lindblad_bloch_vector(rho, 4, out, 3, &detail);

    if (code != RM_LINDBLAD_OK) {
        printf("error: code = %d, reason = %s\n", (int)code, detail.reason);
        return 1;
    }
    for (size_t i = 0; i < 3; i++) printf("out[%zu] = %.6g\n", i, out[i]);
    return 0;
}
```

Output:

```text
out[0] = 0
out[1] = 0
out[2] = 0.5
```

**Method:** It takes x = 2 Re r10, y = 2 Im r10 and z = r11 - r00.

### `driven_qubit_steady_state`

**In plain words:** Tells you the state that a qubit reaches under a steady drive with loss.

**Call:** the `double` form is `rm_lindblad_driven_qubit_steady_state`. The `float` form is `rm_lindblad_driven_qubit_steady_state_f32`. It has the same arguments with `float` and `RmLindbladComplex_f32`. The call returns `0` on success. Pass `NULL` as `detail` to drop the error detail.

```c
int32_t rm_lindblad_driven_qubit_steady_state(double omega_rabi, double detuning, double gamma1, double gamma_phi, RmLindbladComplex * out, size_t out_len, RmLindbladErrorDetail * detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `omega_rabi` | `double` | angular frequency | Rabi frequency. | Finite numbers. |
| `detuning` | `double` | angular frequency | Detuning. | Finite numbers. |
| `gamma1` | `double` | 1/time | Decay rate. | Finite numbers. |
| `gamma_phi` | `double` | 1/time | Dephasing rate. | Finite numbers. |
| `out` | `RmLindbladComplex *` | as result | Result storage. Written only on success. | Not NULL. |
| `out_len` | `size_t` | count | Entry count of `out`. | At least the size that the function needs. |
| `detail` | `RmLindbladErrorDetail *` | none | Optional error detail. NULL discards it. | May be NULL. |

**Result:** `out` holds the steady state. The return value is an `int32_t` status code. `0` means success. The output buffers change only on success.

**Errors:** The call returns a non-zero code when it fails. Read the kind with `rm_lindblad_error_kind(code)`. It fails when: `gamma1` is 0 or negative; `gamma_phi` is negative; an input is not finite; `out` is too short. Kind 3 (`RM_LINDBLAD_NULL_POINTER`) means that a required pointer is `NULL`. To fix an error, correct the input that the code position names. See the table in [Errors](#errors).

**Example:** Save this as `driven_qubit_steady_state.c`. Build it as shown in [Install](#install).

```c
#include "ricemath_lindblad.h"
#include <stdio.h>

int main(void)
{
    RmLindbladErrorDetail detail;
    RmLindbladComplex out[4];
    int32_t code = rm_lindblad_driven_qubit_steady_state(1.0, 0.5, 0.5, 0.1, out, 4, &detail);

    if (code != RM_LINDBLAD_OK) {
        printf("error: code = %d, reason = %s\n", (int)code, detail.reason);
        return 1;
    }
    for (size_t i = 0; i < 4; i++) printf("out[%zu] = (%.6g, %.6g)\n", i, out[i].re, out[i].im);
    return 0;
}
```

Output:

```text
out[0] = (0.67366, 0)
out[1] = (-0.2331, 0.16317)
out[2] = (-0.2331, -0.16317)
out[3] = (0.32634, 0)
```

**Method:** It uses the closed solution of the optical Bloch equations.

### `qubit_relaxation`

**In plain words:** Tells you how a free qubit decays and loses its phase over time.

**Call:** the `double` form is `rm_lindblad_qubit_relaxation`. The `float` form is `rm_lindblad_qubit_relaxation_f32`. It has the same arguments with `float` and `RmLindbladComplex_f32`. The call returns `0` on success. Pass `NULL` as `detail` to drop the error detail.

```c
int32_t rm_lindblad_qubit_relaxation(double gamma1, double gamma_phi, double omega, const RmLindbladComplex * rho0, size_t rho0_len, double t, RmLindbladComplex * out, size_t out_len, RmLindbladErrorDetail * detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gamma1` | `double` | 1/time | Decay rate. | Finite numbers. |
| `gamma_phi` | `double` | 1/time | Dephasing rate. | Finite numbers. |
| `omega` | `double` | angular frequency | Drive or level frequency. | Finite numbers. |
| `rho0` | `const RmLindbladComplex *` | none | Start state, d*d entries, row by row, or the qubit start state. | Not NULL. |
| `rho0_len` | `size_t` | count | Entry count of `rho0`. | At least the size that the function needs. |
| `t` | `double` | time | Time. Same unit as 1/energy. | Finite numbers. |
| `out` | `RmLindbladComplex *` | as result | Result storage. Written only on success. | Not NULL. |
| `out_len` | `size_t` | count | Entry count of `out`. | At least the size that the function needs. |
| `detail` | `RmLindbladErrorDetail *` | none | Optional error detail. NULL discards it. | May be NULL. |

**Result:** `out` holds the state at time t. The return value is an `int32_t` status code. `0` means success. The output buffers change only on success.

**Errors:** The call returns a non-zero code when it fails. Read the kind with `rm_lindblad_error_kind(code)`. It fails when: a rate is negative, `omega` or `t` is not finite or negative, `rho0` is not Hermitian, or `out` is too short. Kind 3 (`RM_LINDBLAD_NULL_POINTER`) means that a required pointer is `NULL`. To fix an error, correct the input that the code position names. See the table in [Errors](#errors).

**Example:** Save this as `qubit_relaxation.c`. Build it as shown in [Install](#install).

```c
#include "ricemath_lindblad.h"
#include <stdio.h>

int main(void)
{
    RmLindbladErrorDetail detail;
    const RmLindbladComplex rho0[4] = {{0.25, 0}, {0, 0}, {0, 0}, {0.75, 0}};
    RmLindbladComplex out[4];
    int32_t code = rm_lindblad_qubit_relaxation(0.5, 0.1, 1.0, rho0, 4, 1.0, out, 4, &detail);

    if (code != RM_LINDBLAD_OK) {
        printf("error: code = %d, reason = %s\n", (int)code, detail.reason);
        return 1;
    }
    for (size_t i = 0; i < 4; i++) printf("out[%zu] = (%.6g, %.6g)\n", i, out[i].re, out[i].im);
    return 0;
}
```

Output:

```text
out[0] = (0.545102, 0)
out[1] = (0, -0)
out[2] = (0, 0)
out[3] = (0.454898, 0)
```

**Method:** It uses the closed formulas with exp(-gamma1 t) and exp(-gamma2 t).

### `qubit_thermal_relaxation`

**In plain words:** Tells you how a qubit in a warm bath moves to heat balance.

**Call:** the `double` form is `rm_lindblad_qubit_thermal_relaxation`. The `float` form is `rm_lindblad_qubit_thermal_relaxation_f32`. It has the same arguments with `float` and `RmLindbladComplex_f32`. The call returns `0` on success. Pass `NULL` as `detail` to drop the error detail.

```c
int32_t rm_lindblad_qubit_thermal_relaxation(double gamma1, double nbar, double gamma_phi, double omega, const RmLindbladComplex * rho0, size_t rho0_len, double t, RmLindbladComplex * out, size_t out_len, RmLindbladErrorDetail * detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gamma1` | `double` | 1/time | Decay rate. | Finite numbers. |
| `nbar` | `double` | count | Mean number of quanta. | Finite numbers. |
| `gamma_phi` | `double` | 1/time | Dephasing rate. | Finite numbers. |
| `omega` | `double` | angular frequency | Drive or level frequency. | Finite numbers. |
| `rho0` | `const RmLindbladComplex *` | none | Start state, d*d entries, row by row, or the qubit start state. | Not NULL. |
| `rho0_len` | `size_t` | count | Entry count of `rho0`. | At least the size that the function needs. |
| `t` | `double` | time | Time. Same unit as 1/energy. | Finite numbers. |
| `out` | `RmLindbladComplex *` | as result | Result storage. Written only on success. | Not NULL. |
| `out_len` | `size_t` | count | Entry count of `out`. | At least the size that the function needs. |
| `detail` | `RmLindbladErrorDetail *` | none | Optional error detail. NULL discards it. | May be NULL. |

**Result:** `out` holds the state at time t. The return value is an `int32_t` status code. `0` means success. The output buffers change only on success.

**Errors:** The call returns a non-zero code when it fails. Read the kind with `rm_lindblad_error_kind(code)`. It fails when: a rate or `nbar` is negative; `omega` or `t` is not finite; `rho0` is not Hermitian; `out` is too short; a result is not finite. Kind 3 (`RM_LINDBLAD_NULL_POINTER`) means that a required pointer is `NULL`. To fix an error, correct the input that the code position names. See the table in [Errors](#errors).

**Example:** Save this as `qubit_thermal_relaxation.c`. Build it as shown in [Install](#install).

```c
#include "ricemath_lindblad.h"
#include <stdio.h>

int main(void)
{
    RmLindbladErrorDetail detail;
    const RmLindbladComplex rho0[4] = {{0.25, 0}, {0, 0}, {0, 0}, {0.75, 0}};
    RmLindbladComplex out[4];
    int32_t code = rm_lindblad_qubit_thermal_relaxation(0.5, 0.2, 0.1, 1.0, rho0, 4, 1.0, out, 4, &detail);

    if (code != RM_LINDBLAD_OK) {
        printf("error: code = %d, reason = %s\n", (int)code, detail.reason);
        return 1;
    }
    for (size_t i = 0; i < 4; i++) printf("out[%zu] = (%.6g, %.6g)\n", i, out[i].re, out[i].im);
    return 0;
}
```

Output:

```text
out[0] = (0.555645, 0)
out[1] = (0, -0)
out[2] = (0, 0)
out[3] = (0.444355, 0)
```

**Method:** It uses the closed formulas with the total rate gamma1 (2 nbar + 1).

### `evolve_rk4`

**In plain words:** Gives the state after a time t, by a fixed number of equal steps. Use it when you want a fast, simple answer and know the step size is small enough.

**Call:** the `double` form is `rm_lindblad_evolve_rk4`. The `float` form is `rm_lindblad_evolve_rk4_f32`. It has the same arguments with `float` and `RmLindbladComplex_f32`. The call returns `0` on success. Pass `NULL` as `detail` to drop the error detail.

```c
int32_t rm_lindblad_evolve_rk4(size_t d, const RmLindbladComplex * h, size_t h_len, const RmLindbladComplex * jumps, size_t jumps_len, const double * rates, size_t rates_len, const RmLindbladComplex * rho0, size_t rho0_len, double t, size_t steps, RmLindbladComplex * out, size_t out_len, RmLindbladComplex * work, size_t work_len, RmLindbladErrorDetail * detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `size_t` | count | Matrix size. The state has d rows and d columns. | 1 to 16. |
| `h` | `const RmLindbladComplex *` | energy | Energy matrix (Hamiltonian), d*d entries, row by row. | Not NULL. |
| `h_len` | `size_t` | count | Entry count of `h`. | At least the size that the function needs. |
| `jumps` | `const RmLindbladComplex *` | rate-free | Loss matrices, one d*d block after the other. | Not NULL. |
| `jumps_len` | `size_t` | count | Entry count of `jumps`. | At least the size that the function needs. |
| `rates` | `const double *` | 1/time | Loss rates, one per jump matrix. | Finite, not negative. |
| `rates_len` | `size_t` | count | Entry count of `rates`. | At least the size that the function needs. |
| `rho0` | `const RmLindbladComplex *` | none | Start state, d*d entries, row by row, or the qubit start state. | Not NULL. |
| `rho0_len` | `size_t` | count | Entry count of `rho0`. | At least the size that the function needs. |
| `t` | `double` | time | Time. Same unit as 1/energy. | Finite numbers. |
| `steps` | `size_t` | count | Number of Runge-Kutta steps, or the accepted step count output. | Finite numbers. |
| `out` | `RmLindbladComplex *` | as result | Result storage. Written only on success. | Not NULL. |
| `out_len` | `size_t` | count | Entry count of `out`. | At least the size that the function needs. |
| `work` | `RmLindbladComplex *` | scratch | Scratch storage. Its content is not a result. | Not NULL. |
| `work_len` | `size_t` | count | Entry count of `work`. | At least the size that the function needs. |
| `detail` | `RmLindbladErrorDetail *` | none | Optional error detail. NULL discards it. | May be NULL. |

**Result:** `out` holds the state at time t. The return value is an `int32_t` status code. `0` means success. The output buffers change only on success.

**Errors:** The call returns a non-zero code when it fails. Read the kind with `rm_lindblad_error_kind(code)`. It fails when: `rho0` or `t` is not finite; `steps` is 0 or above 1048576; a slice is too short. Kind 3 (`RM_LINDBLAD_NULL_POINTER`) means that a required pointer is `NULL`. To fix an error, correct the input that the code position names. See the table in [Errors](#errors).

**Example:** Save this as `evolve_rk4.c`. Build it as shown in [Install](#install).

```c
#include "ricemath_lindblad.h"
#include <stdio.h>

int main(void)
{
    RmLindbladErrorDetail detail;
    const RmLindbladComplex h[4] = {{0, 0}, {0, 0}, {0, 0}, {1, 0}};
    const RmLindbladComplex jumps[4] = {{0, 0}, {1, 0}, {0, 0}, {0, 0}};
    const double rates[1] = {0.5};
    const RmLindbladComplex rho0[4] = {{0.25, 0}, {0, 0}, {0, 0}, {0.75, 0}};
    RmLindbladComplex out[4];
    RmLindbladComplex work[256];
    int32_t code = rm_lindblad_evolve_rk4(2, h, 4, jumps, 4, rates, 1, rho0, 4, 1.0, 100, out, 4, work, 256, &detail);

    if (code != RM_LINDBLAD_OK) {
        printf("error: code = %d, reason = %s\n", (int)code, detail.reason);
        return 1;
    }
    for (size_t i = 0; i < 4; i++) printf("out[%zu] = (%.6g, %.6g)\n", i, out[i].re, out[i].im);
    return 0;
}
```

Output:

```text
out[0] = (0.545102, 0)
out[1] = (0, 0)
out[2] = (0, 0)
out[3] = (0.454898, 0)
```

**Method:** It uses the classical fourth-order Runge-Kutta method.

### `evolve_rk4_driven`

**In plain words:** Does the same as `evolve_rk4`, but the energy changes with a cosine drive. Use it for a system under a periodic field.

**Call:** the `double` form is `rm_lindblad_evolve_rk4_driven`. The `float` form is `rm_lindblad_evolve_rk4_driven_f32`. It has the same arguments with `float` and `RmLindbladComplex_f32`. The call returns `0` on success. Pass `NULL` as `detail` to drop the error detail.

```c
int32_t rm_lindblad_evolve_rk4_driven(size_t d, const RmLindbladComplex * h, size_t h_len, const RmLindbladComplex * jumps, size_t jumps_len, const double * rates, size_t rates_len, const RmLindbladComplex * h1, size_t h1_len, double omega, const RmLindbladComplex * rho0, size_t rho0_len, double t, size_t steps, RmLindbladComplex * out, size_t out_len, RmLindbladComplex * work, size_t work_len, RmLindbladErrorDetail * detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `size_t` | count | Matrix size. The state has d rows and d columns. | 1 to 16. |
| `h` | `const RmLindbladComplex *` | energy | Energy matrix (Hamiltonian), d*d entries, row by row. | Not NULL. |
| `h_len` | `size_t` | count | Entry count of `h`. | At least the size that the function needs. |
| `jumps` | `const RmLindbladComplex *` | rate-free | Loss matrices, one d*d block after the other. | Not NULL. |
| `jumps_len` | `size_t` | count | Entry count of `jumps`. | At least the size that the function needs. |
| `rates` | `const double *` | 1/time | Loss rates, one per jump matrix. | Finite, not negative. |
| `rates_len` | `size_t` | count | Entry count of `rates`. | At least the size that the function needs. |
| `h1` | `const RmLindbladComplex *` | energy | Drive matrix, d*d entries. | Not NULL. |
| `h1_len` | `size_t` | count | Entry count of `h1`. | At least the size that the function needs. |
| `omega` | `double` | angular frequency | Drive or level frequency. | Finite numbers. |
| `rho0` | `const RmLindbladComplex *` | none | Start state, d*d entries, row by row, or the qubit start state. | Not NULL. |
| `rho0_len` | `size_t` | count | Entry count of `rho0`. | At least the size that the function needs. |
| `t` | `double` | time | Time. Same unit as 1/energy. | Finite numbers. |
| `steps` | `size_t` | count | Number of Runge-Kutta steps, or the accepted step count output. | Finite numbers. |
| `out` | `RmLindbladComplex *` | as result | Result storage. Written only on success. | Not NULL. |
| `out_len` | `size_t` | count | Entry count of `out`. | At least the size that the function needs. |
| `work` | `RmLindbladComplex *` | scratch | Scratch storage. Its content is not a result. | Not NULL. |
| `work_len` | `size_t` | count | Entry count of `work`. | At least the size that the function needs. |
| `detail` | `RmLindbladErrorDetail *` | none | Optional error detail. NULL discards it. | May be NULL. |

**Result:** `out` holds the state at time t. The return value is an `int32_t` status code. `0` means success. The output buffers change only on success.

**Errors:** The call returns a non-zero code when it fails. Read the kind with `rm_lindblad_error_kind(code)`. It fails when: `h1` is not Hermitian; `omega`, `rho0` or `t` is not finite; `steps` is out of range; a slice is too short. Kind 3 (`RM_LINDBLAD_NULL_POINTER`) means that a required pointer is `NULL`. To fix an error, correct the input that the code position names. See the table in [Errors](#errors).

**Example:** Save this as `evolve_rk4_driven.c`. Build it as shown in [Install](#install).

```c
#include "ricemath_lindblad.h"
#include <stdio.h>

int main(void)
{
    RmLindbladErrorDetail detail;
    const RmLindbladComplex h[4] = {{0, 0}, {0, 0}, {0, 0}, {1, 0}};
    const RmLindbladComplex jumps[4] = {{0, 0}, {1, 0}, {0, 0}, {0, 0}};
    const double rates[1] = {0.5};
    const RmLindbladComplex h1[4] = {{0, 0}, {0.1, 0}, {0.1, 0}, {0, 0}};
    const RmLindbladComplex rho0[4] = {{0.25, 0}, {0, 0}, {0, 0}, {0.75, 0}};
    RmLindbladComplex out[4];
    RmLindbladComplex work[256];
    int32_t code = rm_lindblad_evolve_rk4_driven(2, h, 4, jumps, 4, rates, 1, h1, 4, 2.0, rho0, 4, 1.0, 100, out, 4, work, 256, &detail);

    if (code != RM_LINDBLAD_OK) {
        printf("error: code = %d, reason = %s\n", (int)code, detail.reason);
        return 1;
    }
    for (size_t i = 0; i < 4; i++) printf("out[%zu] = (%.6g, %.6g)\n", i, out[i].re, out[i].im);
    return 0;
}
```

Output:

```text
out[0] = (0.54564, 0)
out[1] = (0.00875978, -0.00904366)
out[2] = (0.00875978, 0.00904366)
out[3] = (0.45436, 0)
```

**Method:** It uses the fourth-order Runge-Kutta method with the energy H + cos(omega s) H1.

### `steady_state`

**In plain words:** Tells you the state that the system reaches after a long time. Use it to see the end point without a time loop.

**Call:** the `double` form is `rm_lindblad_steady_state`. The `float` form is `rm_lindblad_steady_state_f32`. It has the same arguments with `float` and `RmLindbladComplex_f32`. The call returns `0` on success. Pass `NULL` as `detail` to drop the error detail.

```c
int32_t rm_lindblad_steady_state(size_t d, const RmLindbladComplex * h, size_t h_len, const RmLindbladComplex * jumps, size_t jumps_len, const double * rates, size_t rates_len, RmLindbladComplex * out, size_t out_len, RmLindbladComplex * work, size_t work_len, RmLindbladErrorDetail * detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `size_t` | count | Matrix size. The state has d rows and d columns. | 1 to 16. |
| `h` | `const RmLindbladComplex *` | energy | Energy matrix (Hamiltonian), d*d entries, row by row. | Not NULL. |
| `h_len` | `size_t` | count | Entry count of `h`. | At least the size that the function needs. |
| `jumps` | `const RmLindbladComplex *` | rate-free | Loss matrices, one d*d block after the other. | Not NULL. |
| `jumps_len` | `size_t` | count | Entry count of `jumps`. | At least the size that the function needs. |
| `rates` | `const double *` | 1/time | Loss rates, one per jump matrix. | Finite, not negative. |
| `rates_len` | `size_t` | count | Entry count of `rates`. | At least the size that the function needs. |
| `out` | `RmLindbladComplex *` | as result | Result storage. Written only on success. | Not NULL. |
| `out_len` | `size_t` | count | Entry count of `out`. | At least the size that the function needs. |
| `work` | `RmLindbladComplex *` | scratch | Scratch storage. Its content is not a result. | Not NULL. |
| `work_len` | `size_t` | count | Entry count of `work`. | At least the size that the function needs. |
| `detail` | `RmLindbladErrorDetail *` | none | Optional error detail. NULL discards it. | May be NULL. |

**Result:** `out` holds the steady state, with trace 1. The return value is an `int32_t` status code. `0` means success. The output buffers change only on success.

**Errors:** The call returns a non-zero code when it fails. Read the kind with `rm_lindblad_error_kind(code)`. It fails when: a slice is too short, or the steady state is not unique (for example a model with no loss). Kind 3 (`RM_LINDBLAD_NULL_POINTER`) means that a required pointer is `NULL`. To fix an error, correct the input that the code position names. See the table in [Errors](#errors).

**Example:** Save this as `steady_state.c`. Build it as shown in [Install](#install).

```c
#include "ricemath_lindblad.h"
#include <stdio.h>

int main(void)
{
    RmLindbladErrorDetail detail;
    const RmLindbladComplex h[4] = {{0, 0}, {0, 0}, {0, 0}, {1, 0}};
    const RmLindbladComplex jumps[4] = {{0, 0}, {1, 0}, {0, 0}, {0, 0}};
    const double rates[1] = {0.5};
    RmLindbladComplex out[4];
    RmLindbladComplex work[256];
    int32_t code = rm_lindblad_steady_state(2, h, 4, jumps, 4, rates, 1, out, 4, work, 256, &detail);

    if (code != RM_LINDBLAD_OK) {
        printf("error: code = %d, reason = %s\n", (int)code, detail.reason);
        return 1;
    }
    for (size_t i = 0; i < 4; i++) printf("out[%zu] = (%.6g, %.6g)\n", i, out[i].re, out[i].im);
    return 0;
}
```

Output:

```text
out[0] = (1, 0)
out[1] = (0, -0)
out[2] = (-0, -0)
out[3] = (-0, -0)
```

**Method:** It solves the Liouvillian equation with the trace row by Gaussian elimination.

### `jump_trajectory`

**In plain words:** Follows one random history of the system up to time t. You give the random numbers.

**Call:** the `double` form is `rm_lindblad_jump_trajectory`. The `float` form is `rm_lindblad_jump_trajectory_f32`. It has the same arguments with `float` and `RmLindbladComplex_f32`. The call returns `0` on success. Pass `NULL` as `detail` to drop the error detail.

```c
int32_t rm_lindblad_jump_trajectory(size_t d, const RmLindbladComplex * h, size_t h_len, const RmLindbladComplex * jumps, size_t jumps_len, const double * rates, size_t rates_len, const RmLindbladComplex * psi0, size_t psi0_len, double t, const double * uniforms, size_t uniforms_len, RmLindbladComplex * out, size_t out_len, RmLindbladComplex * work, size_t work_len, size_t * count, RmLindbladErrorDetail * detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `size_t` | count | Matrix size. The state has d rows and d columns. | 1 to 16. |
| `h` | `const RmLindbladComplex *` | energy | Energy matrix (Hamiltonian), d*d entries, row by row. | Not NULL. |
| `h_len` | `size_t` | count | Entry count of `h`. | At least the size that the function needs. |
| `jumps` | `const RmLindbladComplex *` | rate-free | Loss matrices, one d*d block after the other. | Not NULL. |
| `jumps_len` | `size_t` | count | Entry count of `jumps`. | At least the size that the function needs. |
| `rates` | `const double *` | 1/time | Loss rates, one per jump matrix. | Finite, not negative. |
| `rates_len` | `size_t` | count | Entry count of `rates`. | At least the size that the function needs. |
| `psi0` | `const RmLindbladComplex *` | none | Start ket, d entries. | Not NULL. |
| `psi0_len` | `size_t` | count | Entry count of `psi0`. | At least the size that the function needs. |
| `t` | `double` | time | Time. Same unit as 1/energy. | Finite numbers. |
| `uniforms` | `const double *` | none | Random numbers in [0, 1), supplied by you. | Not NULL. |
| `uniforms_len` | `size_t` | count | Entry count of `uniforms`. | At least the size that the function needs. |
| `out` | `RmLindbladComplex *` | as result | Result storage. Written only on success. | Not NULL. |
| `out_len` | `size_t` | count | Entry count of `out`. | At least the size that the function needs. |
| `work` | `RmLindbladComplex *` | scratch | Scratch storage. Its content is not a result. | Not NULL. |
| `work_len` | `size_t` | count | Entry count of `work`. | At least the size that the function needs. |
| `count` | `size_t *` | count | Output: number of jumps written. | Not NULL. |
| `detail` | `RmLindbladErrorDetail *` | none | Optional error detail. NULL discards it. | May be NULL. |

**Result:** `out` holds the vector at time t, with length 1. The function returns the number of jumps. The return value is an `int32_t` status code. `0` means success. The output buffers change only on success.

**Errors:** The call returns a non-zero code when it fails. Read the kind with `rm_lindblad_error_kind(code)`. It fails when: an input is not valid; a slice is too short; `psi0` is the zero vector; the random numbers run out; there are more than 4096 jumps. Kind 3 (`RM_LINDBLAD_NULL_POINTER`) means that a required pointer is `NULL`. To fix an error, correct the input that the code position names. See the table in [Errors](#errors).

**Example:** Save this as `jump_trajectory.c`. Build it as shown in [Install](#install).

```c
#include "ricemath_lindblad.h"
#include <stdio.h>

int main(void)
{
    RmLindbladErrorDetail detail;
    const RmLindbladComplex h[4] = {{0, 0}, {0, 0}, {0, 0}, {1, 0}};
    const RmLindbladComplex jumps[4] = {{0, 0}, {1, 0}, {0, 0}, {0, 0}};
    const double rates[1] = {0.5};
    const RmLindbladComplex psi0[2] = {{0, 0}, {1, 0}};
    const double uniforms[3] = {0.3, 0.6, 0.9};
    RmLindbladComplex out[8];
    RmLindbladComplex work[256];
    size_t count;
    int32_t code = rm_lindblad_jump_trajectory(2, h, 4, jumps, 4, rates, 1, psi0, 2, 1.0, uniforms, 3, out, 8, work, 256, &count, &detail);

    if (code != RM_LINDBLAD_OK) {
        printf("error: code = %d, reason = %s\n", (int)code, detail.reason);
        return 1;
    }
    printf("count = %zu\n", count);
    for (size_t i = 0; i < 2; i++) printf("out[%zu] = (%.6g, %.6g)\n", i, out[i].re, out[i].im);
    return 0;
}
```

Output:

```text
count = 0
out[0] = (0, 0)
out[1] = (0.540302, -0.841471)
```

**Method:** It finds each waiting time by bisection and picks the channel from the second random number.

### `no_jump_evolve`

**In plain words:** Tells you how a state evolves while no jump happens, and how likely that is.

**Call:** the `double` form is `rm_lindblad_no_jump_evolve`. The `float` form is `rm_lindblad_no_jump_evolve_f32`. It has the same arguments with `float` and `RmLindbladComplex_f32`. The call returns `0` on success. Pass `NULL` as `detail` to drop the error detail.

```c
int32_t rm_lindblad_no_jump_evolve(size_t d, const RmLindbladComplex * h, size_t h_len, const RmLindbladComplex * jumps, size_t jumps_len, const double * rates, size_t rates_len, const RmLindbladComplex * psi, size_t psi_len, double t, RmLindbladComplex * out, size_t out_len, RmLindbladComplex * work, size_t work_len, double * survival, RmLindbladErrorDetail * detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `size_t` | count | Matrix size. The state has d rows and d columns. | 1 to 16. |
| `h` | `const RmLindbladComplex *` | energy | Energy matrix (Hamiltonian), d*d entries, row by row. | Not NULL. |
| `h_len` | `size_t` | count | Entry count of `h`. | At least the size that the function needs. |
| `jumps` | `const RmLindbladComplex *` | rate-free | Loss matrices, one d*d block after the other. | Not NULL. |
| `jumps_len` | `size_t` | count | Entry count of `jumps`. | At least the size that the function needs. |
| `rates` | `const double *` | 1/time | Loss rates, one per jump matrix. | Finite, not negative. |
| `rates_len` | `size_t` | count | Entry count of `rates`. | At least the size that the function needs. |
| `psi` | `const RmLindbladComplex *` | none | Ket, d entries. | Not NULL. |
| `psi_len` | `size_t` | count | Entry count of `psi`. | At least the size that the function needs. |
| `t` | `double` | time | Time. Same unit as 1/energy. | Finite numbers. |
| `out` | `RmLindbladComplex *` | as result | Result storage. Written only on success. | Not NULL. |
| `out_len` | `size_t` | count | Entry count of `out`. | At least the size that the function needs. |
| `work` | `RmLindbladComplex *` | scratch | Scratch storage. Its content is not a result. | Not NULL. |
| `work_len` | `size_t` | count | Entry count of `work`. | At least the size that the function needs. |
| `survival` | `double *` | none | Output: chance of no jump. | Not NULL. |
| `detail` | `RmLindbladErrorDetail *` | none | Optional error detail. NULL discards it. | May be NULL. |

**Result:** `out` holds the vector, not scaled. The function returns its squared length: the chance of no jump up to time t. The return value is an `int32_t` status code. `0` means success. The output buffers change only on success.

**Errors:** The call returns a non-zero code when it fails. Read the kind with `rm_lindblad_error_kind(code)`. It fails when: `psi` or `t` is not finite; `t` is negative; a slice is too short. Kind 3 (`RM_LINDBLAD_NULL_POINTER`) means that a required pointer is `NULL`. To fix an error, correct the input that the code position names. See the table in [Errors](#errors).

**Example:** Save this as `no_jump_evolve.c`. Build it as shown in [Install](#install).

```c
#include "ricemath_lindblad.h"
#include <stdio.h>

int main(void)
{
    RmLindbladErrorDetail detail;
    const RmLindbladComplex h[4] = {{0, 0}, {0, 0}, {0, 0}, {1, 0}};
    const RmLindbladComplex jumps[4] = {{0, 0}, {1, 0}, {0, 0}, {0, 0}};
    const double rates[1] = {0.5};
    const RmLindbladComplex psi[2] = {{0, 0}, {1, 0}};
    RmLindbladComplex out[2];
    RmLindbladComplex work[256];
    double survival;
    int32_t code = rm_lindblad_no_jump_evolve(2, h, 4, jumps, 4, rates, 1, psi, 2, 1.0, out, 2, work, 256, &survival, &detail);

    if (code != RM_LINDBLAD_OK) {
        printf("error: code = %d, reason = %s\n", (int)code, detail.reason);
        return 1;
    }
    printf("survival = %.6g\n", survival);
    for (size_t i = 0; i < 2; i++) printf("out[%zu] = (%.6g, %.6g)\n", i, out[i].re, out[i].im);
    return 0;
}
```

Output:

```text
survival = 0.606531
out[0] = (0, 0)
out[1] = (0.420788, -0.655338)
```

**Method:** It applies exp(-i H_eff t) to the vector.

### `rm_lindblad_error_kind`

**In plain words:** Tells you the kind of an error code. Use it to find out why a call failed.

**Call:** `rm_lindblad_error_kind` has no `float` form and no `detail` argument.

```c
int32_t rm_lindblad_error_kind(int32_t code);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `code` | `int32_t` | none | Return code of a call. | Any value. |

**Result:** The low byte of `code`: 0 to 5, as in the table in Errors.

**Errors:** It never fails. The function reports no error.

**Example:** Save this as `rm_lindblad_error_kind.c`. Build it as shown in [Install](#install).

```c
#include "ricemath_lindblad.h"
#include <stdio.h>

int main(void)
{
    printf("kind = %d\n", (int)rm_lindblad_error_kind(257));
    return 0;
}
```

Output:

```text
kind = 1
```

**Method:** It takes the low byte of the code.

### `rm_lindblad_error_kind_name`

**In plain words:** Gives the name of an error kind as text. Use it in a message for a user.

**Call:** `rm_lindblad_error_kind_name` has no `float` form and no `detail` argument.

```c
const char * rm_lindblad_error_kind_name(int32_t code);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `code` | `int32_t` | none | Return code of a call. | Any value. |

**Result:** A text that ends with a zero byte. It lives for the whole program. Do not change it or free it. An unknown kind gives `unknown`.

**Errors:** It never fails. The function reports no error.

**Example:** Save this as `rm_lindblad_error_kind_name.c`. Build it as shown in [Install](#install).

```c
#include "ricemath_lindblad.h"
#include <stdio.h>

int main(void)
{
    printf("name = %s\n", rm_lindblad_error_kind_name(257));
    return 0;
}
```

Output:

```text
name = invalid_input
```

**Method:** It looks up the low byte of the code in a fixed list.

### `rm_lindblad_version`

**In plain words:** Gives the version of the library as text. Use it to check that the header and the library match.

**Call:** `rm_lindblad_version` has no `float` form and no `detail` argument.

```c
const char * rm_lindblad_version(void);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| (none) | `void` | none | The function takes no input. | - |

**Result:** A text that ends with a zero byte. It lives for the whole program. Do not change it or free it.

**Errors:** It never fails. The function reports no error.

**Example:** Save this as `rm_lindblad_version.c`. Build it as shown in [Install](#install).

```c
#include "ricemath_lindblad.h"
#include <stdio.h>

int main(void)
{
    printf("version = %s\n", rm_lindblad_version());
    return 0;
}
```

Output:

```text
version = 0.1.1
```

**Method:** It returns a fixed text from the build.

## Errors

A function returns `0` on success. A non-zero code means failure. The low byte of the code is the kind. Read it with `rm_lindblad_error_kind(code)`. Read its name with `rm_lindblad_error_kind_name(code)`.

| Kind | Constant | Name | Meaning |
|---:|---|---|---|
| 0 | `RM_LINDBLAD_OK` | `ok` | Success |
| 1 | `RM_LINDBLAD_INVALID_INPUT` | `invalid_input` | An input is outside its limits. Change the input. |
| 2 | `RM_LINDBLAD_NO_VALUE` | `no_value` | The library cannot give a value for this input. Change the input. |
| 3 | `RM_LINDBLAD_NULL_POINTER` | `null_pointer` | A required pointer is NULL. Give a valid pointer. |
| 4 | `RM_LINDBLAD_PANIC` | `panic` | An internal fault was caught. Report it. |
| 5 | `RM_LINDBLAD_UNKNOWN_ERROR` | `unknown_error` | An error of an unknown kind. Report it. |

The upper bits of the code hold the argument position plus one. Compute the zero-based position as `code / 256 - 1`. A result of -1 means that no position exists. For example, a bad first argument with kind 1 gives code 257.

Pass a pointer to a `RmLindbladErrorDetail` struct as the last argument to get more text. It has the fields `code`, `set`, `expected`, `found`, `index`, `expected_value`, `found_value`, `field` and `reason`. `field` and `reason` end with a zero byte. The flags `RM_LINDBLAD_DETAIL_EXPECTED` (1), `RM_LINDBLAD_DETAIL_FOUND` (2), `RM_LINDBLAD_DETAIL_INDEX` (4), `RM_LINDBLAD_DETAIL_EXPECTED_VALUE` (8) and `RM_LINDBLAD_DETAIL_FOUND_VALUE` (16) in `set` tell which number fields hold a value. Test a flag before you read its field.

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
[the C number-form table](c-number-forms.tsv).


The `double` form uses `double` and `RmLindbladComplex` (two `double` fields, `re` and `im`). The `float` form uses `float` and `RmLindbladComplex_f32`. These are structs, not C `_Complex` values. Sizes and counts use `size_t`. Matrices are stored row by row. A complex scalar is passed by value. The error detail always uses `double` for real values.

## Accuracy

The C layer adds no formulas and no rounding. A successful result has the same bits as the Rust result at the same precision. The `float` form has about 7 decimal digits. The `double` form has about 15 to 16 decimal digits. The examples above print 6 digits.

## Release notes

This page describes version 0.1.1 of the C library. Call `rm_lindblad_version()` to read the version of the library that you link.

## Help

Ask questions and report faults on the [project page](https://github.com/ricemath/ricemath-lindblad). Include the return code, the detail text and a short program that shows the problem.

## Technical notes

### Build and link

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

### Names, buffers and threads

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

### Return codes and error details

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

### Gate example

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

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-lindblad/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-lindblad/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
