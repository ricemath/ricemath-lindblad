Implement the part 4 C ABI wrappers and unit tests in capi/src/lib.rs.
Read the repository plan, provenance rules, and existing ABI conventions before changes.
Write failing tests first, verify core bit parity and error/output behavior for both precisions.
Run the focused C library tests and the declared gate; leave all work on disk for the launcher.
Read the ABI helpers and core contracts; wrappers will stage complex outputs and expose trajectory scalar results through separate output pointers, matching existing ABI practice.
Added fixture-driven tests for all fourteen functions in both precisions and confirmed compilation fails on the missing C exports. Implemented wrappers using existing staging helpers; running the focused suite now.
Fixed test compilation issues in the new macro; focused tests and strict workspace lint checks are now running. No lint exceptions or dependencies added.
Strict workspace clippy passed without exceptions. Initial runtime checks found four mistaken expected null-output positions in tests; corrected them to match the expanded C parameter lists.
All initial 87 C tests passed. Added core-module failure checks, including exhausted trajectory uniforms, to verify complete detail replacement and unchanged output/work buffers even after core computation starts.
