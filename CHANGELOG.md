# Changelog

## Unreleased

- Repository seeded (gate, rules, licences, lint standard v1 from the first commit).
- Shared API: the sealed `Float` trait (f32, f64, libm), `Complex` (Smith division), `Error` with the
  input checks, the limits `MAX_DIM` and `MAX_SUPER`, and the checked model type `Model`.
- `generator`: the right side of the Lindblad equation, the Liouvillian matrix (row-major
  vectorization) and the effective Hamiltonian. Unit tests, doc tests and the replay of every fixture
  row (f64 and f32).
- Stub modules and specs for the other 22 functions; fixtures for all 25 functions with an mpmath
  oracle, an independent mpmath route and numpy and scipy values; fixture, spec and lint checks in the
  gate.
