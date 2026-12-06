# SVERIF-2 report: check of the code against docs/sverif/dod.md

Base: e407d1b9cb69170d18bf96e0ed1081b4236683d7. No line of src/, capi/, wasm/, go/, python/, spec/,
tests/fixtures/, tests/common/ or tools/oracle/ was changed.

## What was run

- `python3 tools/sverif/fresh_points.py` made tests/sverif/generated/fresh_points.tsv: 36 rows for
  qubit_relaxation, driven_qubit_steady_state, thermal_state, expectation, trace_of,
  hermiticity_defect, purity_of and complex_expm. Oracle: tools/oracle/formulas.py (route O, mpmath
  1.3.0 at 60 digits). Each input is rounded to f32 and checked against every fixture row: none equal.
  Points: inside the range, t=0 and tiny t, gamma=0, d=1 and d=16, nbar=0, tiny and 3000, drive=0,
  drive 25, Jordan block, negative time, norm near 4.
- `cargo test --offline --test sverif`: 7 passed, 0 failed, 0 ignored (f64 and f32 replay of the
  36 fresh rows with `K=64` times eps times max(1, max |o|); error names of edge inputs; expm edges;
  observe properties).
- `grep -rnE 'todo!|unimplemented!|panic!' src/`: no output.
- `python3 -I tools/lint/check_fn_docs.py`: `public function rustdoc sections: ok`.
- Python replay (python/tests/test_replay.py) names all 41 functions. go/replay_test.go names only
  complex_expm; the Go cases of other functions were not traced to a file.

## Tools that were missing

- SKIPPED: scipy is not installed (route X for the fresh points; the upstream column is `-`).
  numpy 2.3.5 is present; mpmath is 1.3.0, not the pinned 1.4.1.
- SKIPPED: `cargo public-api` and `cargo llvm-cov` were not run (coverage is not correctness
  evidence). No download was tried (no network).
- Note: `cargo` is not on PATH of the session; the absolute path of the user cargo was used.

## Findings

- F1, grade B: SKIPPED statements. The statements marked SKIPPED below were not checked in this row
  (route X without scipy, a time limit, the Go and C replay coverage not traced, API listing and
  coverage tools missing). No proof of failure exists for any of them. Proof: this report.
- No finding of grade C, D or F: every fresh point of the 8 functions agrees with the oracle in f64
  and f32, and every probed error name is right. No ignored test is needed.
  `cargo test --offline --test sverif -- --ignored` runs 0 tests.

## Statements

Evidence key: T = tests/sverif.rs test, R = read or command named in the section above.
SKIPPED reason S: not checked in this row.

| Id | Result | Evidence |
|---|---|---|
| D1.1 | SKIPPED | S; only the 8 functions above were called with their signatures (T) |
| D1.2 | SKIPPED | S |
| D1.3 | SKIPPED | S |
| D1.4 | SKIPPED | S |
| D1.5 | SKIPPED | S |
| D1.6 | SKIPPED | S; InvalidInput and NoValue were seen with name and reason (T error_names_of_edges, expm_edges_and_errors) |
| D1.7 | SKIPPED | S; d=16 accepted and d=17 rejected for thermal_state and trace_of (T) |
| D1.8 | yes | R: stub grep has no output |
| D1.9 | SKIPPED | S |
| D1.10 | SKIPPED | S |
| D1.11 | SKIPPED | upstream inventory not available |
| D1.12 | SKIPPED | S |
| D2.1 | SKIPPED | S |
| D2.2 | SKIPPED | S; thermal_state yes (T fresh_points), other operators not checked |
| D2.3 | yes | T fresh_points_f64, fresh_points_f32 (expectation, trace_of, hermiticity_defect, purity_of on general complex matrices) |
| D2.4 | yes | T fresh_points (Jordan block, negative time, t=0), route O only; route X SKIPPED (no scipy) |
| D2.5 | SKIPPED | S |
| D2.6 | SKIPPED | S |
| D2.7 | SKIPPED | S |
| D2.8 | SKIPPED | S |
| D2.9 | yes | T fresh_points (5 points incl. gamma1=0, tiny t, long t) |
| D2.10 | yes | T fresh_points (4 points incl. zero drive and large drive) |
| D2.11 | SKIPPED | S |
| D2.12 | SKIPPED | S |
| D2.13 | SKIPPED | S |
| D2.14 | SKIPPED | S |
| D2.15 | SKIPPED | S |
| D2.16 | SKIPPED | S |
| D2.17 | SKIPPED | S |
| D2.18 | SKIPPED | S |
| D3.1 | SKIPPED | S; omega NaN and omega_rabi infinity rejected (T) |
| D3.2 | SKIPPED | S; d=0 and 17 rejected (T) |
| D3.3 | SKIPPED | S |
| D3.4 | SKIPPED | S |
| D3.5 | SKIPPED | S; short out and work rejected with their names (T) |
| D3.6 | SKIPPED | S |
| D3.7 | SKIPPED | S; thermal_state with nbar=0 and 3000 accepted (T); coherent_ket not checked |
| D3.8 | yes | T expm_edges_and_errors (identity at t=0 bitwise, NoValue for 1e300 entries, NaN t rejected) |
| D3.9 | SKIPPED | S |
| D3.10 | SKIPPED | S |
| D3.11 | SKIPPED | S |
| D3.12 | yes | T error_names_of_edges and fresh_points (zero rates accepted, negative rejected with the name) |
| D3.13 | yes | T error_names_of_edges (gamma1=0 rejected) and fresh_points (zero drive accepted) |
| D3.14 | SKIPPED | S |
| D3.15 | SKIPPED | S |
| D3.16 | SKIPPED | S |
| D3.17 | SKIPPED | S |
| D3.18 | SKIPPED | S |
| D3.19 | SKIPPED | S |
| D3.20 | SKIPPED | S |
| D3.21 | SKIPPED | S |
| D3.22 | SKIPPED | S |
| D3.23 | SKIPPED | S |
| D4.1 | SKIPPED | S |
| D4.2 | SKIPPED | S |
| D4.3 | SKIPPED | S |
| D4.4 | yes | T fresh_points (thermal_state against oracle, d=1 to 16, nbar 0 to 3000) |
| D4.5 | SKIPPED | S; Tr(I rho)=Tr rho and the defect value checked (T observe_properties) |
| D4.6 | SKIPPED | S |
| D4.7 | SKIPPED | S |
| D4.8 | SKIPPED | S |
| D4.9 | SKIPPED | S |
| D4.10 | SKIPPED | S |
| D4.11 | SKIPPED | S |
| D4.12 | SKIPPED | S |
| D4.13 | SKIPPED | S |
| D4.14 | SKIPPED | S |
| D4.15 | SKIPPED | S |
| D4.16 | SKIPPED | S |
| D4.17 | SKIPPED | S |
| D4.18 | SKIPPED | S |
| D4.19 | SKIPPED | S |
| D4.20 | SKIPPED | S; f32 against the oracle for the 8 functions only (T) |
| D5.1 | SKIPPED | S |
| D5.2 | SKIPPED | S |
| D5.3 | SKIPPED | S |
| D5.4 | SKIPPED | S |
| D5.5 | SKIPPED | S |
| D5.6 | SKIPPED | S |
| D5.7 | SKIPPED | Go replay coverage not traced |
| D5.8 | SKIPPED | S |
| D5.9 | SKIPPED | python/tests/test_replay.py names all 41 functions; the _f32 names and the error classes were not read |
| D5.10 | SKIPPED | S |
| D5.11 | SKIPPED | Python names all 41; C and Go not traced |
| D5.12 | SKIPPED | S |
| D6.1 | SKIPPED | check_fn_docs.py passes; the doc text was not read |
| D6.2 | SKIPPED | S |
| D6.3 | SKIPPED | S |
| D6.4 | SKIPPED | S |
| D6.5 | SKIPPED | S |
| D7.1 | SKIPPED | S |
| D7.2 | SKIPPED | S |
| D7.3 | SKIPPED | S |
| D7.4 | SKIPPED | S |
| D7.5 | SKIPPED | S; the fresh inputs are absent from the fixtures (generator assertion) |
| D7.6 | SKIPPED | the shell refused the gate call (permission); `cargo test --offline --test sverif` passes, tools/gate.sh was not run in this session |

Crate grade: B (lowest grade of the findings; only F1 exists).

SVERIF: B 2026-12-06 e407d1b9cb69170d18bf96e0ed1081b4236683d7
