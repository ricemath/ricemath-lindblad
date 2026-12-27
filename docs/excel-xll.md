# Excel XLL

The XLL is a native add-in for 64-bit Excel for Windows. It adds the `LINDBLAD.<ID>` functions to a sheet.

## Install

The XLL supports **64-bit Excel for Windows only**, using double precision over the static
C library. It is not published and is not signed. The add-in
is never code-signed. There is no signing step or certificate placeholder in the build.

Do these steps by hand on your computer, on Windows.

1. Copy `ricemath_lindblad.xll` to a trusted folder under your control.
2. Before adding a downloaded file, right-click it in Explorer, choose **Properties**, tick
   **Unblock**, then **Apply** and **OK**. If Unblock is absent, the file may have no download
   mark. The add-in is never code-signed.
3. In 64-bit Excel for Windows, choose **File > Options > Add-ins**. In **Manage**, select
   **Excel Add-ins**, choose **Go**, then **Browse** and select the copied XLL. Enable its checkbox.
4. Windows SmartScreen or Excel may warn about an unsigned add-in. Confirm the file's origin
   before allowing it. Organizational policy may prevent loading unsigned add-ins; your
   administrator must resolve that locally. Unblocking does not add a signature.

Do not load the Office.js route at the same time. The XLL needs no local web server.

## Which route

Use the [Office.js add-in](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/excel.md) where available: Excel on the web, Mac and Windows.
The XLL is for Windows desktop Excel, needs no web server and can be faster on large sheets;
no comparative benchmark is supplied. Both routes use the same `LINDBLAD.<ID>` names, so
load only one route in an Excel session.

## Functions

The table gives Excel arguments in order and the double-precision C function. XLL models
use four separate arguments, `d,h,jumps,rates`, rather than the Office.js model record.
C buffer lengths, output, workspace and detail arguments are managed by the XLL.
See [the C API](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/c-api.md) for C signatures and validation rules.

Complex ranges contain alternating real and imaginary parts, row by row, two cells per
complex entry. A row or column is convenient; rectangular ranges are flattened row by row.
Results spill as a column, except results with a leading norm, count or probability: those
spill as one row with the leading value followed by the remaining entries. Scalars occupy
one cell. Clear the destination cells before entering an array formula.

These units and limits apply to each table row that uses the argument:

- `n` is an integer in 1..256; core `d` values are integers in 1..16. Dimensions, counts and
  zero-based `which` indices are dimensionless.
- `h` is a finite Hermitian `d*d` complex matrix. `jumps` holds a dimensionless `d*d` block
  per rate; `rates` is a finite nonnegative real range. Empty jumps and rates can be omitted.
  With `hbar = 1`, `h`, `h1`, rates, `gamma1`, `gamma_phi`, `omega`, `omega_rabi` and
  `detuning` have inverse time units. The crate performs no unit conversion.
- `a`, `b`, `op`, `rho`, `rho0` and `sigma` have `d*d` complex entries (`n*n` for
  `COMPLEX_EXPM`). States are dimensionless; observables carry their chosen units.
  Eigenvalue/eigensystem inputs and entropy/distance/fidelity states must be Hermitian.
  Qubit states always have four complex entries.
- `psi` and `psi0` have `d` dimensionless complex amplitudes. All numerical entries are finite.
  `alpha_re,alpha_im` are dimensionless coherent amplitudes with modulus at most 64.
  `nbar` is a finite nonnegative dimensionless mean occupation.
- `t`, `tau` and `dtau` have time units; for `COMPLEX_EXPM`, `t*a` is dimensionless.
  Adaptive evolution, no-jump evolution and trajectories require nonnegative time;
  exact propagation and RK4 permit negative time. `tol` is dimensionless, in
  [64 times double epsilon, 1/16]. `steps` is positive; `samples` is in 1..65536.
- `uniforms` is a real range in [0,1). `x,y,z` are dimensionless Bloch components.
  `gamma1` and `gamma_phi` are nonnegative; the driven steady state needs positive `gamma1`.

| Excel name | Arguments (units above); result | C function |
| --- | --- | --- |
| `LINDBLAD.COMPLEX_EXPM` | `n,a,t` — Matrix exponential exp(t A). n: dimension 1..256; a: n*n complex entries (re, im, row by row); t: inverse unit of a. | `rm_lindblad_complex_expm` |
| `LINDBLAD.LINDBLAD_RHS` | `d,h,jumps,rates,rho` — Lindblad derivative of rho, in state units per time. d: 1..16; h, rates: inverse time units (hbar=1). | `rm_lindblad_lindblad_rhs` |
| `LINDBLAD.LIOUVILLIAN` | `d,h,jumps,rates` — Liouvillian with d^4 complex entries, in inverse time units (hbar=1). d: 1..16. | `rm_lindblad_liouvillian` |
| `LINDBLAD.EFFECTIVE_HAMILTONIAN` | `d,h,jumps,rates` — Effective non-Hermitian Hamiltonian with d*d complex entries, in inverse time units (hbar=1). d: 1..16. | `rm_lindblad_effective_hamiltonian` |
| `LINDBLAD.EVOLVE_ADAPTIVE` | `d,h,jumps,rates,rho0,t,tol` — Adaptive evolution of rho0 to time t (time unit of 1/h). Result: accepted steps, then rho. tol: relative error. | `rm_lindblad_evolve_adaptive` |
| `LINDBLAD.NORMALIZE_KET` | `d,psi` — Normalized ket psi/|psi| (state units). Result: the norm, then d complex entries. | `rm_lindblad_normalize_ket` |
| `LINDBLAD.JUMP_PROBABILITIES` | `d,h,jumps,rates,psi` — Jump rates of the operators for psi, in inverse time units. Result: the sum, then one rate per operator. | `rm_lindblad_jump_probabilities` |
| `LINDBLAD.APPLY_JUMP` | `d,h,jumps,rates,which,psi` — Normalized ket after jump number which (from 0). Result: d complex entries. | `rm_lindblad_apply_jump` |
| `LINDBLAD.EXPECTATION` | `d,op,rho` — Expectation Tr(op rho), in the unit of op. Result: re, im. | `rm_lindblad_expectation` |
| `LINDBLAD.TRACE_OF` | `d,a` — Trace of a d*d matrix, in the unit of a. Result: re, im. | `rm_lindblad_trace_of` |
| `LINDBLAD.HERMITICITY_DEFECT` | `d,a` — Largest entry of |a - a^H|, in the unit of a. | `rm_lindblad_hermiticity_defect` |
| `LINDBLAD.PURITY_OF` | `d,rho` — Purity Re Tr(rho rho), without unit; 1/d to 1. | `rm_lindblad_purity_of` |
| `LINDBLAD.HERMITIAN_EIGENVALUES` | `d,a` — The d ascending eigenvalues of a Hermitian matrix, in the unit of a. | `rm_lindblad_hermitian_eigenvalues` |
| `LINDBLAD.VON_NEUMANN_ENTROPY` | `d,rho` — Von Neumann entropy of rho in nats. | `rm_lindblad_von_neumann_entropy` |
| `LINDBLAD.TRACE_DISTANCE` | `d,rho,sigma` — Trace distance of two states, without unit; 0 to 1. | `rm_lindblad_trace_distance` |
| `LINDBLAD.HERMITIAN_EIGENSYSTEM` | `d,a` — Eigenvalues (d, ascending, unit of a), then the eigenvector columns (d*d complex entries). | `rm_lindblad_hermitian_eigensystem` |
| `LINDBLAD.STATE_FIDELITY` | `d,rho,sigma` — Fidelity of two states, without unit; 0 to 1. | `rm_lindblad_state_fidelity` |
| `LINDBLAD.DESTROY` | `d` — Oscillator annihilation operator, d*d complex entries, dimensionless. | `rm_lindblad_destroy` |
| `LINDBLAD.CREATE` | `d` — Oscillator creation operator, d*d complex entries, dimensionless. | `rm_lindblad_create` |
| `LINDBLAD.NUMBER_OPERATOR` | `d` — Oscillator number operator, d*d complex entries, dimensionless. | `rm_lindblad_number_operator` |
| `LINDBLAD.THERMAL_STATE` | `d,nbar` — Truncated thermal state, d*d complex entries, trace 1. nbar: mean quantum number (at least 0). | `rm_lindblad_thermal_state` |
| `LINDBLAD.COHERENT_KET` | `d,alpha_re,alpha_im` — Truncated coherent ket, d complex entries, norm 1. alpha: dimensionless amplitude. | `rm_lindblad_coherent_ket` |
| `LINDBLAD.SPIN_Z` | `d` — Spin operator J_z in units of hbar, d*d complex entries (d = 2j+1). | `rm_lindblad_spin_z` |
| `LINDBLAD.SPIN_RAISE` | `d` — Spin operator J_+ in units of hbar, d*d complex entries (d = 2j+1). | `rm_lindblad_spin_raise` |
| `LINDBLAD.SPIN_LOWER` | `d` — Spin operator J_- in units of hbar, d*d complex entries (d = 2j+1). | `rm_lindblad_spin_lower` |
| `LINDBLAD.SPIN_X` | `d` — Spin operator J_x in units of hbar, d*d complex entries (d = 2j+1). | `rm_lindblad_spin_x` |
| `LINDBLAD.SPIN_Y` | `d` — Spin operator J_y in units of hbar, d*d complex entries (d = 2j+1). | `rm_lindblad_spin_y` |
| `LINDBLAD.PROPAGATOR` | `d,h,jumps,rates,t` — Propagator exp(t L) with d^4 complex entries. t: inverse unit of h (hbar=1). | `rm_lindblad_propagator` |
| `LINDBLAD.EVOLVE_EXACT` | `d,h,jumps,rates,rho0,t` — Exact state at time t, d*d complex entries. t: inverse unit of h (hbar=1). | `rm_lindblad_evolve_exact` |
| `LINDBLAD.TWO_TIME_CORRELATION` | `d,h,jumps,rates,a,b,rho,tau` — Correlation Tr(a exp(tau L)(b rho)), in the unit of a*b. tau: inverse unit of h. Result: re, im. | `rm_lindblad_two_time_correlation` |
| `LINDBLAD.CORRELATION_SERIES` | `d,h,jumps,rates,a,b,rho,dtau,samples` — Correlation at samples times 0, dtau, ... (1..65536); dtau: inverse unit of h. Result: samples complex entries. | `rm_lindblad_correlation_series` |
| `LINDBLAD.EVOLVE_RK4` | `d,h,jumps,rates,rho0,t,steps` — Fourth order Runge-Kutta state at time t (inverse unit of h) in steps equal steps; d*d complex entries. | `rm_lindblad_evolve_rk4` |
| `LINDBLAD.EVOLVE_RK4_DRIVEN` | `d,h,jumps,rates,h1,omega,rho0,t,steps` — Runge-Kutta state at time t with drive h + h1 cos(omega t); omega, h, h1: inverse time units; t: time. | `rm_lindblad_evolve_rk4_driven` |
| `LINDBLAD.STEADY_STATE` | `d,h,jumps,rates` — Steady state of the Liouvillian, d*d complex entries, trace 1; h, rates: inverse time units (hbar=1). | `rm_lindblad_steady_state` |
| `LINDBLAD.NO_JUMP_EVOLVE` | `d,h,jumps,rates,psi,t` — No-jump evolution of psi to time t (inverse unit of h). Result: the survival probability, then d complex entries. | `rm_lindblad_no_jump_evolve` |
| `LINDBLAD.JUMP_TRAJECTORY` | `d,h,jumps,rates,psi0,t,uniforms` — Jump trajectory of psi0 to time t (inverse unit of h); uniforms in [0,1). Result: the jump count, then d entries. | `rm_lindblad_jump_trajectory` |
| `LINDBLAD.QUBIT_RELAXATION` | `gamma1,gamma_phi,omega,rho0,t` — Qubit state (2*2 complex entries) at time t. Rates and omega: inverse time units; t: time. | `rm_lindblad_qubit_relaxation` |
| `LINDBLAD.DRIVEN_QUBIT_STEADY_STATE` | `omega_rabi,detuning,gamma1,gamma_phi` — Steady state of a driven qubit (2*2 complex entries). All four numbers: inverse time units. | `rm_lindblad_driven_qubit_steady_state` |
| `LINDBLAD.QUBIT_THERMAL_RELAXATION` | `gamma1,nbar,gamma_phi,omega,rho0,t` — Qubit state (2*2 complex entries) at time t. gamma1, gamma_phi, omega: inverse time units; nbar: mean number. | `rm_lindblad_qubit_thermal_relaxation` |
| `LINDBLAD.BLOCH_VECTOR` | `rho` — Bloch vector (x, y, z) of a qubit state, without unit. | `rm_lindblad_bloch_vector` |
| `LINDBLAD.BLOCH_STATE` | `x,y,z` — Qubit state (2*2 complex entries) of a Bloch vector; each of x, y, z without unit. | `rm_lindblad_bloch_state` |

There is no user-selectable method enum. `which` is a zero-based channel index, not an enum.
C status enum numbers are 0 (OK), 1 (INVALID_INPUT), 2 (NO_VALUE), 3 (NULL_POINTER),
4 (PANIC), 5 (UNKNOWN_ERROR); encoded C return codes hold the kind in the low byte.
Excel error enum numbers used here are 36 (`#NUM!`) and 15 (`#VALUE!`).

## Errors

`#NUM!` means invalid numerical input or no numerical result. It also covers an out-of-range
or nonintegral dimension/count and an odd number of real/imaginary cells.
`#VALUE!` covers nonnumeric range cells, failed reference coercion, allocation failure and
other C failures. The XLL returns an error cell without the Office.js hover message.

## Build

To build the XLL you need `x86_64-w64-mingw32-gcc`, the Rust `x86_64-pc-windows-gnu` target
and Wine to run it.

Build the static C library with:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release \
  --target x86_64-pc-windows-gnu -p ricemath-lindblad-capi
```

It obtains native link libraries from `cargo rustc` with the same options and
`--crate-type staticlib -- --print native-static-libs`. It links `excel-xll/src/xll.c`
using `x86_64-w64-mingw32-gcc -static-libgcc -shared`, the archive
`target/x86_64-pc-windows-gnu/release/libricemath_lindblad_capi.a` and those native libraries.
The output is **`target/xll/ricemath_lindblad.xll`**. The console harness output is
`target/xll/harness.exe`, built from the separate translation units `harness.c`, `replay.c` and `docs.c`
in `excel-xll/tests/`. Keep the XLL and harness from the same build.

## The declarations

[excel-xll/src/xll_abi.h](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/../excel-xll/src/xll_abi.h) contains this project's own declarations
written from the public C API reference. No Microsoft SDK file is in the tree, fetched, read
or copied. These declarations are project text under the repository's `MIT OR Apache-2.0`
licence, not an imported SDK. No further reference locator is claimed here.

The header declares the used subset of `XLOPER12`, UTF-16 counted strings, flags, error numbers
and callback numbers. Compile-time checks pin the 64-bit layout: pointer size 8 bytes,
`XLOPER12` size 32 bytes and `xltype` offset 24. The harness supplies `MdCallBack12`, checks
registration and exercises reference coercion; it does not emulate the Excel user interface.

## Example

The harness calls `LINDBLAD.DESTROY(3)` and prints the real part of zero-based matrix entry
`a[1,2]`; `LINDBLAD.PURITY_OF(2,rho)` for `rho = diag(0.75,0.25)`; and
`LINDBLAD.COMPLEX_EXPM(1,a,1)` for `a = -1 + 0i`. These exercise the operators, observe
and expm modules. It then calls `LINDBLAD.DESTROY(0)` for a `#NUM!` cell.
In a sheet, enter `rho` as eight cells `0.75,0,0,0,0,0,0.25,0` and `a` as `-1,0`.
Numeric lines use `%.12g` (12 significant digits, with trailing zeros omitted).

<!-- expected output of the XLL harness example -->
```text
destroy: a[1,2] = 1.41421356237
purity: 0.625
expm: 0.367879441171
destroy(0): #NUM!
```

## Technical notes

### Gate run

From the repository root, run:

```sh
nice -n 10 tools/gate.sh
```

The XLL steps require `x86_64-w64-mingw32-gcc`, the Rust `x86_64-pc-windows-gnu` target
and Wine for execution. Missing XLL tools are reported as `SKIPPED`; the other gate
prerequisites still apply. The last line of a successful gate is `GATE GREEN`.
The gate builds the static C library with the command in the Build section.

### Lint and tests

The gate uses C11, `-O2`, `-static-libgcc`, include paths `capi/include` and `excel-xll/src`,
and these gcc warning flags for the XLL and harness:

```text
-Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow
-Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2
-Wundef -Wnull-dereference -Wdouble-promotion -Wvla
```

It runs clang-tidy with `excel-xll/.clang-tidy`, warnings as errors and mingw headers.
The cppcheck options are `--platform=win64 --enable=warning,style,performance,portability
--error-exitcode=1 --inline-suppr --std=c11 --quiet`. Exceptions use only
`// NOLINT(<check>): <reason>` or `// cppcheck-suppress <id> ; <reason>`.

The gate makes `target/xll/fixture_results.tsv` with the existing `fixture_results` example,
then runs this command from the repository root:

```sh
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" \
  wine target/xll/harness.exe target/xll/ricemath_lindblad.xll \
  target/xll/fixture_results.tsv tests/fixtures
```

`target/xll/wine` is an isolated Wine prefix. The DLL overrides disable Mono and HTML engine
loading. The harness checks all 41 registrations and C export coverage, replays generated
fixture results and compares successful results bit for bit with the C library.
`excel-xll/tests/docs.c` checks every function row's id, argument order and C name, then
compares the example below with actual exported UDF calls. An absent document fails;
a changed example fails with its first differing line. For just the documentation check,
replace the last two arguments of the command with `--docs-only`. No Excel installation is needed.
