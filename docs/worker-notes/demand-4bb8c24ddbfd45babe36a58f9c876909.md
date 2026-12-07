Plan: add fresh route O (mpmath) and X (numpy) rows for hermitian_eigenvalues, hermitian_eigensystem, von_neumann_entropy, trace_distance, state_fidelity, qubit_thermal_relaxation, bloch_vector, bloch_state in tools/sverif/fresh_points.py.
Regenerate tests/sverif/generated/fresh_points.tsv with the generator (no hand-typed values), extend tests/sverif.rs replay and add D3/D4 tests, update docs/sverif/report.md.
The spectral functions live in src/observe.rs, the qubit ones in src/qubit.rs. scipy is not installed here; X uses numpy only.
