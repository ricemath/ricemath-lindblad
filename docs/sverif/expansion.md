# Expansion plan after release 0.1 (SVERIF 3)

Docs only. Crate `ricemath-lindblad`, catalog shelf row QUANTUM-4. Written from PLAN.md ("Scope of release
0.1", adjustment 7 and "Later, not in 0.1"), `spec/`, the `pub use` lines of `src/lib.rs` and
PROVENANCE.md. No upstream source was read and nothing was downloaded: `SKIPPED: upstream docstrings of
QuTiP (not in the may-read list in a usable form, and the run has no network)`. Upstream names below are
names from the PLAN.md text and general knowledge; a row that reads QuTiP documentation first needs the
PROVENANCE.md row to say so.

Sizes: one unit = one row of size m. "Rust" = function, spec, oracle, fixtures (1 to 2 units). Each binding
(C, wasm, Go, ctypes, pyo3) adds work after the Rust function is done.
Oracle route: O (mpmath, 60 digits), X (numpy/scipy float64), P (property checks).

Note: `spec/` already holds correlation, driven, entropy, fidelity, spin and qubit_thermal (status
implemented). The PLAN.md sibling "two-time correlation functions" therefore no longer holds as a gap;
those functions are not repeated here. Items of `spec/` not yet in the `pub use` lines are the owner's
check, not a candidate.

## Candidates

| # | Kind | Name and Rust sketch | Why a user wants it (source) | Source and licence | Oracle | Size | Needs |
|---|---|---|---|---|---|---|---|
| 1 | Convenience | `scale_jumps_by_rates(d, jumps, rates, out)` | Users have collapse operators with the rate inside (QuTiP `c_ops` form; frequent use) | Own maths, `sqrt(rate) L`; QuTiP BSD-3 as a name only | O | Rust 1 | nothing |
| 2 | Convenience | `average_states(d, states, count, out)` | The mean over trajectories is the caller's job now (PLAN.md adjustment 5); every user writes it | Own maths | O | Rust 1 | nothing |
| 3 | Convenience | `steady_state_from_liouvillian(d, s, out, work)` | Users who hold the matrix S, not a model (inverse input form) | Own maths, same method as `steady_state` | O, X | Rust 1 | nothing |
| 4 | Convenience | `evolve_exact_grid(model, rho0, t0, dt, steps, out, work)` | A time series for a plot (QuTiP `mesolve` with a list of times) | Own maths on `expm` | O | Rust 1 | nothing |
| 5 | Convenience | `expectation_series(d, states, count, a, out)` | Expectation per time point of a series | Own maths | O | Rust 1 | nothing |
| 6 | Convenience | `evolve_adaptive_grid(model, rho0, times, tol, out, work)` | Adaptive method with output at chosen times (dense output) | Dormand and Prince (1980), as published, not read | O | Rust 2 | research: dense-output coefficients (paper to read) |
| 7 | Sibling | `evolve_piecewise(models, durations, rho0, out, work)` time-dependent H as constant pieces | PLAN.md 7 lists time-dependent H; reason was "needs more than the plan row"; piecewise is the cheap part and the reason holds for general H(t) | Own maths on `propagator` | O | Rust 2 | a ADR check: the Model holds caller slices, pieces share `d` |
| 8 | Sibling | `evolve_driven_callback` with H(t) as a closure | General H(t); PLAN.md reason (needs more) still holds: it needs a closure API for C and wasm | Dormand and Prince (1980) | O, P | Rust 2 + hard bindings | owner decision on a callback ABI |
| 9 | Sibling | `liouvillian_spectrum(d, s, out, work)` | Decay rates and gaps of the Liouvillian; the reason (a general eigen solver) still holds | Golub and Van Loan, as published; no GPL/LGPL LAPACK text | X | Rust 3 | complex Hessenberg-QR eigen solver (new module, research) |
| 10 | Sibling | `bloch_redfield_tensor(d, h, a_ops, spectra, out, work)` | Weak coupling to a bath without writing jump operators; needs the spectrum of H | Breuer and Petruccione, as published | O, X | Rust 3 | candidate 9 for the eigenbasis; research |
| 11 | Sibling | `tcl2_rate_spin_boson(...)` non-Markovian, one model | PLAN.md 7: non-Markovian; reason holds, no general form without large systems | Breuer and Petruccione, as published | O | Rust 2 | research; owner choice of model |
| 12 | Adjacent | `partial_trace(d_a, d_b, rho, keep_first, out)` | Reduced state of a subsystem; owner should be `ricemath-qinfo` | Nielsen and Chuang, as published | O | Rust 1 | owner choice of crate (no other ricemath crate without approval, AGENTS.md 1.4) |
| 13 | Adjacent | `wigner_fock(n, x, p)` and `wigner_of_state` | Phase-space plot of oscillator states (QuTiP `wigner`) | Walls and Milburn, Gerry and Knight, as published | O | Rust 2 | Laguerre polynomials: owner crate `special` of the catalog |
| 14 | Adjacent | `floquet_propagator(model_pieces, period)` | Periodically driven systems; product of the pieces of candidate 7 | Own maths; Floquet theory textbook | O | Rust 1 after 7 | candidate 7 |
| 15 | Adjacent | sparse Liouvillian and iterative steady state | Systems with `d > 16` (PLAN.md "Later": sparse storage) | Own maths; Saad (book) not in PROVENANCE.md | P, X | Rust 4+ | new storage type, owner scope change of MAX_DIM, catalog crate `linalg` |
| 16 | Adjacent | `spectrum_of_correlation(...)` Fourier transform of a correlation | Emission spectrum from `correlation` output (Wiener-Khinchin) | Own maths; owner crate `fft` of the catalog | O, X | Rust 1 | an FFT crate (owner approval) |

No data with its own source terms is used by any candidate; all oracle values come from mpmath,
numpy and scipy (BSD-3-Clause). Candidates 6, 9, 10, 11 and 15 name a paper or book that the row must
add to PROVENANCE.md before reading.

## Draft specs

Files in `docs/sverif/proposed/` (`status: proposed`): scale_jumps_by_rates (1), average_states (2),
steady_state_from_liouvillian (3), evolve_exact_grid (4), expectation_series (5), partial_trace (12).
They are not in `spec/`, so `tools/check_specs.py` does not see them.

## Ranked list (best first)

1. `scale_jumps_by_rates`: decide whether rates stay in `Model` (the helper then is only for input).
2. `average_states`: decide the module (`trajectory`) and whether weights are allowed.
3. `steady_state_from_liouvillian`: decide the work length and the `NoValue` case name.
4. `evolve_exact_grid`: decide if the output includes step 0 (draft: yes) and the work length.
5. `expectation_series`: decide whether a Hermitian check on `a` is needed (draft: no) and real output.
6. `partial_trace` (draft in `proposed/partial_trace.yaml`): decide the owner crate first.
7. `evolve_piecewise` (candidate 7): decide the piece API (slices of models) and the ADR check.
8. `evolve_adaptive_grid` (candidate 6): decide which dense-output paper is read.
9. `wigner_fock` (candidate 13): decide the owner crate for Laguerre polynomials.
10. `liouvillian_spectrum` (candidate 9): decide the eigen-solver method and its provenance.
11. `floquet_propagator` (candidate 14): decide after candidate 7.
12. `bloch_redfield_tensor` (candidate 10): decide after candidate 9 and the bath spectrum input form.
13. `spectrum_of_correlation` (candidate 16): decide the FFT crate.
14. `evolve_driven_callback` (candidate 8): decide the callback ABI for C and wasm.
15. `tcl2_rate_spin_boson` (candidate 11): decide the model and the reference.
16. Sparse Liouvillian (candidate 15): decide the scope change of `MAX_DIM`.
